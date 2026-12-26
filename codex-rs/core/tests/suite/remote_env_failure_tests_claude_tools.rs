// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_bash_call_with_args;
use pretty_assertions::assert_eq;
use test_case::test_case;

/// `Bash` in a registered executor's environment: the startup failure reaches the model, the
/// next turn runs the command once the endpoint is back, and each call runs in the
/// environment it names.
#[test_case(false; "inline")]
#[test_case(true; "deferred")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn registered_executor_recovers_from_startup_failure_and_disconnect(
    deferred: bool,
) -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    const FIRST_CALL_ID: &str = "exec-before-recovery";
    const SECOND_CALL_ID: &str = "exec-after-recovery";
    const MARKER: &str = "recovered.txt";

    let exec_server = ExecServerProcess::start().await?;
    let listener = Arc::new(TcpListener::bind("127.0.0.1:0").await?);
    let websocket_url = format!("ws://{}", listener.local_addr()?);
    let available = Arc::new(AtomicBool::new(false));
    let relay =
        || start_executor_relay(&exec_server, Arc::clone(&listener), Arc::clone(&available));
    let mut proxy_tasks = relay()?;

    let server = start_mock_server().await;
    let write = |call, owner| {
        let args = json!({
            "command": format!("echo recovered > {MARKER}"),
            "environment_id": owner,
        });
        [
            sse(vec![
                ev_bash_call_with_args(call, &args),
                ev_completed(call),
            ]),
            sse(vec![ev_completed(&format!("{call}-done"))]),
        ]
    };
    let remote = REMOTE_ENVIRONMENT_ID;
    let replies = [
        write(FIRST_CALL_ID, remote),
        write(SECOND_CALL_ID, remote),
        write("laptop", LOCAL_ENVIRONMENT_ID),
        write("devbox", remote),
        write("detached", remote),
        write("reattached", remote),
    ]
    .concat();
    let response_mock = mount_sse_sequence(&server, replies).await;
    let mut builder = test_codex()
        .with_config(claude_tools_on)
        .with_model_info_override("gpt-5.5", move |m| m.defer_environment_context = deferred)
        .with_config(|config| {
            assert!(config.features.disable(Feature::DeferredExecutor).is_ok());
            assert!(
                config
                    .features
                    .enable(Feature::TruthfulEnvironmentStatus)
                    .is_ok()
            );
        });
    let test = builder.build(&server).await?;
    let manager = test.thread_manager.environment_manager();
    manager.upsert_environment(
        REMOTE_ENVIRONMENT_ID.to_string(),
        websocket_url,
        /*connect_timeout*/ None,
    )?;
    let environment = manager
        .get_environment(REMOTE_ENVIRONMENT_ID)
        .context("remote environment should be registered")?;
    let devbox = test.config.cwd.join("devbox");
    fs::create_dir(&devbox)?;
    let selection = TurnEnvironmentSelection {
        environment_id: REMOTE_ENVIRONMENT_ID.to_string(),
        cwd: PathUri::from_abs_path(&devbox),
        workspace_roots: vec![PathUri::from_abs_path(&devbox)],
        config: EnvironmentConfigState::FromThread,
        selected_capability_roots: Default::default(),
    };
    let laptop = test.executor_environment().selection().clone();
    test.submit_turn_with_environments("write the marker", Some(vec![laptop.clone(), selection]))
        .await?;
    let selections = test.codex.environment_selections().await;
    let marker_path = devbox.join(MARKER);
    let first_output = response_mock
        .function_call_output_text(FIRST_CALL_ID)
        .context("model should receive the initial tool failure")?;
    if !deferred {
        let tools = tool_names(&response_mock.requests()[0].body_json());
        assert!(!tools.iter().any(|name| name == "environment_info"));
        assert!(!tools.iter().any(|name| name == "wait_for_environment"));
    }
    assert!(
        first_output.contains("Environment `remote` failed to start: ")
            && first_output.contains("failed to connect to exec-server websocket"),
        "{first_output}"
    );
    assert!(!marker_path.as_path().exists());

    // Restore only endpoint availability. The next turn keeps the same environment and
    // workspace, without refreshing the transport or resubmitting environment settings.
    available.store(true, Ordering::SeqCst);
    test.submit_text_turn("try writing the marker again")
        .await?;
    let second_output = response_mock
        .function_call_output_text(SECOND_CALL_ID)
        .context("model should receive the recovered command result")?;
    assert_eq!(
        second_output, "(Bash completed with no output)",
        "the unchanged next turn should execute successfully"
    );
    assert!(fs::metadata(&marker_path)?.len() > 0);
    fs::remove_file(&marker_path)?;
    assert_eq!(test.codex.environment_selections().await, selections);
    assert!(Arc::ptr_eq(
        &environment,
        &manager
            .get_environment(REMOTE_ENVIRONMENT_ID)
            .context("remote environment should remain registered")?,
    ));

    let laptop_marker = test.config.cwd.join(MARKER);

    // Drop the socket without changing either registration.
    let mut connection = environment
        .subscribe_connection_state()
        .context("remote executor must have a connection watch")?;
    proxy_tasks.shutdown().await;
    available.store(false, Ordering::SeqCst);
    let _reconnected = relay()?;
    connection
        .wait_for(|s| *s != codex_exec_server::EnvironmentConnectionState::Connected)
        .await?;

    for (online, marker, call) in [
        (false, &laptop_marker, "laptop"),
        (true, &marker_path, "devbox"),
    ] {
        available.store(online, Ordering::SeqCst);
        test.submit_text_turn("write again").await?;
        assert!(
            marker.exists(),
            "{call} wrote to the wrong workspace or failed"
        );
        let requests = response_mock.requests();
        let [.., prior, turn, result] = requests.as_slice() else {
            anyhow::bail!("missing request or result for {call}")
        };
        let turn = turn.body_json();
        let result = result.body_json();
        let added = request_delta(&prior.body_json(), &turn)?;
        assert_eq!(added.len(), 1, "{added:?}");
        assert_eq!(added[0]["content"][0]["text"], "write again");
        let added = request_delta(&turn, &result)?;
        assert_eq!(added.len(), 2, "{added:?}");
        assert_eq!(added[1]["call_id"], call);
    }

    fs::remove_file(&marker_path)?;
    fs::remove_file(&laptop_marker)?;
    test.submit_turn_with_environments("try the devbox", Some(vec![laptop]))
        .await?;
    let error = response_mock
        .function_call_output_text("detached")
        .context("detached call result")?;
    // A turn with one environment does not offer `Bash` the selector, and a call that names
    // another environment is refused.
    assert_eq!(
        error,
        "Bash environment selection is unavailable for this turn"
    );
    assert!(!marker_path.exists());
    assert!(!laptop_marker.exists());

    test.submit_turn_with_environments("try after reattaching", Some(selections))
        .await?;
    assert!(marker_path.exists());
    Ok(())
}

/// A worker's `Bash` calls run in the workspace each names, across its spawn and its
/// resume, while one of the two environments is unavailable.
#[test_case(Some("laptop configuration failed"), false; "unchanged grant reconnects to the original executor")]
#[test_case(None, true; "revocation disables only the remote on resume")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn worker_keeps_offline_workspace_across_spawn_and_resume(
    laptop_error: Option<&str>,
    revoked: bool,
) -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    const TARGETS: [&str; 3] = ["default", "local", REMOTE_ENVIRONMENT_ID];

    let exec_server = ExecServerProcess::start().await?;
    let listener = Arc::new(TcpListener::bind("127.0.0.1:0").await?);
    let websocket_url = format!("ws://{}", listener.local_addr()?);
    let available = Arc::new(AtomicBool::new(false));
    let _relay = start_executor_relay(&exec_server, listener, Arc::clone(&available))?;

    let server = start_mock_server().await;
    let worker_reply =
        |body| mount_sse_once_match(&server, header_exists("x-openai-subagent"), body);
    let worker_turn = async |phase: &str| {
        let mut events = vec![ev_function_call_with_namespace(
            phase,
            SEARCH_CALENDAR_NAMESPACE,
            SEARCH_CALENDAR_LIST_TOOL,
            "{}",
        )];
        for target in TARGETS {
            let id = format!("{phase}-{target}");
            let mut args = json!({"command": format!("mkdir {id}")});
            if target != "default" {
                args["environment_id"] = json!(target);
            }
            events.push(ev_bash_call_with_args(&id, &args));
        }
        events.push(ev_completed(phase));
        worker_reply(sse(events)).await;
        worker_reply(sse_completed(phase)).await
    };
    let spawned = worker_turn("spawn").await;
    let resumed = worker_turn("resume").await;
    mount_sse_once(
        &server,
        sse(vec![
            ev_function_call_with_namespace(
                "spawn",
                "collaboration",
                "spawn_agent",
                r#"{"task_name":"worker","message":"Check both workspaces","fork_turns":"none"}"#,
            ),
            ev_completed("spawn"),
        ]),
    )
    .await;
    mount_sse_once(&server, sse_completed("spawned")).await;
    let mut extensions = ExtensionRegistryBuilder::new();
    extensions.thread_lifecycle_contributor(Arc::new(ThreadIdle));
    let apps = AppsTestServer::mount(&server).await?;
    let mut builder = apps_enabled_builder(apps.chatgpt_base_url)
        .with_config(claude_tools_on)
        // V3 worker completion does not resample the parent.
        .with_model_info_override("gpt-5.6-sol", |model| {
            model.multi_agent_version = Some(MultiAgentVersion::V3);
        })
        .with_extensions(Arc::new(extensions.build()))
        .with_config(|config| {
            for feature in [Feature::Collab, Feature::MultiAgentV2] {
                assert!(config.features.enable(feature).is_ok());
            }
            for feature in [
                Feature::SubagentThreadEnvironments,
                Feature::DeferredExecutor,
            ] {
                assert!(config.features.disable(feature).is_ok());
            }
        });
    let test = builder.build(&server).await?;
    let manager = test.thread_manager.environment_manager();
    manager.upsert_environment(
        REMOTE_ENVIRONMENT_ID.to_string(),
        websocket_url,
        /*connect_timeout*/ None,
    )?;
    let remote = test.config.cwd.join("remote");
    fs::create_dir(&remote)?;
    let selection = TurnEnvironmentSelection {
        environment_id: REMOTE_ENVIRONMENT_ID.to_string(),
        cwd: PathUri::from_abs_path(&remote),
        workspace_roots: vec![PathUri::from_abs_path(&remote)],
        config: EnvironmentConfigState::FromThread,
        selected_capability_roots: Default::default(),
    };
    let threads = &test.thread_manager;
    let mut laptop = local(test.config.cwd.clone());
    if let Some(error) = laptop_error {
        laptop.config = EnvironmentConfigState::Failed(error.into());
    }
    test.submit_turn_with_environments("Spawn a worker", Some(vec![laptop, selection.clone()]))
        .await?;

    // Check where every command actually ran, as well as what the worker was told.
    let check_worker_turn = async |phase: &str, replies: &ResponseMock, remote_writable| {
        recorded_apps_tool_call_by_call_id(&server, phase).await;
        let output = |id| replies.function_call_output_text(&format!("{phase}-{id}"));
        for (target, cwd, writable) in [
            ("local", &test.config.cwd, laptop_error.is_none()),
            (REMOTE_ENVIRONMENT_ID, &remote, remote_writable),
        ] {
            for id in TARGETS {
                let path = cwd.join(format!("{phase}-{id}"));
                assert_eq!(path.is_dir(), writable && id == target, "{path:?}");
            }
            if !writable {
                assert_eq!(
                    output(target),
                    Some(format!("Selected environment `{target}` is unavailable.")),
                );
            }
        }
        assert_eq!(
            output("default").as_deref(),
            Some("environment_id is required when multiple environments are selected."),
        );
    };
    let id = test.codex.resolve_agent_reference("/root/worker").await?;
    let worker = threads.get_thread(id).await?;
    ThreadIdle::wait(&test.codex).await;
    ThreadIdle::wait(&worker).await;
    check_worker_turn("spawn", &spawned, /*remote_writable*/ false).await;
    assert_eq!(
        threads.try_evict_v2_thread(worker).await?,
        ThreadEvictionOutcome::Evicted
    );
    if !revoked {
        // The grant is verifiable before the executor reconnects.
        threads.ensure_multi_agent_v2_child_loaded(id).await?;
    }

    // Prove the remote is writable so a failed connection can't mask a stale grant.
    available.store(true, Ordering::SeqCst);
    let mkdir = json!({"command": "mkdir recovered", "environment_id": REMOTE_ENVIRONMENT_ID});
    let reply =
        mount_function_call_agent_response(&server, "recovery", &mkdir.to_string(), "Bash").await;
    test.submit_text_turn("Verify remote recovery").await?;
    assert!(
        remote.join("recovered").is_dir(),
        "{:?}",
        reply.completion.function_call_output_text("recovery")
    );
    ThreadIdle::wait(&test.codex).await;
    if revoked {
        // A retry loses the parent's binding, even though its settings are now read-only.
        test.codex
            .environment_failed(&selection, "offline".into())
            .await?;
        manager
            .remove_environment(REMOTE_ENVIRONMENT_ID)
            .context("registration")?;
        let mut grant = environment_config_for_selection(&test.config, &selection);
        grant.permission_profile =
            PermissionProfileSnapshot::legacy(PermissionProfile::read_only());
        test.codex.environment_ready(&selection, grant).await?;
        threads.ensure_multi_agent_v2_child_loaded(id).await?;
    }

    // A replacement under the same name must not receive the worker's command.
    manager.upsert_environment(
        REMOTE_ENVIRONMENT_ID.into(),
        server.uri(),
        /*connect_timeout*/ None,
    )?;
    let worker = threads.get_thread(id).await?;
    if !revoked {
        // FromThread must survive eviction so discovery still reads the executor's roots.
        let selections = worker.environment_selections().await;
        assert!(selections.contains(&selection), "{selections:?}");
    }
    worker
        .start_or_steer_turn(TurnInputRequest::user_input(vec![UserInput::Text {
            text: "Check both workspaces again".into(),
            text_elements: vec![],
        }]))
        .await?;
    wait_for_successful_turn(&worker).await;
    check_worker_turn("resume", &resumed, !revoked).await;
    Ok(())
}

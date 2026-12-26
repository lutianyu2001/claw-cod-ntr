// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_claude_tool_call;
use core_test_support::skip_if_no_network;
use pretty_assertions::assert_eq;
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn heartbeat_compaction_after_answered_user_turn() -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));
    let server = start_mock_server().await;
    let test = test_codex()
        .with_config(claude_tools_on)
        .with_auth(CodexAuth::create_dummy_chatgpt_auth_for_testing())
        .with_config(|config| {
            configure_scenario_catalog(config);
            config.model_auto_compact_token_limit = Some(2000);
            config.update_plan_enabled = true;
        })
        .build_with_auto_env(&server)
        .await?;
    let mock = mount_sse_sequence(
        &server,
        vec![
            sse(vec![
                ev_assistant_message("reply", "Wednesday's report is ready."),
                ev_completed_with_tokens("answered", /*total_tokens*/ 80),
            ]),
            sse(vec![
                core_test_support::responses::ev_function_call(
                    "plan",
                    "TodoWrite",
                    r#"{"todos":[{"content":"Check updates","status":"in_progress","activeForm":"Checking updates"}]}"#,
                ),
                ev_completed_with_tokens("heartbeat", /*total_tokens*/ 3000),
            ]),
            sse(vec![
                json!({
                    "type": "response.output_item.done",
                    "item": {"type": "compaction", "encrypted_content": "CHECKPOINT"}
                }),
                ev_completed("compact"),
            ]),
            sse(vec![ev_completed("continued")]),
        ],
    )
    .await;

    test.submit_turn("Where is Wednesday's report?").await?;
    let context = std::collections::BTreeMap::from([
        (
            "automation_run".to_owned(),
            AdditionalContextEntry::new(
                "<heartbeat>Prepare Monday's report.</heartbeat>".to_owned(),
                AdditionalContextKind::Untrusted,
            ),
        ),
        (
            "heartbeat_instructions".to_owned(),
            AdditionalContextEntry::new(
                "Run the scheduled heartbeat.".to_owned(),
                AdditionalContextKind::Application,
            ),
        ),
    ]);
    test.codex
        .start_or_steer_turn(
            TurnInputRequest::user_input(Vec::new())
                .with_additional_context(context)
                .on_start(codex_core::TurnStartOptions {
                    turn_trigger: Some("automation_heartbeat_scheduled".to_owned()),
                    ..Default::default()
                }),
        )
        .await?;
    wait_for_event(&test.codex, |event| {
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;

    let requests = mock.requests();
    assert_eq!(requests.len(), 4);
    insta::assert_snapshot!(context_snapshot::format_request_history_snapshot(
        "A context-only heartbeat compacts mid-turn after an answered user question.",
        &requests,
        &ContextSnapshotOptions::default().rewrite_known_segments(),
    ));
    Ok(())
}

#[test_case::test_case(ExecCatalogRefresh::Hybrid; "hybrid mode")]
#[test_case::test_case(ExecCatalogRefresh::Metadata; "exec metadata refresh")]
#[test_case::test_case(ExecCatalogRefresh::DirectNamespaces; "direct namespace withdrawals")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn astra_async_compaction_preserves_exec_catalog(change: ExecCatalogRefresh) -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    use codex_models_manager::manager::RefreshStrategy;
    use core_test_support::responses::mount_models_once_with_etag;

    skip_if_no_network!(Ok(()));
    let (release_background, background_gate) = oneshot::channel();
    let (release_foreground, foreground_gate) = oneshot::channel();
    let direct = matches!(change, ExecCatalogRefresh::DirectNamespaces);
    let mut responses = vec![
        vec![compaction_chunk(
            /*gate*/ None,
            vec![
                ev_assistant_message("draft", "I drafted the launch notes."),
                ev_completed_with_tokens("draft-response", /*total_tokens*/ 70_000),
            ],
        )],
        vec![compaction_chunk(
            Some(background_gate),
            vec![
                compaction_output("ASYNC_LAUNCH_CHECKPOINT"),
                ev_completed_with_tokens("compact-response", /*total_tokens*/ 3_000),
            ],
        )],
        vec![
            compaction_chunk(
                /*gate*/ None,
                vec![
                    ev_response_created("team-response"),
                    ev_assistant_message("team-check", "I will check who is available."),
                ],
            ),
            compaction_chunk(
                Some(foreground_gate),
                vec![
                    ev_function_call_with_namespace("team", "collaboration", "list_agents", "{}"),
                    ev_completed_with_tokens("team-response", /*total_tokens*/ 75_000),
                ],
            ),
        ],
        vec![compaction_chunk(
            /*gate*/ None,
            vec![
                ev_assistant_message("answer", "I can finish the notes myself."),
                ev_completed_with_tokens("answer-response", /*total_tokens*/ 3_000),
            ],
        )],
    ];
    if direct {
        let done = |id| vec![compaction_chunk(/*gate*/ None, vec![ev_completed(id)])];
        responses.insert(0, done("initial"));
        responses.insert(3, done("maps"));
    }
    let (streaming, _completions) = start_streaming_sse_server(responses).await;
    let model_server = wiremock::MockServer::start().await;
    let mut catalog = bundled_models_response()?;
    let model = catalog
        .models
        .iter_mut()
        .find(|model| model.slug == "gpt-6-astra")
        .expect("bundled Astra model");
    model.tool_mode = Some(if direct {
        ToolMode::Direct
    } else {
        ToolMode::CodeModeOnly
    });
    model.supports_image_detail_original = false;
    mount_models_once_with_etag(&model_server, catalog.clone(), "\"exec-mode-v1\"").await;
    let model_catalog_url = format!("{}/models", model_server.uri());
    let (_config_server, test) = async_compaction_test(
        test_codex().with_config(claude_tools_on),
        streaming.uri(),
        vec![
            Feature::IncrementalTools,
            Feature::IncrementalExecTools,
            Feature::ViewImage,
        ],
        test_env().await?,
        move |config| {
            if direct {
                config.allow_persistent_dynamic_tool_updates = true;
                config
                    .features
                    .enable(Feature::DirectToolNamespaceUpdates)
                    .expect("enable direct tool namespace updates");
            }
            config
                .features
                .disable(Feature::UnifiedImageBudget)
                .expect("use the model's image detail capability");
            config.model_catalog = None;
            config.model_provider.model_catalog_url = Some(model_catalog_url.clone().into());
            config.code_mode.disable_in_process_fallback = true;
        },
    )
    .await?;
    test.codex.ensure_rollout_materialized().await;

    let collections =
        |names: &[&str]| {
            names.iter().map(|name| serde_json::from_value::<DynamicToolSpec>(json!({
            "type": "namespace", "name": name, "description": "Read a collection.",
            "tools": [{
                "type": "function", "name": "list", "description": "List the collection.",
                "inputSchema": {"type": "object", "properties": {}}
            }]
        }))).collect::<serde_json::Result<Vec<_>>>()
        };
    if direct {
        test.codex
            .replace_dynamic_tools(collections(&["old", "drafts", "books"])?)
            .await?;
        test.submit_text_turn("Connect the collections.").await?;
        test.codex
            .replace_dynamic_tools(collections(&["books"])?)
            .await?;
    }
    test.submit_text_turn("Draft the launch notes.").await?;
    let timeout = Duration::from_secs(/*secs*/ 20);
    tokio::time::timeout(
        timeout,
        streaming.wait_for_request_count(if direct { 3 } else { 2 }),
    )
    .await?;
    // Refresh the same model while the prepared result is still pending.
    let model = catalog
        .models
        .iter_mut()
        .find(|model| model.slug == "gpt-6-astra")
        .expect("bundled Astra model");
    match change {
        ExecCatalogRefresh::DirectNamespaces => {
            // Only books is in the rebuilt prefix. Maps is declared and withdrawn in
            // the suffix, and drafts reconnects while the old prefix is still visible.
            test.codex
                .replace_dynamic_tools(collections(&["maps"])?)
                .await?;
            test.submit_text_turn("Switch to maps.").await?;
            test.codex
                .replace_dynamic_tools(collections(&["drafts"])?)
                .await?;
        }
        ExecCatalogRefresh::Hybrid => model.tool_mode = Some(ToolMode::CodeMode),
        ExecCatalogRefresh::Metadata => {
            model.supports_image_detail_original = true;
            let messages = model
                .model_messages
                .get_or_insert_default()
                .tools
                .get_or_insert_default()
                .code_mode
                .get_or_insert_default();
            messages.exec.get_or_insert_default().description =
                Some("Previous exec instructions.".into());
            messages.mcp_typescript_preamble = Some("type PreviousResult = string;".into());
        }
    }
    mount_models_once_with_etag(&model_server, catalog.clone(), "\"exec-mode-v2\"").await;
    test.thread_manager
        .get_models_manager()
        .list_models(
            RefreshStrategy::Online,
            codex_core::test_support::default_http_client_factory(),
        )
        .await;
    test.codex
        .start_or_steer_turn(TurnInputRequest::user_input(vec![text(
            "Check who can finish the notes.",
        )]))
        .await?;
    tokio::time::timeout(
        timeout,
        streaming.wait_for_request_count(if direct { 5 } else { 3 }),
    )
    .await?;
    wait_for_event(&test.codex, |event| {
        matches!(event, EventMsg::ItemCompleted(event)
        if matches!(&event.item, TurnItem::AgentMessage(message) if message.id == "team-check"))
    })
    .await;
    release_background
        .send(())
        .expect("release background compaction");
    // Keep foreground work gated until the prepared result is available for optional adoption.
    tokio::time::timeout(
        timeout,
        test.codex.wait_for_background_compaction_for_test(),
    )
    .await?;
    release_foreground
        .send(())
        .expect("release foreground work");
    wait_for_event(&test.codex, |event| {
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;
    tokio::time::timeout(
        timeout,
        test.codex.wait_for_background_compaction_for_test(),
    )
    .await?;
    let requests = streaming
        .requests()
        .await
        .iter()
        .map(|body| serde_json::from_slice::<serde_json::Value>(body))
        .collect::<serde_json::Result<Vec<_>>>()?;
    assert_eq!(requests.len(), if direct { 6 } else { 4 });
    let history = test
        .codex
        .load_history(/*include_archived*/ false)
        .await?
        .items;
    let input = requests.last().expect("request after async compaction")["input"]
        .as_array()
        .expect("request input");
    let compaction = input
        .iter()
        .position(|item| item["encrypted_content"] == "ASYNC_LAUNCH_CHECKPOINT")
        .expect("prepared summary was adopted");
    let user = input
        .iter()
        .position(|item| {
            item["role"] == "user"
                && item["content"][0]["text"] == "Check who can finish the notes."
        })
        .expect("retained user message");
    let assistant = input
        .iter()
        .position(|item| {
            item["role"] == "assistant"
                && item["content"][0]["text"] == "I will check who is available."
        })
        .expect("retained assistant message");
    let call = input
        .iter()
        .position(|item| item["type"] == "function_call" && item["call_id"] == "team")
        .expect("retained tool call");
    let output = input
        .iter()
        .position(|item| item["type"] == "function_call_output" && item["call_id"] == "team")
        .expect("retained tool output");
    assert!(user < assistant && assistant < call && call < output);
    let (adoption_index, adopted) = history
        .windows(2)
        .enumerate()
        .find_map(|(index, pair)| match pair {
            [RolloutItem::Compacted(_), RolloutItem::WorldState(baseline)] if baseline.full => {
                Some((index, &baseline.state["top_level_tools"]))
            }
            _ => None,
        })
        .expect("adopted full checkpoint");
    let changed_hashes: &[&str] = match change {
        ExecCatalogRefresh::DirectNamespaces => {
            let saved = adopted["withdrawn"]
                .as_object()
                .expect("withdrawn namespaces");
            assert_eq!(
                saved.keys().map(String::as_str).collect::<Vec<_>>(),
                ["books", "maps"]
            );
            &["/withdrawn/books", "/withdrawn/maps"]
        }
        ExecCatalogRefresh::Hybrid => &["/functions.exec"],
        // `Read` shows images: the model's image detail capability is part of its definition.
        ExecCatalogRefresh::Metadata => &["/tools/functions.exec", "/exec/Tool: tools.Read"],
    };
    for path in changed_hashes {
        let live = history[..adoption_index]
            .iter()
            .rev()
            .find_map(|item| match item {
                RolloutItem::WorldState(patch) if !patch.full => {
                    patch.state.get("top_level_tools")?.pointer(path)
                }
                _ => None,
            })
            .and_then(serde_json::Value::as_str)
            .expect("live catalog update before adoption");
        assert_eq!(
            adopted.pointer(path).and_then(serde_json::Value::as_str),
            Some(live),
            "{path}"
        );
    }
    if direct {
        let declarations = |items: &[serde_json::Value]| {
            items
                .iter()
                .filter_map(|item| {
                    core_test_support::responses::namespace_child_tool(item, "drafts", "list")
                        .cloned()
                })
                .collect::<Vec<_>>()
        };
        let original_input = requests[0]["input"]
            .as_array()
            .expect("original request input");
        let original = declarations(original_input);
        assert_eq!(original.len(), 1);
        assert_eq!(
            declarations(input),
            original,
            "the first request after adoption needs the full drafts schema"
        );
        return Ok(());
    }
    let [before_adoption, after_adoption] = [&requests[2], &requests[3]].map(|request| {
        request["input"]
            .as_array()
            .expect("request input")
            .iter()
            .filter(|item| item["type"] == "additional_tools")
            .map(|item| item["tools"].clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(after_adoption, before_adoption);
    let (exec_positions, exec_declarations): (Vec<_>, Vec<_>) = input
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            core_test_support::responses::namespace_child_tool(item, "functions", "exec")
                .map(|declaration| (index, declaration))
        })
        .unzip();
    if matches!(change, ExecCatalogRefresh::Metadata) {
        let initial_exec = requests[0]["input"]
            .as_array()
            .expect("initial input")
            .iter()
            .find_map(|item| {
                core_test_support::responses::namespace_child_tool(item, "functions", "exec")
            })
            .expect("initial exec declaration");
        let live_exec = requests[2]["input"]
            .as_array()
            .expect("input before adoption")
            .iter()
            .rev()
            .find_map(|item| {
                core_test_support::responses::namespace_child_tool(item, "functions", "exec")
            })
            .expect("full exec refresh during background compaction");
        let live_description = live_exec["description"].as_str().expect("exec description");
        assert!(live_description.starts_with("Previous exec instructions."));
        assert!(
            live_description
                .split_once("### `Read`\n")
                .and_then(|(_, tool)| tool.split("\n### ").next())
                .is_some_and(|tool| tool.contains("detail?: \"high\" | \"original\""))
        );
        assert_eq!(exec_declarations, vec![initial_exec, live_exec]);
        assert!(
            exec_positions[0] < compaction
                && compaction < exec_positions[1]
                && exec_positions[1] < user
        );
        return Ok(());
    }
    assert_eq!(exec_declarations.len(), 2);
    assert_ne!(exec_declarations[0], exec_declarations[1]);
    assert!(
        exec_positions[0] < compaction
            && compaction < exec_positions[1]
            && exec_positions[1] < user
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn persistent_cost_budget_includes_native_workers_and_renews() -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));
    let server = start_mock_server().await;
    let test = super::super::current_time_reminder::with_sleep_clock(test_codex())
        .with_config(claude_tools_on)
        .with_config(|config| {
            configure_scenario_catalog(config);
            config
                .features
                .enable(Feature::Collab)
                .expect("enable agents");
            config
                .features
                .enable(Feature::MultiAgentV2)
                .expect("enable native V2");
            config.model_reasoning_effort = None;
            let model = config
                .model_catalog
                .as_mut()
                .expect("catalog")
                .models
                .iter_mut()
                .find(|model| Some(&model.slug) == config.model.as_ref())
                .expect("test model");
            model.default_reasoning_level = Some(ReasoningEffort::Persistent);
            model.tool_mode = Some(ToolMode::Direct);
            let messages = model.model_messages.get_or_insert_default();
            messages.persistent_instructions = Some("Check the balance.".into());
            messages.persistent_cost_budget = Some(
                serde_json::from_value(json!({
                    "initial_budget": 100_000,
                    "cost_per_second": 0.5,
                    "cost_per_prefill_token": 0.1,
                    "cost_per_decode_token": 0.2,
                    "refresh_interval_seconds": 43_200,
                }))
                .expect("cost budget"),
            );
        })
        .build_with_auto_env(&server)
        .await?;
    let mut root = ev_completed_with_tokens("root", /*total_tokens*/ 1_010);
    root["response"]["usage"]["input_tokens"] = json!(1_000);
    root["response"]["usage"]["output_tokens"] = json!(10);
    let mut worker = ev_completed_with_tokens("worker", /*total_tokens*/ 90);
    worker["response"]["usage"]["input_tokens"] = json!(40);
    worker["response"]["usage"]["output_tokens"] = json!(50);
    let mut check = ev_completed_with_tokens("check", /*total_tokens*/ 100);
    check["response"]["usage"]["input_tokens_details"] = json!({"cached_tokens": 25});
    let sleep = |id: &str, seconds: u64, usage| {
        let args = json!({"duration_ms": seconds * 1000});
        sse(vec![
            ev_function_call_with_namespace(id, "clock", "sleep", &args.to_string()),
            usage,
        ])
    };
    let requests = mount_sse_sequence(
        &server,
        vec![
            sleep("root", /*seconds*/ 60, root),
            sse(vec![
                ev_claude_tool_call(
                    "spawn",
                    "Agent",
                    &json!({
                        "description": "worker",
                        "name": "worker",
                        "prompt": "Check the report.",
                        "run_in_background": true
                    }),
                ),
                ev_function_call_with_namespace("wait", "collaboration", "wait_agent", "{}"),
                ev_completed("spawn"),
            ]),
            sleep("worker", /*seconds*/ 60, worker),
            sse(vec![ev_assistant_message("report", "Done."), check]),
            sleep("renew", 43_200 - 120, ev_completed("renew")),
            sse(vec![ev_completed("done")]),
            sse(vec![ev_completed("late")]),
        ],
    )
    .await;
    let mut children = test.thread_manager.subscribe_thread_created();
    test.submit_text_turn(
        "Wait a minute, delegate the report check, then wait until twelve hours have elapsed.",
    )
    .await?;
    // A delayed assignment from an older root turn must not pick up the latest balance.
    let worker_id = children.recv().await?;
    let worker = test.thread_manager.get_thread(worker_id).await?;
    wait_for_event(&worker, |event| matches!(event, EventMsg::TurnComplete(_))).await;
    let late = TurnInputRequest::user_input(vec![text("Finish the earlier task.")]).on_start(
        codex_core::TurnStartOptions {
            parent_turn_id: Some("previous-parent".into()),
            root_turn_id: Some("previous-root".into()),
            ..Default::default()
        },
    );
    worker.start_or_steer_turn(late).await?;
    wait_for_event(&worker, |event| matches!(event, EventMsg::TurnComplete(_))).await;
    let mut requests = requests.requests();
    let root_id = test.session_configured.thread_id.to_string();
    requests
        .sort_by_key(|request| request.header("thread-id").as_deref() != Some(root_id.as_str()));
    // Two minutes cost 60 for time, 12 for 60 decoded tokens and 7.5 for 75 uncached input tokens.
    insta::assert_snapshot!(context_snapshot::format_request_history_snapshot(
        "Root and worker share one balance and each gets a free opening prompt. The root renews after twelve hours.",
        &requests,
        &ContextSnapshotOptions::default().rewrite_known_segments(),
    ));
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn environment_status_flapping() -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    use core_test_support::responses::ev_function_call;

    skip_if_no_network!(Ok(()));
    let server = start_mock_server().await;
    let test = test_codex()
        .with_config(claude_tools_on)
        .with_config(|config| {
            configure_scenario_catalog(config);
            config.include_environment_context_time = false;
            for feature in [
                Feature::TruthfulEnvironmentStatus,
                Feature::DeferredExecutor,
            ] {
                assert!(config.features.enable(feature).is_ok());
            }
            for feature in [Feature::CodeMode, Feature::CodeModeOnly, Feature::ShellTool] {
                assert!(config.features.disable(feature).is_ok());
            }
        })
        .with_model_info_override("gpt-5.5", |model| model.defer_environment_context = false)
        .with_workspace_setup(|cwd, fs| async move {
            fs.write_file(
                &executor_path_uri(cwd.join("preview.png"))?,
                BASE64_STANDARD.decode(ONE_PIXEL_PNG_BASE64)?,
                Default::default(),
                /*sandbox*/ None,
            )
            .await?;
            Ok(())
        })
        .build_with_auto_env(&server)
        .await?;

    let mut pending = test.executor_environment().selection().clone();
    pending.config = EnvironmentConfigState::Pending;
    // Match the permission profile used by submit_turn_with_environments.
    let mut ready = environment_config_for_selection(&test.config, &pending);
    ready.permission_profile = PermissionProfileSnapshot::legacy(PermissionProfile::Disabled);

    let wait_args = json!({"environment_id": pending.environment_id}).to_string();
    // `Read` shows the image and takes an absolute path.
    let preview_path = test
        .workspace_path_uri("preview.png")?
        .inferred_native_path_string();
    let preview = |id: &str| {
        sse(vec![
            ev_claude_tool_call(id, "Read", &json!({ "file_path": preview_path })),
            ev_completed(id),
        ])
    };
    let replies = (1..=2)
        .flat_map(|turn| {
            let wait_id = format!("wait-{turn}");
            [
                preview(&format!("pending-{turn}")),
                sse(vec![
                    ev_function_call(&wait_id, "wait_for_environment", &wait_args),
                    ev_completed(&wait_id),
                ]),
                preview(&format!("ready-{turn}")),
                sse(vec![ev_completed(&format!("done-{turn}"))]),
            ]
        })
        .collect();
    let mock = mount_sse_sequence(&server, replies).await;

    for _ in 0..2 {
        // Only finish startup once the model has seen the pending tool result.
        let pending_result = mock.requests().len() + 1;
        tokio::try_join!(
            test.submit_turn_with_environments("Show me the preview.", Some(vec![pending.clone()])),
            async {
                tokio::time::timeout(
                    Duration::from_secs(/*secs*/ 10),
                    mock.wait_for_request(pending_result),
                )
                .await?;
                test.codex
                    .environment_ready(&pending, ready.clone())
                    .await?;
                Ok::<(), anyhow::Error>(())
            }
        )?;
    }

    let requests = mock.requests();
    assert_eq!(requests.len(), 8);
    let labels = ["pending", "first attempt", "ready", "retry"];
    let entries = requests
        .iter()
        .zip(labels.into_iter().cycle())
        .map(|(request, label)| SnapshotEntry::captured(request).labeled(label))
        .collect::<Vec<_>>();
    let snapshot = context_snapshot::format_context_snapshot(
        "One workspace goes pending → ready → pending → ready. Each turn retries the same image after waiting for startup.",
        &entries,
        &ContextSnapshotOptions::default()
            .rewrite_known_segments()
            .preserve_environment_context()
            .normalize_environment_id(&pending.environment_id),
    )
    .replace(&format!("`{}`", pending.environment_id), "`<ENVIRONMENT>`")
    .replace(&preview_path, "<CWD>/preview.png");
    insta::assert_snapshot!(snapshot);
    Ok(())
}

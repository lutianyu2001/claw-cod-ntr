// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::skip_if_no_network;
use pretty_assertions::assert_eq;
use serde_json::json;

#[tokio::test]
async fn agent_plugin_hook_requires_approval_and_writes_to_isolated_data() -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));

    let server = start_mock_server().await;
    let mut turns = Vec::new();
    for id in ["before", "after"] {
        turns.push(sse(vec![
            ev_response_created(&format!("call-{id}")),
            ev_function_call(id, "Bash", r#"{"command":"echo ok"}"#),
            ev_completed(&format!("call-{id}")),
        ]));
        turns.push(sse(vec![
            ev_response_created(&format!("done-{id}")),
            ev_assistant_message(&format!("msg-{id}"), "done"),
            ev_completed(&format!("done-{id}")),
        ]));
    }
    let _responses = mount_sse_sequence(&server, turns).await;
    let home = Arc::new(TempDir::new()?);
    let root = home.path().join("plugins/cache/test/sample/local");
    fs::create_dir_all(root.join(".codex-plugin"))?;
    fs::write(
        root.join("plugin.json"),
        serde_json::to_vec(&json!({
            "$schema": codex_utils_plugins::AGENT_PLUGIN_SCHEMA_URI,
            "name": "sample",
            "extensions": {"com.openai": {"hooks": "./.codex-plugin/hooks.json"}},
        }))?,
    )?;
    // WINDOWS-REMNANT
    let python = if cfg!(windows) { "python" } else { "python3" };
    fs::write(
        root.join(".codex-plugin/hooks.json"),
        serde_json::to_vec(&json!({
            "hooks": {"PreToolUse": [{"matcher": "^Bash$", "hooks": [{
                "type": "command",
                "command": format!(r#"{python} -I -S "${{PLUGIN_ROOT}}/record.py""#),
            }]}]},
        }))?,
    )?;
    fs::write(
        root.join("record.py"),
        r#"import json, os, sys
from pathlib import Path
with (Path(os.environ["PLUGIN_DATA"]) / "calls").open("a", encoding="utf-8") as log:
    print(json.load(sys.stdin)["tool_use_id"], file=log)
print("{}")
"#,
    )?;
    fs::write(
        home.path().join("config.toml"),
        "[features]\nplugins = true\nhooks = true\n[plugins.\"sample@test\"]\nenabled = true\n",
    )?;
    let test = test_codex()
        .with_config(claude_tools_on)
        .with_home(Arc::clone(&home))
        .build(&server)
        .await?;
    let hooks = test.codex.list_hooks().hooks;
    assert_eq!(hooks.len(), 1);
    assert_eq!(hooks[0].trust_status, HookTrustStatus::Untrusted);
    let data_root = fs::read_dir(home.path().join("plugins/data/agent-plugins"))?
        .next()
        .context("isolated data directory for hooks-only plugin")??
        .path();
    let log = data_root.join("calls");
    test.submit_turn_with_permission_profile("before approval", PermissionProfile::Disabled)
        .await?;
    assert!(!log.exists(), "the unapproved hook must not run");

    let current = test.codex.config().await;
    let mut approved = (*current).clone();
    trust_hooks(&mut approved, hooks);
    assert_eq!(
        test.codex.refresh_runtime_config(current, approved).await,
        ConfigRefreshOutcome::Published
    );
    test.submit_turn_with_permission_profile("after approval", PermissionProfile::Disabled)
        .await?;
    assert_eq!(
        fs::read_to_string(log)?.lines().collect::<Vec<_>>(),
        vec!["after"]
    );
    Ok(())
}

/// A pending `Write` (or a patch `Bash` hands to `apply_patch`) in a code-mode cell keeps its
/// arguments out of the conversation until its `PreToolUse` hook has answered.
// WINDOWS-REMNANT
#[cfg_attr(windows, ignore = "no Bash on Windows")]
#[test_case::test_case(false, PendingPatchCall::Direct; "allowed patch")]
#[test_case::test_case(true, PendingPatchCall::Direct; "denied patch")]
#[test_case::test_case(true, PendingPatchCall::Shell; "denied indirect patch")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pending_patch_omits_arguments_before_hook_result(
    deny: bool,
    patch_call: PendingPatchCall,
) -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));
    let reason = "sensitive patch denied";
    let disk_value = "private_value_from_workspace_357";
    // The direct patch is a `Write` call, which a hook matches by that name; the indirect
    // one is a patch `Bash` hands to `apply_patch`, whose hook keeps that name.
    let script = r#"
const value = (await tools.Bash({command: "cat private.txt"})).stdout.trim();
text("harmless-before");
notify("harmless-notification");
const patch = tools.Write({file_path: "result.txt", content: value + "\n"});
yield_control();
try { await patch; } catch (error) { text(String(error)); }
text("harmless-after");
"#;
    let (script, matcher) = match patch_call {
        PendingPatchCall::Direct => (script.to_string(), "^Write$"),
        PendingPatchCall::Shell => (
            script.replace(
                r#"tools.Write({file_path: "result.txt", content: value + "\n"})"#,
                r#"tools.Bash({command: "apply_patch <<'PATCH'\n*** Begin Patch\n*** Add File: result.txt\n+" + value + "\n*** End Patch\nPATCH"})"#,
            ),
            "^apply_patch$",
        ),
    };
    let (complete, held) = oneshot::channel();
    let (server, _) = start_streaming_sse_server(vec![
        vec![
            StreamingSseChunk {
                gate: None,
                body: sse(vec![ev_custom_tool_call("start-cell", "exec", &script)]),
            },
            StreamingSseChunk {
                gate: Some(held),
                body: sse(vec![ev_completed("r1")]),
            },
        ],
        vec![StreamingSseChunk {
            gate: None,
            body: sse(vec![
                ev_function_call(
                    "wait-cell",
                    "wait",
                    r#"{"cell_id":"1","yield_time_ms":30000}"#,
                ),
                ev_completed("r2"),
            ]),
        }],
        vec![StreamingSseChunk {
            gate: None,
            body: sse(vec![ev_completed("r3")]),
        }],
    ])
    .await;

    let gate = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let port = gate.local_addr()?.port();
    let test = test_codex()
        .with_model("test-gpt-5.1-codex")
        .with_pre_build_hook(move |home| {
            let script = home.join("pending_hook.py");
            fs::write(
                &script,
                format!(
                    r#"import json, socket, sys
from pathlib import Path
payload = json.load(sys.stdin)
with Path(__file__).with_name("pre_tool_use_hook_log.jsonl").open("a", encoding="utf8") as log:
    print(json.dumps(payload), file=log)
with socket.create_connection(("127.0.0.1", {port})) as gate:
    gate.recv(1)
if {deny_flag}:
    sys.stderr.write("sensitive patch denied")
    sys.exit(2)
"#,
                    deny_flag = u8::from(deny)
                ),
            )
            .expect("write pending hook");
            fs::write(
                home.join("hooks.json"),
                json!({"hooks": {"PreToolUse": [{
                    "matcher": matcher, "hooks": [{"type": "command",
                        "command": format!("python3 -I -S \"{}\"", script.display())}]
                }]}})
                .to_string(),
            )
            .expect("write hook config");
        })
        .with_config(|config| {
            claude_tools_on(config);
            let _ = config.features.enable(Feature::CodeMode);
            let _ = config.features.enable(Feature::ExecutedToolCallMetadata);
            trust_discovered_hooks(config);
        })
        .build_with_streaming_server(&server)
        .await?;
    fs::write(test.workspace_path("private.txt"), disk_value)?;
    // The hook must have consumed the patch before the provider can ask again.
    // Keep it blocked until the yielded status reaches the provider.
    let pending = async {
        let (hook, _) = timeout(Duration::from_secs(10), gate.accept()).await??;
        complete.send(()).expect("release first response");
        timeout(
            Duration::from_secs(10),
            server.wait_for_request_count(/*count*/ 2),
        )
        .await?;
        drop(hook);
        Ok::<_, anyhow::Error>(())
    };
    tokio::try_join!(test.submit_turn("Copy the file with a patch."), pending)?;

    let patch = format!("*** Begin Patch\n*** Add File: result.txt\n+{disk_value}\n*** End Patch");
    let hooks = read_pre_tool_use_hook_inputs(test.codex_home_path())?;
    assert_eq!(hooks.len(), 1);
    match patch_call {
        PendingPatchCall::Direct => {
            assert_eq!(hooks[0]["tool_name"], "Write");
            assert_eq!(hooks[0]["tool_input"]["content"], format!("{disk_value}\n"));
        }
        PendingPatchCall::Shell => {
            assert_eq!(hooks[0]["tool_name"], "apply_patch");
            assert_eq!(hooks[0]["tool_input"]["command"], patch);
        }
    }
    let requests = server
        .requests()
        .await
        .iter()
        .map(|body| serde_json::from_slice::<Value>(body))
        .collect::<serde_json::Result<Vec<_>>>()?;
    server.shutdown().await;
    assert_eq!(requests.len(), 3);
    let pending = requests[1]["input"].as_array().expect("pending input");
    let completed = requests[2]["input"].as_array().expect("completed input");
    let status = code_mode_custom_tool_output_text(
        pending
            .iter()
            .find(|item| {
                item["type"] == "custom_tool_call_output" && item["call_id"] == "start-cell"
            })
            .expect("pending cell output"),
    );
    assert!(
        status.contains("cell ID 1") && status.contains("harmless-before"),
        "{status}"
    );
    assert!(
        pending
            .iter()
            .any(|item| item["type"] == "custom_tool_call_output"
                && item["output"].to_string().contains("harmless-notification"))
    );
    let result = code_mode_custom_tool_output_text(
        completed
            .iter()
            .find(|item| item["type"] == "function_call_output" && item["call_id"] == "wait-cell")
            .expect("wait output"),
    );
    assert!(result.contains("harmless-after"), "{result}");
    assert!(!serde_json::to_string(&requests)?.contains(disk_value));
    for items in [pending, completed] {
        assert_eq!(
            items
                .iter()
                .find(|item| item["type"] == "custom_tool_call" && item["call_id"] == "start-cell")
                .expect("original cell")["input"],
            script
        );
    }
    let calls: Vec<_> = completed
        .iter()
        .filter_map(|item| {
            item["internal_chat_message_metadata_passthrough"]["executed_tool_calls"].as_array()
        })
        .flatten()
        .collect();
    assert_eq!(calls.len(), 2);
    assert_eq!(
        calls[1]["name"],
        match patch_call {
            PendingPatchCall::Direct => "Write",
            PendingPatchCall::Shell => "Bash",
        }
    );
    assert!(
        calls
            .iter()
            .all(|call| call["arguments"]["_codex_executed_tool_call_truncated"]["max_bytes"] == 0)
    );
    if deny {
        assert!(result.contains(reason), "{result}");
        assert!(!test.workspace_path("result.txt").exists());
    } else {
        assert_eq!(
            fs::read_to_string(test.workspace_path("result.txt"))?.trim_end(),
            disk_value
        );
    }
    Ok(())
}

/// A background `Agent`, which stands for `spawn_agent`: the input its first turn was started
/// with is still pending after a hook of that turn was cancelled, and the next turn sends it.
#[test_case::test_case(false; "cancel before sending")]
#[test_case::test_case(true; "cancel after the provider responds")]
#[tokio::test]
async fn cancelled_hook_keeps_the_childs_pending_input(after_send: bool) -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));
    const SPAWN_ID: &str = "resp_11111111111111111111111111111111";
    let server = start_mock_server().await;
    let spawn = sse(vec![
        ev_response_created(SPAWN_ID),
        // A background agent, so that the parent's turn goes on while the child is held.
        core_test_support::claude_tools::ev_claude_tool_call(
            "spawn-worker",
            "Agent",
            &json!({
                "description": "worker",
                "name": "worker",
                "prompt": "Review the change.",
                "run_in_background": true,
            }),
        ),
        ev_completed(SPAWN_ID),
    ]);
    let mut bodies = vec![spawn, responses::sse_completed("resp_parent")];
    if after_send {
        bodies.push(responses::sse_completed("resp_interrupted"));
    }
    bodies.push(responses::sse_completed("resp_child"));
    let requests = mount_sse_sequence(&server, bodies).await;
    let gate = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let port = gate.local_addr()?.port();
    let test = test_codex()
        .with_pre_build_hook(move |home| {
            let block_when = |condition: &str| {
                let command = format!(
                    r#"python3 -c 'import json, socket, sys; json.load(sys.stdin).{condition} and socket.create_connection(("127.0.0.1", {port})).recv(1)'"#
                );
                json!([{"hooks": [{"type": "command", "command": command, "async": false}]}])
            };
            let hooks = json!({"hooks": {
                "PreModelRequest": block_when(r#"get("agent_id")"#),
                "PostModelRequest": block_when(r#"get("response_id") == "resp_interrupted""#),
            }});
            fs::write(home.join("hooks.json"), hooks.to_string()).expect("write hook config");
        })
        .with_model_info_override("test-gpt-5.1-codex", |model| {
            model.multi_agent_version = Some(MultiAgentVersion::V2);
        })
        .with_config(move |config| {
            claude_tools_on(config);
            trust_discovered_hooks(config);
            config.model_provider.include_internal_metadata = true;
            for feature in [Feature::Collab, Feature::MultiAgentV2] {
                config.features.enable(feature).expect("enable multi-agent");
            }
            config.response_process_mode = ResponseProcessMode::AfterCompleteResponse;
            config
                .features
                .disable(Feature::WakeOnAgentMessages)
                .expect("queue reports");
        })
        // The socket-gated command hooks execute on the host.
        .build(&server)
        .await?;
    let mut created = test.thread_manager.subscribe_thread_created();
    test.submit_turn("Spawn a worker.").await?;
    let child_id = timeout(Duration::from_secs(10), created.recv()).await??;
    let child = test.thread_manager.get_thread(child_id).await?;
    // The child is held in PreModelRequest until the parent has sent its follow-up.
    timeout(
        Duration::from_secs(10),
        requests.wait_for_request(/*index*/ 1),
    )
    .await?;
    if after_send {
        drop(timeout(Duration::from_secs(10), gate.accept()).await??);
    }
    let (held_hook, _) = timeout(Duration::from_secs(10), gate.accept()).await??;
    child.submit(Op::Interrupt).await?;
    wait_for_event(&child, |event| matches!(event, EventMsg::TurnAborted(_))).await;
    drop(held_hook);
    assert_eq!(requests.requests().len(), if after_send { 3 } else { 2 });

    child
        .start_turn_if_idle(TurnInputRequest::user_input(vec![UserInput::Text {
            text: "Continue the review.".into(),
            text_elements: Vec::new(),
        }]))
        .await?;
    drop(timeout(Duration::from_secs(10), gate.accept()).await??);
    wait_for_successful_turn(&child).await;
    let request = requests.last_request().expect("resumed child request");
    assert_eq!(request.inputs_of_type("agent_message").len(), 1);
    responses::assert_predecessors(&request.body_json(), Some(&[SPAWN_ID]))?;
    child.shutdown_and_wait().await?;
    test.codex.shutdown_and_wait().await?;
    Ok(())
}

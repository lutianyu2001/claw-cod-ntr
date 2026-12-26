// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_bash_call_with_args;
use pretty_assertions::assert_eq;
use test_case::test_case;

/// The hooks of a `Bash` call that asks to leave the sandbox get the directory the command
/// runs in, and the `PermissionRequest` hook gets the request as `Bash` names it.
#[test_case("allow"; "default")]
#[test_case("deny"; "permission_denied")]
#[test_case("rewrite"; "rewritten")]
#[tokio::test]
async fn command_hooks_keep_execution_cwd(mode: &'static str) -> Result<()> {
    use codex_protocol::protocol::TurnEnvironmentRequests;

    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));
    let server = start_mock_server().await;
    let test = test_codex()
        .with_pre_build_hook(move |home| {
            let script = format!(
                r#"import json
from pathlib import Path
import sys

payload = json.load(sys.stdin)
payload['process_cwd'] = str(Path.cwd())
with Path({log_path:?}).open('a', encoding='utf-8') as log:
    log.write(json.dumps(payload) + '\n')
event = payload['hook_event_name']
if event == 'PermissionRequest':
    print(json.dumps({{'hookSpecificOutput': {{'hookEventName': event, 'decision': {{
        'behavior': 'deny' if {mode:?} == 'deny' else 'allow', 'message': 'cwd test denied'
    }}}}}}))
elif event == 'PreToolUse' and {mode:?} == 'rewrite':
    print(json.dumps({{'hookSpecificOutput': {{'hookEventName': event,
        'permissionDecision': 'allow',
        'updatedInput': {{
            'command': 'cat rewritten-marker.txt', 'dangerouslyDisableSandbox': True
        }}
    }}}}))
"#,
                log_path = home.join("tool_cwd_hook_log.jsonl").to_string_lossy()
            );
            let script_path = home.join("tool_cwd_hook.py");
            fs::write(&script_path, script).expect("write hook recorder");
            let group = json!([{"matcher": "^Bash$", "hooks": [{
                "type": "command", "command": format!("python3 {}", script_path.display()),
            }]}]);
            fs::write(
                home.join("hooks.json"),
                json!({"hooks": {
                    "PreToolUse": group, "PermissionRequest": group, "PostToolUse": group,
                }})
                .to_string(),
            )
            .expect("write hook configuration");
        })
        .with_config(|config| {
            claude_tools_on(config);
            trust_discovered_hooks(config);
        })
        .build_with_remote_and_local_env(&server)
        .await?;
    let remote = test.executor_environment().environment().is_remote();
    // Remote command paths never replace the host cwd in hook input.
    let local_hook_directory = TempDir::new()?;
    let mut environments = vec![test.executor_environment().request()];
    let hook_cwd = if remote {
        let cwd = AbsolutePathBuf::try_from(local_hook_directory.path())?;
        environments.push(core_test_support::test_codex::local_request(cwd.clone()));
        cwd
    } else {
        test.config.cwd.clone()
    };
    let root = test.executor_environment().selection().cwd.clone();
    for filename in ["cwd-marker.txt", "rewritten-marker.txt"] {
        test.fs()
            .write_file(
                &root.join(filename)?,
                format!("root:{filename}").into_bytes(),
                Default::default(),
                /*sandbox*/ None,
            )
            .await?;
    }
    let command = "cat cwd-marker.txt";
    // Leaving the sandbox is what the approval is asked for.
    let args = json!({"command": command, "dangerouslyDisableSandbox": true});
    let call_id = "command-cwd";
    let responses = mount_sse_sequence(
        &server,
        vec![
            sse(vec![
                ev_response_created("resp-1"),
                ev_bash_call_with_args(call_id, &args),
                ev_completed("resp-1"),
            ]),
            sse(vec![
                ev_response_created("resp-2"),
                ev_assistant_message("msg-1", "done"),
                ev_completed("resp-2"),
            ]),
        ],
    )
    .await;
    let (sandbox_policy, permission_profile) =
        turn_permission_fields(PermissionProfile::read_only(), test.config.cwd.as_path());
    test.codex
        .start_or_steer_turn(
            TurnInputRequest::user_input(vec![UserInput::Text {
                text: "run the command".into(),
                text_elements: Vec::new(),
            }])
            .with_thread_settings(ThreadSettingsOverrides {
                environments: Some(TurnEnvironmentRequests::new(
                    test.config.cwd.clone(),
                    environments,
                )),
                approval_policy: Some(AskForApproval::OnRequest),
                sandbox_policy: Some(sandbox_policy),
                permission_profile,
                ..Default::default()
            }),
        )
        .await?;
    wait_for_event(&test.codex, |event| {
        assert!(
            !matches!(event, EventMsg::ExecApprovalRequest(_)),
            "hook should decide approval"
        );
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;
    let host_process_cwd = dunce::canonicalize(&hook_cwd)?
        .to_string_lossy()
        .into_owned();
    let expected_hook_cwd = if remote {
        host_process_cwd.clone()
    } else {
        root.inferred_native_path_string()
    };
    let inputs: Vec<Value> =
        fs::read_to_string(test.codex_home_path().join("tool_cwd_hook_log.jsonl"))?
            .lines()
            .map(serde_json::from_str)
            .collect::<std::result::Result<_, _>>()?;
    // The input the command ran with: the call's own, or the one the hook put in its place.
    let (executed_command, executed_input) = if mode == "rewrite" {
        (
            "cat rewritten-marker.txt",
            json!({"command": "cat rewritten-marker.txt", "dangerouslyDisableSandbox": true}),
        )
    } else {
        (command, args.clone())
    };
    let mut expected = vec![
        json!({
            "event": "PreToolUse", "tool_name": "Bash", "cwd": expected_hook_cwd,
            "process_cwd": host_process_cwd, "tool_input": args,
        }),
        json!({
            "event": "PermissionRequest", "tool_name": "Bash", "cwd": expected_hook_cwd,
            "process_cwd": host_process_cwd,
            "tool_input": {"command": executed_command, "dangerouslyDisableSandbox": true},
        }),
    ];
    if mode != "deny" {
        expected.push(json!({
            "event": "PostToolUse", "tool_name": "Bash", "cwd": expected_hook_cwd,
            "process_cwd": host_process_cwd, "tool_input": executed_input,
        }));
    }
    assert_eq!(
        inputs
            .iter()
            .map(|input| json!({
                "event": input["hook_event_name"], "tool_name": input["tool_name"], "cwd": input["cwd"],
                "process_cwd": input["process_cwd"], "tool_input": input["tool_input"],
            }))
            .collect::<Vec<_>>(),
        expected
    );
    let requests = responses.requests();
    let output = requests
        .last()
        .context("final model request")?
        .function_call_output(call_id);
    let output = output["output"].as_str().context("command result")?;
    if mode == "deny" {
        assert!(output.contains("cwd test denied"), "{output}");
    } else {
        let filename = if mode == "rewrite" {
            "rewritten-marker.txt"
        } else {
            "cwd-marker.txt"
        };
        assert!(output.contains(&format!("root:{filename}")), "{output}");
        assert_eq!(
            inputs.last().context("completion hook input")?["tool_use_id"],
            call_id
        );
    }
    Ok(())
}

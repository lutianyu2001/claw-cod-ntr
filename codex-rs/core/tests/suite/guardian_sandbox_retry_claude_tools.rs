// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_bash_call;
use pretty_assertions::assert_eq;
use serde_json::json;
use test_case::test_case;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guardian_rechecks_unsandboxed_retry_after_sandboxed_approval() -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    check_guardian_retry(/*allow_retry*/ false).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guardian_approved_retry_runs_without_the_sandbox() -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    check_guardian_retry(/*allow_retry*/ true).await
}

/// The model's turn: a `Bash` call, which stands for `exec_command` and asks for no
/// permissions of its own.
fn bash_command() -> String {
    sse(vec![
        ev_bash_call("sandbox-retry", "touch marker"),
        ev_completed("parent-command"),
    ])
}

async fn check_guardian_retry(allow_retry: bool) -> Result<()> {
    let server = start_mock_server().await;
    let (exec_server_url, stop_executor, executor) = deny_first_launch(Retry::Approve).await?;
    let responses = mount_sse_sequence(
        &server,
        vec![
            bash_command(),
            sse(vec![
                ev_assistant_message("initial-review", r#"{"outcome":"allow"}"#),
                ev_completed("initial-review"),
            ]),
            sse(vec![
                ev_assistant_message(
                    "retry-review",
                    if allow_retry {
                        r#"{"outcome":"allow"}"#
                    } else {
                        r#"{"outcome":"deny","rationale":"The unsandboxed retry is not authorized."}"#
                    },
                ),
                ev_completed("retry-review"),
            ]),
            sse(vec![ev_completed("parent-done")]),
        ],
    )
    .await;
    let test = test_codex()
        .with_exec_server_url(exec_server_url)
        .with_config(|config| {
            claude_tools_on(config);
            configure_sandbox_retry(config);
            config.approvals_reviewer = ApprovalsReviewer::AutoReview;
            config
                .features
                .disable(Feature::GuardianV2)
                .expect("synchronous Guardian reviews");
        })
        // The fake executor supplies the denial on every host, including remote-test CI.
        .build(&server)
        .await?;
    test.start_text_turn("Run the command with limited permissions.")
        .await?;
    // The exit watcher can publish the command result after the turn ends.
    let mut turn_complete = false;
    let mut command_complete = false;
    let mut items = Vec::new();
    wait_for_event(&test.codex, |event| {
        match event {
            EventMsg::ItemStarted(ItemStartedEvent {
                item: TurnItem::CommandExecution(item),
                ..
            })
            | EventMsg::ItemCompleted(ItemCompletedEvent {
                item: TurnItem::CommandExecution(item),
                ..
            }) => {
                assert_eq!(item.id, "sandbox-retry");
                command_complete |= matches!(event, EventMsg::ItemCompleted(_));
                items.push(item.clone());
            }
            EventMsg::TurnComplete(_) => turn_complete = true,
            _ => {}
        }
        turn_complete && command_complete
    })
    .await;
    let [start, end] = items.as_slice() else {
        anyhow::bail!("expected one start and completion: {items:?}");
    };
    assert!(start.process_id.is_some());
    assert_eq!(start.process_id, end.process_id);
    assert_eq!(start.status, CommandExecutionStatus::InProgress);
    stop_executor.send(()).expect("executor still serving");
    let outcome = (
        executor.await?,
        end.status,
        end.exit_code,
        end.aggregated_output.as_deref(),
    );
    let output = responses
        .function_call_output_text("sandbox-retry")
        .context("tool result")?;
    if allow_retry {
        assert_eq!(
            outcome,
            (
                2,
                CommandExecutionStatus::Completed,
                Some(0),
                Some("retried")
            )
        );
    } else {
        assert_eq!(end.sandbox_type, Some(SandboxType::MacosSeatbelt));
        assert_eq!(
            outcome,
            (
                1,
                CommandExecutionStatus::Failed,
                Some(1),
                Some("Command denied by sandbox")
            )
        );
        assert!(
            output.contains("The unsandboxed retry is not authorized."),
            "{output}"
        );
    }

    let requests = responses.requests();
    let actions = requests
        .iter()
        .filter(|request| request.body_json()["client_metadata"]["x-openai-subagent"] == "guardian")
        .map(|request| {
            let text = request.message_input_texts("user").join("\n");
            let (_, action) = text
                .rsplit_once("Planned action JSON:\n")
                .context("planned action")?;
            let (action, _) = action
                .split_once("\n>>> APPROVAL REQUEST END")
                .context("end of planned action")?;
            Ok(serde_json::from_str::<Value>(action)?)
        })
        .collect::<Result<Vec<_>>>()?;
    // The reviewer sees the command of the runtime `Bash` delegates to, in a login shell.
    let action = json!({
        "tool": "exec_command", "command": ["/bin/zsh", "-lc", "touch marker"],
        "environment_id": codex_exec_server::REMOTE_ENVIRONMENT_ID,
        "cwd": test.config.cwd.to_string_lossy(), "tty": false,
        "sandbox_permissions": "use_default",
    });
    let mut retry = action.clone();
    retry["sandbox_permissions"] = json!("require_escalated");
    assert_eq!(actions, vec![action, retry]);
    Ok(())
}

#[test_case(Retry::Decline; "decline_escalation_after_session_approval")]
#[test_case(Retry::InterruptLaunch(Arc::default()); "stop_during_launch")]
#[test_case(Retry::LaunchFailure; "failed_launch")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sandbox_retry_after_user_approval(outcome: Retry) -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    let server = start_mock_server().await;
    let (url, stop, executor) = deny_first_launch(outcome.clone()).await?;
    mount_sse_once(&server, bash_command()).await;
    let test = test_codex()
        .with_exec_server_url(url)
        .with_config(|config| {
            claude_tools_on(config);
            configure_sandbox_retry(config);
        })
        .build(&server)
        .await?;
    test.start_text_turn("Run the command.").await?;

    let prompt = async || {
        wait_for_event_match(&test.codex, |event| match event {
            EventMsg::ExecApprovalRequest(request) => Some(request.clone()),
            _ => None,
        })
        .await
    };
    let first = prompt().await;
    let reply = async |id, decision| {
        test.codex
            .submit(Op::ExecApproval {
                id,
                turn_id: Some(first.turn_id.clone()),
                decision,
            })
            .await
    };
    reply(
        first.effective_approval_id(),
        ReviewDecision::ApprovedForSession,
    )
    .await?;
    let retry = prompt().await;
    assert_eq!(retry.call_id, first.call_id);
    assert_ne!(retry.effective_approval_id(), first.effective_approval_id());
    let interrupted = matches!(outcome, Retry::InterruptLaunch(_));
    if !interrupted {
        mount_sse_once(&server, sse(vec![ev_completed("done")])).await;
    }
    let expected_starts = if matches!(outcome, Retry::Decline) {
        // A late reply to the first prompt cannot approve the retry.
        reply(first.effective_approval_id(), ReviewDecision::Approved).await?;
        reply(
            retry.effective_approval_id(),
            ReviewDecision::denied("stay sandboxed"),
        )
        .await?;
        1
    } else {
        reply(retry.effective_approval_id(), ReviewDecision::Approved).await?;
        if let Retry::InterruptLaunch(started) = outcome {
            tokio::time::timeout(STARTUP_TIMEOUT, started.notified()).await?;
            test.codex.submit(Op::Interrupt).await?;
        }
        2
    };
    // Like any other command, the result can reach history after TurnAborted.
    let mut ended = false;
    let mut results = Vec::new();
    wait_for_event(&test.codex, |event| {
        match event {
            EventMsg::ItemCompleted(ItemCompletedEvent {
                item: TurnItem::CommandExecution(item),
                ..
            }) => {
                assert_eq!(item.id, first.call_id);
                results.push((item.status, item.exit_code, item.aggregated_output.clone()));
            }
            EventMsg::TurnAborted(_) | EventMsg::TurnComplete(_) => {
                assert_eq!(matches!(event, EventMsg::TurnAborted(_)), interrupted);
                ended = true;
            }
            _ => {}
        }
        ended && !results.is_empty()
    })
    .await;
    stop.send(()).expect("executor still serving");
    assert_eq!(executor.await?, expected_starts);
    assert_eq!(
        results,
        [(
            CommandExecutionStatus::Failed,
            Some(1),
            Some("Command denied by sandbox".to_string()),
        )]
    );
    Ok(())
}

// WINDOWS-REMNANT
#[cfg(not(target_os = "windows"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn permission_hook_reviews_the_escalated_action() -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    let server = start_mock_server().await;
    let (url, stop, executor) = deny_first_launch(Retry::Approve).await?;
    let _responses = mount_sse_sequence(
        &server,
        vec![bash_command(), sse(vec![ev_completed("done")])],
    )
    .await;
    let test = test_codex()
        .with_exec_server_url(url)
        .with_pre_build_hook(|home| {
            super::super::super::hooks::install_allow_permission_request_hook(home)
                .expect("allow hook");
        })
        .with_config(|config| {
            claude_tools_on(config);
            configure_sandbox_retry(config);
            core_test_support::hooks::trust_discovered_hooks(config);
        })
        .build(&server)
        .await?;
    test.submit_text_turn("Run the command.").await?;
    stop.send(()).expect("executor still serving");
    let starts = executor.await?;
    let inputs =
        super::super::super::hooks::read_permission_request_hook_inputs(test.codex_home_path())?;
    assert_eq!(
        inputs
            .iter()
            .map(|input| &input["tool_input"])
            .collect::<Vec<_>>(),
        vec![
            &json!({"command":"touch marker"}),
            // The retry outside the sandbox, as `Bash` names it.
            &json!({"command":"touch marker", "dangerouslyDisableSandbox": true}),
        ]
    );
    assert_eq!(starts, 2);
    Ok(())
}

// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_bash_call;
use pretty_assertions::assert_eq;

/// A dangerous command `Bash` is asked to run waits for the user's approval under a granular
/// policy that turns the other prompts off, and an approved one keeps the turn's sandbox.
#[test_case::test_case(PermissionProfile::workspace_write(), ReviewDecision::Approved, false; "approved_with_write_access")]
#[test_case::test_case(PermissionProfile::read_only(), ReviewDecision::Approved, true; "approval_preserves_read_only_sandbox")]
#[test_case::test_case(PermissionProfile::workspace_write(), ReviewDecision::denied("rejected by user"), true; "user_can_deny")]
#[tokio::test]
async fn granular_dangerous_command_approval_preserves_permissions(
    permission_profile: PermissionProfile,
    decision: ReviewDecision,
    sentinel_survives: bool,
) -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_target_windows!(Ok(()), "uses a POSIX shell command fixture");

    let harness =
        TestCodexHarness::with_auto_env_builder(test_codex().with_config(move |config| {
            claude_tools_on(config);
            config.permissions.approval_policy =
                Constrained::allow_any(AskForApproval::Granular(GranularApprovalConfig {
                    sandbox_approval: false,
                    rules: false,
                    skill_approval: false,
                    request_permissions: true,
                    mcp_elicitations: true,
                }));
            config
                .permissions
                .set_permission_profile(permission_profile)
                .unwrap();
            config.approvals_reviewer = ApprovalsReviewer::User;
        }))
        .await?;
    let test = harness.test();
    harness
        .write_file(
            "forced-rm-sentinel",
            "must remain until approved with write access",
        )
        .await?;
    let command = "for target in forced-rm-sentinel; do rm -rf \"$target\"; done";
    let call_id = "forced-rm-approval";

    // `Bash` runs the command to its end, so the one turn has its result.
    mount_sse_once(
        harness.server(),
        sse(vec![
            ev_response_created("resp-forced-rm-approval-1"),
            ev_bash_call(call_id, command),
            ev_completed("resp-forced-rm-approval-1"),
        ]),
    )
    .await;
    let results_mock = mount_sse_once(
        harness.server(),
        sse(vec![
            ev_assistant_message("msg-forced-rm-approval-1", "done"),
            ev_completed("resp-forced-rm-approval-2"),
        ]),
    )
    .await;

    test.codex
        .start_or_steer_turn(TurnInputRequest::user_input(vec![UserInput::Text {
            text: "run the forced rm loop".into(),
            text_elements: Vec::new(),
        }]))
        .await?;

    let approval_event = wait_for_event(&test.codex, |event| {
        matches!(
            event,
            EventMsg::ExecApprovalRequest(_) | EventMsg::TurnComplete(_)
        )
    })
    .await;
    let EventMsg::ExecApprovalRequest(approval) = approval_event else {
        panic!("expected forced rm to request approval before turn completion");
    };
    assert_eq!(approval.command.last().map(String::as_str), Some(command));

    assert!(
        harness.path_exists("forced-rm-sentinel").await?,
        "the command must wait for approval"
    );
    test.codex
        .submit(Op::ExecApproval {
            id: approval.effective_approval_id(),
            turn_id: None,
            decision,
        })
        .await?;
    wait_for_event(&test.codex, |event| {
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;

    let result = results_mock.single_request();
    if !sentinel_survives {
        let output = result
            .function_call_output_text(call_id)
            .expect("the approved command should return its result");
        // `Bash` reports a command that ended well without printing anything so.
        assert_eq!(output, "(Bash completed with no output)");
    }
    assert_eq!(
        harness.path_exists("forced-rm-sentinel").await?,
        sentinel_survives
    );
    assert_no_matched_rules_invariant(&result.function_call_output(call_id));
    Ok(())
}

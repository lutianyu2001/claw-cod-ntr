// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_claude_tool_call;
use pretty_assertions::assert_eq;
use serde_json::json;
use test_case::test_case;

/// `Agent` stands for `spawn_agent`. Under multi-agent v2 the agent runs in the background and
/// keeps its name, and `followup_task` gives it more work. Under v1 it runs in the foreground
/// and `Agent` closes it once it has finished, so that case has no follow-up.
#[test_case(MultiAgentVersion::V1; "agent")]
#[test_case(MultiAgentVersion::V2; "agent then followup task")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn queued_daybreak_follows_the_worker_model_on_spawn_and_followup(
    version: MultiAgentVersion,
) -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    let server = responses::start_mock_server().await;
    let parent_model = "gpt-5.6-sol";
    let child_model = "gpt-5.6-cyber";
    let mut builder = test_codex().with_auth(CodexAuth::create_dummy_chatgpt_auth_for_testing());
    for (slug, program) in [
        (parent_model, CyberAccessProgram::DaybreakBlue),
        (child_model, CyberAccessProgram::DaybreakRed),
    ] {
        builder = builder.with_model_info_override(slug, move |model| {
            model.available_access_programs = Some(ModelAccessPrograms {
                cyber: vec![program],
                daybreak_availability: Default::default(),
                has_unknown_cyber_programs: false,
            });
            model.multi_agent_version = Some(version);
            model.use_responses_lite = false;
        });
    }
    let test = builder
        .with_model(parent_model)
        .with_config(move |config| {
            claude_tools_on(config);
            config
                .features
                .enable(Feature::Collab)
                .expect("enable agent tools");
            config
                .features
                .set_enabled(Feature::MultiAgentV2, version == MultiAgentVersion::V2)
                .expect("set multi-agent version");
            config
                .features
                .enable(Feature::DaybreakProgramPropagation)
                .expect("enable Daybreak propagation");
            config.multi_agent_v2.expose_spawn_agent_model_overrides = true;
        })
        .build_with_auto_env(&server)
        .await?;
    test.codex.ensure_rollout_materialized().await;
    test.codex
        .update_thread_metadata(
            ThreadMetadataPatch {
                daybreak_enabled: Some(true),
                ..Default::default()
            },
            /*include_archived*/ false,
        )
        .await?;
    let choice = QueuedDaybreak::capture(&test.codex).await?;
    let requests = responses::mount_response_handler(&server, |_| {
        responses::sse_response(responses::sse(vec![
            responses::ev_assistant_message("done", "Done."),
            responses::ev_completed("done"),
        ]))
    })
    .await;
    let is_v2 = version == MultiAgentVersion::V2;
    let mut spawn = json!({
        "description": "worker",
        "prompt": "inspect",
        "model": child_model,
        "run_in_background": is_v2,
    });
    if is_v2 {
        spawn["name"] = json!("worker");
    }
    let mut calls = vec![("Agent", ev_claude_tool_call("Agent", "Agent", &spawn))];
    if is_v2 {
        calls.push((
            "followup_task",
            responses::ev_function_call_with_namespace(
                "followup_task",
                "collaboration",
                "followup_task",
                &json!({"target": "worker", "message": "inspect again"}).to_string(),
            ),
        ));
    }
    let rounds = calls.len();
    let programs = |model: &str| {
        requests
            .requests()
            .iter()
            .map(responses::ResponsesRequest::body_json)
            .filter(|body| body["model"] == model)
            .map(|body| body["access_programs"]["cyber"].clone())
            .collect::<Vec<_>>()
    };
    for (round, (tool, call)) in calls.into_iter().enumerate() {
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .and(header(
                "thread-id",
                test.session_configured.thread_id.to_string(),
            ))
            .respond_with(responses::sse_response(responses::sse(vec![
                call,
                responses::ev_completed(tool),
            ])))
            .up_to_n_times(/*n*/ 1)
            .with_priority(/*p*/ 1)
            .mount(&server)
            .await;
        let request = TurnInputRequest::user_input(vec![UserInput::Text {
            text: tool.to_owned(),
            text_elements: Vec::new(),
        }])
        .on_start(TurnStartOptions {
            turn_trigger: Some("queue".into()),
            ..Default::default()
        });
        test.codex
            .start_turn_if_idle(QueuedDaybreak::attach(request, choice.clone()))
            .await?;
        wait_for_successful_turn(&test.codex).await;
        // The worker's turn of this round has asked the model: a closed v1 worker has no
        // thread left to wait on.
        tokio::time::timeout(std::time::Duration::from_secs(/*secs*/ 10), async {
            while programs(child_model).len() <= round {
                tokio::time::sleep(std::time::Duration::from_millis(/*millis*/ 50)).await;
            }
        })
        .await?;
    }
    assert_eq!(programs(parent_model), vec![json!("daybreak_blue"); rounds]);
    assert_eq!(programs(child_model), vec![json!("daybreak_red"); rounds]);
    Ok(())
}

// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_claude_tool_call;
use pretty_assertions::assert_eq;

/// A child started with `Agent`, which stands for `spawn_agent` under multi-agent v2, has a
/// turn timing of its own, and the parent's wait for it counts as tool time.
#[test_case::test_case(true, AgentMessageScenario::V2Result; "initial_spawn_input")]
#[test_case::test_case(true, AgentMessageScenario::MidTurnMissingDispatchId; "midturn_message_missing_dispatch_id")]
#[test_case::test_case(false, AgentMessageScenario::UnsupportedResultId; "gate_disabled_unsupported_result_id")]
#[test_case::test_case(false, AgentMessageScenario::V2Report; "v2_report")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spawned_child_has_independent_timing_and_parent_wait_is_tools(
    critical_path_timing: bool,
    scenario: AgentMessageScenario,
) -> anyhow::Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    let midturn = matches!(scenario, AgentMessageScenario::MidTurnMissingDispatchId);
    let explicit_report = matches!(scenario, AgentMessageScenario::V2Report);
    // `Agent` names the task after the description and the end of the call id.
    let child_name = "worker_worker";
    let server = responses::start_mock_server().await;
    let (entered, mut entries) = mpsc::unbounded_channel();
    let gate = GatedTool {
        admission: Admission::Serial,
        entered,
        release: Arc::new(Semaphore::new(/* permits */ 0)),
    };
    let mut extensions = ExtensionRegistryBuilder::new();
    extensions.tool_contributor(Arc::new(gate.clone()));
    extensions.thread_lifecycle_contributor(Arc::new(ThreadIdle));
    let test = test_codex()
        .with_extensions(Arc::new(extensions.build()))
        .with_model_info_override("test-gpt-5.1-codex", move |model| {
            model.multi_agent_version = Some(MultiAgentVersion::V2);
        })
        .with_config(move |config| {
            claude_tools_on(config);
            config.model_provider.include_internal_metadata = true;
            for feature in [Feature::Collab, Feature::MultiAgentV2] {
                config.features.enable(feature).expect("enable multi-agent");
            }
            if critical_path_timing {
                config
                    .features
                    .enable(Feature::CriticalPathTiming)
                    .expect("enable capture");
            } else {
                config
                    .features
                    .disable(Feature::CriticalPathTiming)
                    .expect("disable capture");
            }
            config
                .features
                .disable(Feature::EnableRequestCompression)
                .expect("match uncompressed mock requests");
        })
        .build_with_auto_env(&server)
        .await?;
    let root_id = test.session_configured.thread_id;
    let is_root = move |request: &wiremock::Request| {
        request
            .body_json::<serde_json::Value>()
            .is_ok_and(|body| body["client_metadata"]["thread_id"] == serde_json::json!(root_id))
    };
    let is_child = move |request: &wiremock::Request| {
        request.body_json::<serde_json::Value>().is_ok_and(|body| {
            body["client_metadata"]["x-codex-parent-thread-id"] == serde_json::json!(root_id)
        })
    };
    responses::mount_sse_once_match(
        &server,
        is_root,
        responses::sse(vec![
            if midturn {
                serde_json::json!({"type": "response.created", "response": {}})
            } else {
                responses::ev_response_created(SPAWN_ID)
            },
            // A background agent: the call returns, and the parent waits with `wait_agent`.
            ev_claude_tool_call(
                "spawn-worker",
                "Agent",
                &serde_json::json!({
                    "description": "worker",
                    "prompt": "Run the timing gate.",
                    "run_in_background": true,
                }),
            ),
            responses::ev_completed(SPAWN_ID),
        ]),
    )
    .await;
    responses::mount_sse_once_match(
        &server,
        is_root,
        responses::sse(vec![
            responses::ev_function_call_with_namespace(
                "wait-worker",
                "collaboration",
                "wait_agent",
                "{}",
            ),
            responses::ev_completed(WAIT_ID),
        ]),
    )
    .await;
    let root_after_wait = responses::mount_sse_once_match(
        &server,
        is_root,
        responses::sse(vec![
            responses::ev_assistant_message("root-answer", "Worker started."),
            responses::ev_completed("resp_root_done"),
        ]),
    )
    .await;
    let child_input = responses::mount_sse_once_match(
        &server,
        is_child,
        responses::sse(vec![
            responses::ev_function_call("child-gate", "timing_gate", "{}"),
            responses::ev_completed(CHILD_TOOL_ID),
        ]),
    )
    .await;
    let (sampled, mut sampling_windows) = mpsc::unbounded_channel();
    let done = |id: &str| {
        responses::sse(vec![
            responses::ev_assistant_message("child-answer", "Done."),
            responses::ev_completed(id),
        ])
    };
    let (child_reply, parent_ids): (_, Option<&[&str]>) = match scenario {
        AgentMessageScenario::V2Result | AgentMessageScenario::MidTurnMissingDispatchId => {
            (done(DONE_ID), Some(&[WAIT_ID, DONE_ID]))
        }
        AgentMessageScenario::UnsupportedResultId => (done("resp_sk-example"), None),
        AgentMessageScenario::V2Report | AgentMessageScenario::V3Report => (
            responses::sse(vec![
                responses::ev_response_created(REPORT_ID),
                responses::ev_function_call_with_namespace(
                    "report",
                    "collaboration",
                    "send_message",
                    r#"{"target":"/root","message":"Worker report."}"#,
                ),
                responses::ev_function_call("hold-result", "timing_gate", "{}"),
                responses::ev_completed(REPORT_ID),
            ]),
            Some(&[WAIT_ID, REPORT_ID]),
        ),
    };
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path_regex(".*/responses$"))
        .and(is_child)
        .respond_with(move |request: &wiremock::Request| {
            // The child is sampling and the parent is waiting until this response is sent.
            let start = Instant::now();
            let response = wiremock::ResponseTemplate::new(/* status_code */ 200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(child_reply.clone());
            let end = Instant::now();
            sampled
                .send((
                    start,
                    end,
                    request
                        .body_json::<serde_json::Value>()
                        .expect("child request JSON"),
                ))
                .expect("sampling observer");
            response
        })
        .up_to_n_times(/* n */ 1)
        .mount(&server)
        .await;
    if explicit_report {
        // The parent must link to the earlier send_message response.
        responses::mount_sse_once_match(&server, is_child, done(DONE_ID)).await;
    }
    let mut created = test.thread_manager.subscribe_thread_created();
    let start = Instant::now();
    test.codex
        .start_or_steer_turn(TurnInputRequest::user_input(vec![UserInput::Text {
            text: "Spawn a worker.".into(),
            text_elements: Vec::new(),
        }]))
        .await?;
    let child_id = tokio::time::timeout(Duration::from_secs(20), created.recv()).await??;
    let child = test.thread_manager.get_thread(child_id).await?;
    let (call_id, _) = tokio::time::timeout(Duration::from_secs(20), entries.recv())
        .await?
        .expect("child tool should enter");
    assert_eq!(call_id, "child-gate");
    let observe = codex_core::test_support::observe_turn_timing(&child)
        .await
        .expect("active child turn");
    assert_eq!(
        observe(start, Instant::now()).is_some(),
        critical_path_timing
    );
    let child_first_request = child_input.single_request();
    responses::assert_predecessors(
        &child_first_request.body_json(),
        (!midturn).then_some(&[SPAWN_ID]),
    )?;
    let initial_messages = child_first_request.inputs_of_type("agent_message");
    assert_eq!(initial_messages.len(), 1);
    assert_eq!(initial_messages[0]["author"], "/root");
    assert_eq!(
        initial_messages[0]["recipient"],
        format!("/root/{child_name}")
    );
    if midturn {
        child
            .submit(Op::InterAgentCommunication {
                communication: InterAgentCommunication::new(
                    AgentPath::root(),
                    AgentPath::root().join(child_name).expect("child path"),
                    Vec::new(),
                    "Use this later result too.".into(),
                    /*trigger_turn*/ true,
                ),
                start_options: Default::default(),
            })
            .await?;
        // The response fences the submission queue before the tool can finish.
        child.submit(Op::RealtimeConversationListVoices).await?;
        wait_for_event(&child, |event| {
            matches!(event, EventMsg::RealtimeConversationListVoicesResponse(_))
        })
        .await;
    }
    wait_for_event(&test.codex, |event| matches!(event,
        EventMsg::ItemStarted(event) if matches!(&event.item, codex_protocol::items::TurnItem::CollabAgentToolCall(item) if item.id == "wait-worker")
    )).await;
    let observe_parent = codex_core::test_support::observe_turn_timing(&test.codex)
        .await
        .expect("waiting parent");
    gate.release.add_permits(/* n */ 1);
    if explicit_report {
        // Keep the automatic V2 result out of the prompt that reads the report.
        tokio::time::timeout(
            Duration::from_secs(20),
            root_after_wait.wait_for_request(/*index*/ 0),
        )
        .await?;
        gate.release.add_permits(/* n */ 1);
    }
    wait_for_event(&child, |event| matches!(event, EventMsg::TurnComplete(_))).await;
    let end = Instant::now();
    let (sampling_start, sampling_end, child_request) = sampling_windows
        .recv()
        .await
        .expect("child sampling window");
    responses::assert_predecessors(&child_request, Some(&[CHILD_TOOL_ID]))?;
    assert_eq!(
        child_request["input"]
            .as_array()
            .expect("request input")
            .iter()
            .filter(|item| item["type"] == "agent_message")
            .count(),
        if midturn { 2 } else { 1 }
    );
    if critical_path_timing {
        let [inference, review, tools, overhead, unknown] =
            observe(start, end).expect("child's own turn has a complete path");
        assert!(inference > Duration::ZERO);
        assert!(tools > Duration::ZERO);
        assert_eq!((review, unknown), (Duration::ZERO, Duration::ZERO));
        assert_eq!(
            inference + review + tools + overhead + unknown,
            end.duration_since(start)
        );
    } else {
        assert_eq!(observe(start, end), None);
    }
    wait_for_event(&test.codex, |event| {
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;
    let parent_end = Instant::now();
    responses::assert_predecessors(&root_after_wait.single_request().body_json(), parent_ids)?;
    let parent_path = observe_parent(start, parent_end);
    assert_eq!(parent_path.is_some(), critical_path_timing);
    if let Some([inference, review, tools, overhead, unknown]) = parent_path {
        assert_eq!(unknown, Duration::ZERO);
        assert_eq!(
            inference + review + tools + overhead + unknown,
            parent_end.duration_since(start)
        );
        let sampling = sampling_end.duration_since(sampling_start);
        assert!(sampling > Duration::ZERO);
        assert_eq!(
            observe(sampling_start, sampling_end),
            Some([
                sampling,
                Duration::ZERO,
                Duration::ZERO,
                Duration::ZERO,
                Duration::ZERO
            ])
        );
        assert_eq!(
            observe_parent(sampling_start, sampling_end),
            Some([
                Duration::ZERO,
                Duration::ZERO,
                sampling,
                Duration::ZERO,
                Duration::ZERO
            ])
        );
    }
    if matches!(scenario, AgentMessageScenario::V2Result) {
        // A new child turn depends on the response that woke it, even after
        // the original spawn and the child's previous report were consumed.
        ThreadIdle::wait(&child).await;
        ThreadIdle::wait(&test.codex).await;
        const FOLLOWUP_ID: &str = "resp_55555555555555555555555555555555";
        responses::mount_sse_once_match(
            &server,
            is_root,
            responses::sse(vec![
                responses::ev_response_created(FOLLOWUP_ID),
                responses::ev_function_call_with_namespace(
                    "wake-worker",
                    "collaboration",
                    "followup_task",
                    &serde_json::json!({
                        "target": child_name,
                        "message": "Continue the review.",
                    })
                    .to_string(),
                ),
                responses::ev_completed(FOLLOWUP_ID),
            ]),
        )
        .await;
        responses::mount_sse_once_match(&server, is_root, responses::sse_completed("root-done"))
            .await;
        let followup = responses::mount_sse_once_match(&server, is_child, done("child-done")).await;
        test.submit_text_turn("Continue the review with the worker.")
            .await?;
        core_test_support::wait_for_successful_turn(&child).await;
        let request = followup.single_request();
        assert!(request.body_contains_text("Continue the review."));
        responses::assert_predecessors(&request.body_json(), Some(&[FOLLOWUP_ID]))?;
    }
    child.shutdown_and_wait().await?;
    test.codex.shutdown_and_wait().await?;
    Ok(())
}

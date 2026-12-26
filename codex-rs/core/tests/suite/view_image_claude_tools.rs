// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_claude_tool_call;
use pretty_assertions::assert_eq;
use test_case::test_case;

/// A `Read` call for the file at `file_path`, an absolute path.
fn ev_read_call(call_id: &str, file_path: &str) -> Value {
    ev_claude_tool_call(call_id, "Read", &json!({ "file_path": file_path }))
}

/// The absolute path of a workspace file as the executor writes it, as `Read` takes it.
fn workspace_native_path(test: &TestCodex, rel_path: &str) -> anyhow::Result<String> {
    Ok(test
        .workspace_path_uri(rel_path)?
        .inferred_native_path_string())
}

/// An image `Read` hands to the model is counted by its prepared dimensions when the turn
/// decides whether to compact.
#[test_case(false, 3; "disabled gate preserves foreground compaction")]
#[test_case(true, 2; "prepared dimensions avoid foreground compaction")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn file_image_compaction_uses_prepared_dimensions(
    enabled: bool,
    expected_requests: usize,
) -> anyhow::Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));
    let server = start_mock_server().await;
    let store = Arc::new(RecordingFileAttachmentStore::default());
    let mut builder = test_codex()
        .with_config(claude_tools_on)
        .with_model("gpt-5.5")
        .with_auth(CodexAuth::create_dummy_chatgpt_auth_for_testing())
        .with_image_store(store.clone())
        .with_config(move |config| {
            config.model_auto_compact_token_limit = Some(105_000);
            config
                .features
                .enable(Feature::UnifiedImageBudget)
                .expect("enable original detail");
            config
                .features
                .set_enabled(Feature::FileImageTokenAccounting, enabled)
                .expect("set accounting gate");
        });
    let test = builder.build_with_auto_env(&server).await?;
    write_workspace_png(
        &test,
        "preview.png",
        /*width*/ 320,
        /*height*/ 320,
        [255; 4],
    )
    .await?;
    // At 100k tokens a 100-patch image fits but the 10k fallback crosses the threshold.
    let mut replies = vec![sse(vec![
        ev_response_created("r1"),
        ev_read_call("view", &workspace_native_path(&test, "preview.png")?),
        responses::ev_completed_with_tokens("r1", /*total_tokens*/ 100_000),
    ])];
    if !enabled {
        replies.push(sse(vec![
            json!({"type":"response.output_item.done","item":{
                "type":"compaction","encrypted_content":"V2_COMPACT_SUMMARY"
            }}),
            ev_completed("compact"),
        ]));
    }
    replies.push(sse(vec![
        ev_assistant_message("m1", "done"),
        ev_completed("r2"),
    ]));
    let mock = mount_sse_sequence(&server, replies).await;
    test.submit_turn("Inspect preview.png").await?;
    let requests = mock.requests();
    assert_eq!(requests.len(), expected_requests);
    assert_eq!(store.uploads.lock().expect("uploads").len(), 1);
    if enabled {
        let output = requests[1].function_call_output("view");
        assert_eq!(output["output"][0]["file_id"], "file_uploaded_image");
    } else {
        assert!(
            requests[1]
                .body_json()
                .to_string()
                .contains(r#""type":"compaction_trigger""#)
        );
    }
    Ok(())
}

/// `Read` of an image takes `detail` as `view_image` does: the detail and the resolution the
/// model gets follow the call, the model and the image budget.
#[test_case(
    "gpt-5.5", ImageBudgetPolicy::DetailBased, json!({"detail": "original"}), "original", (2304, 864);
    "explicit original preserves resolution"
)]
#[test_case(
    "gpt-5.5", ImageBudgetPolicy::DetailBased, json!({}), "high", (2048, 768);
    "omitted detail resizes even when original is supported"
)]
#[test_case(
    "gpt-5.5", ImageBudgetPolicy::DetailBased, json!({"detail": null}), "high", (2048, 768);
    "null detail behaves like omitted detail"
)]
#[test_case(
    "gpt-5.5", ImageBudgetPolicy::Unified, json!({"detail": "original"}), "original", (2304, 864);
    "unified budget accepts original"
)]
#[test_case(
    "gpt-5.2", ImageBudgetPolicy::DetailBased, json!({}), "high", (2048, 768);
    "model without original support resizes"
)]
#[test_case(
    "gpt-5.2", ImageBudgetPolicy::Unified, json!({}), "high", (2048, 768);
    "unified budget stays disabled without original support"
)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn view_image_tool_detail_and_resolution(
    model: &str,
    image_budget_policy: ImageBudgetPolicy,
    mut arguments: Value,
    expected_detail: &str,
    expected_dimensions: (u32, u32),
) -> anyhow::Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));

    let server = start_mock_server().await;
    let mut builder = test_codex()
        .with_config(claude_tools_on)
        .with_model(model)
        .with_config(move |config| {
            config
                .features
                .set_enabled(
                    Feature::UnifiedImageBudget,
                    image_budget_policy != ImageBudgetPolicy::DetailBased,
                )
                .expect("configure image budget");
        });
    let test = builder.build_with_auto_env(&server).await?;
    let rel_path = "assets/example.png";
    write_workspace_png(
        &test,
        rel_path,
        /*width*/ 2304,
        /*height*/ 864,
        [0u8, 80, 255, 255],
    )
    .await?;

    let call_id = "view-image";
    arguments["file_path"] = json!(workspace_native_path(&test, rel_path)?);
    let first_response = sse(vec![
        ev_response_created("resp-1"),
        ev_claude_tool_call(call_id, "Read", &arguments),
        ev_completed("resp-1"),
    ]);
    let first_mock = responses::mount_sse_once(&server, first_response).await;
    let second_response = sse(vec![
        ev_assistant_message("msg-1", "done"),
        ev_completed("resp-2"),
    ]);
    let second_mock = responses::mount_sse_once(&server, second_response).await;

    test.codex
        .start_or_steer_turn(disabled_user_turn(
            &test,
            vec![UserInput::Text {
                text: "please add the screenshot".into(),
                text_elements: Vec::new(),
            }],
            test.session_configured.model.clone(),
        ))
        .await?;
    wait_for_event_with_timeout(
        &test.codex,
        |event| matches!(event, EventMsg::TurnComplete(_)),
        VIEW_IMAGE_TURN_COMPLETE_TIMEOUT,
    )
    .await;
    test.codex.shutdown_and_wait().await?;

    first_mock.single_request();
    let request = second_mock.single_request();
    let output = request.function_call_output(call_id);
    let items = output["output"]
        .as_array()
        .context("Read should return image content")?;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["type"], "input_image");
    assert_eq!(items[0]["detail"], expected_detail);
    let payload = items[0]["image_url"]
        .as_str()
        .and_then(|url| url.strip_prefix("data:image/png;base64,"))
        .context("Read should return a base64 PNG")?;
    let image = load_from_memory(&BASE64_STANDARD.decode(payload)?)?;
    assert_eq!(image.dimensions(), expected_dimensions);

    Ok(())
}

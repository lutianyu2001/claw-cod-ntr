// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;
use core_test_support::claude_tools::ev_claude_tool_call;
use pretty_assertions::assert_eq;
use serde_json::json;

/// A fork started with `Agent` owns its copy of the caller's rollout images, and a resumed
/// thread follows the feature as it is set at the resume.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn paginated_rollout_images_have_independent_owners_and_follow_resume_feature()
-> anyhow::Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    skip_if_no_network!(Ok(()));

    let server = start_mock_server().await;
    let image_turn = || {
        TurnInputRequest::user_input(vec![UserInput::Image {
            image: ImageReference::Inline {
                image_url: Arc::from(TINY_PNG_DATA_URL),
            },
            detail: Some(ImageDetail::High),
        }])
    };
    let parent = test_codex()
        .with_config(claude_tools_on)
        .with_history_mode(ThreadHistoryMode::Paginated)
        .with_config(|config| {
            let _ = config.features.enable(Feature::RolloutImageBlobs);
            let _ = config.features.enable(Feature::Collab);
            let _ = config.features.enable(Feature::MultiAgentV2);
        })
        .build_with_auto_env(&server)
        .await?;
    let parent_id = parent.session_configured.thread_id;
    let completion = sse(vec![ev_completed("resp-spawned")]);
    responses::mount_sse_sequence(
        &server,
        vec![
            sse(vec![
                ev_response_created("resp-parent"),
                // A fork starts with the caller's whole history, the image included.
                ev_claude_tool_call(
                    "spawn-image",
                    "Agent",
                    &json!({
                        "description": "image worker",
                        "prompt": "inspect image",
                        "subagent_type": "fork",
                        "run_in_background": true,
                    }),
                ),
                ev_completed("resp-parent"),
            ]),
            completion.clone(),
            completion,
        ],
    )
    .await;
    let mut created_threads = parent.thread_manager.subscribe_thread_created();
    parent.codex.start_or_steer_turn(image_turn()).await?;
    wait_for_event(&parent.codex, |event| {
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;
    let child_id = created_threads.recv().await?;
    let child = parent.thread_manager.get_thread(child_id).await?;
    wait_for_event(&child, |event| matches!(event, EventMsg::TurnComplete(_))).await;
    child.shutdown_and_wait().await?;
    parent.codex.shutdown_and_wait().await?;
    parent.thread_manager.remove_thread(&parent_id).await;

    for thread_id in [parent_id, child_id] {
        assert!(codex_rollout::has_thread_images(parent.home.path(), &[thread_id]).await?);
    }

    let parent_rollout = parent.codex.rollout_path().context("parent rollout path")?;
    let prior_len = fs::read_to_string(&parent_rollout)?.len();
    let mut resumed_config = parent.config.clone();
    let _ = resumed_config.features.disable(Feature::RolloutImageBlobs);
    // A new reader must recover references from disk with writes already disabled.
    let store = codex_core::ThreadStoreBuilder::from_config(
        &resumed_config,
        codex_core::init_state_db(&resumed_config).await,
    )
    .build();
    let model_context = store
        .load_latest_model_context(LoadThreadHistoryParams {
            thread_id: parent_id,
            include_archived: false,
        })
        .await?;
    let initial_history = InitialHistory::Resumed(ResumedHistory {
        history_revision: model_context.revision,
        conversation_id: model_context.thread_id,
        history: Arc::new(model_context.items),
        rollout_path: Some(parent_rollout.clone()),
    });
    let resumed = parent
        .thread_manager
        .start_thread(StartThreadOptions {
            initial_history,
            history_mode: Some(ThreadHistoryMode::Paginated),
            ..StartThreadOptions::new(resumed_config)
        })
        .await?
        .thread;
    let resumed_response =
        responses::mount_sse_once(&server, sse(vec![ev_completed("resp-resumed")])).await;
    resumed.start_or_steer_turn(image_turn()).await?;
    wait_for_event(&resumed, |event| matches!(event, EventMsg::TurnComplete(_))).await;
    assert_eq!(
        resumed_response
            .single_request()
            .message_input_image_urls("user"),
        vec![TINY_PNG_DATA_URL.to_string(); 2]
    );
    resumed.shutdown_and_wait().await?;
    let rollout = fs::read_to_string(parent_rollout)?;
    let image = find_user_message_with_image(&rollout[prior_len..])
        .as_ref()
        .and_then(extract_image_url)
        .context("new user image should be persisted")?;
    assert_eq!(image, TINY_PNG_DATA_URL);

    Ok(())
}

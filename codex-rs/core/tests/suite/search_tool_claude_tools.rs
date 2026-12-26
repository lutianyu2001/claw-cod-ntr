// SPDX-FileCopyrightText: 2026 Tianyu (Sky) Lu
// SPDX-License-Identifier: Apache-2.0

//! Upstream's tests of this module, run with Claude Code's tool set on.

use super::*;
use core_test_support::claude_tools::claude_tools_on;

/// A host policy that allows an MCP tool and the agent tools offers the model both without
/// tool search, the agent tool as `Agent`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn host_can_allow_mcp_and_agent_tools_without_search() -> Result<()> {
    core_test_support::skip_if_claude_compat_off!(Ok(()));
    let server = start_mock_server().await;
    let apps = AppsTestServer::mount_searchable(&server).await?;
    let mock = mount_sse_once(&server, sse_completed("done")).await;
    // `Agent` is offered when the policy allows both it and `spawn_agent`, whose runtime it
    // delegates to.
    let policy = Arc::new(ToolPolicy {
        allowed_tools: Some(vec![
            ToolName::namespaced(SEARCH_CALENDAR_NAMESPACE, SEARCH_CALENDAR_LIST_TOOL),
            ToolName::namespaced("multi_agent_v1", "spawn_agent"),
            ToolName::plain("Agent"),
        ]),
        ..Default::default()
    });
    let extensions =
        ExtensionRegistryBuilder::new().build_with_tool_policy(Some(Arc::new(move |_, _, _| {
            Some(ToolRestriction::Remove(Arc::clone(&policy)))
        })));
    let test = configured_builder(apps.chatgpt_base_url)
        .with_config(claude_tools_on)
        .with_extensions(Arc::new(extensions))
        .with_config(|config| {
            config.features.enable(Feature::Collab).unwrap();
            config.features.disable(Feature::MultiAgentV2).unwrap();
        })
        .build_with_auto_env(&server)
        .await?;
    test.submit_turn("list tools").await?;
    let body = mock.single_request().body_json();
    assert!(tool_search_description(&body).is_none());
    assert!(
        namespace_child_tool(&body, SEARCH_CALENDAR_NAMESPACE, SEARCH_CALENDAR_LIST_TOOL).is_some()
    );
    assert!(tool_names(&body).iter().any(|name| name == "Agent"));
    assert!(namespace_child_tool(&body, "multi_agent_v1", "spawn_agent").is_none());
    Ok(())
}

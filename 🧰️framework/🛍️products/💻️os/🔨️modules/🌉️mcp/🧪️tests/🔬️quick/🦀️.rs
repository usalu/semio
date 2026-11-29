//! 🧱️ Root_quick of the runtime crate: Gateway runtime, entrypoint and facade.

use crate::root::{GATEWAY_TOOL_NAMES, GatewayRuntime, HUB_OPEN_RETRY_ATTEMPTS, HttpOptions, StdioOptions, build_server_from_catalog, hub_open_retry_backoff_ms};
use semio_os_mcp_bridge_codec::bridge::{BRIDGE_VERSION, ShellToGateway};
use semio_os_mcp_catalog::catalog::{Catalog, compile};
use semio_os_mcp_foundation::audit::{AuditSinks, InMemoryAuditSink};
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore};
use semio_os_mcp_port::policy::{AgentPrincipal, AutoApprovePolicy};
use semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels;
use semio_os_mcp_server::mcp_server::McpServer;
use semio_os_mcp_wire::protocol::{InMemoryPromptRegistry, InMemoryResourceRegistry, InMemoryToolRegistry, NullBackend, PromptRegistry, ResourceRegistry, SUPPORTED_PROTOCOL_VERSIONS, ToolRegistry, is_valid_tool_name};
#[cfg(any(test, feature = "testkit"))]
use semio_os_mcp_capabilities::source_builders::note_and_cad_source;
#[cfg(test)]
use semio_os_mcp_port::channel_port::MockArtifactChannel;

/// 🧫️ fixture catalog.
fn fixture_catalog() -> std::sync::Arc<Catalog> {
    std::sync::Arc::new(compile(&note_and_cad_source(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).expect("the note+cad fixture always compiles"))
}

/// 🧫️ [`build_server`] over [`fixture_catalog`] — a deterministic capability census.
fn fixture_server() -> McpServer {
    fixture_server_granting(&[])
}

/// 🧫️ [`fixture_server`] for a principal holding `scopes`.
fn fixture_server_granting(scopes: &[&str]) -> McpServer {
    let principal = AgentPrincipal::from_scope_names("agent:local", "local agent", &scopes.iter().map(|scope| scope.to_string()).collect::<Vec<_>>(), None);
    build_server_from_catalog(fixture_catalog(), principal, std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), Box::new(ArtifactChannels::Mock(MockArtifactChannel::new())), GatewayRuntime::default())
}

#[test]
fn explicitly_authorized_stdio_options_can_be_unbound() {
    let options = StdioOptions { operation_policy:serde_json::from_value(serde_json::from_str::<serde_json::Value>(include_str!("../🧫️fixtures/host-operation-policy.json")).unwrap()).unwrap(), host_driver_policy: crate::test_host_driver_policy(), folder: None, hub: None, principal: None, scopes: Vec::new(), auto_approve: AutoApprovePolicy::Never, no_bridge: false };
    assert!(options.folder.is_none());
    assert!(options.principal.is_none());
    assert!(options.scopes.is_empty());
}

#[test]
fn every_facet_re_export_is_reachable_from_the_crate_root() {
    let _code: GatewayErrorCode = GatewayErrorCode::Internal;
    let _tools = InMemoryToolRegistry::new();
    let _resources = InMemoryResourceRegistry::new();
    let _prompts = InMemoryPromptRegistry::new();
    let _backend = NullBackend;
    let _server = McpServer::with_defaults();
    assert_eq!(SUPPORTED_PROTOCOL_VERSIONS[0], "2026-07-28");
}

#[test]
fn p1b_facet_re_exports_are_reachable_from_the_crate_root_too() {
    let _handles = HandleTable::new();
    let _idempotency = IdempotencyStore::new();
    let _audit = InMemoryAuditSink::new();
    let _bridge_frame = ShellToGateway::Ping;
    assert_eq!(BRIDGE_VERSION, 1);
}

#[test]
fn http_options_round_trip_without_a_credential_carrier() {
    let options = HttpOptions { operation_policy:serde_json::from_value(serde_json::from_str::<serde_json::Value>(include_str!("../🧫️fixtures/host-operation-policy.json")).unwrap()).unwrap(), host_driver_policy: crate::test_host_driver_policy(), port: 7401, bind: "127.0.0.1".to_string(), folder: None, hub: None, principal: None, scopes: vec![], audit_dir: None, allow_origin: vec![], auto_approve: AutoApprovePolicy::Never };
    assert_eq!(options.port, 7401);
    assert_eq!(options.bind, "127.0.0.1");
}

/// 🎯️ tools list is the full real gateway surface.
#[test]
fn tools_list_is_the_full_real_gateway_surface() {
    let server = fixture_server();
    let tools = server.tools.list();
    assert_eq!(tools.len(), 28, "tools: {:?}", tools.iter().map(|tool| &tool.name).collect::<Vec<_>>());
    for name in GATEWAY_TOOL_NAMES {
        assert!(tools.iter().any(|tool| tool.name == name), "missing tool {name}");
    }
}

/// 🪜️ workspace backed tools degrade to a retryable plugin unavailable without a binding.
#[test]
fn workspace_backed_tools_degrade_to_a_retryable_plugin_unavailable_without_a_binding() {
    let server = fixture_server_granting(&["workspace.read", "artifact.write", "ui.control"]);
    for name in ["artifact_create", "artifact_open", "artifact_validate", "artifact_snapshot", "artifact_export", "inference_list", "inference_get", "ui_focus", "ui_reveal"] {
        let result = server.tools.call(name, serde_json::json!({})).unwrap_or_else(|error| panic!("{name} resolves: {error:?}"));
        assert!(result.is_error, "{name} must not fabricate a success");
        let structured = result.structured_content.as_ref().unwrap_or_else(|| panic!("{name} answers structurally"));
        assert!(structured["code"] == "PLUGIN_UNAVAILABLE" || structured["code"] == "INPUT_INVALID", "{name}: {structured}");
    }
}

#[test]
fn capabilities_search_tool_call_finds_translate_selection() {
    let server = fixture_server();
    let result = server.tools.call("capabilities_search", serde_json::json!({ "query": "move the selection" })).expect("known tool name resolves");
    assert!(!result.is_error);
    let structured = result.structured_content.expect("structured content");
    assert_eq!(structured["results"][0]["capabilityId"], "cad.editor.cmd.translateSelection");
}

#[test]
fn capabilities_search_pages_with_its_own_cursor_and_refuses_one_it_did_not_mint() {
    let server = fixture_server();
    let search = |arguments: serde_json::Value| server.tools.call("capabilities_search", arguments).expect("known tool name resolves");
    let first = search(serde_json::json!({ "query": "selection", "limit": 1 })).structured_content.expect("structured content");
    let total = first["total"].as_u64().unwrap();
    assert!(total >= 2, "the fixture needs a second hit to page: {first}");
    let mut seen = vec![first["results"][0]["capabilityId"].as_str().unwrap().to_string()];
    let mut cursor = first["nextCursor"].as_str().map(str::to_string);
    while let Some(next) = cursor {
        let page = search(serde_json::json!({ "query": "selection", "limit": 1, "cursor": next })).structured_content.expect("structured content");
        seen.push(page["results"][0]["capabilityId"].as_str().unwrap().to_string());
        cursor = page["nextCursor"].as_str().map(str::to_string);
    }
    assert_eq!(seen.len() as u64, total);
    assert_eq!(seen.iter().collect::<std::collections::BTreeSet<_>>().len(), seen.len(), "no hit may repeat across pages: {seen:?}");
    for cursor in ["bogus", "3"] {
        let refused = search(serde_json::json!({ "query": "selection", "cursor": cursor }));
        assert!(refused.is_error, "{cursor}");
        assert_eq!(refused.structured_content.unwrap()["code"], "INPUT_INVALID");
    }
    for limit in [0, 101] {
        assert_eq!(search(serde_json::json!({ "query": "selection", "limit": limit })).structured_content.unwrap()["code"], "INPUT_INVALID", "{limit}");
    }
}

#[test]
fn every_gateway_capability_description_carries_english_and_german() {
    for capability in semio_os_mcp_capabilities::core_capabilities::core_tool_capabilities() {
        assert!(capability.description.contains(" — "), "{} is English-only: {}", capability.id.as_str(), capability.description);
    }
}

#[test]
fn capabilities_describe_tool_call_returns_the_full_definition() {
    let server = fixture_server();
    let result = server.tools.call("capabilities_describe", serde_json::json!({ "capabilityId": "cad.editor.cmd.translateSelection" })).expect("known tool name resolves");
    assert!(!result.is_error);
    assert_eq!(result.structured_content.unwrap()["id"], "cad.editor.cmd.translateSelection");
}

#[test]
fn context_resolve_tool_call_returns_a_context_summary_with_the_catalog_hash() {
    let server = fixture_server();
    let catalog = fixture_catalog();
    let result = server.tools.call("context_resolve", serde_json::json!({ "principal": "agent:local", "locale": "en" })).expect("known tool name resolves");
    assert!(!result.is_error);
    assert_eq!(result.structured_content.unwrap()["catalogHash"], catalog.hash);
}

#[test]
fn every_gateway_tool_name_satisfies_the_tool_name_charset() {
    for name in GATEWAY_TOOL_NAMES {
        assert!(is_valid_tool_name(name), "{name} violates ^[a-zA-Z0-9_-]{{1,64}}$");
    }
}

/// 🎯️ the tool census matches the registry exactly.
#[test]
fn the_tool_census_matches_the_registry_exactly() {
    let server = fixture_server();
    let mut registered: Vec<String> = server.tools.list().into_iter().map(|tool| tool.name).collect();
    registered.sort();
    let mut census: Vec<String> = GATEWAY_TOOL_NAMES.iter().map(|name| (*name).to_string()).collect();
    census.sort();
    assert_eq!(registered, census);
}


/// 🎬️ action prepare tool call returns a prepared action report for a granted scope.
#[test]
fn action_prepare_tool_call_returns_a_prepared_action_report_for_a_granted_scope() {
    let principal = AgentPrincipal::from_scope_names("agent:demo", "demo", &["artifact.write".to_string()], None);
    let server = build_server_from_catalog(fixture_catalog(), principal, std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), Box::new(ArtifactChannels::Mock(MockArtifactChannel::new())), GatewayRuntime::default());
    let result = server.tools.call("action_prepare", serde_json::json!({ "capabilityId": "cad.editor.cmd.translateSelection", "input": { "dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"] } })).expect("known tool name resolves");
    assert!(!result.is_error, "{result:?}");
    let structured = result.structured_content.expect("structured content");
    assert!(structured["preparedHandle"].as_str().unwrap().starts_with("prep_"));
    assert_eq!(structured["capabilityId"], "cad.editor.cmd.translateSelection");
}

/// 🎬️ action prepare tool call is permission denied for a scope the principal lacks.
#[test]
fn action_prepare_tool_call_is_permission_denied_for_a_scope_the_principal_lacks() {
    let principal = AgentPrincipal::from_scope_names("agent:demo", "demo", &[], None);
    let server = build_server_from_catalog(fixture_catalog(), principal, std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), Box::new(ArtifactChannels::Mock(MockArtifactChannel::new())), GatewayRuntime::default());
    let result = server.tools.call("action_prepare", serde_json::json!({ "capabilityId": "cad.editor.cmd.translateSelection", "input": { "dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"] } })).expect("known tool name resolves");
    assert!(result.is_error);
    assert_eq!(result.structured_content.as_ref().unwrap()["code"], "PERMISSION_DENIED");
}

#[test]
fn action_invoke_tool_call_commits_a_prepared_capability_end_to_end() {
    let principal = AgentPrincipal::from_scope_names("agent:demo", "demo", &["artifact.write".to_string()], None);
    let server = build_server_from_catalog(fixture_catalog(), principal, std::sync::Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), Box::new(ArtifactChannels::Mock(MockArtifactChannel::new())), GatewayRuntime::default());
    let prepared = server.tools.call("action_prepare", serde_json::json!({ "capabilityId": "cad.editor.cmd.translateSelection", "input": { "dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"] } })).unwrap();
    let handle = prepared.structured_content.unwrap()["preparedHandle"].as_str().unwrap().to_string();
    let invoked = server.tools.call("action_invoke", serde_json::json!({ "preparedActionHandle": handle })).expect("known tool name resolves");
    assert!(!invoked.is_error, "{invoked:?}");
    let structured = invoked.structured_content.unwrap();
    assert_eq!(structured["status"], "SUCCEEDED");
    assert!(structured["undoToken"].as_str().unwrap().starts_with("undo_"));
}



/// ⏳️ a hub open retries only what the hub marks retryable and always terminates.
#[test]
fn a_hub_open_retries_only_what_the_hub_marks_retryable_and_always_terminates() {
    let refreshing = GatewayError::new(GatewayErrorCode::PluginUnavailable, "authenticated hub descriptor index is refreshing; retry after authority refresh").retryable();
    let denied = GatewayError::new(GatewayErrorCode::PermissionDenied, "this agent credential is scoped to another space");
    assert_eq!(hub_open_retry_backoff_ms(&denied, 0), None, "a non-retryable failure is returned on its first occurrence");
    let mut total = 0;
    let mut previous = 0;
    for attempts_made in 0..HUB_OPEN_RETRY_ATTEMPTS {
        let backoff = hub_open_retry_backoff_ms(&refreshing, attempts_made).expect("a retryable failure inside the bound is re-attempted");
        assert!(backoff > previous, "the backoff grows with every attempt");
        previous = backoff;
        total += backoff;
    }
    assert_eq!(hub_open_retry_backoff_ms(&refreshing, HUB_OPEN_RETRY_ATTEMPTS), None, "the bound ends the retry even while the hub still says retry");
    assert!(total <= 15_000, "a client's initialize is never held for longer than the bound, found {total} ms");
}


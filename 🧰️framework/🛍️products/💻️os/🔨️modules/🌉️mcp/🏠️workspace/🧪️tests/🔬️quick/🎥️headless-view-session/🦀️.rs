/// 🎥️ LAW: on `🗒️note`'s real compiled guest `view_get` answers the headless view session with its view, verbs and draft,
/// and `view_apply` without a change leaves that view as it was.
///
/// Ignored by default because it needs the built `note` component; run explicitly, a missing component fails it.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_headless_view_session_is_read_and_applied_over_a_real_guest() {
    let repo_root = find_repo_root().expect("repo root");
    let registry = load_plugin_registry(&repo_root).expect("generated plugin registry");
    let entry = find_plugin_entry(&registry, "note").expect("`note` in the plugin registry");
    resolve_plugin_wasm_path(&repo_root, entry).expect("`note` component is not built");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = std::sync::Arc::new(HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:view-test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("policy"), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("folder workspace"));
    let kind = workspace.installed_artifact_kinds().expect("installed kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note declares a kind");
    workspace.create_plugin_artifact("view-note", &kind, None, &semio_os_mcp_port::channel_port::ActivationScope::detached()).expect("create");
    let actions = std::sync::Arc::new(semio_os_mcp_dispatch::actions::ActionAdapter::new(Box::new(semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels::Routing(workspace.open_routing_channel())), std::sync::Arc::new(semio_os_mcp_foundation::handles::HandleTable::new()), std::sync::Arc::new(semio_os_mcp_foundation::handles::IdempotencyStore::new()), std::sync::Arc::new(semio_os_mcp_foundation::audit::AuditSinks::InMemory(semio_os_mcp_foundation::audit::InMemoryAuditSink::new())), semio_os_mcp_port::policy::AutoApprovePolicy::Never, semio_os_mcp_foundation::audit::ClientInfo { name: "test".into(), version: "0".into() }));
    workspace.bind_root_action_adapter(actions.clone());
    let mut tools = semio_os_mcp_wire::protocol::InMemoryToolRegistry::new();
    semio_os_mcp_tools_gateway::view::register_view_tools(&mut tools, None, Some(workspace.clone()), actions, AgentPrincipal::from_scope_names("agent:view-test".to_string(), "view test", &["artifacts.write".to_string()], None), semio_os_mcp_foundation::handles::SessionHandle::new("view-guest"));
    let call = |name: &str, arguments: serde_json::Value| {
        let answer = tools.call(name, arguments).expect("tool registered");
        assert!(!answer.is_error, "{name}: {:?}", answer.structured_content);
        answer.structured_content.expect("report")
    };
    let read = call("view_get", serde_json::json!({ "artifactRef": "view-note", "locale": "en" }));
    assert_eq!(read["session"], "headless", "{read}");
    assert!(read["view"].is_object() && read["verbs"].is_object(), "{read}");
    assert!(read["untrusted"]["content"]["draft"].is_object() || read["untrusted"]["content"]["draft"].is_array(), "{read}");
    let applied = call("view_apply", serde_json::json!({ "artifactRef": "view-note", "locale": "en" }));
    assert_eq!(applied["view"], read["view"], "{applied}");
}

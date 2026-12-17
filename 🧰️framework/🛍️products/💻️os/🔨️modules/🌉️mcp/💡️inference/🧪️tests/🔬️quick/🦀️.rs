//! 🧱️ Inference_quick of the tools-inference crate: Inference discovery, jobs and resources.

use semio_framework_test_fixtures::fixture_text;
use semio_ui_locale::Locale;
use semio_ui_locale::Terminology;
use std::sync::Arc;
use crate::inference::{DeclaredInference, InferenceLookup, declared_inferences_for_artifact, declared_inferences_for_workspace, execution_not_wired_error, inference_job_payload, inference_call_request, inference_resources, inference_retained_policy, lookup_inference, read_inference_resource, register_inference_job_tools, register_inference_tools, validate_inference_request};
use semio_os_mcp_capabilities::capability_declarations::inference_capabilities;
use semio_os_mcp_catalog::catalog::{CapabilityAudience, CapabilityDefinition, CapabilityKind, CapabilityOwner, CapabilityPresentation, CapabilityRef, CapabilitySource, Catalog, CatalogSource, ToolExposure, compile};
use semio_os_mcp_dispatch::actions::ActionAdapter;
use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
use semio_os_mcp_foundation::errors::GatewayErrorCode;
use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
use semio_os_mcp_port::channel_port::AppCommand;
use semio_os_mcp_port::policy::{AgentPrincipal, AutoApprovePolicy};
use semio_os_mcp_probe_document::probe_document::PROBE_SCHEMA;
use semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels;
use semio_os_mcp_wire::protocol::{CallToolResult, InMemoryToolRegistry, ToolRegistry, is_valid_tool_name};
use semio_os_mcp_workspace::headless_workspace_state::HeadlessWorkspace;
#[cfg(test)]
use semio_os_mcp_port::channel_port::MockArtifactChannel;

/// 🧪️ Reads a committed fixture from the package directory at run time instead of embedding it in the test binary.


fn empty_catalog() -> Arc<Catalog> {
    Arc::new(compile(&CatalogSource::default(), Locale::En, Terminology::Native).expect("empty catalog compiles"))
}

fn neutral_only_catalog() -> Arc<Catalog> {
    plugin_only_catalog("neutral")
}

fn plugin_only_catalog(plugin_id: &str) -> Arc<Catalog> {
    let capability = CapabilityDefinition {
        id: CapabilityRef(format!("{plugin_id}.probe")),
        version: 1,
        owner: CapabilityOwner::Plugin { plugin_id: plugin_id.to_string(), label: None, app_id: None, window_kind_id: None, mode_id: None },
        kind: CapabilityKind::Query,
        audience: CapabilityAudience::Agent,
        title: "Probe".to_string(),
        description: "test fixture".to_string(),
        artifact_kind: None,
        use_when: Vec::new(),
        input_schema: serde_json::json!({ "type": "object" }),
        output_schema: serde_json::json!({ "type": "object" }),
        effects: Default::default(),
        policy: Default::default(),
        execution: Default::default(),
        exposure: ToolExposure::CatalogOnly,
        presentation: CapabilityPresentation { icon_id: None, category: None, keys: None, in_palette: false, args: Vec::new() },
        examples: Vec::new(),
        source: CapabilitySource::Gateway,
    };
    Arc::new(compile(&CatalogSource { gateway: vec![capability], ..Default::default() }, Locale::En, Terminology::Native).expect("single gateway capability compiles"))
}

fn open_workspace(catalog: Arc<Catalog>) -> Arc<HeadlessWorkspace> {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let mut workspace=HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), catalog, serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    workspace.test_discovery=Some(serde_json::from_str(fixture_text!("../../../💡️inference/🧪️tests/🧫️fixtures/🧩️neutral-descriptors/🔣️.json")).unwrap());
    Arc::new(workspace)
}

//#region 🧪️Capabilities

#[test]
fn capability_schemas_are_2020_12_object_typed_at_the_top_level() {
    for capability in inference_capabilities() {
        assert_eq!(capability.input_schema["type"], "object", "{}", capability.id);
        assert_eq!(capability.input_schema["$schema"], "https://json-schema.org/draft/2020-12/schema");
        assert_eq!(capability.output_schema["type"], "object", "{}", capability.id);
        assert_eq!(capability.output_schema["$schema"], "https://json-schema.org/draft/2020-12/schema");
    }
}

#[test]
fn tool_names_are_valid_mcp_names() {
    for capability in inference_capabilities() {
        let ToolExposure::Direct { tool_name } = &capability.exposure else { panic!("every inference capability is Direct") };
        assert!(is_valid_tool_name(tool_name), "{tool_name}");
    }
}

//#endregion 🧪️Capabilities

//#region 🧪️ToolsBareTier

#[test]
fn bare_registry_still_registers_both_inference_tools() {
    let mut registry = InMemoryToolRegistry::new();
    register_inference_tools(&mut registry, None);
    let names: Vec<String> = registry.list().into_iter().map(|tool| tool.name).collect();
    assert!(names.contains(&"inference_list".to_string()));
    assert!(names.contains(&"inference_get".to_string()));
}

#[test]
fn bare_tier_every_inference_tool_is_a_retryable_plugin_unavailable() {
    let mut registry = InMemoryToolRegistry::new();
    register_inference_tools(&mut registry, None);
    for (name, arguments) in [("inference_list", serde_json::json!({})), ("inference_get", serde_json::json!({ "artifactId": "a", "inferenceSchema": "s" }))] {
        let result = registry.call(name, arguments).expect("registered tool");
        assert!(result.is_error, "{name} must fail with no workspace bound");
        let payload = result.structured_content.expect("structured error payload");
        assert_eq!(payload["code"], "PLUGIN_UNAVAILABLE", "{name}");
        assert_eq!(payload["retryable"], true, "{name}");
    }
}

//#endregion 🧪️ToolsBareTier

//#region 🧪️Discovery

#[test]
fn declared_inferences_for_workspace_finds_the_real_neutral_roster() {
    let workspace = open_workspace(neutral_only_catalog());
    let declared = declared_inferences_for_workspace(&workspace).expect("wfc is the sole plugin owner");
    assert!(declared.iter().all(|row| row.owner == "neutral" && row.contributor == "neutral"), "{declared:?}");
    let solved: Vec<(&str, &str)> = declared.iter().map(|row| (row.artifact_kind.as_str(), row.inference_schema.as_str())).collect();
    assert_eq!(
        solved,
        vec![
            ("test.neutral.bitmap", "test.neutral.bitmap.solve"),
            ("test.neutral.grid2d", "test.neutral.grid2d.solve"),
            ("test.neutral.grid3d", "test.neutral.grid3d.solve"),
            ("test.neutral.wfc2d", "test.neutral.wfc2d.solve"),
            ("test.neutral.wfc3d", "test.neutral.wfc3d.solve"),
        ],
        "the neutral fixture descriptor's own five artifact kinds, in its own declaration order"
    );
}

/// 🧩️ ticket 26/09/18 slice M10 (`📓️g19-ai-user-experience-audit.md` gap 3): an extension package
/// declares no app, no command and no owner-authored inference service, so it emits no catalog entry
/// and folder-mode `discovery_descriptors` — which is derived from catalog entries — never loads its
/// descriptor. Its contributed inference was therefore unreachable from `inference_list` for any
/// workspace, however complete the install. The law pins both halves of the reachability rule: the
/// contribution IS listed when the kind it contributes onto is owned by a package in the roster's
/// source set, and is NOT listed when it is not.
#[test]
fn declared_inferences_for_workspace_lists_an_extension_contributed_service_on_a_kind_it_reaches() {
    let workspace = open_workspace(plugin_only_catalog("neutral-host"));
    let declared = declared_inferences_for_workspace(&workspace).expect("cad is the sole plugin owner");
    let contributed: Vec<(&str, &str, &str)> = declared.iter().filter(|row| row.contributor != row.owner || row.owner != "neutral-host").map(|row| (row.owner.as_str(), row.artifact_kind.as_str(), row.inference_schema.as_str())).collect();
    assert_eq!(
        contributed,
        vec![("neutral-extension", "test.neutral-host.document", "test.neutral-host-extension.summary")],
        "the neutral fixture extension's own contributed inference, routed by its own contributor id"
    );
    assert_eq!(declared.iter().filter(|row| row.inference_schema == "test.neutral-host-extension.summary").count(), 1, "a contributed service is listed once, never once per source set it appears in");
}

#[test]
fn declared_inferences_for_workspace_omits_an_extension_contribution_onto_an_unreachable_kind() {
    let workspace = open_workspace(neutral_only_catalog());
    let declared = declared_inferences_for_workspace(&workspace).expect("wfc is the sole plugin owner");
    assert!(declared.iter().all(|row| row.artifact_kind.starts_with("test.neutral.")), "no contribution onto a kind this workspace does not own may reach the roster: {declared:?}");
}

#[test]
fn declared_inferences_for_workspace_is_plugin_unavailable_for_an_empty_catalog() {
    let workspace = open_workspace(empty_catalog());
    let error = declared_inferences_for_workspace(&workspace).expect_err("no plugin owner");
    assert_eq!(error.code, GatewayErrorCode::PluginUnavailable);
    assert!(error.retryable);
}

#[tokio::test]
async fn declared_inferences_for_artifact_is_empty_for_an_open_probe() {
    let workspace = open_workspace(neutral_only_catalog());
    workspace.ensure_probe_artifact("probe-inf", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let (schema, declared) = declared_inferences_for_artifact(&workspace, "probe-inf").expect("probe schema resolves");
    assert_eq!(schema, PROBE_SCHEMA);
    assert!(declared.is_empty(), "no plugin declares an inference against this crate's own probe schema");
}

#[test]
fn declared_inferences_for_artifact_is_not_found_for_an_unknown_id() {
    let workspace = open_workspace(neutral_only_catalog());
    let error = declared_inferences_for_artifact(&workspace, "does-not-exist").expect_err("never seen — the workspace's own /schema arm answers NOT_FOUND for a missing artifact");
    assert_eq!(error.code, GatewayErrorCode::NotFound);
    assert!(!error.retryable);
}

#[tokio::test]
async fn inference_get_on_an_open_probe_names_the_missing_service_not_found() {
    let workspace = open_workspace(neutral_only_catalog());
    workspace.ensure_probe_artifact("probe-get", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let mut registry = InMemoryToolRegistry::new();
    register_inference_tools(&mut registry, Some(workspace));
    let result = registry.call("inference_get", serde_json::json!({ "artifactId": "probe-get", "inferenceSchema": "test.neutral.wfc3d.solve" })).expect("registered tool");
    assert!(result.is_error);
    let payload = result.structured_content.expect("structured error payload");
    assert_eq!(payload["code"], "NOT_FOUND");
}

#[test]
fn inference_list_pages_the_roster_without_payload_contracts_unless_narrowed() {
    let workspace = open_workspace(plugin_only_catalog("neutral-host"));
    let roster = declared_inferences_for_workspace(&workspace).expect("roster");
    let mut registry = InMemoryToolRegistry::new();
    register_inference_tools(&mut registry, Some(workspace));
    let mut seen = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut arguments = serde_json::json!({ "limit": 1 });
        if let Some(cursor) = &cursor {
            arguments["cursor"] = serde_json::json!(cursor);
        }
        let page = registry.call("inference_list", arguments).expect("registered tool").structured_content.expect("structured content");
        assert_eq!(page["total"], roster.len());
        for row in page["declared"].as_array().unwrap() {
            assert!(row.get("payload").is_none(), "an unfiltered roster is metadata only: {row}");
            seen.push(row["inferenceSchema"].as_str().unwrap().to_string());
        }
        cursor = page["nextCursor"].as_str().map(str::to_string);
        if cursor.is_none() {
            break;
        }
    }
    assert_eq!(seen, roster.iter().map(|row| row.inference_schema.clone()).collect::<Vec<_>>());
    let narrowed = registry.call("inference_list", serde_json::json!({ "inferenceSchema": roster[0].inference_schema })).unwrap().structured_content.unwrap();
    assert_eq!(narrowed["declared"][0], serde_json::to_value(&roster[0]).unwrap(), "narrowed to one service the full declaration rides");
    let bogus = registry.call("inference_list", serde_json::json!({ "cursor": "bogus" })).unwrap();
    assert_eq!(bogus.structured_content.unwrap()["code"], "INPUT_INVALID");
}

//#endregion 🧪️Discovery

//#region 🧪️ExecutionSeam

#[test]
fn lookup_inference_distinguishes_no_such_service_from_execute() {
    let declared = vec![DeclaredInference {
        owner: "neutral".to_string(),
        artifact_kind: "test.neutral.wfc3d".to_string(),
        artifact_schema: "test.neutral.wfc3d".to_string(),
        artifact_schema_version: 1,
        inference_schema: "test.neutral.wfc3d.solve".to_string(),
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        contributor: "neutral".to_string(),
        depends_on: Vec::new(),
        payload: None,
    }];
    assert!(matches!(lookup_inference(&declared, "test.neutral.wfc3d.solve"), InferenceLookup::Execute(_)));
    assert!(matches!(lookup_inference(&declared, "no.such.schema"), InferenceLookup::NoSuchService));
}

#[test]
fn execute_lookup_reports_a_retryable_channel_not_wired_gap() {
    let item = DeclaredInference {
        owner: "neutral".to_string(),
        artifact_kind: "test.neutral.wfc3d".to_string(),
        artifact_schema: "test.neutral.wfc3d".to_string(),
        artifact_schema_version: 1,
        inference_schema: "test.neutral.wfc3d.solve".to_string(),
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        contributor: "neutral".to_string(),
        depends_on: Vec::new(),
        payload: None,
    };
    let error = execution_not_wired_error(&item);
    assert_eq!(error.code, GatewayErrorCode::PluginUnavailable);
    assert!(error.retryable);
    let payload = inference_job_payload("art-1", &item, "cancel-1");
    assert_eq!(payload.artifact_kind, "test.neutral.wfc3d");
    assert_eq!(payload.inference_schema, "test.neutral.wfc3d.solve");
}

//#endregion 🧪️ExecutionSeam

//#region 🧪️Resources

#[test]
fn a_non_inference_uri_falls_through_as_none() {
    for uri in ["semio://workspace", "semio://artifact/a", "semio://artifact/a/schema", "semio://artifact/a/history"] {
        assert!(read_inference_resource(uri, None).is_none(), "{uri}");
    }
}

#[test]
fn a_malformed_inference_uri_is_a_well_formed_not_found() {
    for uri in ["semio://artifact//inference", "semio://artifact/a/inference/", "semio://artifact/a/inference/field/extra"] {
        let result = read_inference_resource(uri, None).unwrap_or_else(|| panic!("{uri} must be recognized as ours"));
        let error = result.expect_err("malformed");
        assert_eq!(error.code, GatewayErrorCode::NotFound, "{uri}");
    }
}

#[test]
fn bare_tier_inference_index_read_is_retryable_plugin_unavailable() {
    let result = read_inference_resource("semio://artifact/a/inference", None).expect("ours");
    let error = result.expect_err("no workspace bound");
    assert_eq!(error.code, GatewayErrorCode::PluginUnavailable);
    assert!(error.retryable);
}

#[tokio::test]
async fn bound_tier_inference_index_read_lists_the_real_declared_roster() {
    let workspace = open_workspace(neutral_only_catalog());
    workspace.ensure_probe_artifact("probe-idx", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let result = read_inference_resource("semio://artifact/probe-idx/inference", Some(&workspace)).expect("ours");
    let contents = result.expect("bound workspace resolves");
    let body: serde_json::Value = serde_json::from_str(contents[0].text.as_ref().unwrap()).unwrap();
    assert_eq!(body["artifactKind"], PROBE_SCHEMA);
    assert_eq!(body["declared"].as_array().unwrap().len(), 0);
}

#[test]
fn bare_tier_inference_resources_list_is_empty() {
    assert!(inference_resources(None).is_empty());
}

#[tokio::test]
async fn bound_tier_inference_resources_list_names_every_known_artifact() {
    let workspace = open_workspace(neutral_only_catalog());
    workspace.ensure_probe_artifact("probe-list", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let resources = inference_resources(Some(&workspace));
    assert!(resources.iter().any(|resource| resource.uri == "semio://artifact/probe-list/inference"));
}

//#endregion 🧪️Resources

//#region 🧪️Execution

/// 🏗️ A tool registry with `inference_run` wired exactly the way the live binary wires it, plus the
/// shared `MockArtifactChannel` so the test can assert on the REAL `AppCommand::Infer` that left the
/// dispatch path. The workspace is a real `--folder` one over `catalog`, so the declared roster is
/// read from the plugins' own COMMITTED `🔣️.json` descriptors — no fixture roster is invented here.
fn inference_run_harness(catalog: Arc<Catalog>) -> (InMemoryToolRegistry, MockArtifactChannel, Arc<HeadlessWorkspace>) {
    let workspace = open_workspace(catalog.clone());
    let channel = MockArtifactChannel::new();
    for _ in 0..3{channel.bump_generation(0);}
    let actions = Arc::new(ActionAdapter::new(
        Box::new(ArtifactChannels::Mock(channel.clone())),
        Arc::new(HandleTable::new()),
        Arc::new(IdempotencyStore::new()),
        Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())),
        AutoApprovePolicy::Never,
        ClientInfo { name: "test".into(), version: "0".into() },
    ));
    let principal = AgentPrincipal::from_scope_names("agent:test", "claude-code", &["artifacts.read".to_string(), "jobs.spawn".to_string()], None);
    let mut registry = InMemoryToolRegistry::new();
    register_inference_job_tools(&mut registry, catalog, Some(workspace.clone()), actions, principal, SessionHandle::new("sess_inference"));
    (registry, channel, workspace)
}

fn call_inference_run(registry: &InMemoryToolRegistry, arguments: serde_json::Value) -> CallToolResult {
    registry.call("inference_run", arguments).expect("inference_run is registered")
}

/// 🧪️ An installed neutral service reaches the same registered command dispatcher.
#[tokio::test]
async fn inference_run_dispatches_a_neutral_declared_service_through_the_infer_command() {
    let (registry, channel, workspace) = inference_run_harness(plugin_only_catalog("neutral-remote"));
    workspace.bind_declared_artifact_kind("remote-doc", "neutral-remote", "neutral-remote.editor", "test.neutral-remote.document");
    let result = call_inference_run(
        &registry,
        serde_json::json!({ "documentGeneration":0,"retainedPolicy":{"maximumItems":1,"maximumCopyBytes":3,"maximumCapacityBytes":524288,"maximumReleaseBytes":1048576,"maximumDepth":128},"revision":7,"workUnits":11,"maximumElapsedMilliseconds":13, "artifactId": "remote-doc", "inferenceSchema": "test.neutral-remote.document.inference", "payload": { "probe": 1 }, "cancellationId": "cancel-neutral" }),
    );
    assert!(!result.is_error, "installed neutral inference must not be a tool error: {result:?}");
    let structured = result.structured_content.expect("inference_run answers structured content");
    assert_eq!(structured["status"], "SUCCEEDED");
    assert_eq!(structured["pluginId"], "neutral-remote");
    assert_eq!(structured["inferenceSchema"], "test.neutral-remote.document.inference");
    assert_eq!(structured["payload"], serde_json::json!({ "probe": 1 }), "the guest's own result payload, not a host-synthesised one");
    assert!(structured["jobId"].as_str().expect("a registry correlation id").starts_with("job_"));
    assert!(structured["jobHandle"].as_str().expect("the session-owned handle").starts_with("job_"));

    let log = channel.frame_log();
    assert_eq!(log.len(), 1, "exactly one command left the dispatch path: {log:?}");
    let AppCommand::Infer(command) = &log[0].1 else { panic!("expected an Infer command, got {:?}", log[0].1) };
    assert_eq!(command.plugin_id, "neutral-remote");
    assert_eq!(command.artifact_kind, "test.neutral-remote.document");
    assert_eq!(command.inference_schema, "test.neutral-remote.document.inference");
    assert_eq!(command.cancellation_id, "cancel-neutral");
}

/// 💡️ …and a service that was previously `channel.not-wired` for ALL of its life — neutral owner's own
/// `test.neutral.wfc3d.solve` — travels the identical route with no per-plugin special case anywhere.
#[tokio::test]
async fn inference_run_dispatches_a_previously_not_wired_service_identically() {
    let (registry, channel, workspace) = inference_run_harness(neutral_only_catalog());
    workspace.bind_declared_artifact_kind("wfc-doc", "neutral", "neutral.editor", "test.neutral.wfc3d");
    let result = call_inference_run(&registry, serde_json::json!({ "documentGeneration":0,"retainedPolicy":{"maximumItems":1,"maximumCopyBytes":3,"maximumCapacityBytes":524288,"maximumReleaseBytes":1048576,"maximumDepth":128},"revision":7,"workUnits":11,"maximumElapsedMilliseconds":13, "artifactId": "wfc-doc", "inferenceSchema": "test.neutral.wfc3d.solve", "cancellationId":"original wfc cancellation","payload": { "seed": 7 } }));
    assert!(!result.is_error, "neutral inference must not be a tool error: {result:?}");
    let structured = result.structured_content.expect("structured content");
    assert_eq!(structured["status"], "SUCCEEDED");
    assert_eq!(structured["pluginId"], "neutral");
    assert_eq!(structured["payload"], serde_json::json!({ "seed": 7 }));

    let log = channel.frame_log();
    let AppCommand::Infer(command) = &log[0].1 else { panic!("expected an Infer command, got {:?}", log[0].1) };
    assert_eq!(command.plugin_id, "neutral");
    assert_eq!(command.inference_schema, "test.neutral.wfc3d.solve");
    assert_eq!(command.cancellation_id,"original wfc cancellation");
}

/// 🚫️ An inference nobody declares is a typed `NOT_FOUND` naming both halves of the pair — never a
/// silent empty result and never a guessed plugin.
#[tokio::test]
async fn inference_run_refuses_an_undeclared_service() {
    let (registry, channel, workspace) = inference_run_harness(neutral_only_catalog());
    workspace.bind_declared_artifact_kind("wfc-doc", "neutral", "neutral.editor", "test.neutral.wfc3d");
    let result = call_inference_run(&registry, serde_json::json!({ "documentGeneration":0,"retainedPolicy":{"maximumItems":1,"maximumCopyBytes":3,"maximumCapacityBytes":524288,"maximumReleaseBytes":1048576,"maximumDepth":128},"revision":7,"workUnits":11,"maximumElapsedMilliseconds":13, "artifactId": "wfc-doc", "inferenceSchema": "test.neutral.wfc3d.nonexistent","cancellationId":"original undeclared cancellation" }));
    assert!(result.is_error);
    assert_eq!(result.structured_content.expect("structured error payload")["code"], "NOT_FOUND");
    assert!(channel.frame_log().is_empty(), "an undeclared service must never reach a plugin channel");
}

/// 🗂️ The artifact kind is the stored document's, never the caller's: a service another kind declares is the same typed
/// `NOT_FOUND` `inference_get` answers, and no plugin channel is touched.
#[tokio::test]
async fn inference_run_refuses_a_service_the_stored_kind_does_not_declare_like_inference_get() {
    let (mut registry, channel, workspace) = inference_run_harness(neutral_only_catalog());
    workspace.ensure_probe_artifact("probe-mismatch", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    register_inference_tools(&mut registry, Some(workspace));
    let read = registry.call("inference_get", serde_json::json!({ "artifactId": "probe-mismatch", "inferenceSchema": "test.neutral.wfc3d.solve" })).expect("registered tool");
    let run = call_inference_run(&registry, serde_json::json!({ "documentGeneration":0,"retainedPolicy":{"maximumItems":1,"maximumCopyBytes":3,"maximumCapacityBytes":524288,"maximumReleaseBytes":1048576,"maximumDepth":128},"revision":7,"workUnits":11,"maximumElapsedMilliseconds":13, "artifactId": "probe-mismatch", "inferenceSchema": "test.neutral.wfc3d.solve", "cancellationId":"mismatch cancellation","payload": { "seed": 7 } }));
    assert!(read.is_error && run.is_error);
    let (read, run) = (read.structured_content.expect("structured error payload"), run.structured_content.expect("structured error payload"));
    assert_eq!(run["code"], "NOT_FOUND");
    assert_eq!(run["message"], read["message"], "inference_run and inference_get resolve the stored kind through one path");
    assert_eq!(run["message"], format!("no inference service `test.neutral.wfc3d.solve` is declared for artifact kind `{PROBE_SCHEMA}`"));
    assert!(channel.frame_log().is_empty(), "a mismatched kind must never reach a plugin channel");
}

/// 🪪️ Without the document there is no stored kind to resolve: `artifactId` is required, and a caller-supplied
/// `artifactKind` is no substitute for it.
#[tokio::test]
async fn inference_run_requires_the_artifact_that_owns_the_kind() {
    let (registry, channel, _workspace) = inference_run_harness(neutral_only_catalog());
    let result = call_inference_run(&registry, serde_json::json!({ "documentGeneration":0,"retainedPolicy":{"maximumItems":1,"maximumCopyBytes":3,"maximumCapacityBytes":524288,"maximumReleaseBytes":1048576,"maximumDepth":128},"revision":7,"workUnits":11,"maximumElapsedMilliseconds":13, "artifactKind": "test.neutral.wfc3d", "inferenceSchema": "test.neutral.wfc3d.solve", "cancellationId":"kindless cancellation" }));
    assert!(result.is_error);
    assert_eq!(result.structured_content.expect("structured error payload")["code"], "INPUT_INVALID");
    assert!(channel.frame_log().is_empty());
}

/// 🔐️ A principal without `jobs.spawn` is refused by the gateway's OWN policy engine before any
/// plugin is touched — the same scope gate every other inference tool applies.
#[tokio::test]
async fn inference_run_is_scope_gated() {
    let catalog = neutral_only_catalog();
    let workspace = open_workspace(catalog.clone());
    let channel = MockArtifactChannel::new();
    let actions = Arc::new(ActionAdapter::new(
        Box::new(ArtifactChannels::Mock(channel.clone())),
        Arc::new(HandleTable::new()),
        Arc::new(IdempotencyStore::new()),
        Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())),
        AutoApprovePolicy::Never,
        ClientInfo { name: "test".into(), version: "0".into() },
    ));
    let mut registry = InMemoryToolRegistry::new();
    register_inference_job_tools(&mut registry, catalog, Some(workspace), actions, AgentPrincipal::from_scope_names("agent:test", "claude-code", &[], None), SessionHandle::new("sess_unscoped"));
    let result = call_inference_run(&registry, serde_json::json!({ "documentGeneration":0,"retainedPolicy":{"maximumItems":1,"maximumCopyBytes":3,"maximumCapacityBytes":524288,"maximumReleaseBytes":1048576,"maximumDepth":128},"revision":7,"workUnits":11,"maximumElapsedMilliseconds":13, "artifactId": "wfc-doc", "inferenceSchema": "test.neutral.wfc3d.solve" }));
    assert!(result.is_error);
    assert!(channel.frame_log().is_empty());
}

/// 📖️ `inference_get` answers the result `inference_run` retained, in the run's own output shape, and names the missing run before any run happened.
#[tokio::test]
async fn inference_get_reads_the_retained_run_result() {
    let (mut registry, _channel, workspace) = inference_run_harness(neutral_only_catalog());
    workspace.bind_declared_artifact_kind("probe-retained", "neutral", "neutral.editor", "test.neutral.wfc3d");
    register_inference_tools(&mut registry, Some(workspace));
    let read = || registry.call("inference_get", serde_json::json!({ "artifactId": "probe-retained", "inferenceSchema": "test.neutral.wfc3d.solve" })).expect("registered tool");
    assert_eq!(read().structured_content.expect("structured error payload")["code"], "NOT_FOUND");
    let run = call_inference_run(&registry, serde_json::json!({ "documentGeneration":0,"retainedPolicy":{"maximumItems":1,"maximumCopyBytes":3,"maximumCapacityBytes":524288,"maximumReleaseBytes":1048576,"maximumDepth":128},"revision":7,"workUnits":11,"maximumElapsedMilliseconds":13, "artifactId": "probe-retained", "inferenceSchema": "test.neutral.wfc3d.solve", "cancellationId":"retained wfc cancellation","payload": { "seed": 7 } }));
    assert!(!run.is_error, "{run:?}");
    let read = read();
    assert!(!read.is_error, "{read:?}");
    let structured = read.structured_content.expect("structured result");
    assert_eq!(structured, run.structured_content.expect("run result"));
    assert_eq!(structured["payload"], serde_json::json!({ "seed": 7 }));
}

//#endregion 🧪️Execution

//#region 🧪️PayloadContract

/// 📜️ One declared row carrying the contract a re-described neutral owner publishes.
fn contract_row(required: bool, input_schema: &str) -> DeclaredInference {
    DeclaredInference {
        owner: "neutral".to_string(),
        artifact_kind: "test.neutral.bitmap".to_string(),
        artifact_schema: "test.neutral.bitmap".to_string(),
        artifact_schema_version: 1,
        inference_schema: "test.neutral.bitmap.solve".to_string(),
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        contributor: "neutral".to_string(),
        depends_on: Vec::new(),
        payload: Some(semio_framework::InferencePayloadContract {
            payload_schema_id: "test.neutral.bitmap.inference.request.v1".to_string(),
            input_schema: input_schema.to_string(),
            output_schema: "{}".to_string(),
            progress_unit: "cells".to_string(),
            artifact_binding: Some(semio_framework::InferenceArtifactBinding { field: "document".to_string(), encoding: semio_framework::INFERENCE_ARTIFACT_PACK_BASE64.to_string(), required }),
            commit: None,
        }),
    }
}

/// 🚧️ The refusal `📓️pz2-puzzle-describe-under-budget.md` §5.2 asked for: an artifact-bound
/// inference called with neither `artifactId` nor `payload` answers `INPUT_INVALID` naming
/// `artifactId` — machine-readable in `details.field` — instead of dispatching `{}` into a guest
/// that answers `missing field 'snapshot'` after a whole component compile.
#[test]
fn an_artifact_bound_inference_without_an_artifact_is_input_invalid_naming_artifact_id() {
    let error = validate_inference_request(&contract_row(true, "{\"type\":\"object\"}"), None, None).expect_err("an artifact-bound inference needs an artifact");
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
    assert_eq!(error.details.get("field").and_then(serde_json::Value::as_str), Some("artifactId"));
    assert!(error.message.contains("payload.document"), "the refusal names the field the binding fills: {}", error.message);
}

/// ✅️ …and the same call WITH an artifact passes the gate, so the refusal is a gate and not a wall.
#[test]
fn an_artifact_bound_inference_with_an_artifact_is_admitted() {
    validate_inference_request(&contract_row(true, "{\"type\":\"object\"}"), None, Some("art-1")).expect("naming the artifact is the whole requirement");
}

/// 🧾️ A caller-authored payload is checked against the contract's OWN `required` list, and the
/// refusal names the missing field rather than the tool.
#[test]
fn a_payload_missing_a_contract_required_field_names_that_field() {
    let row = contract_row(false, "{\"type\":\"object\",\"required\":[\"snapshot\"]}");
    let payload = serde_json::json!({ "checkpoint": [] });
    let error = validate_inference_request(&row, Some(&payload), None).expect_err("a required field is missing");
    assert_eq!(error.details.get("field").and_then(serde_json::Value::as_str), Some("snapshot"));
}

/// 🫙 An inference that publishes no contract at all and is called with no payload says so — the
/// honest answer when nothing in the tree can tell a client what to send.
#[test]
fn an_unpublished_contract_refuses_by_naming_payload_and_its_owner() {
    let mut row = contract_row(true, "{}");
    row.payload = None;
    let error = validate_inference_request(&row, None, None).expect_err("nothing can build this body");
    assert_eq!(error.details.get("field").and_then(serde_json::Value::as_str), Some("payload"));
    assert!(error.message.contains("neutral"), "the refusal names the plugin that must declare one: {}", error.message);
}

/// 📜️ The contract a plugin commits in its descriptor is the contract `inference_list` publishes —
/// one declaration, carried, never re-derived.
#[test]
fn a_committed_contract_reaches_the_published_roster_row() {
    let metadata = semio_framework::ContributedInferenceMetadata {
        owner: "neutral".into(),
        artifact_kind: "test.neutral.bitmap".into(),
        artifact_schema: "test.neutral.bitmap".into(),
        artifact_schema_version: 1,
        inference_schema: "test.neutral.bitmap.solve".into(),
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        contributor: "neutral".into(),
        depends_on: Vec::new(),
        payload: contract_row(true, "{\"type\":\"object\"}").payload,
    };
    let row = DeclaredInference::from(&metadata);
    let published = serde_json::to_value(&row).expect("a roster row serialises");
    assert_eq!(published["payload"]["payloadSchemaId"], "test.neutral.bitmap.inference.request.v1");
    assert_eq!(published["payload"]["artifactBinding"]["field"], "document");
    assert_eq!(published["payload"]["progressUnit"], "cells");
}

//#endregion 🧪️PayloadContract

/// 📜️ A READ of an artifact-bound inference is still a gap, but it is now an INSTRUCTION: the
/// refusal names `inference_run`, the field the binding fills, and carries the whole published
/// contract in its details — so a client learns what to send in the same round trip it asked in.
#[test]
fn a_read_of_an_artifact_bound_inference_answers_with_its_contract() {
    let error = execution_not_wired_error(&contract_row(true, "{\"type\":\"object\"}"));
    assert_eq!(error.code, GatewayErrorCode::PluginUnavailable);
    assert!(error.retryable);
    assert!(error.message.contains("inference_run") && error.message.contains("payload.document"), "{}", error.message);
    assert_eq!(error.details["payload"]["payloadSchemaId"], "test.neutral.bitmap.inference.request.v1");
    assert_eq!(error.details["payload"]["artifactBinding"]["field"], "document");
}

/// 🫙 …and a row with no published contract keeps the older wording, so nothing is claimed for a
/// plugin that has declared nothing.
#[test]
fn a_read_of_an_unbound_inference_keeps_its_plain_refusal() {
    let mut row = contract_row(true, "{}");
    row.payload = None;
    let error = execution_not_wired_error(&row);
    assert!(error.message.contains("carries no canonical request payload"), "{}", error.message);
    assert!(error.details["payload"].is_null());
}

/// 📏️ Requested retained limits use exact bounded axes, without granting native authority.
#[test]
fn inference_requested_retained_policy_has_exact_axes() {
 let source:serde_json::Value=serde_json::from_str(fixture_text!("../../../💡️inference/🧪️tests/🧫️fixtures/call-request.json")).unwrap();
 let policy=&source["retainedPolicy"];let admitted=inference_retained_policy(policy).unwrap();
 assert_eq!((admitted.maximum_items,admitted.maximum_copy_bytes,admitted.maximum_capacity_bytes,admitted.maximum_release_bytes,admitted.maximum_depth),(1,3,524288,1048576,128));
 for axis in ["maximumItems","maximumCopyBytes","maximumCapacityBytes","maximumReleaseBytes","maximumDepth"] {
  let mut missing=policy.clone();missing.as_object_mut().unwrap().remove(axis);assert!(inference_retained_policy(&missing).is_err());
  for value in [serde_json::json!(-1),serde_json::json!(4294967296u64)] {let mut denied=policy.clone();denied[axis]=value;assert!(inference_retained_policy(&denied).is_err());}
 }
 let mut extra=policy.clone();extra["extra"]=serde_json::json!(0);assert!(inference_retained_policy(&extra).is_err());
 let mut zero=policy.clone();zero["maximumItems"]=serde_json::json!(0);assert_eq!(inference_retained_policy(&zero).unwrap().maximum_items,0);
}

/// 🧑‍💻️ Public work data borrows cancellation and refuses serialized private source authority.
#[test]
fn inference_request_data_preserves_bounds_without_accepting_raw_turn() {
 let source:serde_json::Value=serde_json::from_str(fixture_text!("../../../💡️inference/🧪️tests/🧫️fixtures/call-request.json")).unwrap();
 let pointer=source["cancellationId"].as_str().unwrap().as_ptr();
 let (request,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||inference_call_request(&source));let request=request.unwrap();
 assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 assert_eq!((request.document_generation,request.revision,request.work_units,request.maximum_elapsed_milliseconds),(3,7,11,13));
 assert_eq!(request.cancellation_id.as_ptr(),pointer);assert_eq!(request.retained_policy.maximum_copy_bytes,3);
 let oracle:serde_json::Value=serde_json::from_str(&source.to_string()).unwrap();assert_eq!(oracle["documentGeneration"],request.document_generation);assert_eq!(oracle["retainedPolicy"]["maximumCopyBytes"],request.retained_policy.maximum_copy_bytes);
 for field in ["retainedPolicy","revision","documentGeneration","cancellationId","workUnits","maximumElapsedMilliseconds"] {let mut denied=source.clone();denied.as_object_mut().unwrap().remove(field);assert!(inference_call_request(&denied).is_err());}
 for field in ["revision","documentGeneration","workUnits","maximumElapsedMilliseconds"] {
  for value in [serde_json::json!(-1),serde_json::json!(1.5),serde_json::json!(9007199254740992u64)] {let mut denied=source.clone();denied[field]=value;assert!(inference_call_request(&denied).is_err());}
 }
 for (field,value) in [("maximumElapsedMilliseconds",serde_json::json!(0)),("workUnits",serde_json::json!(0)),("cancellationId",serde_json::json!(""))] {let mut denied=source.clone();denied[field]=value;assert!(inference_call_request(&denied).is_err());}
 let mut denied=source.clone();denied["turn"]=serde_json::json!({"operation":71,"generation":3,"epoch":19});assert!(inference_call_request(&denied).is_err());
 let mut requested=source.clone();requested["workUnits"]=serde_json::json!(65);assert_eq!(inference_call_request(&requested).unwrap().work_units,65);
}

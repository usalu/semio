//! 🧱️ Artifact_quick of the tools-gateway crate: Artifact, ui, context resource and prompt tools.

use semio_framework_test_fixtures::fixture_text;
use std::sync::Arc;
use crate::artifact::{base64_encode, register_artifact_tools as register_owned_artifact_tools};
use semio_os_mcp_foundation::handles::{HandleTable, SessionHandle};
use semio_os_mcp_catalog::catalog::{CapabilityAudience, CapabilityDefinition, CapabilityKind, CapabilityOwner, CapabilityPresentation, CapabilityRef, CapabilitySource, Catalog, CatalogSource, ToolExposure, compile};
use semio_os_mcp_port::policy::AgentPrincipal;
use semio_os_mcp_probe_document::probe_document::PROBE_SCHEMA;
use semio_os_mcp_schema::schema::{UNTRUSTED_CONTENT_NOTICE, UNTRUSTED_CONTENT_SCHEMA, artifact_create_input_schema, artifact_create_output_schema, artifact_export_input_schema, artifact_export_output_schema, artifact_open_input_schema, artifact_open_output_schema, artifact_snapshot_input_schema, artifact_snapshot_output_schema, artifact_validate_input_schema, artifact_validate_output_schema};
use semio_os_mcp_wire::protocol::{CallToolResult, GatewayBackend, InMemoryToolRegistry, ToolRegistry};
use semio_os_mcp_workspace::headless_workspace_state::HeadlessWorkspace;

/// 🧪️ Reads a committed fixture from the package directory at run time instead of embedding it in the test binary.


fn register_artifact_tools(registry: &mut InMemoryToolRegistry, workspace: Option<Arc<HeadlessWorkspace>>, principal: AgentPrincipal) {
    register_owned_artifact_tools(registry, workspace, principal, Arc::new(HandleTable::new()), SessionHandle::new("test-session"));
}

const ARTIFACT_TOOL_NAMES: [&str; 5] = ["artifact_open", "artifact_create", "artifact_validate", "artifact_snapshot", "artifact_export"];

/// 🪪️ A principal holding every scope the artifact tools declare.
fn full_principal() -> AgentPrincipal {
    AgentPrincipal::from_scope_names("agent:test", "test", &["workspace.read".to_string(), "artifact.write".to_string()], None)
}

#[test]
fn every_artifact_tool_refuses_a_principal_without_its_scope_before_it_reads_its_arguments() {
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, None, AgentPrincipal::from_scope_names("agent:reader", "reader", &["workspace.read".to_string()], None));
    let created = registry.call("artifact_create", serde_json::json!({})).expect("artifact_create registered");
    assert!(created.is_error);
    assert_eq!(created.structured_content.as_ref().expect("typed error")["code"], "PERMISSION_DENIED", "a read-only principal is refused before any argument or workspace check: {:?}", created.structured_content);
    let mut none = InMemoryToolRegistry::new();
    register_artifact_tools(&mut none, None, AgentPrincipal::from_scope_names("agent:nobody", "nobody", &[], None));
    for tool in ARTIFACT_TOOL_NAMES {
        let answer = none.call(tool, serde_json::json!({})).expect("tool registered");
        assert_eq!(answer.structured_content.as_ref().expect("typed error")["code"], "PERMISSION_DENIED", "{tool} without any scope");
    }
    let opened = registry.call("artifact_open", serde_json::json!({})).expect("artifact_open registered");
    assert_ne!(opened.structured_content.as_ref().expect("typed error")["code"], "PERMISSION_DENIED", "workspace.read admits artifact_open");
}

fn empty_catalog() -> Arc<Catalog> {
    Arc::new(compile(&CatalogSource::default(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).expect("empty catalog source compiles"))
}

/// 🧪️ A minimal, self-built (never `🧫️fixtures`, reserved for `🗂️catalog`/`🔎️search`/`🧠️context`/
/// `🧪️conformance`'s own tests) single-`CapabilityOwner::Plugin` catalog — just enough for
/// `require_workspace_has_a_plugin`/`require_resolvable_export_plugin` to resolve exactly one id,
/// so tier 3 is reachable without a real installed wasm plugin.
fn single_plugin_catalog(plugin_id: &str) -> Arc<Catalog> {
    let probe_capability = CapabilityDefinition {
        id: CapabilityRef("test.probe".to_string()),
        version: 1,
        owner: CapabilityOwner::Plugin { plugin_id: plugin_id.to_string(), label: None, app_id: None, window_kind_id: None, mode_id: None },
        kind: CapabilityKind::Query,
        audience: CapabilityAudience::Agent,
        title: "Test Probe".to_string(),
        description: "test-only capability so this workspace resolves exactly one plugin".to_string(),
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
    let source = CatalogSource { gateway: vec![probe_capability], ..Default::default() };
    Arc::new(compile(&source, semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).expect("single-plugin source compiles"))
}

fn assert_object_typed_2020_12(schema: &serde_json::Value) {
    assert_eq!(schema.get("$schema").and_then(serde_json::Value::as_str), Some("https://json-schema.org/draft/2020-12/schema"));
    assert_eq!(schema.get("type").and_then(serde_json::Value::as_str), Some("object"), "schema: {schema}");
}

#[test]
fn every_artifact_tool_registers_under_its_declared_name() {
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, None, full_principal());
    let tools = registry.list();
    assert_eq!(tools.len(), 5, "tools: {:?}", tools.iter().map(|tool| &tool.name).collect::<Vec<_>>());
    for name in ARTIFACT_TOOL_NAMES {
        assert!(tools.iter().any(|tool| tool.name == name), "missing tool {name}");
    }
}

#[test]
fn every_top_level_schema_is_object_typed_2020_12() {
    for schema in [
        artifact_open_input_schema(),
        artifact_open_output_schema(),
        artifact_create_input_schema(),
        artifact_create_output_schema(),
        artifact_validate_input_schema(),
        artifact_validate_output_schema(),
        artifact_snapshot_input_schema(),
        artifact_snapshot_output_schema(),
        artifact_export_input_schema(),
        artifact_export_output_schema(),
    ] {
        assert_object_typed_2020_12(&schema);
    }
}

#[test]
fn no_workspace_bound_is_a_retryable_plugin_unavailable_for_every_artifact_tool() {
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, None, full_principal());
    let arguments_by_tool = [
        ("artifact_open", serde_json::json!({ "artifactId": "a" })),
        ("artifact_create", serde_json::json!({ "artifactId": "a", "kind": "k" })),
        ("artifact_validate", serde_json::json!({ "artifactId": "a" })),
        ("artifact_snapshot", serde_json::json!({ "artifactId": "a" })),
        ("artifact_export", serde_json::json!({ "artifactId": "a" })),
    ];
    for (name, arguments) in arguments_by_tool {
        let result = registry.call(name, arguments).unwrap_or_else(|error| panic!("{name} must be a known tool name: {error:?}"));
        assert!(result.is_error, "{name} must fail with no workspace bound");
        let structured = result.structured_content.expect("structured content");
        assert_eq!(structured["code"], "PLUGIN_UNAVAILABLE", "{name}: {structured}");
        assert_eq!(structured["retryable"], true, "{name}: {structured}");
    }
}

#[test]
fn missing_required_field_is_input_invalid_before_any_workspace_check() {
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, None, full_principal());
    let empty_arguments_by_tool = ["artifact_open", "artifact_create", "artifact_validate", "artifact_snapshot", "artifact_export"];
    for name in empty_arguments_by_tool {
        let result = registry.call(name, serde_json::json!({})).unwrap();
        assert!(result.is_error, "{name} must reject a missing required field");
        assert_eq!(result.structured_content.unwrap()["code"], "INPUT_INVALID", "{name}");
    }
}

#[test]
fn missing_artifact_is_not_found_without_plugin_ownership() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = Arc::new(HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens"));
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(workspace), full_principal());
    let result = registry.call("artifact_open", serde_json::json!({ "artifactId": "whatever" })).unwrap();
    assert!(result.is_error);
    assert_eq!(result.structured_content.unwrap()["code"], "NOT_FOUND");
}

#[test]
fn artifact_create_then_open_round_trips_without_any_plugin() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = Arc::new(HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens"));
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(workspace), full_principal());

    let created = registry.call("artifact_create", serde_json::json!({ "artifactId": "doc-1", "kind": "os.agent.probe/v1", "initial": { "n": 1 } })).unwrap();
    assert!(!created.is_error, "{created:?}");
    let created_structured = created.structured_content.expect("structured content");
    assert_eq!(created_structured["artifactId"], "doc-1");
    assert_eq!(created_structured["contentStamp"]["kind"], "snapshot-content/v1");

    let duplicate = registry.call("artifact_create", serde_json::json!({ "artifactId": "doc-1", "kind": "os.agent.probe/v1" })).unwrap();
    assert!(duplicate.is_error, "creating the same id twice must not silently no-op");
    assert_eq!(duplicate.structured_content.unwrap()["code"], "PRECONDITION_FAILED");

    let opened = registry.call("artifact_open", serde_json::json!({ "artifactId": "doc-1" })).unwrap();
    assert!(!opened.is_error, "{opened:?}");
    let opened_structured = opened.structured_content.expect("structured content");
    assert_eq!(opened_structured["artifactId"], "doc-1");
    assert!(opened_structured["sizeBytes"].as_u64().unwrap_or(0) > 0, "a real committed edit persists non-empty bytes: {opened_structured}");

    let missing = registry.call("artifact_open", serde_json::json!({ "artifactId": "does-not-exist" })).unwrap();
    assert!(missing.is_error);
    assert_eq!(missing.structured_content.unwrap()["code"], "NOT_FOUND");
}

#[test]
fn artifact_validate_uses_the_owned_pair_decoder_without_a_plugin() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact("doc-2", serde_json::json!({}).into())).expect("seed");
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(Arc::new(workspace)), full_principal());
    let result = registry.call("artifact_validate", serde_json::json!({ "artifactId": "doc-2" })).unwrap();
    assert!(!result.is_error, "{result:?}");
    let structured = result.structured_content.unwrap();
    assert_eq!(structured["artifactId"], "doc-2");
    assert_eq!(structured["schema"], PROBE_SCHEMA);
    assert_eq!(structured["validation"], "canonical-pair");
    assert_eq!(structured["valid"], true);
}

#[test]
fn the_content_stamp_follows_the_content_alone_while_the_history_position_keeps_moving() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/content-stamp.json")).expect("fixture");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = Arc::new(HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), single_plugin_catalog("test-plugin"), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens"));
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(Arc::clone(&workspace)), full_principal());
    ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact("doc-stamp", fixture["initial"].clone().into())).expect("seed");
    let stamp = || registry.call("artifact_snapshot", serde_json::json!({ "artifactId": "doc-stamp" })).unwrap().structured_content.expect("snapshot")["contentStamp"]["contentSha256"].as_str().expect("stamp").to_string();
    let mut seen = std::collections::BTreeMap::new();
    let mut positions = std::collections::BTreeSet::new();
    for step in fixture["steps"].as_array().expect("steps") {
        match step["do"].as_str().expect("do") {
            "apply" => drop(::semio_framework_async::poll::resolve_ready(workspace.apply_probe_mutation("doc-stamp", step["value"].clone().into())).expect("apply")),
            "undo" => drop(::semio_framework_async::poll::resolve_ready(workspace.undo_probe_mutation("doc-stamp")).expect("undo")),
            "redo" => drop(::semio_framework_async::poll::resolve_ready(workspace.redo_probe_mutation("doc-stamp")).expect("redo")),
            other => panic!("unknown step {other}"),
        }
        let (content, digest) = (step["content"].as_str().expect("content").to_string(), stamp());
        assert_eq!(seen.entry(content.clone()).or_insert_with(|| digest.clone()), &digest, "{step}");
        positions.insert(format!("{:?}", ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact("doc-stamp", serde_json::Value::Null.into())).expect("position")));
    }
    assert_eq!(seen.values().collect::<std::collections::BTreeSet<_>>().len(), seen.len(), "different content, different stamp");
    assert!(positions.len() > seen.len(), "equal content is reached at different history positions: {positions:?}");
}

#[test]
fn artifact_snapshot_returns_real_bytes_for_the_current_revision_and_rejects_a_stale_one() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), single_plugin_catalog("test-plugin"), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact("doc-3", serde_json::json!({ "n": 7 }).into())).expect("seed");
    let mut registry = InMemoryToolRegistry::new();
    let workspace = Arc::new(workspace);
    register_artifact_tools(&mut registry, Some(Arc::clone(&workspace)), full_principal());

    let current = registry.call("artifact_snapshot", serde_json::json!({ "artifactId": "doc-3" })).unwrap();
    assert!(!current.is_error, "{current:?}");
    let structured = current.structured_content.expect("structured content");
    assert!(structured["packBytes"].as_u64().unwrap_or(0) > 0, "a real committed edit snapshots non-empty bytes: {structured}");

    let stamp = structured["contentStamp"].clone();
    let matching = registry.call("artifact_snapshot", serde_json::json!({ "artifactId": "doc-3", "contentStamp": stamp.clone() })).unwrap();
    assert!(!matching.is_error, "{matching:?}");
    ::semio_framework_async::poll::resolve_ready(workspace.apply_probe_mutation("doc-3", serde_json::json!({ "n": 8 }).into())).expect("real later edit");
    let stale = registry.call("artifact_snapshot", serde_json::json!({ "artifactId": "doc-3", "contentStamp": stamp })).unwrap();
    assert!(stale.is_error, "a mismatched revision must not silently answer with the current snapshot");
    assert_eq!(stale.structured_content.unwrap()["code"], "PRECONDITION_FAILED");
}

#[test]
fn artifact_export_never_fabricates_a_successful_export() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), single_plugin_catalog("test-plugin"), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact("doc-4", serde_json::json!({}).into())).expect("seed");
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(Arc::new(workspace)), full_principal());
    let result = registry.call("artifact_export", serde_json::json!({ "artifactId": "doc-4", "format": "pdf" })).unwrap();
    assert!(result.is_error, "no live export command is wired yet — this must never silently succeed");
}

/// 🧷️ The canary itself plus its base64 spelling for each of its three byte alignments: a document's
/// bytes reach a result base64-encoded at an unknown offset, and one of these three is then verbatim
/// in it.
fn canary_needles(canary: &str) -> Vec<String> {
    let bytes = canary.as_bytes();
    let aligned = (0..3).map(|shift| &bytes[shift..]).map(|tail| base64_encode(&tail[..tail.len() / 3 * 3]));
    std::iter::once(canary.to_string()).chain(aligned).collect()
}

/// ✂️ `value` with every untrusted envelope cut out, collecting the envelopes it held.
fn outside_untrusted(value: &serde_json::Value, envelopes: &mut Vec<serde_json::Value>) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => serde_json::Value::Object(
            map.iter()
                .filter_map(|(key, member)| {
                    if key == "untrusted" && member["schema"] == UNTRUSTED_CONTENT_SCHEMA {
                        envelopes.push(member.clone());
                        None
                    } else {
                        Some((key.clone(), outside_untrusted(member, envelopes)))
                    }
                })
                .collect(),
        ),
        serde_json::Value::Array(items) => serde_json::Value::Array(items.iter().map(|item| outside_untrusted(item, envelopes)).collect()),
        other => other.clone(),
    }
}

fn names_canary(text: &str, needles: &[String]) -> bool {
    needles.iter().any(|needle| text.contains(needle.as_str()))
}

fn tool_result_json(result: &CallToolResult) -> serde_json::Value {
    serde_json::json!({ "content": serde_json::to_value(&result.content).expect("content serializes"), "structuredContent": result.structured_content.clone() })
}

#[test]
fn document_authored_content_reaches_an_agent_only_inside_the_untrusted_envelope() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../🗿️artifact/🧪️tests/🧫️fixtures/🧷️untrusted-content-law.json")).expect("law fixture parses");
    let canary = law["canary"].as_str().expect("canary");
    let needles = canary_needles(canary);
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = Arc::new(HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), single_plugin_catalog("test-plugin"), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens"));
    ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact("doc-canary", serde_json::json!({ "text": canary }).into())).expect("seed");
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(workspace.clone()), full_principal());
    let (pack, spr) = workspace.read_artifact_bytes("doc-canary").expect("reads").expect("exists");

    let snapshot = tool_result_json(&registry.call("artifact_snapshot", serde_json::json!({ "artifactId": "doc-canary" })).expect("answers"));
    let resource: serde_json::Value = serde_json::from_str(workspace.read_resource("semio://artifact/doc-canary").expect("reads")[0].text.as_deref().expect("text")).expect("json body");
    for carried in [snapshot, resource] {
        let mut envelopes = Vec::new();
        let outside = outside_untrusted(&carried, &mut envelopes);
        assert!(!names_canary(&outside.to_string(), &needles), "the canary leaked outside the envelope: {outside}");
        assert_eq!(envelopes.len(), 1, "one envelope per carrier: {carried}");
        let envelope = &envelopes[0];
        assert!(names_canary(&envelope["content"].to_string(), &needles), "the carrier must really carry the document's canary: {envelope}");
        assert_eq!(envelope["notice"], UNTRUSTED_CONTENT_NOTICE);
        assert_eq!(envelope["provenance"]["source"], "artifact-body");
        assert_eq!(envelope["provenance"]["artifactId"], "doc-canary");
        assert_eq!(envelope["provenance"]["artifactKind"], PROBE_SCHEMA);
        assert_eq!(envelope["provenance"]["authors"], serde_json::json!({ "kind": "local-principal", "principal": "agent:test" }));
        assert_eq!(envelope["provenance"]["revision"]["contentSha256"], framework_hash::sha256_hex(&[pack.as_slice(), spr.as_slice()].concat()));
        assert!(!envelope["provenance"]["revision"]["headEditId"].as_str().unwrap_or_default().is_empty(), "a committed probe names its head: {envelope}");
    }

    for (tool, arguments) in [("artifact_open", serde_json::json!({ "artifactId": "doc-canary" })), ("artifact_validate", serde_json::json!({ "artifactId": "doc-canary" })), ("artifact_export", serde_json::json!({ "artifactId": "doc-canary" }))] {
        let observed = tool_result_json(&registry.call(tool, arguments).expect("answers"));
        assert!(!names_canary(&observed.to_string(), &needles), "{tool} forwarded document content outside any envelope: {observed}");
    }
    for uri in ["semio://artifact/doc-canary/schema", "semio://artifact/doc-canary/history", "semio://workspace", "semio://workspace/artifacts"] {
        let observed = workspace.read_resource(uri).map(|contents| contents.into_iter().filter_map(|content| content.text).collect::<Vec<_>>().join("\n")).unwrap_or_else(|error| error.message);
        assert!(!names_canary(&observed, &needles), "{uri} forwarded document content outside any envelope: {observed}");
    }
    let listed = serde_json::to_string(&workspace.list_resources().expect("lists")).expect("serializes");
    assert!(!names_canary(&listed, &needles), "resources/list forwarded document content: {listed}");
}

/// 🌱️ `artifact_create{initial}` of the probe kind lands as the first journal edit, never dropped: the pack is the genesis value and the spr journal carries `initial`; see [`create-initial-content-law.json`](../🧫️fixtures/🌱️create-initial-content-law.json).
#[test]
fn artifact_create_commits_initial_as_the_first_journal_edit() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../🗿️artifact/🧪️tests/🧫️fixtures/🌱️create-initial-content-law.json")).expect("law fixture parses");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = Arc::new(HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens"));
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(workspace), full_principal());
    let id = law["artifactId"].as_str().unwrap();
    let created = registry.call("artifact_create", serde_json::json!({ "artifactId": id, "kind": law["kind"], "initial": law["initial"] })).unwrap();
    assert!(!created.is_error, "{created:?}");
    assert_eq!(created.structured_content.unwrap()["contentStamp"]["kind"], "snapshot-content/v1");
    let snapshot = registry.call("artifact_snapshot", serde_json::json!({ "artifactId": id })).unwrap();
    assert!(!snapshot.is_error, "{snapshot:?}");
    let content = &snapshot.structured_content.unwrap()["untrusted"]["content"];
    let genesis = law["genesisPackText"].as_str().unwrap();
    assert_eq!(content["historyBasePackBase64"], base64_encode(genesis.as_bytes()), "the history base is the genesis value, not the edit");
    assert_ne!(content["packBase64"], content["historyBasePackBase64"], "the current pack carries the edit");
    let spr = content["sprBase64"].as_str().unwrap();
    assert!(names_canary(spr, &canary_needles(law["initialJsonText"].as_str().unwrap())), "the journal in the spr must carry the initial value: {spr}");

    let omitted = registry.call("artifact_create", serde_json::json!({ "artifactId": "initial-content-omitted", "kind": law["kind"] })).unwrap();
    assert!(!omitted.is_error, "{omitted:?}");
    let omitted_snapshot = registry.call("artifact_snapshot", serde_json::json!({ "artifactId": "initial-content-omitted" })).unwrap();
    let omitted_spr = omitted_snapshot.structured_content.unwrap()["untrusted"]["content"]["sprBase64"].as_str().unwrap().to_string();
    assert!(names_canary(&omitted_spr, &canary_needles(law["omittedInitialJsonText"].as_str().unwrap())), "an omitted initial commits an empty object");

    let duplicate = registry.call("artifact_create", serde_json::json!({ "artifactId": id, "kind": law["kind"], "initial": law["initial"] })).unwrap();
    assert_eq!(duplicate.structured_content.unwrap()["code"], law["duplicateCode"]);
}

#[test]
fn artifact_create_hands_out_a_job_id_the_job_registry_can_read_and_open_names_the_probe_kind() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = Arc::new(HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("policy")).expect("workspace"));
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(workspace), full_principal());
    let created = registry.call("artifact_create", serde_json::json!({ "artifactId": "doc-job", "kind": PROBE_SCHEMA })).unwrap().structured_content.expect("structured content");
    let job = semio_os_mcp_wire::job_registry::job_registry().snapshot(created["jobId"].as_str().expect("job id")).expect("the minted job id is readable in the same process");
    assert_eq!(job.to_json()["status"], "SUCCEEDED");
    let opened = registry.call("artifact_open", serde_json::json!({ "artifactId": "doc-job" })).unwrap().structured_content.expect("structured content");
    assert_eq!(opened["kind"], PROBE_SCHEMA);
    assert_eq!(opened["artifactKind"], PROBE_SCHEMA, "kind and artifactKind must not disagree: {opened}");
}

#[test]
fn artifact_export_rejects_a_format_no_installed_kind_declares_before_resolving_any_plugin() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), single_plugin_catalog("test-plugin"), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("policy")).expect("workspace");
    ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact("doc-5", serde_json::json!({}).into())).expect("seed");
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(Arc::new(workspace)), full_principal());
    let structured = registry.call("artifact_export", serde_json::json!({ "artifactId": "doc-5", "format": "no-such-format" })).unwrap().structured_content.expect("structured content");
    assert_eq!(structured["code"], "INPUT_INVALID");
    assert_eq!(structured["details"]["requestedFormat"], "no-such-format");
    assert!(structured["message"].as_str().unwrap().len() < 200, "{structured}");
}

#[test]
fn artifact_snapshot_refuses_a_partial_or_foreign_revision_stamp_at_once() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("policy")).expect("workspace");
    ::semio_framework_async::poll::resolve_ready(workspace.ensure_probe_artifact("doc-6", serde_json::json!({}).into())).expect("seed");
    let mut registry = InMemoryToolRegistry::new();
    register_artifact_tools(&mut registry, Some(Arc::new(workspace)), full_principal());
    for stamp in [serde_json::json!({ "cursor": "999" }), serde_json::json!({ "kind": "snapshot-content/v1", "artifactId": "other", "contentSha256": "0".repeat(64) })] {
        let started = std::time::Instant::now();
        let structured = registry.call("artifact_snapshot", serde_json::json!({ "artifactId": "doc-6", "contentStamp": stamp })).unwrap().structured_content.expect("structured content");
        assert_eq!(structured["code"], "INPUT_INVALID", "{structured}");
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }
}

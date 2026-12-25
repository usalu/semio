//! 🧱️ Schema_quick of the inference-hub crate: Inference job wire, hub inference client and bindings.

use crate::hub_wire::HubInferenceApprovalRequestV1;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::reports::{ContextSummary, InvocationReport, InvocationStatus, JobState, JobStatus, PreparedActionReport, RevisionStamp, SearchHit};
use semio_os_mcp_schema::schema::{ARTIFACT_ID_PATTERN, artifact_create_input_shape, artifact_id_shape, invalid_artifact_id, is_artifact_id, SCHEMA_MIRROR_ID, SCHEMA_MIRROR_JSON, compile_validator, hub_inference_approval_request_schema, register_scope_exports, schema_mirror_document, schemas, scope_export_ids, tool_output_schema, validate};
use semio_os_mcp_wire::tool_shapes::{SCHEMA_BOOLEAN_KEYWORDS, admit_tool_errors, convert_draft07_to_2020_12, normalize_boolean_subschemas};

fn has_bare_boolean(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Bool(_) => true,
        serde_json::Value::Object(map) => map.iter().any(|(key, entry)| !SCHEMA_BOOLEAN_KEYWORDS.contains(&key.as_str()) && has_bare_boolean(entry)),
        serde_json::Value::Array(items) => items.iter().any(has_bare_boolean),
        _ => false,
    }
}

#[test]
fn no_published_schema_contains_a_bare_boolean_subschema() {
    for (name, schema) in schemas() {
        assert!(!has_bare_boolean(&schema), "{name} still publishes a boolean sub-schema — the MCP SDK's Zod model rejects the whole tools/list response when it sees one");
    }
}

/// 🚩️ A boolean literal a schema names is a value, never a boolean schema.
#[test]
fn normalize_keeps_literal_values() {
    let mut value = serde_json::json!({ "properties": { "paged": { "const": true }, "on": { "enum": [true, false], "default": false } } });
    let kept = value.clone();
    normalize_boolean_subschemas(&mut value);
    assert_eq!(value, kept);
}

#[test]
fn normalize_rewrites_booleans_but_leaves_boolean_keywords_alone() {
    let mut value = serde_json::json!({ "properties": { "free": true, "never": false }, "additionalProperties": false, "uniqueItems": true });
    normalize_boolean_subschemas(&mut value);
    assert_eq!(value["properties"]["free"], serde_json::json!({}));
    assert_eq!(value["properties"]["never"], serde_json::json!({ "not": {} }));
    assert_eq!(value["additionalProperties"], serde_json::json!(false));
    assert_eq!(value["uniqueItems"], serde_json::json!(true));
}

fn revision_stamp_example() -> serde_json::Value {
    serde_json::to_value(RevisionStamp { artifact_id: "cad-1".into(), head_edit_id: "edit-7".into(), cursor: "c0".into(), line: None }).unwrap()
}

fn invocation_report_example() -> serde_json::Value {
    serde_json::to_value(InvocationReport {
        invocation_id: "inv-1".into(),
        capability_id: "cad.viewport.translateSelection".into(),
        status: InvocationStatus::Succeeded,
        affected_resources: vec!["semio://artifact/cad-1".into()],
        revision_before: Some(RevisionStamp { artifact_id: "cad-1".into(), head_edit_id: "edit-6".into(), cursor: "c0".into(), line: None }),
        revision_after: Some(RevisionStamp { artifact_id: "cad-1".into(), head_edit_id: "edit-7".into(), cursor: "c1".into(), line: None }),
        diff_uri: None,
        warnings: Vec::new(),
        undo_token: Some("undo_abc".into()),
        postconditions: vec!["selection.moved".into()],
        replayed: false,
        job_id: None,
        untrusted: serde_json::Value::Null,
        untrusted_warnings: serde_json::Value::Null,
    })
    .unwrap()
}

fn prepared_action_report_example() -> serde_json::Value {
    serde_json::to_value(PreparedActionReport {
        prepared_handle: "prep_abc".into(),
        capability_id: "cad.viewport.translateSelection".into(),
        expected_revision: Some(RevisionStamp { artifact_id: "cad-1".into(), head_edit_id: "edit-6".into(), cursor: "c0".into(), line: None }),
        preview: serde_json::json!({ "opsCount": { "document": 1, "config": 0, "draft": 0, "childOpBytes": 0 }, "warnings": [], "untrusted": null }),
        expires_at_ms: 1_000,
    })
    .unwrap()
}

fn search_hit_example() -> serde_json::Value {
    serde_json::to_value(SearchHit {
        capability_id: "cad.viewport.translateSelection".into(),
        title: "Translate selection".into(),
        description: "Moves the current selection by (dx, dy, dz)".into(),
        score: 0.92,
        plugin_id: "cad".into(),
        app_id: "viewport".into(),
        audience: "agent".into(),
        artifact_kind: "s.cad.cad".into(),
    })
    .unwrap()
}

fn job_status_example() -> serde_json::Value {
    serde_json::to_value(JobStatus { job_id: "job_1".into(), state: JobState::Running, progress: Some(0.5), result: None, error: None }).unwrap()
}

fn context_summary_example() -> serde_json::Value {
    serde_json::to_value(ContextSummary {
        session_id: "sess_1".into(),
        principal: "agent:local".into(),
        scopes: vec!["cad.viewport.translateSelection".into()],
        active_artifact_id: Some("cad-1".into()),
        catalog_hash: "blake3:abc".into(),
        locale: "en".into(),
        channel: "headless".into(),
    })
    .unwrap()
}

fn gateway_error_example() -> serde_json::Value {
    serde_json::to_value(GatewayError::new(GatewayErrorCode::NotFound, "no such capability")).unwrap()
}

#[test]
fn every_schema_compiles_and_validates_its_own_example() {
    let examples: Vec<(&str, serde_json::Value)> = vec![
        ("RevisionStamp", revision_stamp_example()),
        ("InvocationReport", invocation_report_example()),
        ("PreparedActionReport", prepared_action_report_example()),
        ("SearchHit", search_hit_example()),
        ("JobStatus", job_status_example()),
        ("ContextSummary", context_summary_example()),
        ("GatewayError", gateway_error_example()),
    ];
    let catalog = schemas();
    for (name, schema) in &catalog {
        let owned = compile_validator(schema).unwrap_or_else(|error| panic!("{name}: owned schema did not compile: {error}"));
        let Some((_, example)) = examples.iter().find(|(example_name, _)| example_name == name) else { continue };
        validate(&owned, example).unwrap_or_else(|error| panic!("{name}: own example failed validation: {error}"));
        assert!(validate(&owned, &serde_json::Value::Null).is_err(), "{name}: null must fail the object-root schema");
    }
    for (name, _) in &examples {
        assert!(catalog.iter().any(|(export_id, _)| export_id == name), "{name} lost its registry export");
    }
}

#[test]
fn every_export_id_is_unique_and_pascal_case() {
    let names: Vec<&str> = schemas().into_iter().map(|(name, _)| name).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), names.len(), "an ExportId is registered twice");
    for name in &names {
        let first = name.chars().next().expect("non-empty ExportId");
        assert!(first.is_ascii_uppercase(), "{name} is not PascalCase");
        assert!(name.chars().all(|character| character.is_ascii_alphanumeric()), "{name} is not PascalCase");
    }
}

#[test]
fn the_json_mirror_publishes_exactly_the_registry_exports() {
    let mirror: serde_json::Value = serde_json::from_str(SCHEMA_MIRROR_JSON).expect("🔣️.json parses");
    assert_eq!(mirror["$schema"], "http://json-schema.org/draft-07/schema#", "the module mirror must be draft-07 at its root");
    assert_eq!(mirror["$id"], SCHEMA_MIRROR_ID);
    let mut published: Vec<&str> = mirror["$defs"].as_object().expect("$defs object").keys().map(String::as_str).collect();
    published.sort_unstable();
    let mut registered: Vec<&str> = schemas().into_iter().map(|(name, _)| name).collect();
    registered.sort_unstable();
    assert_eq!(published, registered, "🔣️.json is stale — regenerate it with `repo run @semio-tech/framework-os-mcp-rs:schema-mirror`");
    assert_eq!(mirror, schema_mirror_document(), "🔣️.json's CONTENT drifted from the registry — regenerate it with `repo run @semio-tech/framework-os-mcp-rs:schema-mirror`");
    for value in mirror["$defs"].as_object().expect("$defs object").values() {
        assert!(value.get("$schema").is_none(), "a $defs entry must not redeclare the dialect");
        assert!(value.get("$id").is_none(), "a $defs entry must not carry a wire $id");
    }
}

/// 📌️ The scope registration must publish exactly the registry's export ids, so
/// `resolve_schema_export("os.mcp", …)` can answer for every `$defs` key the mirror publishes.
#[test]
fn the_scope_export_declaration_matches_the_registry() {
    let mut declared = scope_export_ids();
    declared.sort_unstable();
    let mut registered: Vec<&str> = schemas().into_iter().map(|(name, _)| name).collect();
    registered.sort_unstable();
    assert_eq!(declared, registered, "the ScopeSchemaExports declaration drifted from schemas()");
    register_scope_exports();
    for id in scope_export_ids() {
        assert!(semio_framework_schema_registry::resolve_schema_export("os.mcp", id, semio_framework_schema_registry::SchemaFormat::JsonSchema).is_ok(), "{id} does not resolve");
    }
}

/// 🧯️ Every tool output schema admits BOTH its success shape and the typed tool error: the official
/// MCP SDK validates `structuredContent` against `outputSchema` on error results too, so a success-only
/// schema turns a typed error into a client exception. The widened schema keeps the `$defs` its
/// references resolve against at the root, refuses an untyped error, and widening twice changes nothing.
#[test]
fn a_tool_output_schema_admits_its_success_shape_and_the_typed_tool_error() {
    let mut widened = tool_output_schema("InvocationReport");
    convert_draft07_to_2020_12(&mut widened);
    admit_tool_errors(&mut widened);
    let once = widened.clone();
    admit_tool_errors(&mut widened);
    assert_eq!(widened, once, "idempotent");
    assert!(widened.get("$defs").is_some(), "the root keeps the definitions its references resolve against: {widened}");
    let validator = compile_validator(&widened).expect("the widened schema compiles");
    validate(&validator, &invocation_report_example()).expect("the success shape still validates");
    for code in [GatewayErrorCode::ApprovalRequired, GatewayErrorCode::PermissionDenied, GatewayErrorCode::NotFound] {
        validate(&validator, &GatewayError::new(code, "refused").to_tool_error_payload()).unwrap_or_else(|error| panic!("{code:?} as a tool error: {error}"));
    }
    assert!(validate(&validator, &serde_json::json!({ "code": "NOT_A_CODE", "message": "x", "details": null, "retryable": false })).is_err(), "an unknown code is neither shape");
    for wrapped in [serde_json::json!({ "result": [1, 2] }), serde_json::json!({ "result": "ok" }), serde_json::json!({ "result": false })] {
        validate(&validator, &wrapped).unwrap_or_else(|error| panic!("{wrapped} as the result wrapper: {error}"));
    }
}

#[test]
fn inference_approval_encoding_consumes_the_framework_owned_contract() {
    let contract = hub_inference_approval_request_schema();
    let approval = HubInferenceApprovalRequestV1::new("00112233445566778899aabbccddeeff", &"ab".repeat(32));
    let validator = compile_validator(&contract).unwrap();
    let mut intent = serde_json::to_value(&approval).unwrap();
    assert!(validate(&validator, &intent).is_err(), "the neutral arguments alone are not the owner-bound intent");
    intent["schema"] = serde_json::json!("semio.hub.inference-approval/v1");
    intent["version"] = serde_json::json!(1);
    validate(&validator, &intent).unwrap();
    let mut hostile = intent.clone();
    hostile["proposal"] = serde_json::json!("private bytes");
    assert!(validate(&validator, &hostile).is_err());
}

/// 🆔️ The language-agnostic artifact id fixture, shared with the AJV oracle (`🆔️artifact-id/🟦️.ts`).
fn artifact_id_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🆔️artifact-id/🧫️fixtures/🔣️.json")).expect("artifact id fixture parses")
}

fn fixture_ids(fixture: &serde_json::Value, key: &str) -> Vec<String> {
    fixture[key].as_array().expect("id list").iter().map(|id| id.as_str().expect("string id").to_string()).collect()
}

#[test]
fn every_gateway_input_shape_admits_exactly_the_fixture_artifact_ids() {
    let fixture = artifact_id_fixture();
    let (valid, invalid) = (fixture_ids(&fixture, "valid"), fixture_ids(&fixture, "invalid"));
    assert_eq!(fixture["pattern"], ARTIFACT_ID_PATTERN);
    let mirror: serde_json::Value = serde_json::from_str(SCHEMA_MIRROR_JSON).expect("mirror parses");
    let catalog = schemas();
    for row in fixture["shapes"].as_array().expect("shapes") {
        let (shape, property) = (row["shape"].as_str().unwrap(), row["property"].as_str().unwrap());
        let (_, schema) = catalog.iter().find(|(name, _)| *name == shape).unwrap_or_else(|| panic!("{shape} is not exported"));
        let committed = &mirror["$defs"][shape]["properties"][property];
        assert_eq!(&schema["properties"][property], committed, "{shape}.{property}: the committed mirror is stale — rerun schema-mirror");
        assert_eq!(committed, &artifact_id_shape(), "{shape}.{property} is not the one artifact id grammar");
        let validator = compile_validator(committed).unwrap_or_else(|error| panic!("{shape}.{property}: {error}"));
        for id in &valid {
            validate(&validator, &serde_json::json!(id)).unwrap_or_else(|error| panic!("{shape}.{property} must admit {id:?}: {error}"));
            assert!(is_artifact_id(id), "{id:?}");
        }
        for id in &invalid {
            assert!(validate(&validator, &serde_json::json!(id)).is_err(), "{shape}.{property} must refuse {id:?}");
            assert!(!is_artifact_id(id), "{id:?}");
        }
    }
}

#[test]
fn artifact_create_input_refuses_a_stringified_reply_as_an_artifact_id_before_any_handler() {
    let fixture = artifact_id_fixture();
    let validator = compile_validator(&artifact_create_input_shape()).expect("compiles");
    for id in fixture_ids(&fixture, "invalid") {
        assert!(validate(&validator, &serde_json::json!({ "artifactId": id, "kind": "note.document" })).is_err(), "{id:?}");
    }
    for id in fixture_ids(&fixture, "valid") {
        validate(&validator, &serde_json::json!({ "artifactId": id, "kind": "note.document" })).unwrap_or_else(|error| panic!("{id:?}: {error}"));
    }
}

#[test]
fn an_invalid_artifact_id_is_input_invalid_without_echoing_the_id() {
    let error = invalid_artifact_id("a b{");
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
    assert!(!error.message.contains("a b{"));
}

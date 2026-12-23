//! 🫴️ Inference on demand: server-derived budgets and freshness, computing reads, long runs as jobs and read-only custody.

use crate::inference::{InferenceRequestDefaults, INFERENCE_DEFAULT_ELAPSED_MILLISECONDS, INFERENCE_DEFAULT_RETAINED_POLICY, INFERENCE_DEFAULT_WORK_UNITS, INFERENCE_MAXIMUM_ELAPSED_MILLISECONDS, INFERENCE_MAXIMUM_RETAINED_POLICY, INFERENCE_MAXIMUM_WORK_UNITS, inference_call_request, inference_source_revision, read_inference_resource, register_inference_job_tools};
use semio_framework_value::RetainedCloneGrant;
use semio_os_mcp_catalog::catalog::{CapabilityAudience, CapabilityDefinition, CapabilityKind, CapabilityOwner, CapabilityPresentation, CapabilityRef, CapabilitySource, Catalog, CatalogSource, ToolExposure, compile};
use semio_os_mcp_dispatch::actions::ActionAdapter;
use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
use semio_os_mcp_port::channel_port::{AppCommand, MockArtifactChannel};
use semio_os_mcp_port::policy::{AgentPrincipal, AutoApprovePolicy};
use semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels;
use semio_os_mcp_wire::job_registry::{job_registry, JobStatus};
use semio_os_mcp_wire::protocol::{CallToolResult, InMemoryToolRegistry, ToolRegistry};
use semio_os_mcp_workspace::headless_workspace_state::HeadlessWorkspace;
use std::sync::Arc;

const ARTIFACT: &str = "on-demand-doc";
const SERVICE: &str = "test.neutral.wfc3d.solve";
const SESSION: &str = "sess_on_demand";

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../💰️server-budgets/🧪️tests/🧫️fixtures/🔣️.json")).expect("server budget fixture")
}

fn catalog() -> Arc<Catalog> {
    let capability = CapabilityDefinition {
        id: CapabilityRef("neutral.probe".to_string()),
        version: 1,
        owner: CapabilityOwner::Plugin { plugin_id: "neutral".to_string(), label: None, app_id: None, window_kind_id: None, mode_id: None },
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
    Arc::new(compile(&CatalogSource { gateway: vec![capability], ..Default::default() }, semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).expect("single capability compiles"))
}

fn open_folder(path: &std::path::Path) -> HeadlessWorkspace {
    let mut workspace = HeadlessWorkspace::open_folder(path.to_path_buf(), "agent:test".to_string(), Vec::new(), catalog(), serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/host-driver-policy.json")).expect("host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("host funding policy")).expect("opens");
    let mut descriptors: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧩️neutral-descriptors/🔣️.json")).expect("neutral descriptors");
    for descriptor in descriptors.as_array_mut().expect("descriptor list") {
        let Some(services) = descriptor.pointer_mut("/contributions/inferenceServices").and_then(serde_json::Value::as_array_mut) else { continue };
        for service in services.iter_mut().filter(|service| service["inferenceSchema"] == SERVICE) {
            service["payload"] = serde_json::json!({ "payloadSchemaId": "test.neutral.wfc3d.request.v1", "inputSchema": "{\"type\":\"object\"}", "outputSchema": "{}", "progressUnit": "cells", "artifactBinding": { "field": "", "encoding": semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER, "required": true } });
        }
    }
    workspace.test_discovery = Some(serde_json::from_value(descriptors).expect("descriptors decode"));
    workspace
}

struct Harness {
    _directory: semio_os_store_test_support::TempDir,
    workspace: Arc<HeadlessWorkspace>,
    channel: MockArtifactChannel,
    handles: Arc<HandleTable>,
    registry: InMemoryToolRegistry,
}

impl Harness {
    async fn open(value: u64) -> Self {
        let directory = semio_os_store_test_support::tempdir().expect("tempdir");
        let workspace = Arc::new(open_folder(directory.path()));
        workspace.ensure_probe_artifact(ARTIFACT, serde_json::json!({ "n": value }).into()).await.expect("seed");
        workspace.bind_declared_artifact_kind(ARTIFACT, "neutral", "neutral.editor", "test.neutral.wfc3d");
        let channel = MockArtifactChannel::new();
        let handles = Arc::new(HandleTable::new());
        let actions = Arc::new(ActionAdapter::new(Box::new(ArtifactChannels::Mock(channel.clone())), handles.clone(), Arc::new(IdempotencyStore::new()), Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }));
        workspace.bind_root_action_adapter(actions.clone());
        let principal = AgentPrincipal::from_scope_names("agent:test", "claude-code", &["artifacts.read".to_string(), "jobs.spawn".to_string()], None);
        let mut registry = InMemoryToolRegistry::new();
        register_inference_job_tools(&mut registry, catalog(), Some(workspace.clone()), actions, principal, SessionHandle::new(SESSION));
        Self { _directory: directory, workspace, channel, handles, registry }
    }

    fn call(&self, tool: &str) -> CallToolResult {
        self.registry.call(tool, serde_json::json!({ "artifactId": ARTIFACT, "inferenceSchema": SERVICE })).expect("registered tool")
    }

    fn answer(&self, tool: &str) -> serde_json::Value {
        let result = self.call(tool);
        assert!(!result.is_error, "{tool}: {result:?}");
        result.structured_content.expect("structured content")
    }

    fn bytes(&self) -> (Vec<u8>, Vec<u8>) {
        self.workspace.read_artifact_bytes(ARTIFACT).expect("readable").expect("stored")
    }

    fn runs(&self) -> usize {
        self.channel.frame_log().len()
    }

    fn job_of(&self, handle: &str) -> String {
        crate::inference::resolve_inference_job_handle(&self.handles, &SessionHandle::new(SESSION), handle, 0).expect("a session-owned inference job handle").job_id
    }
}

fn settled(job_id: &str) -> JobStatus {
    for _ in 0..2_000 {
        let status = job_registry().snapshot(job_id).expect("job").status;
        if !matches!(status, JobStatus::Pending | JobStatus::Running) {
            return status;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("job {job_id} never settled")
}

fn grant(value: &serde_json::Value) -> RetainedCloneGrant {
    crate::inference::inference_retained_policy(value).expect("fixture policy")
}

#[test]
fn budgets_and_revisions_match_the_shared_fixture() {
    let fixture = fixture();
    for (name, work, elapsed, policy) in [("defaults", INFERENCE_DEFAULT_WORK_UNITS, INFERENCE_DEFAULT_ELAPSED_MILLISECONDS, INFERENCE_DEFAULT_RETAINED_POLICY), ("maximums", INFERENCE_MAXIMUM_WORK_UNITS, INFERENCE_MAXIMUM_ELAPSED_MILLISECONDS, INFERENCE_MAXIMUM_RETAINED_POLICY)] {
        assert_eq!(fixture[name]["workUnits"], work, "{name}");
        assert_eq!(fixture[name]["maximumElapsedMilliseconds"], elapsed, "{name}");
        assert_eq!(grant(&fixture[name]["retainedPolicy"]), policy, "{name}");
    }
    for row in fixture["revisions"].as_array().expect("revisions") {
        assert_eq!(row["revision"], inference_source_revision(row["contentSha256"].as_str().expect("digest")));
    }
    let defaults = InferenceRequestDefaults { revision: 41, document_generation: 0, cancellation_id: "job_derived" };
    for row in fixture["requests"].as_array().expect("requests") {
        let admitted = inference_call_request(&row["arguments"], &defaults);
        if let Some(field) = row.get("refusedField") {
            assert_eq!(&admitted.err().expect("refused").details["field"], field, "{}", row["name"]);
            continue;
        }
        let (request, expected) = (admitted.expect("admitted"), &row["admitted"]);
        assert_eq!(expected, &serde_json::json!({ "revision": request.revision, "documentGeneration": request.document_generation, "cancellationId": request.cancellation_id, "workUnits": request.work_units, "maximumElapsedMilliseconds": request.maximum_elapsed_milliseconds, "maximumDepth": request.retained_policy.maximum_depth }), "{}", row["name"]);
    }
}

#[tokio::test]
async fn a_run_naming_only_inference_and_artifact_derives_every_other_value() {
    let harness = Harness::open(1).await;
    let answer = harness.answer("inference_run");
    assert_eq!(answer["status"], "SUCCEEDED");
    let digest = answer["contentStamp"]["contentSha256"].as_str().expect("content stamp");
    let log = harness.channel.frame_log();
    let AppCommand::Infer(command) = &log[0].1 else { panic!("expected an Infer command, got {:?}", log[0].1) };
    assert_eq!((command.revision, command.document_generation), (inference_source_revision(digest), 0));
    assert_eq!((command.work_units, command.maximum_elapsed_milliseconds, command.retained_policy), (INFERENCE_DEFAULT_WORK_UNITS, INFERENCE_DEFAULT_ELAPSED_MILLISECONDS, INFERENCE_DEFAULT_RETAINED_POLICY));
    assert_eq!(answer["jobId"], command.cancellation_id.as_str());
}

#[tokio::test]
async fn a_read_computes_once_retains_and_changes_nothing() {
    let harness = Harness::open(1).await;
    let before = harness.bytes();
    let computed = harness.answer("inference_get");
    assert_eq!(computed["status"], "SUCCEEDED");
    let retained = harness.answer("inference_get");
    assert_eq!((retained["untrusted"].clone(), retained["contentStamp"].clone(), harness.runs()), (computed["untrusted"].clone(), computed["contentStamp"].clone(), 1));
    let uri = format!("semio://artifact/{ARTIFACT}/inference/{SERVICE}");
    let resource = read_inference_resource(&uri, Some(&harness.workspace), Some(&SessionHandle::new(SESSION)), Some(&AgentPrincipal::from_scope_names("agent:test", "claude-code", &["artifacts.read".to_string(), "jobs.spawn".to_string()], None))).expect("ours").expect("reads");
    assert_eq!(serde_json::from_str::<serde_json::Value>(resource[0].text.as_deref().expect("json")).expect("body"), retained);
    assert_eq!(harness.bytes(), before, "an inference changes neither the artifact nor its history");
    assert!(harness.channel.frame_log().iter().all(|(_, command)| matches!(command, AppCommand::Infer(_))));
}

/// 🔐️ A resource read starts no computation the reader could not start with `inference_run`.
#[tokio::test]
async fn a_resource_read_without_the_job_scope_computes_nothing() {
    let harness = Harness::open(1).await;
    let uri = format!("semio://artifact/{ARTIFACT}/inference/{SERVICE}");
    for scopes in [vec![], vec!["artifacts.read".to_string()]] {
        let principal = AgentPrincipal::from_scope_names("agent:test", "claude-code", &scopes, None);
        let refused = read_inference_resource(&uri, Some(&harness.workspace), Some(&SessionHandle::new(SESSION)), Some(&principal)).expect("ours").expect_err("refused");
        assert_eq!(refused.code, semio_os_mcp_foundation::errors::GatewayErrorCode::PermissionDenied);
    }
    assert_eq!(harness.runs(), 0, "nothing was computed");
}

/// ✍️ Edit, then infer: the run reads the edited head and its result is new; undo: the earlier retained result answers again.
#[tokio::test]
async fn an_edit_is_reflected_and_an_undo_answers_the_earlier_result() {
    let harness = Harness::open(1).await;
    let first = harness.answer("inference_get");
    harness.workspace.apply_probe_mutation(ARTIFACT, serde_json::json!({ "n": 2 }).into()).await.expect("edit");
    let edited = harness.answer("inference_get");
    assert_ne!(first["contentStamp"], edited["contentStamp"]);
    assert_eq!(harness.runs(), 2, "the retained result of the old content is never answered for the new one");
    let packs: Vec<Vec<u8>> = harness.channel.frame_log().into_iter().map(|(_, command)| {
        let AppCommand::Infer(command) = command else { panic!("expected an Infer command, got {command:?}") };
        command.artifact_document.expect("bound document").pack
    }).collect();
    assert_ne!(packs[0], packs[1], "the second run reads the edited snapshot, not genesis");
    harness.workspace.undo_probe_mutation(ARTIFACT).await.expect("undo");
    let undone = harness.answer("inference_get");
    assert_eq!((undone["contentStamp"].clone(), undone["untrusted"].clone(), harness.runs()), (first["contentStamp"].clone(), first["untrusted"].clone(), 2));
}

#[tokio::test]
async fn a_long_run_answers_with_a_job_handle_that_reads_and_cancels() {
    let harness = Harness::open(1).await;
    harness.channel.block_inference_until_cancelled();
    let running = harness.answer("inference_get");
    assert_eq!((running["status"].clone(), running["complete"].clone()), ("RUNNING".into(), false.into()));
    let handle = running["jobHandle"].as_str().expect("job handle");
    let job_id = harness.job_of(handle);
    let joined = harness.answer("inference_get");
    assert_eq!(harness.job_of(joined["jobHandle"].as_str().expect("job handle")), job_id, "a repeated read joins the running job");
    assert_eq!(harness.runs(), 1);
    let cancel = harness.registry.call("inference_cancel", serde_json::json!({ "jobHandle": handle })).expect("registered tool");
    assert!(!cancel.is_error, "{cancel:?}");
    assert_eq!(settled(&job_id), JobStatus::Cancelled);
}

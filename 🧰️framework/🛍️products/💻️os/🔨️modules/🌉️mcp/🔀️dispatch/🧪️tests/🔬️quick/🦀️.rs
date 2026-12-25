//! 🧱️ Actions_quick of the dispatch crate: The mutation protocol action adapter.

use semio_framework::manifest::ApprovalMode;
use semio_framework::manifest::CapabilityEffects;
use semio_framework::manifest::CapabilityExecution;
use semio_framework::manifest::CapabilityPolicy;
use semio_framework::manifest::ResourceSelector;
use semio_framework::manifest::kernel;
use semio_ui_locale::Locale;
use semio_ui_locale::Terminology;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::{Duration, Instant};
#[cfg(any(test, feature = "testkit"))]
use semio_os_mcp_capabilities::source_builders;
use crate::actions::{ActionAdapter, INSTANCE_BUSY_MAX_ATTEMPTS};
use semio_os_mcp_catalog::catalog::{CapabilityArgSummary, CapabilityAudience, CapabilityDefinition, CapabilityKind, CapabilityOwner, CapabilityPresentation, CapabilityRef, CapabilitySource, Catalog, ToolExposure, compile};
use semio_os_mcp_consent::approval_coordinator::ApprovalCoordinator;
use semio_os_mcp_consent::elicitation::{ElicitationChannel, ElicitationSlot, StdioLines};
use semio_os_mcp_foundation::audit::{AgentAuditEvent, AuditDecision, AuditSinks, ClientInfo, InMemoryAuditSink};
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
use semio_os_mcp_foundation::reports::{InvocationStatus, RevisionStamp};
use semio_os_mcp_port::channel_port::{DOCUMENT_NOT_LOADABLE_FAULT_CODE, DOCUMENT_REOPEN_FAULT_CODE, HISTORY_SHORTENED_FAULT_CODE, INSTANCE_LOST_FAULT_CODE, JOB_UNRUNNABLE_FAULT_CODE, OwnedViewModel, exchange_blocking, GUEST_REFUSED_FAULT_CODE, GUEST_REFUSED_REMEDY, AGENT_LANE_PREVIEW_BUDGET_FAULT_CODE, AGENT_LANE_UNCARRIED_FAULT_CODE, AGENT_LANE_UNCARRIED_REMEDY, AppCommand, ArtifactChannel, COMMAND_NO_EFFECT_FAULT_CODE, COMMAND_NO_EFFECT_REMEDY, COMMAND_TARGETS_REQUIRED_FAULT_CODE, Fault, HUB_EDIT_UNBOUND_FAULT_CODE, HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE, HistoryUndoPort, HubInferenceApprovalUndoMemberV1, HubRelayOutcome, InferCommand, InferenceCancel, InvokeRequest, MutationOrigin, NO_CHANGE_WARNING, PreparedOps, REVISION_GUARD_REQUIRED_FAULT_CODE, UnboundArtifactChannel, VIEWER_READ_ONLY_FAULT_CODE, WORKSPACE_UNBOUND_FAULT_CODE, map_fault};
use semio_os_mcp_port::policy::{AgentPrincipal, AutoApprovePolicy};
use semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels;
use semio_os_mcp_wire::protocol::ClientFeatures;
#[cfg(test)]
use semio_os_mcp_port::channel_port::MockArtifactChannel;

fn synthetic_capability(id: &str, scopes: &[&str], approval: ApprovalMode, destructive: bool) -> CapabilityDefinition {
    CapabilityDefinition {
        id: CapabilityRef(id.to_string()),
        version: 1,
        owner: CapabilityOwner::Plugin { plugin_id: "test".into(), label: None, app_id: Some("test".into()), window_kind_id: None, mode_id: None },
        kind: CapabilityKind::Mutation,
        audience: CapabilityAudience::Agent,
        title: id.to_string(),
        description: String::new(),
        artifact_kind: None,
        use_when: Vec::new(),
        input_schema: serde_json::json!({"type": "object"}),
        output_schema: serde_json::json!({"type": "object"}),
        effects: CapabilityEffects { destructive, writes: vec![ResourceSelector::new("artifact:{self}")], ..Default::default() },
        policy: CapabilityPolicy { scopes: scopes.iter().map(|scope| kernel::CapabilityId(scope.to_string())).collect(), approval },
        execution: CapabilityExecution { preview: semio_framework::manifest::PreviewMode::Diff, ..Default::default() },
        exposure: ToolExposure::CatalogOnly,
        presentation: CapabilityPresentation { icon_id: None, category: None, keys: None, in_palette: false, args: Vec::new() },
        examples: Vec::new(),
        source: CapabilitySource::Gateway,
    }
}

fn single_capability_catalog(capability: CapabilityDefinition) -> Catalog {
    Catalog { hash: "test".into(), entries: vec![capability] }
}

fn two_capability_catalog(a: CapabilityDefinition, b: CapabilityDefinition) -> Catalog {
    let mut entries = vec![a, b];
    entries.sort_by(|left, right| left.id.as_str().cmp(right.id.as_str()));
    Catalog { hash: "test".into(), entries }
}

fn real_fixture_catalog() -> Catalog {
    compile(&source_builders::note_and_cad_source(), Locale::En, Terminology::Native).expect("fixture catalog compiles")
}

// 🔀️ dedyn-fw-os-misc: returns `Arc<AuditSinks>` (was `Arc<InMemoryAuditSink>`) — ONE shared
// `Arc`, same instance `ActionAdapter` holds, so events it records via the trait method are
// visible through this same handle. `InMemoryAuditSink::events()` is inherent (not part of the
// `AuditSink` trait), so a caller wanting it back matches the `AuditSinks::InMemory` variant —
// see `assert_events` below.
fn harness(auto_approve: AutoApprovePolicy) -> (ActionAdapter, MockArtifactChannel, Arc<HandleTable>, Arc<AuditSinks>) {
    let channel = MockArtifactChannel::new();
    let handles = Arc::new(HandleTable::new());
    let idempotency = Arc::new(IdempotencyStore::new());
    let audit = Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new()));
    let adapter = ActionAdapter::new(Box::new(ArtifactChannels::Mock(channel.clone())), handles.clone(), idempotency, audit.clone(), auto_approve, ClientInfo { name: "test".into(), version: "0".into() });
    (adapter, channel, handles, audit)
}

#[derive(Default)]
struct RecordingHistoryUndoPort {
    members: Mutex<Vec<HubInferenceApprovalUndoMemberV1>>,
}

impl HistoryUndoPort for RecordingHistoryUndoPort {
    fn undo_hub_inference_approval(&self, member: &HubInferenceApprovalUndoMemberV1) -> Result<(), GatewayError> {
        self.members.lock().expect("history members lock poisoned").push(member.clone());
        Ok(())
    }
}

// 🔀️ dedyn-fw-os-misc: extracts the recorded events from a harness `Arc<AuditSinks>` known (by
// every caller in this test module) to be the `InMemory` variant.
fn assert_events(audit: &AuditSinks) -> Vec<AgentAuditEvent> {
    match audit {
        AuditSinks::InMemory(sink) => sink.events(),
        AuditSinks::File(_) => panic!("test harness always constructs AuditSinks::InMemory"),
    }
}

fn principal(scopes: &[&str]) -> AgentPrincipal {
    AgentPrincipal::from_scope_names("agent:test", "test agent", &scopes.iter().map(|scope| scope.to_string()).collect::<Vec<_>>(), None)
}

#[test]
fn cancelled_prepare_stops_at_settled_boundaries_and_channel_remains_reusable() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/prepare-cancellation.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let stage = row["stage"].as_str().unwrap().to_string();
        let request = serde_json::json!(format!("prepare-cancel-{stage}"));
        let (adapter, channel, _, _) = harness(AutoApprovePolicy::Never);
        let catalog = single_capability_catalog(synthetic_capability("test.editor.cmd.inspect", &[], ApprovalMode::Never, false));
        let session = SessionHandle::new("cancel-boundary");
        let cancellation = request.clone();
        let observed_stage = stage.clone();
        let cancelled = std::sync::atomic::AtomicBool::new(false);
        channel.after_exchange(move |command| {
            if matches!((observed_stage.as_str(), command), ("history", AppCommand::ReadHistory) | ("preview", AppCommand::PureCommand { .. })) && !cancelled.swap(true, std::sync::atomic::Ordering::Relaxed) {
                semio_os_mcp_wire::notify::cancel_request(&cancellation);
            }
        });
        {
            let _scope = semio_os_mcp_wire::notify::enter_request_scope(Some(&request));
            if stage == "before" { semio_os_mcp_wire::notify::cancel_request(&request); }
            let error = adapter.prepare(&catalog, &principal(&[]), &session, "test.editor.cmd.inspect", serde_json::json!({}), 0, 0).unwrap_err();
            assert_eq!(error.code, GatewayErrorCode::Cancelled, "{stage}");
            assert_eq!(channel.frame_log().len(), row["commands"].as_u64().unwrap() as usize, "{stage}");
        }
        assert!(adapter.prepare(&catalog, &principal(&[]), &session, "test.editor.cmd.inspect", serde_json::json!({}), 0, 0).is_ok(), "{stage}");
    }
}

#[test]
fn genuine_command_results_reach_preview_commit_and_replay_only_as_untrusted_content() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/command-output.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
        let mut capability = synthetic_capability("test.editor.cmd.inspect", &[], ApprovalMode::Never, false);
        capability.effects.writes.clear();
        let catalog = single_capability_catalog(capability);
        let session = SessionHandle::new(row["id"].as_str().unwrap());
        let principal = principal(&[]);
        if row["empty"].as_bool().unwrap() { channel.force_empty_preview(0); }
        channel.force_result_output(0, (!row["preview"].is_null()).then(|| row["preview"].clone()), (!row["committed"].is_null()).then(|| row["committed"].clone()));
        let prepared = adapter.prepare(&catalog, &principal, &session, "test.editor.cmd.inspect", serde_json::json!({}), 0, 0).unwrap();
        if !row["preview"].is_null() { assert_eq!(prepared.preview["untrusted"]["content"], row["preview"]); }
        let request = InvokeRequest { prepared_handle: Some(prepared.prepared_handle), idempotency_key: Some(row["id"].as_str().unwrap().to_string()), ..Default::default() };
        let report = adapter.invoke(&catalog, &principal, &session, request.clone(), 0, 1).unwrap();
        assert_eq!(report.untrusted["content"], row["expected"]);
        assert_eq!(report.untrusted["provenance"]["source"], "capability-output");
        assert_eq!(report.untrusted["provenance"]["authors"]["kind"], "unattributed");
        assert_eq!(report.untrusted["provenance"]["revision"]["contentSha256"], row["sha256"]);
        let replay = adapter.invoke(&catalog, &principal, &session, request, 0, 2).unwrap();
        assert_eq!(replay.untrusted, report.untrusted);
        assert!(replay.replayed);
        if row["empty"].as_bool().unwrap() {
            assert!(report.undo_token.is_none());
            assert!(!channel.frame_log().iter().any(|(_, command)| matches!(command, AppCommand::TransactionPrepare { .. } | AppCommand::TransactionCommit { .. })));
        }
    }
}

//#region 🔖️PreviewVsCommit

#[test]
fn no_preview_defers_execution_until_authorized_guarded_invoke() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/deferred-action.json")).unwrap();
    let id = fixture["capability"].as_str().unwrap();
    let (adapter, channel, _, _) = harness(AutoApprovePolicy::Never);
    let mut capability = synthetic_capability(id, &[], ApprovalMode::Never, false);
    capability.execution.preview = semio_framework::manifest::PreviewMode::None;
    let catalog = single_capability_catalog(capability);
    let session = SessionHandle::new("deferred-action");
    let principal = principal(&[]);
    let mut context = OwnedViewModel::from(semio_framework::ViewModel::new(Locale::En, Terminology::Native));
    context.active_mode_id = Some(fixture["mode"].as_str().unwrap().into());
    channel.force_empty_preview(0);
    channel.force_result_output(0, Some(fixture["output"].clone()), None);
    let prepare = || adapter.prepare_in_context(&catalog, &principal, &session, id, fixture["input"].clone(), 0, Some(context.clone()), 0).unwrap();
    let stale = prepare();
    assert_eq!(stale.preview["deferred"], true);
    assert!(!channel.frame_log().iter().any(|(_, command)| matches!(command, AppCommand::PureCommand { .. })));
    assert!(adapter.transaction_begin(&session, &[stale.prepared_handle.clone()], 1).is_err());
    channel.bump_generation(0);
    assert_eq!(adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(stale.prepared_handle), ..Default::default() }, 0, 1).unwrap_err().code, GatewayErrorCode::RevisionConflict);
    assert!(!channel.frame_log().iter().any(|(_, command)| matches!(command, AppCommand::PureCommand { .. })));
    let prepared = prepare();
    let report = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle.clone()), ..Default::default() }, 0, 1).unwrap();
    assert_eq!(report.status, InvocationStatus::Succeeded);
    assert_eq!(report.untrusted["content"], fixture["output"]);
    assert!(!report.warnings.contains(&NO_CHANGE_WARNING.to_string()));
    assert!(report.undo_token.is_none());
    let commands = channel.frame_log();
    let dispatched: Vec<_> = commands.iter().filter_map(|(_, command)| match command {
        AppCommand::PureCommand { capability_id, input, view_state } => Some((capability_id, input, view_state)),
        _ => None,
    }).collect();
    assert_eq!(dispatched.len(), 1);
    assert_eq!(dispatched[0].0, id);
    assert_eq!(dispatched[0].1, &fixture["input"]);
    assert_eq!(dispatched[0].2.as_ref(), Some(&context));
    assert!(!commands.iter().any(|(_, command)| matches!(command, AppCommand::TransactionPrepare { .. } | AppCommand::TransactionCommit { .. })));
    assert!(adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 2).is_err());
}

/// 🪞️ The exact PureCommand op payload (preview) and the exact TransactionPrepare op payload
/// (commit) sent over the wire must be byte-identical — asserted on the recorded frame log, not
/// on internal state. `MockArtifactChannel::handle` derives its `PureCommand` Emit bytes
/// deterministically from `(capability_id, input)`, so reconstructing the expected bytes here
/// (rather than reading them back off a response, which the command-only frame log does not
/// carry) is exact, not approximate.
/// 🧭️ Ticket `26/11/26/SEMIO-MCP-WORKING-END-TO-END`: a live shell run showed `action_prepare` of the catalog-only
/// `ui.dialog.open` routing its baseline read to whichever plugin was first and failing after the instance wait. `ui.dialog.open`
/// now runs as the direct `ui_dialog_open` tool and is refused naming it; a gateway capability that is truly catalog-only has
/// no executor at all and is refused by name too.
#[test]
fn a_catalog_only_gateway_capability_is_refused_by_name_before_any_plugin_is_asked() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let mut capability = synthetic_capability("ui.nothing.runs", &[], ApprovalMode::Never, false);
    capability.owner = CapabilityOwner::Gateway;
    capability.exposure = ToolExposure::CatalogOnly;
    let catalog = single_capability_catalog(capability);
    let error = adapter.prepare(&catalog, &principal(&[]), &SessionHandle::new("catalog-only-gateway"), "ui.nothing.runs", serde_json::json!({}), 0, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
    assert!(error.message.contains("`ui.nothing.runs` is a gateway capability with no artifact behind it"), "{}", error.message);
    assert!(error.details["remedy"]["en"].as_str().is_some_and(|remedy| remedy.contains("ui_dialog_open")));
}

/// 🗨️ `ui.dialog.open` is executed, not refused: `action_prepare` points at the tool that runs it through the shell bridge.
#[test]
fn the_dialog_capability_is_refused_by_action_prepare_naming_the_tool_that_runs_it() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let capability = semio_os_mcp_catalog::catalog::ui_dialog_open_capability(&["createArtifact".to_string()]);
    let catalog = single_capability_catalog(capability);
    let error = adapter.prepare(&catalog, &principal(&[]), &SessionHandle::new("dialog-direct"), "ui.dialog.open", serde_json::json!({ "dialogId": "createArtifact" }), 0, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
    assert_eq!(error.details["tool"], "ui_dialog_open");
}

#[test]
fn preview_ops_and_the_ops_actually_committed_are_the_same_bytes() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);

    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();
    let preview_ops_count = prepared.preview["opsCount"]["document"].as_u64().unwrap();

    let report = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 1).unwrap();
    assert_eq!(report.status, InvocationStatus::Succeeded);

    let log = channel.frame_log();
    assert!(log.iter().any(|(_, command)| matches!(command, AppCommand::PureCommand { .. })), "a PureCommand was sent during preview");
    let expected_op = serde_json::to_vec(&serde_json::json!({ "capabilityId": "cad.editor.cmd.translateSelection", "input": {"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]} })).unwrap();
    let prepare_ops: Vec<Vec<u8>> = log
        .iter()
        .find_map(|(_, command)| match command {
            AppCommand::TransactionPrepare { ops, .. } => Some(ops.document.clone()),
            _ => None,
        })
        .expect("a TransactionPrepare was sent");
    assert_eq!(prepare_ops.len() as u64, preview_ops_count);
    assert_eq!(prepare_ops, vec![expected_op], "the op bytes committed must be byte-identical to what PureCommand emitted during preview");
}

//#endregion 🔖️PreviewVsCommit

//#region 🔖️NoChange

#[test]
fn an_action_whose_preview_produced_no_operation_commits_nothing_and_says_so() {
    let (adapter, channel, _handles, audit) = harness(AutoApprovePolicy::Never);
    let catalog = single_capability_catalog(synthetic_capability("note.editor.cmd.duplicateSelection", &["artifacts.write"], ApprovalMode::Never, false));
    let session = SessionHandle::new("sess_no_change");
    let principal = principal(&["artifact.write"]);
    channel.force_empty_preview(0);

    let prepared = adapter.prepare(&catalog, &principal, &session, "note.editor.cmd.duplicateSelection", serde_json::json!({}), 0, 0).unwrap();
    assert_eq!(prepared.preview["opsCount"], serde_json::json!({ "document": 0, "config": 0, "draft": 0, "childOpBytes": 0 }));
    let report = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle.clone()), ..Default::default() }, 0, 1).unwrap();

    assert_eq!(report.status, InvocationStatus::Succeeded);
    assert_eq!(report.warnings, vec![NO_CHANGE_WARNING.to_string()]);
    assert_eq!(report.revision_after, report.revision_before, "nothing committed, so the head did not move");
    assert_eq!(report.undo_token, None, "there is nothing to undo");
    assert!(report.postconditions.is_empty());
    assert!(!channel.frame_log().iter().any(|(_, command)| matches!(command, AppCommand::TransactionPrepare { .. } | AppCommand::TransactionCommit { .. })), "no guest transaction is opened over an empty op list");
    assert!(assert_events(&audit).iter().any(|event| event.outcome == "no_change"), "the audit lane records the no-change outcome");
    assert!(adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 2).is_err(), "the prepared handle is spent");
}

#[test]
fn an_action_that_edits_only_owned_children_commits_their_groups_byte_for_byte() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = single_capability_catalog(synthetic_capability("flow.editor.addWidget", &["artifacts.write"], ApprovalMode::Never, false));
    let session = SessionHandle::new("sess_children");
    let principal = principal(&["artifact.write"]);
    let groups = vec![9, 8, 7, 6];
    channel.force_child_preview(0, groups.clone());

    let prepared = adapter.prepare(&catalog, &principal, &session, "flow.editor.addWidget", serde_json::json!({}), 0, 0).unwrap();
    assert_eq!(prepared.preview["opsCount"], serde_json::json!({ "document": 0, "config": 0, "draft": 0, "childOpBytes": 4 }));
    let report = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 1).unwrap();

    assert_eq!(report.status, InvocationStatus::Succeeded);
    assert!(!report.warnings.contains(&NO_CHANGE_WARNING.to_string()), "a child-only edit is a change: {:?}", report.warnings);
    assert!(report.undo_token.is_some(), "a committed child group can be undone");
    let carried = channel
        .frame_log()
        .iter()
        .find_map(|(_, command)| match command {
            AppCommand::TransactionPrepare { ops, .. } => Some(ops.children.clone()),
            _ => None,
        })
        .expect("a TransactionPrepare was sent");
    assert_eq!(carried, groups, "the child groups reach the guest byte for byte");
}

//#endregion 🔖️NoChange

//#region 🔖️RevisionConflict

//#region 🔖️RevisionGuardLaws

/// ⚔️ Simulate a concurrent edit landing between prepare and invoke.
///
/// Only a ReadHistory (a pure read) may have been sent after the staleness became detectable —
/// no TransactionPrepare/TransactionCommit anywhere in the whole log.
fn revision_bound_capability() -> CapabilityDefinition {
    let mut capability = synthetic_capability("table.set-cell", &[], ApprovalMode::Never, false);
    capability.input_schema = serde_json::json!({ "type": "object", "properties": { "row": { "type": "integer" }, "revision": { "type": "string", "x-semio-format": "documentRevision" } }, "required": ["row"] });
    capability
}

/// 🔐️ A one-shot invoke that omits its revision argument and names no `expectedRevision` is refused by name before anything
/// reaches the guest — no lane writes last-writer-wins (ticket 26/09/23, G12 session 14c).
#[test]
fn an_omitted_revision_without_a_document_guard_is_refused_by_name_and_nothing_is_sent() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = single_capability_catalog(revision_bound_capability());
    let session = SessionHandle::new("sess_1");
    let principal = principal(&[]);
    let error = adapter.invoke(&catalog, &principal, &session, InvokeRequest { capability_id: Some("table.set-cell".into()), input: Some(serde_json::json!({ "row": 0 })), ..Default::default() }, 0, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::PreconditionFailed);
    assert_eq!(error.details.get("faultCode").and_then(serde_json::Value::as_str), Some(REVISION_GUARD_REQUIRED_FAULT_CODE));
    assert!(error.details.pointer("/remedy/de").and_then(serde_json::Value::as_str).is_some_and(|remedy| !remedy.is_empty()));
    assert!(channel.frame_log().is_empty(), "nothing may reach the guest: {:?}", channel.frame_log());
}

/// 🔐️ Behind a passed document-level guard the omission is admitted — the prepared handle (its baseline re-checked at invoke)
/// and an explicit `expectedRevision` — and a stale `expectedRevision` is a revision conflict with no mutation sent.
#[test]
fn an_omitted_revision_behind_a_passed_document_guard_commits_and_a_stale_guard_is_a_conflict() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = single_capability_catalog(revision_bound_capability());
    let session = SessionHandle::new("sess_1");
    let principal = principal(&[]);
    let request = |expected_revision: Option<RevisionStamp>| InvokeRequest { capability_id: Some("table.set-cell".into()), input: Some(serde_json::json!({ "row": 0 })), expected_revision, ..Default::default() };
    let prepared = adapter.prepare(&catalog, &principal, &session, "table.set-cell", serde_json::json!({ "row": 0 }), 0, 0).unwrap();
    let via_handle = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 1).unwrap();
    assert_eq!(via_handle.status, InvocationStatus::Succeeded);
    let current = adapter.prepare(&catalog, &principal, &session, "table.set-cell", serde_json::json!({ "row": 0 }), 0, 2).unwrap().expected_revision.expect("a baseline");
    let guarded = adapter.invoke(&catalog, &principal, &session, request(Some(current.clone())), 0, 3).unwrap();
    assert_eq!(guarded.status, InvocationStatus::Succeeded);
    let before_stale = channel.frame_log().len();
    let error = adapter.invoke(&catalog, &principal, &session, request(Some(current)), 0, 4).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::RevisionConflict);
    assert!(!channel.frame_log()[before_stale..].iter().any(|(_, command)| matches!(command, AppCommand::TransactionPrepare { .. } | AppCommand::TransactionCommit { .. })), "a stale guard sent a mutation");
}

//#endregion 🔖️RevisionGuardLaws

#[test]
fn stale_expected_revision_is_a_revision_conflict_with_no_mutation_sent() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);

    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();

    channel.bump_generation(0);
    let before_invoke = channel.frame_log().len();

    let stale = RevisionStamp { artifact_id: "mock-artifact-0".into(), head_edit_id: "edit-0".into(), cursor: "gen-0".into(), line: None };
    let error = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), expected_revision: Some(stale), ..Default::default() }, 0, 1).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::RevisionConflict);

    let log = channel.frame_log();
    assert!(!log.iter().any(|(_, command)| matches!(command, AppCommand::TransactionPrepare { .. } | AppCommand::TransactionCommit { .. })), "a mutation command was sent despite a stale expectedRevision: {log:?}");
    assert!(log.len() > before_invoke, "invoke must have issued at least the ReadHistory recheck");
}

//#endregion 🔖️RevisionConflict

//#region 🔖️Idempotency

/// 🔁️ A replay with a DIFFERENT prepared handle in the request would normally re-resolve, but the
/// idempotency key alone must short-circuit before any channel command is sent a second time.
#[test]
fn idempotent_replay_performs_exactly_one_mutation() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);

    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();
    let request = InvokeRequest { prepared_handle: Some(prepared.prepared_handle), idempotency_key: Some("key-1".into()), ..Default::default() };

    let first = adapter.invoke(&catalog, &principal, &session, request.clone(), 0, 1).unwrap();
    assert!(!first.replayed);
    let commits_after_first = channel.frame_log().iter().filter(|(_, command)| matches!(command, AppCommand::TransactionCommit { .. })).count();
    assert_eq!(commits_after_first, 1);

    let second = adapter.invoke(&catalog, &principal, &session, InvokeRequest { idempotency_key: Some("key-1".into()), ..request }, 0, 2).unwrap();
    assert!(second.replayed);
    assert_eq!(second.invocation_id, first.invocation_id);
    let commits_after_second = channel.frame_log().iter().filter(|(_, command)| matches!(command, AppCommand::TransactionCommit { .. })).count();
    assert_eq!(commits_after_second, 1, "a replayed idempotency key must not perform a second mutation");
}

//#endregion 🔖️Idempotency

//#region 🔖️UndoRoundTrip

#[test]
fn undo_token_round_trips_through_history_undo_and_redo() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);

    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();
    let report = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 1).unwrap();
    let undo_token = report.undo_token.expect("a committed invocation mints an undo token");

    let undo_report = adapter.history_undo(&session, &undo_token, 2).unwrap();
    assert_eq!(undo_report.members, 1);
    assert!(undo_report.warnings.is_empty());
    assert!(channel.frame_log().iter().any(|(_, command)| matches!(command, AppCommand::TransactionUndo { .. })));

    let redo_report = adapter.history_redo(&session, &undo_token, 3).unwrap();
    assert_eq!(redo_report.members, 1);
    assert!(channel.frame_log().iter().any(|(_, command)| matches!(command, AppCommand::TransactionRedo { .. })));
}

#[test]
fn remote_approval_history_retains_opaque_authority_in_its_private_session_port() {
    let (adapter, _channel, handles, _audit) = harness(AutoApprovePolicy::Never);
    let port = Arc::new(RecordingHistoryUndoPort::default());
    adapter.bind_history_undo_port(port.clone());
    let session = SessionHandle::new("sess_owner");
    let scope = semio_os_kernel::os_directory::DocumentScope::new("space-a", "document-a");
    let authority=semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(r#"{"ownerReceipt":"opaque-authority"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let token = adapter
        .retain_hub_inference_approval_undo(&session, "https://hub.invalid", &scope, "inference/document", &authority, 7)
        .expect("Hub receipt mints one private undo token");
    let retained = handles.resolve(&token, &session, 8).expect("owner resolves its token");
    let encoded = serde_json::to_string(&retained.payload).expect("payload");
    assert!(encoded.contains("hub-inference-approval") && !encoded.contains("inverse") && !encoded.contains("mutation"), "{encoded}");
    let report = adapter.history_undo(&session, &token, 9).expect("history routes through the Hub port");
    assert_eq!((report.members, report.warnings.len()), (1, 0));
    let observed = port.members.lock().expect("history members lock poisoned");
    assert_eq!(observed.len(), 1);
    assert_eq!((observed[0].space_id.as_str(), observed[0].document_id.as_str()), ("space-a", "document-a"));
    assert_eq!(observed[0].payload, authority);
    drop(observed);
    let redo = adapter.history_redo(&session, &token, 10).expect_err("remote durable undo cannot be replayed as a fabricated redo");
    assert_eq!(redo.code, GatewayErrorCode::SideEffectRejected);
    assert_eq!(port.members.lock().expect("history members lock poisoned").len(), 1);
    assert_eq!(adapter.history_undo(&SessionHandle::new("sess_foreign"), &token, 11).expect_err("foreign session cannot resolve token").code, GatewayErrorCode::PermissionDenied);
}

//#endregion 🔖️UndoRoundTrip

//#region 🔖️ApprovalGateBlocksThenProceeds

#[test]
fn approval_gate_blocks_a_destructive_capability_without_approval_and_proceeds_with_it() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let capability = synthetic_capability("gateway.destructiveThing", &[], ApprovalMode::Always, true);
    let catalog = single_capability_catalog(capability);
    let session = SessionHandle::new("sess_1");
    let principal = principal(&[]);

    let prepared = adapter.prepare(&catalog, &principal, &session, "gateway.destructiveThing", serde_json::json!({}), 0, 0).unwrap();

    let blocked = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle.clone()), ..Default::default() }, 0, 1).unwrap_err();
    assert_eq!(blocked.code, GatewayErrorCode::ApprovalRequired);
    let approval_handle = blocked.details["approvalHandle"].as_str().unwrap().to_string();

    let approved_handle = adapter.resolve_approval(&session, &approval_handle, true, 2).unwrap();
    let succeeded = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), approval_handle: Some(approved_handle), ..Default::default() }, 0, 3).unwrap();
    assert_eq!(succeeded.status, InvocationStatus::Succeeded);
}

//#endregion 🔖️ApprovalGateBlocksThenProceeds

//#region 🔖️ScopeDenialAudited

/// 🚫️ No scopes granted at all
#[test]
fn a_capability_whose_scopes_exceed_the_principals_is_permission_denied_and_audited() {
    let (adapter, _channel, _handles, audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&[]);

    let error = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::PermissionDenied);

    let events = assert_events(&audit);
    assert!(events.iter().any(|event| matches!(&event.decision, AuditDecision::Denied { code } if *code == GatewayErrorCode::PermissionDenied) && event.capability == "cad.editor.cmd.translateSelection"));
}

//#endregion 🔖️ScopeDenialAudited

//#region 🔖️Cancel

#[test]
fn cancel_drops_a_prepared_handle() {
    let (adapter, _channel, handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);

    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();
    assert_eq!(handles.len(), 1);
    adapter.cancel(&session, &prepared.prepared_handle, 1).unwrap();
    assert_eq!(handles.len(), 0);

    let error = adapter.cancel(&session, &prepared.prepared_handle, 2).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::NotFound);
}

//#endregion 🔖️Cancel

//#region 🔖️InstanceBusy

/// 🚧️ Occupy instance 0 with an externally-pending transaction that never clears.
#[test]
fn instance_busy_retries_then_precondition_failed() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);

    let _ = exchange_blocking(
        &mut channel.clone(),
        0,
        vec![AppCommand::TransactionPrepare { txn_id: "external".into(), ops: PreparedOps::default(), origin: MutationOrigin::Agent { principal: "someone-else".into(), invocation_id: "x".into() } }],
    );

    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();
    let error = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 1).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::PreconditionFailed);

    let attempts = channel.frame_log().iter().filter(|(_, command)| matches!(command, AppCommand::TransactionPrepare { .. })).count();
    assert_eq!(attempts as u32, INSTANCE_BUSY_MAX_ATTEMPTS + 1, "one external prepare plus every retry attempt");
}

//#endregion 🔖️InstanceBusy

//#region 🔖️GenerationMismatch

/// 🕰️ Force the LOW-LEVEL commit to see a stale base_generation without going through the upfront
/// expectedRevision recheck (which used the freshly re-read current revision as `expected`) —
/// bump AFTER our own ReadHistory recheck would run, by scripting a commit-time fault directly.
#[test]
fn a_concurrent_edit_between_prepare_and_commit_is_a_revision_conflict() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);

    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();
    channel.force_commit_fault(0, Fault { code: "transaction.generation-mismatch".into(), message: "base generation stale".into() });

    let error = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 1).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::RevisionConflict);
}

//#endregion 🔖️GenerationMismatch

/// 📮️ A hub-bound commit whose relay the hub did not acknowledge — silent past its wait, or refused by a terminal link —
/// is reverted in the session and answered as an error; only an acknowledged relay is a write the agent is told
/// succeeded (measured 2026-09-28 by H13: a spectator's addBlock answered SUCCEEDED while the hub head stayed 0).
#[test]
fn a_commit_the_hub_did_not_acknowledge_is_reverted_and_never_reported_as_a_write() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);
    let invoke = |outcome: HubRelayOutcome, at: u64| {
        let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, at).unwrap();
        channel.force_relay(0, outcome);
        adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, at + 1)
    };
    let silent = invoke(HubRelayOutcome { acknowledged: false, detail: "remote=backoff pending=1".into(), refused: None }, 0).expect_err("a silent hub is never a write");
    assert_eq!((silent.code, silent.retryable), (GatewayErrorCode::PluginUnavailable, true));
    assert!(silent.message.contains("reverted") && silent.message.contains("remote=backoff pending=1"), "{}", silent.message);
    let revoked = store::sync::DocumentLinkStatus::AccessRevoked.code().to_string();
    let refused = invoke(HubRelayOutcome { acknowledged: false, detail: "access was withdrawn".into(), refused: Some(revoked) }, 10).expect_err("a refused relay is never a write");
    assert_eq!(refused.code, GatewayErrorCode::PermissionDenied);
    assert!(refused.message.contains("reverted"), "{}", refused.message);
    let acknowledged = invoke(HubRelayOutcome { acknowledged: true, detail: "the hub acknowledged every relayed envelope".into(), refused: None }, 20).expect("an acknowledged relay is a write");
    assert_eq!(acknowledged.status, InvocationStatus::Succeeded);
    assert!(acknowledged.postconditions.iter().any(|condition| condition == "relay:acknowledged") && acknowledged.warnings.is_empty(), "{acknowledged:?}");
}

/// 👁️ A spectator's edit and an edit with no live hub document are refused by name: `PERMISSION_DENIED` with an en + de
/// remedy, and `PRECONDITION_FAILED`.
#[test]
fn a_hub_edit_that_cannot_reach_the_hub_is_refused_by_name() {
    let spectator = map_fault(&Fault { code: VIEWER_READ_ONLY_FAULT_CODE.into(), message: "spectator".into() });
    assert_eq!(spectator.code, GatewayErrorCode::PermissionDenied);
    assert_eq!(spectator.details["faultCode"], VIEWER_READ_ONLY_FAULT_CODE);
    assert_ne!(spectator.details["remedy"]["en"], spectator.details["remedy"]["de"], "de is a translation, not a copy");
    let unbound = map_fault(&Fault { code: HUB_EDIT_UNBOUND_FAULT_CODE.into(), message: "no document".into() });
    assert_eq!((unbound.code, unbound.retryable), (GatewayErrorCode::PreconditionFailed, false));
    let silent = map_fault(&Fault { code: HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE.into(), message: "silent".into() });
    assert_eq!((silent.code, silent.retryable), (GatewayErrorCode::PluginUnavailable, true));
}

//#region 🔖️BudgetExceeded

#[test]
fn budget_exceeded_fault_maps_to_budget_exceeded_code() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);

    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();
    channel.force_budget_exceeded(0);
    let error = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 1).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::BudgetExceeded);
    assert!(error.retryable);
}

//#endregion 🔖️BudgetExceeded

//#region 🔖️FaultMapping

#[test]
fn every_fault_code_maps_to_the_right_gateway_error_code() {
    use semio_os_mcp_port::channel_port::{first_artifact_reply, AppFrame};
    let cases = [
        ("viewer.read-only", GatewayErrorCode::PermissionDenied),
        ("capability-denied", GatewayErrorCode::PermissionDenied),
        ("app.command.rejected", GatewayErrorCode::SideEffectRejected),
        ("transaction.generation-mismatch", GatewayErrorCode::RevisionConflict),
        ("transaction.instance-busy", GatewayErrorCode::PreconditionFailed),
        ("budget.exceeded", GatewayErrorCode::BudgetExceeded),
        ("job.cancelled", GatewayErrorCode::Cancelled),
        ("plugin.unavailable", GatewayErrorCode::PluginUnavailable),
        ("transaction.member-rejected", GatewayErrorCode::PreconditionFailed),
        ("interactive-job.not-ui-safe", GatewayErrorCode::PluginUnavailable),
        ("interactive-job.preview-output", GatewayErrorCode::InputInvalid),
        ("interactive-job.worker-pump", GatewayErrorCode::Internal),
        ("some.unrecognised.code", GatewayErrorCode::Internal),
    ];
    for (code, expected) in cases {
        let mapped = map_fault(&Fault { code: code.to_string(), message: "x".into() });
        assert_eq!(mapped.code, expected, "fault code {code} mapped to {:?}, expected {:?}", mapped.code, expected);
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("artifact-reply.json")).unwrap();
    for row in fixture.as_array().unwrap() {
        for framed in [false, true] {
            let fault = Fault { code: row["fault"].as_str().unwrap().into(), message: "original diagnosis".into() };
            let reply = if framed { Ok(vec![AppFrame::Error(fault)]) } else { Err(fault) };
            let error = first_artifact_reply(reply).unwrap_err();
            assert_eq!(serde_json::to_value(error.code).unwrap(),row["code"]);
            assert_eq!(Some(error.retryable),row["retryable"].as_bool());
            assert_eq!(error.message,"original diagnosis");
        }
    }
    assert!(!map_fault(&Fault { code: "interactive-job.not-ui-safe".into(), message: "x".into() }).retryable, "a verb kept out of the agent lane does not come back by retrying");
}

#[test]
fn a_verb_whose_lane_an_agent_cannot_carry_is_refused_by_name_with_an_en_and_de_remedy() {
    let message = "action 'exportVideo' publishes a file download that an agent transaction cannot carry; it runs only from the shell";
    let mapped = map_fault(&Fault { code: AGENT_LANE_UNCARRIED_FAULT_CODE.into(), message: message.into() });
    assert_eq!(mapped.code, GatewayErrorCode::PluginUnavailable);
    assert!(!mapped.retryable, "an uncarried lane does not appear by retrying");
    assert_eq!(mapped.message, message, "the guest's refusal names the action and the lane");
    assert_eq!(mapped.details["faultCode"], AGENT_LANE_UNCARRIED_FAULT_CODE);
    for (locale, remedy) in [("en", AGENT_LANE_UNCARRIED_REMEDY.0), ("de", AGENT_LANE_UNCARRIED_REMEDY.1)] {
        assert_eq!(mapped.details["remedy"][locale], remedy, "remedy.{locale}");
        assert!(!remedy.trim().is_empty(), "remedy.{locale} is non-empty");
    }
    assert_ne!(AGENT_LANE_UNCARRIED_REMEDY.0, AGENT_LANE_UNCARRIED_REMEDY.1, "de is a translation, not a copy");
    let no_effect = map_fault(&Fault { code: COMMAND_NO_EFFECT_FAULT_CODE.into(), message: "action 'createEdge' changes nothing here".into() });
    assert_eq!(no_effect.code, GatewayErrorCode::PreconditionFailed, "a verb that changes nothing in this state is a precondition, not a shell-only verb");
    assert!(!no_effect.retryable, "the same invocation on the same state changes nothing again");
    assert_eq!(no_effect.details["faultCode"], COMMAND_NO_EFFECT_FAULT_CODE);
    for (locale, remedy) in [("en", COMMAND_NO_EFFECT_REMEDY.0), ("de", COMMAND_NO_EFFECT_REMEDY.1)] {
        assert_eq!(no_effect.details["remedy"][locale], remedy, "no-effect remedy.{locale}");
    }
    assert_ne!(COMMAND_NO_EFFECT_REMEDY.0, COMMAND_NO_EFFECT_REMEDY.1, "de is a translation, not a copy");
    let budget = map_fault(&Fault { code: AGENT_LANE_PREVIEW_BUDGET_FAULT_CODE.into(), message: "the preview of 'solve' was still running after its budget".into() });
    assert_eq!((budget.code, budget.retryable, budget.details["faultCode"].as_str()), (GatewayErrorCode::PluginUnavailable, false, Some(AGENT_LANE_PREVIEW_BUDGET_FAULT_CODE)));
    let targets = map_fault(&Fault { code: COMMAND_TARGETS_REQUIRED_FAULT_CODE.into(), message: "patchNodes needs node ids or a node selection".into() });
    assert_eq!(targets.code, GatewayErrorCode::InputInvalid, "the agent passes the ids the verb declares");
}

/// 🚫️ A hub link the hub ended refuses the agent by name: withdrawn access is `PERMISSION_DENIED`, an expired link
/// `PLUGIN_UNAVAILABLE` — never an internal defect, never a success.
#[test]
fn a_terminal_hub_link_refuses_the_agent_by_name() {
    let revoked = map_fault(&Fault { code: store::sync::DocumentLinkStatus::AccessRevoked.code().into(), message: "revoked".into() });
    assert_eq!(revoked.code, GatewayErrorCode::PermissionDenied);
    let expired = map_fault(&Fault { code: store::sync::DocumentLinkStatus::LinkExpired.code().into(), message: "expired".into() });
    assert_eq!(expired.code, GatewayErrorCode::PluginUnavailable);
}

//#endregion 🔖️FaultMapping

//#region 🔖️SagaCompensation

/// 🚦️ Which prepared actions `transaction_begin` admits: a saga cannot ask for an approval, and takes one view run.
#[test]
fn saga_admission_follows_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/saga-admission.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::parse(row["autoApprove"].as_str().unwrap()).unwrap());
        let approval = match row["approval"].as_str().unwrap() {
            "never" => ApprovalMode::Never,
            "always" => ApprovalMode::Always,
            _ => ApprovalMode::WhenDestructive,
        };
        let catalog = single_capability_catalog(synthetic_capability("gateway.member", &[], approval, row["destructive"].as_bool().unwrap()));
        let session = SessionHandle::new("sess_saga_admission");
        let context = OwnedViewModel::from(semio_framework::ViewModel::new(Locale::En, Terminology::Native));
        let handles: Vec<String> = row["viewOnly"].as_array().unwrap().iter().enumerate().map(|(index, view_only)| {
            let instance = index as u32;
            if view_only.as_bool().unwrap() {
                channel.force_view_only(instance);
            }
            adapter.prepare_in_context(&catalog, &principal(&[]), &session, "gateway.member", serde_json::json!({}), instance, Some(context.clone()), 0).unwrap().prepared_handle
        }).collect();
        let begun = adapter.transaction_begin(&session, &handles, 1);
        let code = begun.map_or_else(|error| serde_json::to_value(error.code).unwrap().as_str().unwrap().to_string(), |_| "admitted".to_string());
        assert_eq!(code, row["begin"].as_str().unwrap(), "{name}");
        assert!(!channel.frame_log().iter().any(|(_, command)| matches!(command, AppCommand::TransactionCommit { .. } | AppCommand::View(_))), "{name}");
    }
}

/// 💥️ A failing view run undoes the committed document members and leaves the view session as it was.
#[test]
fn a_saga_whose_view_run_fails_undoes_its_document_members() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = two_capability_catalog(synthetic_capability("gateway.memberA", &[], ApprovalMode::Never, false), synthetic_capability("gateway.memberB", &[], ApprovalMode::Never, false));
    let session = SessionHandle::new("sess_saga_fail");
    let principal = principal(&[]);
    let context = OwnedViewModel::from(semio_framework::ViewModel::new(Locale::En, Terminology::Native));
    channel.force_view_only(1);
    let edit = adapter.prepare(&catalog, &principal, &session, "gateway.memberA", serde_json::json!({}), 0, 0).unwrap();
    let view = adapter.prepare_in_context(&catalog, &principal, &session, "gateway.memberB", serde_json::json!({}), 1, Some(context), 0).unwrap();
    let saga = adapter.transaction_begin(&session, &[edit.prepared_handle, view.prepared_handle], 1).unwrap();
    channel.force_view_run_fails(1);

    assert!(adapter.transaction_commit(&principal, &session, &saga, 2).is_err());
    assert!(channel.frame_log().iter().any(|(instance, command)| *instance == 0 && matches!(command, AppCommand::TransactionUndo { .. })));
    assert!(adapter.view_session(1).is_none());
}

/// 🎥️ A view-only member runs after the document members committed, and never for a saga that is rolled back.
#[test]
fn a_saga_runs_its_view_only_member_after_the_document_commit_and_never_on_rollback() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = two_capability_catalog(synthetic_capability("gateway.memberA", &[], ApprovalMode::Never, false), synthetic_capability("gateway.memberB", &[], ApprovalMode::Never, false));
    let session = SessionHandle::new("sess_saga_view");
    let principal = principal(&[]);
    channel.force_view_only(1);
    let context = OwnedViewModel::from(semio_framework::ViewModel::new(Locale::En, Terminology::Native));
    let begin = || {
        let edit = adapter.prepare(&catalog, &principal, &session, "gateway.memberA", serde_json::json!({}), 0, 0).unwrap();
        let view = adapter.prepare_in_context(&catalog, &principal, &session, "gateway.memberB", serde_json::json!({}), 1, Some(context.clone()), 0).unwrap();
        adapter.transaction_begin(&session, &[edit.prepared_handle, view.prepared_handle], 1).unwrap()
    };
    let runs = || channel.frame_log().iter().filter(|(_, command)| matches!(command, AppCommand::View(_))).count();

    adapter.transaction_rollback(&session, &begin(), 2).unwrap();
    assert_eq!(runs(), 0);

    let report = adapter.transaction_commit(&principal, &session, &begin(), 2).unwrap();
    assert_eq!(report.members.len(), 2);
    assert!(report.members[1].edit_id.is_empty());
    let log = channel.frame_log();
    let committed = log.iter().position(|(_, command)| matches!(command, AppCommand::TransactionCommit { .. })).unwrap();
    let ran = log.iter().position(|(_, command)| matches!(command, AppCommand::View(_))).unwrap();
    assert!(committed < ran);
    assert_eq!(runs(), 1);
}

/// ↩️ Member A (instance 0) will fail its commit; its undo (compensation) must be attempted after
/// member B (instance 1, committed first since commit runs in REVERSE discovery order) succeeds.
#[test]
fn saga_commits_in_reverse_discovery_order_and_compensates_on_failure() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let capability_a = synthetic_capability("gateway.memberA", &[], ApprovalMode::Never, false);
    let capability_b = synthetic_capability("gateway.memberB", &[], ApprovalMode::Never, false);
    let catalog = two_capability_catalog(capability_a, capability_b);
    let session = SessionHandle::new("sess_1");
    let principal = principal(&[]);

    let prepared_a = adapter.prepare(&catalog, &principal, &session, "gateway.memberA", serde_json::json!({}), 0, 0).unwrap();
    let prepared_b = adapter.prepare(&catalog, &principal, &session, "gateway.memberB", serde_json::json!({}), 1, 0).unwrap();

    channel.force_commit_fault(0, Fault { code: "app.command.rejected".into(), message: "A rejected".into() });

    let saga_handle = adapter.transaction_begin(&session, &[prepared_a.prepared_handle, prepared_b.prepared_handle], 1).unwrap();
    let error = adapter.transaction_commit(&principal, &session, &saga_handle, 2).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::SideEffectRejected);

    let log = channel.frame_log();
    let commit_order: Vec<u32> = log.iter().filter_map(|(instance, command)| matches!(command, AppCommand::TransactionCommit { .. }).then_some(*instance)).collect();
    assert_eq!(commit_order, vec![1, 0], "commit must run in reverse discovery order (B=instance 1 before A=instance 0)");
    assert!(log.iter().any(|(instance, command)| *instance == 1 && matches!(command, AppCommand::TransactionUndo { .. })), "member B (already committed) must be compensated via TransactionUndo");
}

/// 💥️ Compensating the already-committed member B also fails
#[test]
fn compensation_failure_itself_is_reported_as_compensation_failed() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let capability_a = synthetic_capability("gateway.memberA", &[], ApprovalMode::Never, false);
    let capability_b = synthetic_capability("gateway.memberB", &[], ApprovalMode::Never, false);
    let catalog = two_capability_catalog(capability_a, capability_b);
    let session = SessionHandle::new("sess_1");
    let principal = principal(&[]);

    let prepared_a = adapter.prepare(&catalog, &principal, &session, "gateway.memberA", serde_json::json!({}), 0, 0).unwrap();
    let prepared_b = adapter.prepare(&catalog, &principal, &session, "gateway.memberB", serde_json::json!({}), 1, 0).unwrap();

    channel.force_commit_fault(0, Fault { code: "app.command.rejected".into(), message: "A rejected".into() });
    channel.force_undo_fails(1);

    let saga_handle = adapter.transaction_begin(&session, &[prepared_a.prepared_handle, prepared_b.prepared_handle], 1).unwrap();
    let error = adapter.transaction_commit(&principal, &session, &saga_handle, 2).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::CompensationFailed);
}

//#endregion 🔖️SagaCompensation

//#region 🔖️Misc

#[test]
fn unknown_capability_id_is_not_found() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);
    let error = adapter.prepare(&catalog, &principal, &session, "no.such.capability", serde_json::json!({}), 0, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::NotFound);
}

/// 🐛️ post-unblock fix: this test originally sent `{}` and asserted `INPUT_INVALID`, on the wrong
/// assumption that translateSelection's `dx`/`dy`/`dz`/`objectIds` args are required. They are
/// not — `🧫️fixtures/🦀️.rs`'s `string_array_arg`/`number_arg` helpers never call
/// `ActionArgDef::required()`, so the compiled `input_schema` has no `"required"` array at all,
/// and `{}` is genuinely schema-valid (confirmed directly by the repo-owned validator built from
/// this exact capability's `input_schema` reports `is_valid(&json!({}))  == true`). The test
/// encoded the wrong expectation, not a defect in `prepare`'s validation — `prepare` itself was
/// already correctly invoking the validator (confirmed: the same validator correctly rejects a
/// wrong-typed `dx` and an `additionalProperties:false`-violating unknown field). Fixed by
/// asserting against genuinely-invalid input instead of an incorrectly-assumed-required field.
///
/// `dx` is declared `ArgSchema::Number` — a string value violates the schema's `type: "number"`.
#[test]
fn invalid_input_against_the_capabilitys_schema_is_input_invalid() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);
    let error = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": "not a number"}), 0, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
}

/// 🐛️ post-unblock fix, second half: the schema's `additionalProperties: false` is the OTHER real
/// enforcement point translateSelection's own args never exercise (none of them are required) —
/// an unrecognised field must still be rejected.
#[test]
fn an_unrecognised_field_against_the_capabilitys_schema_is_input_invalid() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);
    let error = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"notARealArg": 1}), 0, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
}

/// ✅️ The flip side of the fix above, made explicit rather than left implicit: `{}` genuinely IS
/// valid input for translateSelection (no arg is required in this fixture), so `prepare` must
/// succeed for it — pinning down the exact behaviour the two tests above now correctly assume.
/// 🧮️ LAW (S19 relay, forms `addBlock` "missing field `kind`" on 7800/p33): an optional argument the agent leaves out runs
/// with its declared `default` — the shells' one effective-args rule (`manifest::effective_action_args`), the guest SDK no
/// longer fills defaults — the agent's own values run as given, and an undeclared key is still refused, never dropped.
#[test]
fn an_omitted_optional_argument_runs_with_its_declared_default() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let definitions = [
        semio_framework::manifest::ActionArgDef::text("kind", semio_ui_locale::LocalizedLabel::native("Kind", "Art")).default_value(&"text".to_string()),
        semio_framework::manifest::ActionArgDef::text("title", semio_ui_locale::LocalizedLabel::native("Title", "Titel")),
    ];
    let mut capability = synthetic_capability("forms.addBlock", &[], ApprovalMode::Never, false);
    capability.input_schema = serde_json::json!({ "type": "object", "properties": { "kind": { "type": "string", "default": "text" }, "title": { "type": "string" } }, "additionalProperties": false });
    capability.presentation.args = definitions.into_iter().map(|definition| CapabilityArgSummary { id: definition.id.clone(), label: definition.id.clone(), required: definition.required, definition: Some(definition) }).collect();
    let catalog = single_capability_catalog(capability);
    let session = SessionHandle::new("sess_1");
    let principal = principal(&[]);
    let sent = || channel.frame_log().into_iter().filter_map(|(_, command)| match command { AppCommand::PureCommand { input, .. } => Some(input), _ => None }).last();
    adapter.prepare(&catalog, &principal, &session, "forms.addBlock", serde_json::json!({}), 0, 0).expect("{} runs with the declared default");
    assert_eq!(sent(), Some(serde_json::json!({ "kind": "text" })));
    adapter.prepare(&catalog, &principal, &session, "forms.addBlock", serde_json::json!({ "kind": "choice", "title": "T" }), 0, 1).expect("given values run as given");
    assert_eq!(sent(), Some(serde_json::json!({ "kind": "choice", "title": "T" })));
    let refused = adapter.prepare(&catalog, &principal, &session, "forms.addBlock", serde_json::json!({ "notAnArg": 1 }), 0, 2).unwrap_err();
    assert_eq!(refused.code, GatewayErrorCode::InputInvalid, "an undeclared key is refused, never dropped");
}

#[test]
fn empty_input_is_valid_for_a_capability_with_no_required_args() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);
    adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({}), 0, 0).expect("no arg is required, so {} must be accepted");
}

#[test]
fn transaction_begin_requires_at_least_one_prepared_handle() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let session = SessionHandle::new("sess_1");
    let error = adapter.transaction_begin(&session, &[], 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
}

//#endregion 🔖️Misc

//#region 💡️Inference

/// 💡️ The general inference route reaches the channel as a REAL `AppCommand::Infer` carrying every
/// identity field the router needs, and the guest's own answer comes straight back out — the
/// contract `🏠️workspace`'s `PluginArtifactChannel` implements against `ArtifactInferenceRouter`.
#[test]
fn run_inference_sends_one_infer_command_and_returns_the_guest_result() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    for _ in 0..3{channel.bump_generation(3);}
    let command = InferCommand {
        
        plugin_id: "wfc".into(),
        artifact_kind: "s.wfc.wfc3d".into(),
        inference_schema: "s.wfc.wfc3d.solve".into(),
        revision: 4,
        document_generation:3,retained_policy:semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:3,maximum_capacity_bytes:129,maximum_release_bytes:4096,maximum_depth:2},
        cancellation_id: "cancel-1".into(),
        work_units: 64,
        maximum_elapsed_milliseconds: 13,
        canonical_payload: b"{\"seed\":7}".to_vec(),
        artifact_id: String::new(),
        artifact_document: None,
        cancel: InferenceCancel::default(),
    };
    let outcome = adapter.run_inference(3, command.clone()).expect("the mock channel answers a real Inferred frame");
    assert_eq!(outcome.inference_schema, "s.wfc.wfc3d.solve");
    assert!(outcome.complete);
    assert_eq!(outcome.payload, Some(b"{\"seed\":7}".to_vec()));
    assert_eq!(channel.frame_log(), vec![(3, AppCommand::Infer(command))], "exactly one Infer command, on the instance the caller named");
}

/// 💡️ A stale base generation is the guest/store's own rejection, mapped through the SAME
/// `map_fault` table every mutation fault travels — never swallowed, never retried silently.
#[test]
fn run_inference_maps_a_stale_generation_to_a_revision_conflict() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    for _ in 0..4{channel.bump_generation(0);}
    let command = InferCommand { plugin_id: "neutral".into(), artifact_kind: "test.neutral.record".into(), inference_schema: "test.neutral.record.compute".into(), document_generation:3,retained_policy:semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:3,maximum_capacity_bytes:129,maximum_release_bytes:4096,maximum_depth:2}, revision:7,cancellation_id:"original stale cancellation".into(),work_units:1,maximum_elapsed_milliseconds:13,canonical_payload:Vec::new(),artifact_id:String::new(),artifact_document:None,cancel:InferenceCancel::default() };
    let error = adapter.run_inference(0, command).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::RevisionConflict);
}

fn blocking_command(cancellation_id: &str) -> InferCommand {
    InferCommand { plugin_id: "gis".into(), artifact_kind: "s.gis.gismap".into(), inference_schema: "s.gis.gismap.inference".into(), document_generation: 0, retained_policy: semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 3, maximum_capacity_bytes: 129, maximum_release_bytes: 4096, maximum_depth: 2 }, revision: 0, cancellation_id: cancellation_id.into(), work_units: 1, maximum_elapsed_milliseconds: 120000, canonical_payload: Vec::new(), artifact_id: String::new(), artifact_document: None, cancel: InferenceCancel::default() }
}

#[test]
fn a_running_inference_stops_only_through_its_token_within_a_bound_and_never_occupies_the_shared_channel() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    channel.block_inference_until_cancelled();
    let lane = channel.clone();
    adapter.bind_inference_lane(Arc::new(move || ArtifactChannels::Mock(lane.clone())));
    let adapter = Arc::new(adapter);
    let (first, second) = (blocking_command("first"), blocking_command("second"));
    let (first_token, second_token) = (first.cancel.activation().cancel().clone(), second.cancel.activation().cancel().clone());
    let run = |command: InferCommand| {
        let adapter = Arc::clone(&adapter);
        std::thread::spawn(move || adapter.run_inference(0, command))
    };
    let (first_run, second_run) = (run(first), run(second));
    std::thread::sleep(Duration::from_millis(100));
    assert!(adapter.channel.try_lock().is_ok(), "a running inference must leave the shared channel free");
    second_token.cancel_now();
    let started = Instant::now();
    while !second_run.is_finished() {
        assert!(started.elapsed() < Duration::from_secs(1), "the second job must settle while the first still runs");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(second_run.join().unwrap().unwrap_err().code, GatewayErrorCode::Cancelled);
    assert!(!first_run.is_finished(), "the first job has no stop but its own token");
    first_token.cancel_now();
    let started = Instant::now();
    while !first_run.is_finished() {
        assert!(started.elapsed() < Duration::from_secs(1), "the cancelled run must stop within the bound");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(first_run.join().unwrap().unwrap_err().code, GatewayErrorCode::Cancelled);
}

//#endregion 💡️Inference

//#region 🔖️UnboundChannelAndResolvableApproval

// 🎫️ slice M4 (audit §6 P0.2 + P0.3). Two things that were silently wrong in the shipped binary:
// a gateway with no `--folder`/`--hub` ran the whole mutation protocol against a scripted mock with
// no signal to the caller, and a parked approval could never be decided by anyone.
fn unbound_harness() -> ActionAdapter {
    ActionAdapter::new(
        Box::new(ArtifactChannels::Unbound(UnboundArtifactChannel)),
        Arc::new(HandleTable::new()),
        Arc::new(IdempotencyStore::new()),
        Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())),
        AutoApprovePolicy::Never,
        ClientInfo { name: "test".into(), version: "0".into() },
    )
}

#[test]
fn an_unbound_gateway_answers_a_typed_retryable_error_instead_of_a_scripted_commit() {
    let adapter = unbound_harness();
    let catalog = single_capability_catalog(synthetic_capability("gateway.harmlessThing", &[], ApprovalMode::Never, false));
    let session = SessionHandle::new("sess_unbound");
    let principal = principal(&[]);

    let error = adapter.prepare(&catalog, &principal, &session, "gateway.harmlessThing", serde_json::json!({}), 0, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::PluginUnavailable);
    assert!(error.retryable, "an unbound workspace is a binding gap the caller can close, not a permanent failure");
    assert!(error.message.contains("--folder") && error.message.contains("--hub"), "the error names both bindings: {}", error.message);

    let invoked = adapter.invoke(&catalog, &principal, &session, InvokeRequest { capability_id: Some("gateway.harmlessThing".into()), ..Default::default() }, 0, 1).unwrap_err();
    assert_eq!(invoked.code, GatewayErrorCode::PluginUnavailable);
}

#[test]
fn the_unbound_channel_never_answers_a_frame_for_any_command() {
    let mut channel = UnboundArtifactChannel;
    for command in [AppCommand::ReadHistory, AppCommand::TransactionCommit { txn_id: "txn".into() }, AppCommand::TransactionUndo { group_id: "grp".into() }] {
        let fault = exchange_blocking(&mut channel, 0, vec![command]).expect_err("an unbound channel has nothing to answer with");
        assert_eq!(fault.code, WORKSPACE_UNBOUND_FAULT_CODE);
    }
}

#[test]
fn with_no_approval_coordinator_bound_the_error_says_nobody_could_be_asked() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = single_capability_catalog(synthetic_capability("gateway.destructiveThing", &[], ApprovalMode::Always, true));
    let session = SessionHandle::new("sess_nochannel");
    let principal = principal(&[]);
    let blocked = adapter.invoke(&catalog, &principal, &session, InvokeRequest { capability_id: Some("gateway.destructiveThing".into()), ..Default::default() }, 0, 1).unwrap_err();
    assert_eq!(blocked.code, GatewayErrorCode::ApprovalRequired);
    assert!(blocked.details["approvalHandle"].as_str().is_some());
    assert!(blocked.details["channels"].is_object(), "the caller is told which lanes were tried: {}", blocked.details);
}

#[test]
fn a_bound_coordinator_whose_human_says_yes_lets_the_invocation_commit_in_one_call() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    adapter.bind_approval_coordinator(Arc::new(ApprovalCoordinator::new(Some(accepting_elicitation_slot()), None)));
    let catalog = single_capability_catalog(synthetic_capability("gateway.destructiveThing", &[], ApprovalMode::Always, true));
    let session = SessionHandle::new("sess_yes");
    let principal = principal(&[]);
    let report = adapter
        .invoke(&catalog, &principal, &session, InvokeRequest { capability_id: Some("gateway.destructiveThing".into()), ..Default::default() }, 0, 1)
        .expect("a human yes resolves the gate inside the same invocation");
    assert_eq!(report.status, InvocationStatus::Succeeded);
}

#[test]
fn a_bound_coordinator_whose_human_says_no_denies_rather_than_asking_again() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    adapter.bind_approval_coordinator(Arc::new(ApprovalCoordinator::new(Some(declining_elicitation_slot()), None)));
    let catalog = single_capability_catalog(synthetic_capability("gateway.destructiveThing", &[], ApprovalMode::Always, true));
    let session = SessionHandle::new("sess_no");
    let principal = principal(&[]);
    let denied = adapter.invoke(&catalog, &principal, &session, InvokeRequest { capability_id: Some("gateway.destructiveThing".into()), ..Default::default() }, 0, 1).unwrap_err();
    assert_eq!(denied.code, GatewayErrorCode::PermissionDenied);
    assert_eq!(denied.details["channel"], "elicitation");
}

#[test]
fn auto_approve_all_needs_no_human_at_all() {
    let (adapter, _channel, _handles, _audit) = harness(AutoApprovePolicy::All);
    let catalog = single_capability_catalog(synthetic_capability("gateway.destructiveThing", &[], ApprovalMode::Always, true));
    let session = SessionHandle::new("sess_auto");
    let principal = principal(&[]);
    let report = adapter
        .invoke(&catalog, &principal, &session, InvokeRequest { capability_id: Some("gateway.destructiveThing".into()), ..Default::default() }, 0, 1)
        .expect("--auto-approve all is the launch-time human decision");
    assert_eq!(report.status, InvocationStatus::Succeeded);
}

fn elicitation_slot_answering(response_line: &str) -> ElicitationSlot {
    let features = Arc::new(ClientFeatures::default());
    features.record(Some(&serde_json::json!({ "elicitation": {} })));
    let lines = Arc::new(StdioLines::new(Box::new(std::io::Cursor::new(response_line.as_bytes().to_vec())), Box::new(Vec::new())));
    let slot: ElicitationSlot = Arc::new(std::sync::OnceLock::new());
    let _ = slot.set(Arc::new(ElicitationChannel::new(lines, features)));
    slot
}

fn accepting_elicitation_slot() -> ElicitationSlot {
    elicitation_slot_answering("{\"jsonrpc\":\"2.0\",\"id\":\"semio-elicit-1\",\"result\":{\"action\":\"accept\",\"content\":{\"approve\":true}}}\n")
}

fn declining_elicitation_slot() -> ElicitationSlot {
    elicitation_slot_answering("{\"jsonrpc\":\"2.0\",\"id\":\"semio-elicit-1\",\"result\":{\"action\":\"decline\"}}\n")
}

//#endregion 🔖️UnboundChannelAndResolvableApproval

/// 🕳️ Every tool path that can meet a missing component model keeps the typed `missingModel` details end to end: through the channel Fault where the call travels it, and merged with the path's own context where the tool adds one.
#[test]
fn missing_model_details_survive_every_path_to_the_tool_answer() {
    use semio_os_mcp_catalog::plugin_paths_and_descriptor::{missing_plugin_model_error, PluginRegistryEntry};
    use semio_os_mcp_port::channel_port::map_fault;
    use semio_os_mcp_routing::routing_and_shell_routed::routing_fault;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../📡️stdio/📦️component-models/🧪️tests/🔣️.json")).unwrap();
    let expected = &fixture["missing"][0];
    let entry = PluginRegistryEntry { plugin_id: expected["pluginId"].as_str().unwrap().into(), owner_root: "/owner".into(), crate_path: expected["cratePath"].as_str().unwrap().into(), activation_events: Vec::new() };
    for path in fixture["paths"].as_array().unwrap() {
        let mut error = missing_plugin_model_error(&entry);
        if path["viaFault"].as_bool().unwrap() { error = map_fault(&routing_fault(error)); }
        if !path["context"].is_null() { error = error.with_context(path["context"].clone()); }
        let payload = error.to_tool_error_payload();
        assert_eq!(payload["code"], "PLUGIN_UNAVAILABLE", "{}", path["name"]);
        assert_eq!(payload["retryable"], true, "{}", path["name"]);
        assert_eq!(payload["message"], expected["payload"]["message"], "{}", path["name"]);
        for key in ["cause", "missingModel", "summary"] {
            assert_eq!(payload["details"][key], expected["payload"]["details"][key], "{} {key}", path["name"]);
        }
        for (key, value) in path["context"].as_object().into_iter().flatten() {
            assert_eq!(&payload["details"][key], value, "{} {key}", path["name"]);
        }
    }
}

/// 🧩️ Context never replaces a typed cause: existing details keys win, absent ones are filled.
#[test]
fn error_context_merges_into_existing_details() {
    let error = GatewayError::new(GatewayErrorCode::Internal, "x").with_details(serde_json::json!({ "cause": "typed", "kind": "own" })).with_context(serde_json::json!({ "kind": "context", "jobId": "j" }));
    assert_eq!(error.details, serde_json::json!({ "cause": "typed", "kind": "own", "jobId": "j" }));
    assert_eq!(GatewayError::new(GatewayErrorCode::Internal, "x").with_context(serde_json::json!({ "jobId": "j" })).details, serde_json::json!({ "jobId": "j" }));
}

#[test]
fn a_directly_exposed_gateway_tool_is_refused_by_name_before_any_artifact_channel_is_touched() {
    let mut capability = synthetic_capability("capabilities.search", &[], ApprovalMode::Never, false);
    capability.owner = CapabilityOwner::Gateway;
    capability.exposure = ToolExposure::Direct { tool_name: "capabilities_search".to_string() };
    let catalog = single_capability_catalog(capability);
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let error = adapter.prepare(&catalog, &principal(&[]), &SessionHandle::new("s"), "capabilities.search", serde_json::json!({}), 0, 0).expect_err("a gateway tool is not an artifact action");
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
    assert!(!error.retryable);
    assert!(error.message.contains("`capabilities_search`"), "{}", error.message);
    assert_eq!(error.details["tool"], "capabilities_search");
    assert!(channel.frame_log().is_empty(), "no plugin or channel may be involved");
}

/// 🧱️ Law: a guest refusal is a typed `PluginUnavailable` fault whose message keeps the poll phase and cause and whose remedy is authored in en and de, never an unnamed internal error.
#[test]
fn guest_refusal_maps_to_a_typed_plugin_fault_with_an_en_and_de_remedy() {
    let message = "guest poll: Refused with None; poll stage=4, loan header=Some(184), execution fuel spent=Some(12)";
    let mapped = map_fault(&Fault { code: GUEST_REFUSED_FAULT_CODE.into(), message: message.into() });
    assert_eq!(mapped.code, GatewayErrorCode::PluginUnavailable);
    assert_eq!(mapped.message, message);
    assert_eq!(mapped.details["faultCode"], GUEST_REFUSED_FAULT_CODE);
    for (locale, remedy) in [("en", GUEST_REFUSED_REMEDY.0), ("de", GUEST_REFUSED_REMEDY.1)] {
        assert_eq!(mapped.details["remedy"][locale], remedy, "remedy.{locale}");
        assert!(!remedy.trim().is_empty(), "remedy.{locale} is non-empty");
    }
    assert_ne!(GUEST_REFUSED_REMEDY.0, GUEST_REFUSED_REMEDY.1, "de is a translation, not a copy");
}

fn plugin_capability(id: &str, plugin_id: &str, app_id: &str) -> CapabilityDefinition {
    let mut capability = synthetic_capability(id, &[], ApprovalMode::Never, false);
    capability.owner = CapabilityOwner::Plugin { plugin_id: plugin_id.into(), label: None, app_id: Some(app_id.into()), window_kind_id: None, mode_id: None };
    capability
}

/// 🪪️ Law: every request target resolving to one guest shares one session instance, so `artifact_instance` answers it unambiguously.
#[test]
fn request_targets_resolving_to_one_guest_share_one_session_instance() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/guest-identity.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
        let guests = row["guests"].as_array().unwrap();
        for guest in guests { channel.register_artifact(guest["artifact"].as_str().unwrap(), guest["plugin"].as_str().unwrap(), guest["app"].as_str().unwrap()); }
        let catalog = two_capability_catalog(synthetic_capability("framework.createAlternative", &[], ApprovalMode::Never, false), plugin_capability("note.addBlock", "note", "note"));
        let principal = principal(&[]);
        let instances: Vec<u32> = row["requests"].as_array().unwrap().iter().map(|request| {
            let target = semio_os_mcp_port::channel_port::ActionTarget { artifact_ref: Some(request["artifact"].as_str().unwrap().into()), ..Default::default() };
            adapter.target_instance(&catalog, &principal, request["capability"].as_str().unwrap(), &target).unwrap()
        }).collect();
        let distinct: std::collections::BTreeSet<u32> = instances.iter().copied().collect();
        assert_eq!(distinct.len() as u64, row["distinctInstances"].as_u64().unwrap(), "{}", row["id"]);
        for answer in row["answers"].as_array().unwrap() {
            let resolved = adapter.artifact_instance(answer["artifact"].as_str().unwrap(), "note", "note");
            match answer["instanceOfRequest"].as_u64() {
                Some(index) => assert_eq!(resolved.unwrap(), Some(instances[index as usize]), "{}", row["id"]),
                None => assert_eq!(resolved.unwrap(), None, "{}", row["id"]),
            }
        }
    }
}

#[test]
fn history_actions_keep_their_revision_and_never_enter_a_reversible_saga() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/framework-history.json")).unwrap();
    for row in rows {
        let (adapter, channel, _, _) = harness(AutoApprovePolicy::Never);
        let id = row["id"].as_str().unwrap();
        let session = SessionHandle::new(id);
        let principal = principal(&[]);
        let catalog = single_capability_catalog(synthetic_capability(id, &[], ApprovalMode::Never, false));
        let prepare = || adapter.prepare(&catalog, &principal, &session, id, row["input"].clone(), 0, 0).unwrap();
        let first = prepare();
        assert_eq!(first.preview["history"], row["action"]);
        assert!(adapter.transaction_begin(&session, &[first.prepared_handle.clone()], 1).is_err());
        let request = |handle| InvokeRequest { prepared_handle: Some(handle), ..Default::default() };
        let other = AgentPrincipal::from_scope_names("agent:other", "other", &[], None);
        assert_eq!(adapter.invoke(&catalog, &other, &session, request(first.prepared_handle.clone()), 0, 1).unwrap_err().code, GatewayErrorCode::PermissionDenied);
        channel.bump_generation(0);
        let mut stale = request(first.prepared_handle);
        stale.expected_revision = prepare().expected_revision;
        assert_eq!(adapter.invoke(&catalog, &principal, &session, stale, 0, 1).unwrap_err().code, GatewayErrorCode::RevisionConflict);
        let next = prepare();
        let report = adapter.invoke(&catalog, &principal, &session, request(next.prepared_handle), 0, 2).unwrap();
        assert_eq!(report.revision_before, next.expected_revision);
        assert_ne!(report.revision_before, report.revision_after);
        assert!(report.undo_token.is_none());
    }
}

#[test]
fn cancelled_prepare_reaches_the_inflight_scoped_exchange() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/prepare-inflight-cancellation.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let stage = row["stage"].as_str().unwrap().to_owned();
        let id = serde_json::json!(format!("prepare-inflight-{stage}"));
        let (adapter, channel, _, _) = harness(AutoApprovePolicy::Never);
        let catalog = single_capability_catalog(synthetic_capability("test.editor.cmd.inspect", &[], ApprovalMode::Never, false));
        let admissions = semio_os_mcp_wire::notify::RequestAdmissions::default();
        let admission = admissions.admit(&id).unwrap();
        let cancellation = id.clone();
        let owner = admissions.clone();
        let cancelled = std::sync::atomic::AtomicBool::new(false);
        channel.before_scoped_exchange(move |command| {
            if matches!((stage.as_str(), command), ("history", AppCommand::ReadHistory) | ("preview", AppCommand::PureCommand { .. })) && !cancelled.swap(true, std::sync::atomic::Ordering::Relaxed) {
                assert!(owner.cancel(&cancellation));
            }
        });
        {
            let _scope = semio_os_mcp_wire::notify::enter_admitted_request_scope(admission);
            let error = adapter.prepare(&catalog, &principal(&[]), &SessionHandle::new("inflight"), "test.editor.cmd.inspect", serde_json::json!({}), 0, 0).unwrap_err();
            assert_eq!(error.code, GatewayErrorCode::Cancelled);
            assert_eq!(channel.frame_log().len(), row["commands"].as_u64().unwrap() as usize);
        }
        assert!(adapter.prepare(&catalog, &principal(&[]), &SessionHandle::new("after"), "test.editor.cmd.inspect", serde_json::json!({}), 0, 0).is_ok());
    }
}

#[test]
fn cancelled_target_selection_does_not_consume_a_session_target() {
    let row: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/target-cancellation.json")).unwrap();
    let artifact = row["artifact"].as_str().unwrap();
    let capability = row["capability"].as_str().unwrap();
    let request_id = serde_json::json!("cancel-target-selection");
    let admissions = semio_os_mcp_wire::notify::RequestAdmissions::default();
    let admission = admissions.admit(&request_id).unwrap();
    let owner = admissions.clone();
    let cancellation = request_id.clone();
    let once = std::sync::atomic::AtomicBool::new(false);
    let (adapter, channel, _, _) = harness(AutoApprovePolicy::Never);
    channel.register_artifact(artifact, row["plugin"].as_str().unwrap(), row["app"].as_str().unwrap());
    channel.before_scoped_target(move || {
        if !once.swap(true, std::sync::atomic::Ordering::Relaxed) { assert!(owner.cancel(&cancellation)); }
    });
    let catalog = single_capability_catalog(synthetic_capability(capability, &[], ApprovalMode::Never, false));
    let target = semio_os_mcp_port::channel_port::ActionTarget { artifact_ref: Some(artifact.to_owned()), ..Default::default() };
    {
        let _scope = semio_os_mcp_wire::notify::enter_admitted_request_scope(admission);
        let error = adapter.target_instance(&catalog, &principal(&[]), capability, &target).unwrap_err();
        assert_eq!(error.code.wire_name(), row["cancelledCode"].as_str().unwrap());
    }
    let instance = adapter.target_instance(&catalog, &principal(&[]), capability, &target).unwrap();
    assert_eq!(u64::from(instance), row["firstInstance"].as_u64().unwrap());
}

#[test]
fn action_activation_progress_is_real_monotonic_and_request_scoped() {
    use semio_os_mcp_port::channel_port::ActivationPhase;
    use semio_os_mcp_wire::notify::{answer_active_call, enter_progress_scope, notification_slot, NotificationSink, ProgressBinding, RecordingSink};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/action-progress.json")).unwrap();
    let sink = Arc::new(RecordingSink::new());
    let slot = notification_slot();
    slot.set(sink.clone() as Arc<dyn NotificationSink>).ok().unwrap();
    let _progress = enter_progress_scope(Some(ProgressBinding::new(serde_json::json!("action-token"), slot)));
    let target = crate::actions::action_activation_scope(0.0, 0.2);
    let prepare = crate::actions::action_activation_scope(0.2, 0.8);
    for step in fixture["steps"].as_array().unwrap() {
        let phase = ActivationPhase::ALL.into_iter().find(|phase| phase.id() == step["phase"].as_str().unwrap()).unwrap();
        let scope = if step["scope"] == "target" { &target } else { &prepare };
        scope.advance(phase, step["fraction"].as_f64().unwrap()).unwrap();
    }
    let records = sink.taken();
    let expected = fixture["expected"].as_array().unwrap();
    assert_eq!(records.len(), expected.len());
    for (record, expected) in records.iter().zip(expected) {
        let params = record.params.as_ref().unwrap();
        assert_eq!(params["progressToken"], "action-token");
        assert_eq!(params["message"], expected["message"]);
        assert!((params["progress"].as_f64().unwrap() - expected["progress"].as_f64().unwrap()).abs() < 1e-9);
    }
    answer_active_call();
    prepare.advance(ActivationPhase::ReadingDocument, 1.0).unwrap();
    assert!(sink.taken().is_empty());
    {
        let _without_token = enter_progress_scope(None);
        let unobserved = crate::actions::action_activation_scope(0.0, 0.2);
        unobserved.advance(ActivationPhase::OpeningGuest, 0.5).unwrap();
        assert!(sink.taken().is_empty());
    }
}

/// 📄️ A replacing run is applied only with an approval of exactly its verb and arguments, headless and through a shell.
#[test]
fn a_document_replacement_waits_for_an_approval_of_exactly_that_run() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/replacement-approval.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let live = case["route"] == "liveShell";
        let shell = live || case["route"] == "shell";
        let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
        let catalog = single_capability_catalog(synthetic_capability("gateway.replace", &[], ApprovalMode::WhenDestructive, case["destructive"] == true));
        let session = SessionHandle::new("sess_replace");
        let principal = principal(&[]);
        if live {
            channel.force_live_replacing_preview(0);
        } else if shell {
            channel.force_shell_replacement(0);
        } else {
            channel.force_replacing_preview(0);
        }
        let request = |input: &serde_json::Value, approval_handle: Option<String>| InvokeRequest { capability_id: Some("gateway.replace".to_string()), input: Some(input.clone()), approval_handle, ..Default::default() };
        let approval = (!case["approved"].is_null()).then(|| {
            let refused = adapter.invoke(&catalog, &principal, &session, request(&case["approved"], None), 0, 1).unwrap_err();
            assert_eq!(refused.code, GatewayErrorCode::ApprovalRequired, "{name}");
            let handle = refused.details["approvalHandle"].as_str().unwrap().to_string();
            adapter.resolve_approval(&session, &handle, true, 2).unwrap()
        });
        let spent_approval = approval.clone();
        let outcome = match adapter.invoke(&catalog, &principal, &session, request(&case["input"], approval), 0, 3) {
            Ok(_) => "succeeded",
            Err(error) if error.code == GatewayErrorCode::ApprovalRequired => "approvalRequired",
            Err(error) => panic!("{name}: {error:?}"),
        };
        assert_eq!(outcome, case["outcome"].as_str().unwrap(), "{name}");
        let applied = channel.frame_log().iter().any(|(_, command)| if shell { matches!(command, AppCommand::ApproveReplacement { .. }) } else { matches!(command, AppCommand::ReplaceDocument { .. }) });
        assert_eq!(applied, case["applied"].as_bool().unwrap(), "{name}");
        if applied {
            let spent = adapter.invoke(&catalog, &principal, &session, request(&case["input"], spent_approval), 0, 4).unwrap_err();
            assert_eq!(spent.code, GatewayErrorCode::ApprovalRequired, "{name}: one approval runs once");
        }
    }
}

/// 🌐️ A hub-shared document's replacement is refused with a typed reason and a remedy in both languages.
#[test]
fn a_hub_replacement_refusal_is_typed_and_carries_its_remedy() {
    use semio_os_mcp_port::channel_port::{HUB_REPLACEMENT_FAULT_CODE, HUB_REPLACEMENT_REMEDY, map_fault};
    let refused = map_fault(&Fault { code: HUB_REPLACEMENT_FAULT_CODE.to_string(), message: HUB_REPLACEMENT_REMEDY.0.to_string() });
    assert_eq!(refused.code, GatewayErrorCode::PreconditionFailed);
    assert_eq!(refused.details["faultCode"], HUB_REPLACEMENT_FAULT_CODE);
    assert_eq!(refused.details["remedy"]["en"], HUB_REPLACEMENT_REMEDY.0);
    assert_eq!(refused.details["remedy"]["de"], HUB_REPLACEMENT_REMEDY.1);
}

/// 🧵️ Keeps the polls a gateway publishes, so a test can read a job at chosen times.
#[derive(Default)]
struct KeptFollowUps(Mutex<Vec<crate::actions::FollowUpPoll>>);

impl crate::actions::FollowUpJobs for KeptFollowUps {
    fn begin(&self, poll: crate::actions::FollowUpPoll) -> String {
        let mut polls = self.0.lock().unwrap();
        polls.push(poll);
        format!("job_{}", polls.len())
    }
}

#[test]
fn an_open_run_is_a_job_that_ends_with_what_happened() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/follow-up.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
        let adapter = Arc::new(adapter);
        let jobs = Arc::new(KeptFollowUps::default());
        adapter.bind_follow_up_jobs(jobs.clone());
        let catalog = single_capability_catalog(synthetic_capability("gateway.replace", &[], ApprovalMode::Never, false));
        let session = SessionHandle::new("sess_follow_up");
        let states = case["states"].as_array().unwrap().iter().map(|state| state.as_str().unwrap()).collect::<Vec<_>>();
        channel.force_follow_up(0, &states);
        let request = InvokeRequest { capability_id: Some("gateway.replace".to_string()), input: Some(serde_json::json!({ "exampleId": "a" })), ..Default::default() };
        let report = adapter.invoke(&catalog, &principal(&[]), &session, request, 0, 1).unwrap();
        assert_eq!(report.job_id.as_deref(), Some("job_1"), "{name}");
        let polls = jobs.0.lock().unwrap();
        for (now_ms, expected) in case["polls"].as_array().unwrap().iter().zip(case["outcomes"].as_array().unwrap()) {
            let outcome = polls[0](now_ms.as_u64().unwrap());
            assert_eq!(outcome.as_ref().map(|outcome| &outcome["outcome"]).unwrap_or(&serde_json::Value::Null), expected, "{name} at {now_ms}");
            if expected == "approval-required" {
                assert!(outcome.unwrap()["approvalHandle"].as_str().is_some_and(|handle| handle.starts_with("appr_")), "{name}");
            }
        }
    }
}

/// 🪪️ A view with utilities and trace cursors is cloned, replaced, refused and run deferred without dropping a live map root.
#[test]
fn a_view_with_utilities_survives_cloning_replacement_refusal_and_deferred_runs() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/owned-view.json")).unwrap();
    let view = || serde_json::from_value::<OwnedViewModel>(fixture["view"].clone()).unwrap();
    let encoded = serde_json::to_value(view().clone()).unwrap();
    for key in ["activeUtilityByWindowId", "toolRunTraceCursorByWindowId"] {
        assert_eq!(encoded[key], fixture["view"][key], "{key}");
    }
    assert_eq!(<OwnedViewModel as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(&view())).unwrap(), view());
    assert!(serde_json::from_value::<OwnedViewModel>(fixture["refused"].clone()).is_err());

    let (adapter, channel, _, _) = harness(AutoApprovePolicy::Never);
    adapter.store_view_session(0, view());
    adapter.store_view_session(0, view());
    assert_eq!(adapter.view_session(0), Some(view()));

    let id = "gateway.member";
    let mut capability = synthetic_capability(id, &[], ApprovalMode::Never, false);
    capability.execution.preview = semio_framework::manifest::PreviewMode::None;
    let catalog = single_capability_catalog(capability);
    let session = SessionHandle::new("sess_owned_view");
    let principal = principal(&[]);
    channel.force_view_only(0);
    let prepare = || adapter.prepare_in_context(&catalog, &principal, &session, id, serde_json::json!({}), 0, Some(view()), 0).unwrap().prepared_handle;
    let request = |handle: String, context: Option<OwnedViewModel>| InvokeRequest { prepared_handle: Some(handle), context, ..Default::default() };
    assert_eq!(adapter.invoke(&catalog, &principal, &session, request(prepare(), Some(view())), 0, 1).unwrap_err().code, GatewayErrorCode::InputInvalid);
    assert_eq!(adapter.invoke(&catalog, &principal, &session, request(prepare(), None), 0, 1).unwrap().status, InvocationStatus::Succeeded);
    channel.force_view_run_fails(0);
    assert!(adapter.invoke(&catalog, &principal, &session, request(prepare(), None), 0, 1).is_err());
}

/// 📋️ The notice log answers what its corpus names and keeps only the newest entries of one artifact.
#[test]
fn committed_notices_are_kept_per_artifact_as_the_corpus_says() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/notice-log.json")).expect("corpus");
    let mut log = crate::actions::NoticeLog::default();
    for run in corpus["runs"].as_array().expect("runs") {
        let warnings: Vec<String> = serde_json::from_value(run["warnings"].clone()).expect("warnings");
        log.record(run["artifactId"].as_str().expect("artifact"), run["capabilityId"].as_str().expect("capability"), &warnings, run["atMs"].as_u64().expect("time"));
    }
    for (artifact_id, expected) in corpus["artifacts"].as_object().expect("artifacts") {
        assert_eq!(serde_json::json!(log.of(artifact_id)), *expected, "{artifact_id}");
    }
    for index in 0..crate::actions::NOTICES_PER_ARTIFACT + 3 {
        log.record("full", "note.place", &[format!("notice: {index}")], 0);
    }
    let kept = log.of("full");
    assert_eq!((kept.len(), kept[0]["text"].as_str()), (crate::actions::NOTICES_PER_ARTIFACT, Some("3")));
}

//#region 🔖️RetrySafety

/// 🔁️ A repeated undo or redo of one token is refused instead of run twice.
#[test]
fn a_repeated_undo_or_redo_runs_once() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = real_fixture_catalog();
    let session = SessionHandle::new("sess_1");
    let principal = principal(&["artifact.write"]);
    let prepared = adapter.prepare(&catalog, &principal, &session, "cad.editor.cmd.translateSelection", serde_json::json!({"dx": 1.0, "dy": 0.0, "dz": 0.0, "objectIds": ["a"]}), 0, 0).unwrap();
    let report = adapter.invoke(&catalog, &principal, &session, InvokeRequest { prepared_handle: Some(prepared.prepared_handle), ..Default::default() }, 0, 1).unwrap();
    let token = report.undo_token.expect("undo token");
    let undos = || channel.frame_log().iter().filter(|(_, command)| matches!(command, AppCommand::TransactionUndo { .. })).count();

    assert_eq!(adapter.history_redo(&session, &token, 2).unwrap_err().details["reason"], "notUndone");
    adapter.history_undo(&session, &token, 3).unwrap();
    assert_eq!(adapter.history_undo(&session, &token, 4).unwrap_err().details["reason"], "alreadyUndone");
    assert_eq!(undos(), 1);
}

/// 🪢️ A saga commits once, and only while every member's previewed head is still the head.
#[test]
fn a_saga_commits_once_and_only_against_the_previewed_head() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = two_capability_catalog(synthetic_capability("gateway.memberA", &[], ApprovalMode::Never, false), synthetic_capability("gateway.memberB", &[], ApprovalMode::Never, false));
    let session = SessionHandle::new("sess_saga_once");
    let principal = principal(&[]);
    let prepare = |capability: &str| adapter.prepare(&catalog, &principal, &session, capability, serde_json::json!({}), 0, 0).unwrap().prepared_handle;
    let commits = || channel.frame_log().iter().filter(|(_, command)| matches!(command, AppCommand::TransactionCommit { .. })).count();

    let saga = adapter.transaction_begin(&session, &[prepare("gateway.memberA")], 1).unwrap();
    adapter.transaction_commit(&principal, &session, &saga, 2).unwrap();
    assert!(adapter.transaction_commit(&principal, &session, &saga, 3).is_err());
    assert_eq!(commits(), 1);

    let stale = adapter.transaction_begin(&session, &[prepare("gateway.memberA")], 4).unwrap();
    adapter.invoke(&catalog, &principal, &session, InvokeRequest { capability_id: Some("gateway.memberB".into()), input: Some(serde_json::json!({})), ..Default::default() }, 0, 5).unwrap();
    assert_eq!(adapter.transaction_commit(&principal, &session, &stale, 6).unwrap_err().code, GatewayErrorCode::RevisionConflict);
    assert_eq!(commits(), 2);
}

/// 🧩️ Members on one artifact commit in the one transaction its guest can hold, and undo together.
#[test]
fn saga_members_on_one_artifact_commit_in_one_transaction() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = two_capability_catalog(synthetic_capability("gateway.memberA", &[], ApprovalMode::Never, false), synthetic_capability("gateway.memberB", &[], ApprovalMode::Never, false));
    let session = SessionHandle::new("sess_saga_one_artifact");
    let principal = principal(&[]);
    let prepared: Vec<String> = ["gateway.memberA", "gateway.memberB"].into_iter().map(|capability| adapter.prepare(&catalog, &principal, &session, capability, serde_json::json!({}), 0, 0).unwrap().prepared_handle).collect();
    let saga = adapter.transaction_begin(&session, &prepared, 1).unwrap();
    let report = adapter.transaction_commit(&principal, &session, &saga, 2).unwrap();
    assert_eq!(report.members.len(), 2);
    assert_eq!(report.members[0].edit_id, report.members[1].edit_id);
    let log = channel.frame_log();
    let prepares: Vec<usize> = log.iter().filter_map(|(_, command)| match command { AppCommand::TransactionPrepare { ops, .. } => Some(ops.document.len()), _ => None }).collect();
    assert_eq!(prepares, vec![2]);
    assert_eq!(adapter.history_undo(&session, &report.undo_token, 3).unwrap().members, 1);
}

/// 🔑️ A key never answers another request with an earlier success, and a failure it did not settle runs again.
#[test]
fn an_idempotency_key_is_bound_to_its_arguments() {
    let (adapter, channel, _handles, _audit) = harness(AutoApprovePolicy::Never);
    let catalog = single_capability_catalog(synthetic_capability("gateway.memberA", &[], ApprovalMode::Never, false));
    let session = SessionHandle::new("sess_key");
    let principal = principal(&[]);
    let invoke = |value: u64| adapter.invoke(&catalog, &principal, &session, InvokeRequest { capability_id: Some("gateway.memberA".into()), input: Some(serde_json::json!({ "value": value })), idempotency_key: Some("k".into()), ..Default::default() }, 0, value);
    channel.force_commit_fault(0, Fault { code: "transaction.generation-mismatch".into(), message: "the head moved".into() });
    assert_eq!(invoke(1).unwrap_err().code, GatewayErrorCode::RevisionConflict);
    assert!(!invoke(1).unwrap().replayed, "a conflict is not retained");
    assert!(invoke(1).unwrap().replayed);
    assert_eq!(invoke(2).unwrap_err().details["reason"], "idempotencyKeyReused");
}

//#endregion 🔖️RetrySafety

/// 🩹️ Every refusal that protects a saved history or reports an unrunnable job tells the agent what to do next, in both languages.
#[test]
fn history_protecting_refusals_carry_a_remedy() {
    for code in [DOCUMENT_REOPEN_FAULT_CODE, HISTORY_SHORTENED_FAULT_CODE, INSTANCE_LOST_FAULT_CODE, JOB_UNRUNNABLE_FAULT_CODE, DOCUMENT_NOT_LOADABLE_FAULT_CODE] {
        let mapped = map_fault(&Fault { code: code.to_string(), message: "x".into() });
        assert_ne!(mapped.code, GatewayErrorCode::Internal, "{code}");
        let details = mapped.details;
        assert_eq!(details["faultCode"], code);
        for language in ["en", "de"] {
            assert!(details["remedy"][language].as_str().is_some_and(|remedy| !remedy.is_empty()), "{code} {language}");
        }
    }
}

/// 🤝️ A model of another app channel is named as too old or too new with both versions, however the refusal travelled.
#[test]
fn an_app_channel_mismatch_is_a_typed_error_with_both_versions() {
    for (guest, host, word) in [(25, 26, "too old"), (27, 26, "too new")] {
        for code in ["plugin.channel-mismatch", GUEST_REFUSED_FAULT_CODE, "some.unrecognised.code"] {
            let mapped = map_fault(&Fault { code: code.to_string(), message: format!("guest poll: Refused(\"the guest speaks app channel {guest}, the host app channel {host}\")") });
            assert_eq!((mapped.code, mapped.retryable), (GatewayErrorCode::PluginUnavailable, false), "{code}");
            assert!(mapped.message.contains(word), "{}", mapped.message);
            assert_eq!((mapped.details["guestChannelVersion"].clone(), mapped.details["hostChannelVersion"].clone()), (guest.into(), host.into()));
            assert_ne!(mapped.details["summary"]["en"], mapped.details["summary"]["de"]);
            assert_ne!(mapped.details["remedy"]["en"], mapped.details["remedy"]["de"]);
        }
    }
}

/// ⏳️ One call has one instant for its document loads: a retry or reseed inside the same call never gets a fresh budget.
#[test]
fn the_loads_of_one_call_share_one_deadline() {
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let first = Instant::now() + Duration::from_secs(300);
    assert_eq!(scope.load_deadline(first), first);
    assert_eq!(scope.load_deadline(first + Duration::from_secs(300)), first);
    let caller = Instant::now() + Duration::from_secs(5);
    assert_eq!(semio_os_mcp_port::channel_port::ActivationScope::detached().with_deadline(caller).load_deadline(first), caller);
}

/// 🚦️ A command that finds the channel's one slot taken is told the gateway is busy and may call again, not that its budget is spent.
#[test]
fn a_taken_command_slot_is_a_typed_busy_answer() {
    let mapped = map_fault(&Fault { code: "budget.exceeded".into(), message: "fixed pending command authority is saturated or collided".into() });
    assert_eq!((mapped.code, mapped.retryable), (GatewayErrorCode::PreconditionFailed, true));
    assert_eq!(mapped.details["faultCode"], "gateway.busy");
    assert_ne!(mapped.details["remedy"]["en"], mapped.details["remedy"]["de"]);
}


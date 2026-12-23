//! 🎬️ The mutation protocol — packet `P6-actions-policy`, `📋️master.md` §3.3, exact frame sequence [Design notes](README.md#source-notes-1).

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use semio_os_mcp_catalog::catalog::{CapabilityDefinition, Catalog};
use semio_os_mcp_consent::approval_coordinator::{ApprovalCoordinator, ApprovalRequest, ApprovalResolution};
use semio_os_mcp_foundation::audit::{AgentAuditEvent, AuditDecision, AuditSink, AuditSinks, ClientInfo, SENSITIVE_KEYS, hash_input, redact_input};
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::handles::{Attachment, HandleKind, HandleTable, IdempotencyStore, SessionHandle, mint_id, request_fingerprint};
use semio_os_mcp_foundation::reports::{InvocationReport, InvocationStatus, PreparedActionReport, RevisionStamp};
use semio_os_mcp_inference_hub::hub_wire::is_hub_inference_route;
use semio_os_mcp_port::channel_port::{NOTICE_WARNING_PREFIX, VIEW_SESSION_WARNING, OwnedViewModel, ViewReply, ViewRequest, exchange_blocking, exchange_scoped_blocking, FrameworkHistoryAction, ActivationPhase, ActivationScope, AppCommand, AppFrame, ArtifactChannel, DeferredAction, ExecutionClass, HistoryUndoPort, HubInferenceApprovalUndoMemberV1, InferCommand, InferenceOutcome, InvokeRequest, MutationOrigin, NO_CHANGE_WARNING, PreparedActionRecord, PreparedOps, PreviewMode, DocumentReplacement, SagaMember, SagaMemberResult, SagaRecord, SagaReport, SagaViewRun, UndoMember, UndoRecord, UndoRedoReport, declared_effective_input, map_fault, LIVE_REPLACEMENT_WARNING, omitted_revision_arguments, revision_guard_required, unacknowledged_relay_error};
use semio_os_mcp_port::policy::{AgentPrincipal, ApprovalGate, AutoApprovePolicy, PolicyEngine, replacing_capability};
use semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels;
use semio_os_mcp_schema::schema::{compile_validator, untrusted_capability_output, validate};
use semio_os_mcp_wire::notify::{active_request_cancel_requested, publish_call_progress};

#[path = "💡️inference-reply.rs"]
mod inference_reply;

//#region 🔖️ActionAdapter

/// 🗳️ What one parked approval settled to inside `invoke_uncached` — the adapter's own narrow view
/// of [`ApprovalResolution`], flattened so the caller's error/audit branch stays one match.
enum SettledApproval {
    Approved,
    Denied { channel: &'static str, note: Option<String> },
    Unreachable { details: serde_json::Value },
    Cancelled,
}

struct AuditContext<'a> {
    pub invocation_id: &'a str,
    pub principal: &'a AgentPrincipal,
    pub session: &'a SessionHandle,
    pub capability_id: &'a str,
    raw_input: &'a serde_json::Value,
}

/// 🧭️ A gateway-owned capability has no artifact channel behind it: preparing it would route its baseline read to
/// whichever plugin happens to be first. A directly exposed one (`ui.dialog.open` is the tool `ui_dialog_open`, run through the
/// shell bridge) is refused naming the tool to call; a catalog-only one names that no action path exists for it. Neither involves a plugin.
fn require_artifact_routable(capability: &CapabilityDefinition) -> Result<(), GatewayError> {
    use semio_os_mcp_catalog::catalog::{CapabilityOwner, ToolExposure};
    if !matches!(capability.owner, CapabilityOwner::Gateway) {
        return Ok(());
    }
    let id = capability.id.as_str();
    Err(match &capability.exposure {
        ToolExposure::Direct { tool_name } => GatewayError::new(GatewayErrorCode::InputInvalid, format!("`{id}` is a gateway tool, not an artifact action — call `{tool_name}` directly instead of action_prepare/action_invoke")).with_details(serde_json::json!({
            "capabilityId": id,
            "tool": tool_name,
            "remedy": {
                "en": "Call the named gateway tool directly; action_prepare and action_invoke only run plugin-owned artifact actions.",
                "de": "Das genannte Gateway-Werkzeug direkt aufrufen; action_prepare und action_invoke führen nur Artefakt-Aktionen von Plugins aus.",
            },
        })),
        _ => GatewayError::new(GatewayErrorCode::InputInvalid, format!("`{id}` is a gateway capability with no artifact behind it — action_prepare and action_invoke only run plugin-owned artifact actions")).with_details(serde_json::json!({
            "capabilityId": id,
            "remedy": {
                "en": "Use a plugin-owned capability, or the gateway's ui_focus, ui_reveal and ui_dialog_open tools to drive the shell.",
                "de": "Eine Plugin-Fähigkeit verwenden oder die Gateway-Werkzeuge ui_focus, ui_reveal und ui_dialog_open zur Steuerung der Shell nutzen.",
            },
        })),
    })
}

/// 🔭️ Reads how an open run stands at `now_ms`; `None` keeps what was last read.
pub type FollowUpPoll = Box<dyn Fn(u64) -> Option<serde_json::Value> + Send + Sync>;

/// 🧵️ The job table a gateway publishes open runs in.
pub trait FollowUpJobs: Send + Sync {
    fn begin(&self, poll: FollowUpPoll) -> String;
}

/// 🧾️ What asking about one open run needs.
struct FollowUp {
    instance: u32,
    txn_id: String,
    capability: CapabilityDefinition,
    summary: serde_json::Value,
    principal: AgentPrincipal,
    session: SessionHandle,
    expires_at_ms: u64,
}

/// 🚦️ Where one open run stands.
enum FollowUpPhase {
    Open,
    Held { handle: String, expires_at_ms: u64 },
    Settled,
}

/// 📄️ What a human is asked for before a document is replaced, and the handle the caller presented.
struct ReplacementApproval {
    summary: serde_json::Value,
    handle: Option<String>,
}

/// 🎬️ The mutation protocol's home — `📋️master.md` §3.3's Observe→Prepare→Preview→Approve→
/// Commit→Verify→Undo/Redo lifecycle, over an [`ArtifactChannel`]. One adapter is shared (behind
/// `Arc`) across every tool call in a process, matching P1b's own "one shared `McpServer`" model
/// (`📓️terra-P1b-report.md` §7.2) — nothing here is per-connection-session-aware yet either.
pub struct ActionAdapter {
    /// 🪟️ The headless view session of each guest instance.
    views: Mutex<std::collections::HashMap<u32, OwnedViewModel>>,
    pub channel: Mutex<Box<ArtifactChannels>>,
    inference_lane: Mutex<Option<InferenceLaneOpener>>,
    pub handles: Arc<HandleTable>,
    pub idempotency: Arc<IdempotencyStore>,
    pub audit: Arc<AuditSinks>,
    pub policy: PolicyEngine,
    pub client: ClientInfo,
    invocation_counter: AtomicU64,
    targets: Mutex<std::collections::BTreeMap<String, (u32, semio_os_mcp_port::channel_port::ActionTarget)>>,
    history_undo_port: Mutex<Option<Arc<dyn HistoryUndoPort>>>,
    approvals: Mutex<Option<Arc<ApprovalCoordinator>>>,
    follow_ups: Mutex<Option<(std::sync::Weak<ActionAdapter>, Arc<dyn FollowUpJobs>)>>,
    used_replacement_approvals: Mutex<std::collections::VecDeque<String>>,
    notices: Mutex<NoticeLog>,
    inference_runs: Arc<std::sync::atomic::AtomicUsize>,
}

/// 🚥️ The guest inference runs one gateway executes at once; each holds a large-stack thread and a guest instance.
pub const INFERENCE_CONCURRENT_RUNS: usize = 4;

/// 🎟️ One admitted guest inference run; dropping it frees its place.
pub struct InferencePermit(Arc<std::sync::atomic::AtomicUsize>);

impl Drop for InferencePermit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// 🗳️ How many spent replacement approvals are remembered, oldest first out.
pub const USED_REPLACEMENT_APPROVALS: usize = 1024;

/// 📣️ Notices kept per artifact.
pub const NOTICES_PER_ARTIFACT: usize = 32;

/// 🗃️ Artifacts whose notices are kept, oldest first out.
pub const NOTICE_ARTIFACTS: usize = 256;

/// 📋️ What the editors told their human about the runs that committed, per artifact.
#[derive(Default)]
pub struct NoticeLog(std::collections::VecDeque<(String, std::collections::VecDeque<serde_json::Value>)>);

impl NoticeLog {
    /// 📥️ Keeps every `notice:` warning of one committed run; the gateway's own replacement preview notice is not one.
    pub fn record(&mut self, artifact_id: &str, capability_id: &str, warnings: &[String], now_ms: u64) {
        let rows: Vec<serde_json::Value> = warnings
            .iter()
            .filter(|warning| warning.as_str() != LIVE_REPLACEMENT_WARNING)
            .filter_map(|warning| warning.strip_prefix(NOTICE_WARNING_PREFIX))
            .map(|text| serde_json::json!({ "capabilityId": capability_id, "text": text, "atMs": now_ms }))
            .collect();
        if rows.is_empty() {
            return;
        }
        let at = self.0.iter().position(|(known, _)| known == artifact_id);
        let mut kept = at.and_then(|at| self.0.remove(at)).map(|(_, kept)| kept).unwrap_or_default();
        kept.extend(rows);
        kept.drain(..kept.len().saturating_sub(NOTICES_PER_ARTIFACT));
        if self.0.len() == NOTICE_ARTIFACTS {
            self.0.pop_front();
        }
        self.0.push_back((artifact_id.to_string(), kept));
    }

    /// 📤️ The notices of one artifact, oldest first.
    pub fn of(&self, artifact_id: &str) -> Vec<serde_json::Value> {
        self.0.iter().find(|(known, _)| known == artifact_id).map(|(_, kept)| kept.iter().cloned().collect()).unwrap_or_default()
    }
}

/// 🛤️ Opens one fresh artifact channel for exactly one inference run, so a long guest run never occupies the shared channel the mutation protocol uses.
pub type InferenceLaneOpener = Arc<dyn Fn() -> ArtifactChannels + Send + Sync>;

pub(crate) fn action_activation_scope(start: f64, span: f64) -> ActivationScope {
    let last = Arc::new(Mutex::new(-1.0_f64));
    let mut scope = ActivationScope::detached().with_cancel_check(active_request_cancel_requested);
    scope.report = Box::new(move |phase, fraction| {
        if !fraction.is_finite() { return; }
        let progress = start + span * phase.at(fraction);
        let mut previous = last.lock().expect("action progress lock poisoned");
        if progress > *previous && publish_call_progress(progress, phase.id()) { *previous = progress; }
    });
    scope
}

pub(crate) const INSTANCE_BUSY_MAX_ATTEMPTS: u32 = 3;

impl ActionAdapter {
    pub fn new(channel: Box<ArtifactChannels>, handles: Arc<HandleTable>, idempotency: Arc<IdempotencyStore>, audit: Arc<AuditSinks>, auto_approve: AutoApprovePolicy, client: ClientInfo) -> Self {
        let policy = PolicyEngine::new(handles.clone(), auto_approve);
        Self { views: Mutex::default(), channel: Mutex::new(channel), inference_lane: Mutex::new(None), handles, idempotency, audit, policy, client, invocation_counter: AtomicU64::new(0), targets: Mutex::new(std::collections::BTreeMap::new()), history_undo_port: Mutex::new(None), approvals: Mutex::new(None), follow_ups: Mutex::new(None), used_replacement_approvals: Mutex::default(), notices: Mutex::default(), inference_runs: Arc::default() }
    }

    //#region 🧵️FollowUps
    /// 🧵️ Publishes runs whose reply is not their whole answer as jobs of `jobs`.
    pub fn bind_follow_up_jobs(self: &Arc<Self>, jobs: Arc<dyn FollowUpJobs>) {
        *self.follow_ups.lock().expect("follow-up lock poisoned") = Some((Arc::downgrade(self), jobs));
    }

    fn begin_follow_up(&self, follow_up: FollowUp) -> Option<String> {
        let (adapter, jobs) = self.follow_ups.lock().expect("follow-up lock poisoned").clone()?;
        let phase = Mutex::new(FollowUpPhase::Open);
        Some(jobs.begin(Box::new(move |now_ms| {
            let adapter = adapter.upgrade()?;
            let mut phase = phase.lock().expect("follow-up phase lock poisoned");
            adapter.follow_up_outcome(&follow_up, &mut phase, now_ms)
        })))
    }

    /// 🔭️ The next outcome of one open run, `None` while there is nothing new to say.
    fn follow_up_outcome(&self, follow_up: &FollowUp, phase: &mut FollowUpPhase, now_ms: u64) -> Option<serde_json::Value> {
        let capability_id = follow_up.capability.id.to_string();
        let outcome = |name: &str| serde_json::json!({ "outcome": name, "capabilityId": capability_id });
        match phase {
            FollowUpPhase::Settled => None,
            FollowUpPhase::Held { handle, expires_at_ms } => {
                if now_ms < *expires_at_ms || self.used_replacement_approvals.lock().expect("used approval lock poisoned").contains(handle) {
                    return None;
                }
                *phase = FollowUpPhase::Settled;
                Some(serde_json::json!({ "outcome": "refused", "capabilityId": capability_id, "reason": "approval-expired" }))
            }
            FollowUpPhase::Open => {
                let query = serde_json::json!({ "followUp": follow_up.txn_id });
                let state = match self.exchange_one(follow_up.instance, AppCommand::ReadDecodedState { query }) {
                    Ok(AppFrame::State(state)) => state["state"].as_str().unwrap_or("running").to_string(),
                    _ => "running".to_string(),
                };
                match state.as_str() {
                    "held" => {
                        let ApprovalGate::Required { approval_handle } = self.policy.gate_approval(&follow_up.principal, &replacing_capability(&follow_up.capability), follow_up.summary.clone(), None, &follow_up.session, now_ms) else {
                            *phase = FollowUpPhase::Settled;
                            return Some(outcome("approval-required"));
                        };
                        let expires_at_ms = now_ms.saturating_add(HandleKind::Approval.default_ttl_ms());
                        *phase = FollowUpPhase::Held { handle: approval_handle.clone(), expires_at_ms };
                        Some(serde_json::json!({ "outcome": "approval-required", "capabilityId": capability_id, "approvalHandle": approval_handle, "expiresAtMs": expires_at_ms }))
                    }
                    "applied" | "refused" => {
                        *phase = FollowUpPhase::Settled;
                        Some(outcome(&state))
                    }
                    _ if now_ms >= follow_up.expires_at_ms => {
                        *phase = FollowUpPhase::Settled;
                        Some(serde_json::json!({ "outcome": "refused", "capabilityId": capability_id, "reason": "no-answer" }))
                    }
                    _ => None,
                }
            }
        }
    }
    //#endregion 🧵️FollowUps

    //#region 💡️Inference
    /// 🚥️ Admits one more guest inference run, or refuses while [`INFERENCE_CONCURRENT_RUNS`] are running.
    pub fn admit_inference_run(&self) -> Result<InferencePermit, GatewayError> {
        self.inference_runs.fetch_update(Ordering::AcqRel, Ordering::Acquire, |running| (running < INFERENCE_CONCURRENT_RUNS).then_some(running + 1)).map_err(|_| {
            GatewayError::new(GatewayErrorCode::BudgetExceeded, format!("{INFERENCE_CONCURRENT_RUNS} inference runs are already running")).with_details(serde_json::json!({
                "reason": "inferenceConcurrency",
                "limit": INFERENCE_CONCURRENT_RUNS,
                "remedy": {
                    "en": "Read a running job with job_get until it ends, or stop it with job_cancel, then run again.",
                    "de": "Eine laufende Berechnung mit job_get bis zum Ende lesen oder mit job_cancel beenden, dann erneut starten.",
                },
            })).retryable()
        })?;
        Ok(InferencePermit(Arc::clone(&self.inference_runs)))
    }

    /// ⚖️ The one shared decision layer this adapter already owns — handed out (never copied) so a
    /// facet outside the mutation protocol enforces the SAME granted-scope set against the SAME
    /// `HandleTable`, rather than standing up a second, disjoint policy engine of its own.
    pub fn policy(&self) -> &PolicyEngine {
        &self.policy
    }

    /// 🎫️ The one shared handle table, for a facet that mints or resolves session-owned handles.
    pub fn handles(&self) -> &Arc<HandleTable> {
        &self.handles
    }

    /// 💡️ Runs one plugin-declared inference over the SAME [`ArtifactChannel`] every mutation [Design notes](README.md#source-notes-89).
    pub fn run_inference(&self, instance: u32, command: InferCommand) -> Result<InferenceOutcome, GatewayError> {
        let requested_schema = command.inference_schema.clone();
        let lane = self.inference_lane.lock().expect("inference lane lock poisoned").clone();
        let frames = match lane {
            Some(open) => exchange_blocking(&mut open(), instance, vec![AppCommand::Infer(command)]),
            None => {
                let mut channel = self.channel.lock().expect("artifact channel lock poisoned");
                exchange_blocking(&mut **channel, instance, vec![AppCommand::Infer(command)])
            }
        }
        .map_err(|fault| map_fault(&fault))?;
        inference_reply::accept_inference_reply(&requested_schema, frames.into_iter().next())
    }

    /// 🛤️ Routes every later inference through its own channel from `open`, leaving the shared channel free for other jobs and actions.
    pub fn bind_inference_lane(&self, open: InferenceLaneOpener) {
        *self.inference_lane.lock().expect("inference lane lock poisoned") = Some(open);
    }

    /// 🔌 Binds the sole workspace-owned remote history implementation before serving tools.
    pub fn bind_history_undo_port(&self, port: Arc<dyn HistoryUndoPort>) {
        *self.history_undo_port.lock().expect("history undo port lock poisoned") = Some(port);
    }

    /// 🔌️ Activates the session `instance` addresses under `scope` — see [`ArtifactChannel::activate`].
    pub fn activate_session(&self, instance: u32, scope: &ActivationScope) -> Result<(), GatewayError> {
        self.channel.lock().expect("artifact channel lock poisoned").activate(instance, scope).map_err(|fault| map_fault(&fault))
    }

    /// 📖️ The LIVE document of the guest session `instance` addresses, straight off this adapter's [Design notes](README.md#source-notes-118).
    pub fn read_session_artifact(&self, instance: u32) -> Result<(Vec<u8>, Vec<u8>), GatewayError> {
        match self.exchange_one(instance, AppCommand::ReadArtifact)? {
            AppFrame::Artifact { pack, spr } => Ok((pack, spr)),
            other => Err(GatewayError::new(GatewayErrorCode::Internal, format!("instance {instance} answered ReadArtifact with {other:?}"))),
        }
    }

    /// 🪆️ The owned members of the composed document the guest session `instance` addresses holds, as inference dependencies.
    pub fn read_session_child_heads(&self, instance: u32) -> Result<Vec<(String, Vec<u8>)>, GatewayError> {
        match self.exchange_one(instance, AppCommand::ReadChildHeads)? {
            AppFrame::ChildHeads(members) => Ok(members),
            other => Err(GatewayError::new(GatewayErrorCode::Internal, format!("instance {instance} answered ReadChildHeads with {other:?}"))),
        }
    }

    /// 📸️ One `ReadSnapshotPack` answer of the guest session `instance` addresses.
    pub fn read_session_snapshot_pack(&self, instance: u32, query: serde_json::Value) -> Result<Vec<u8>, GatewayError> {
        match self.exchange_one(instance, AppCommand::ReadSnapshotPack { query })? {
            AppFrame::SnapshotPack(bytes) => Ok(bytes),
            other => Err(GatewayError::new(GatewayErrorCode::Internal, format!("instance {instance} answered ReadSnapshotPack with {other:?}"))),
        }
    }

    /// ⛩️ Binds the human-in-the-loop resolution chain a parked approval is offered through
    /// (`🛡️policy::ApprovalCoordinator`). Unbound, a destructive capability still parks a handle and
    /// still answers `APPROVAL_REQUIRED` — it just says so without having asked anyone, which is the
    /// honest headless tier, never a silent proceed.
    pub fn bind_approval_coordinator(&self, coordinator: Arc<ApprovalCoordinator>) {
        *self.approvals.lock().expect("approval coordinator lock poisoned") = Some(coordinator);
    }

    pub fn approval_coordinator(&self) -> Option<Arc<ApprovalCoordinator>> {
        self.approvals.lock().expect("approval coordinator lock poisoned").clone()
    }

    /// 🪪 Mints one session-private undo token from a Hub receipt without retaining mutation bytes.
    pub fn retain_hub_inference_approval_undo(
        &self,
        session: &SessionHandle,
        hub_origin: &str,
        scope: &semio_os_kernel::os_directory::DocumentScope,
        route: &str,
        handle:&semio_framework_value::DslValue,
        now_ms: u64,
    ) -> Result<String, GatewayError> {
        semio_os_kernel::os_directory::client::document_http::CompiledDocumentHttpPortV1::validate_payload(handle,16*1024).map_err(|_|GatewayError::new(GatewayErrorCode::InputInvalid,"invalid owner history value"))?;
        if hub_origin.is_empty() || hub_origin.len()>2048 || !is_hub_inference_route(route) || !matches!(handle,semio_framework_value::DslValue::Object(_)) || semio_framework_pack_json::to_json_string(handle).len()>16*1024 {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid,"invalid durable owner history locator"));
        }
        let identity=format!("semio.mcp.owner-history/v1\0{}\0{}\0{}\0{}\0{}\0{}",session.0,hub_origin,route,scope.space_id,scope.document_id,semio_framework_pack_json::to_json_string(handle));
        let idempotency_key=framework_hash::hash_bytes(identity.as_bytes())[..32].to_owned();
        let member=UndoMember::HubInferenceApproval(HubInferenceApprovalUndoMemberV1 {hub_origin:hub_origin.into(),route:route.into(),space_id:scope.space_id.clone(),document_id:scope.document_id.clone(),idempotency_key,payload:handle.clone()});
        let payload = serde_json::to_value(UndoRecord { members: vec![member], undone: false }).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
        Ok(self.handles.mint(HandleKind::Undo, session.clone(), Attachment::Other { label: "hub-inference-approval".into() }, payload, now_ms))
    }
    //#endregion 💡️Inference

    fn next_invocation_id(&self) -> String {
        format!("inv_{}", self.invocation_counter.fetch_add(1, Ordering::Relaxed))
    }

    fn exchange_one(&self, instance: u32, command: AppCommand) -> Result<AppFrame, GatewayError> {
        let result = exchange_blocking(&mut **self.channel.lock().expect("artifact channel lock poisoned"), instance, vec![command]);
        match result {
            Ok(mut frames) => match frames.pop() {
                Some(AppFrame::Error(fault)) => Err(map_fault(&fault)),
                Some(frame) => Ok(frame),
                None => Err(GatewayError::new(GatewayErrorCode::Internal, "artifact channel returned no frame for one command")),
            },
            Err(fault) => Err(map_fault(&fault)),
        }
    }

    fn exchange_one_scoped(&self, instance: u32, command: AppCommand, scope: &ActivationScope) -> Result<AppFrame, GatewayError> {
        let result = exchange_scoped_blocking(&mut **self.channel.lock().expect("artifact channel lock poisoned"), instance, vec![command], scope);
        match result {
            Ok(mut frames) => match frames.pop() {
                Some(AppFrame::Error(fault)) => Err(map_fault(&fault)),
                Some(frame) => Ok(frame),
                None => Err(GatewayError::new(GatewayErrorCode::Internal, "artifact channel returned no frame for one command")),
            },
            Err(fault) => Err(map_fault(&fault)),
        }
    }

    /// 🎥️ The view context a stateful run needs: the caller's, else the guest's session view.
    fn required_view(&self, instance: u32, context: Option<OwnedViewModel>) -> Result<OwnedViewModel, GatewayError> {
        context.or_else(|| self.view_session(instance)).ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "a view-state action needs the caller's `context` (locale, terminology) or a view session opened with view_get"))
    }

    /// 🪟️ The headless view session of one guest instance.
    pub fn view_session(&self, instance: u32) -> Option<OwnedViewModel> {
        self.views.lock().expect("view session lock poisoned").get(&instance).cloned()
    }

    /// 💾️ Replaces the headless view session of one guest instance.
    pub fn store_view_session(&self, instance: u32, view: OwnedViewModel) {
        self.views.lock().expect("view session lock poisoned").insert(instance, view);
    }

    /// 📖️ One read or run against a guest instance outside the document transaction path.
    pub fn view_exchange(&self, instance: u32, command: AppCommand, scope: &ActivationScope) -> Result<AppFrame, GatewayError> {
        self.exchange_one_scoped(instance, command, scope)
    }

    fn run_in_view_session(&self, invocation_id: &str, record: &PreparedActionRecord, view: OwnedViewModel, before: RevisionStamp, artifact_kind: Option<&str>, scope: &ActivationScope) -> Result<InvocationReport, GatewayError> {
        let request = ViewRequest::Run { capability_id: record.capability_id.clone(), input: record.input.clone(), view_state: view };
        let (output, mutations, diagnostics) = match self.exchange_one_scoped(record.instance, AppCommand::View(request), scope)? {
            AppFrame::View(ViewReply::Ran { output, mutations, diagnostics }) => (output, mutations, diagnostics),
            other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from the view session: {other:?}"))),
        };
        let after = match self.exchange_one_scoped(record.instance, AppCommand::ReadHistory, scope)? {
            AppFrame::HistorySnapshot(revision) => revision,
            other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from ReadHistory: {other:?}"))),
        };
        let untrusted = untrusted_capability_output(serde_json::json!({ "output": output, "diagnostics": diagnostics }), Some(&after), artifact_kind);
        Ok(InvocationReport {
            invocation_id: invocation_id.to_string(),
            capability_id: record.capability_id.clone(),
            status: InvocationStatus::Succeeded,
            affected_resources: Vec::new(),
            revision_before: Some(before),
            revision_after: Some(after),
            diff_uri: None,
            warnings: vec![VIEW_SESSION_WARNING.to_string()],
            undo_token: None,
            postconditions: (mutations > 0).then(|| format!("mutations:{mutations}")).into_iter().collect(),
            replayed: false,
            job_id: None,
            untrusted,
            untrusted_warnings: serde_json::Value::Null,
        })
    }

    fn record_audit(&self, ctx: AuditContext<'_>, decision: AuditDecision, revision_before: Option<RevisionStamp>, revision_after: Option<RevisionStamp>, outcome: &str, error: Option<GatewayError>, undo_token: Option<String>, now_ms: u64) {
        let event = AgentAuditEvent {
            invocation_id: ctx.invocation_id.to_string(),
            ts_ms: now_ms,
            principal: ctx.principal.id.clone(),
            session: ctx.session.0.clone(),
            capability: ctx.capability_id.to_string(),
            input_hash: hash_input(ctx.raw_input),
            input_redacted: redact_input(ctx.raw_input, SENSITIVE_KEYS),
            decision,
            preview_hash: None,
            txn_id: None,
            edit_ids: Vec::new(),
            revision_before,
            revision_after,
            outcome: outcome.to_string(),
            error,
            duration_ms: 0,
            undo_token,
            client: self.client.clone(),
        };
        let _ = self.audit.append(&event);
    }

    /// ↩️ Bounded retry against `transaction.instance-busy` — a fresh `txn_id` per attempt, since the
    /// occupying transaction (if genuinely a different in-flight caller) has no reason to clear on our
    /// retrying with the same id. Any OTHER mapped error (e.g. `REVISION_CONFLICT` from a concurrent
    /// generation bump) bubbles immediately, no retry.
    fn transaction_prepare_with_retry(&self, instance: u32, ops: PreparedOps, origin: MutationOrigin, now_ms: u64) -> Result<String, GatewayError> {
        let mut last_error = None;
        for _ in 0..INSTANCE_BUSY_MAX_ATTEMPTS {
            let txn_id = mint_id(HandleKind::Transaction, now_ms);
            match self.exchange_one(instance, AppCommand::TransactionPrepare { txn_id: txn_id.clone(), ops: ops.clone(), origin: origin.clone() }) {
                Ok(AppFrame::TransactionPrepared { txn_id }) => return Ok(txn_id),
                Ok(other) => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from TransactionPrepare: {other:?}"))),
                Err(error) if error.code == GatewayErrorCode::PreconditionFailed => last_error = Some(error),
                Err(error) => return Err(error),
            }
        }
        Err(last_error.unwrap_or_else(|| GatewayError::new(GatewayErrorCode::PreconditionFailed, "instance busy, retries exhausted")))
    }

    /// 🎯️ Reuses a bounded session-local target identity outside the catalog slot namespace.
    pub fn target_instance(&self, catalog: &Catalog, principal: &AgentPrincipal, capability_id: &str, target: &semio_os_mcp_port::channel_port::ActionTarget) -> Result<u32, GatewayError> {
        if target.instance_id.is_none() && target.plugin_id.is_none() && target.app_id.is_none() && target.artifact_ref.is_none() && target.window_id.is_none() && target.mode_id.is_none() {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "target must name at least one selector"));
        }
        let capability = catalog.get(capability_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, "unknown capability"))?;
        self.policy.authorize_scopes(principal, capability)?;
        self.view_target_instance(catalog, capability_id, target)
    }

    /// 🪟️ The guest instance of an editor's view session. The caller has authorized the view tool itself; every verb it
    /// runs is authorized on its own, so the verb that only names the guest is not asked for.
    pub fn view_target_instance(&self, catalog: &Catalog, capability_id: &str, target: &semio_os_mcp_port::channel_port::ActionTarget) -> Result<u32, GatewayError> {
        if target.instance_id.is_none() && target.plugin_id.is_none() && target.app_id.is_none() && target.artifact_ref.is_none() && target.window_id.is_none() && target.mode_id.is_none() {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "target must name at least one selector"));
        }
        let capability = catalog.get(capability_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, "unknown capability"))?;
        let mut target = target.clone();
        if let semio_os_mcp_catalog::catalog::CapabilityOwner::Plugin { plugin_id, app_id, mode_id, .. } = &capability.owner {
            if target.plugin_id.as_ref().is_some_and(|id| id != plugin_id)
                || target.app_id.as_ref().is_some_and(|id| app_id.as_ref().is_some_and(|app| app != id))
                || target.mode_id.as_ref().is_some_and(|id| mode_id.as_ref().is_some_and(|mode| mode != id)) {
                return Err(GatewayError::new(GatewayErrorCode::PermissionDenied, "target does not own this capability"));
            }
            target.plugin_id = Some(plugin_id.clone());
            target.app_id = target.app_id.or_else(|| app_id.clone());
        }
        let key = serde_json::to_string(&target).map_err(|error| GatewayError::new(GatewayErrorCode::InputInvalid, error.to_string()))?;
        let mut targets = self.targets.lock().expect("target directory lock poisoned");
        let known = targets.get(&key).map(|(instance, _)| *instance);
        if known.is_none() && targets.len() >= 4096 {
            return Err(GatewayError::new(GatewayErrorCode::BudgetExceeded, "session target directory is full"));
        }
        let fresh = 0x8000_0000 + targets.len() as u32;
        let scope = action_activation_scope(0.0, 0.2);
        let resolved = self.channel.lock().expect("artifact channel lock poisoned").select_target_scoped(known.unwrap_or(fresh), capability_id, &target, &scope).map_err(|fault| map_fault(&fault))?;
        let instance = known.or_else(|| targets.values().find(|(_, existing)| same_guest(existing, &resolved)).map(|(instance, _)| *instance)).unwrap_or(fresh);
        targets.insert(key, (instance, resolved));
        Ok(instance)
    }

    /// 🎯️ The instance that holds `artifact_id`, selecting it when no action has named it yet.
    pub fn select_artifact_instance(&self, artifact_id: &str, scope: &ActivationScope) -> Result<u32, GatewayError> {
        let target = semio_os_mcp_port::channel_port::ActionTarget { artifact_ref: Some(artifact_id.to_string()), ..Default::default() };
        if let Some(instance) = self.targets.lock().expect("target directory lock poisoned").values().find(|(_, existing)| existing.artifact_ref.as_deref() == Some(artifact_id)).map(|(instance, _)| *instance) {
            return Ok(instance);
        }
        let key = serde_json::to_string(&target).map_err(|error| GatewayError::new(GatewayErrorCode::InputInvalid, error.to_string()))?;
        let mut targets = self.targets.lock().expect("target directory lock poisoned");
        let fresh = 0x8000_0000 + targets.len() as u32;
        let resolved = self.channel.lock().expect("artifact channel lock poisoned").select_target_scoped(fresh, "framework.undo", &target, scope).map_err(|fault| map_fault(&fault))?;
        targets.insert(key, (fresh, resolved));
        Ok(fresh)
    }

    /// 📨️ One history or state command on the guest that holds `artifact_id`, selecting that guest when no action has named it
    /// yet. A command that writes is audited like an action.
    pub fn artifact_exchange(&self, principal: &AgentPrincipal, session: &SessionHandle, artifact_id: &str, command: AppCommand, scope: &ActivationScope, now_ms: u64) -> Result<AppFrame, GatewayError> {
        let instance = self.select_artifact_instance(artifact_id, scope)?;
        let audited = match &command {
            AppCommand::HistoryVerb { verb, args } => Some((format!("framework.{verb}"), args.clone())),
            AppCommand::ResolveConflict { conflict_id, resolution } => Some(("framework.resolveConflict".to_string(), serde_json::json!({ "conflictId": conflict_id, "resolution": resolution }))),
            AppCommand::SetMergePolicy { policy } => Some(("framework.setMergePolicy".to_string(), serde_json::json!({ "policy": policy }))),
            AppCommand::TransactionCommit { txn_id } => Some(("framework.restore".to_string(), serde_json::json!({ "txnId": txn_id }))),
            _ => None,
        };
        let result = self.exchange_one_scoped(instance, command, scope);
        if let Some((capability_id, input)) = audited {
            let invocation_id = self.next_invocation_id();
            let (outcome, error) = match &result { Ok(_) => ("committed", None), Err(error) => ("failed", Some(error.clone())) };
            self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &capability_id, raw_input: &input }, AuditDecision::Allowed, None, None, outcome, error, None, now_ms);
        }
        result
    }

    /// 🗿️ Resolves a registered artifact to its exact selected guest, refusing ambiguous aliases.
    pub fn artifact_instance(&self, artifact_id: &str, plugin_id: &str, app_id: &str) -> Result<Option<u32>, GatewayError> {
        let targets = self.targets.lock().expect("target directory lock poisoned");
        let instances: std::collections::BTreeSet<u32> = targets.values().filter(|(_, target)|
            target.artifact_ref.as_deref() == Some(artifact_id)
            && target.plugin_id.as_deref() == Some(plugin_id)
            && target.app_id.as_deref().is_none_or(|app| app == app_id)
        ).map(|(instance, _)| *instance).collect();
        if instances.len() > 1 {
            return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, "artifact has several selected guest identities; name an unambiguous artifact target"));
        }
        Ok(instances.into_iter().next())
    }

    //#region 🔖️PrepareAndPreview
    /// 🧾️ `📋️master.md` §3.3 Prepare + Preview, combined into one call (matches `PreparedActionReport`
    /// carrying the preview inline): validate → resolve capability → policy → capture baseline
    /// revision (Observe) → dry-run `PureCommand` (Preview) → mint `prep_`.
    pub fn prepare(&self, catalog: &Catalog, principal: &AgentPrincipal, session: &SessionHandle, capability_id: &str, input: serde_json::Value, instance: u32, now_ms: u64) -> Result<PreparedActionReport, GatewayError> {
        self.prepare_in_context(catalog, principal, session, capability_id, input, instance, None, now_ms)
    }

    /// 🖼️ Previews with the caller's exact resolved view context.
    pub fn prepare_in_context(&self, catalog: &Catalog, principal: &AgentPrincipal, session: &SessionHandle, capability_id: &str, input: serde_json::Value, instance: u32, context: Option<semio_os_mcp_port::channel_port::OwnedViewModel>, now_ms: u64) -> Result<PreparedActionReport, GatewayError> {
        let invocation_id = self.next_invocation_id();

        let capability = match catalog.get(capability_id) {
            Some(capability) => capability,
            None => {
                let error = GatewayError::new(GatewayErrorCode::NotFound, format!("unknown capability: {capability_id}"));
                self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id, raw_input: &input }, AuditDecision::Denied { code: error.code }, None, None, "not_found", Some(error.clone()), None, now_ms);
                return Err(error);
            }
        };

        if let Err(error) = require_artifact_routable(capability) {
            self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id, raw_input: &input }, AuditDecision::Denied { code: error.code }, None, None, "not_actionable", Some(error.clone()), None, now_ms);
            return Err(error);
        }

        let input = declared_effective_input(capability, input);
        if let Ok(validator) = compile_validator(&capability.input_schema) {
            if let Err(validation_error) = validate(&validator, &input) {
                let error = GatewayError::new(GatewayErrorCode::InputInvalid, validation_error);
                self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id, raw_input: &input }, AuditDecision::Denied { code: error.code }, None, None, "input_invalid", Some(error.clone()), None, now_ms);
                return Err(error);
            }
        }

        if let Err(error) = self.policy.authorize_scopes(principal, capability) {
            self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id, raw_input: &input }, AuditDecision::Denied { code: error.code }, None, None, "permission_denied", Some(error.clone()), None, now_ms);
            return Err(error);
        }

        let checkpoint = || if active_request_cancel_requested() { Err(GatewayError::new(GatewayErrorCode::Cancelled, "the action prepare request was cancelled")) } else { Ok(()) };
        let scope = action_activation_scope(0.2, 0.8);
        checkpoint()?;
        let baseline = match self.exchange_one_scoped(instance, AppCommand::ReadHistory, &scope)? {
            AppFrame::HistorySnapshot(revision) => revision,
            other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from ReadHistory: {other:?}"))),
        };

        checkpoint()?;
        let history = FrameworkHistoryAction::from_request(capability_id, &input)?;
        let deferred = history.is_none() && capability.execution.preview == PreviewMode::None;
        let mut replacement = None;
        let (ops, warnings, output) = if history.is_some() || deferred {
            (Default::default(), Vec::new(), None)
        } else {
            match self.exchange_one_scoped(instance, AppCommand::PureCommand { capability_id: capability_id.to_string(), input: input.clone(), view_state: context.clone() }, &scope)? {
                AppFrame::Emit { ops, warnings, output } => (ops, warnings, output),
                AppFrame::Replacement { ops, replacement: previewed, warnings, output } => {
                    replacement = Some(previewed);
                    (ops, warnings, output)
                }
                other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from PureCommand: {other:?}"))),
            }
        };

        checkpoint()?;
        let session_run = if warnings.iter().any(|warning| warning == VIEW_SESSION_WARNING) { Some(self.required_view(instance, context.clone())?) } else { None };
        let untrusted = untrusted_capability_output(output.unwrap_or(serde_json::Value::Null), Some(&baseline), capability.artifact_kind.as_deref());
        let record = PreparedActionRecord { capability_id: capability_id.to_string(), approval_gated: self.policy.requires_approval(capability) || replacement.is_some() || warnings.iter().any(|warning| warning == LIVE_REPLACEMENT_WARNING), replacement, notices: warnings.iter().filter(|warning| warning.starts_with(NOTICE_WARNING_PREFIX)).cloned().collect(), input: input.clone(), instance, baseline: baseline.clone(), ops: ops.clone(), deferred: deferred.then_some(DeferredAction { context }), principal_id: principal.id.clone(), untrusted: untrusted.clone(), session_run };
        let payload = serde_json::to_value(&record).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
        let prepared_handle = self.handles.mint(HandleKind::Prepared, session.clone(), Attachment::Capability { capability_id: capability_id.to_string() }, payload, now_ms);

        self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id, raw_input: &input }, AuditDecision::Allowed, Some(baseline.clone()), None, "prepared", None, None, now_ms);

        Ok(PreparedActionReport {
            prepared_handle,
            capability_id: capability_id.to_string(),
            expected_revision: Some(baseline.clone()),
            preview: match history {
                Some(action) => serde_json::json!({ "history": action, "warnings": warnings, "untrusted": untrusted }),
                None if deferred => serde_json::json!({ "deferred": true, "opsCount": ops.op_counts(), "warnings": ["Execution is deferred until invocation."], "untrusted": untrusted }),
                None => {
                    let (own, quoted) = split_warnings(&warnings, Some(&baseline), capability.artifact_kind.as_deref());
                    serde_json::json!({ "opsCount": ops.op_counts(), "warnings": own, "untrustedWarnings": quoted, "untrusted": untrusted })
                }
            },
            expires_at_ms: now_ms.saturating_add(HandleKind::Prepared.default_ttl_ms()),
        })
    }
    //#endregion 🔖️PrepareAndPreview

    //#region 🔖️Cancel
    /// 🛑️ Drops a prepared handle — job-class cancellation (`Effect::CancelJob`) is P7's concern once
    /// background jobs actually run in this crate; nothing mints a `job_` handle here yet.
    pub fn cancel(&self, session: &SessionHandle, prepared_handle: &str, now_ms: u64) -> Result<(), GatewayError> {
        let record = self.handles.resolve(prepared_handle, session, now_ms)?;
        if record.kind != HandleKind::Prepared {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "handle is not a prepared-action handle"));
        }
        self.handles.revoke(prepared_handle);
        Ok(())
    }
    //#endregion 🔖️Cancel

    /// 🚀️ `action.invoke` = prepare (if not already prepared) + Approve + Commit + Verify — the [Design notes](README.md#source-notes-343).
    pub fn invoke(&self, catalog: &Catalog, principal: &AgentPrincipal, session: &SessionHandle, request: InvokeRequest, instance: u32, now_ms: u64) -> Result<InvocationReport, GatewayError> {
        if request.prepared_handle.is_some() && (request.capability_id.is_some() || request.input.is_some() || request.context.is_some()) {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "prepared actions retain their capability, input and caller context"));
        }
        let run = || {
            self.invoke_uncached(catalog, principal, session, &request, instance, now_ms).map(|mut report| {
                let artifact_kind = catalog.get(&report.capability_id).and_then(|capability| capability.artifact_kind.as_deref());
                let (own, quoted) = split_warnings(&report.warnings, report.revision_after.as_ref(), artifact_kind);
                report.warnings = own;
                report.untrusted_warnings = quoted;
                report
            })
        };
        let Some(key) = &request.idempotency_key else { return run() };
        let fingerprint = request_fingerprint("action_invoke", &serde_json::json!({ "capabilityId": request.capability_id, "preparedActionHandle": request.prepared_handle, "input": request.input, "expectedRevision": request.expected_revision, "context": request.context, "instance": instance }));
        let unreadable = |error: serde_json::Error| GatewayError::new(GatewayErrorCode::Internal, format!("unreadable retained invocation report: {error}"));
        let (value, replayed) = self.idempotency.run(&principal.id, key, &fingerprint, now_ms, &active_request_cancel_requested, || run().and_then(|report| serde_json::to_value(report).map_err(unreadable)))?;
        let mut report: InvocationReport = serde_json::from_value(value).map_err(unreadable)?;
        report.replayed = replayed;
        Ok(report)
    }

    /// 🚀️ The real, always-fresh invocation logic — resolve/prepare → Approve → revision check →
    /// Commit → Verify → audit → revoke the one-shot `prep_` handle. Never called twice for the SAME
    /// idempotency key within its TTL window (`invoke`'s own job); called directly when no
    /// `idempotencyKey` was supplied at all.
    fn invoke_uncached(&self, catalog: &Catalog, principal: &AgentPrincipal, session: &SessionHandle, request: &InvokeRequest, instance: u32, now_ms: u64) -> Result<InvocationReport, GatewayError> {
        let invocation_id = self.next_invocation_id();

        let (mut prep_handle_id, mut record): (Option<String>, PreparedActionRecord) = if let Some(handle) = &request.prepared_handle {
            let resolved = self.handles.resolve(handle, session, now_ms)?;
            if resolved.kind != HandleKind::Prepared {
                return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "handle is not a prepared-action handle"));
            }
            let stored: PreparedActionRecord = serde_json::from_value(resolved.payload).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
            (Some(handle.clone()), stored)
        } else {
            let capability_id = request.capability_id.clone().ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "capabilityId or preparedActionHandle is required"))?;
            let input = request.input.clone().unwrap_or_else(|| serde_json::json!({}));
            if request.expected_revision.is_none() {
                let omitted = catalog.get(&capability_id).filter(|capability| self.policy.authorize_scopes(principal, capability).is_ok()).map(|capability| omitted_revision_arguments(capability, &input)).unwrap_or_default();
                if !omitted.is_empty() {
                    let error = revision_guard_required(&capability_id, &omitted);
                    self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &capability_id, raw_input: &input }, AuditDecision::Denied { code: error.code }, None, None, "revision_guard_required", Some(error.clone()), None, now_ms);
                    return Err(error);
                }
            }
            let prepared = self.prepare_in_context(catalog, principal, session, &capability_id, input, instance, request.context.clone(), now_ms)?;
            let resolved = self.handles.resolve(&prepared.prepared_handle, session, now_ms)?;
            let stored: PreparedActionRecord = serde_json::from_value(resolved.payload).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
            (Some(prepared.prepared_handle), stored)
        };

        let capability = catalog.get(&record.capability_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("capability {} no longer exists in the catalog", record.capability_id)))?;

        if record.principal_id != principal.id {
            return Err(GatewayError::new(GatewayErrorCode::PermissionDenied, "the prepared action belongs to a different principal"));
        }
        self.policy.authorize_scopes(principal, capability)?;
        let history = FrameworkHistoryAction::from_request(&record.capability_id, &record.input)?;
        let target = self.target_of(record.instance);
        let diff_summary = match &history {
            Some(action) => serde_json::json!({ "capabilityId": record.capability_id, "target": target, "input": record.input, "history": action }),
            None => serde_json::json!({ "capabilityId": record.capability_id, "target": target, "input": record.input, "opsCount": record.ops.op_counts() }),
        };
        let replacing = ReplacementApproval { summary: serde_json::json!({ "capabilityId": record.capability_id, "target": target, "input": record.input, "replacesDocument": true }), handle: request.approval_handle.clone() };
        let replacement_handle = replacing.handle.as_deref().is_some_and(|handle| self.policy.approval_summary(session, handle, now_ms).as_ref() == Some(&replacing.summary));
        let bound = request.approval_handle.as_deref().filter(|handle| self.policy.approval_summary(session, handle, now_ms).as_ref() == Some(&diff_summary));
        let replaces_live = record.notices.iter().any(|notice| notice == LIVE_REPLACEMENT_WARNING);
        let gate = if record.replacement.is_some() || replaces_live || replacement_handle { None } else { self.pass_approval_gate(principal, capability, session, &diff_summary, bound, now_ms) };
        if let Some((outcome, error)) = gate {
            let decision = error.as_ref().map_or(AuditDecision::Allowed, |error| AuditDecision::Denied { code: error.code });
            self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &record.capability_id, raw_input: &record.input }, decision, Some(record.baseline.clone()), None, outcome, error.clone(), None, now_ms);
            if let Some(error) = error {
                return Err(error);
            }
        }

        let expected = request.expected_revision.clone().unwrap_or_else(|| record.baseline.clone());
        let revision_scope = action_activation_scope(0.0, 0.2);
        revision_scope.enter(ActivationPhase::ReadingDocument).map_err(|fault| map_fault(&fault))?;
        let current = match self.exchange_one_scoped(record.instance, AppCommand::ReadHistory, &revision_scope)? {
            AppFrame::HistorySnapshot(revision) => revision,
            other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from ReadHistory: {other:?}"))),
        };
        if current != expected || current != record.baseline {
            let error = GatewayError::new(GatewayErrorCode::RevisionConflict, format!("expected revision cursor {} but current is {}", expected.cursor, current.cursor)).with_details(serde_json::json!({ "expected": expected, "actual": current }));
            self.record_audit(
                AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &record.capability_id, raw_input: &record.input },
                AuditDecision::Denied { code: error.code },
                Some(current.clone()),
                None,
                "revision_conflict",
                Some(error.clone()),
                None,
                now_ms,
            );
            return Err(error);
        }

        let deferred = record.deferred.take();
        let was_deferred = deferred.is_some();
        let scope = action_activation_scope(0.2, 0.8);
        let scope = if was_deferred && capability.execution.class == ExecutionClass::Interactive && capability.execution.cancellable { scope.with_interactive_command_budget() } else { scope };
        let mut execution_warnings = record.notices.clone();
        if let Some(deferred) = deferred {
            if active_request_cancel_requested() { return Err(GatewayError::new(GatewayErrorCode::Cancelled, "the action invocation was cancelled")); }
            if let Some(handle) = prep_handle_id.take() {
                if !self.handles.revoke(&handle) {
                    return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "the prepared action was already consumed or cancelled"));
                }
            }
            match self.exchange_one_scoped(record.instance, AppCommand::PureCommand { capability_id: record.capability_id.clone(), input: record.input.clone(), view_state: deferred.context.clone() }, &scope)? {
                AppFrame::Replacement { ops, replacement, warnings, output } => {
                    record.ops = ops;
                    record.replacement = Some(replacement);
                    execution_warnings = warnings;
                    record.untrusted = untrusted_capability_output(output.unwrap_or(serde_json::Value::Null), Some(&current), capability.artifact_kind.as_deref());
                }
                AppFrame::Emit { ops, warnings, output } => {
                    if warnings.iter().any(|warning| warning == VIEW_SESSION_WARNING) {
                        record.session_run = Some(self.required_view(record.instance, deferred.context)?);
                    }
                    record.ops = ops;
                    execution_warnings = warnings;
                    record.untrusted = untrusted_capability_output(output.unwrap_or(serde_json::Value::Null), Some(&current), capability.artifact_kind.as_deref());
                }
                other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from deferred command: {other:?}"))),
            }
        }

        if record.replacement.is_some() || replaces_live || replacement_handle {
            self.require_human_approval(principal, session, &replacing_capability(capability), replacing.summary.clone(), replacing.handle.as_deref(), now_ms)?;
        }

        if let Some(view) = record.session_run.take() {
            if let Some(handle) = prep_handle_id.take() {
                self.handles.revoke(&handle);
            }
            let report = self.run_in_view_session(&invocation_id, &record, view, current.clone(), capability.artifact_kind.as_deref(), &scope);
            let (decision, after, outcome, error) = match &report {
                Ok(report) => (AuditDecision::Allowed, report.revision_after.clone(), "succeeded", None),
                Err(error) => (AuditDecision::Denied { code: error.code }, None, "failed", Some(error.clone())),
            };
            self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &record.capability_id, raw_input: &record.input }, decision, Some(current), after, outcome, error, None, now_ms);
            return report;
        }

        if history.is_none() && record.ops.is_empty() && record.replacement.is_none() {
            self.record_notices(record.instance, &record.capability_id, &execution_warnings, now_ms);
            let report = InvocationReport {
                invocation_id: invocation_id.clone(),
                capability_id: record.capability_id.clone(),
                status: InvocationStatus::Succeeded,
                affected_resources: Vec::new(),
                revision_before: Some(current.clone()),
                revision_after: Some(current.clone()),
                diff_uri: None,
                warnings: if was_deferred { execution_warnings } else { vec![NO_CHANGE_WARNING.to_string()] },
                undo_token: None,
                postconditions: Vec::new(),
                replayed: false,
                job_id: None,
                untrusted: record.untrusted.clone(),
                untrusted_warnings: serde_json::Value::Null,
            };
            self.record_audit(
                AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &record.capability_id, raw_input: &record.input },
                AuditDecision::Allowed,
                Some(current.clone()),
                Some(current),
                if was_deferred { "succeeded" } else { "no_change" },
                None,
                None,
                now_ms,
            );
            if let Some(handle) = prep_handle_id {
                self.handles.revoke(&handle);
            }
            return Ok(report);
        }

        let effects_writes: Vec<String> = capability.effects.writes.iter().map(|selector| selector.0.clone()).collect();
        let origin = MutationOrigin::Agent { principal: principal.id.clone(), invocation_id: invocation_id.clone() };
        let commit_result = if let Some(action) = history {
            self.exchange_one(record.instance, AppCommand::FrameworkHistory { action }).and_then(|frame| match frame {
                AppFrame::HistorySnapshot(after) => Ok(InvocationReport {
                    invocation_id: invocation_id.clone(),
                    capability_id: record.capability_id.clone(),
                    status: InvocationStatus::Succeeded,
                    affected_resources: effects_writes,
                    revision_before: Some(current.clone()),
                    revision_after: Some(after),
                    diff_uri: None,
                    warnings: Vec::new(),
                    undo_token: None,
                    postconditions: Vec::new(),
                    replayed: false,
                    job_id: None,
                    untrusted: record.untrusted.clone(),
                    untrusted_warnings: serde_json::Value::Null,
                }),
                other => Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected framework history frame {other:?}"))),
            })
        } else if let Some(replacement) = record.replacement.clone() {
            self.commit_replacement(&record, replacement, origin, &scope, now_ms).map(|()| InvocationReport {
                invocation_id: invocation_id.clone(),
                capability_id: record.capability_id.clone(),
                status: InvocationStatus::Succeeded,
                affected_resources: effects_writes,
                revision_before: Some(current.clone()),
                revision_after: match self.exchange_one(record.instance, AppCommand::ReadHistory) {
                    Ok(AppFrame::HistorySnapshot(revision)) => Some(revision),
                    _ => None,
                },
                diff_uri: None,
                warnings: execution_warnings.clone(),
                undo_token: None,
                postconditions: vec!["document:replaced".to_string()],
                replayed: false,
                job_id: None,
                untrusted: record.untrusted.clone(),
                untrusted_warnings: serde_json::Value::Null,
            })
        } else {
            match self.transaction_prepare_with_retry(record.instance, record.ops.clone(), origin, now_ms) {
                Ok(txn_id) => match self.commit_approving_replacement(principal, session, capability, record.instance, &txn_id, was_deferred.then_some(&scope), &replacing, replaces_live || replacement_handle, now_ms) {
                    Ok(AppFrame::TransactionCommitted { edit_id, relay: Some(relay), .. }) if !relay.acknowledged => {
                        let _ = self.exchange_one(record.instance, AppCommand::TransactionUndo { group_id: txn_id.clone() });
                        Err(unacknowledged_relay_error(&edit_id, &relay))
                    }
                    Ok(AppFrame::TransactionCommitted { edit_id, relay, output, follow_up, .. }) => {
                        if replacement_handle {
                            let mut used = self.used_replacement_approvals.lock().expect("used approval lock poisoned");
                            used.extend(replacing.handle.clone());
                            let surplus = used.len().saturating_sub(USED_REPLACEMENT_APPROVALS);
                            used.drain(..surplus);
                        }
                        let job_id = follow_up.then(|| self.begin_follow_up(FollowUp { instance: record.instance, txn_id: txn_id.clone(), capability: capability.clone(), summary: replacing.summary.clone(), principal: principal.clone(), session: session.clone(), expires_at_ms: now_ms.saturating_add(HandleKind::Approval.default_ttl_ms()) })).flatten();
                        let after = match self.exchange_one(record.instance, AppCommand::ReadHistory) {
                            Ok(AppFrame::HistorySnapshot(revision)) => revision,
                            _ => current.clone(),
                        };
                        let untrusted = match output {
                            Some(output) => untrusted_capability_output(output, Some(&after), capability.artifact_kind.as_deref()),
                            None => record.untrusted.clone(),
                        };
                        let undo_record = UndoRecord { members: vec![UndoMember::LocalGuestTransaction { instance: record.instance, transaction_id: txn_id.clone() }], undone: false };
                        let undo_token = self.handles.mint(HandleKind::Undo, session.clone(), Attachment::Capability { capability_id: record.capability_id.clone() }, serde_json::to_value(&undo_record).unwrap_or_default(), now_ms);
                        Ok(InvocationReport {
                            invocation_id: invocation_id.clone(),
                            capability_id: record.capability_id.clone(),
                            status: InvocationStatus::Succeeded,
                            affected_resources: effects_writes,
                            revision_before: Some(current.clone()),
                            revision_after: Some(after),
                            diff_uri: None,
                            warnings: execution_warnings.clone(),
                            undo_token: Some(undo_token),
                            postconditions: std::iter::once(format!("edit:{edit_id}")).chain(relay.map(|_| "relay:acknowledged".to_string())).collect(),
                            replayed: false,
                            job_id,
                            untrusted,
                            untrusted_warnings: serde_json::Value::Null,
                        })
                    }
                    Ok(other) => Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from TransactionCommit: {other:?}"))),
                    Err(error) => {
                        let _ = self.exchange_one(record.instance, AppCommand::TransactionRollback { txn_id: txn_id.clone() });
                        Err(error)
                    }
                },
                Err(error) => Err(error),
            }
        };

        if commit_result.is_ok() {
            self.record_notices(record.instance, &record.capability_id, &execution_warnings, now_ms);
        }

        match &commit_result {
            Ok(report) => self.record_audit(
                AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &record.capability_id, raw_input: &record.input },
                AuditDecision::Allowed,
                Some(current.clone()),
                report.revision_after.clone(),
                "succeeded",
                None,
                report.undo_token.clone(),
                now_ms,
            ),
            Err(error) => self.record_audit(
                AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &record.capability_id, raw_input: &record.input },
                AuditDecision::Denied { code: error.code },
                Some(current.clone()),
                None,
                "failed",
                Some(error.clone()),
                None,
                now_ms,
            ),
        }

        if let Some(handle) = prep_handle_id {
            self.handles.revoke(&handle);
        }

        commit_result
    }
    //#endregion 🔖️Invoke

    //#region 🔖️ApprovalResolution
    /// 📣️ The notices the committed runs on `artifact_id` published.
    pub fn notices_of(&self, artifact_id: &str) -> Vec<serde_json::Value> {
        self.notices.lock().expect("notice log lock poisoned").of(artifact_id)
    }

    fn record_notices(&self, instance: u32, capability_id: &str, warnings: &[String], now_ms: u64) {
        let mut notices = self.notices.lock().expect("notice log lock poisoned");
        for artifact_id in self.artifacts_of(std::iter::once(instance)) {
            notices.record(&artifact_id, capability_id, warnings, now_ms);
        }
    }

    /// 🗿️ The artifacts `instances` were selected for, each once.
    fn artifacts_of(&self, instances: impl Iterator<Item = u32>) -> std::collections::BTreeSet<String> {
        let targets = self.targets.lock().expect("target directory lock poisoned");
        instances.filter_map(|instance| targets.values().find(|(known, _)| *known == instance).and_then(|(_, target)| target.artifact_ref.clone())).collect()
    }

    /// 🎯️ The target the session selected `instance` by, which binds an approval to exactly that artifact.
    fn target_of(&self, instance: u32) -> serde_json::Value {
        let targets = self.targets.lock().expect("target directory lock poisoned");
        let selected = targets.values().find(|(known, _)| *known == instance).and_then(|(_, target)| serde_json::to_value(target).ok());
        serde_json::json!({ "instance": instance, "selector": selected.unwrap_or(serde_json::Value::Null) })
    }

    /// 📄️ Loads an approved replacement, then commits whatever operations the same run published beside it.
    fn commit_replacement(&self, record: &PreparedActionRecord, replacement: DocumentReplacement, origin: MutationOrigin, scope: &ActivationScope, now_ms: u64) -> Result<(), GatewayError> {
        match self.exchange_one_scoped(record.instance, AppCommand::ReplaceDocument { pack: replacement.pack, spr: replacement.spr }, scope)? {
            AppFrame::DocumentReplaced => {}
            other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from ReplaceDocument: {other:?}"))),
        }
        if record.ops.is_empty() {
            return Ok(());
        }
        let txn_id = self.transaction_prepare_with_retry(record.instance, record.ops.clone(), origin, now_ms)?;
        self.exchange_one(record.instance, AppCommand::TransactionCommit { txn_id: txn_id.clone() }).map(|_| ()).inspect_err(|_| {
            let _ = self.exchange_one(record.instance, AppCommand::TransactionRollback { txn_id });
        })
    }

    /// ⛩️ Commits, and when the live run turns out to replace the document, asks for exactly that before it runs again.
    #[allow(clippy::too_many_arguments)]
    fn commit_approving_replacement(&self, principal: &AgentPrincipal, session: &SessionHandle, capability: &CapabilityDefinition, instance: u32, txn_id: &str, scope: Option<&ActivationScope>, replacing: &ReplacementApproval, approved: bool, now_ms: u64) -> Result<AppFrame, GatewayError> {
        let commit = || {
            let command = AppCommand::TransactionCommit { txn_id: txn_id.to_string() };
            match scope {
                Some(scope) => self.exchange_one_scoped(instance, command, scope),
                None => self.exchange_one(instance, command),
            }
        };
        if approved {
            self.exchange_one(instance, AppCommand::ApproveReplacement { txn_id: txn_id.to_string() })?;
        }
        match commit() {
            Err(error) if !approved && error.code == GatewayErrorCode::ApprovalRequired => {
                self.require_human_approval(principal, session, &replacing_capability(capability), replacing.summary.clone(), replacing.handle.as_deref(), now_ms)?;
                self.exchange_one(instance, AppCommand::ApproveReplacement { txn_id: txn_id.to_string() })?;
                commit()
            }
            committed => committed,
        }
    }

    /// ⛩️ The one approval path: `None` when no human approval is due, otherwise the audit outcome and,
    /// unless a human said yes, the typed refusal carrying the approval handle.
    fn pass_approval_gate(&self, principal: &AgentPrincipal, capability: &CapabilityDefinition, session: &SessionHandle, diff_summary: &serde_json::Value, existing_handle: Option<&str>, now_ms: u64) -> Option<(&'static str, Option<GatewayError>)> {
        let ApprovalGate::Required { approval_handle } = self.policy.gate_approval(principal, capability, diff_summary.clone(), existing_handle, session, now_ms) else {
            return None;
        };
        Some(match self.settle_approval(principal, capability, session, &approval_handle, diff_summary, now_ms) {
            SettledApproval::Approved => ("approved", None),
            SettledApproval::Denied { channel, note } => (
                "approval_denied",
                Some(
                    GatewayError::new(GatewayErrorCode::PermissionDenied, format!("a human denied approval for capability {} over the {channel} channel", capability.id))
                        .with_details(serde_json::json!({ "approvalHandle": approval_handle, "channel": channel, "note": note })),
                ),
            ),
            SettledApproval::Unreachable { details } => (
                "approval_required",
                Some(GatewayError::new(GatewayErrorCode::ApprovalRequired, format!("capability {} requires a human approval that nothing attached to this gateway can give", capability.id)).with_details(details)),
            ),
            SettledApproval::Cancelled => (
                "cancelled",
                Some(GatewayError::new(GatewayErrorCode::Cancelled, format!("the call to capability {} was cancelled while it awaited a human approval", capability.id)).with_details(serde_json::json!({ "approvalHandle": approval_handle }))),
            ),
        })
    }

    /// 🔏️ Gates a gateway-run capability without an artifact channel on the same human approval as
    /// `action_invoke`. An approval handle counts only for the exact capability and input it was asked for.
    pub fn approve_input(&self, principal: &AgentPrincipal, capability: &CapabilityDefinition, session: &SessionHandle, input: &serde_json::Value, approval_handle: Option<&str>, now_ms: u64) -> Result<(), GatewayError> {
        let capability_id = capability.id.to_string();
        let diff_summary = serde_json::json!({ "capabilityId": capability_id, "input": input });
        let bound = approval_handle.filter(|handle| self.policy.approval_summary(session, handle, now_ms).as_ref() == Some(&diff_summary));
        let Some((outcome, error)) = self.pass_approval_gate(principal, capability, session, &diff_summary, bound, now_ms) else {
            return Ok(());
        };
        let invocation_id = self.next_invocation_id();
        let decision = error.as_ref().map_or(AuditDecision::Allowed, |error| AuditDecision::Denied { code: error.code });
        self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &capability_id, raw_input: input }, decision, None, None, outcome, error.clone(), None, now_ms);
        error.map_or(Ok(()), Err)
    }

    pub fn resolve_approval(&self, session: &SessionHandle, approval_handle: &str, approve: bool, now_ms: u64) -> Result<String, GatewayError> {
        self.policy.resolve_approval(session, approval_handle, approve, now_ms)
    }

    /// ⛩️ Holds a destructive call of a gateway tool behind the same human approval `invoke` uses. An `approval_handle`
    /// only counts when it was decided for this principal and exactly this `diff_summary`.
    pub fn require_human_approval(&self, principal: &AgentPrincipal, session: &SessionHandle, capability: &CapabilityDefinition, diff_summary: serde_json::Value, approval_handle: Option<&str>, now_ms: u64) -> Result<(), GatewayError> {
        let capability_id = capability.id.to_string();
        let bound = approval_handle.filter(|handle| {
            self.handles.resolve(handle, session, now_ms).is_ok_and(|record| record.payload["principalId"] == principal.id.as_str() && record.payload["diffSummary"] == diff_summary)
        });
        let ApprovalGate::Required { approval_handle } = self.policy.gate_approval(principal, capability, diff_summary.clone(), bound, session, now_ms) else {
            return Ok(());
        };
        let (error, outcome) = match self.settle_approval(principal, capability, session, &approval_handle, &diff_summary, now_ms) {
            SettledApproval::Approved => (None, "approved"),
            SettledApproval::Denied { channel, note } => (Some(GatewayError::new(GatewayErrorCode::PermissionDenied, format!("a human denied approval for capability {capability_id} over the {channel} channel")).with_details(serde_json::json!({ "approvalHandle": approval_handle, "channel": channel, "note": note }))), "approval_denied"),
            SettledApproval::Unreachable { details } => (Some(GatewayError::new(GatewayErrorCode::ApprovalRequired, format!("capability {capability_id} requires a human approval that nothing attached to this gateway can give")).with_details(details)), "approval_required"),
            SettledApproval::Cancelled => (Some(GatewayError::new(GatewayErrorCode::Cancelled, format!("the call to capability {capability_id} was cancelled while it awaited a human approval")).with_details(serde_json::json!({ "approvalHandle": approval_handle }))), "cancelled"),
        };
        let invocation_id = self.next_invocation_id();
        let decision = error.as_ref().map_or(AuditDecision::Allowed, |error| AuditDecision::Denied { code: error.code });
        self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id: &capability_id, raw_input: &diff_summary }, decision, None, None, outcome, error.clone(), None, now_ms);
        error.map_or(Ok(()), Err)
    }

    /// ⛩️ Offers the freshly-parked `approval_handle` to the bound [`ApprovalCoordinator`] and, on a
    /// human yes, consumes the gate for THIS invocation: the pending record is decided through the
    /// same `PolicyEngine::resolve_approval` a replayed `approvalHandle` goes through, and the fresh
    /// decided handle is immediately re-gated so the proceed path is the identical code a replay
    /// takes. No coordinator bound, or nothing attached to ask, is `Unreachable` — never a proceed.
    fn settle_approval(&self, principal: &AgentPrincipal, capability: &CapabilityDefinition, session: &SessionHandle, approval_handle: &str, diff_summary: &serde_json::Value, now_ms: u64) -> SettledApproval {
        let Some(coordinator) = self.approval_coordinator() else {
            return SettledApproval::Unreachable {
                details: serde_json::json!({
                    "approvalHandle": approval_handle,
                    "channels": { "elicitation": "no approval coordinator is bound to this gateway", "shell": "no approval coordinator is bound to this gateway" },
                    "remedy": { "en": "This server was built without an approval coordinator and can never ask anyone; start the gateway with `semio-os-mcp stdio` or `http`.", "de": "Dieser Server wurde ohne Freigabe-Koordinator gebaut und kann niemanden fragen; das Gateway mit `semio-os-mcp stdio` oder `http` starten." },
                }),
            };
        };
        let capability_id = capability.id.to_string();
        let request = ApprovalRequest {
            approval_handle,
            capability_id: &capability_id,
            capability_title: &capability.title,
            capability_description: &capability.description,
            artifact_kind: capability.artifact_kind.as_deref(),
            principal_id: &principal.id,
            diff_summary,
        };
        match coordinator.resolve(&request) {
            ApprovalResolution::Approved { channel } => match self.policy.resolve_approval(session, approval_handle, true, now_ms) {
                Ok(decided) => match self.policy.gate_approval(principal, capability, diff_summary.clone(), Some(&decided), session, now_ms) {
                    ApprovalGate::Proceed => SettledApproval::Approved,
                    ApprovalGate::Required { .. } => SettledApproval::Unreachable {
                        details: serde_json::json!({ "approvalHandle": approval_handle, "channel": channel.as_str(), "reason": "the decided approval handle did not satisfy its own gate" }),
                    },
                },
                Err(error) => SettledApproval::Unreachable { details: serde_json::json!({ "approvalHandle": approval_handle, "channel": channel.as_str(), "reason": error.message }) },
            },
            ApprovalResolution::Denied { channel, note } => {
                let _ = self.policy.resolve_approval(session, approval_handle, false, now_ms);
                SettledApproval::Denied { channel: channel.as_str(), note }
            }
            ApprovalResolution::Unreachable { details } => SettledApproval::Unreachable { details },
            ApprovalResolution::Cancelled => {
                let _ = self.policy.resolve_approval(session, approval_handle, false, now_ms);
                SettledApproval::Cancelled
            }
        }
    }
    //#endregion 🔖️ApprovalResolution

    //#region 🔖️Saga
    /// 🪢️ Binds several already-`prepare`d handles (potentially across different instances/artifacts)
    /// into one `txn_` saga handle — `📋️master.md` §3.3 "Multi-provider".
    pub fn transaction_begin(&self, session: &SessionHandle, prepared_handles: &[String], now_ms: u64) -> Result<String, GatewayError> {
        if prepared_handles.is_empty() {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "transaction.begin requires at least one prepared handle"));
        }
        let mut members = Vec::with_capacity(prepared_handles.len());
        for handle in prepared_handles {
            let resolved = self.handles.resolve(handle, session, now_ms)?;
            if resolved.kind != HandleKind::Prepared {
                return Err(GatewayError::new(GatewayErrorCode::InputInvalid, format!("{handle} is not a prepared-action handle")));
            }
            let record: PreparedActionRecord = serde_json::from_value(resolved.payload).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
            if record.deferred.is_some() {
                return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "actions without preview cannot be included in a saga"));
            }
            if FrameworkHistoryAction::from_request(&record.capability_id, &record.input)?.is_some() {
                return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "history actions cannot be compensated by transaction undo. Invoke the prepared action directly."));
            }
            if record.approval_gated {
                return Err(GatewayError::new(GatewayErrorCode::ApprovalRequired, format!("{} needs a human approval, which a saga cannot ask for; invoke the prepared action with action_invoke", record.capability_id)));
            }
            if record.session_run.is_some() && members.iter().any(|member: &SagaMember| member.view_run.is_some()) {
                return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "a saga takes one view-only member, because a view run cannot be undone; invoke the others with action_invoke after the commit"));
            }
            let view_run = record.session_run.map(|view_state| SagaViewRun { input: record.input, view_state });
            if !record.ops.children.is_empty() && members.iter().any(|member: &SagaMember| member.instance == record.instance && !member.ops.children.is_empty()) {
                return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "a saga takes one member with child operations per artifact; invoke the others with action_invoke after the commit"));
            }
            members.push(SagaMember { prepared_handle: handle.clone(), capability_id: record.capability_id, instance: record.instance, ops: record.ops, baseline: record.baseline, view_run });
        }
        let payload = serde_json::to_value(&SagaRecord { members }).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
        Ok(self.handles.mint(HandleKind::Transaction, session.clone(), Attachment::Other { label: "saga".into() }, payload, now_ms))
    }

    pub fn transaction_rollback(&self, session: &SessionHandle, saga_handle: &str, now_ms: u64) -> Result<(), GatewayError> {
        let record = self.handles.resolve(saga_handle, session, now_ms)?;
        if record.kind != HandleKind::Transaction {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "handle is not a saga transaction handle"));
        }
        self.handles.revoke(saga_handle);
        Ok(())
    }

    /// 🪢️ Phase 1: prepare every member in discovery order, rolling back already-prepared members [Design notes](README.md#source-notes-680).
    pub fn transaction_commit(&self, principal: &AgentPrincipal, session: &SessionHandle, saga_handle: &str, now_ms: u64) -> Result<SagaReport, GatewayError> {
        let record = self.handles.resolve(saga_handle, session, now_ms)?;
        if record.kind != HandleKind::Transaction {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "handle is not a saga transaction handle"));
        }
        let saga: SagaRecord = serde_json::from_value(record.payload).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
        let consumed = || GatewayError::new(GatewayErrorCode::InputInvalid, "the saga or one of its prepared actions was already consumed, cancelled or expired");
        if !self.handles.revoke(saga_handle) {
            return Err(consumed());
        }
        if !saga.members.iter().fold(true, |claimed, member| self.handles.revoke(&member.prepared_handle) && claimed) {
            return Err(consumed());
        }
        for member in &saga.members {
            let current = match self.exchange_one(member.instance, AppCommand::ReadHistory)? {
                AppFrame::HistorySnapshot(revision) => revision,
                other => return Err(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from ReadHistory: {other:?}"))),
            };
            if current != member.baseline {
                return Err(GatewayError::new(GatewayErrorCode::RevisionConflict, format!("{} was previewed against a head that moved; prepare it again", member.capability_id)).with_details(serde_json::json!({ "expected": member.baseline, "actual": current })));
            }
        }

        let units = saga_units(&saga.members);
        let mut prepared_txn_ids: Vec<(usize, String)> = Vec::new();
        for (index, unit) in units.iter().enumerate() {
            let origin = MutationOrigin::Agent { principal: principal.id.clone(), invocation_id: format!("{saga_handle}-{index}") };
            match self.transaction_prepare_with_retry(unit.instance, unit.ops.clone(), origin, now_ms) {
                Ok(txn_id) => prepared_txn_ids.push((index, txn_id)),
                Err(error) => {
                    for (rollback_index, txn_id) in prepared_txn_ids.iter().rev() {
                        let _ = self.exchange_one(units[*rollback_index].instance, AppCommand::TransactionRollback { txn_id: txn_id.clone() });
                    }
                    return Err(error);
                }
            }
        }

        let mut committed: Vec<(usize, String, String)> = Vec::new();
        let mut commit_error: Option<GatewayError> = None;
        for (index, txn_id) in prepared_txn_ids.iter().rev() {
            match self.exchange_one(units[*index].instance, AppCommand::TransactionCommit { txn_id: txn_id.clone() }) {
                Ok(AppFrame::TransactionCommitted { edit_id, relay: Some(relay), .. }) if !relay.acknowledged => {
                    commit_error = Some(unacknowledged_relay_error(&edit_id, &relay));
                    committed.push((*index, txn_id.clone(), edit_id));
                    break;
                }
                Ok(AppFrame::TransactionCommitted { edit_id, .. }) => committed.push((*index, txn_id.clone(), edit_id)),
                Ok(other) => {
                    commit_error = Some(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from TransactionCommit: {other:?}")));
                    break;
                }
                Err(error) => {
                    commit_error = Some(error);
                    break;
                }
            }
        }

        if let Some((member, run)) = saga.members.iter().find_map(|member| member.view_run.as_ref().map(|run| (member, run))).filter(|_| commit_error.is_none()) {
            let request = ViewRequest::Run { capability_id: member.capability_id.clone(), input: run.input.clone(), view_state: run.view_state.clone() };
            commit_error = match self.exchange_one(member.instance, AppCommand::View(request)) {
                Ok(AppFrame::View(ViewReply::Ran { .. })) => None,
                Ok(other) => Some(GatewayError::new(GatewayErrorCode::Internal, format!("unexpected frame from the view session: {other:?}"))),
                Err(error) => Some(error),
            };
        }

        if let Some(error) = commit_error {
            let mut compensation_failed = false;
            for (index, txn_id, _edit_id) in &committed {
                if self.exchange_one(units[*index].instance, AppCommand::TransactionUndo { group_id: txn_id.clone() }).is_err() {
                    compensation_failed = true;
                }
            }
            let committed_indices: std::collections::BTreeSet<usize> = committed.iter().map(|(index, ..)| *index).collect();
            for (index, txn_id) in &prepared_txn_ids {
                if !committed_indices.contains(index) {
                    let _ = self.exchange_one(units[*index].instance, AppCommand::TransactionRollback { txn_id: txn_id.clone() });
                }
            }
            if compensation_failed {
                return Err(
                    GatewayError::new(GatewayErrorCode::CompensationFailed, "compensation of already-committed saga members failed; manual recovery required").with_details(serde_json::json!({ "originalError": error.to_tool_error_payload() }))
                );
            }
            return Err(error);
        }

        let artifact_ids = self.artifacts_of(committed.iter().map(|(index, ..)| units[*index].instance)).into_iter().collect();
        let undo_record = UndoRecord {
            undone: false,
            members: committed
                .iter()
                .map(|(index, txn_id, _)| UndoMember::LocalGuestTransaction { instance: units[*index].instance, transaction_id: txn_id.clone() })
                .collect(),
        };
        let undo_token = self.handles.mint(HandleKind::Undo, session.clone(), Attachment::Other { label: "saga".into() }, serde_json::to_value(&undo_record).unwrap_or_default(), now_ms);

        let mut ordered: Vec<(usize, String)> = committed.into_iter().flat_map(|(index, _, edit_id)| units[index].members.iter().map(move |member| (*member, edit_id.clone()))).collect();
        ordered.extend(saga.members.iter().enumerate().filter(|(_, member)| member.view_run.is_some() && member.ops.is_empty()).map(|(index, _)| (index, String::new())));
        ordered.sort_by_key(|(index, _)| *index);
        let members: Vec<SagaMemberResult> =
            ordered.into_iter().map(|(index, edit_id)| SagaMemberResult { prepared_handle: saga.members[index].prepared_handle.clone(), capability_id: saga.members[index].capability_id.clone(), edit_id }).collect();
        Ok(SagaReport { transaction_handle: saga_handle.to_string(), members, undo_token, artifact_ids })
    }
    //#endregion 🔖️Saga

    //#region 🔖️UndoRedo
    /// 🚦️ Claims the token's next direction, so a repeated or concurrent undo or redo runs once.
    fn turn_undo_token(&self, session: &SessionHandle, undo_token: &str, now_ms: u64, redo: bool) -> Result<UndoRecord, GatewayError> {
        let internal = |error: serde_json::Error| GatewayError::new(GatewayErrorCode::Internal, error.to_string());
        self.handles.transition(undo_token, session, now_ms, |record| {
            if record.kind != HandleKind::Undo {
                return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "handle is not an undo handle"));
            }
            let mut undo: UndoRecord = serde_json::from_value(record.payload.clone()).map_err(internal)?;
            if undo.undone != redo {
                let (en, de) = if redo { ("These edits are not undone; there is nothing to redo.", "Diese Änderungen sind nicht zurückgenommen; es gibt nichts wiederherzustellen.") } else { ("These edits are already undone.", "Diese Änderungen sind bereits zurückgenommen.") };
                return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, en).with_details(serde_json::json!({ "reason": if redo { "notUndone" } else { "alreadyUndone" }, "message": { "en": en, "de": de } })));
            }
            undo.undone = !redo;
            record.payload = serde_json::to_value(&undo).map_err(internal)?;
            Ok(undo)
        })
    }

    fn fan_out(&self, session: &SessionHandle, undo_token: &str, now_ms: u64, redo: bool) -> Result<UndoRedoReport, GatewayError> {
        let undo = self.turn_undo_token(session, undo_token, now_ms, redo)?;
        let mut warnings = Vec::new();
        for member in &undo.members {
            let result = match member {
                UndoMember::LocalGuestTransaction { instance, transaction_id } => match self.exchange_one(
                    *instance,
                    if redo { AppCommand::TransactionRedo { group_id: transaction_id.clone() } } else { AppCommand::TransactionUndo { group_id: transaction_id.clone() } },
                ) {
                    Ok(AppFrame::TransactionRedone { group_id }) if redo && group_id == *transaction_id => Ok(()),
                    Ok(AppFrame::TransactionUndone { group_id }) if !redo && group_id == *transaction_id => Ok(()),
                    Ok(frame) => Err((
                        format!("local transaction {transaction_id} on instance {instance}"),
                        GatewayError::new(GatewayErrorCode::Internal, format!("unexpected history frame: {frame:?}")),
                    )),
                    Err(error) => Err((format!("local transaction {transaction_id} on instance {instance}"), error)),
                },
                UndoMember::HubInferenceApproval(remote) if redo => Err((
                    format!("remote approval route {}", remote.route),
                    GatewayError::new(GatewayErrorCode::SideEffectRejected, "remote approval redo requires a new authenticated approval"),
                )),
                UndoMember::HubInferenceApproval(remote) => {
                    let port = self.history_undo_port.lock().expect("history undo port lock poisoned").clone();
                    port.ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, "Hub durable history port is unavailable").retryable())
                        .and_then(|port| port.undo_hub_inference_approval(remote))
                        .map_err(|error| (format!("remote approval route {}", remote.route), error))
                }
            };
            if let Err((label, error)) = result {
                warnings.push(format!("member {label} failed: {}", error.message));
            }
        }
        if !undo.members.is_empty() && warnings.len() == undo.members.len() {
            let _ = self.turn_undo_token(session, undo_token, now_ms, !redo);
            return Err(GatewayError::new(GatewayErrorCode::SideEffectRejected, "undo/redo failed for every member").with_details(serde_json::json!({ "warnings": warnings })));
        }
        let mut artifact_ids = self.artifacts_of(undo.members.iter().filter_map(|member| match member {
            UndoMember::LocalGuestTransaction { instance, .. } => Some(*instance),
            UndoMember::HubInferenceApproval(_) => None,
        }));
        artifact_ids.extend(undo.members.iter().filter_map(|member| match member {
            UndoMember::HubInferenceApproval(remote) => Some(remote.document_id.clone()),
            UndoMember::LocalGuestTransaction { .. } => None,
        }));
        Ok(UndoRedoReport { undo_token: undo_token.to_string(), members: undo.members.len(), warnings, artifact_ids: artifact_ids.into_iter().collect() })
    }

    /// ↩️ `history.undo` — `TransactionUndo{group_id}` fanned to every member this token covers,
    /// best-effort (a per-member failure is a warning, not a hard error, unless EVERY member fails).
    /// The handle stays resolvable afterward (never revoked) so a symmetric `history.redo` can follow.
    pub fn history_undo(&self, session: &SessionHandle, undo_token: &str, now_ms: u64) -> Result<UndoRedoReport, GatewayError> {
        self.fan_out(session, undo_token, now_ms, false)
    }

    pub fn history_redo(&self, session: &SessionHandle, undo_token: &str, now_ms: u64) -> Result<UndoRedoReport, GatewayError> {
        self.fan_out(session, undo_token, now_ms, true)
    }
    //#endregion 🔖️UndoRedo
}

//#endregion 🔖️ActionAdapter

//#region 🧪️Tests
//#endregion 🧪️Tests

/// 🧾️ The warnings the gateway itself wrote stay plain; every other one quotes the editor and travels enveloped.
fn split_warnings(warnings: &[String], revision: Option<&RevisionStamp>, artifact_kind: Option<&str>) -> (Vec<String>, serde_json::Value) {
    const OWN: [&str; 3] = [NO_CHANGE_WARNING, VIEW_SESSION_WARNING, LIVE_REPLACEMENT_WARNING];
    let (own, quoted): (Vec<String>, Vec<String>) = warnings.iter().cloned().partition(|warning| OWN.contains(&warning.as_str()));
    let quoted = if quoted.is_empty() { serde_json::Value::Null } else { untrusted_capability_output(serde_json::json!(quoted), revision, artifact_kind) };
    (own, quoted)
}

/// 🧩️ The one guest transaction of one instance: a guest holds a single pending transaction, so the members on it
/// commit together.
struct SagaUnit {
    instance: u32,
    ops: PreparedOps,
    members: Vec<usize>,
}

/// 🧺️ The members that change something, one unit per instance, operations in the order the members were bound.
fn saga_units(members: &[SagaMember]) -> Vec<SagaUnit> {
    let mut units: Vec<SagaUnit> = Vec::new();
    for (index, member) in members.iter().enumerate().filter(|(_, member)| !member.ops.is_empty()) {
        match units.iter_mut().find(|unit| unit.instance == member.instance) {
            Some(unit) => {
                unit.ops.document.extend(member.ops.document.iter().cloned());
                unit.ops.config.extend(member.ops.config.iter().cloned());
                unit.ops.draft.extend(member.ops.draft.iter().cloned());
                unit.ops.children.extend_from_slice(&member.ops.children);
                unit.members.push(index);
            }
            None => units.push(SagaUnit { instance: member.instance, ops: member.ops.clone(), members: vec![index] }),
        }
    }
    units
}

/// 🪪️ One guest identity: two resolved targets naming the same guest must share one session instance.
fn same_guest(left: &semio_os_mcp_port::channel_port::ActionTarget, right: &semio_os_mcp_port::channel_port::ActionTarget) -> bool {
    left.artifact_ref == right.artifact_ref && left.plugin_id == right.plugin_id && left.app_id == right.app_id && left.mode_id == right.mode_id && left.window_id == right.window_id && left.instance_id == right.instance_id
}

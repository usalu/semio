//! 🏃️ Run handler of inference: the guest run record, the original retained turn and authority, the guest and hub inference runs and the merged run fields. See [`super`].

use super::*;
use semio_os_mcp_schema::schema::{SnapshotContentStamp, UntrustedAuthors, UntrustedProvenance, UntrustedRevision, UntrustedSource, untrusted_content, untrusted_content_sha256};
use semio_os_mcp_dispatch::actions::InferencePermit;
use semio_os_mcp_wire::job_registry::JobStatus;

#[path = "📥️result.rs"]
mod result;
use result::{GuestInferenceRun, completed_guest_run};
pub(crate) use result::inference_run_result_value;

//#region 💡️InferenceJobTools
/// 🎟️ Requested per-call retained limits are data; only the native driver can fund them.
pub(crate) fn inference_retained_policy(grant:&serde_json::Value)->Result<semio_framework_value::RetainedCloneGrant,GatewayError>{
    let invalid=||inference_field_invalid("retainedPolicy","all five explicit retained limits are required within the cross-platform address range");
    let fields=grant.as_object().ok_or_else(invalid)?;
    if fields.len()!=5{return Err(invalid())}
    let axis=|name|fields.get(name).and_then(serde_json::Value::as_u64).and_then(|number|u32::try_from(number).ok()).map(|number|number as usize).ok_or_else(invalid);
    Ok(semio_framework_value::RetainedCloneGrant{maximum_items:axis("maximumItems")?,maximum_copy_bytes:axis("maximumCopyBytes")?,maximum_capacity_bytes:axis("maximumCapacityBytes")?,maximum_release_bytes:axis("maximumReleaseBytes")?,maximum_depth:axis("maximumDepth")?})
}

/// 🧷️ A workspace source identifies only a document-bound run without caller-specific body data.
pub(crate) fn guest_result_can_use_workspace_source(item: &DeclaredInference, arguments: &serde_json::Value) -> bool {
    item.payload.as_ref().and_then(|contract| contract.artifact_binding.as_ref()).is_some() && inference_run_payload_bytes(arguments) == b"{}"
}

/// 🔏️ Binds a guest result to the selected declaration, exact source snapshot and authenticated subject.
pub(crate) fn guest_inference_source(workspace: &HeadlessWorkspace, item: &DeclaredInference, artifact_id: &str, pack: &[u8], children: &[(String, Vec<u8>)], cancelled: impl FnMut() -> bool) -> Result<semio_os_mcp_workspace::inference_facade::GuestInferenceSource, GatewayError> {
    let snapshot = semio_os_mcp_schema::schema::composition_content_stamp(artifact_id, pack, children, cancelled)
        .ok_or_else(|| GatewayError::new(GatewayErrorCode::Cancelled, "inference source observation cancelled"))?;
    let declaration = serde_json::to_value(item).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("could not serialize inference declaration: {error}")))?;
    let hub_subject = match workspace.origin() {
        WorkspaceOrigin::Folder { .. } => None,
        WorkspaceOrigin::Hub { .. } => Some(workspace.hub_inference_subject()?),
    };
    Ok(semio_os_mcp_workspace::inference_facade::GuestInferenceSource { service_id: item.inference_schema.clone(), plugin_id: item.route_plugin_id().to_string(), declaration, snapshot, hub_subject })
}

/// 📋️ Public request data contains no private native source or clock authority.
pub struct InferenceCallRequest<'a>{pub retained_policy:semio_framework_value::RetainedCloneGrant,pub revision:u64,pub document_generation:u64,pub cancellation_id:&'a str,pub work_units:u64,pub maximum_elapsed_milliseconds:u64}

/// 📏️ Admits one request: every value the caller names is checked against its cap, every value it leaves out comes from `defaults`.
pub(crate) fn inference_call_request<'a>(arguments: &'a serde_json::Value, defaults: &InferenceRequestDefaults<'a>) -> Result<InferenceCallRequest<'a>, GatewayError> {
    let integer = |name: &str, default: u64, minimum: u64, maximum: u64| match arguments.get(name) {
        None => Ok(default),
        Some(value) => value.as_u64().filter(|number| (minimum..=maximum).contains(number))
            .ok_or_else(|| inference_field_invalid(name, format!("`{name}` must be an exact unsigned integer from {minimum} to {maximum}"))),
    };
    if arguments.get("turn").is_some() {
        return Err(inference_field_invalid("turn", "private native turn authority is not a public request field"));
    }
    let retained_policy = match arguments.get("retainedPolicy") {
        None => INFERENCE_DEFAULT_RETAINED_POLICY,
        Some(policy) => {
            let requested = inference_retained_policy(policy)?;
            let cap = INFERENCE_MAXIMUM_RETAINED_POLICY;
            if requested.maximum_items > cap.maximum_items || requested.maximum_copy_bytes > cap.maximum_copy_bytes || requested.maximum_capacity_bytes > cap.maximum_capacity_bytes || requested.maximum_release_bytes > cap.maximum_release_bytes || requested.maximum_depth > cap.maximum_depth {
                return Err(inference_field_invalid("retainedPolicy", "a requested retained limit exceeds the server cap"));
            }
            requested
        }
    };
    let cancellation_id = match arguments.get("cancellationId") {
        None => defaults.cancellation_id,
        Some(value) => value.as_str().filter(|value| !value.is_empty()).ok_or_else(|| inference_field_invalid("cancellationId", "a cancellation identity must be a nonempty string"))?,
    };
    Ok(InferenceCallRequest {
        retained_policy,
        cancellation_id,
        revision: integer("revision", defaults.revision, 0, INFERENCE_MAXIMUM_EXACT_INTEGER)?,
        document_generation: integer("documentGeneration", defaults.document_generation, 0, INFERENCE_MAXIMUM_EXACT_INTEGER)?,
        work_units: integer("workUnits", INFERENCE_DEFAULT_WORK_UNITS, 1, INFERENCE_MAXIMUM_WORK_UNITS)?,
        maximum_elapsed_milliseconds: integer("maximumElapsedMilliseconds", INFERENCE_DEFAULT_ELAPSED_MILLISECONDS, 1, INFERENCE_MAXIMUM_ELAPSED_MILLISECONDS)?,
    })
}

/// 🏃️ The one guest engine both `inference_run` and a guest job drive: bind the artifact's document
/// into the request, route it to the service's plugin guest, run it under `cancel`, reporting each
/// step on `job_id`. `Ok(None)` is a run the caller's cancel stopped.
pub(super) fn run_guest_inference(workspace: &Arc<HeadlessWorkspace>, actions: &ActionAdapter, item: &DeclaredInference, artifact_id: Option<&str>, arguments: &serde_json::Value, job_id: &str, cancel: InferenceCancel) -> Result<Option<GuestInferenceRun>, GatewayError> {
    inference_call_request(arguments, &InferenceRequestDefaults::derived(None, job_id))?;
    let jobs = job_registry();
    let binds_artifact = item.payload.as_ref().is_some_and(|contract| contract.artifact_binding.is_some());
    jobs.report_progress(job_id, INFERENCE_BINDING_PROGRESS_START, Some(match artifact_id {
        Some(artifact_id) if binds_artifact => format!("binding artifact `{artifact_id}` into the request body"),
        _ => "no artifact binding declared — the caller's own body travels verbatim".to_string(),
    }));
    let artifact_document = match resolve_inference_artifact_document(workspace, item, artifact_id, arguments.get("at"), job_id, cancel.activation().cancel()) {
        Ok(document) => document,
        Err(_) if jobs.is_cancel_requested(job_id) => return Ok(None),
        Err(error) => return Err(error.with_context(serde_json::json!({ "field": "artifactId" }))),
    };
    let cancelled = || cancel.activation().cancel().is_cancelled_now();
    let source = match (artifact_id, &artifact_document) {
        (Some(artifact_id), Some(document)) => Some(guest_inference_source(workspace, item, artifact_id, &document.pack, &document.children, cancelled)?),
        _ => None,
    };
    let content_stamp = source.as_ref().map(|source| source.snapshot.clone());
    let source = source.filter(|_| guest_result_can_use_workspace_source(item, arguments));
    if let Some(source) = &source {
        workspace.retained_guest_inferences.observe_running(job_id, &source.snapshot);
    }
    let call = inference_call_request(arguments, &InferenceRequestDefaults::derived(content_stamp.as_ref(), job_id))?;
    let activation_job = job_id.to_owned();
    let cancel = cancel.with_activation_report(move |phase, fraction| {
        job_registry().report_progress(&activation_job, 0.25 + 0.1 * phase.at(fraction), Some(format!("activation: {}", phase.id())));
    });
    let command = InferCommand {
        plugin_id: item.route_plugin_id().to_string(),
        artifact_kind: item.artifact_kind.clone(),
        inference_schema: item.inference_schema.clone(),
        revision: call.revision,
        document_generation: call.document_generation,
        retained_policy: call.retained_policy,
        cancellation_id: call.cancellation_id.to_string(),
        work_units: call.work_units,
        maximum_elapsed_milliseconds: call.maximum_elapsed_milliseconds,
        canonical_payload: inference_run_payload_bytes(arguments),
        artifact_id: artifact_id.unwrap_or_default().to_string(),
        artifact_document,
        cancel,
    };
    jobs.report_progress(job_id, 0.25, Some(format!("routing `{}/{}` to `{}`", command.artifact_kind, command.inference_schema, command.plugin_id)));
    if jobs.is_cancel_requested(job_id) {
        return Ok(None);
    }
    let watched = command.cancel.clone();
    let renew = || {
        actions.handles().renew_job(job_id, inference_wall_now_ms());
    };
    let (outcome, stalled) = run_watch::watch_guest_inference(jobs, job_id, &watched, Default::default(), renew, || actions.run_inference(INFERENCE_ROUTED_INSTANCE, command));
    renew();
    match outcome {
        Err(_) if jobs.is_cancel_requested(job_id) => Ok(None),
        Err(_) if stalled => Err(run_watch::inference_stalled(job_id)),
        Err(error) => Err(error),
        Ok(outcome) => {
            Ok(Some(completed_guest_run(outcome, source, content_stamp)?))
        }
    }
}

/// 🪜️ Gives each native inference driver the same stack as the framework's retained-work workers.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn guest_inference_thread(job_id: &str) -> std::thread::Builder {
    std::thread::Builder::new()
        .name(format!("semio-inference-{job_id}"))
        .stack_size(semio_framework_async::WORKER_STACK_BYTES)
}

/// 🚦️ Where one guest inference stands when its caller is answered.
pub(super) enum InferenceRunReply {
    Succeeded { text: String, structured: serde_json::Value },
    Running { text: String, structured: serde_json::Value },
    Cancelled { text: String, structured: serde_json::Value },
}

impl InferenceRunReply {
    /// 🧾️ The structured body every surface answers with.
    pub(super) fn into_parts(self) -> (String, serde_json::Value) {
        match self {
            Self::Succeeded { text, structured } | Self::Running { text, structured } | Self::Cancelled { text, structured } => (text, structured),
        }
    }
}

/// 🪪️ Who a guest run acts for: the adapter that dispatches it and holds its handle table, and the session the handle belongs to.
#[derive(Clone, Copy)]
pub(super) struct InferenceRunOwner<'a> {
    pub actions: &'a Arc<ActionAdapter>,
    pub session: &'a SessionHandle,
}

/// 🧳️ Everything one guest run needs, owned, so it outlives the call that started it.
struct OwnedInferenceRun {
    workspace: Arc<HeadlessWorkspace>,
    actions: Arc<ActionAdapter>,
    service: InferenceService,
    artifact_id: String,
    arguments: serde_json::Value,
    job_id: String,
    handle: String,
    base: serde_json::Value,
    cancel: InferenceCancel,
    _permit: InferencePermit,
}

impl OwnedInferenceRun {
    fn cancelled(&self) -> InferenceRunReply {
        job_registry().mark_cancelled(&self.job_id);
        InferenceRunReply::Cancelled { text: format!("inference job {} was cancelled", self.job_id), structured: merge_inference_run_fields(self.base.clone(), serde_json::json!({ "status": "CANCELLED", "complete": false })) }
    }

    fn failed(&self, error: GatewayError) -> Result<InferenceRunReply, GatewayError> {
        let jobs = job_registry();
        jobs.fail(&self.job_id, error.clone());
        match jobs.snapshot(&self.job_id).map(|snapshot| snapshot.status) {
            Some(JobStatus::Cancelled) => Ok(self.cancelled()),
            Some(JobStatus::Failed) => Err(error),
            _ => Err(GatewayError::new(GatewayErrorCode::Internal, "inference job did not settle its failure")),
        }
    }

    /// 🏁️ Runs the guest and settles the job: its result, its failure or its cancel, and the retained result.
    fn settle(self) -> Result<InferenceRunReply, GatewayError> {
        let jobs = job_registry();
        let item = &self.service.declared;
        match run_guest_inference(&self.workspace, &self.actions, item, Some(&self.artifact_id), &self.arguments, &self.job_id, self.cancel.clone()) {
            Ok(Some(_)) | Err(_) if jobs.is_cancel_requested(&self.job_id) => Ok(self.cancelled()),
            Ok(None) => Ok(self.cancelled()),
            Ok(Some(run)) => {
                let text = format!("`{}` produced {} byte(s) (complete: true)", run.inference_schema, run.payload.as_ref().map_or(0, Vec::len));
                let (cached, structured) = inference_run_success_values(self.base.clone(), &self.handle, run.content_stamp.as_ref(), run.payload.as_deref().and_then(inference_run_result_value), run.payload.as_ref().map_or(0, Vec::len));
                if self.workspace.retained_guest_inferences.settle(run.source, cached, || jobs.succeed(&self.job_id, structured.clone())) {
                    return Ok(InferenceRunReply::Succeeded { text, structured });
                }
                match jobs.snapshot(&self.job_id).map(|snapshot| snapshot.status) {
                    Some(JobStatus::Cancelled) => Ok(self.cancelled()),
                    _ => Err(GatewayError::new(GatewayErrorCode::Internal, "inference job did not settle its success")),
                }
            }
            Err(error) => {
                let field = inference_error_field(&error);
                let error = error.with_context(merge_inference_run_fields(self.base.clone(), serde_json::json!({ "field": field })));
                self.failed(error)
            }
        }
    }
}

/// 🎫️ The session-owned handle of one guest job.
pub(super) fn mint_guest_job_handle(handles: &HandleTable, session: &SessionHandle, service: &InferenceService, artifact_id: &str, job_id: &str) -> String {
    let payload = InferenceJobHandlePayloadV1 { site: InferenceExecutionSiteV1::Guest, service_id: service.service_id().to_string(), artifact_kind: service.declared.artifact_kind.clone(), plugin_id: service.plugin_id().to_string(), document_id: artifact_id.to_string(), job_id: job_id.to_string(), hub: None };
    handles.mint(HandleKind::Job, session.clone(), Attachment::Artifact { artifact_id: artifact_id.to_string() }, serde_json::to_value(&payload).unwrap_or(serde_json::Value::Null), inference_wall_now_ms())
}

/// 📨️ The answer of a run that is still going: the handle `job_get` and `job_cancel` accept.
pub(super) fn running_inference_reply(job_id: &str, handle: &str, base: serde_json::Value) -> InferenceRunReply {
    let progress = job_registry().snapshot(job_id).and_then(|snapshot| snapshot.progress);
    InferenceRunReply::Running {
        text: format!("inference job {job_id} is still running — read it with job_get, stop it with job_cancel"),
        structured: merge_inference_run_fields(base, serde_json::json!({ "status": "RUNNING", "complete": false, "jobHandle": handle, "progress": progress })),
    }
}

/// 🧱️ The fields every answer about one guest run carries.
pub(super) fn inference_run_base(service: &InferenceService, artifact_id: &str, job_id: &str, cancellation_id: &str) -> serde_json::Value {
    serde_json::json!({
        "jobId": job_id,
        "artifactKind": service.declared.artifact_kind,
        "inferenceSchema": service.declared.inference_schema,
        "pluginId": service.declared.route_plugin_id(),
        "cancellationId": cancellation_id,
        "artifactId": artifact_id,
        "site": InferenceExecutionSiteV1::Guest,
    })
}

/// 🚀️ Starts one admitted guest run as a job and waits [`INFERENCE_SHORT_WAIT_MILLISECONDS`] for it: a short run
/// answers directly, a long one answers with its job handle and keeps running.
pub(super) fn start_guest_inference_run(owner: InferenceRunOwner<'_>, workspace: &Arc<HeadlessWorkspace>, service: InferenceService, artifact_id: &str, arguments: &serde_json::Value) -> Result<InferenceRunReply, GatewayError> {
    let permit = owner.actions.admit_inference_run()?;
    let jobs = job_registry();
    let job_id = jobs.begin_worker_owned("inference.run");
    let cancellation_id = inference_call_request(arguments, &InferenceRequestDefaults::derived(None, &job_id))?.cancellation_id.to_string();
    let cancel = InferenceCancel::default();
    let hook = cancel.activation().cancel().clone();
    jobs.bind_cancel(&job_id, move || hook.cancel_now());
    retain_guest_job(&job_id, GuestInferenceJob { service: service.clone(), document_id: artifact_id.to_string(), proposal: None, committed: None, commit_refused: false });
    jobs.report_progress(&job_id, 0.05, Some(format!("checking `{}` against its published payload contract", service.declared.inference_schema)));
    let run = OwnedInferenceRun {
        workspace: Arc::clone(workspace),
        actions: Arc::clone(owner.actions),
        base: inference_run_base(&service, artifact_id, &job_id, &cancellation_id),
        handle: mint_guest_job_handle(owner.actions.handles(), owner.session, &service, artifact_id, &job_id),
        artifact_id: artifact_id.to_string(),
        arguments: arguments.clone(),
        job_id,
        cancel,
        service,
        _permit: permit,
    };
    if let Err(error) = validate_inference_request(&run.service.declared, run.arguments.get("payload").filter(|value| !value.is_null()), Some(artifact_id)) {
        let field = inference_error_field(&error);
        let error = error.with_details(merge_inference_run_fields(run.base.clone(), serde_json::json!({ "field": field })));
        owner.actions.handles().revoke(&run.handle);
        return run.failed(error);
    }
    let handle = run.handle.clone();
    let reply = await_guest_inference(run);
    if !matches!(reply, Ok(InferenceRunReply::Succeeded { .. } | InferenceRunReply::Running { .. })) {
        owner.actions.handles().revoke(&handle);
    }
    reply
}

#[cfg(not(target_arch = "wasm32"))]
fn await_guest_inference(run: OwnedInferenceRun) -> Result<InferenceRunReply, GatewayError> {
    let jobs = job_registry();
    let (job_id, handle, base) = (run.job_id.clone(), run.handle.clone(), run.base.clone());
    let key = guest_result_can_use_workspace_source(&run.service.declared, &run.arguments).then(|| (run.artifact_id.clone(), run.service.declared.inference_schema.clone(), run.service.declared.route_plugin_id().to_string()));
    let workspace = Arc::clone(&run.workspace);
    if let Some(key) = &key {
        workspace.retained_guest_inferences.start_running(key.clone(), &job_id);
    }
    let (sender, receiver) = std::sync::mpsc::channel();
    let thread_job = job_id.clone();
    let spawned = guest_inference_thread(&job_id).spawn(move || {
        worker::run(job_registry(), &thread_job, || {
            let settled = run.settle();
            workspace.retained_guest_inferences.finish_running(&thread_job);
            let _ = sender.send(settled);
        });
        workspace.retained_guest_inferences.finish_running(&thread_job);
    });
    if let Err(error) = spawned {
        let error = GatewayError::new(GatewayErrorCode::Internal, format!("could not start the inference job thread: {error}"));
        jobs.fail(&job_id, error.clone());
        return Err(error);
    }
    match receiver.recv_timeout(std::time::Duration::from_millis(INFERENCE_SHORT_WAIT_MILLISECONDS)) {
        Ok(settled) => settled,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Ok(running_inference_reply(&job_id, &handle, base)),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(GatewayError::new(GatewayErrorCode::Internal, "the inference job thread ended without returning its result")),
    }
}

#[cfg(target_arch = "wasm32")]
fn await_guest_inference(run: OwnedInferenceRun) -> Result<InferenceRunReply, GatewayError> {
    run.settle()
}

/// 📄️ An inference answer with every oversized member moved to pages the asking session can read.
pub(super) fn paged_inference_answer(session: &SessionHandle, mut answer: serde_json::Value) -> serde_json::Value {
    semio_os_mcp_wire::paged_result::paged_results().page_members(&session.0, &mut answer);
    answer
}

/// 💡️ Runs one declared inference — the sibling of [`inference_submit_handler`] that answers directly when the run is short.
pub(super) fn inference_run_handler(context: &InferenceToolContext<'_>, arguments: serde_json::Value) -> CallToolResult {
    if let Err(error) = authorize_inference(context.policy(), context.principal, &inference_run_capability()) {
        return CallToolResult::tool_error(&error);
    }
    let Some(requested_artifact) = arguments.get("artifactId").and_then(serde_json::Value::as_str) else {
        return CallToolResult::tool_error(&inference_input_invalid("artifactId is required"));
    };
    let Some(inference_schema) = arguments.get("inferenceSchema").and_then(serde_json::Value::as_str) else {
        return CallToolResult::tool_error(&inference_input_invalid("inferenceSchema is required"));
    };
    let workspace = match context.workspace("inference_run") {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let service = match resolve_document_inference_service(workspace, requested_artifact, Some(inference_schema), arguments.get("pluginId").and_then(serde_json::Value::as_str)) {
        Ok(service) => service,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    if service.site == InferenceExecutionSiteV1::Hub {
        return run_hub_inference(context, workspace, service, requested_artifact, &arguments);
    }
    if let Err(error) = inference_call_request(&arguments, &InferenceRequestDefaults::derived(None, "unstarted")) {
        return CallToolResult::tool_error(&error);
    }
    match start_guest_inference_run(InferenceRunOwner { actions: context.actions, session: &context.session }, workspace, service, requested_artifact, &arguments) {
        Ok(reply) => {
            let (text, structured) = reply.into_parts();
            CallToolResult::ok(vec![ContentBlock::Text { text }], Some(paged_inference_answer(&context.session, structured)))
        }
        Err(error) => CallToolResult::tool_error(&error),
    }
}

/// ⏳️ How often `inference_run` re-reads a hub-executed job's events while it follows it.
const HUB_INFERENCE_RUN_POLL_MS: u64 = 200;

/// 🌎️ `inference_run` on a hub-executed service: submit, then follow the job's events until the hub
/// reports it terminal or offering a proposal, within the job's own lifetime.
fn run_hub_inference(context: &InferenceToolContext<'_>, workspace: &Arc<HeadlessWorkspace>, service: InferenceService, document_id: &str, arguments: &serde_json::Value) -> CallToolResult {
    let followed = (|| {
        let (_, submitted) = submit_hub_job(context, workspace, service.clone(), document_id, arguments)?;
        let handle = submitted.get("jobHandle").and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
        let payload = context.job(workspace, &handle)?;
        let hub = hub_scope_route(&payload)?;
        let deadline = semio_framework_async::awake_instant() + std::time::Duration::from_millis(arguments.get("lifetimeMs").and_then(serde_json::Value::as_u64).unwrap_or(INFERENCE_JOB_MAX_LIFETIME_MS));
        loop {
            let page = hub_events_page(&service, document_id, &workspace.read_hub_inference_job_events(document_id, &hub.route, &payload.job_id, 0)?);
            let settled = !matches!(page.state, InferenceJobStateV1::Accepted | InferenceJobStateV1::Running);
            if settled || semio_framework_async::awake_instant() >= deadline {
                let status = match page.state {
                    InferenceJobStateV1::Succeeded => "SUCCEEDED",
                    InferenceJobStateV1::Cancelled => "CANCELLED",
                    InferenceJobStateV1::Failed => "FAILED",
                    InferenceJobStateV1::Accepted | InferenceJobStateV1::Running => "RUNNING",
                };
                return Ok((page_text(&page), serde_json::json!({ "jobId": page.job_id, "status": status, "artifactKind": service.declared.artifact_kind, "inferenceSchema": service.service_id(), "pluginId": service.plugin_id(), "artifactId": document_id, "site": InferenceExecutionSiteV1::Hub, "jobHandle": handle, "job": page_value(&page) })));
            }
            std::thread::sleep(std::time::Duration::from_millis(HUB_INFERENCE_RUN_POLL_MS));
        }
    })();
    match followed {
        Ok((text, structured)) => job_reply(text, structured),
        Err(error) => CallToolResult::tool_error(&error),
    }
}

/// 🧩️ Folds the terminal fields onto the invariant ones — one object, built once, so the tool reply
/// and the job registry's own retained result are literally the same value.
fn merge_inference_run_fields(mut base: serde_json::Value, extra: serde_json::Value) -> serde_json::Value {
    if let (Some(base_map), Some(extra_map)) = (base.as_object_mut(), extra.as_object()) {
        for (key, value) in extra_map {
            base_map.insert(key.clone(), value.clone());
        }
    }
    base
}

/// 🎁️ A computed value is derived from the document, so it travels enveloped, naming the document it was computed from:
/// `source` carries the `artifactId` and `artifactKind` of the run.
pub(super) fn untrusted_inference_value(source: &serde_json::Value, content_stamp: Option<&SnapshotContentStamp>, value: serde_json::Value) -> serde_json::Value {
    let text = |name: &str| source[name].as_str().map(str::to_string);
    let content_sha256 = content_stamp.map_or_else(|| untrusted_content_sha256(&[value.to_string().as_bytes()]), |stamp| stamp.content_sha256.clone());
    untrusted_content(&UntrustedProvenance { source: UntrustedSource::CapabilityOutput, artifact_id: text("artifactId"), artifact_kind: text("artifactKind"), space_id: None, revision: UntrustedRevision { content_sha256, head_edit_id: None, commit_seq: None }, authors: UntrustedAuthors::Unattributed }, value)
}

/// 🧾️ Keeps the session-owned handle out of the workspace-shared inference cache.
fn inference_run_success_values(base: serde_json::Value, handle: &str, content_stamp: Option<&SnapshotContentStamp>, payload: Option<serde_json::Value>, bytes: usize) -> (serde_json::Value, serde_json::Value) {
    let untrusted = payload.map(|payload| untrusted_inference_value(&base, content_stamp, payload));
    let mut cached = merge_inference_run_fields(base, serde_json::json!({ "status": "SUCCEEDED", "complete": true, "untrusted": untrusted, "payloadBytes": bytes }));
    if let Some(stamp) = content_stamp {
        cached["contentStamp"] = serde_json::json!(stamp);
    }
    let reply = merge_inference_run_fields(cached.clone(), serde_json::json!({ "jobHandle": handle }));
    (cached, reply)
}

#[cfg(test)]
mod owned_result_tests {
    #[test]
    fn workspace_cache_never_publishes_the_session_handle() {
        let (cached, reply) = super::inference_run_success_values(serde_json::json!({"jobId":"job-internal"}), "job-handle", None, Some(serde_json::json!({"answer":42})), 13);
        assert!(cached.get("jobHandle").is_none());
        assert_eq!(reply["jobHandle"], "job-handle");
        assert_eq!(cached["untrusted"], reply["untrusted"]);
        assert_eq!(reply["untrusted"]["content"]["answer"], 42);
        assert!(reply.get("payload").is_none());
        assert_eq!(cached["jobId"], reply["jobId"]);
    }
}

/// 📈️ The span of `inference_run`'s job progress its artifact binding reports into, between the
/// binding row and routing.
pub(super) const INFERENCE_BINDING_PROGRESS_START: f64 = 0.15;

pub(super) const INFERENCE_BINDING_PROGRESS_SPAN: f64 = 0.1;

/// 🔢️ `RoutingArtifactChannel` resolves an inference's plugin from the command's own `pluginId`, so
/// the `instance` slot the mutation protocol encodes carries no meaning here — a fixed, documented
/// zero rather than a fabricated per-capability slot.
const INFERENCE_ROUTED_INSTANCE: u32 = FIRST_ROUTE_SLOT;
//#endregion 💡️InferenceJobTools

#[cfg(test)]
mod retained_source_tests {
    use super::*;

    #[test]
    fn retained_workspace_source_requires_binding_and_empty_body() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("retained-source-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let item = DeclaredInference {
                owner: "owner".into(), artifact_kind: "kind".into(), artifact_schema: "schema".into(), artifact_schema_version: 1,
                inference_schema: "service".into(), inference_schema_version: 1, algorithm_version: 1, policy_version: 1, contributor: "plugin".into(), depends_on: Vec::new(),
                payload: Some(semio_framework::InferencePayloadContract { payload_schema_id: "request".into(), input_schema: "{}".into(), output_schema: "{}".into(), progress_unit: "units".into(),
                    artifact_binding: row["binding"].as_bool().unwrap().then(|| semio_framework::InferenceArtifactBinding { field: String::new(), encoding: semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER.into(), required: true }), commit: None }),
            };
            assert_eq!(guest_result_can_use_workspace_source(&item, &row["arguments"]), row["eligible"].as_bool().unwrap());
        }
    }
}

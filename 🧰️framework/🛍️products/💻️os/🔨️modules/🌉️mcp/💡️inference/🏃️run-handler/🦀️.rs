//! 🏃️ Run handler of inference: the guest run record, the original retained turn and authority, the guest and hub inference runs and the merged run fields. See [`super`].

use super::*;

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

/// 🔏️ Binds a guest result to the selected declaration, exact source pair and authenticated subject.
pub(crate) fn guest_inference_source(workspace: &HeadlessWorkspace, item: &DeclaredInference, artifact_id: &str, pack: &[u8], spr: &[u8], cancelled: impl FnMut() -> bool) -> Result<semio_os_mcp_workspace::inference_facade::GuestInferenceSource, GatewayError> {
    let snapshot = semio_os_mcp_schema::schema::snapshot_content_stamp(artifact_id, pack, spr, cancelled)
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

/// 📏️ Validates explicit caller bounds before a native driver admits the inference.
pub(crate) fn inference_call_request(arguments: &serde_json::Value) -> Result<InferenceCallRequest<'_>, GatewayError> {
    let integer = |value: &serde_json::Value, name: &str, minimum: u64| value.get(name)
        .and_then(serde_json::Value::as_u64)
        .filter(|number| *number >= minimum && *number <= 9007199254740991)
        .ok_or_else(|| inference_field_invalid(name, "an explicit exact unsigned JSON identity or work bound is required"));
    if arguments.get("turn").is_some() {
        return Err(inference_field_invalid("turn", "private native turn authority is not a public request field"));
    }
    let policy = arguments.get("retainedPolicy").ok_or_else(|| inference_field_invalid("retainedPolicy", "an explicit requested call policy is required"))?;
    let retained_policy = inference_retained_policy(policy)
        .map_err(|_| inference_field_invalid("retainedPolicy", "all five explicit requested call limits are required"))?;
    let work_units = integer(arguments, "workUnits", 1)?;
    let cancellation_id = arguments.get("cancellationId").and_then(serde_json::Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| inference_field_invalid("cancellationId", "an explicit nonempty cancellation identity is required"))?;
    Ok(InferenceCallRequest {
        retained_policy, revision: integer(arguments, "revision", 0)?, document_generation: integer(arguments, "documentGeneration", 0)?, cancellation_id,
        work_units, maximum_elapsed_milliseconds: integer(arguments, "maximumElapsedMilliseconds", 1)?,
    })
}

/// 🏃️ The one guest engine both `inference_run` and a guest job drive: bind the artifact's document
/// into the request, route it to the service's plugin guest, run it under `cancel`, reporting each
/// step on `job_id`. `Ok(None)` is a run the caller's cancel stopped.
pub(super) fn run_guest_inference(workspace: &Arc<HeadlessWorkspace>, actions: &ActionAdapter, item: &DeclaredInference, artifact_id: Option<&str>, arguments: &serde_json::Value, job_id: &str, cancel: InferenceCancel) -> Result<Option<GuestInferenceRun>, GatewayError> {
    let call=inference_call_request(arguments)?;
    let jobs = job_registry();
    let binds_artifact = item.payload.as_ref().is_some_and(|contract| contract.artifact_binding.is_some());
    jobs.report_progress(job_id, INFERENCE_BINDING_PROGRESS_START, Some(match artifact_id {
        Some(artifact_id) if binds_artifact => format!("binding artifact `{artifact_id}` into the request body"),
        _ => "no artifact binding declared — the caller's own body travels verbatim".to_string(),
    }));
    let artifact_document = match resolve_inference_artifact_document(workspace, item, artifact_id, job_id, cancel.activation().cancel()) {
        Ok(document) => document,
        Err(_) if jobs.is_cancel_requested(job_id) => return Ok(None),
        Err(error) => return Err(error.with_context(serde_json::json!({ "field": "artifactId" }))),
    };
    let source = if let Some(artifact_id) = artifact_id.filter(|_| guest_result_can_use_workspace_source(item, arguments)) {
        let cancelled = || cancel.activation().cancel().is_cancelled_now();
        if let Some(document) = &artifact_document {
            Some(guest_inference_source(workspace, item, artifact_id, &document.pack, &document.spr, cancelled)?)
        } else { None }
    } else {
        None
    };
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
    match actions.run_inference(INFERENCE_ROUTED_INSTANCE, command) {
        Err(_) if jobs.is_cancel_requested(job_id) => Ok(None),
        Err(error) => Err(error),
        Ok(outcome) => {
            Ok(Some(completed_guest_run(outcome, source)?))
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

/// 💡️ Runs one declared inference to completion in a single call — the synchronous sibling of [Design notes](README.md#source-notes-89).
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
    let item = service.declared.clone();
    let caller_payload = arguments.get("payload").filter(|value| !value.is_null());
    let authority=match inference_call_request(&arguments){Ok(authority)=>authority,Err(error)=>return CallToolResult::tool_error(&error)};
    let cancellation_id=authority.cancellation_id;
    let cancel = InferenceCancel::default();

    let jobs = job_registry();
    let job_id = jobs.begin_worker_owned("inference.run");
    let base = serde_json::json!({
        "jobId": job_id,
        "artifactKind": item.artifact_kind,
        "inferenceSchema": item.inference_schema,
        "pluginId": item.route_plugin_id(),
        "cancellationId": cancellation_id,
        "artifactId": requested_artifact,
        "site": InferenceExecutionSiteV1::Guest,
    });
    let hook = cancel.activation().cancel().clone();
    jobs.bind_cancel(&job_id, move || hook.cancel_now());
    jobs.report_progress(&job_id, 0.05, Some(format!("checking `{}` against its published payload contract", item.inference_schema)));
    let cancelled = |job_id: &str, base: serde_json::Value| {
        jobs.mark_cancelled(job_id);
        CallToolResult::ok(vec![ContentBlock::Text { text: format!("inference job {job_id} was cancelled") }], Some(merge_inference_run_fields(base, serde_json::json!({ "status": "CANCELLED", "complete": false }))))
    };
    let finish_error = |error: GatewayError, base: serde_json::Value| {
        jobs.fail(&job_id, error.clone());
        match jobs.snapshot(&job_id).map(|snapshot| snapshot.status) {
            Some(semio_os_mcp_wire::job_registry::JobStatus::Cancelled) => cancelled(&job_id, base),
            Some(semio_os_mcp_wire::job_registry::JobStatus::Failed) => CallToolResult::tool_error(&error),
            _ => CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::Internal, "inference job did not settle its failure")),
        }
    };
    if let Err(error) = validate_inference_request(&item, caller_payload, Some(requested_artifact)) {
        let field = inference_error_field(&error);
        let error = error.with_details(merge_inference_run_fields(base.clone(), serde_json::json!({ "field": field })));
        return finish_error(error, base);
    }
    let actions = context.actions.as_ref();
    let run = || run_guest_inference(workspace, actions, &item, Some(requested_artifact), &arguments, &job_id, cancel);
    #[cfg(not(target_arch = "wasm32"))]
    let run = std::thread::scope(|scope| {
        let worker = guest_inference_thread(&job_id).spawn_scoped(scope, run).map_err(|error| {
            GatewayError::new(GatewayErrorCode::Internal, format!("could not start the inference job thread: {error}"))
        })?;
        worker.join().map_err(|_| GatewayError::new(GatewayErrorCode::Internal, "the inference job thread ended without returning its result"))?
    });
    #[cfg(target_arch = "wasm32")]
    let run = run();
    match run {
        Ok(Some(_)) | Err(_) if jobs.is_cancel_requested(&job_id) => cancelled(&job_id, base),
        Ok(None) => cancelled(&job_id, base),
        Ok(Some(run)) => {
            let payload = InferenceJobHandlePayloadV1 { site: InferenceExecutionSiteV1::Guest, service_id: service.service_id().to_string(), artifact_kind: item.artifact_kind.clone(), plugin_id: service.plugin_id().to_string(), document_id: requested_artifact.to_string(), job_id: job_id.clone(), hub: None };
            let handle = context.handles().mint(HandleKind::Job, context.session.clone(), Attachment::Artifact { artifact_id: requested_artifact.to_string() }, serde_json::to_value(&payload).unwrap_or(serde_json::Value::Null), inference_wall_now_ms());
            let (cached, structured) = inference_run_success_values(base.clone(), &handle, run.payload.as_deref().and_then(inference_run_result_value), run.payload.as_ref().map_or(0, Vec::len));
            if !workspace.retained_guest_inferences.settle(run.source, cached, || jobs.succeed(&job_id, structured.clone())) {
                context.handles().revoke(&handle);
                return match jobs.snapshot(&job_id).map(|snapshot| snapshot.status) {
                    Some(semio_os_mcp_wire::job_registry::JobStatus::Cancelled) => cancelled(&job_id, base),
                    _ => CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::Internal, "inference job did not settle its success")),
                };
            }
            CallToolResult::ok(vec![ContentBlock::Text { text: format!("`{}` produced {} byte(s) (complete: true)", run.inference_schema, run.payload.as_ref().map_or(0,Vec::len)) }], Some(structured))
        }
        Err(error) => {
            let field = inference_error_field(&error);
            let error = error.with_context(merge_inference_run_fields(base.clone(), serde_json::json!({ "field": field })));
            finish_error(error, base)
        }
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
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(arguments.get("lifetimeMs").and_then(serde_json::Value::as_u64).unwrap_or(INFERENCE_JOB_MAX_LIFETIME_MS));
        loop {
            let page = hub_events_page(&service, document_id, &workspace.read_hub_inference_job_events(document_id, &hub.route, &payload.job_id, 0)?);
            let settled = !matches!(page.state, InferenceJobStateV1::Accepted | InferenceJobStateV1::Running);
            if settled || std::time::Instant::now() >= deadline {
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

/// 🧾️ Keeps the session-owned handle out of the workspace-shared inference cache.
fn inference_run_success_values(base: serde_json::Value, handle: &str, payload: Option<serde_json::Value>, bytes: usize) -> (serde_json::Value, serde_json::Value) {
    let cached = merge_inference_run_fields(base, serde_json::json!({ "status": "SUCCEEDED", "complete": true, "payload": payload, "payloadBytes": bytes }));
    let reply = merge_inference_run_fields(cached.clone(), serde_json::json!({ "jobHandle": handle }));
    (cached, reply)
}

#[cfg(test)]
mod owned_result_tests {
    #[test]
    fn workspace_cache_never_publishes_the_session_handle() {
        let (cached, reply) = super::inference_run_success_values(serde_json::json!({"jobId":"job-internal"}), "job-handle", Some(serde_json::json!({"answer":42})), 13);
        assert!(cached.get("jobHandle").is_none());
        assert_eq!(reply["jobHandle"], "job-handle");
        assert_eq!(cached["payload"], reply["payload"]);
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
                    artifact_binding: row["binding"].as_bool().unwrap().then(|| semio_framework::InferenceArtifactBinding { field: "document".into(), encoding: semio_framework::INFERENCE_ARTIFACT_PACK_BASE64.into(), required: true }), commit: None }),
            };
            assert_eq!(guest_result_can_use_workspace_source(&item, &row["arguments"]), row["eligible"].as_bool().unwrap());
        }
    }
}

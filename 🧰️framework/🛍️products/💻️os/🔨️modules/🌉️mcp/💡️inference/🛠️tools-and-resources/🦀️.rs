//! 🛠️ Tools and resources of inference: the list and get handlers, tool registration and the inference resources. See [`super`].

use super::*;

//#region 🔖️Tools
pub(super) fn workspace_binding_required(what: &str) -> GatewayError {
    GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("`{what}` needs a live workspace — bind one with `--folder <path>` or `--hub <url> --space <id>`")).with_details(serde_json::json!({ "bindWith": ["--folder", "--hub"] })).retryable()
}

const INFERENCE_PAGE_DEFAULT: usize = 20;

const INFERENCE_PAGE_MAX: usize = 100;

/// 📄️ One page of declared services. The full payload contract (input and output schema text) rides when the call is narrowed
/// to one artifact or one service, and in the roster-wide listing only for a service that takes caller input.
fn declared_page(mut declared: Vec<DeclaredInference>, arguments: &serde_json::Value, narrowed: bool) -> Result<(Vec<DeclaredInference>, usize, Option<String>), GatewayError> {
    let window = page_window(arguments, INFERENCE_PAGE_DEFAULT, INFERENCE_PAGE_MAX)?;
    let total = declared.len();
    let mut rows: Vec<DeclaredInference> = declared.drain(..).skip(window.offset).take(window.size).collect();
    if !narrowed {
        rows.iter_mut().filter(|row| !row.payload.as_ref().is_some_and(contract_takes_caller_input)).for_each(|row| row.payload = None);
    }
    Ok((rows, total, window.next_cursor(total)))
}

fn inference_list_handler(workspace: Option<&Arc<HeadlessWorkspace>>, arguments: serde_json::Value) -> CallToolResult {
    let Some(workspace) = workspace else {
        return CallToolResult::tool_error(&workspace_binding_required("inference_list"));
    };
    let service = arguments.get("inferenceSchema").and_then(serde_json::Value::as_str);
    let artifact_id = arguments.get("artifactId").and_then(serde_json::Value::as_str);
    let listed = match artifact_id {
        Some(artifact_id) => declared_inferences_for_artifact(workspace, artifact_id).map(|(schema, declared)| (Some(schema), declared)),
        None => declared_inferences_for_workspace(workspace).map(|declared| (None, declared)),
    };
    let (kind, declared) = match listed {
        Ok(listed) => listed,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let declared: Vec<DeclaredInference> = declared.into_iter().filter(|item| service.is_none_or(|service| item.inference_schema == service)).collect();
    let (rows, total, next_cursor) = match declared_page(declared, &arguments, artifact_id.is_some() || service.is_some()) {
        Ok(page) => page,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let text = match artifact_id {
        Some(artifact_id) => format!("{} of {total} declared inference(s) for {artifact_id}", rows.len()),
        None => format!("{} of {total} declared inference(s) in this workspace", rows.len()),
    };
    let mut structured = serde_json::json!({ "declared": rows, "total": total, "nextCursor": next_cursor });
    if let (Some(artifact_id), Some(kind)) = (artifact_id, kind) {
        structured["artifactId"] = serde_json::json!(artifact_id);
        structured["artifactKind"] = serde_json::json!(kind);
    }
    CallToolResult::ok(vec![ContentBlock::Text { text }], Some(structured))
}

fn request_cancel_token() -> (semio_framework_async::CancelToken, Option<semio_os_mcp_wire::notify::RequestCancellationWatch>) {
    let cancel = semio_framework_async::CancelToken::root_now();
    let mut watch = semio_os_mcp_wire::notify::active_request_cancellation_watch();
    if semio_os_mcp_wire::notify::active_request_cancel_requested() { cancel.cancel_now(); }
    if let Some(watch) = watch.as_mut() {
        use std::future::Future;
        struct CancelWake(semio_framework_async::CancelToken);
        impl std::task::Wake for CancelWake {
            fn wake(self: Arc<Self>) { self.0.cancel_now(); }
            fn wake_by_ref(self: &Arc<Self>) { self.0.cancel_now(); }
        }
        let waker = std::task::Waker::from(Arc::new(CancelWake(cancel.clone())));
        if std::pin::Pin::new(watch).poll(&mut std::task::Context::from_waker(&waker)).is_ready() { cancel.cancel_now(); }
    }
    (cancel, watch)
}

fn read_retained_guest_inference(workspace: &Arc<HeadlessWorkspace>, item: &DeclaredInference, artifact_id: &str, at: Option<&serde_json::Value>) -> Result<Option<serde_json::Value>, GatewayError> {
    if !workspace.retained_guest_inferences.has_candidate(artifact_id, &item.inference_schema, item.route_plugin_id()) {
        return Ok(None);
    }
    Ok(current_guest_inference_source(workspace, item, artifact_id, at)?.and_then(|source| workspace.retained_guest_inferences.read(&source)))
}

/// 🔏️ The source identity of the artifact as it is now, or as it was at `at`; `None` when it has no readable document.
fn current_guest_inference_source(workspace: &Arc<HeadlessWorkspace>, item: &DeclaredInference, artifact_id: &str, at: Option<&serde_json::Value>) -> Result<Option<semio_os_mcp_workspace::inference_facade::GuestInferenceSource>, GatewayError> {
    let (cancel, _watch) = request_cancel_token();
    let scope = ActivationScope::new(cancel.clone(), |_, _| {});
    let Some(document) = workspace.bind_artifact_composition_cancellably(artifact_id, at.cloned(), scope)? else { return Ok(None) };
    guest_inference_source(workspace, item, artifact_id, &document.pack, &document.children, || cancel.is_cancelled_now() || semio_os_mcp_wire::notify::active_request_cancel_requested()).map(Some)
}

/// 🔐️ Starting a computation needs what `inference_run` needs, whichever tool or resource asks for the value; reading a
/// retained result does not.
pub(super) fn authorize_computing(principal: Option<&AgentPrincipal>) -> Result<(), GatewayError> {
    let principal = principal.ok_or_else(|| GatewayError::new(GatewayErrorCode::PermissionDenied, "no principal is bound to compute an inference for"))?;
    authorize_capability_scopes(principal, &inference_run_capability())
}

/// 🔍️ The value of one guest inference over the artifact as it is now: the retained result of exactly this content, else the
/// job already computing it, else a fresh run under server budgets. Reading never changes the artifact or its history.
fn read_or_compute_guest_inference(owner: InferenceRunOwner<'_>, principal: Option<&AgentPrincipal>, workspace: &Arc<HeadlessWorkspace>, service: InferenceService, artifact_id: &str, arguments: &serde_json::Value) -> Result<(String, serde_json::Value), GatewayError> {
    let item = &service.declared;
    let text = format!("`{}` on {artifact_id}", item.inference_schema);
    if let Some(result) = read_retained_guest_inference(workspace, item, artifact_id, arguments.get("at"))? {
        return Ok((format!("retained result of {text}"), result));
    }
    if let Some((job_id, observed)) = workspace.retained_guest_inferences.running(artifact_id, &item.inference_schema, item.route_plugin_id()) {
        let unchanged = match &observed {
            Some(observed) => current_guest_inference_source(workspace, item, artifact_id, arguments.get("at"))?.is_some_and(|source| source.snapshot == *observed),
            None => true,
        };
        if unchanged {
            let handle = mint_guest_job_handle(owner.actions.handles(), owner.session, &service, artifact_id, &job_id);
            let base = inference_run_base(&service, artifact_id, &job_id, &job_id);
            return Ok(running_inference_reply(&job_id, &handle, base).into_parts());
        }
    }
    authorize_computing(principal)?;
    validate_inference_read(item, artifact_id)?;
    start_guest_inference_run(owner, workspace, service, artifact_id, arguments).map(InferenceRunReply::into_parts)
}

/// 🧭️ The guest service `inference_schema` names on the stored artifact's own kind.
fn readable_inference_service(workspace: &Arc<HeadlessWorkspace>, artifact_id: &str, inference_schema: &str, plugin_id: Option<&str>) -> Result<InferenceService, GatewayError> {
    let (schema, declared) = declared_inferences_for_artifact(workspace, artifact_id)?;
    select_inference_service(&declared, &[], &schema, Some(inference_schema), plugin_id)
}

pub(super) fn inference_get_handler(context: &InferenceToolContext<'_>, arguments: serde_json::Value) -> CallToolResult {
    let workspace = match context.workspace("inference_get") {
        Ok(workspace) => workspace,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let read = (|| {
        authorize_inference(context.policy(), context.principal, &inference_get_capability())?;
        let artifact_id = arguments.get("artifactId").and_then(serde_json::Value::as_str).ok_or_else(|| inference_input_invalid("artifactId is required"))?;
        let inference_schema = arguments.get("inferenceSchema").and_then(serde_json::Value::as_str).ok_or_else(|| inference_input_invalid("inferenceSchema is required"))?;
        let service = readable_inference_service(workspace, artifact_id, inference_schema, arguments.get("pluginId").and_then(serde_json::Value::as_str))?;
        if let Some(outcome) = arguments.get("at").is_none().then(|| hub_inference_read(workspace, Some(context.principal), artifact_id, inference_schema, Some(service.declared.route_plugin_id()))).flatten() {
            return outcome.map(|body| (format!("hub inference job for `{inference_schema}` on {artifact_id}"), body));
        }
        read_or_compute_guest_inference(InferenceRunOwner { actions: context.actions, session: &context.session }, Some(context.principal), workspace, service, artifact_id, &arguments)
    })();
    match read {
        Ok((text, structured)) => CallToolResult::ok(vec![ContentBlock::Text { text }], Some(paged_inference_answer(&context.session, structured))),
        Err(error) => CallToolResult::tool_error(&error),
    }
}

/// 💡️ Registers `inference_list` — present in `tools/list` regardless of tier; only its RESULT
/// varies by whether `workspace` is bound. `inference_get` computes, so it registers with the
/// execution tools in [`register_inference_job_tools`].
pub fn register_inference_tools(registry: &mut InMemoryToolRegistry, workspace: Option<Arc<HeadlessWorkspace>>) {
    let list_capability = inference_list_capability();
    let list_tool = tool_from_capability(&list_capability, "inference_list");
    registry.register(list_tool, move |arguments| inference_list_handler(workspace.as_ref(), arguments)).expect("inference_list is a valid tool name");
}
//#endregion 🔖️Tools

//#region 🔖️Resources
/// 💡️ The `semio://artifact/{id}/inference…` resources this facet answers; `None` when `uri` is not
/// one of ours (so the composing registry falls through to the next facet), `Some(Err(NOT_FOUND))`
/// for a URI that IS clearly ours but malformed (empty artifact id, empty/nested field segment).
pub fn read_inference_resource(uri: &str, workspace: Option<&Arc<HeadlessWorkspace>>, session: Option<&SessionHandle>, principal: Option<&AgentPrincipal>) -> Option<Result<Vec<ResourceContent>, GatewayError>> {
    let rest = uri.strip_prefix("semio://artifact/")?;
    let (artifact_id, sub) = rest.split_once('/')?;
    if sub != "inference" && !sub.starts_with("inference/") {
        return None;
    }
    if artifact_id.is_empty() {
        return Some(Err(GatewayError::new(GatewayErrorCode::NotFound, format!("malformed inference resource uri: {uri}"))));
    }
    if !semio_os_mcp_schema::schema::is_artifact_id(artifact_id) {
        return Some(Err(semio_os_mcp_schema::schema::invalid_artifact_id(artifact_id)));
    }
    let field = match sub.strip_prefix("inference/") {
        None => None,
        Some(field) if !field.is_empty() && !field.contains('/') => Some(field),
        Some(_) => return Some(Err(GatewayError::new(GatewayErrorCode::NotFound, format!("malformed inference resource uri: {uri}")))),
    };
    let Some(workspace) = workspace else {
        return Some(Err(workspace_binding_required(uri)));
    };
    Some(match declared_inferences_for_artifact(workspace, artifact_id) {
        Err(error) => Err(error),
        Ok((schema, declared)) => match field {
            None => {
                let body = serde_json::json!({ "artifactId": artifact_id, "artifactKind": schema, "declared": declared });
                Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }])
            }
            Some(field) => select_inference_service(&declared, &[], &schema, Some(field), None).and_then(|service| {
                let body = match hub_inference_read(workspace, principal, artifact_id, field, Some(service.declared.route_plugin_id())) {
                    Some(outcome) => outcome?,
                    None => compute_inference_resource(workspace, session, principal, service, artifact_id)?,
                };
                let body = match session {
                    Some(session) => paged_inference_answer(session, body),
                    None => body,
                };
                Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }])
            }),
        },
    })
}

/// 🧮️ A resource read computes exactly like `inference_get`; without a bound adapter and session it can only answer what is retained.
fn compute_inference_resource(workspace: &Arc<HeadlessWorkspace>, session: Option<&SessionHandle>, principal: Option<&AgentPrincipal>, service: InferenceService, artifact_id: &str) -> Result<serde_json::Value, GatewayError> {
    #[cfg(not(target_arch = "wasm32"))]
    if let (Some(actions), Some(session)) = (workspace.root_action_adapter(), session) {
        let arguments = serde_json::json!({ "artifactId": artifact_id, "inferenceSchema": service.declared.inference_schema });
        return read_or_compute_guest_inference(InferenceRunOwner { actions: &actions, session }, principal, workspace, service, artifact_id, &arguments).map(|(_, body)| body);
    }
    read_retained_guest_inference(workspace, &service.declared, artifact_id, None)?.ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("`{}` needs a serving gateway to be computed", service.declared.inference_schema)).retryable())
}

/// 💡️ The inference resource entries to advertise in `resources/list` — one `.../inference` index
/// per artifact id this workspace currently knows about (bare tier: empty, matching
/// `WorkspaceResourceRegistry`'s own convention of only listing real, known ids).
pub fn inference_resources(workspace: Option<&Arc<HeadlessWorkspace>>) -> Vec<Resource> {
    let Some(workspace) = workspace else {
        return Vec::new();
    };
    let Ok(ids) = workspace.workspace_artifact_ids() else {
        return Vec::new();
    };
    ids.into_iter()
        .map(|artifact_id| Resource {
            uri: format!("semio://artifact/{artifact_id}/inference"),
            name: format!("{artifact_id}-inference"),
            title: Some(format!("Declared inferences for {artifact_id}")),
            description: Some("Every inference service declared for this artifact's kind, and whether it can be read yet".to_string()),
            mime_type: Some("application/json".to_string()),
            size: None,
        })
        .collect()
}
//#endregion 🔖️Resources

#[cfg(test)]
mod retained_reader_tests {
    use super::*;
    use semio_os_mcp_wire::notify::{enter_admitted_request_scope, RequestAdmissions};

    #[test]
    fn request_watch_cancels_only_its_live_token() {
        let owner = RequestAdmissions::default();
        let id = serde_json::json!("read");
        let scope = enter_admitted_request_scope(owner.admit(&id).unwrap());
        let (cancel, watch) = request_cancel_token();
        assert!(!cancel.is_cancelled_now());
        assert!(owner.cancel(&id));
        assert!(cancel.is_cancelled_now());
        drop(watch);
        drop(scope);
        let scope = enter_admitted_request_scope(owner.admit(&id).unwrap());
        let (next, watch) = request_cancel_token();
        assert!(!next.is_cancelled_now());
        drop(watch);
        assert!(owner.cancel(&id));
        assert!(!next.is_cancelled_now());
        drop(scope);
    }
}

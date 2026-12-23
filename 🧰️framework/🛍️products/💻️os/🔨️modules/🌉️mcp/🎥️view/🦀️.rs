//! 🎥️ The `view_get` and `view_apply` tools: a headless view session per artifact, held beside the gateway's guest, so selection, camera, mode, tool, utility, draft, config and every declared verb are reachable with no shell attached.

#[path = "🐚️live/🦀️.rs"]
pub mod live;
#[path = "🪟️session/🦀️.rs"]
pub mod session;

use self::live::live_session;
use self::session::{apply_view_change, default_view, page_verbs};
use semio_framework::manifest::{AppDefinition, PackageDescriptor, resolve_audience, resolve_command_audience};
use semio_os_mcp_bridge::shell_command_dispatch::BridgeSlot;
use semio_os_mcp_capabilities::capability_declarations::view_capabilities;
use semio_os_mcp_catalog::capability_tools::tool_from_capability;
use semio_os_mcp_catalog::catalog::{ALL_AUDIENCES, Catalog, CatalogSource, compile_with_audiences};
use semio_os_mcp_dispatch::actions::ActionAdapter;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::handles::SessionHandle;
use semio_os_mcp_port::channel_port::{ActionTarget, ActivationScope, AppCommand, AppFrame, InvokeRequest, OwnedViewModel, ViewReply, ViewRequest};
use semio_os_mcp_port::policy::AgentPrincipal;
use semio_os_mcp_schema::schema::{VIEW_FACETS, VIEW_VERB_PAGE, compile_validator, untrusted_capability_output, validate, view_apply_input_schema, view_get_input_schema};
use semio_os_mcp_wire::notify::{active_request_cancel_requested, publish_call_progress};
use semio_os_mcp_wire::protocol::{CallToolResult, ContentBlock, InMemoryToolRegistry};
use semio_os_mcp_workspace::headless_workspace_state::HeadlessWorkspace;
use serde_json::{Value, json};
use std::sync::Arc;

/// 🧭️ Everything one call knows about the artifact's editor.
struct Editor {
    artifact_ref: String,
    plugin_id: String,
    app_id: String,
    artifact_kind: String,
    app: Value,
    catalog: Catalog,
    verbs: Vec<Value>,
    instance: u32,
    view: Value,
}

fn invalid(message: impl Into<String>) -> GatewayError {
    GatewayError::new(GatewayErrorCode::InputInvalid, message)
}

fn internal(error: impl std::fmt::Display) -> GatewayError {
    GatewayError::new(GatewayErrorCode::Internal, error.to_string())
}

fn scope() -> ActivationScope {
    ActivationScope::detached().with_cancel_check(active_request_cancel_requested)
}

fn view_model(view: &Value) -> Result<OwnedViewModel, GatewayError> {
    serde_json::from_value(view.clone()).map_err(internal)
}

/// 🗃️ Every verb one app declares or the framework injects into it, with its audience, localized title and argument schema.
fn verb_rows(descriptor: &PackageDescriptor, app: &AppDefinition, catalog: &Catalog, locale: &Value, terminology: &Value) -> Result<Vec<Value>, GatewayError> {
    let locale = serde_json::from_value(locale.clone()).map_err(internal)?;
    let terminology = serde_json::from_value(terminology.clone()).map_err(internal)?;
    let plugin_id = descriptor.manifest.plugin_id.as_str();
    let mut rows: Vec<Value> = Vec::new();
    let mut push = |capability_id: String, kind: &str, audience: Value, title: &str, args: &[semio_framework::manifest::ActionArgDef], framework_id: &str, verb_kind: Value, window_kind: Option<&str>, mode: Option<&str>| {
        let declared = catalog.get(&capability_id);
        let verb_id = if declared.is_some() { capability_id } else { format!("framework.{framework_id}") };
        if rows.iter().any(|row| row["verbId"] == verb_id.as_str()) {
            return;
        }
        let input_schema = match declared {
            Some(capability) => capability.input_schema.clone(),
            None => {
                let properties: serde_json::Map<String, Value> = args.iter().map(|arg| (arg.id.clone(), arg.json_schema(terminology, locale).into())).collect();
                json!({ "type": "object", "properties": properties, "required": args.iter().filter(|arg| arg.required).map(|arg| arg.id.clone()).collect::<Vec<_>>() })
            }
        };
        let mut row = json!({ "verbId": verb_id, "kind": kind, "audience": audience, "title": title, "framework": declared.is_none(), "windowKindId": window_kind, "modeId": mode, "inputSchema": input_schema });
        if declared.is_none() {
            row["actionKind"] = verb_kind;
        }
        rows.push(row);
    };
    let scoped = app.window_kinds.iter().flat_map(|window| window.actions.iter().map(move |action| (action, Some(window.id.as_str())))).chain(app.actions.iter().map(|action| (action, None)));
    for (action, window) in scoped {
        push(format!("{plugin_id}.{}.{}", app.id, action.id), "action", json!(resolve_audience(action)), action.label.resolve(terminology, locale), &action.args, &action.id, json!(action.kind), window, None);
    }
    for command in &app.commands {
        push(format!("{plugin_id}.{}.cmd.{}", app.id, command.id), "command", json!(resolve_command_audience(command)), command.label.resolve(terminology, locale), &command.args, &command.id, json!(command.kind), None, None);
    }
    for mode in app.modes.iter() {
        for command in &mode.commands {
            push(format!("{plugin_id}.{}.mode.{}.{}", app.id, mode.id, command.id), "command", json!(resolve_command_audience(command)), command.label.resolve(terminology, locale), &command.args, &command.id, json!(command.kind), None, Some(&mode.id));
        }
    }
    Ok(rows)
}

/// 📖️ What one app declares, independent of any session.
struct Described {
    artifact_kind: String,
    app: Value,
    catalog: Catalog,
    verbs: Vec<Value>,
}

fn requested_terminology(arguments: &Value) -> Value {
    match &arguments["terminology"] {
        Value::Null => json!("native"),
        chosen => chosen.clone(),
    }
}

fn describe(workspace: &HeadlessWorkspace, plugin_id: &str, app_id: &str, arguments: &Value) -> Result<Described, GatewayError> {
    let mut descriptor = workspace.discovery_descriptors()?.into_iter().find(|descriptor| descriptor.manifest.plugin_id == plugin_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("plugin `{}` is not installed", plugin_id)))?;
    descriptor.manifest = descriptor.manifest.resolved();
    let app = descriptor.manifest.apps.iter().find(|app| app.id == app_id).cloned().ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("plugin `{}` declares no app `{}`", plugin_id, app_id)))?;
    let locale = arguments["locale"].clone();
    let terminology = requested_terminology(arguments);
    let source = CatalogSource { descriptors: vec![descriptor.clone()], os_commands: Vec::new(), shell: Vec::new(), gateway: Vec::new() };
    let catalog = compile_with_audiences(&source, serde_json::from_value(locale.clone()).map_err(internal)?, serde_json::from_value(terminology.clone()).map_err(internal)?, ALL_AUDIENCES).map_err(internal)?;
    let verbs = verb_rows(&descriptor, &app, &catalog, &locale, &terminology)?;
    Ok(Described { artifact_kind: app.dialect.artifact_kind.clone(), app: serde_json::to_value(&app).map_err(internal)?, catalog, verbs })
}

fn open_editor(workspace: &HeadlessWorkspace, actions: &ActionAdapter, principal: &AgentPrincipal, arguments: &Value) -> Result<Editor, GatewayError> {
    let artifact_ref = arguments["artifactRef"].as_str().ok_or_else(|| invalid("artifactRef is required"))?.to_string();
    let binding = workspace.plugin_artifact_binding(&artifact_ref).ok_or_else(|| {
        let message = if workspace.has_open_probe(&artifact_ref) { format!("`{artifact_ref}` is a probe document, which has no editor") } else { format!("`{artifact_ref}` has no open editor; call artifact_open first") };
        GatewayError::new(GatewayErrorCode::PreconditionFailed, message)
    })?;
    let Described { artifact_kind, app: app_json, catalog, verbs } = describe(workspace, &binding.plugin_id, &binding.app_id, arguments)?;
    let locale = arguments["locale"].clone();
    let terminology = requested_terminology(arguments);
    let routing = verbs.iter().find(|verb| verb["framework"] == false).and_then(|verb| verb["verbId"].as_str()).ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("app `{}` declares no action or command", binding.app_id)))?;
    let target = ActionTarget { instance_id: None, plugin_id: Some(binding.plugin_id.clone()), app_id: Some(binding.app_id.clone()), artifact_ref: Some(artifact_ref.clone()), window_id: None, mode_id: None };
    let instance = actions.target_instance(&catalog, principal, routing, &target)?;
    let mut view = match actions.view_session(instance) {
        Some(view) => serde_json::to_value(view).map_err(internal)?,
        None => default_view(&app_json, locale.as_str().unwrap_or_default(), terminology.as_str().unwrap_or_default()),
    };
    view["locale"] = locale;
    view["terminology"] = terminology;
    actions.store_view_session(instance, view_model(&view)?);
    Ok(Editor { artifact_ref, plugin_id: binding.plugin_id, app_id: binding.app_id, artifact_kind, app: app_json, catalog, verbs, instance, view })
}

fn facet(result: Result<AppFrame, GatewayError>) -> Result<Value, GatewayError> {
    match result {
        Ok(AppFrame::State(value) | AppFrame::View(ViewReply::Selection(value))) => Ok(json!({ "status": "available", "value": value })),
        Ok(other) => Err(internal(format!("unexpected frame from a view read: {other:?}"))),
        Err(error) if error.code == GatewayErrorCode::Cancelled => Err(error),
        Err(error) => Ok(json!({ "status": "unavailable", "code": error.code, "message": error.message })),
    }
}

fn wanted_facets(arguments: &Value) -> Vec<&str> {
    match arguments["facets"].as_array() {
        Some(facets) => facets.iter().filter_map(Value::as_str).collect(),
        None => VIEW_FACETS.to_vec(),
    }
}

fn view_facet(report: &mut Value, view: &Value, app: &Value) {
    report["view"] = view.clone();
    report["activeWindow"] = json!({ "id": view["windowId"], "windowKindId": view["activeWindowKindId"] });
    report["mode"] = view["activeModeId"].clone();
    report["tool"] = view["activeToolId"].clone();
    report["utility"] = view["activeUtilityId"].clone();
    report["roster"] = json!({ "modes": app["modes"], "windowKinds": app["windowKinds"], "tools": app["tools"], "utilities": app["utilities"] });
}

fn verbs_facet(report: &mut Value, verbs: &[Value], arguments: &Value) -> Result<(), GatewayError> {
    let limit = arguments["limit"].as_u64().unwrap_or(VIEW_VERB_PAGE.0).min(VIEW_VERB_PAGE.1);
    let mut page = page_verbs(verbs, arguments["verbQuery"].as_str(), arguments["cursor"].as_str(), usize::try_from(limit).map_err(internal)?);
    for verb in page["items"].as_array_mut().into_iter().flatten() {
        verb.as_object_mut().map(|verb| verb.remove("actionKind"));
    }
    report["verbs"] = page;
    Ok(())
}

fn find_verb<'verbs>(verbs: &'verbs [Value], app_id: &str, id: &str) -> Result<&'verbs Value, GatewayError> {
    verbs.iter().find(|verb| verb["verbId"] == id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("app `{app_id}` has no verb `{id}`; view_get lists them in `verbs`")))
}

/// 🚦️ A verb that runs statefully, outside `action_invoke`, is a view verb the principal is scoped for and that needs no
/// human approval.
fn require_view_verb(actions: &ActionAdapter, principal: &AgentPrincipal, catalog: &Catalog, verb: &Value, capability_id: &str) -> Result<(), GatewayError> {
    if let Some(capability) = catalog.get(capability_id) {
        actions.policy().authorize_scopes(principal, capability)?;
        if actions.policy().requires_approval(capability) {
            return Err(GatewayError::new(GatewayErrorCode::ApprovalRequired, format!("`{capability_id}` needs a human approval; invoke it with action_invoke")));
        }
    }
    if ["view", "shell", "interaction"].contains(&verb["actionKind"].as_str().unwrap_or_default()) {
        return Ok(());
    }
    Err(invalid(format!("`{capability_id}` changes the document outside a transaction; use history_undo, history_redo or action_invoke")))
}

#[allow(clippy::too_many_arguments)]
fn invoke_verb(actions: &ActionAdapter, catalog: &Catalog, principal: &AgentPrincipal, session: &SessionHandle, instance: u32, capability_id: String, input: Value, context: Option<OwnedViewModel>, arguments: &Value) -> Result<Value, GatewayError> {
    let request = InvokeRequest {
        prepared_handle: None,
        capability_id: Some(capability_id),
        input: Some(input),
        expected_revision: arguments.get("expectedRevision").cloned().map(serde_json::from_value).transpose().map_err(|error| invalid(format!("invalid expectedRevision: {error}")))?,
        idempotency_key: arguments["idempotencyKey"].as_str().map(str::to_string),
        approval_handle: arguments["approvalHandle"].as_str().map(str::to_string),
        context,
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX));
    serde_json::to_value(actions.invoke(catalog, principal, session, request, instance, now)?).map_err(internal)
}

fn view_get(workspace: &HeadlessWorkspace, actions: &ActionAdapter, principal: &AgentPrincipal, arguments: &Value) -> Result<Value, GatewayError> {
    let editor = open_editor(workspace, actions, principal, arguments)?;
    let wanted = wanted_facets(arguments);
    let mut report = json!({ "artifactRef": editor.artifact_ref, "pluginId": editor.plugin_id, "appId": editor.app_id, "session": "headless" });
    if wanted.contains(&"view") {
        view_facet(&mut report, &editor.view, &editor.app);
    }
    if wanted.contains(&"verbs") {
        verbs_facet(&mut report, &editor.verbs, arguments)?;
    }
    let reads: Vec<(&str, AppCommand)> = [("selection", AppCommand::View(ViewRequest::ReadSelection)), ("config", AppCommand::ReadConfigState), ("windowConfigs", AppCommand::ReadWindowConfigState), ("draft", AppCommand::ReadDraftState)]
        .into_iter()
        .filter(|(name, _)| wanted.contains(name))
        .collect();
    if reads.is_empty() {
        return Ok(report);
    }
    let mut content = serde_json::Map::new();
    let total = reads.len();
    for (index, (name, command)) in reads.into_iter().enumerate() {
        if active_request_cancel_requested() {
            return Err(GatewayError::new(GatewayErrorCode::Cancelled, "the view read was cancelled"));
        }
        publish_call_progress(index as f64 / total as f64, name);
        content.insert(name.to_string(), facet(actions.view_exchange(editor.instance, command, &scope()))?);
    }
    let revision = match actions.view_exchange(editor.instance, AppCommand::ReadHistory, &scope())? {
        AppFrame::HistorySnapshot(revision) => revision,
        other => return Err(internal(format!("unexpected frame from ReadHistory: {other:?}"))),
    };
    report["untrusted"] = untrusted_capability_output(Value::Object(content), Some(&revision), Some(&editor.artifact_kind));
    Ok(report)
}

/// 🧰️ Folds the framework's tool and utility verbs into the host-owned change they stand for.
fn host_change(arguments: &Value) -> (Value, Option<&str>) {
    let mut change = serde_json::Map::new();
    for key in ["mode", "window", "tool", "utility"] {
        if let Some(value) = arguments.get(key) {
            change.insert(key.to_string(), value.clone());
        }
    }
    let verb = arguments["verbId"].as_str();
    let folded = match verb.and_then(|verb| verb.rsplit('.').next()) {
        Some("setActiveTool") => Some(("tool", "toolId")),
        Some("setActiveUtility") => Some(("utility", "utilityId")),
        _ => None,
    };
    let Some((key, argument)) = folded else { return (Value::Object(change), verb) };
    change.insert(key.to_string(), arguments["input"][argument].clone());
    if let Some(window) = arguments["input"]["windowKindId"].as_str() {
        change.insert("window".to_string(), json!(window));
    }
    (Value::Object(change), None)
}

fn view_apply(workspace: &HeadlessWorkspace, actions: &ActionAdapter, principal: &AgentPrincipal, session: &SessionHandle, arguments: &Value) -> Result<Value, GatewayError> {
    let editor = open_editor(workspace, actions, principal, arguments)?;
    let (change, verb_id) = host_change(arguments);
    let verb = verb_id.map(|id| find_verb(&editor.verbs, &editor.app_id, id)).transpose()?;
    let (view, changed) = apply_view_change(&editor.app, &editor.view, &change).map_err(invalid)?;
    let model = view_model(&view)?;
    actions.store_view_session(editor.instance, model.clone());
    let mut report = json!({ "artifactRef": editor.artifact_ref, "session": "headless", "view": view, "changed": changed, "audience": null, "invocation": null });
    let Some(verb) = verb else { return Ok(report) };
    report["audience"] = verb["audience"].clone();
    let capability_id = verb["verbId"].as_str().unwrap_or_default().to_string();
    let input = arguments.get("input").cloned().unwrap_or_else(|| json!({}));
    report["invocation"] = if verb["framework"] == false {
        invoke_verb(actions, &editor.catalog, principal, session, editor.instance, capability_id, input, Some(model), arguments)?
    } else {
        require_view_verb(actions, principal, &editor.catalog, verb, &capability_id)?;
        let command = AppCommand::View(ViewRequest::Run { capability_id: capability_id.clone(), input, view_state: model });
        match actions.view_exchange(editor.instance, command, &scope())? {
            AppFrame::View(ViewReply::Ran { output, mutations, diagnostics }) => json!({ "capabilityId": capability_id, "status": "SUCCEEDED", "mutations": mutations, "untrusted": untrusted_capability_output(json!({ "output": output, "diagnostics": diagnostics }), None, Some(&editor.artifact_kind)) }),
            other => return Err(internal(format!("unexpected frame from the view session: {other:?}"))),
        }
    };
    Ok(report)
}

fn answer(name: &str, schema: Value, arguments: &Value, run: impl FnOnce() -> Result<Value, GatewayError>) -> CallToolResult {
    let checked = compile_validator(&schema).map_err(internal).and_then(|validator| validate(&validator, arguments).map_err(invalid)).and_then(|_| run());
    match checked {
        Ok(report) => CallToolResult::ok(vec![ContentBlock::Text { text: format!("{name} of {}", report["artifactRef"].as_str().unwrap_or_default()) }], Some(report)),
        Err(error) => CallToolResult::tool_error(&error),
    }
}

/// 🧰️ Registers `view_get` and `view_apply` over the gateway's workspace and action adapter.
pub fn register_view_tools(registry: &mut InMemoryToolRegistry, bridge: Option<BridgeSlot>, workspace: Option<Arc<HeadlessWorkspace>>, actions: Arc<ActionAdapter>, principal: AgentPrincipal, session: SessionHandle) {
    for definition in view_capabilities() {
        let applies = definition.id.as_str() == "view.apply";
        let tool_name = if applies { "view_apply" } else { "view_get" };
        let tool = tool_from_capability(&definition, tool_name);
        let (bridge, workspace, actions, principal, session) = (bridge.clone(), workspace.clone(), actions.clone(), principal.clone(), session.clone());
        registry
            .register(tool, move |arguments| {
                let schema = if applies { view_apply_input_schema() } else { view_get_input_schema() };
                answer(tool_name, schema, &arguments, || {
                    actions.policy().authorize_scopes(&principal, &definition)?;
                    let workspace = workspace.as_deref().ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, "the view session needs a workspace; start the gateway with --folder or --hub"))?;
                    let live = live_session(bridge.as_ref(), &arguments)?.filter(|_| !applies || principal.delegated_by.is_none() || arguments.get("verbId").is_none());
                    match (live, applies) {
                        (Some(live), true) => live.view_apply(workspace, &actions, &principal, &session, &arguments),
                        (Some(live), false) => live.view_get(workspace, &arguments),
                        (None, true) => view_apply(workspace, &actions, &principal, &session, &arguments),
                        (None, false) => view_get(workspace, &actions, &principal, &arguments),
                    }
                })
            })
            .expect("view tool names are valid");
    }
}

//! 🕰️ The `artifact_state`, `history_get`, `history_apply` and `conflict_resolve` tools: an artifact's state and its whole
//! history, readable and drivable with no shell attached and no undo token.

use semio_os_mcp_capabilities::capability_declarations::history_capabilities;
use semio_os_mcp_catalog::capability_tools::tool_from_capability;
use semio_os_mcp_catalog::catalog::CapabilityDefinition;
use semio_os_mcp_dispatch::actions::ActionAdapter;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::handles::{SessionHandle, request_fingerprint};
use semio_os_mcp_foundation::reports::RevisionStamp;
use semio_os_mcp_port::channel_port::ActivationScope;
use semio_os_mcp_port::policy::AgentPrincipal;
use semio_os_mcp_schema::schema::{compile_validator, validate};
use semio_os_mcp_wire::notify::{active_request_cancel_requested, publish_call_progress};
use semio_os_mcp_wire::protocol::{CallToolResult, ContentBlock, InMemoryToolRegistry};
use semio_os_mcp_workspace::artifact_history::{HistoryCaller, history_call_is_destructive};
use semio_os_mcp_workspace::headless_workspace_state::HeadlessWorkspace;
use serde_json::{Value, json};
use std::sync::Arc;

fn text<'a>(arguments: &'a Value, field: &str) -> Option<&'a str> {
    arguments.get(field).and_then(Value::as_str)
}

fn count(arguments: &Value, field: &str) -> Option<usize> {
    arguments.get(field).and_then(Value::as_u64).map(|value| usize::try_from(value).unwrap_or(usize::MAX))
}

/// ⏳️ The arguments of one history verb: everything the input carries beyond the verb and its addressing.
fn verb_arguments(arguments: &Value) -> Value {
    let mut args = arguments.as_object().cloned().unwrap_or_default();
    for field in ["artifactRef", "verb", "expectedRevision", "idempotencyKey"] {
        args.remove(field);
    }
    Value::Object(args)
}

/// 🔑️ Runs a history verb once per idempotency key. A verb that leaves the head where it was cannot be caught by
/// `expectedRevision`, so it names a key.
fn apply_once(actions: &ActionAdapter, caller: &HistoryCaller<'_>, arguments: &Value, run: impl FnOnce() -> Result<Value, GatewayError>) -> Result<Value, GatewayError> {
    let Some(key) = text(arguments, "idempotencyKey") else {
        return match text(arguments, "verb") {
            Some(verb @ ("commitCheckpoint" | "createAlternative")) => Err(GatewayError::new(GatewayErrorCode::InputInvalid, format!("history verb `{verb}` requires `idempotencyKey`")).with_details(json!({
                "reason": "idempotencyKeyRequired",
                "remedy": {
                    "en": "Name an idempotencyKey of your own; repeat it only to retry this exact call.",
                    "de": "Einen eigenen idempotencyKey angeben; nur wiederholen, um genau diesen Aufruf erneut zu versuchen.",
                },
            }))),
            _ => run(),
        };
    };
    actions.idempotency.run(&caller.principal.id, key, &request_fingerprint("history_apply", arguments), caller.now_ms, &active_request_cancel_requested, run).map(|(report, _)| report)
}

/// 📑️ Moves every oversized part of a history or state answer to pages this session reads.
fn paged(session: &SessionHandle, mut report: Value) -> Value {
    let results = semio_os_mcp_wire::paged_result::paged_results();
    if let Some(facets) = report.pointer_mut("/untrusted/content/facets").and_then(Value::as_object_mut) {
        facets.values_mut().for_each(|facet| results.page_members(&session.0, facet));
    } else if let Some(content) = report.pointer_mut("/untrusted/content") {
        results.page_members(&session.0, content);
    }
    report
}

fn dispatch(actions: &ActionAdapter, workspace: &HeadlessWorkspace, caller: &HistoryCaller<'_>, tool: &str, arguments: &Value) -> Result<Value, GatewayError> {
    let artifact_ref = text(arguments, "artifactRef").unwrap_or_default();
    let (cursor, limit) = (text(arguments, "cursor"), count(arguments, "limit"));
    match tool {
        "artifact_state" => {
            let facets: Vec<String> = arguments.get("facets").and_then(Value::as_array).map(|facets| facets.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
            workspace.artifact_state(caller, artifact_ref, &facets, arguments.get("at"), cursor, limit, |progress, facet| {
                publish_call_progress(progress, facet);
            })
        }
        "history_get" => workspace.artifact_history(caller, artifact_ref, cursor, limit),
        "history_apply" => {
            let expected = arguments.get("expectedRevision").cloned().map(serde_json::from_value::<RevisionStamp>).transpose().map_err(|error| GatewayError::new(GatewayErrorCode::InputInvalid, format!("expectedRevision: {error}")))?;
            apply_once(actions, caller, arguments, || workspace.apply_artifact_history(caller, artifact_ref, text(arguments, "verb").unwrap_or_default(), verb_arguments(arguments), expected.as_ref()))
        }
        _ => {
            let resolution = match (text(arguments, "conflictId"), text(arguments, "resolution")) {
                (Some(conflict_id), Some(resolution)) => Some((conflict_id, u8::from(resolution == "discard"))),
                (None, None) => None,
                _ => return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "conflictId and resolution belong together")),
            };
            let policy = text(arguments, "mergePolicy").map(|policy| match policy { "laissezFaire" => 0, "normal" => 1, _ => 2 });
            workspace.resolve_artifact_conflict(caller, artifact_ref, resolution, policy)
        }
    }
}

fn without_workspace() -> GatewayError {
    GatewayError::new(GatewayErrorCode::PluginUnavailable, "history and state need a workspace; start the gateway with --folder or --hub")
}

/// ⛩️ Holds the discard of one conflicting change behind a human approval bound to the artifact, conflict, resolution and
/// merge policy of this call.
pub fn approve_discard(actions: &ActionAdapter, principal: &AgentPrincipal, session: &SessionHandle, definition: &CapabilityDefinition, arguments: &Value, now_ms: u64) -> Result<(), GatewayError> {
    let summary = json!({ "capabilityId": definition.id.to_string(), "artifactRef": arguments["artifactRef"], "conflictId": arguments["conflictId"], "resolution": arguments["resolution"], "mergePolicy": arguments["mergePolicy"] });
    actions.require_human_approval(principal, session, definition, summary, text(arguments, "approvalHandle"), now_ms)
}

/// 🧰️ Registers the four history and state tools over the gateway's workspace.
pub fn register_history_tools(registry: &mut InMemoryToolRegistry, workspace: Option<Arc<HeadlessWorkspace>>, actions: Arc<ActionAdapter>, principal: AgentPrincipal, session: SessionHandle, now_ms: fn() -> u64) {
    for definition in history_capabilities() {
        let tool_name: &'static str = match definition.id.as_str() {
            "artifact.state" => "artifact_state",
            "history.get" => "history_get",
            "history.apply" => "history_apply",
            _ => "conflict_resolve",
        };
        let tool = tool_from_capability(&definition, tool_name);
        let (workspace, actions, principal, session) = (workspace.clone(), actions.clone(), principal.clone(), session.clone());
        registry
            .register(tool, move |arguments| {
                let checked = compile_validator(&definition.input_schema)
                    .map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("compiling the {tool_name} schema: {error}")))
                    .and_then(|validator| validate(&validator, &arguments).map_err(|errors| GatewayError::new(GatewayErrorCode::InputInvalid, format!("{tool_name}: {errors:?}"))))
                    .and_then(|_| actions.policy().authorize_scopes(&principal, &definition))
                    .and_then(|()| {
                        if !history_call_is_destructive(tool_name, &arguments) {
                            return Ok(());
                        }
                        let workspace = workspace.as_deref().ok_or_else(without_workspace)?;
                        let scope = ActivationScope::detached().with_cancel_check(active_request_cancel_requested);
                        let caller = HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() };
                        let conflict_id = text(&arguments, "conflictId").ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "conflictId and resolution belong together"))?;
                        workspace.check_conflict_resolution(&caller, text(&arguments, "artifactRef").unwrap_or_default(), Some(conflict_id), arguments.get("mergePolicy").is_some())?;
                        approve_discard(&actions, &principal, &session, &definition, &arguments, now_ms())
                    })
                    .and_then(|()| {
                        let workspace = workspace.as_deref().ok_or_else(without_workspace)?;
                        let scope = ActivationScope::detached().with_cancel_check(active_request_cancel_requested);
                        dispatch(&actions, workspace, &HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: now_ms() }, tool_name, &arguments).map(|report| paged(&session, report))
                    });
                match checked {
                    Ok(report) => CallToolResult::ok(vec![ContentBlock::Text { text: format!("{tool_name} of {}", report["artifactRef"].as_str().unwrap_or_default()) }], Some(report)),
                    Err(error) => CallToolResult::tool_error(&error.with_context(json!({ "tool": tool_name }))),
                }
            })
            .expect("history tool names are valid");
    }
}

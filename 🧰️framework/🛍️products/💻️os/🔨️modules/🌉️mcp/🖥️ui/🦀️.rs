//! 🖥️ UI information, UI actions, and jobs — ticket 26/08/29/AI-MCP-END-TO-END packet [Design notes](README.md#source-notes-1).

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use semio_os_mcp_bridge::session::{BridgeHandle, ShellConnectionId};
use semio_os_mcp_bridge::shell_command_dispatch::{BridgeSlot, active_shell_connection, bridge_not_running_error, no_shell_attached_error, resolve_bridge};
use semio_os_mcp_bridge_codec::bridge::{GatewayToShell, ShellToGateway, truncate_conversation_text};
use semio_os_mcp_catalog::catalog::{CapabilityDefinition, CapabilityRef, ui_dialog_open_capability};
use semio_os_shell::shell_capabilities;
use semio_os_mcp_capabilities::capability_declarations::{conversation_reply_capability, ui_command_capability, ui_state_capability, ui_focus_capability, ui_reveal_capability};
use semio_os_mcp_dispatch::actions::{ActionAdapter, FollowUpJobs, FollowUpPoll};
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::handles::{Attachment, HandleKind, HandleTable, SessionHandle};
use semio_os_mcp_tools_inference::inference::{InferenceExecutionSiteV1, InferenceJobHandlePayloadV1};
use semio_os_mcp_port::policy::{AgentPrincipal, PolicyEngine, authorize_capability_scopes};
use semio_os_mcp_schema::schema::{conversation_reply_input_schema, conversation_reply_output_schema, job_cancel_input_schema, capability_generic_output_schema, job_get_input_schema, job_snapshot_output_schema, ui_command_input_schema, ui_command_output_schema, ui_dialog_open_tool_input_schema, ui_focus_input_schema, ui_focus_output_schema, ui_reveal_input_schema, ui_reveal_output_schema, ui_state_input_schema, ui_state_output_schema, untrusted_capability_output};
use semio_os_mcp_wire::job_registry::{job_registry, no_such_job_error};
use semio_os_mcp_wire::notify::{CallDeferral, capture_call_context};
use semio_os_mcp_wire::tool_shapes::deferred_call_shape;
use semio_os_mcp_wire::protocol::{CallToolResult, ContentBlock, InMemoryToolRegistry, Resource, ResourceContent, ResourceTemplate, Tool};
use semio_os_mcp_workspace::headless_workspace_state::HeadlessWorkspace;

#[path = "🪞️shell-state/🦀️.rs"]
pub mod shell_state;

use shell_state::{ShellOrigin, command_catalog, current_shell_state, decode_shell_command, execute_approved_shell_command, execute_shell_command, published_shell_state};

//#region 🔖️ToolHandlers

fn input_invalid(message: impl Into<String>) -> CallToolResult {
    CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::InputInvalid, message.into()))
}

/// 🪟️ Runs one chrome command on the attached shell's real chrome, else through the shell's own `reduce` on the headless state.
fn run_chrome_command(bridge: Option<&Arc<BridgeHandle>>, command: serde_json::Value) -> Result<ShellOrigin, GatewayError> {
    let command = serde_json::from_value(command).map_err(|error| GatewayError::new(GatewayErrorCode::InputInvalid, error.to_string()))?;
    execute_shell_command(bridge, &command).map(|outcome| outcome.origin)
}

fn ui_focus_handler(bridge: Option<&Arc<BridgeHandle>>, arguments: serde_json::Value) -> CallToolResult {
    let window_id = match arguments.get("windowId") {
        None => None,
        Some(serde_json::Value::String(window_id)) => Some(window_id.clone()),
        Some(_) => return input_invalid("windowId must be a string when present"),
    };
    match run_chrome_command(bridge, serde_json::json!({ "type": "focusWindow", "windowId": window_id })) {
        Ok(origin) => CallToolResult::ok(vec![ContentBlock::Text { text: format!("focused {window_id:?}") }], Some(serde_json::json!({ "ok": true, "shell": origin.as_str(), "windowId": window_id }))),
        Err(error) => CallToolResult::tool_error(&error),
    }
}

fn ui_reveal_handler(bridge: Option<&Arc<BridgeHandle>>, arguments: serde_json::Value) -> CallToolResult {
    let anchor = match arguments.get("anchor").and_then(serde_json::Value::as_str) {
        Some(anchor) if ["top-left", "top-middle", "top-right", "right-middle", "bottom-right", "bottom-middle", "bottom-left", "left-middle"].contains(&anchor) => anchor.to_string(),
        _ => return input_invalid("anchor must be one of the eight dock anchors (top-left … left-middle)"),
    };
    let path: Vec<String> = match arguments.get("path").and_then(serde_json::Value::as_array) {
        Some(items) => match items.iter().map(|item| item.as_str().map(str::to_string)).collect::<Option<Vec<_>>>() {
            Some(path) => path,
            None => return input_invalid("path must be an array of strings"),
        },
        None => return input_invalid("path is required"),
    };
    let shown = run_chrome_command(bridge, serde_json::json!({ "type": "setPanelPath", "anchor": anchor, "path": path }))
        .and_then(|_| run_chrome_command(bridge, serde_json::json!({ "type": "setPanelVisible", "anchor": anchor, "visible": true })));
    match shown {
        Ok(origin) => CallToolResult::ok(vec![ContentBlock::Text { text: format!("revealed {path:?} in {anchor}") }], Some(serde_json::json!({ "ok": true, "shell": origin.as_str(), "anchor": anchor, "path": path }))),
        Err(error) => CallToolResult::tool_error(&error),
    }
}

/// 🗨️ The one `ShellCommand` `ui_dialog_open` sends, the schema's `openDialog`: a missing `args` is `null`, which the shell reads as "no seed".
pub fn open_dialog_shell_command(arguments: &serde_json::Value) -> Result<serde_json::Value, GatewayError> {
    let dialog_id = match arguments.get("dialogId").and_then(serde_json::Value::as_str) {
        Some(dialog_id) if !dialog_id.is_empty() => dialog_id,
        _ => return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "dialogId is required and must be a non-empty string")),
    };
    let seed_args = match arguments.get("args") {
        None | Some(serde_json::Value::Null) => serde_json::Value::Null,
        Some(args) if args.is_object() => args.clone(),
        Some(_) => return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "args must be an object when present")),
    };
    Ok(serde_json::json!({ "type": "openDialog", "dialogId": dialog_id, "seedArgs": seed_args }))
}

/// 🚫️ Names a refusal of the shell's own chrome (`dialog.*` faults of the renderer's `🗨️agent-dialog-open`) as the typed error an agent can act on; every other fault passes through.
fn dialog_refusal(error: GatewayError, dialog_id: &str) -> GatewayError {
    let remedy = |en: &str, de: &str| serde_json::json!({ "dialogId": dialog_id, "remedy": { "en": en, "de": de } });
    match error.message.as_str() {
        "dialog.no-session" => GatewayError::new(GatewayErrorCode::PluginUnavailable, "the attached shell has no open app session to host a dialog")
            .with_details(remedy("Open an artifact in the shell first, then retry.", "Zuerst ein Artefakt in der Shell öffnen, dann erneut versuchen."))
            .retryable(),
        "dialog.seed-invalid" => GatewayError::new(GatewayErrorCode::InputInvalid, "args must be an object").with_details(remedy("Pass the dialog's seed values as one object.", "Die Startwerte des Dialogs als ein Objekt übergeben.")),
        fault if fault.starts_with("dialog.unknown:") => GatewayError::new(GatewayErrorCode::InputInvalid, format!("the focused app declares no dialog `{dialog_id}`"))
            .with_details(remedy("Pick a dialogId from the ui.dialog.open capability's enum (capabilities_describe).", "Eine dialogId aus der Aufzählung der Fähigkeit ui.dialog.open wählen (capabilities_describe).")),
        _ => error,
    }
}

fn ui_dialog_open_handler(bridge: Option<&Arc<BridgeHandle>>, arguments: serde_json::Value) -> CallToolResult {
    let command = match open_dialog_shell_command(&arguments) {
        Ok(command) => command,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let dialog_id = command["dialogId"].as_str().unwrap_or_default().to_string();
    match run_chrome_command(bridge, command) {
        Ok(origin) => CallToolResult::ok(vec![ContentBlock::Text { text: format!("opened dialog {dialog_id}") }], Some(serde_json::json!({ "ok": true, "shell": origin.as_str(), "dialogId": dialog_id }))),
        Err(error) => CallToolResult::tool_error(&dialog_refusal(error, &dialog_id)),
    }
}

fn ui_state_handler(bridge: Option<&Arc<BridgeHandle>>, arguments: serde_json::Value) -> CallToolResult {
    let include_commands = match arguments.get("includeCommands") {
        None => false,
        Some(serde_json::Value::Bool(include)) => *include,
        Some(_) => return input_invalid("includeCommands must be a boolean when present"),
    };
    let (state, origin) = match current_shell_state(bridge) {
        Ok(current) => current,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let revision = state["revision"].clone();
    let mut payload = serde_json::json!({ "shell": origin.as_str(), "revision": revision, "untrusted": untrusted_capability_output(state, None, None) });
    if include_commands {
        payload["catalog"] = command_catalog();
    }
    CallToolResult::ok(vec![ContentBlock::Text { text: format!("{} shell state at revision {revision}", origin.as_str()) }], Some(payload))
}

/// ⛩️ The human-approval gate of `ui_command`, derived from the `destructive` mark of the shell capability.
struct ShellApprovals {
    actions: Arc<ActionAdapter>,
    principal: AgentPrincipal,
    session: SessionHandle,
}

impl ShellApprovals {
    /// ⛩️ Holds a destructive command behind a human approval; answers whether one covers this call.
    fn require(&self, id: &str, arguments: &serde_json::Value) -> Result<bool, GatewayError> {
        let Some((capability, input)) = self.gated(id, arguments).filter(|_| shell_capabilities().iter().any(|command| command.id == id && command.destructive)) else {
            return Ok(false);
        };
        self.actions.approve_input(&self.principal, &capability, &self.session, &input, arguments.get("approvalHandle").and_then(serde_json::Value::as_str), Self::now_ms()).map(|()| true)
    }

    /// 🔁️ Whether the call's approval handle answers this very command's document replacement.
    fn answers_replacement(&self, id: &str, arguments: &serde_json::Value) -> bool {
        let handle = arguments.get("approvalHandle").and_then(serde_json::Value::as_str);
        handle.zip(self.gated(id, arguments)).is_some_and(|(handle, (capability, input))| self.actions.policy().approval_summary(&self.session, handle, Self::now_ms()) == Some(Self::replacement_summary(&capability, &input)))
    }

    /// 📄️ Holds one command the shell refused to run unapproved, because it replaces the document, behind a human approval.
    fn require_replacement(&self, id: &str, arguments: &serde_json::Value) -> Result<(), GatewayError> {
        let (capability, input) = self.gated(id, arguments).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("unknown shell command `{id}`")))?;
        let summary = Self::replacement_summary(&capability, &input);
        self.actions.require_human_approval(&self.principal, &self.session, &capability, summary, arguments.get("approvalHandle").and_then(serde_json::Value::as_str), Self::now_ms())
    }

    fn gated(&self, id: &str, arguments: &serde_json::Value) -> Option<(CapabilityDefinition, serde_json::Value)> {
        let command = shell_capabilities().into_iter().find(|capability| capability.id == id)?;
        let mut capability = ui_command_capability();
        capability.id = CapabilityRef(command.id.clone());
        capability.title = format!("{} — {}", command.title.en, command.title.de);
        capability.description = format!("{} — {}", command.description.en, command.description.de);
        capability.effects.destructive = true;
        capability.policy.approval = semio_framework::manifest::ApprovalMode::WhenDestructive;
        let input = serde_json::json!({ "command": command.id, "arguments": arguments.get("arguments").cloned().unwrap_or_else(|| serde_json::json!({})) });
        Some((capability, input))
    }

    fn replacement_summary(capability: &CapabilityDefinition, input: &serde_json::Value) -> serde_json::Value {
        serde_json::json!({ "capabilityId": capability.id.to_string(), "input": input, "replacesDocument": true })
    }

    fn now_ms() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
    }
}

fn ui_command_handler(bridge: Option<&Arc<BridgeHandle>>, gate: &ShellApprovals, arguments: serde_json::Value) -> CallToolResult {
    let Some(id) = arguments.get("command").and_then(serde_json::Value::as_str) else {
        return input_invalid("command is required");
    };
    let command = match decode_shell_command(id, arguments.get("arguments").unwrap_or(&serde_json::Value::Null)) {
        Ok(command) => command,
        Err(error) => return CallToolResult::tool_error(&error),
    };
    let gated = if gate.answers_replacement(id, &arguments) { gate.require_replacement(id, &arguments).map(|()| true) } else { gate.require(id, &arguments) };
    let ran = gated.and_then(|approved| {
        if approved {
            return execute_approved_shell_command(bridge, &command);
        }
        match execute_shell_command(bridge, &command) {
            Err(refusal) if refusal.code == GatewayErrorCode::ApprovalRequired => gate.require_replacement(id, &arguments).and_then(|()| execute_approved_shell_command(bridge, &command)),
            ran => ran,
        }
    });
    match ran {
        Ok(outcome) => {
            let revision = outcome.state["revision"].clone();
            CallToolResult::ok(
                vec![ContentBlock::Text { text: format!("{id} applied on the {} shell", outcome.origin.as_str()) }],
                Some(serde_json::json!({ "ok": true, "shell": outcome.origin.as_str(), "command": id, "revision": revision, "events": outcome.events, "untrusted": untrusted_capability_output(outcome.state, None, None) })),
            )
        }
        Err(error) => CallToolResult::tool_error(&dialog_refusal(error, arguments["arguments"]["dialogId"].as_str().unwrap_or_default())),
    }
}

#[derive(Clone)]
pub struct JobAccess {
    handles: Arc<HandleTable>,
    session: SessionHandle,
}

impl JobAccess {
    /// 🎫️ Binds public job operations to the installed gateway handle table and session.
    pub fn new(handles: Arc<HandleTable>, session: SessionHandle) -> Self { Self { handles, session } }

    /// 🪪️ The session the public job handles belong to.
    pub fn session(&self) -> &SessionHandle { &self.session }

    /// 📄️ A job answer with every oversized member moved to pages this session can read.
    fn paged(&self, mut answer: serde_json::Value) -> serde_json::Value {
        semio_os_mcp_wire::paged_result::paged_results().page_members(&self.session.0, &mut answer);
        answer
    }

    /// 📖️ One page of a paged result this session was handed.
    fn read_result_page(&self, rest: &str) -> Result<Vec<ResourceContent>, GatewayError> {
        let text = semio_os_mcp_wire::paged_result::paged_results().read(&self.session.0, rest)?;
        Ok(vec![ResourceContent { uri: format!("{}{rest}", semio_os_mcp_wire::paged_result::RESULT_RESOURCE_PREFIX), mime_type: Some("text/plain".to_string()), text: Some(text), blob: None }])
    }

    fn local_job_id(&self, handle: &str, now: u64) -> Result<String, GatewayError> {
        let record = self.handles.resolve_job(handle, &self.session, now)?;
        let value = &record.payload;
        match value.get("kind").and_then(serde_json::Value::as_str) {
            Some("artifact") => {
                let valid = value.as_object().is_some_and(|object| object.len() == 4) && value.get("version").and_then(serde_json::Value::as_u64) == Some(1);
                if let (true, Some(job_id), Some(document)) = (valid, value.get("jobId").and_then(serde_json::Value::as_str), value.get("artifactId").and_then(serde_json::Value::as_str)) {
                    if !job_id.is_empty() && !document.is_empty() && matches!(&record.bound_to, Attachment::Artifact { artifact_id } if artifact_id == document) { return Ok(job_id.to_string()); }
                }
            }
            Some("conversation") => {
                let valid = value.as_object().is_some_and(|object| object.len() == 3) && value.get("version").and_then(serde_json::Value::as_u64) == Some(1);
                if let (true, Some(job_id)) = (valid, value.get("jobId").and_then(serde_json::Value::as_str)) {
                    if !job_id.is_empty() && matches!(&record.bound_to, Attachment::Other { label } if label == "conversation") { return Ok(job_id.to_string()); }
                }
            }
            Some("follow-up") => {
                if let (Some(job_id), Attachment::Capability { .. }) = (value.get("jobId").and_then(serde_json::Value::as_str), &record.bound_to) {
                    if !job_id.is_empty() { return Ok(job_id.to_string()); }
                }
            }
            _ => {
                if let Ok(payload) = serde_json::from_value::<InferenceJobHandlePayloadV1>(record.payload.clone()) {
                    let attached = !payload.job_id.is_empty() && !payload.document_id.is_empty() && matches!(&record.bound_to, Attachment::Artifact { artifact_id } if artifact_id == &payload.document_id);
                    if attached && payload.site == InferenceExecutionSiteV1::Hub {
                        return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, "Hub jobs use inference_events and inference_cancel"));
                    }
                    if attached && payload.site == InferenceExecutionSiteV1::Guest && payload.hub.is_none() { return Ok(payload.job_id); }
                }
            }
        }
        Err(GatewayError::new(GatewayErrorCode::InputInvalid, "job handle payload or attachment is invalid"))
    }
}

pub(crate) fn job_now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64 }

/// 🧵️ Publishes a run whose reply was not its whole answer as a session-owned job, read with `job_get`.
struct GatewayFollowUpJobs {
    access: JobAccess,
}

impl FollowUpJobs for GatewayFollowUpJobs {
    fn begin(&self, poll: FollowUpPoll) -> String {
        let job_id = job_registry().begin_polled("action.follow-up", poll);
        self.access.handles.mint(HandleKind::Job, self.access.session.clone(), Attachment::Capability { capability_id: "action.invoke".to_string() }, serde_json::json!({ "version": 1, "kind": "follow-up", "jobId": job_id }), job_now_ms())
    }
}

fn job_get_handler(access: &JobAccess, arguments: serde_json::Value) -> CallToolResult {
    let Some(handle) = arguments.get("jobHandle").and_then(serde_json::Value::as_str) else { return input_invalid("jobHandle is required") };
    let job_id = match access.local_job_id(handle, job_now_ms()) { Ok(id) => id, Err(error) => return CallToolResult::tool_error(&error) };
    match job_registry().snapshot(&job_id) {
        Some(snapshot) => CallToolResult::ok(vec![ContentBlock::Text { text: format!("job {handle} is {:?}", snapshot.status) }], Some(access.paged(snapshot.to_json()))),
        None => CallToolResult::tool_error(&no_such_job_error(&job_id)),
    }
}

fn job_cancel_handler(access: &JobAccess, arguments: serde_json::Value) -> CallToolResult {
    let Some(handle) = arguments.get("jobHandle").and_then(serde_json::Value::as_str) else { return input_invalid("jobHandle is required") };
    let job_id = match access.local_job_id(handle, job_now_ms()) { Ok(id) => id, Err(error) => return CallToolResult::tool_error(&error) };
    match job_registry().request_cancel(&job_id) {
        Ok(snapshot) => CallToolResult::ok(vec![ContentBlock::Text { text: format!("job {handle} cancellation requested ({:?})", snapshot.status) }], Some(access.paged(snapshot.to_json()))),
        Err(error) => CallToolResult::tool_error(&error),
    }
}

/// ⏳️ How long a deferrable call is waited for before it is answered with its job handle.
pub const DEFERRABLE_CALL_WAIT: std::time::Duration = std::time::Duration::from_secs(20);

/// 🎫️ Lets the calls of `tools` outlive their answer: one that is not done after `wait`, and is not waiting for a human,
/// answers with a job handle and keeps running under the same request; `job_get` reads its result and `job_cancel` stops
/// it through the cancellation the call already polls.
pub fn defer_long_calls(registry: &mut InMemoryToolRegistry, jobs: &JobAccess, tools: &[&str], wait: std::time::Duration) {
    for &name in tools {
        let Some(handler) = registry.handlers.get(name).cloned() else { continue };
        if let Some(branches) = registry.tools.get_mut(name).and_then(|tool| tool.output_schema.as_mut()).and_then(|schema| schema.get_mut("anyOf")).and_then(serde_json::Value::as_array_mut) {
            branches.push(deferred_call_shape());
        }
        let (access, tool) = (jobs.clone(), name.to_string());
        let run: Arc<dyn Fn(serde_json::Value) -> CallToolResult + Send + Sync> = Arc::new(move |arguments| run_deferrable(&access, &tool, Arc::clone(&handler), arguments, wait));
        registry.handlers.insert(name.to_string(), run);
    }
}

#[cfg(target_arch = "wasm32")]
fn run_deferrable(_access: &JobAccess, _tool: &str, handler: Arc<dyn Fn(serde_json::Value) -> CallToolResult + Send + Sync>, arguments: serde_json::Value, _wait: std::time::Duration) -> CallToolResult {
    handler(arguments)
}

#[cfg(not(target_arch = "wasm32"))]
fn run_deferrable(access: &JobAccess, tool: &str, handler: Arc<dyn Fn(serde_json::Value) -> CallToolResult + Send + Sync>, arguments: serde_json::Value, wait: std::time::Duration) -> CallToolResult {
    let internal = |message: String| CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::Internal, message));
    let deferral = Arc::new(CallDeferral::default());
    let context = capture_call_context(Arc::clone(&deferral));
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    let (shared, handles) = (Arc::clone(&deferral), Arc::clone(&access.handles));
    let spawned = std::thread::Builder::new().name(format!("mcp-{tool}")).spawn(move || {
        context.bind();
        semio_os_mcp_port::channel_port::mark_call_deferrable();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler(arguments))).unwrap_or_else(|_| CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::Internal, "the call ended without an answer")));
        let slot = shared.job_slot();
        match slot.as_deref() {
            Some(job_id) => {
                settle_deferred(job_id, result);
                handles.renew_job(job_id, job_now_ms());
            }
            None => {
                let _ = sender.send(result);
            }
        }
    });
    if let Err(error) = spawned {
        return internal(format!("could not start the call: {error}"));
    }
    loop {
        match receiver.recv_timeout(wait) {
            Ok(result) => return result,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return internal("the call ended without an answer".to_string()),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                let mut slot = deferral.job_slot();
                if let Ok(result) = receiver.try_recv() {
                    return result;
                }
                if deferral.awaiting_human() {
                    continue;
                }
                let job_id = job_registry().begin_worker_owned("tool.call");
                job_registry().report_progress(&job_id, 0.0, Some(format!("`{tool}` is running")));
                let handle = access.handles.mint(HandleKind::Job, access.session.clone(), Attachment::Capability { capability_id: tool.to_string() }, serde_json::json!({ "version": 1, "kind": "follow-up", "jobId": job_id }), job_now_ms());
                *slot = Some(job_id);
                return CallToolResult::ok(vec![ContentBlock::Text { text: format!("{tool} is still running — read it with job_get, stop it with job_cancel") }], Some(serde_json::json!({ "status": "RUNNING", "jobHandle": handle, "tool": tool })));
            }
        }
    }
}

/// 🏁️ Records the answer of a deferred call on its job: its data, the caller's cancel, or its typed error.
#[cfg(not(target_arch = "wasm32"))]
fn settle_deferred(job_id: &str, result: CallToolResult) {
    let jobs = job_registry();
    if !result.is_error {
        jobs.succeed(job_id, result.structured_content.unwrap_or(serde_json::Value::Null));
    } else if jobs.is_cancel_requested(job_id) {
        jobs.mark_cancelled(job_id);
    } else {
        let error = result.structured_content.and_then(|payload| serde_json::from_value(payload).ok()).unwrap_or_else(|| GatewayError::new(GatewayErrorCode::Internal, "the call failed without a typed error"));
        jobs.fail(job_id, error);
    }
}

/// 🖥️ Registers UI actions and job tools, using the gateway-owned handle table for job access.
pub fn register_ui_tools(registry: &mut InMemoryToolRegistry, bridge: Option<BridgeSlot>, _workspace: Option<Arc<HeadlessWorkspace>>, principal: AgentPrincipal, jobs: JobAccess, actions: Arc<ActionAdapter>, session: SessionHandle) {
    actions.bind_follow_up_jobs(Arc::new(GatewayFollowUpJobs { access: jobs.clone() }));
    let mut ui_focus = Tool::new("ui_focus", ui_focus_input_schema());
    ui_focus.title = Some("Focus Window".to_string());
    ui_focus.description = Some("Focuses a window on the attached or headless shell (omit windowId to clear focus). — Fokussiert ein Fenster der angeschlossenen oder kopflosen Shell (ohne windowId wird der Fokus aufgehoben).".to_string());
    ui_focus.output_schema = Some(ui_focus_output_schema());
    let (focus_bridge, focus_principal, focus_capability) = (bridge.clone(), principal.clone(), ui_focus_capability());
    registry
        .register_admitted(ui_focus, move || authorize_capability_scopes(&focus_principal, &focus_capability), move |arguments| ui_focus_handler(resolve_bridge(focus_bridge.as_ref()), arguments))
        .expect("ui_focus is a valid tool name");

    let mut ui_reveal = Tool::new("ui_reveal", ui_reveal_input_schema());
    ui_reveal.title = Some("Reveal In Panel".to_string());
    ui_reveal.description = Some("Makes a panel visible and navigates it to the given path on the attached or headless shell. — Macht ein Panel der angeschlossenen oder kopflosen Shell sichtbar und navigiert es zum angegebenen Pfad.".to_string());
    ui_reveal.output_schema = Some(ui_reveal_output_schema());
    let (reveal_bridge, reveal_principal, reveal_capability) = (bridge.clone(), principal.clone(), ui_reveal_capability());
    registry
        .register_admitted(ui_reveal, move || authorize_capability_scopes(&reveal_principal, &reveal_capability), move |arguments| ui_reveal_handler(resolve_bridge(reveal_bridge.as_ref()), arguments))
        .expect("ui_reveal is a valid tool name");

    let mut ui_dialog_open = Tool::new("ui_dialog_open", ui_dialog_open_tool_input_schema());
    ui_dialog_open.title = Some("Open Dialog".to_string());
    ui_dialog_open.description = Some("Opens one of the focused app's declared modal dialogs on the attached or headless shell, optionally seeded with args. — Öffnet einen der deklarierten modalen Dialoge der fokussierten App in der angeschlossenen oder kopflosen Shell, optional mit args vorbelegt.".to_string());
    ui_dialog_open.output_schema = Some(capability_generic_output_schema("ui.dialog.open"));
    let (dialog_bridge, dialog_principal, dialog_capability) = (bridge.clone(), principal.clone(), ui_dialog_open_capability(&[]));
    registry
        .register_admitted(ui_dialog_open, move || authorize_capability_scopes(&dialog_principal, &dialog_capability), move |arguments| ui_dialog_open_handler(resolve_bridge(dialog_bridge.as_ref()), arguments))
        .expect("ui_dialog_open is a valid tool name");

    let mut ui_state = Tool::new("ui_state", ui_state_input_schema());
    ui_state.title = Some("Read Shell State".to_string());
    ui_state.description = Some("Returns the complete shell UI state (windows, layout, panels, dialogs, tool, search, locale, theme) of the attached shell, or of the gateway-held headless shell when none is attached; includeCommands lists every ui_command id with its argument schema. — Liefert den vollständigen Oberflächenzustand (Fenster, Anordnung, Panels, Dialoge, Werkzeug, Suche, Sprache, Thema) der angeschlossenen Shell oder, ohne Shell, der im Gateway gehaltenen; includeCommands listet jede ui_command-Kennung mit ihrem Argumentschema.".to_string());
    ui_state.output_schema = Some(ui_state_output_schema());
    let state_bridge = bridge.clone();
    let (state_principal, state_capability) = (principal.clone(), ui_state_capability());
    registry
        .register_admitted(ui_state, move || authorize_capability_scopes(&state_principal, &state_capability), move |arguments| ui_state_handler(resolve_bridge(state_bridge.as_ref()), arguments))
        .expect("ui_state is a valid tool name");

    let mut ui_command = Tool::new("ui_command", ui_command_input_schema());
    ui_command.title = Some("Run Shell Command".to_string());
    ui_command.description = Some("Runs one shell command by its capability id on the attached shell, or on the headless shell state when none is attached. Read the ids and argument schemas with ui_state includeCommands. A command marked destructive, or one the shell refuses because it would replace the document, needs a human approval, which is asked for during the call; if nobody can be asked it answers APPROVAL_REQUIRED, and the same call asks again once somebody can answer. — Führt einen Shell-Befehl anhand seiner Fähigkeitskennung in der angeschlossenen Shell aus, ohne Shell auf dem im Gateway gehaltenen Zustand. Kennungen und Argumentschemas liefert ui_state mit includeCommands. Ein als destruktiv markierter Befehl, oder einer, den die Oberfläche ablehnt, weil er das Dokument ersetzen würde, braucht eine menschliche Freigabe, die während des Aufrufs erfragt wird; kann niemand gefragt werden, antwortet er mit APPROVAL_REQUIRED, und derselbe Aufruf fragt erneut, sobald jemand antworten kann.".to_string());
    ui_command.output_schema = Some(ui_command_output_schema());
    let approvals = ShellApprovals { actions, principal: principal.clone(), session };
    let (command_bridge, command_principal, command_capability) = (bridge.clone(), principal.clone(), ui_command_capability());
    registry
        .register_admitted(ui_command, move || authorize_capability_scopes(&command_principal, &command_capability), move |arguments| ui_command_handler(resolve_bridge(command_bridge.as_ref()), &approvals, arguments))
        .expect("ui_command is a valid tool name");

    let mut job_get = Tool::new("job_get", job_get_input_schema());
    job_get.title = Some("Get Job".to_string());
    job_get.description = Some("Reads the status/progress/result of one session-owned job by handle. — Liest Status, Fortschritt und Ergebnis eines sitzungsgebundenen Auftrags per Handle.".to_string());
    job_get.output_schema = Some(job_snapshot_output_schema("job.get"));
    let get_jobs = jobs.clone();
    registry.register(job_get, move |arguments| job_get_handler(&get_jobs, arguments)).expect("job_get is a valid tool name");

    let mut job_cancel = Tool::new("job_cancel", job_cancel_input_schema());
    job_cancel.title = Some("Cancel Job".to_string());
    job_cancel.description = Some("Requests cooperative cancellation of one running or pending session-owned job by handle. — Fordert den kooperativen Abbruch eines laufenden oder wartenden sitzungsgebundenen Auftrags per Handle an.".to_string());
    job_cancel.output_schema = Some(job_snapshot_output_schema("job.cancel"));
    registry.register(job_cancel, move |arguments| job_cancel_handler(&jobs, arguments)).expect("job_cancel is a valid tool name");
}

//#region 💬️ConversationReply

/// 🔢️ The gateway's own reply-turn counter, for a client that streams without minting ids of its
/// own. Process-wide like [`job_registry`], for the same reason: the shell keys rows by this id and
/// two connections must never hand it the same one.
static NEXT_REPLY_ID: AtomicU64 = AtomicU64::new(1);

/// 💬️ `conversation_reply` — publishes one chunk of the agent's free-text turn to every attached
/// shell. It answers `shells: 0` (never an error) when nobody is looking, because a gateway with no
/// shell attached is an ordinary tier, not a failure; it refuses only when the principal was never
/// granted `shell.converse`, when `text` is missing, or when no `/bridge` exists at all.
pub(crate) fn conversation_reply_handler(policy: &PolicyEngine, principal: &AgentPrincipal, bridge: Option<&Arc<BridgeHandle>>, arguments: serde_json::Value) -> CallToolResult {
    let capability = conversation_reply_capability();
    if let Err(error) = policy.authorize_scopes(principal, &capability) {
        return CallToolResult::tool_error(&error);
    }
    let Some(text) = arguments.get("text").and_then(serde_json::Value::as_str) else {
        return input_invalid("text is required");
    };
    if text.is_empty() {
        return input_invalid("text must not be empty — an empty turn tells the human nothing");
    }
    let reply_id = match arguments.get("replyId") {
        None => format!("rep_{}", NEXT_REPLY_ID.fetch_add(1, Ordering::Relaxed)),
        Some(serde_json::Value::String(reply_id)) if !reply_id.is_empty() => reply_id.clone(),
        Some(_) => return input_invalid("replyId must be a non-empty string when present"),
    };
    let in_reply_to = match arguments.get("inReplyTo") {
        None => None,
        Some(serde_json::Value::String(message_id)) => Some(message_id.clone()),
        Some(_) => return input_invalid("inReplyTo must be a string when present"),
    };
    let complete = match arguments.get("complete") {
        None => true,
        Some(serde_json::Value::Bool(complete)) => *complete,
        Some(_) => return input_invalid("complete must be a boolean when present"),
    };
    let Some(bridge) = bridge else {
        return CallToolResult::tool_error(&bridge_not_running_error());
    };
    let frame = GatewayToShell::AgentReply { reply_id: reply_id.clone(), in_reply_to, text: truncate_conversation_text(text), complete };
    let shells = match bridge.broadcast(frame) {
        Ok(shells) => shells,
        Err(_) => return CallToolResult::tool_error(&GatewayError::new(GatewayErrorCode::Internal, "the shell bridge refused this reply — it exceeds the bridge's per-broadcast admission budget").retryable()),
    };
    CallToolResult::ok(
        vec![ContentBlock::Text { text: format!("published {} chars of reply {reply_id} to {shells} shell(s)", text.chars().count()) }],
        Some(serde_json::json!({ "ok": true, "replyId": reply_id, "complete": complete, "shells": shells })),
    )
}

/// 💬️ Registers `conversation_reply`. Separate from [`register_ui_tools`] because it is the one
/// tool here that is scope-gated, and therefore the one that needs the connection's own principal
/// and policy engine rather than only the bridge slot.
pub fn register_conversation_tools(registry: &mut InMemoryToolRegistry, bridge: Option<BridgeSlot>, actions: Arc<ActionAdapter>, principal: AgentPrincipal) {
    let mut conversation_reply = Tool::new("conversation_reply", conversation_reply_input_schema());
    conversation_reply.title = Some("Reply In Chat".to_string());
    conversation_reply.description = Some("Publishes one chunk of your own free-text turn into the shell's agent panel, so the human reads your answer where they typed their question. Pass the same replyId with complete=false to stream.".to_string());
    conversation_reply.output_schema = Some(conversation_reply_output_schema());
    registry
        .register(conversation_reply, move |arguments| conversation_reply_handler(actions.policy(), &principal, resolve_bridge(bridge.as_ref()), arguments))
        .expect("conversation_reply is a valid tool name");
}

//#endregion 💬️ConversationReply

//#endregion 🔖️ToolHandlers

//#region 🔖️ShellStateProjection

fn panel_summary(state: &serde_json::Value) -> serde_json::Value {
    let mut panels = serde_json::Map::new();
    for anchor in ["top-left", "top-middle", "top-right", "right-middle", "bottom-right", "bottom-middle", "bottom-left", "left-middle"] {
        panels.insert(
            anchor.to_string(),
            serde_json::json!({
                "visible": state.pointer(&format!("/panelsVisible/{anchor}")).cloned().unwrap_or(serde_json::Value::Null),
                "size": state.pointer(&format!("/panelsSize/{anchor}")).cloned().unwrap_or(serde_json::Value::Null),
                "path": state.pointer(&format!("/panelsPath/{anchor}")).cloned().unwrap_or(serde_json::Value::Null),
            }),
        );
    }
    serde_json::Value::Object(panels)
}

fn layout_window_ids(node: &serde_json::Value, ids: &mut Vec<String>) {
    if let Some(id) = node["windowId"].as_str() {
        ids.push(id.to_string());
    }
    node["children"].as_array().into_iter().flatten().for_each(|child| layout_window_ids(child, ids));
}

/// 🪟️ The windows the shell observes on screen; a shell that paints none answers from its stored arrangement.
fn window_list(state: &serde_json::Value) -> Vec<serde_json::Value> {
    if let Some(observed) = state["observedWindows"].as_array().filter(|observed| !observed.is_empty()) {
        return observed.clone();
    }
    let mut windows = state["extraWindows"].as_array().cloned().unwrap_or_default();
    let mut placed = Vec::new();
    layout_window_ids(&state["shellLayout"], &mut placed);
    for window_id in placed {
        if !windows.iter().any(|window| window["windowId"].as_str() == Some(window_id.as_str())) {
            windows.push(serde_json::json!({ "windowId": window_id }));
        }
    }
    windows
}

fn window_entries(state: &serde_json::Value) -> Vec<serde_json::Value> {
    let windows = window_list(state);
    let titles = state.get("windowTitlesById").cloned().unwrap_or_else(|| serde_json::json!({}));
    let icons = state.get("windowIconsById").cloned().unwrap_or_else(|| serde_json::json!({}));
    let active_window_id = state.get("activeWindowId").and_then(serde_json::Value::as_str);
    windows
        .iter()
        .map(|window| {
            let window_id = window.get("windowId").and_then(serde_json::Value::as_str).unwrap_or_default();
            serde_json::json!({
                "windowId": window_id,
                "kind": window.get("kind").cloned().unwrap_or(serde_json::Value::Null),
                "title": titles.get(window_id).cloned().unwrap_or(serde_json::Value::Null),
                "icon": icons.get(window_id).cloned().unwrap_or(serde_json::Value::Null),
                "focused": active_window_id == Some(window_id),
            })
        })
        .collect()
}

fn read_window_resource(bridge: Option<&Arc<BridgeHandle>>, window_id: Option<&str>) -> Result<Vec<ResourceContent>, GatewayError> {
    let (state, origin) = current_shell_state(bridge)?;
    let windows = window_entries(&state);
    match window_id {
        Some(window_id) => match windows.into_iter().find(|window| window.get("windowId").and_then(serde_json::Value::as_str) == Some(window_id)) {
            Some(window) => Ok(vec![ResourceContent { uri: format!("semio://window/{window_id}"), mime_type: Some("application/json".to_string()), text: Some(window.to_string()), blob: None }]),
            None => Err(GatewayError::new(GatewayErrorCode::NotFound, format!("no such window: {window_id}"))),
        },
        None => {
            let payload = serde_json::json!({ "shell": origin.as_str(), "activeWindowId": state.get("activeWindowId").cloned().unwrap_or(serde_json::Value::Null), "windows": windows, "panels": panel_summary(&state) });
            Ok(vec![ResourceContent { uri: "semio://window".to_string(), mime_type: Some("application/json".to_string()), text: Some(payload.to_string()), blob: None }])
        }
    }
}

fn read_active_context_resource(bridge: Option<&Arc<BridgeHandle>>) -> Result<Vec<ResourceContent>, GatewayError> {
    let (state, origin) = current_shell_state(bridge)?;
    let payload = serde_json::json!({
        "shell": origin.as_str(),
        "revision": state.get("revision").cloned().unwrap_or(serde_json::Value::Null),
        "activeWindowId": state.get("activeWindowId").cloned().unwrap_or(serde_json::Value::Null),
        "activeToolId": state.get("activeToolId").cloned().unwrap_or(serde_json::Value::Null),
        "activeUtilityByWindow": state.get("activeUtilityByWindow").cloned().unwrap_or_else(|| serde_json::json!({})),
        "activeExampleId": state.get("activeExampleId").cloned().unwrap_or(serde_json::Value::Null),
        "openWithFocusRole": state.get("openWithFocusRole").cloned().unwrap_or(serde_json::Value::Null),
        "activeTutorialId": state.get("activeTutorialId").cloned().unwrap_or(serde_json::Value::Null),
        "uiLocale": state.get("uiLocale").cloned().unwrap_or(serde_json::Value::Null),
        "uiThemeId": state.get("uiThemeId").cloned().unwrap_or(serde_json::Value::Null),
        "uiAppearance": state.get("uiAppearance").cloned().unwrap_or(serde_json::Value::Null),
        "uiLayout": state.get("uiLayout").cloned().unwrap_or(serde_json::Value::Null),
        "uiTerminology": state.get("uiTerminology").cloned().unwrap_or(serde_json::Value::Null),
        "operationRevealDelayMs": state.get("operationRevealDelayMs").cloned().unwrap_or(serde_json::Value::Null),
    });
    Ok(vec![ResourceContent { uri: "semio://ui/active-context".to_string(), mime_type: Some("application/json".to_string()), text: Some(payload.to_string()), blob: None }])
}

fn observed_selection_owner<'a>(state: &'a serde_json::Value, window_id: &str) -> Option<(&'a str, &'a str)> {
    let windows = state.get("observedWindows")?.as_array()?;
    if !windows.iter().any(|entry| entry["windowId"].as_str() == Some(window_id)) { return None; }
    let owner = state.get("selectionRoutesByWindow")?.get(window_id)?;
    let instance_id = owner.get("instanceId")?.as_str()?;
    let plugin_id = owner.get("ownerPluginId")?.as_str()?;
    Some((instance_id, plugin_id))
}

/// 🎯️ Projects shell focus and the addressed instance's bounded local interaction capture.
fn read_selection_resource(bridge: Option<&Arc<BridgeHandle>>, window_id: Option<&str>) -> Result<Vec<ResourceContent>, GatewayError> {
    let uri = window_id.map(|id| format!("semio://ui/selection/{id}")).unwrap_or_else(|| "semio://ui/selection".to_string());
    let Some((bridge, connection)) = bridge.and_then(|bridge| active_shell_connection(bridge).map(|connection| (bridge, connection))) else {
        let (state, origin) = current_shell_state(None)?;
        return Ok(vec![selection_contents(uri, origin, &state, window_id.or(state["activeWindowId"].as_str()), None)]);
    };
    let state = published_shell_state(bridge, connection)?;
    let active = state.get("activeWindowId").and_then(serde_json::Value::as_str);
    let target = window_id.or(active);
    let instances = bridge.last_instances(connection).unwrap_or_default();
    let matching: Vec<_> = instances.iter().filter(|entry| target.is_some_and(|window| entry.window_ids.iter().any(|id| id == window))).collect();
    let selection_changed = || GatewayError::new(GatewayErrorCode::PluginUnavailable, "the selected instance changed during the interaction read").retryable();
    let current_shell = || {
        let current = published_shell_state(bridge, connection)?;
        if active_shell_connection(bridge) != Some(connection) || (window_id.is_none() && current.get("activeWindowId").and_then(serde_json::Value::as_str) != active) {
            return Err(selection_changed());
        }
        Ok(current)
    };
    let capture = |instance, window| semio_os_mcp_shell_channel::shell_channel::read_shell_local_interaction(bridge, connection, instance, window)
        .map_err(|message| GatewayError::new(GatewayErrorCode::PluginUnavailable, message).retryable());
    let selection = match matching.as_slice() {
        [instance] => {
            let capture = capture(&instance.instance_id, target)?;
            current_shell()?;
            if !bridge.last_instances(connection).is_some_and(|entries| entries.contains(instance)) { return Err(selection_changed()); }
            Some(serde_json::json!({"instanceId": instance.instance_id, "artifactRef": instance.artifact_ref, "capture": capture}))
        }
        [] => match target.and_then(|window| observed_selection_owner(&state, window).map(|owner| (window, owner))) {
            Some((window, (instance_id, plugin_id))) => {
                let capture = capture(instance_id, Some(window))?;
                let current = current_shell()?;
                if observed_selection_owner(&current, window) != Some((instance_id, plugin_id)) { return Err(selection_changed()); }
                Some(serde_json::json!({"instanceId": instance_id, "capture": capture}))
            }
            None => None,
        },
        _ => return Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, "multiple instances own the requested window").retryable()),
    };
    Ok(vec![selection_contents(uri, ShellOrigin::Attached, &state, target, selection)])
}

fn selection_contents(uri: String, origin: ShellOrigin, state: &serde_json::Value, target: Option<&str>, selection: Option<serde_json::Value>) -> ResourceContent {
    let status = match (target, &selection) {
        (None, _) => "no-active-window",
        (Some(_), Some(_)) => "available",
        (Some(_), None) => "unavailable",
    };
    let field = |name: &str| state.get(name).cloned().unwrap_or(serde_json::Value::Null);
    let payload = serde_json::json!({
        "shell": origin.as_str(),
        "revision": field("revision"),
        "selectedConflictId": field("selectedConflictId"),
        "activeWindowId": field("activeWindowId"),
        "activeToolId": field("activeToolId"),
        "windowId": target,
        "selectionStatus": status,
        "untrusted": selection.map(|capture| untrusted_capability_output(capture, None, None)),
    });
    ResourceContent { uri, mime_type: Some("application/json".to_string()), text: Some(payload.to_string()), blob: None }
}

fn read_job_resource(handle: &str, access: Option<&JobAccess>) -> Result<Vec<ResourceContent>, GatewayError> {
    let access = access.ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, "no job owner is bound to this session"))?;
    let job_id = access.local_job_id(handle, job_now_ms())?;
    match job_registry().snapshot(&job_id) {
        Some(snapshot) => Ok(vec![ResourceContent { uri: format!("semio://job/{handle}"), mime_type: Some("application/json".to_string()), text: Some(access.paged(snapshot.to_json()).to_string()), blob: None }]),
        None => Err(no_such_job_error(&job_id)),
    }
}

/// 🖥️ The UI/job resource entries to advertise in `resources/list` — presence never depends on
/// tier (§ module doc); `bridge` is accepted for signature symmetry with `read_ui_resource`, not
/// read (the returned list is identical bare/headless/attached, matching
/// `WorkspaceResourceRegistry::list`'s own convention for `semio://workspace`).
pub fn ui_resources(_bridge: Option<&BridgeSlot>) -> Vec<Resource> {
    vec![
        Resource {
            uri: "semio://window".to_string(),
            name: "ui-windows".to_string(),
            title: Some("Windows & panels".to_string()),
            description: Some("Window/panel inventory of the attached shell's ShellState, or of the headless shell state (`shell` says which)".to_string()),
            mime_type: Some("application/json".to_string()),
            size: None,
        },
        Resource {
            uri: "semio://ui/active-context".to_string(),
            name: "ui-active-context".to_string(),
            title: Some("Active UI context".to_string()),
            description: Some("Active window/tool/utility/example/locale/theme of the attached or headless shell".to_string()),
            mime_type: Some("application/json".to_string()),
            size: None,
        },
        Resource {
            uri: "semio://ui/agent-messages".to_string(),
            name: "ui-agent-messages".to_string(),
            title: Some("Messages from the human".to_string()),
            description: Some("Turns the human typed into the shell's agent chat panel, oldest first. Reading removes nothing; read semio://ui/agent-messages/after/{messageId} for the turns after one you have seen. — Nachrichten, die der Mensch im Agenten-Chat der Shell geschrieben hat, älteste zuerst. Lesen entfernt nichts; semio://ui/agent-messages/after/{messageId} liefert die Nachrichten nach einer bereits gesehenen.".to_string()),
            mime_type: Some("application/json".to_string()),
            size: None,
        },
        Resource {
            uri: "semio://ui/selection".to_string(),
            name: "ui-selection".to_string(),
            title: Some("UI selection".to_string()),
            description: Some("Shell selection and the focused app instance local interaction capture, with app-authored values inside untrusted content".to_string()),
            mime_type: Some("application/json".to_string()),
            size: None,
        },
    ]
}

/// 🖥️ The UI/job resource TEMPLATES to advertise in `resources/templates/list` — split from
/// [`ui_resources`] because `semio://window/{windowId}`/`semio://job/{jobHandle}` are parametrized
/// (`ResourceTemplate`, not `Resource`); not in the W6 contract's original shape, added because
/// `semio://job/{id}` has nowhere else to be listed (see this file's W6 report).
pub fn ui_resource_templates() -> Vec<ResourceTemplate> {
    vec![
        ResourceTemplate { uri_template: "semio://window/{windowId}".to_string(), name: "ui-window".to_string(), title: Some("One window".to_string()), description: Some("One extra window's title/icon/focus state".to_string()), mime_type: Some("application/json".to_string()) },
        ResourceTemplate { uri_template: "semio://ui/agent-messages/after/{messageId}".to_string(), name: "ui-agent-messages-after".to_string(), title: Some("Newer messages from the human".to_string()), description: Some("The turns the human typed after the one with this messageId".to_string()), mime_type: Some("application/json".to_string()) },
        ResourceTemplate { uri_template: "semio://ui/selection/{windowId}".to_string(), name: "ui-window-selection".to_string(), title: Some("Window selection".to_string()), description: Some("Local interaction selection of one window's app instance".to_string()), mime_type: Some("application/json".to_string()) },
        ResourceTemplate { uri_template: "semio://result/{sha256}/{page}".to_string(), name: "result-page".to_string(), title: Some("One page of a large result".to_string()), description: Some("Page N, from 0, of a result an answer summarised with `paged: true`; the pages in order are its JSON text".to_string()), mime_type: Some("text/plain".to_string()) },
        ResourceTemplate { uri_template: "semio://job/{jobHandle}".to_string(), name: "job".to_string(), title: Some("One job".to_string()), description: Some("Status/progress/result for one session-owned job handle".to_string()), mime_type: Some("application/json".to_string()) },
    ]
}

/// 🖥️ Answers `semio://window[/…]`, `semio://ui/active-context`, `semio://ui/selection`,
/// `semio://job/{id}`; returns `None` when `uri` is not one of ours so the composing registry can
/// fall through to its own `NOT_FOUND`. `_workspace` is accepted for signature symmetry (today's UI
/// projections read only the bridge's `ShellState` mirror, per design requirement #1).
pub fn read_ui_resource(uri: &str, bridge: Option<&BridgeSlot>, _workspace: Option<&Arc<HeadlessWorkspace>>, jobs: Option<&JobAccess>) -> Option<Result<Vec<ResourceContent>, GatewayError>> {
    let bridge = resolve_bridge(bridge);
    if let Some(job_id) = uri.strip_prefix("semio://job/") {
        return Some(read_job_resource(job_id, jobs));
    }
    if let Some(rest) = uri.strip_prefix(semio_os_mcp_wire::paged_result::RESULT_RESOURCE_PREFIX) {
        return Some(jobs.ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, "no job owner is bound to this session")).and_then(|access| access.read_result_page(rest)));
    }
    if let Some(window_id) = uri.strip_prefix("semio://window/") {
        return Some(read_window_resource(bridge, Some(window_id)));
    }
    if let Some(message_id) = uri.strip_prefix("semio://ui/agent-messages/after/") {
        return Some(read_agent_messages_resource(bridge, uri, Some(message_id)));
    }
    if let Some(window_id) = uri.strip_prefix("semio://ui/selection/") {
        return Some(read_selection_resource(bridge, Some(window_id)));
    }
    match uri {
        "semio://window" => Some(read_window_resource(bridge, None)),
        "semio://ui/active-context" => Some(read_active_context_resource(bridge)),
        "semio://ui/selection" => Some(read_selection_resource(bridge, None)),
        "semio://ui/agent-messages" => Some(read_agent_messages_resource(bridge, uri, None)),
        _ => None,
    }
}

/// 💬️ The receiving half of the agent chat panel: the turns the human typed at the agent, kept for every reader, and the
/// read-once notices about runs that were held after their call had answered.
fn read_agent_messages_resource(bridge: Option<&Arc<BridgeHandle>>, uri: &str, after: Option<&str>) -> Result<Vec<ResourceContent>, GatewayError> {
    let bridge = bridge.ok_or_else(bridge_not_running_error)?;
    let connection = active_shell_connection(bridge).ok_or_else(no_shell_attached_error)?;
    let messages: Vec<serde_json::Value> = bridge
        .agent_messages(connection, after)
        .into_iter()
        .map(|message| serde_json::json!({ "messageId": message.message_id, "text": message.text, "receivedAtMs": message.received_at_ms }))
        .collect();
    let body = serde_json::json!({ "connection": connection.to_string(), "messages": messages, "notices": bridge.take_agent_notices(connection) });
    Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }])
}

//#endregion 🔖️ShellStateProjection

//#region 🔖️Schemas
//#endregion 🔖️Schemas

//#region 🧪️Tests
//#endregion 🧪️Tests

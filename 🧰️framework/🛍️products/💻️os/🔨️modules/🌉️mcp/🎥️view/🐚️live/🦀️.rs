//! 🐚️ The view tools on an attached shell: `view_get` and `view_apply` read and drive the live session a person is looking at, over the same bridge route `ui_state` and `ui_command` use.

use super::*;
use semio_os_mcp_bridge::session::{BridgeHandle, ShellConnectionId};
use semio_os_mcp_bridge::shell_command_dispatch::BridgeSlot;
use semio_os_mcp_port::channel_port::Fault;
use semio_os_mcp_shell_channel::shell_channel::{SHELL_APP_COMMAND_TIMEOUT_MS, SHELL_CHANNEL_PAYLOAD_VERSION, SessionChannelBinding, read_shell_local_interaction, shell_app_request};
use semio_os_shell::ShellCommand;
use std::time::Duration;

/// 🪟️ The shell instance that shows one artifact.
pub struct LiveSession {
    handle: Arc<BridgeHandle>,
    connection: ShellConnectionId,
    instance_id: String,
    plugin_id: String,
    app_id: String,
    window_ids: Vec<String>,
}

/// 🔎️ The attached shell's instance of `artifactRef`, when exactly one shell relays app commands and has it open.
pub fn live_session(bridge: Option<&BridgeSlot>, arguments: &Value) -> Result<Option<LiveSession>, GatewayError> {
    let Some((handle, connection)) = SessionChannelBinding::new(bridge.cloned()).relay_connection() else { return Ok(None) };
    let artifact_ref = arguments["artifactRef"].as_str().ok_or_else(|| invalid("artifactRef is required"))?;
    let entries = handle.last_instances(connection).unwrap_or_default();
    let shown: Vec<_> = entries.iter().filter(|entry| entry.artifact_ref == artifact_ref).collect();
    let named = arguments["instanceId"].as_str();
    let chosen: Vec<_> = shown.iter().filter(|entry| named.is_none_or(|id| entry.instance_id == id)).collect();
    match chosen.as_slice() {
        [] if named.is_none() => Ok(None),
        [entry] => Ok(Some(LiveSession { instance_id: entry.instance_id.clone(), plugin_id: entry.plugin_id.clone(), app_id: entry.app_id.clone(), window_ids: entry.window_ids.clone(), handle, connection })),
        _ => Err(invalid(format!("`{artifact_ref}` is open in {} shell instances; name one of them as `instanceId`: {}", shown.len(), shown.iter().map(|entry| entry.instance_id.as_str()).collect::<Vec<_>>().join(", ")))),
    }
}

fn refused(fault: Fault) -> GatewayError {
    let code = match fault.code.as_str() {
        "budget.exceeded" => GatewayErrorCode::BudgetExceeded,
        "plugin.unavailable" | "channel.not-wired" => GatewayErrorCode::PluginUnavailable,
        "capability.not-found" => GatewayErrorCode::NotFound,
        "capability-denied" | "viewer.read-only" => GatewayErrorCode::PermissionDenied,
        _ => GatewayErrorCode::PreconditionFailed,
    };
    GatewayError::new(code, format!("{}: {}", fault.code, fault.message))
}

impl LiveSession {
    fn request(&self, mut payload: Value) -> Result<AppFrame, GatewayError> {
        payload["version"] = json!(SHELL_CHANNEL_PAYLOAD_VERSION);
        let frames = shell_app_request(&self.handle, self.connection, &self.instance_id, payload, Duration::from_millis(SHELL_APP_COMMAND_TIMEOUT_MS), &scope()).map_err(refused)?;
        match <[AppFrame; 1]>::try_from(frames) {
            Ok([AppFrame::Error(fault)]) => Err(refused(fault)),
            Ok([frame]) => Ok(frame),
            Err(frames) => Err(internal(format!("the shell answered with {} frames", frames.len()))),
        }
    }

    fn state(&self, payload: Value) -> Result<Value, GatewayError> {
        match self.request(payload)? {
            AppFrame::State(state) => Ok(state),
            other => Err(internal(format!("unexpected shell frame: {other:?}"))),
        }
    }

    fn view(&self) -> Result<Value, GatewayError> {
        self.state(json!({ "kind": "readViewState" }))
    }

    fn selection(&self) -> Result<AppFrame, GatewayError> {
        read_shell_local_interaction(&self.handle, self.connection, &self.instance_id, None).map(AppFrame::State).map_err(|message| GatewayError::new(GatewayErrorCode::PluginUnavailable, message))
    }

    fn command(&self, command: &ShellCommand) -> Result<(), GatewayError> {
        crate::ui::shell_state::execute_shell_command(Some(&self.handle), command).map(|_| ())
    }

    fn header(&self, artifact_ref: &str) -> Value {
        json!({ "artifactRef": artifact_ref, "pluginId": self.plugin_id, "appId": self.app_id, "session": "attached", "instanceId": self.instance_id })
    }

    /// 👁️ The live `view_get`.
    pub fn view_get(&self, workspace: &HeadlessWorkspace, arguments: &Value) -> Result<Value, GatewayError> {
        let described = describe(workspace, &self.plugin_id, &self.app_id, arguments)?;
        let wanted = wanted_facets(arguments);
        let mut report = self.header(arguments["artifactRef"].as_str().unwrap_or_default());
        if wanted.contains(&"view") {
            view_facet(&mut report, &self.view()?, &described.app);
        }
        if wanted.contains(&"verbs") {
            verbs_facet(&mut report, &described.verbs, arguments)?;
        }
        let reads: Vec<(&str, Option<&str>)> = [("selection", None), ("config", Some("readConfigState")), ("windowConfigs", Some("readWindowConfigState")), ("draft", Some("readDraftState"))].into_iter().filter(|(name, _)| wanted.contains(name)).collect();
        if reads.is_empty() {
            return Ok(report);
        }
        let mut content = serde_json::Map::new();
        let total = reads.len();
        for (index, (name, kind)) in reads.into_iter().enumerate() {
            if active_request_cancel_requested() {
                return Err(GatewayError::new(GatewayErrorCode::Cancelled, "the view read was cancelled"));
            }
            publish_call_progress(index as f64 / total as f64, name);
            let read = match kind {
                Some(kind) => self.request(json!({ "kind": kind })),
                None => self.selection(),
            };
            content.insert(name.to_string(), facet(read)?);
        }
        let revision = match self.request(json!({ "kind": "readHistory" }))? {
            AppFrame::HistorySnapshot(revision) => revision,
            other => return Err(internal(format!("unexpected frame from readHistory: {other:?}"))),
        };
        report["untrusted"] = untrusted_capability_output(Value::Object(content), Some(&revision), Some(&described.artifact_kind));
        Ok(report)
    }

    /// 🎬️ The live `view_apply`: window, tool and utility through the shell's own commands, mode and framework view verbs
    /// through the live session, declared verbs through the action gate. A call that fails puts the view back and says
    /// what it had changed.
    pub fn view_apply(&self, workspace: &HeadlessWorkspace, actions: &ActionAdapter, principal: &AgentPrincipal, session: &SessionHandle, arguments: &Value) -> Result<Value, GatewayError> {
        let artifact_ref = arguments["artifactRef"].as_str().unwrap_or_default();
        let described = describe(workspace, &self.plugin_id, &self.app_id, arguments)?;
        let (change, verb_id) = host_change(arguments)?;
        let verb = verb_id.map(|id| find_verb(&described.verbs, &self.app_id, id)).transpose()?;
        if let Some(window) = change["window"].as_str() {
            if !self.window_ids.iter().any(|id| id == window) {
                return Err(invalid(format!("the shell shows no window `{window}`; it has: {}", self.window_ids.join(", "))));
            }
        }
        if let Some(verb) = verb.filter(|verb| verb["framework"] != false) {
            require_view_verb(actions, principal, &described.catalog, verb, verb["verbId"].as_str().unwrap_or_default())?;
        }
        require_expected_revision(arguments, || self.request(json!({ "kind": "readHistory" })))?;
        let before = self.view()?;
        let mut changed = Vec::new();
        self.apply(&change, &before, &mut changed)
            .and_then(|()| {
                let mut report = self.header(artifact_ref);
                report["changed"] = json!(changed);
                report["audience"] = Value::Null;
                report["invocation"] = Value::Null;
                if let Some(verb) = verb {
                    report["audience"] = verb["audience"].clone();
                    let capability_id = verb["verbId"].as_str().unwrap_or_default().to_string();
                    let input = arguments.get("input").cloned().unwrap_or_else(|| json!({}));
                    report["invocation"] = if verb["framework"] == false {
                        let target = ActionTarget { instance_id: Some(self.instance_id.clone()), plugin_id: Some(self.plugin_id.clone()), app_id: Some(self.app_id.clone()), artifact_ref: Some(artifact_ref.to_string()), window_id: None, mode_id: None };
                        let instance = actions.view_target_instance(&described.catalog, &capability_id, &target)?;
                        invoke_verb(actions, &described.catalog, principal, session, instance, capability_id, input, None, arguments)?
                    } else {
                        let ran = self.state(json!({ "kind": "viewRun", "capabilityId": capability_id, "input": input }))?;
                        json!({ "capabilityId": capability_id, "status": "SUCCEEDED", "untrusted": untrusted_capability_output(ran, None, Some(&described.artifact_kind)) })
                    };
                }
                report["view"] = self.view()?;
                Ok(report)
            })
            .map_err(|error| {
                if changed.is_empty() {
                    return error;
                }
                let restored = self.restore(&before, &changed);
                error.with_context(json!({ "viewChanged": changed, "viewRestored": restored }))
            })
    }

    fn apply(&self, change: &Value, before: &Value, changed: &mut Vec<&'static str>) -> Result<(), GatewayError> {
        if let Some(mode) = change["mode"].as_str() {
            self.state(json!({ "kind": "viewRun", "modeId": mode }))?;
            changed.push("mode");
        }
        if let Some(window) = change["window"].as_str() {
            self.command(&ShellCommand::FocusWindow { window_id: Some(window.to_string()) })?;
            changed.push("window");
        }
        if let Some(tool) = change.get("tool") {
            self.command(&ShellCommand::SetActiveTool { tool_id: tool.as_str().map(str::to_string) })?;
            changed.push("tool");
        }
        if let Some(utility) = change.get("utility") {
            let window_id = match change["window"].as_str() {
                Some(window) => window.to_string(),
                None => self.focused_window(before)?,
            };
            self.command(&ShellCommand::SetActiveUtility { window_id, utility_id: utility.as_str().map(str::to_string) })?;
            changed.push("utility");
        }
        Ok(())
    }

    fn focused_window(&self, view: &Value) -> Result<String, GatewayError> {
        view["focusedWindowId"].as_str().or_else(|| view["windowId"].as_str()).or_else(|| self.window_ids.first().map(String::as_str)).map(str::to_string).ok_or_else(|| invalid("the shell has no window to carry a utility"))
    }

    /// ⏪️ Puts back what `changed` names as `before` had it; `false` when any part could not be put back.
    fn restore(&self, before: &Value, changed: &[&str]) -> bool {
        let text = |field: &str| before[field].as_str().map(str::to_string);
        let mut restored = true;
        if changed.contains(&"mode") {
            restored &= text("activeModeId").is_some_and(|mode| self.state(json!({ "kind": "viewRun", "modeId": mode })).is_ok());
        }
        if changed.contains(&"window") {
            restored &= self.focused_window(before).is_ok_and(|window| self.command(&ShellCommand::FocusWindow { window_id: Some(window) }).is_ok());
        }
        if changed.contains(&"tool") || changed.contains(&"mode") {
            restored &= self.command(&ShellCommand::SetActiveTool { tool_id: text("activeToolId") }).is_ok();
        }
        if changed.contains(&"utility") {
            restored &= self.focused_window(before).is_ok_and(|window_id| self.command(&ShellCommand::SetActiveUtility { window_id, utility_id: text("activeUtilityId") }).is_ok());
        }
        restored
    }
}

//! 💬️ Agent conversation of the bridge session: the conversation record and its turn operations. See [`super`].

use super::*;
use semio_os_mcp_foundation::handles::{Attachment, HandleKind, HandleTable, SessionHandle};

/// 💬️ Publishes tool calls through the actual bridge and the gateway-owned handle table.
pub struct AgentConversation {
    pub bridge: BridgeSlot,
    pub label: String,
    handles: Arc<HandleTable>,
    session: SessionHandle,
    active: Mutex<HashMap<String, (String, Option<Arc<BridgeHandle>>)>>,
}

impl AgentConversation {
    /// 🏗️ Retains the connected gateway session that owns these tool calls.
    pub fn new(bridge: BridgeSlot, label: impl Into<String>, handles: Arc<HandleTable>, session: SessionHandle) -> Self {
        Self { bridge, label: label.into(), handles, session, active: Mutex::new(HashMap::new()) }
    }

    pub fn label(&self) -> &str { &self.label }

    /// 🛠️ Issues the bridge an owner-bound handle before the real handler runs.
    pub fn begin_tool_call(&self, tool_name: &str, arguments: &serde_json::Value) -> String {
        let job_id = job_registry().begin("toolCall");
        let invocation_id = self.handles.mint(HandleKind::Job, self.session.clone(), Attachment::Other { label: "conversation".into() }, serde_json::json!({ "version": 1, "kind": "conversation", "jobId": job_id.clone() }), bridge_wall_now_ms());
        let bridge = self.bridge.get().cloned();
        if let Some(handle) = bridge.as_ref() { handle.bind_agent_job(&invocation_id, self.handles.clone(), self.session.clone()); }
        self.active.lock().expect("conversation jobs lock poisoned").insert(invocation_id.clone(), (job_id.clone(), bridge.clone()));
        job_registry().report_progress(&job_id, 0.0, Some(tool_name.to_string()));
        let rendered = if arguments.is_null() { String::new() } else { truncate_conversation_text(&serde_json::to_string(arguments).unwrap_or_default()) };
        if let Some(handle) = bridge {
            if handle.broadcast(GatewayToShell::AgentToolCall { invocation_id: invocation_id.clone(), tool_name: tool_name.to_string(), arguments: rendered }).is_err() { handle.unbind_agent_job(&invocation_id); }
            let _ = handle.broadcast(GatewayToShell::AgentPresence { active: true, label: self.label.clone(), invocation_id: Some(invocation_id.clone()) });
        }
        invocation_id
    }

    /// 🧾️ Settles only the job owned by this conversation and retires its bridge admission.
    pub fn finish_tool_call(&self, invocation_id: &str, tool_name: &str, ok: bool, summary: &str) {
        let Some((job_id, bridge)) = self.active.lock().expect("conversation jobs lock poisoned").remove(invocation_id) else { return };
        if let Some(handle) = bridge.as_ref() { handle.unbind_agent_job(invocation_id); }
        let registry = job_registry();
        if registry.is_cancel_requested(&job_id) { registry.mark_cancelled(&job_id); }
        else if ok { registry.succeed(&job_id, serde_json::json!({ "tool": tool_name })); }
        else { registry.fail(&job_id, GatewayError::new(GatewayErrorCode::Internal, summary.to_string())); }
        let _ = self.handles.mark_terminal(invocation_id, bridge_wall_now_ms());
        if let Some(handle) = bridge {
            let _ = handle.broadcast(GatewayToShell::AgentToolResult { invocation_id: invocation_id.to_string(), tool_name: tool_name.to_string(), ok, summary: truncate_conversation_text(summary) });
            let _ = handle.broadcast(GatewayToShell::AgentPresence { active: false, label: self.label.clone(), invocation_id: None });
        }
    }
}

impl Drop for AgentConversation {
    fn drop(&mut self) {
        for (handle, (_, bridge)) in self.active.get_mut().expect("conversation jobs lock poisoned").drain() {
            if let Some(bridge) = bridge { bridge.unbind_agent_job(&handle); }
        }
    }
}

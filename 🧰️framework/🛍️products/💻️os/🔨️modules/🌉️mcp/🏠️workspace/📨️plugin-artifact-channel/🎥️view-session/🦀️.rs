//! 🎥️ The headless view session of the plugin artifact channel: stateful verbs and the paged local-interaction read. See [`super`].

use super::*;
use semio_framework::kernel::{Effect, Event};
use semio_os_mcp_port::channel_port::{OwnedViewModel, REPLACEMENT_APPROVAL_FAULT_CODE, ViewReply, action_input_arguments};

#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 📥️ Keeps every app frame a turn publishes while a paged read is open; its pages answer no command sequence.
    pub(super) fn capture_local_interaction(&mut self, instance: u32, effect: &Effect) {
        let Some(inbox) = self.local_inbox.as_mut() else { return };
        if let Some(payload) = shell_app_frame_payload(instance, effect) {
            if inbox.len() < LOCAL_INTERACTION_INBOX_FRAMES {
                inbox.push(payload.to_vec());
            }
        }
    }

    /// ▶️ Runs one declared action or command statefully in the guest under the session's view state, then settles the work it deferred.
    pub(crate) fn run_view_verb(&mut self, instance: u32, capability_id: &str, input: &serde_json::Value, mut view: OwnedViewModel, scope: &ActivationScope) -> Result<ViewReply, Fault> {
        let arguments = action_input_arguments(input).map_err(|detail| Self::not_wired("view_apply", detail))?;
        let invocation = match self.addressed_command_invocation(capability_id, arguments.clone()) {
            Some(command) => semio_framework_value::ToValue::to_value(&command),
            None => {
                let mut action = self.addressed_action_invocation(capability_id, Some(&view), || Ok(arguments))?;
                if let Some(mode) = view.active_mode_id.clone() {
                    action.address.mode_id = mode;
                }
                if action.address.window_kind_id == "*" {
                    let owns = |id: &str| view.window_instances.iter().any(|window| window.id == id);
                    if let Some(target) = view.window_id.as_deref().or(view.focused_window_id.as_deref()).filter(|id| owns(id)).or_else(|| view.window_instances.first().map(|w| w.id.as_str())) {
                        action.address.window_instance_id = target.to_string();
                    }
                }
                if let Some(projected) = view.for_window_instance(&action.address.window_instance_id) {
                    view = projected.into();
                }
                semio_framework_value::ToValue::to_value(&action)
            }
        };
        let command = store::pack_rt::encode_wire_value(&invocation);
        self.unapplied_load = false;
        let view_state = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&view));
        let reply = match self.exchange_one_real_scoped(instance, store::AppCommand::Command { seq: 0, command, view_state }, scope)? {
            store::AppFrame::Invocation { output, diagnostics, mutations, .. } => {
                let decoded = |bytes: &[u8], what: &str| -> Result<Option<serde_json::Value>, Fault> {
                    if bytes.is_empty() {
                        return Ok(None);
                    }
                    Ok(Some(store::pack_rt::decode_wire_value(bytes).map_err(|error| Self::not_wired(what, error))?.into()))
                };
                let rows = |value: Option<serde_json::Value>| value.and_then(|value| value.as_array().cloned()).unwrap_or_default();
                ViewReply::Ran {
                    output: decoded(&output, "decoding command output")?,
                    mutations: rows(decoded(&mutations, "decoding command mutations")?).len(),
                    diagnostics: rows(decoded(&diagnostics, "decoding command diagnostics")?).iter().map(serde_json::Value::to_string).collect(),
                }
            }
            store::AppFrame::Error { fault, .. } => return Err(decode_guest_fault(&fault)),
            other => return Err(Self::not_wired("view_apply", format!("the guest answered the stateful command with {}", app_frame_tag(&other)))),
        };
        self.settle_view_turns(instance, scope)?;
        let restored = !self.take_restored_documents().is_empty();
        if std::mem::take(&mut self.unapplied_load) || restored {
            return Err(Fault { code: REPLACEMENT_APPROVAL_FAULT_CODE.to_string(), message: format!("`{capability_id}` would replace the whole document; nothing was loaded. Run it with action_invoke, which asks a human — `{capability_id}` würde das ganze Dokument ersetzen; nichts wurde geladen. Mit action_invoke ausführen, das einen Menschen fragt") });
        }
        Ok(reply)
    }

    /// ⏳️ Wakes the guest until it is idle, answering the extension invocations it raises on the way.
    fn settle_view_turns(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        let deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
        let mut owed: Vec<Event> = Vec::new();
        loop {
            if self.spawned_jobs.is_empty() {
                scope.checkpoint()?;
                if std::time::Instant::now() >= deadline {
                    return Err(Self::budget_fault("the view session's deferred work did not settle within"));
                }
            }
            let invocations = self.take_deferred_invocations();
            owed.extend(self.settle_invocations(instance, &invocations, scope)?);
            let job_scope = self.owe_spawned_jobs(instance, &mut owed, scope)?;
            if owed.is_empty() {
                owed.push(Event::Wake);
            }
            let (idle, admitted) = self.with_native_turn_scoped_disposition(instance, &owed[..1], job_scope.as_ref().unwrap_or(scope), |channel, turn| {
                for effect in &turn.effects {
                    channel.note_deferred(effect);
                    channel.capture_job_refusal(instance, effect);
                    channel.capture_local_interaction(instance, effect);
                }
                Ok(matches!(turn.status, semio_framework::kernel::TurnStatus::Idle) && turn.next_wake.is_none())
            })?;
            if admitted {
                owed.remove(0);
            }
            self.settle_spawned_jobs(&owed, idle && admitted)?;
            if idle && admitted && owed.is_empty() && invocations.is_empty() && self.spawned_jobs.is_empty() {
                return Ok(());
            }
        }
    }

    /// 🎯️ Reads the guest's local interaction slice (selection, mode, granularity) page by page, acknowledging each page.
    pub(crate) fn read_view_selection(&mut self, instance: u32, scope: &ActivationScope) -> Result<serde_json::Value, Fault> {
        self.local_inbox = Some(Vec::new());
        let read = self.drive_view_selection(instance, scope);
        self.local_inbox = None;
        read
    }

    fn drive_view_selection(&mut self, instance: u32, scope: &ActivationScope) -> Result<serde_json::Value, Fault> {
        let request_id = self.next_seq;
        self.query_local_interaction(instance, store::LocalInteractionQueryCommand::Read { request_id }, scope)?;
        let deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
        let mut bytes = Vec::new();
        let mut terminal = false;
        loop {
            scope.checkpoint()?;
            let frames = self.local_inbox.replace(Vec::new()).unwrap_or_default();
            let idle_inbox = frames.is_empty();
            for payload in frames {
                let Ok(store::AppFrame::LocalInteractionQuery { reply }) = semio_framework_async::poll::resolve_ready(store::decode_app_frame(&payload)) else { continue };
                match reply {
                    store::LocalInteractionQueryReply::Page { page } if page.request_id == request_id => {
                        bytes.extend_from_slice(&page.bytes);
                        terminal = page.terminal;
                        let token = store::LocalInteractionQueryToken { request_id, query_generation: page.query_generation, identity: page.identity, ordinal: page.ordinal };
                        self.query_local_interaction(instance, store::LocalInteractionQueryCommand::Acknowledge { token }, scope)?;
                    }
                    store::LocalInteractionQueryReply::Closed { .. } if terminal => return serde_json::from_slice(&bytes).map_err(|error| Self::not_wired("decoding the local interaction slice", error)),
                    store::LocalInteractionQueryReply::Rejected { code, .. } => return Err(Fault { code: "plugin.unavailable".to_string(), message: format!("the guest refused the selection read: {code:?}") }),
                    _ => {}
                }
            }
            if std::time::Instant::now() >= deadline {
                return Err(Self::budget_fault("the selection read did not close within"));
            }
            if idle_inbox {
                self.with_native_turn_scoped_disposition(instance, &[Event::Wake], scope, |channel, turn| {
                    for effect in &turn.effects {
                        channel.note_deferred(effect);
                        channel.capture_local_interaction(instance, effect);
                    }
                    Ok(())
                })?;
            }
        }
    }

    fn query_local_interaction(&mut self, instance: u32, command: store::LocalInteractionQueryCommand, scope: &ActivationScope) -> Result<(), Fault> {
        match self.exchange_one_real_scoped(instance, store::AppCommand::LocalInteractionQuery { seq: 0, command }, scope)? {
            store::AppFrame::Error { fault, .. } => Err(decode_guest_fault(&fault)),
            _ => Ok(()),
        }
    }
}

/// 📏️ Frames one paged read keeps between two drains; a guest publishes one page per acknowledgement.
const LOCAL_INTERACTION_INBOX_FRAMES: usize = 64;

//! 👷️ Bounded viewer preview command work.

use super::*;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_s_artifact_procedural_2d_preview_eval as preview;
use semio_plugin::{Emit, ViewerApp};

type Owner = ViewerApp<super::super::Generation2dViewer>;

/// 🧮️ One admitted preview hop or response.
pub struct ViewerFlowWork {
    pub tool_id: &'static str,
    pub owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    pub receiver: Option<semio_os_flow::FlowEvaluationReplyReceiver>,
    pub registered: bool,
    pub consumed: bool,
    pub closing: bool,
}

fn dirty_preview() -> semio_framework::kernel::UiDirtyScope {
    semio_framework::kernel::UiDirtyScope::Partial { window_bodies: vec![super::super::preview::BODY_KEY.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
}

impl ArtifactCommandWork<Owner> for ViewerFlowWork {
    fn tool_id(&self) -> &'static str { self.tool_id }

    fn extent(&self, command: &Generation2dViewCommand, _: &Generation2dSnapshot, _: &protocol::InteractionState, context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<Owner>>) -> Option<usize> {
        let address = match command {
            Generation2dViewCommand::FlowEvalTick(payload) => (&payload.window_id, &payload.window_kind_id),
            Generation2dViewCommand::FlowEvalResolve(payload) => (&payload.window_id, &payload.window_kind_id),
            Generation2dViewCommand::SetContributions(_) => return Some(1),
        };
        let view = context?.view_state.as_deref()?;
        (address.1 == super::super::preview::WINDOW_KIND_ID && view.window_instances.iter().any(|window| window.id == address.0.as_str() && window.window_kind_id == address.1.as_str())).then_some(1)
    }

    fn receive_original_command(&mut self, command: &mut Generation2dViewCommand, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Generation2dViewCommand::FlowEvalResolve(payload) = command else { return Ok(true) };
        if self.receiver.is_some() || preview::is_scene_reply(payload) { return Ok(true); }
        let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(false); }
        if !payload.input_valid {
            cx.consume_fuel(1);
            return Err(OriginalTurnFailure::debit_original(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "invalid flow evaluation reply address"), cx));
        }
        if payload.fault.is_some() { return Ok(true); }
        let output = std::mem::replace(&mut payload.output, semio_framework_value::DslValue::Null);
        match semio_os_flow::FlowEvaluationReplyReceiver::new(output, cx) {
            Ok(receiver) => { self.receiver = Some(receiver); Ok(true) },
            Err((error, source)) => {
                match source {
                    semio_os_flow::FlowEvaluationReplyIntakeSource::Value(output) => payload.output = output,
                    semio_os_flow::FlowEvaluationReplyIntakeSource::Receiver(receiver) => self.receiver = Some(receiver),
                }
                Err(error)
            }
        }
    }

    fn work_demands(&self, input: &ArtifactCommandInputs<'_, Owner>, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if let Generation2dViewCommand::FlowEvalResolve(payload) = input.command {
            if preview::is_scene_reply(payload) {
                return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Emit<<Owner as semio_plugin::ArtifactApp>::Mutation, <Owner as semio_plugin::ArtifactApp>::ConfigMutation, <Owner as semio_plugin::ArtifactApp>::DraftMutation>>(), depth: 1, ..Default::default() });
            }
            if payload.fault.is_some() {
                return Ok(semio_os_flow::FlowEvalSession::window_evaluation_publication_demands());
            }
            let receiver = self.receiver.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "preview reply was not donated"))?;
            return self.owner.inspect_original::<preview::PreviewEvalInstanceOwner, _>(|owner| owner.document_session().map_or_else(|| Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "preview session is closing")), |session| receiver.next_demands(session, body, &payload.window_id)))?.unwrap_or(Ok(Default::default()));
        }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Emit<<Owner as semio_plugin::ArtifactApp>::Mutation, <Owner as semio_plugin::ArtifactApp>::ConfigMutation, <Owner as semio_plugin::ArtifactApp>::DraftMutation>>(), depth: 1, ..Default::default() })
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, Owner>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<Owner>, OriginalTurnFailure> {
        if self.consumed || self.closing { return Err(Fault::from("generation2d-view-flow-work-terminal").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(ArtifactCommandWorkStep::Pending { stage: "previewEvaluate", preview: b"" }); }
        if let Generation2dViewCommand::FlowEvalResolve(payload) = input.command {
            if preview::is_scene_reply(payload) {
                let turn = self.owner.with_original_mut::<preview::PreviewEvalInstanceOwner, _>(|owner| {
                    let (sessions, _) = owner.parts().ok_or_else(|| Fault::from("generation2d-preview-owner-closing"))?;
                    Ok(preview::resolve_scene_read(payload, sessions.document.eval_json()))
                })?;
                let Some(turn) = turn else { return Ok(ArtifactCommandWorkStep::Pending { stage: "drawingReceive", preview: b"" }) };
                self.consumed = true;
                let extension_invocations: Vec<_> = turn.invocation.into_iter().collect();
                let effects = preview::scene_read_deadlines(&extension_invocations);
                return Ok(ArtifactCommandWorkStep::Complete(Emit { extension_invocations, effects, ui_scope: dirty_preview(), ..Default::default() }));
            }
            if let Some(fault) = &payload.fault {
                let grant = cx.retained_grant();
                let demand = semio_os_flow::FlowEvalSession::window_evaluation_publication_demands();
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                    return Ok(ArtifactCommandWorkStep::Pending { stage: "evaluationSettleFault", preview: b"" });
                }
                let settled = self.owner.with_original_mut::<preview::PreviewEvalInstanceOwner, _>(|owner| {
                    let (sessions, link) = owner.parts().ok_or_else(|| Fault::from("generation2d-preview-owner-closing"))?;
                    if !sessions.document.preview_cancellation_terminal_is_empty() {
                        return Ok(false);
                    }
                    if sessions.document.window_extensions_in_flight(&payload.window_id) != 0 {
                        let key = semio_os_flow::FlowEvalWindowKey::cold(&payload.window_id);
                        let turn = sessions.document.settle_window_reply_key_original(key, true, grant);
                        let (_, progress) = turn.result?;
                        cx.consume_retained(progress)?;
                        cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
                        link.wake();
                    }
                    Ok(true)
                })?;
                if settled != Some(true) {
                    return Ok(ArtifactCommandWorkStep::Pending { stage: "evaluationSettleFault", preview: b"" });
                }
                self.consumed = true;
                return Err(preview::preview_eval_operator_fault(fault).into());
            }
            let receiver = self.receiver.as_mut().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "preview reply was not donated"))?;
            let received = self.owner.with_original_mut::<preview::PreviewEvalInstanceOwner, _>(|owner| {
                let (sessions, link) = owner.parts().ok_or_else(|| Fault::from("generation2d-preview-owner-closing"))?;
                let result = preview::resolve_eval(payload, receiver, sessions.document, cx);
                link.wake();
                result
            })?;
            let Some(received) = received else {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "evaluationReceive", preview: b"" });
            };
            if received { self.receiver = None; self.consumed = true; return Ok(ArtifactCommandWorkStep::Complete(Emit { ui_scope: semio_framework::kernel::UiDirtyScope::None, ..Default::default() })); }
            return Ok(ArtifactCommandWorkStep::Progress { stage: "evaluationReceive", preview: br#"{"en":"Receiving evaluation output","de":"Auswertungsergebnis wird empfangen"}"# });
        }
        if let Generation2dViewCommand::FlowEvalTick(payload) = input.command {
            let grant = cx.retained_grant();
            let outcome = self.owner.with_original_mut::<preview::PreviewEvalInstanceOwner, _>(|owner| {
                let (sessions, link) = owner.parts().ok_or_else(|| Fault::from("generation2d-preview-owner-closing"))?;
                let Some((result, performed)) = cx.with_original_effect(grant, |_, _effect| preview::evaluate_session_tick(&payload.window_id, &payload.window_kind_id, &input.snapshot.host_snapshot, sessions.document, grant))? else { return Ok(None) };
                cx.consume_work(performed);
                let result = result?;
                let provisional = input.context.map_or(0, |context| context.provisional_generation());
                link.note_evaluated(preview::PreviewEvalTarget::Document, document_digest(input.operation.generation, &input.operation.canonical_base_revision, provisional));
                link.wake();
                Ok(Some(result))
            })?;
            let Some((extension_invocations, changed)) = outcome.flatten() else { return Ok(ArtifactCommandWorkStep::Pending { stage: "flowEvalEffect", preview: b"" }) };
            let ui_scope = if changed { dirty_preview() } else { semio_framework::kernel::UiDirtyScope::None };
            self.consumed = true;
            let effects = preview::scene_read_deadlines(&extension_invocations);
            return Ok(ArtifactCommandWorkStep::Complete(Emit { extension_invocations, effects, ui_scope, ..Default::default() }));
        }
        if let Generation2dViewCommand::SetContributions(payload) = input.command {
            contribution_impl::register_once(&mut self.registered, payload)?;
            let grant = cx.retained_grant();
            let windows = preview::attached_preview_windows(input.context.and_then(|context| context.view_state.as_deref()), &[(super::super::preview::WINDOW_KIND_ID, preview::PreviewEvalTarget::Document)]);
            let unserved = preview::unserved_kinds(&input.snapshot.host_snapshot);
            let mut emit = Emit { ui_scope: semio_framework::kernel::UiDirtyScope::None, ..Default::default() };
            let invalidated = self.owner.with_original_mut::<preview::PreviewEvalInstanceOwner, _>(|owner| {
                let (sessions, link) = owner.parts().ok_or_else(|| Fault::from("generation2d-preview-owner-closing"))?;
                let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| contribution_impl::invalidate(sessions.document, effect))? else { return Ok(false) };
                cx.consume_work(performed);
                let Some((changed, progress)) = result? else { return Ok(false) };
                cx.consume_retained(progress)?;
                if changed {
                    preview::owe_attached_previews_carrying(sessions, link, &windows, &unserved, &mut emit, input.operation.retained)?;
                    emit.ui_scope = dirty_preview();
                }
                Ok(true)
            })?;
            if invalidated != Some(true) { return Ok(ArtifactCommandWorkStep::Pending { stage: "contributionsInvalidation", preview: b"" }); }
            self.consumed = true;
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        Err(Fault::from("generation2d-view-flow-command-unsupported").into())
    }

    fn begin_close(&mut self) { self.closing = true; if let Some(receiver) = self.receiver.as_mut() { receiver.begin_close(); } }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        if let Some(receiver) = self.receiver.as_mut() {
            let step = receiver.close_step(cx)?;
            if receiver.terminal_is_empty() { self.receiver = None; }
            return Ok(if self.receiver.is_none() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step });
        }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.receiver.as_ref().map(|receiver| receiver.next_close_demands(0)).transpose()?.unwrap_or_default().copy_bytes) }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.receiver.as_ref().map(|receiver| receiver.next_close_demands(copy)).transpose()?.unwrap_or_default().capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.receiver.as_ref().map(|receiver| receiver.next_close_demands(0)).transpose()?.unwrap_or_default().release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.receiver.as_ref().map(|receiver| receiver.next_close_demands(0)).transpose()?.unwrap_or_default().depth) }
    fn terminal_is_empty(&self) -> bool { self.closing && self.receiver.is_none() }
}

#[cfg(test)]
mod tests {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use semio_os_flow::{FlowEvalSession, FlowEvalWindowKey, neural::ColdRetire};

    #[test]
    fn fault_settles_one_reply_without_owing_another_tick() {
        let rows = semio_framework_pack_json::parse(include_str!("🧪️tests/🧫️fault-replies.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 4096, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 };
        let window = "preview";
        for row in rows.as_array().unwrap() {
            let mut session = FlowEvalSession::new();
            session.arm_window_tick(window, grant).unwrap();
            session.begin_window_tick(window, grant).unwrap();
            session.note_window_tick_outcome(window, true, grant).unwrap();
            let count = row.get("inFlight").and_then(|value| value.as_u64()).unwrap();
            session.note_window_extensions_in_flight(window, count as usize, grant).unwrap();
            let turn = session.settle_window_reply_key_original(FlowEvalWindowKey::cold(window), true, grant);
            assert!(!turn.result.unwrap().0);
            assert_eq!(u64::from(session.window_extensions_in_flight(window)), row.get("remaining").and_then(|value| value.as_u64()).unwrap());
            assert_eq!(session.window_tick_owed(window), row.get("owesTick").and_then(|value| value.as_bool()).unwrap());
            session.retire_cold();
        }
    }
}

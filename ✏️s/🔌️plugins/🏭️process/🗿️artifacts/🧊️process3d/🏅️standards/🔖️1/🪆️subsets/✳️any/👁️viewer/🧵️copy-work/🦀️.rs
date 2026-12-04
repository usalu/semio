//! 📋️ Retained Viewer Copy over the original Process timeline.
use std::mem::size_of;
use semio_framework_job::{InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::RetainedCloneClose};
use semio_plugin::{ArtifactReservedToolJobRequest, EphemeralEmit, Fault, NoConfigMutation, NoDraftMutation, ViewerApp};
use semio_plugin_decl_clipboard_staging::{ClipboardEffectStage, ClipboardFaultStage, ClipboardMetadataText};
use semio_plugin::plugin_app_close_prelude::semio_plugin_decl_app::tool_contract::ArtifactReservedWork;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use crate::{copy_encoding::ProcessCopyEncoder, Process3dViewer};

type App = ViewerApp<Process3dViewer>;
type Pending = (Result<semio_plugin::Emit<Process3dMutation, NoConfigMutation, NoDraftMutation>, Fault>, EphemeralEmit<App>);

#[derive(semio_framework_value::RetireOwned, Default)]
struct Slots {
    schema: Option<String>,
    source: Option<String>,
    label: Option<String>,
    text: Option<String>,
    fragment: Option<semio_plugin::kernel::ClipboardFragment>,
    fault: Option<Fault>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Inspect, Encode, Assemble, Stage, Refuse, Publish, Done }

pub(crate) struct ProcessCopyWork {
    encoder: ProcessCopyEncoder,
    schema: ClipboardMetadataText,
    source: ClipboardMetadataText,
    label: Option<ClipboardMetadataText>,
    fault: Option<ClipboardFaultStage>,
    effect: ClipboardEffectStage<App>,
    slots: Option<Slots>,
    pending: Option<Pending>,
    pending_retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Pending>>,
    retirement: RetainedCloneClose,
    phase: Phase,
    published: bool,
    closing: bool,
}

impl Default for ProcessCopyWork {
    fn default() -> Self {
        Self {
            encoder: Default::default(),
            schema: ClipboardMetadataText::new(semio_s_artifact_process_process3d_model::PROCESS3D_CLIPBOARD_SCHEMA),
            source: ClipboardMetadataText::new("process3d"),
            label: None, fault: None, effect: Default::default(), slots: Some(Slots::default()), pending: None, pending_retirement: None,
            retirement: Default::default(), phase: Phase::Inspect, published: false, closing: false,
        }
    }
}

impl ProcessCopyWork {
    fn set_phase(&mut self, phase: Phase, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let bytes = size_of::<Phase>();
        if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        self.phase = phase;
        cx.consume_fuel(1);
        Ok(true)
    }

    fn pending_child(step: InteractiveJobCloseStep) -> InteractiveJobCloseStep {
        match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step }
    }
    fn set_refusal(&mut self, code: &'static str, message: &'static str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let bytes = size_of::<Option<ClipboardFaultStage>>() + size_of::<Phase>();
        if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        self.fault = Some(ClipboardFaultStage::new(semio_plugin::kernel::FaultOrigin::App, code, message));
        self.phase = Phase::Refuse;
        cx.consume_fuel(1);
        Ok(true)
    }

    fn step_value<'a>(&'a mut self, request: &mut ArtifactReservedToolJobRequest<App>, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if cx.should_yield() { return Ok(None); }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if request.tool_id != "copy" { return Err(ValueError::invariant("Process copy received another tool").into()); }
        let steps = &request.snapshot_read.get().step_payloads;
        match self.phase {
            Phase::Inspect => {
                if steps.is_empty() {
                    self.set_refusal("clipboard.copy.empty-selection", "nothing is selected to copy", cx)?;
                } else {
                    let bytes = size_of::<Option<ClipboardMetadataText>>() + size_of::<Phase>();
                    if cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) {
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                        self.label = Some(ClipboardMetadataText::new_count(steps.len(), " steps"));
                        self.phase = Phase::Encode;
                        cx.consume_fuel(1);
                    }
                }
            }
            Phase::Encode => {
                if self.slots.as_ref().is_some_and(|slots| slots.text.is_some()) {
                    self.set_phase(Phase::Assemble, cx)?;
                } else if self.encoder.is_oversize() {
                    self.set_refusal("clipboard.copy.too-large", "process timeline exceeds clipboard text limit", cx)?;
                } else if !self.encoder.is_ready() {
                    self.encoder.advance(steps, cx)?;
                } else {
                    let slots = self.slots.as_mut().ok_or_else(|| ValueError::invariant("Process copy lost its slots"))?;
                    self.encoder.take_text(&mut slots.text, cx)?;
                }
            }
            Phase::Assemble => {
                let slots = self.slots.as_mut().ok_or_else(|| ValueError::invariant("Process copy lost its slots"))?;
                if slots.schema.is_none() { self.schema.take_step(&mut slots.schema, cx)?; return Ok(None); }
                if slots.source.is_none() { self.source.take_step(&mut slots.source, cx)?; return Ok(None); }
                if slots.label.is_none() { self.label.as_mut().ok_or_else(|| ValueError::invariant("Process copy lost its label"))?.take_step(&mut slots.label, cx)?; return Ok(None); }
                if slots.text.is_none() { return Err(ValueError::invariant("Process copy lost encoded text").into()); }
                let bytes = size_of::<Option<semio_plugin::kernel::ClipboardFragment>>() + 4 * size_of::<Option<String>>() + size_of::<Phase>();
                if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(None); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                slots.fragment = Some(semio_plugin::kernel::ClipboardFragment {
                    schema: slots.schema.take().unwrap(), media_type: semio_s_artifact_process_process3d_model::clipboard::media_type(),
                    dsl_text: slots.text.take().unwrap(),
                    pack_bytes: None, source_app: slots.source.take().unwrap(), label: slots.label.take().unwrap(),
                });
                self.phase = Phase::Stage;
                cx.consume_fuel(1);
            }
            Phase::Stage => {
                if self.pending.is_some() {
                    self.set_phase(Phase::Publish, cx)?;
                } else {
                    let slots = self.slots.as_mut().ok_or_else(|| ValueError::invariant("Process copy lost its slots"))?;
                    self.effect.transfer_step(&mut slots.fragment, &mut self.pending, cx)?;
                }
            }
            Phase::Refuse => {
                let slots = self.slots.as_mut().ok_or_else(|| ValueError::invariant("Process copy lost its slots"))?;
                if slots.fault.is_none() {
                    self.fault.as_mut().ok_or_else(|| ValueError::invariant("Process copy lost its refusal"))?.take_step(&mut slots.fault, cx)?;
                    return Ok(None);
                }
                let bytes = size_of::<Option<Fault>>() + size_of::<Option<Pending>>() + size_of::<Phase>();
                if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(None); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                self.pending = Some((Err(slots.fault.take().unwrap()), EphemeralEmit::default()));
                self.phase = Phase::Publish;
                cx.consume_fuel(1);
            }
            Phase::Publish => {
                if self.published {
                    self.set_phase(Phase::Done, cx)?;
                } else {
                    request.completion.complete_emit_original(&mut self.pending, &mut self.published, cx)?;
                }
            }
            Phase::Done => return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into),
        }
        Ok(None)
    }
}

impl ArtifactReservedWork<App> for ProcessCopyWork {
    fn step<'a>(&'a mut self, request: &'a mut ArtifactReservedToolJobRequest<App>, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(request, cx))
    }
    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() { JobOutcomeKind::Cancelled => descriptor.cancelled(), JobOutcomeKind::Yield => descriptor.yielded(), _ => descriptor.complete(None, None) }
    }
    fn begin_close(&mut self) {
        self.closing = true;
        self.encoder.begin_close(); self.schema.begin_close(); self.source.begin_close();
        if let Some(label) = self.label.as_mut() { label.begin_close(); }
        if let Some(fault) = self.fault.as_mut() { fault.begin_close(); }
        self.effect.begin_close();
    }
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.encoder.terminal_is_empty() { return self.encoder.close_demands(body); }
        if !self.schema.terminal_is_empty() { return self.schema.close_demand(body); }
        if !self.source.terminal_is_empty() { return self.source.close_demand(body); }
        if let Some(label) = self.label.as_ref() { if !label.terminal_is_empty() { return label.close_demand(body); } }
        if let Some(fault) = self.fault.as_ref() { if !fault.terminal_is_empty() { return fault.close_demand(body); } }
        if !self.effect.terminal_is_empty() { return self.effect.close_demand(body); }
        if self.pending.is_some() || self.pending_retirement.is_some() {
            return semio_plugin::plugin_app_close_prelude::semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.pending, &self.pending_retirement, body);
        }
        self.retirement.next_owner_demands::<Slots>(self.slots.is_some(), &None, body)
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        if !self.encoder.terminal_is_empty() { return Ok(Self::pending_child(self.encoder.close_step(cx)?)); }
        if !self.schema.terminal_is_empty() { return Ok(Self::pending_child(self.schema.close_step(cx)?)); }
        if !self.source.terminal_is_empty() { return Ok(Self::pending_child(self.source.close_step(cx)?)); }
        if let Some(label) = self.label.as_mut() { if !label.terminal_is_empty() { return Ok(Self::pending_child(label.close_step(cx)?)); } }
        if let Some(fault) = self.fault.as_mut() { if !fault.terminal_is_empty() { return Ok(Self::pending_child(fault.close_step(cx)?)); } }
        if !self.effect.terminal_is_empty() { return Ok(Self::pending_child(self.effect.close_step(cx)?)); }
        if self.pending.is_some() || self.pending_retirement.is_some() {
            let demand = self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                semio_plugin::plugin_app_close_prelude::semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.pending, &mut self.pending_retirement, effect)
            })?;
            return Ok(Self::pending_child(step));
        }
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
            let turn = self.retirement.begin_granted(&mut self.slots, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }
    fn terminal_is_empty(&self) -> bool {
        self.closing && self.encoder.terminal_is_empty() && self.schema.terminal_is_empty() && self.source.terminal_is_empty()
            && self.label.as_ref().is_none_or(|value| value.terminal_is_empty()) && self.fault.as_ref().is_none_or(|value| value.terminal_is_empty())
            && self.effect.terminal_is_empty() && self.pending.is_none() && self.pending_retirement.is_none() && self.slots.is_none() && self.retirement.is_empty()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

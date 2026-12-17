//! 📨️ Original typed evaluation request donation and controlled custody.

use crate::{EvalReason, EvaluateUnitsArguments, NormLiveEditor};
use semio_framework_action_bus::{OriginalToolJobIdentity, OriginalToolSourceBinding};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::size_of;

/// 🎒️ The original evaluation arguments, bound to the admitting dispatch and retired under its source.
pub struct OriginalEvaluateRequest {
    binding: OriginalToolSourceBinding,
    arguments: ControlledRetirement<EvaluateUnitsArguments>,
    received: bool,
    selection_out: bool,
    selection_identity: Option<(usize, usize, usize)>,
}

impl OriginalEvaluateRequest {
    /// 🌱️ Creates an inline empty owner under the original measured Work construction.
    pub fn new(identity: OriginalToolJobIdentity) -> Self {
        Self { binding: identity.source_binding(), arguments: ControlledRetirement::empty(), received: false, selection_out: false, selection_identity: None }
    }

    pub(crate) fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.binding.matches(cx) { Ok(()) } else { Err(ValueError::invariant("evaluation request changed its original dispatch")) }
    }

    fn move_demand<T>() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<T>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    fn selection_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: Self::move_demand::<Option<Vec<String>>>().copy_bytes + 2 * size_of::<Option<(usize, usize, usize)>>(), depth: 1, ..Default::default() }
    }

    fn pay(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        Ok(true)
    }

    /// 🫴️ Receives the typed arguments only inside the original command's mutable loan.
    pub fn receive<A: NormLiveEditor>(&mut self, command: &mut A::Command, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.received { return Ok(true); }
        let arguments = A::evaluation_arguments_mut(command).ok_or_else(|| ValueError::invariant("original evaluation command is absent"))?;
        if EvalReason::parse(&arguments.reason).is_none() { return Err(ValueError::invariant("original evaluation reason is invalid").into()); }
        if !Self::pay(cx, Self::move_demand::<Option<EvaluateUnitsArguments>>())? { return Ok(false); }
        let original = std::mem::replace(arguments, EvaluateUnitsArguments { units: None, reason: String::new() });
        *self.arguments.original_slot_mut().expect("empty original evaluation custody") = Some(original);
        self.received = true;
        Ok(true)
    }

    /// 🏷️ Borrows the diagnostic reason while the original request remains resident.
    pub fn reason(&self) -> Option<&str> { self.arguments.original().map(|value| value.reason.as_str()) }

    pub(crate) fn selection_is_out(&self) -> bool { self.selection_out }

    /// 📤️ Loans the exact selection allocation, including a distinct all-units `None`.
    pub fn take_selection(&mut self, output: &mut Option<Option<Vec<String>>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.received || self.selection_out || output.is_some() || self.arguments.original().is_none() { return Err(ValueError::invariant("evaluation selection loan is unavailable").into()); }
        if !Self::pay(cx, Self::selection_demand())? { return Ok(false); }
        *output = Some(self.arguments.original_mut().expect("original evaluation request").units.take());
        self.selection_identity = output.as_ref().and_then(|selection| selection.as_ref()).map(|ids| (ids.as_ptr() as usize, ids.len(), ids.capacity()));
        self.selection_out = true;
        Ok(true)
    }

    /// 📥️ Returns that same loan before cancellation or controlled closure.
    pub fn return_selection(&mut self, input: &mut Option<Option<Vec<String>>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.selection_out || input.is_none() || self.arguments.original().is_none() { return Err(ValueError::invariant("evaluation selection return is unavailable").into()); }
        let identity = input.as_ref().and_then(|selection| selection.as_ref()).map(|ids| (ids.as_ptr() as usize, ids.len(), ids.capacity()));
        if identity != self.selection_identity { return Err(ValueError::invariant("evaluation selection return changed its original owner").into()); }
        let demand = Self::selection_demand();
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) || !cx.charge_retirement_retained_item(demand.copy_bytes, 0, 0)? { return Ok(false); }
        self.arguments.original_mut().expect("original evaluation request").units = input.take().expect("original selection loan");
        self.selection_out = false;
        self.selection_identity = None;
        Ok(true)
    }

    /// 📏️ Quotes the next controlled retirement frontier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.selection_out { return Err(ValueError::invariant("evaluation selection remains loaned")); }
        self.arguments.next_demand(body)
    }

    /// ♻️ Retires one request frontier under the same original dispatch.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx)?;
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| self.arguments.step(body, effect))
    }

    pub fn terminal_is_empty(&self) -> bool { !self.selection_out && self.arguments.terminal_is_empty() }
}

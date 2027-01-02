//! 🧳️ An unactivated resident original turn, Source loan and paid range destination.
use semio_framework::kernel::Effect;
use semio_renderer_wgpu_kernel_protocol::ExchangeOutcome;
use super::range_escrow::RangeEscrow;
use semio_framework_job::{close_original_retained_effect_step, receive_original_retained_work, InteractiveJobCloseStep, OriginalCallerSourceLoan, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::{size_of, ManuallyDrop};

fn refused(message: &'static str) -> OriginalTurnFailure { ValueError::literal(ValueRefusalKind::InvariantViolated, message).into() }

/// 🏠️ Keeps the original outcome and a born candidate resident under one actual Source binding.
pub(super) struct ResidentRangeTurn {
    instance: u32,
    index: usize,
    binding: OriginalSourceBinding,
    turn: ManuallyDrop<Option<ExchangeOutcome>>,
    loan: ManuallyDrop<Option<OriginalCallerSourceLoan>>,
    record: ManuallyDrop<Option<RangeEscrow>>,
    committed: bool,
    failed: bool,
    closing: bool,
}

impl ResidentRangeTurn {
    /// 📥️ The pool caller transfers its original turn into this inline owner before any admission.
    pub(super) fn new(instance: u32, turn: ExchangeOutcome, index: usize, cx: &StepContext<'_>) -> Self {
        Self { instance, index, binding: OriginalSourceBinding::borrow(cx), turn: ManuallyDrop::new(Some(turn)), loan: ManuallyDrop::new(None), record: ManuallyDrop::new(None), committed: false, failed: false, closing: false }
    }

    fn validate(&self, cx: &StepContext<'_>, retirement: bool) -> Result<(), OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(refused("range turn belongs to a different original Source")); }
        if let Some(loan) = self.loan.as_ref() {
            if retirement { loan.validate_retirement_context(cx)?; } else { loan.validate_context(cx)?; }
        }
        Ok(())
    }

    /// 📥️ Admits the actual Source loan, then the original range into its stable destination slot.
    pub(super) fn admit_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx, false)?;
        if self.closing || self.failed { return Err(refused("range turn is closing or refused")); }
        if self.committed { return Ok(true); }
        if self.loan.is_none() {
            if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
            cx.original_source_parent()?.admit_loan(&mut self.loan, cx)?;
            return Ok(false);
        }
        if self.record.is_some() { self.failed = true; return Err(refused("range candidate remains before receipt settlement")); }
        let turn = self.turn.as_mut().ok_or_else(|| refused("range turn was returned before admission"))?;
        let (demand, work) = RangeEscrow::quote(turn, self.index)?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < work { return Ok(false); }
        let grant = cx.retained_grant();
        let instance = self.instance;
        let index = self.index;
        let output = &mut *self.record;
        let Some((result, performed)) = cx.with_original_source_effect(grant, |cx, effect| {
            let witness = cx.original_source_turn()?.witness();
            RangeEscrow::admit_into(instance, turn, index, witness, output, effect)
        })? else { return Ok(false) };
        let result = receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed });
        match result {
            Ok(_) => { self.committed = self.record.is_some(); Ok(self.committed) }
            Err(error) => { self.failed = true; Err(error) }
        }
    }

    #[cfg(test)]
    fn has_source(&self) -> bool { self.loan.is_some() }
    #[cfg(test)]
    fn has_turn(&self) -> bool { self.turn.is_some() }
    #[cfg(test)]
    fn has_candidate(&self) -> bool { self.record.is_some() }

    /// 📄️ A committed record remains owned here and grants no storage authority.
    pub(super) fn record(&self) -> Option<&RangeEscrow> { if self.committed && !self.closing && !self.failed { self.record.as_ref() } else { None } }
    /// 🛑️ Starts cleanup while retaining the original turn and any candidate.
    pub(super) fn begin_close(&mut self) { self.closing = true; }
    /// ✅️ The donor, candidate and original Source loan have all left this owner.
    pub(super) fn is_closed(&self) -> bool { self.turn.is_none() && self.record.is_none() && self.loan.is_none() }

    /// ♻️ Retires the range, returns the exact original remainder and only then closes its Source loan.
    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>, returned: &mut Option<ExchangeOutcome>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx, true)?;
        self.begin_close();
        if let Some(record) = self.record.as_mut() {
            if !record.is_retired() {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = record.retirement_demand(body)?;
                if cx.retirement_should_yield() || !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
                let grant = cx.retained_grant();
                let Some((poll, performed)) = cx.with_original_source_effect(grant, |cx, effect| {
                    match cx.original_source_turn() {
                        Ok(turn) => record.retire_step(body, turn.witness(), effect),
                        Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }),
                    }
                })? else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }) };
                let result = match poll { RetainedWorkPoll::Complete(turn) => turn.result, RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())) };
                let step = receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
                return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
            }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<RangeEscrow>>(), depth: 1, ..Default::default() };
            return close_original_retained_effect_step(cx, demand, |effect| -> Result<_, ValueError> {
                let work = demand.step_work();
                if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                drop(self.record.take());
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            });
        }
        if self.turn.is_some() {
            if returned.is_some() { return Err(refused("range turn return slot is occupied")); }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ExchangeOutcome>>(), depth: 1, ..Default::default() };
            return close_original_retained_effect_step(cx, demand, |effect| -> Result<_, ValueError> {
                let work = demand.step_work();
                if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                *returned = self.turn.take();
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            });
        }
        if let Some(loan) = self.loan.as_mut() {
            let step = loan.close_step(cx.original_source_parent()?, cx)?;
            if loan.terminal_is_empty() { self.loan.take(); }
            return Ok(if self.is_closed() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { InteractiveJobCloseStep::Pending { progress: step.progress() } });
        }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }
}

impl Drop for ResidentRangeTurn {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.is_closed(), "range turn abandoned its original Source or output");
        if self.is_closed() { unsafe { ManuallyDrop::drop(&mut self.turn); ManuallyDrop::drop(&mut self.loan); ManuallyDrop::drop(&mut self.record); } }
    }
}

#[cfg(test)]
#[path = "range-turn-resident-tests.rs"]
mod tests;

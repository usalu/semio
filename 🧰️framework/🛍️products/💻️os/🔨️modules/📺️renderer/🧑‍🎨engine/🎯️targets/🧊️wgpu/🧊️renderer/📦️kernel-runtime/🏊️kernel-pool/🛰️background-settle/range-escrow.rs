//! 🧺️ A paid single original-turn range effect, without storage or publication authority.
use semio_framework::kernel::Effect;
use semio_renderer_wgpu_kernel_protocol::ExchangeOutcome;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetireOwned, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalSourceTurnWitness, RetainedCloneClose};
use std::{mem::{size_of, ManuallyDrop}, thread};

const MAXIMUM_EFFECTS: usize = 256;
const MAXIMUM_RANGE_BYTES: u32 = 65_536;
const MAXIMUM_URL_BYTES: usize = 87;

/// 🧷️ Owns the original effect without granting its root, operation or document authority.
pub(super) struct RangeEscrow {
    instance: u32,
    source: OriginalSourceTurnIdentity,
    effect: ManuallyDrop<Option<Effect>>,
    retirement: RetainedCloneClose,
}

impl RangeEscrow {
    /// 📏️ Bounds the actual turn scan, removal shift and held record before any move.
    pub(super) fn quote(turn: &ExchangeOutcome, index: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let count = turn.effects.len();
        if count > MAXIMUM_EFFECTS || index >= count { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "range escrow turn extent")); }
        let moved = (count - index - 1).checked_mul(size_of::<Effect>()).ok_or_else(|| ValueError::invariant("range escrow shift overflow"))?;
        let copy_bytes = size_of::<Self>().checked_add(moved).ok_or_else(|| ValueError::invariant("range escrow receipt overflow"))?;
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        let work = demand.step_work().checked_add(count as u64).ok_or_else(|| ValueError::invariant("range escrow work overflow"))?;
        Ok((demand, work))
    }

    /// 📥️ Moves one unchanged range from its original turn only after the actual work is funded.
    pub(super) fn admit_into(instance: u32, turn: &mut ExchangeOutcome, index: usize, source: OriginalSourceTurnWitness<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("range escrow output is occupied")); }
        if effect.work_source_turn() != Some(source.identity()) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "range escrow source turn differs")); }
        if !Effect::controlled_retirement_supported() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "range effect cannot retire under bounded custody")); }
        let (demand, work) = Self::quote(turn, index)?;
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let Some(Effect::CurrentByteRange { req, operation, url, offset, length, .. }) = turn.effects.get(index) else { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "range escrow effect differs")); };
        if instance == 0 || *operation == 0 || *length == 0 || *length > MAXIMUM_RANGE_BYTES || offset.checked_add(u64::from(*length)).is_none() || url.len() > MAXIMUM_URL_BYTES || !url.starts_with("semio-blob:") {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "range escrow bounds differ"));
        }
        if turn.effects.iter().enumerate().any(|(other, candidate)| other != index && matches!(candidate, Effect::CurrentByteRange { req: other_req, .. } if other_req == req)) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "range escrow duplicate request"));
        }
        let held = turn.effects.remove(index);
        *output = Some(Self { instance, source: source.identity(), effect: ManuallyDrop::new(Some(held)), retirement: RetainedCloneClose::default() });
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🪪️ The pool instance whose original turn supplied this effect.
    pub(super) fn instance(&self) -> u32 { self.instance }
    /// 📄️ The unchanged effect, which remains owned here until paid retirement.
    pub(super) fn effect(&self) -> Option<&Effect> { self.effect.as_ref() }
    /// ✅️ Whether the original effect and its retirement owner are both gone.
    pub(super) fn is_retired(&self) -> bool { self.effect.is_none() && self.retirement.is_empty() }
    /// 📏️ Quotes the next controlled retirement turn.
    pub(super) fn retirement_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<Effect>(self.effect.is_some(), &None, body)
    }
    /// ♻️ Moves the original effect into controlled retirement and closes it in bounded turns.
    pub(super) fn retire_step(&mut self, body: usize, source: OriginalSourceTurnWitness<'_>, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !source.matches(self.source) || effect.work_source_turn() != Some(self.source) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Err(ValueError::literal(ValueRefusalKind::InvalidValue, "range escrow source turn differs").into()) }); }
        if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
        if self.effect.is_some() {
            let turn = self.retirement.begin_granted(&mut self.effect, effect);
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into) });
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) })
    }
}

impl Drop for RangeEscrow {
    fn drop(&mut self) {
        assert!(thread::panicking() || self.is_retired(), "range escrow abandoned original custody");
        if self.is_retired() { unsafe { ManuallyDrop::drop(&mut self.effect); } }
    }
}

#[cfg(test)]
#[path = "range-escrow-tests.rs"]
mod tests;

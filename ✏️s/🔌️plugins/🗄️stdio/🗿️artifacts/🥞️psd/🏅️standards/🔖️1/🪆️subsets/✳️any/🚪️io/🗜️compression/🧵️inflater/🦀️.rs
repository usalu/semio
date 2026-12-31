//! 🧵️ Controlled retirement of a retained PSD inflater.
use semio_framework_deflate::{Inflater,RetainedInflateCloseStep};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::{RetireOwned,RetirementCursor,RetirementStep};
use std::mem::size_of;

/// 🧵️ A PSD inflater with controlled, funded retirement.
pub struct PsdRetainedInflater(pub Inflater);
/// ♻️ Controlled release state for a PSD inflater.
pub struct PsdRetainedInflaterRetirement { owner: Option<PsdRetainedInflater> }
impl RetireOwned for PsdRetainedInflater {
    type RetirementCursor = PsdRetainedInflaterRetirement;
    fn retirement_seed(self) -> Self::RetirementCursor { PsdRetainedInflaterRetirement { owner: Some(self) } }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<PsdRetainedInflaterRetirement>()) }
    fn controlled_retirement_supported() -> bool { true }
}
impl PsdRetainedInflaterRetirement {
    fn close_step(&mut self, _: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetirementStep {
        let grant = effect.grant(); let Some(owner) = self.owner.as_mut() else { return RetirementStep::Complete(0) };
        let demand = if owner.0.retained_terminal_is_empty() { RetirementDemand { depth: 1, ..Default::default() } } else { owner.0.retained_retirement_demands() };
        let remaining = match effect.remaining_work_units() { Ok(work) => work, Err(error) => return RetirementStep::Failure(error.into(), 0) };
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || remaining == 0 { return RetirementStep::BudgetExhausted }
        if owner.0.retained_terminal_is_empty() {
            match effect.performed(1) { Ok(true) => {}, Ok(false) => return RetirementStep::BudgetExhausted, Err(error) => return RetirementStep::Failure(error.into(), 0) }
            self.owner = None; return RetirementStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }, 1)
        }
        let step = owner.0.close_retained_step(grant.maximum_items, grant.maximum_release_bytes); let work = owner.0.last_retained_close_work();
        if work == 0 { return RetirementStep::BudgetExhausted }
        let released = match step { RetainedInflateCloseStep::Complete => 0, RetainedInflateCloseStep::Pending { released_bytes, .. } => released_bytes };
        match effect.performed(work) { Ok(true) => {}, Ok(false) => return RetirementStep::Failure(ValueError::literal(ValueRefusalKind::WorkLimit, "PSD inflater close exceeded its work").into(), u128::from(work)), Err(error) => return RetirementStep::Failure(error.into(), u128::from(work)) }
        RetirementStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: released, ..Default::default() }, u128::from(work))
    }
}
impl RetirementCursor for PsdRetainedInflaterRetirement {
    semio_framework_value::native_retirement_reply!();
    fn next_demand(&self, _: usize) -> Result<RetirementDemand, ValueError> { Ok(self.owner.as_ref().map_or(Default::default(), |owner| if owner.0.retained_terminal_is_empty() { RetirementDemand { depth: 1, ..Default::default() } } else { owner.0.retained_retirement_demands() })) }
    fn next_computational_work(&self, _: usize) -> Result<u64, ValueError> { Ok(1) }
    fn terminal_is_empty(&self) -> bool { self.owner.is_none() }
    fn next_close_byte_demand(&self) -> Option<usize> { Some(self.owner.as_ref().and_then(|owner| owner.0.next_retained_release_allocation_bytes()).unwrap_or(0)) }
    fn next_work_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_birth_bytes(&self, _: usize) -> Option<usize> { Some(0) }
    fn terminal_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}


//! ♻️ Retirement of the version-graph owners: history pages, history keys, group visibility and authors release
//! through the neutral `RetireOwned` contract beside the types they own, so every layer above the version graph
//! (store, sync, composition) retires them without owning their protocol.
use semio_framework_value::artifact_retire_struct;
use semio_framework_value::retirement::{RetireOwned, RetirementCursor};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value::retirement::{RetirementStep, record_retirement_work};

fn pay(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<u128,RetirementStep>{record_retirement_work(effect,1).map_err(|(error,work)|RetirementStep::Failure(error.into(),work))}

artifact_retire_struct!(super::ArtifactHistoryKey { index, generation });
#[doc(hidden)]
pub struct GroupVisibilityRetirement {
    original: Option<super::ArtifactGroupVisibility>,
    remaining: usize,
}

impl GroupVisibilityRetirement {
    pub(crate) fn close_step(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> RetirementStep {
        let grant = effect.grant();
        if grant.maximum_items == 0 { return RetirementStep::BudgetExhausted; }
        if !self.terminal_is_empty() && grant.maximum_depth == 0 { return RetirementStep::Failure(ValueError::literal(ValueRefusalKind::DepthLimit, "group visibility requires its original owner depth").into(), 0); }
        if self.remaining != 0 {
            let bytes = self.remaining.min(grant.maximum_copy_bytes);
            if bytes == 0 { return RetirementStep::BudgetExhausted; }
            if let Err(step) = pay(effect) { return step; }
            self.remaining -= bytes;
            return RetirementStep::ProcessedBytes(bytes);
        }
        let work = match pay(effect) { Ok(work) => work, Err(step) => return step };
        drop(self.original.take());
        RetirementStep::Complete(work)
    }
}

impl RetirementCursor for GroupVisibilityRetirement {
    semio_framework_value::native_retirement_reply!();
    fn next_demand(&self, body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand {copy_bytes:usize::from(self.remaining!=0),depth:usize::from(!self.terminal_is_empty()),..Default::default()})}
    fn terminal_is_empty(&self) -> bool { self.original.is_none() && self.remaining == 0 }
    fn next_computational_work(&self, _: usize) -> Result<u64, ValueError> { Ok(u64::from(!self.terminal_is_empty())) }
    fn next_work_byte_demand(&self) -> Result<usize, ValueError> { Ok(usize::from(self.remaining != 0)) }
    fn next_birth_bytes(&self, _: usize) -> Option<usize> { Some(0) }
    fn next_close_byte_demand(&self) -> Option<usize> { Some(0) }
    fn terminal_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
}

impl RetireOwned for super::ArtifactGroupVisibility {
    type RetirementCursor = GroupVisibilityRetirement;
    fn retirement_seed(self) -> Self::RetirementCursor { GroupVisibilityRetirement { original: Some(self), remaining: size_of::<Self>() } }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<GroupVisibilityRetirement>()) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}

artifact_retire_struct!(super::Change { id, edit_ids, description, saved_at });
artifact_retire_struct!(super::CompositionPin { child_ref, checkpoint_id });
artifact_retire_struct!(super::Checkpoint { id, change_ids, parent_id, authors, message, timestamp, composition_pins });
artifact_retire_struct!(super::Alternative { id, name, checkpoint_ids });

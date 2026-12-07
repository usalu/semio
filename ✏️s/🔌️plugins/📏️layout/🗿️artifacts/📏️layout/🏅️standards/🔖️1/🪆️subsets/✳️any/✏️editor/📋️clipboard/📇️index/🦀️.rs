//! 📇️ Funded paged indexes for retained Clipboard ordering.
use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneStep, retained_clone_grant_admits};
use semio_framework_value_persistent::list::{PagedList, PagedListReservationFailure, PagedListReservationOutcome};

#[derive(semio_framework_value::RetireOwned)]
pub struct ClipboardIndex<const MAX: usize> { slots: PagedList<usize, MAX> }

impl<const MAX: usize> ClipboardIndex<MAX> {
    /// 🌱️ Selects the maximum number of index values in each funded page.
    pub fn new(page_items: usize) -> Self { Self { slots: PagedList::with_page_items(page_items) } }
    /// 📏️ Returns the number of admitted original slots.
    pub fn len(&self) -> usize { self.slots.len() }
    /// 📭️ Reports whether no slots have been admitted.
    pub fn is_empty(&self) -> bool { self.slots.is_empty() }
    /// 📐️ Quotes the next page reservation or exact original donor placement.
    pub fn append_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.slots.len() == MAX { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard index exceeds capacity")); }
        if self.slots.has_reserved_slot() { return Ok(self.slots.push_reserved_source_demand()?); }
        Ok(RetirementDemand { copy_bytes: self.slots.next_reserve_copy_byte_demand()?, capacity_bytes: self.slots.next_allocation_bytes()?, depth: self.slots.next_reserve_depth_demand()?, ..Default::default() })
    }
    /// 📥️ Reserves one page or moves one original index under the issuing Source.
    pub fn append(&mut self, donor: &mut Option<usize>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if donor.is_none() { return Ok(true); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let grant = cx.retained_grant();
        let demand = self.append_demand()?;
        if !retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| {
            if self.slots.has_reserved_slot() { return self.slots.push_reserved_effect(donor, effect); }
            let turn = self.slots.reserve_one_funded(effect);
            let result = match turn.result {
                Ok(PagedListReservationOutcome::Ready(progress)) => Ok(RetainedCloneStep::Progress(progress)),
                Ok(PagedListReservationOutcome::Denied) => Ok(RetainedCloneStep::Progress(Default::default())),
                Err(PagedListReservationFailure::Work(error)) => Err(error),
                Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_items: usize::from(error.allocated_bytes != 0 || copied_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
            };
            RetainedWorkOutcome { result, work: turn.work }
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: turn.result, work })?;
        Ok(donor.is_none())
    }
    /// 🔀️ Exchanges occupied slots only after both physical paths are funded.
    pub fn swap(&mut self, left: usize, right: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let grant = cx.retained_grant();
        let demand = self.slots.swap_source_demand(left, right).map_err(ValueError::from)?;
        if !retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| self.slots.swap_source_step(left, right, effect))? else { return Ok(false) };
        let result = turn.result.map(|done| if done { RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: usize::from(left != right), copied_bytes: demand.copy_bytes, ..Default::default() }) } else { RetainedCloneStep::Progress(Default::default()) });
        Ok(matches!(receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?, RetainedCloneStep::Complete(_)))
    }
    /// 📖️ Copies one occupied index after funding its page traversal and destination.
    pub fn read(&self, index: usize, output: &mut Option<usize>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("Clipboard index output is occupied").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 { return Ok(false); }
        let work = self.slots.get_source_work_demand(index).map_err(ValueError::from)?;
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<usize>>(), depth: self.slots.next_get_depth_demand(index).map_err(ValueError::from)?, ..Default::default() };
        if !retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let Some((result, spent)) = cx.with_original_effect(grant, |_, effect| {
            if effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let value = self.slots.get_source_step(index, work).result?.ok_or_else(|| ValueError::invariant("Clipboard index lookup did not complete"))?;
            *output = Some(*value);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false) };
        Ok(matches!(receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work: spent })?, RetainedCloneStep::Complete(_)))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

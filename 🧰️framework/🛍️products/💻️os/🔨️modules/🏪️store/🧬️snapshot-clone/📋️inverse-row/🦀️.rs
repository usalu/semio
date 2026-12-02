//! 📋️ One original paged inverse moves into the canonical single-row vector under the caller’s effect.

use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep, retained_clone_grant_admits};
use semio_framework_value_persistent::list::{PagedList, PagedListReleaseFailure, PagedListReleaseOutcome};
use std::mem::size_of;

/// ⛽️ Quotes the next movement, vector birth or empty-page release without taking either original owner.
pub fn inverse_row_demand<M, const N: usize>(paged: &PagedList<M, N>, row: &Option<M>, output: &Option<Vec<M>>) -> Result<(RetirementDemand, u64), ValueError> {
    if paged.len() > 1 || (paged.len() != 0 && (row.is_some() || output.is_some())) || (row.is_some() && output.is_some()) || output.as_ref().is_some_and(|v| v.len() != 1) {
        return Err(ValueError::invariant("single inverse row has inconsistent ownership"));
    }
    if !paged.is_empty() { return Ok((paged.pop_source_demand().map_err(ValueError::from)?, paged.pop_source_work_demand().map_err(ValueError::from)?)); }
    if row.is_some() {
        let copy = size_of::<Option<M>>().checked_add(size_of::<M>()).and_then(|n| n.checked_add(size_of::<Option<Vec<M>>>())).ok_or_else(|| ValueError::invariant("single inverse row copy extent overflow"))?;
        return Ok((RetirementDemand { copy_bytes: copy, capacity_bytes: size_of::<M>(), depth: 1, ..Default::default() }, 1));
    }
    if output.is_none() { return Err(ValueError::invariant("single inverse row is absent")); }
    if !paged.terminal_is_empty() { return Ok((paged.next_release_demand().map_err(ValueError::from)?, 1)); }
    Ok((RetirementDemand::default(), 0))
}

/// 📤️ Advances one original owner movement; completion leaves the vector in the caller’s output slot.
pub fn inverse_row_step<M, const N: usize>(paged: &mut PagedList<M, N>, row: &mut Option<M>, output: &mut Option<Vec<M>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
    let boundary = effect.performed_boundary();
    let result = (|| {
        let (demand, work) = inverse_row_demand(paged, row, output)?;
        if work == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if effect.grant().maximum_items == 0 || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !paged.is_empty() { return paged.pop_source_step(row, effect).result.map(|step| RetainedCloneStep::Progress(step.progress())); }
        if row.is_some() {
            if !effect.performed(1)? { return Err(ValueError::invariant("single inverse row exceeded its Work authority")); }
            let boxed: Box<[M]> = Box::new([row.take().expect("quoted inverse row")]);
            *output = Some(Vec::from(boxed));
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() }));
        }
        let released = paged.release_empty_page(effect).result.map_err(|error| match error { PagedListReleaseFailure::Work(error) => error, PagedListReleaseFailure::Release(error) => ValueError::from(error) })?;
        let PagedListReleaseOutcome::Ready(released) = released else { return Ok(RetainedCloneStep::Progress(Default::default())); };
        let progress = RetainedCloneProgress { copied_items: usize::from(released.progressed), copied_bytes: released.placed_bytes, released_bytes: released.released_allocation_bytes, ..Default::default() };
        Ok(if paged.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    })();
    RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("single inverse row retains its Work receipt") }
}

#[cfg(test)]
#[path = "../🧪️tests/📋️inverse-row/🦀️.rs"]
mod tests;

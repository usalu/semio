//! 🧭 Staged list-backed AVL path operations; owner binding and retirement remain with the caller.
use semio_framework_value_control_contract::{retained_clone_grant_admits, RetainedAllocationEffect, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_paged_list::PagedList;
use std::mem::size_of;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PathEntry { pub node: usize, pub right: bool }

pub(crate) fn front(list: &PagedList<PathEntry, 4096>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<PathEntry>, ValueError> {
    if list.len() == 0 { return Ok(None); }
    let work = list.get_source_work_demand(0).map_err(ValueError::from)?;
    let demand = RetirementDemand { copy_bytes: size_of::<PathEntry>() + size_of::<Option<PathEntry>>(), depth: list.next_get_depth_demand(0).map_err(ValueError::from)?, ..Default::default() };
    if effect.invocation().is_none() || effect.grant().maximum_items == 0 || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
    if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "path front exceeded Work")); }
    let outcome = list.get_source_step(0, work);
    Ok(outcome.result.map_err(ValueError::from)?.copied())
}

pub(crate) fn push_reserved(list: &mut PagedList<PathEntry, 4096>, input: &mut Option<PathEntry>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    if input.is_none() { return Ok(RetainedCloneStep::Progress(Default::default())); }
    let work = list.push_reserved_source_work_demand().map_err(ValueError::from)?;
    let demand = list.push_reserved_source_demand().map_err(ValueError::from)?;
    if effect.invocation().is_none() || effect.grant().maximum_items == 0 || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "path append exceeded Work")); }
    list.push_reserved_source_step(input, work, effect.grant()).result
}

//! ♻️ Paid clearance of the terminal assembly sealer header.

use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError};
use semio_framework_value::retained_clone::{RetainedCloneProgress,RetainedCloneStep,retained_clone_grant_admits};

/// 📏️ Quotes the resident optional sealer header.
pub(super) fn demand<T>()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<T>>(),depth:1,..Default::default()}}

/// 🧹️ Clears only a terminal owner after physical and Work admission.
pub(super) fn clear<T>(slot:&mut Option<T>,terminal:impl FnOnce(&T)->bool,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
    let owner=slot.as_ref().ok_or_else(||ValueError::invariant("terminal sealer slot is absent"))?;
    if !terminal(owner){return Err(ValueError::invariant("terminal sealer still owns its child").into());}
    let demand=demand::<T>();
    if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()));}
    if !effect.performed(1)?{return Err(ValueError::invariant("terminal sealer exceeded Work").into());}
    slot.take();Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
}

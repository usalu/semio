//! ♻️ Quotes and gates the sealer's actual boxed retirement owner.

use semio_framework_value::{ErasedSnapshotRetirement,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::{RetainedCloneProgress,RetainedCloneStep,retained_clone_grant_admits};

/// ⛽️ Quotes the child and the boxed wrapper's one-unit minimum or terminal release.
pub(super) fn work_floor(work:u64)->u64{work.max(1)}
pub(super) fn work(owner:&dyn ErasedSnapshotRetirement,body:usize)->Result<u64,ValueError>{if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body).map(work_floor)}}

/// 🎟️ Refuses before invoking the owner when its selected Work is unavailable.
pub(super) fn step(slot:&mut Option<Box<dyn ErasedSnapshotRetirement>>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
    let Some(owner)=slot.as_ref() else{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})};
    let required=match work(owner.as_ref(),body){Ok(work)=>work,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};
    match effect.remaining_work_units(){Ok(remaining) if remaining>=required=>semio_framework_value::factory::shared::root::box_close_step(slot,body,effect),Ok(_)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())),work:0}),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
}

/// 📏️ Quotes the final native header clear after the child has become terminal.
pub(super) fn clear_demand<T>()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<T>>(),depth:1,..Default::default()}}

/// 🧹️ Clears only a terminal child under its own physical and Work receipt.
pub(super) fn clear<T>(slot:&mut Option<T>,terminal:impl FnOnce(&T)->bool,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
    let before=effect.performed_boundary();let result=(||{
        let owner=slot.as_ref().ok_or_else(||ValueError::invariant("terminal close slot is absent"))?;
        if !terminal(owner){return Err(ValueError::invariant("terminal close slot still owns its child"));}
        let demand=clear_demand::<T>();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()));}
        if !effect.performed(1)?{return Err(ValueError::invariant("terminal close slot exceeded Work"));}
        slot.take();Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    })();RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_since(before).expect("terminal close retains Work")})
}

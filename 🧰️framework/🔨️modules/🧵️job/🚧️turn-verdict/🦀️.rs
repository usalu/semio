//! 🚧️ What a turn does with a step it cannot take now: wait for a turn that can, or fail the one operation that owns it. Only a broken custody invariant stops the actor.
use semio_framework_diagnostic::{Fault,FaultOrigin};
use semio_framework_value_retained_clone::{RetainedCloneGrant,RetirementDemand,ValueError,ValueRefusalKind,retained_clone_grant_admits};
use crate::{OriginalTurnFailure,OriginalTurnPrimary};

/// 🪫️ Consecutive turns without progress after which waiting is a failure.
pub const TURN_IDLE_LIMIT:u32=64;
/// 📏️ The step needs more than a whole turn grants.
pub const TURN_DEMAND_EXCEEDS_CODE:&str="turn.demand-exceeds-turn";
/// 🛑️ The step fits a turn and still made no progress for [`TURN_IDLE_LIMIT`] turns.
pub const TURN_STALLED_CODE:&str="turn.stalled";
/// 💾️ The guest could not allocate what the step needs.
pub const TURN_OUT_OF_MEMORY_CODE:&str="turn.out-of-memory";
/// 🙅️ The step was refused for a reason a retry does not change.
pub const TURN_OPERATION_REFUSED_CODE:&str="turn.operation-refused";

/// 🔢️ The numbers of a step that failed: what it needs, what a whole turn grants and how long it waited.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TurnRefusal{pub need:RetirementDemand,pub turn:RetainedCloneGrant,pub idle_turns:u32}

impl TurnRefusal{
    /// 🔖️ The stable code the shell translates.
    pub fn code(&self)->&'static str{if retained_clone_grant_admits(self.turn,self.need){TURN_STALLED_CODE}else{TURN_DEMAND_EXCEEDS_CODE}}
    /// ⚠️ The fault of the one operation `owner` that fails.
    pub fn fault(&self,owner:&str)->Fault{Fault::new(FaultOrigin::Framework,self.code(),format!("{owner}: {self}"))}
}

impl std::fmt::Display for TurnRefusal{
    fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        let(need,turn)=(self.need,self.turn);
        write!(out,"{}: needs copy/capacity/release/depth {}/{}/{}/{}, a whole turn grants items/copy/capacity/release/depth {}/{}/{}/{}/{}, idle turns {}",self.code(),need.copy_bytes,need.capacity_bytes,need.release_bytes,need.depth,turn.maximum_items,turn.maximum_copy_bytes,turn.maximum_capacity_bytes,turn.maximum_release_bytes,turn.maximum_depth,self.idle_turns)
    }
}

/// ⚖️ Wait for another turn, or fail the owning operation.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TurnVerdict{Wait,Failed(TurnRefusal)}

/// ⚖️ Waits while `need` fits the whole turn `turn` and the owner has not idled for [`TURN_IDLE_LIMIT`] turns.
pub fn turn_verdict(need:RetirementDemand,turn:RetainedCloneGrant,idle_turns:u32)->TurnVerdict{
    if retained_clone_grant_admits(turn,need)&&idle_turns<TURN_IDLE_LIMIT{TurnVerdict::Wait}else{TurnVerdict::Failed(TurnRefusal{need,turn,idle_turns})}
}

/// ⏳️ Counts the consecutive turns an owner made no progress.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct TurnPatience{idle:u32}

impl TurnPatience{
    /// ⏳️ Records one turn and returns the idle turns so far.
    pub fn observe(&mut self,progressed:bool)->u32{self.idle=if progressed{0}else{self.idle.saturating_add(1)};self.idle}
}

/// 🫧️ The fault of a value refusal the owning operation can carry alone; `None` for a violated invariant.
pub fn contained_value_fault(error:&ValueError)->Option<Fault>{
    let code=match error.kind{
        ValueRefusalKind::InvariantViolated=>return None,
        ValueRefusalKind::WorkLimit|ValueRefusalKind::OwnershipLimit|ValueRefusalKind::DepthLimit=>TURN_DEMAND_EXCEEDS_CODE,
        ValueRefusalKind::AllocationFailed=>TURN_OUT_OF_MEMORY_CODE,
        _=>TURN_OPERATION_REFUSED_CODE,
    };
    Some(Fault::new(FaultOrigin::Framework,code,error.message.clone()))
}

/// 🫧️ The fault of a turn failure the owning operation can carry alone. `None` keeps the failure terminal: a refused receipt, context or work settlement, a violated value invariant and every failure that still holds native owners.
pub fn contained_fault(failure:&OriginalTurnFailure)->Option<Fault>{
    if failure.receipt_refusal.is_some()||failure.context_refusal.is_some()||failure.work_refusal.is_some(){return None}
    match &failure.primary{
        OriginalTurnPrimary::Fault(fault)=>Some(fault.clone()),
        OriginalTurnPrimary::Value(error)=>contained_value_fault(error),
        _=>None,
    }
}

#[path="💉️injection/🦀️.rs"]
mod injection;
pub use injection::{injected_fault,arm_fault_injections,FaultInjections,InjectionSite,FAULT_INJECTION_ENV};

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

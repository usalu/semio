//! ♻️ Paid cancellation of a settled candidate result and its original snapshot.

use super::*;
use semio_framework_value::retained_clone::{OriginalWorkBindingIdentity,RetainedCloneClose};

/// 🧳️ Owns the exact completed candidate until its snapshot and scalar plan retire.
pub(crate) struct CandidateOutputCancel{value:ManuallyDrop<Option<Puzzle2dCreateNodeCandidate>>,close:RetainedCloneClose,work:Option<OriginalWorkBindingIdentity>}
impl Default for CandidateOutputCancel{fn default()->Self{Self{value:ManuallyDrop::new(None),close:Default::default(),work:None}}}
impl CandidateOutputCancel{
    pub(crate) fn terminal_is_empty(&self)->bool{self.value.is_none()&&self.close.is_empty()&&self.work.is_none()}
    /// 📏️ Quotes the two resident result slots used by the handoff.
    pub(crate) fn admit_demand(&self)->Result<(RetirementDemand,u64),ValueError>{if !self.terminal_is_empty(){return Err(ValueError::invariant("candidate cancellation recipient is occupied"));}Ok((RetirementDemand{copy_bytes:2*size_of::<Option<Puzzle2dCreateNodeCandidate>>()+size_of::<Option<OriginalWorkBindingIdentity>>(),depth:1,..Default::default()},1))}
    pub(crate) fn admit(&mut self,input:&mut Option<Puzzle2dCreateNodeCandidate>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        let before=effect.performed_boundary();let result=(||{if input.is_none(){return Err(ValueError::invariant("candidate cancellation input is absent"));}let(demand,work)=self.admit_demand()?;if effect.work_source_turn().is_none(){return Err(ValueError::invariant("candidate cancellation requires original Work"));}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(work)?{return Err(ValueError::invariant("candidate cancellation handoff exceeded Work"));}*self.value=input.take();self.work=Some(OriginalWorkBindingIdentity::from_effect(effect));Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("candidate cancellation handoff retains Work")}
    }
    /// 📏️ Quotes the actual typed snapshot owner or the final inline plan clear.
    pub(crate) fn demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        if !self.close.is_empty(){return Ok((self.close.next_owner_demands::<Puzzle2dSnapshot>(false,&None,body)?,self.close.next_owner_work::<Puzzle2dSnapshot>(false,&None,body)?));}
        let value=self.value.as_ref().ok_or_else(||ValueError::invariant("candidate cancellation is empty"))?;
        if value.snapshot.is_some(){return Ok((self.close.next_owner_demands::<Puzzle2dSnapshot>(true,&None,body)?,self.close.next_owner_work::<Puzzle2dSnapshot>(true,&None,body)?));}
        Ok((RetirementDemand{copy_bytes:size_of::<Option<Puzzle2dCreateNodeCandidate>>()+size_of::<Option<OriginalWorkBindingIdentity>>(),depth:1,..Default::default()},1))
    }
    pub(crate) fn requires_original_birth(&self)->bool{self.close.requires_original_birth()}
    pub(crate) fn requires_original_control(&self)->bool{self.close.requires_original_control()}
    pub(crate) fn original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if !self.requires_original_birth(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("candidate output has no selected original birth").into()),work:0});}self.close.step_original_birth(original,grant)}
    /// 📬️ Advances or recovers the actual owned snapshot retirement.
    pub(crate) fn step_into<'r>(&mut self,body:usize,original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Answer<'r>,ValueError>{
        if !self.work.as_mut().is_some_and(|binding|binding.follow_between_actions(effect,recover)){return Err(ValueError::invariant("candidate output cancellation changed its original Work"));}
        if !self.close.is_empty(){return match(original,recover){(None,false)=>self.close.step_into(body,effect,reply),(None,true)=>self.close.recover_step_into(body,effect,reply),(Some(original),false)=>self.close.step_original_into(original,body,effect,reply),(Some(original),true)=>self.close.recover_step_original_into(original,body,effect,reply)};}
        if recover||original.is_some(){return Err(ValueError::invariant("candidate output has no matching pending retirement"));}
        let(demand,work)=self.demand(body)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
        let value=self.value.as_mut().ok_or_else(||ValueError::invariant("candidate cancellation is empty"))?;
        if value.snapshot.is_some(){let turn=self.close.begin_granted(&mut value.snapshot,effect);return Ok(reply.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)));}
        if !effect.performed(1)?{return Err(ValueError::invariant("candidate plan clear exceeded Work"));}self.value.take();self.work=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
    }
}
impl Drop for CandidateOutputCancel{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"candidate output cancellation retains the original result");if empty{unsafe{ManuallyDrop::drop(&mut self.value);}}}}

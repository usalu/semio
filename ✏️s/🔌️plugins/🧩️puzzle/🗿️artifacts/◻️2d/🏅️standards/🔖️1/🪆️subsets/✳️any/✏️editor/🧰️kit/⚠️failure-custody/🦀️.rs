//! 🧳️ Retains the complete Create Node receiving failure across the Store boundary.
use std::mem::{ManuallyDrop,size_of};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::native_decoding::{NativeReceivingEffectError,NativeReceivingFailure};
use semio_framework_value::retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,OriginalWorkBindingIdentity,RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,retained_clone_grant_admits};

type Reply<'r>=OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Answer<'r>=OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>;

/// 🧳️ Keeps all failure causes until a paid handback or controlled retirement.
pub(crate) struct FailureCustody{value:ManuallyDrop<Option<NativeReceivingFailure>>,close:RetainedCloneClose,work:Option<OriginalWorkBindingIdentity>}
impl Default for FailureCustody{fn default()->Self{Self{value:ManuallyDrop::new(None),close:Default::default(),work:None}}}
impl FailureCustody{
    pub(crate) fn terminal_is_empty(&self)->bool{self.value.is_none()&&self.close.is_empty()&&self.work.is_none()}
    pub(crate) fn failure(&self)->Option<&NativeReceivingFailure>{self.value.as_ref()}
    pub(crate) fn kind(&self)->Option<ValueRefusalKind>{self.failure().and_then(NativeReceivingEffectError::cause).map(|cause|cause.kind)}
    /// 📏️ Quotes the two owned failure slots and original Work identity.
    pub(crate) fn claim_demand(&self)->Result<(RetirementDemand,u64),ValueError>{if !self.terminal_is_empty(){return Err(ValueError::invariant("failure custody is occupied"));}Ok((RetirementDemand{copy_bytes:2*size_of::<Option<NativeReceivingFailure>>()+size_of::<Option<OriginalWorkBindingIdentity>>(),depth:1,..Default::default()},1))}
    pub(crate) fn claim(&mut self,source:&mut Option<NativeReceivingFailure>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        let before=effect.performed_boundary();let result=(||{if source.is_none(){return Err(ValueError::invariant("failure custody source is empty"));}let(demand,work)=self.claim_demand()?;if effect.work_source_turn().is_none(){return Err(ValueError::invariant("failure custody requires original Work"));}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(work)?{return Err(ValueError::invariant("failure custody claim exceeded Work"));}*self.value=source.take();self.work=Some(OriginalWorkBindingIdentity::from_effect(effect));Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("failure custody claim retains Work")}
    }
    /// 📏️ Quotes exact owned handback without copying any error causes.
    pub(crate) fn take_demand(&self)->Result<(RetirementDemand,u64),ValueError>{if self.value.is_none()||!self.close.is_empty()||self.work.is_none(){return Err(ValueError::invariant("failure custody cannot hand back"));}Ok((RetirementDemand{copy_bytes:2*size_of::<Option<NativeReceivingFailure>>()+size_of::<Option<OriginalWorkBindingIdentity>>(),depth:1,..Default::default()},1))}
    pub(crate) fn take(&mut self,destination:&mut Option<NativeReceivingFailure>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        let before=effect.performed_boundary();let result=(||{if destination.is_some(){return Err(ValueError::invariant("failure custody destination is occupied"));}let(demand,work)=self.take_demand()?;if !self.work.as_mut().is_some_and(|binding|binding.follow_between_actions(effect,false)){return Err(ValueError::invariant("failure custody changed original Work"));}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(work)?{return Err(ValueError::invariant("failure custody handback exceeded Work"));}*destination=self.value.take();self.work=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("failure custody handback retains Work")}
    }
    pub(crate) fn close_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{if self.terminal_is_empty(){return Err(ValueError::invariant("failure custody is empty"));}if self.value.is_none()&&self.close.is_empty(){return Ok((RetirementDemand{copy_bytes:size_of::<Option<OriginalWorkBindingIdentity>>(),depth:1,..Default::default()},1));}Ok((self.close.next_owner_demands::<NativeReceivingFailure>(self.value.is_some(),&None,body)?,self.close.next_owner_work::<NativeReceivingFailure>(self.value.is_some(),&None,body)?))}
    pub(crate) fn requires_original_birth(&self)->bool{self.close.requires_original_birth()}
    pub(crate) fn requires_original_control(&self)->bool{self.close.requires_original_control()}
    pub(crate) fn original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.close.step_original_birth(original,grant)}
    /// 📬️ Advances or recovers the actual controlled retirement of every retained cause.
    pub(crate) fn close_into<'r>(&mut self,body:usize,original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Answer<'r>,ValueError>{
        if !self.work.as_mut().is_some_and(|binding|binding.follow_between_actions(effect,recover)){return Err(ValueError::invariant("failure custody changed original Work"));}
        if !self.close.is_empty(){return match(original,recover){(None,false)=>self.close.step_into(body,effect,reply),(None,true)=>self.close.recover_step_into(body,effect,reply),(Some(original),false)=>self.close.step_original_into(original,body,effect,reply),(Some(original),true)=>self.close.recover_step_original_into(original,body,effect,reply)};}
        if recover||original.is_some(){return Err(ValueError::invariant("failure custody has no matching pending retirement"));}let(demand,work)=self.close_demand(body)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
        if self.value.is_some(){let turn=self.close.begin_granted(&mut self.value,effect);return Ok(reply.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)));}
        if !effect.performed(work)?{return Err(ValueError::invariant("failure custody clear exceeded Work"));}self.work=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_bytes:demand.copy_bytes,..Default::default()}))))
    }
}
impl Drop for FailureCustody{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"failure custody retains original causes");if empty{unsafe{ManuallyDrop::drop(&mut self.value);}}}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

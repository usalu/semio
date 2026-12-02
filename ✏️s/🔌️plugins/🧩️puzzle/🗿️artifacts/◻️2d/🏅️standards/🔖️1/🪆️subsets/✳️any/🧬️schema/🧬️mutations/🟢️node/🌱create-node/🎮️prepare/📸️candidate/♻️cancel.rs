//! ♻️ Candidate cancellation retains its selected clone or owned retirement action.

use super::*;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure};
use semio_framework_value::retained_clone::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,OriginalEffectReply,OriginalEffectReplyComplete,OriginalWorkBindingIdentity,RetainedCloneGrant,retained_clone_grant_admits,admit_retained_clone_progress};

type LoanIdentity=(semio_framework_value::retained_clone::NativeAllocationIdentity,Option<u64>,OriginalWorkBindingIdentity);
type Reply<'r>=OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Complete<'r>=OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct CancellationRoute{invocation:OriginalEffectInvocationIdentity,phase:u8,owner:u8,begin:bool,body:usize,grant:RetainedCloneGrant,binding:OriginalWorkBindingIdentity,loan:Option<LoanIdentity>,child:RetirementDemand,demand:RetirementDemand,child_work:u64,work:u64,prefix:usize}

impl Puzzle2dCreateNodeCandidateCursor{
    fn cancellation_owner(&self)->Option<(u8,bool)>{
        if !self.preparation.terminal_is_empty(){return None;}
        if !self.clone_owner.terminal_is_empty(){return Some(match &self.clone_owner{CloneOwner::Snapshot(c)=>(1,!c.close_started()),CloneOwner::Node(c)=>(2,!c.close_started())});}
        if !self.retirement.is_empty(){return Some((3,false));}
        None
    }

    /// 📏️ Quotes the selected resident clone or original owned-retirement close.
    pub fn cancellation_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        if !self.closing{return Err(refusal("candidate cancellation was not started"));}
        if let Some(route)=self.cancel_route{if route.body!=body{return Err(refusal("candidate cancellation changed its pending body"));}return Ok((route.demand,route.work));}
        let (owner,begin)=self.cancellation_owner().ok_or_else(||refusal("candidate has no selected resident close"))?;
        let (child,child_work)=match (&self.clone_owner,owner,begin){
            (CloneOwner::Snapshot(c),1,true)=>(c.begin_close_demand()?,c.begin_close_work_demand()?),
            (CloneOwner::Snapshot(c),1,false)=>(c.close_demands(body)?,c.close_work_demand(body)?),
            (CloneOwner::Node(c),2,true)=>(c.begin_close_demand()?,c.begin_close_work_demand()?),
            (CloneOwner::Node(c),2,false)=>(c.close_demands(body)?,c.close_work_demand(body)?),
            (_,3,_)=>(self.retirement.next_owner_demands::<Puzzle2dSnapshot>(false,&None,body)?,self.retirement.next_owner_work::<Puzzle2dSnapshot>(false,&None,body)?),
            _=>return Err(refusal("candidate cancellation owner changed")),
        };
        let prefix=2*size_of::<Option<CancellationRoute>>();let mut demand=child;
        demand.copy_bytes=demand.copy_bytes.checked_add(prefix).ok_or_else(||refusal("candidate cancellation copy overflow"))?;
        demand.depth=demand.depth.checked_add(1).ok_or_else(||refusal("candidate cancellation depth overflow"))?;
        Ok((demand,child_work.checked_add(1).ok_or_else(||refusal("candidate cancellation Work overflow"))?))
    }
    pub fn cancellation_pending(&self)->bool{self.cancel_route.is_some()}
    pub fn cancellation_requires_original_birth(&self)->bool{if self.cancel_route.is_some(){return false;}match self.cancellation_owner(){Some((1,false))=>matches!(&self.clone_owner,CloneOwner::Snapshot(c) if c.requires_original_birth()),Some((2,false))=>matches!(&self.clone_owner,CloneOwner::Node(c) if c.requires_original_birth()),Some((3,false))=>self.retirement.requires_original_birth(),_=>false}}
    pub fn cancellation_requires_original_control(&self)->bool{if let Some(route)=self.cancel_route{return route.loan.is_some();}match self.cancellation_owner(){Some((1,false))=>matches!(&self.clone_owner,CloneOwner::Snapshot(c) if c.requires_original_control()),Some((2,false))=>matches!(&self.clone_owner,CloneOwner::Node(c) if c.requires_original_control()),Some((3,false))=>self.retirement.requires_original_control(),_=>false}}

    /// 🌱️ Continues the actual selected original retirement birth.
    pub fn cancellation_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if !self.closing||self.cancel_route.is_some()||!self.cancellation_requires_original_birth(){return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(refusal("candidate has no selected cancellation birth").into()),work:0});}
        match self.cancellation_owner(){Some((1,false))=>match &mut self.clone_owner{CloneOwner::Snapshot(c)=>c.close_original_birth_step(original,grant),_=>unreachable!()},Some((2,false))=>match &mut self.clone_owner{CloneOwner::Node(c)=>c.close_original_birth_step(original,grant),_=>unreachable!()},Some((3,false))=>self.retirement.step_original_birth(original,grant),_=>unreachable!()}
    }

    /// 📥️ Starts the selected resident cancellation without an original loan.
    pub fn cancellation_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.cancellation_reply(body,None,effect,reply,false)}
    /// 🔁️ Recovers the same selected cancellation.
    pub fn recover_cancellation_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.cancellation_reply(body,None,effect,reply,true)}
    /// 🔐️ Starts the selected cancellation under its original retirement loan.
    pub fn cancellation_original_into<'r>(&mut self,body:usize,original:&mut OriginalRetirementCloseLoan<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.cancellation_reply(body,Some(original),effect,reply,false)}
    /// ♻️ Recovers the same cancellation and original retirement loan.
    pub fn recover_cancellation_original_into<'r>(&mut self,body:usize,original:&mut OriginalRetirementCloseLoan<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.cancellation_reply(body,Some(original),effect,reply,true)}

    fn cancellation_reply<'r>(&mut self,body:usize,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Complete<'r>,ValueError>{
        if !self.closing||self.route.is_some()||self.answer.is_some(){return Err(refusal("candidate cancellation is not available"));}
        let invocation=effect.invocation().ok_or_else(||refusal("candidate cancellation requires an invocation"))?;
        if invocation.mode()!=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive}{return Err(refusal("candidate cancellation invocation mode changed"));}
        let invocation=invocation.identity();
        let loan=match original.as_deref_mut(){Some(loan)=>{let binding=loan.original_work().binding_identity()?;if !binding.matches_effect(effect){return Err(refusal("candidate cancellation loan changed Work"));}Some((loan.ledger_identity(),loan.retirement_recipient_identity(),binding))},None=>None};
        let route=if let Some(route)=self.cancel_route{
            if !recover||route.invocation!=invocation||route.phase!=self.phase||route.body!=body||route.grant!=effect.grant()||route.binding!=OriginalWorkBindingIdentity::from_effect(effect)||route.loan!=loan{return Err(refusal("candidate cancellation recovery changed its action"));}route
        }else{
            if recover{return Err(refusal("candidate cancellation has no pending action"));}
            if self.cancellation_requires_original_birth(){return Err(refusal("candidate cancellation requires its original birth"));}
            if self.cancellation_requires_original_control()!=loan.is_some(){return Err(refusal("candidate cancellation has the wrong original loan"));}
            let (owner,begin)=self.cancellation_owner().ok_or_else(||refusal("candidate has no selected resident close"))?;
            let (demand,work)=self.cancellation_demand(body)?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
            let prefix=2*size_of::<Option<CancellationRoute>>();let mut child=demand;child.copy_bytes-=prefix;child.depth-=1;
            if !effect.performed(1)?{return Err(refusal("candidate cancellation route exceeded Work"));}
            CancellationRoute{invocation,phase:self.phase,owner,begin,body,grant:effect.grant(),binding:OriginalWorkBindingIdentity::from_effect(effect),loan,child,demand,child_work:work-1,work,prefix}
        };
        let state=&mut *self.state;
        let mut scope=reply.scope_mapped(&mut state.cancel_route,route,move |result|{
            let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:route.child.copy_bytes,maximum_capacity_bytes:route.child.capacity_bytes,maximum_release_bytes:route.child.release_bytes,maximum_depth:route.child.depth};
            let child=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
            let violation=match &result{Ok(_)=>admit_retained_clone_progress(grant,child,"candidate cancellation child").err(),Err(_)=>None};
            let mut progress=child.checked_add(RetainedCloneProgress{copied_bytes:route.prefix,..Default::default()}).map_err(|_|OriginalRetirementFailure::from(refusal("candidate cancellation receipt overflow")))?;progress.copied_items=progress.copied_items.max(1);
            if let Some(error)=violation{return Err(OriginalRetirementFailure::from(error).with_retained_progress(progress));}
            result.map(|_|RetainedCloneStep::Progress(progress)).map_err(|error|error.with_retained_progress(progress))
        })?;
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:route.child.copy_bytes,maximum_capacity_bytes:route.child.capacity_bytes,maximum_release_bytes:route.child.release_bytes,maximum_depth:route.child.depth};
        let remaining=effect.remaining_work_units()?;let mut child=effect.reborrow(grant,route.child_work.min(remaining))?;let token=scope.borrow()?;
        match (&mut state.clone_owner,route.owner,route.begin){
            (CloneOwner::Snapshot(c),1,true)=>{drop(if recover{c.recover_begin_close_into(&mut child,token)}else{c.begin_close_into(&mut child,token)}?);},
            (CloneOwner::Node(c),2,true)=>{drop(if recover{c.recover_begin_close_into(&mut child,token)}else{c.begin_close_into(&mut child,token)}?);},
            (CloneOwner::Snapshot(c),1,false)=>{drop(match original.as_deref_mut(){Some(loan)=>if recover{c.recover_close_original_into(loan,body,&mut child,token)}else{c.close_original_into(loan,body,&mut child,token)},None=>if recover{c.recover_close_into(body,&mut child,token)}else{c.close_into(body,&mut child,token)}}?);},
            (CloneOwner::Node(c),2,false)=>{drop(match original.as_deref_mut(){Some(loan)=>if recover{c.recover_close_original_into(loan,body,&mut child,token)}else{c.close_original_into(loan,body,&mut child,token)},None=>if recover{c.recover_close_into(body,&mut child,token)}else{c.close_into(body,&mut child,token)}}?);},
            (_,3,false)=>{drop(match original.as_deref_mut(){Some(loan)=>if recover{state.retirement.recover_step_original_into(loan,body,&mut child,token)}else{state.retirement.step_original_into(loan,body,&mut child,token)},None=>if recover{state.retirement.recover_step_into(body,&mut child,token)}else{state.retirement.step_into(body,&mut child,token)}}?);},
            _=>return Err(refusal("candidate cancellation owner changed")),
        }
        Ok(scope.forwarded())
    }
}

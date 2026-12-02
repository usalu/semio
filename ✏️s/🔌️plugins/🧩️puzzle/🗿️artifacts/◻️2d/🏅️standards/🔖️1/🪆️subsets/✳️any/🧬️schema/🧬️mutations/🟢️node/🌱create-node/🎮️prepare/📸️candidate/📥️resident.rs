//! 📥️ Resident candidate clone turns retain the original child reply and authority.

use super::*;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure};
use semio_framework_value::retained_clone::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,OriginalEffectReply,OriginalEffectReplyComplete,OriginalWorkBindingIdentity,RetainedCloneGrant,retained_clone_grant_admits,admit_retained_clone_progress};

type Identity=(u64,usize,usize,usize);
type LoanIdentity=(semio_framework_value::retained_clone::NativeAllocationIdentity,Option<u64>,OriginalWorkBindingIdentity);

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct CandidateRoute{
    invocation:OriginalEffectInvocationIdentity,phase:u8,source:Identity,mutation:Identity,body:usize,maximum:u64,
    grant:RetainedCloneGrant,work_binding:OriginalWorkBindingIdentity,loan:Option<LoanIdentity>,begin:bool,
    demand:RetirementDemand,child:RetirementDemand,work:u64,child_work:u64,prefix:usize,
}

type Reply<'r>=OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Complete<'r>=OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>;

impl Puzzle2dCreateNodeCandidateCursor{
    /// 📏️ Quotes the selected child and the resident route needed to recover it.
    pub fn advance_clone_demand(&self,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing||!matches!(self.phase,2..=7)||!self.source.check(source)?||!self.mutation.check(mutation)?{return Err(refusal("create candidate clone is not selected or bound"));}
        if let Some(route)=self.route{if route.source!=source.reference_identity()||route.mutation!=mutation.reference_identity()||route.body!=body||route.maximum!=maximum{return Err(refusal("candidate clone pending quote changed"));}return Ok((route.demand,route.work));}
        if matches!(self.phase,4|7)&&self.clone_owner.terminal_is_empty(){return Ok((RetirementDemand{copy_bytes:size_of::<u8>(),depth:1,..Default::default()},1));}
        let prefix_work=1+if self.phase==5{RetainedCloneRef::<CreateNode>::projection_work_demand(1)?}else{0};let available=maximum.saturating_sub(prefix_work);
        let (child,child_work)=match (&self.clone_owner,self.phase){
            (CloneOwner::Snapshot(c),2)=>{let selected=c.advance_selection(source,body,available)?;(selected.demand(),selected.work())},
            (CloneOwner::Snapshot(c),3)=>(c.take_demand()?,c.take_work_demand()?),
            (CloneOwner::Snapshot(c),4) if !c.close_started()=>(c.begin_close_demand()?,c.begin_close_work_demand()?),
            (CloneOwner::Snapshot(c),4)=>(c.close_demands(body)?,c.close_work_demand(body)?),
            (CloneOwner::Node(c),5)=>{let selected=c.advance_selection(mutation.project(1,|m|&m.node),body,available)?;(selected.demand(),selected.work())},
            (CloneOwner::Node(c),6)=>(c.take_demand()?,c.take_work_demand()?),
            (CloneOwner::Node(c),7) if !c.close_started()=>(c.begin_close_demand()?,c.begin_close_work_demand()?),
            (CloneOwner::Node(c),7)=>(c.close_demands(body)?,c.close_work_demand(body)?),
            _=>return Err(refusal("create candidate clone owner changed")),
        };
        let prefix=2*size_of::<Option<CandidateRoute>>() + (if matches!(self.phase,3|6){2*size_of::<Option<Result<RetainedCloneStep,ValueError>>>()}else{0}) + size_of::<u8>() + (if self.phase==5{RetainedCloneRef::<CreateNode>::projection_demand::<Puzzle2dNode>().copy_bytes}else{0});
        let mut demand=child;demand.copy_bytes=demand.copy_bytes.checked_add(prefix).ok_or_else(||refusal("candidate route copy overflow"))?;
        demand.depth=demand.depth.checked_add(1).ok_or_else(||refusal("candidate route depth overflow"))?;
        Ok((demand,child_work.checked_add(prefix_work).ok_or_else(||refusal("candidate route Work overflow"))?))
    }

    pub fn advance_clone_pending(&self)->bool{self.route.is_some()}

    /// 📥️ Starts a resident clone turn without an original retirement loan.
    pub fn advance_clone_into<'r>(&mut self,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.clone_reply(source,mutation,body,maximum,None,effect,reply,false)}
    /// 🔁️ Recovers the same resident clone turn.
    pub fn recover_advance_clone_into<'r>(&mut self,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.clone_reply(source,mutation,body,maximum,None,effect,reply,true)}
    /// 🔐️ Starts a clone turn with its actual original retirement loan.
    pub fn advance_clone_original_into<'r>(&mut self,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,body:usize,maximum:u64,original:&mut OriginalRetirementCloseLoan<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.clone_reply(source,mutation,body,maximum,Some(original),effect,reply,false)}
    /// ♻️ Recovers a clone turn with the same original retirement loan.
    pub fn recover_advance_clone_original_into<'r>(&mut self,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,body:usize,maximum:u64,original:&mut OriginalRetirementCloseLoan<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.clone_reply(source,mutation,body,maximum,Some(original),effect,reply,true)}

    fn clone_reply<'r>(&mut self,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,body:usize,maximum:u64,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Complete<'r>,ValueError>{
        if self.closing||!matches!(self.phase,2..=7)||!self.source.check(source)?||!self.mutation.check(mutation)?{return Err(refusal("candidate clone source changed"));}
        let invocation=effect.invocation().ok_or_else(||refusal("candidate clone requires original invocation"))?;
        if invocation.mode()!=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive}{return Err(refusal("candidate clone invocation mode changed"));}
        let invocation=invocation.identity();
        let loan=match original.as_deref_mut(){Some(loan)=>{let binding=loan.original_work().binding_identity()?;if !binding.matches_effect(effect){return Err(refusal("candidate clone loan changed Work"));}Some((loan.ledger_identity(),loan.retirement_recipient_identity(),binding))},None=>None};
        if !recover&&self.advance_requires_original_birth(){return Err(refusal("candidate clone requires its original birth step"));}
        if !recover&&self.advance_requires_original_control()!=loan.is_some(){return Err(refusal("candidate clone has the wrong original loan"));}
        let route=if let Some(route)=self.route{
            if !recover||route.invocation!=invocation||route.phase!=self.phase||route.source!=source.reference_identity()||route.mutation!=mutation.reference_identity()||route.body!=body||route.maximum!=maximum||route.grant!=effect.grant()||route.work_binding!=OriginalWorkBindingIdentity::from_effect(effect)||route.loan!=loan{return Err(refusal("candidate clone recovery changed its selected action"));}route
        }else{
            if recover||self.answer.is_some(){return Err(refusal("candidate clone has no matching pending action"));}
            let (demand,work)=self.advance_clone_demand(source,mutation,body,maximum)?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
            if matches!(self.phase,4|7)&&self.clone_owner.terminal_is_empty(){if !effect.performed(1)?{return Err(refusal("candidate clone transition exceeded Work"));}self.phase=if self.phase==4{14}else{8};return Ok(reply.complete(Ok(payload_progress(size_of::<u8>()))));}
            let prefix_work=1+if self.phase==5{RetainedCloneRef::<CreateNode>::projection_work_demand(1)?}else{0};let child_work=work-prefix_work;let prefix=2*size_of::<Option<CandidateRoute>>() + (if matches!(self.phase,3|6){2*size_of::<Option<Result<RetainedCloneStep,ValueError>>>()}else{0}) + size_of::<u8>() + (if self.phase==5{RetainedCloneRef::<CreateNode>::projection_demand::<Puzzle2dNode>().copy_bytes}else{0});
            let mut child=demand;child.copy_bytes-=prefix;child.depth-=1;
            if !effect.performed(prefix_work)?{return Err(refusal("candidate clone route exceeded Work"));}
            let begin=match (&self.clone_owner,self.phase){(CloneOwner::Snapshot(c),4)=>!c.close_started(),(CloneOwner::Node(c),7)=>!c.close_started(),_=>false};
            CandidateRoute{invocation,phase:self.phase,source:source.reference_identity(),mutation:mutation.reference_identity(),body,maximum,grant:effect.grant(),work_binding:OriginalWorkBindingIdentity::from_effect(effect),loan,begin,demand,child,work,child_work,prefix}
        };
        let state=&mut *self.state;
        let phase=&mut state.phase;
        let mut scope=reply.scope_mapped(&mut state.route,route,move |result|{
            let child_grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:route.child.copy_bytes,maximum_capacity_bytes:route.child.capacity_bytes,maximum_release_bytes:route.child.release_bytes,maximum_depth:route.child.depth};
            let child_progress=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
            let violation=match &result{Ok(_)=>admit_retained_clone_progress(child_grant,child_progress,"candidate clone child").err(),Err(_)=>None};
            let mut progress=child_progress.checked_add(RetainedCloneProgress{copied_bytes:route.prefix,..Default::default()}).map_err(|_|OriginalRetirementFailure::from(refusal("candidate clone receipt overflow")))?;progress.copied_items=progress.copied_items.max(1);
            if let Some(error)=violation{return Err(OriginalRetirementFailure::from(error).with_retained_progress(progress));}
            if matches!(&result,Ok(RetainedCloneStep::Complete(_))){match route.phase{2=>*phase=3,3=>*phase=4,5=>*phase=6,6=>*phase=7,_=>{}}}
            result.map(|_|RetainedCloneStep::Progress(progress)).map_err(|error|error.with_retained_progress(progress))
        })?;
        if state.answer.is_none(){
            let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:route.child.copy_bytes,maximum_capacity_bytes:route.child.capacity_bytes,maximum_release_bytes:route.child.release_bytes,maximum_depth:route.child.depth};
            let remaining=effect.remaining_work_units()?;let mut child=effect.reborrow(grant,route.child_work.min(remaining))?;
            match (&mut state.clone_owner,route.phase){
                (CloneOwner::Snapshot(c),2)=>{let token=scope.borrow()?;drop(if recover{c.recover_advance_into(source,body,route.child_work,&mut child,token)}else{c.advance_into(source,body,route.child_work,&mut child,token)}?);},
                (CloneOwner::Node(c),5)=>{let token=scope.borrow()?;let projected=mutation.project(1,|m|&m.node);drop(if recover{c.recover_advance_into(projected,body,route.child_work,&mut child,token)}else{c.advance_into(projected,body,route.child_work,&mut child,token)}?);},
                (CloneOwner::Snapshot(c),3)=>{let token=OriginalEffectReply::borrow(&mut state.answer)?;drop(if recover{c.recover_take(&mut state.candidate,&mut child,token)}else{c.take(&mut state.candidate,&mut child,token)}?);},
                (CloneOwner::Node(c),6)=>{let token=OriginalEffectReply::borrow(&mut state.answer)?;drop(if recover{c.recover_take(&mut state.pending,&mut child,token)}else{c.take(&mut state.pending,&mut child,token)}?);},
                (CloneOwner::Snapshot(c),4)=>{let token=scope.borrow()?;drop(if route.begin{if recover{c.recover_begin_close_into(&mut child,token)}else{c.begin_close_into(&mut child,token)}}else{match original.as_deref_mut(){Some(loan)=>if recover{c.recover_close_original_into(loan,body,&mut child,token)}else{c.close_original_into(loan,body,&mut child,token)},None=>if recover{c.recover_close_into(body,&mut child,token)}else{c.close_into(body,&mut child,token)}}}?);},
                (CloneOwner::Node(c),7)=>{let token=scope.borrow()?;drop(if route.begin{if recover{c.recover_begin_close_into(&mut child,token)}else{c.begin_close_into(&mut child,token)}}else{match original.as_deref_mut(){Some(loan)=>if recover{c.recover_close_original_into(loan,body,&mut child,token)}else{c.close_original_into(loan,body,&mut child,token)},None=>if recover{c.recover_close_into(body,&mut child,token)}else{c.close_into(body,&mut child,token)}}}?);},
                _=>return Err(refusal("candidate clone owner changed")),
            }
        }
        if matches!(route.phase,3|6){semio_framework_value::retained_clone::forward_original_value_reply(&mut state.answer,scope.borrow()?)?;}
        Ok(scope.forwarded())
    }
}

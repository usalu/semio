//! ♻️ Literal inverse cancellation retains the same original child, loan and reply.

use super::*;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure};
use semio_framework_value::retained_clone::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,OriginalEffectReply,OriginalEffectReplyComplete,OriginalWorkBindingIdentity,retained_clone_grant_admits,admit_retained_clone_progress};
use semio_framework_value::retirement::controlled::ErasedControlledRetirement;

type LoanIdentity=(semio_framework_value::retained_clone::NativeAllocationIdentity,Option<u64>,OriginalWorkBindingIdentity);
type Reply<'r>=OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Complete<'r>=OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct CancellationRoute { invocation:OriginalEffectInvocationIdentity, phase:u8, owner:u8, begin:bool, body:usize, grant:RetainedCloneGrant, binding:OriginalWorkBindingIdentity, loan:Option<LoanIdentity>, child:RetirementDemand, demand:RetirementDemand, child_work:u64, work:u64, prefix:usize }

impl<M:Puzzle2dLiteralIdInverse<O>,O:semio_framework_value::retirement::RetireOwned+Sync> Puzzle2dLiteralIdInverseCursor<M,O> {
    fn cancellation_owner(&self)->Option<(u8,bool)> {
        if !self.identifier.terminal_is_empty() { return Some((1,!self.identifier.close_started())); }
        if self.identifier_output.is_some() { return None; }
        match &self.held {
            Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) if !owner.terminal_is_empty() => Some((2,false)),
            Puzzle2dLiteralIdInverseHeld::InverseClose(owner) if !owner.terminal_is_empty() => Some((3,false)),
            Puzzle2dLiteralIdInverseHeld::Empty if self.inverse.terminal_is_empty() && self.mutation.is_some() => Some((4,false)),
            _ => None,
        }
    }

    /// ⛽️ Quotes the paid transition into cancellation after every advance action has settled.
    pub fn begin_cancellation_demand(&self)->Result<(RetirementDemand,u64),ValueError> {
        if self.pending.is_some() || self.take_reply.is_some() || self.cancel_route.is_some() { return Err(refusal("literal inverse must recover its pending action before cancellation")); }
        Ok(if self.closing { (RetirementDemand::default(),0) } else { (RetirementDemand { copy_bytes:size_of::<bool>(),depth:1,..Default::default() },1) })
    }
    /// 🚦️ Starts cancellation only after the actual boolean transition is paid.
    pub fn begin_cancellation_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError> {
        let (demand,work)=self.begin_cancellation_demand()?;
        if work==0 { return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))); }
        if effect.work_source_turn().is_none() { return Err(refusal("literal inverse cancellation requires original Work")); }
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if !effect.performed(work)? { return Err(refusal("literal inverse cancellation start exceeded Work")); }
        self.closing=true;
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
    }

    /// 📏️ Quotes the exact next scalar or resident original close action.
    pub fn cancellation_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError> {
        if !self.closing || self.pending.is_some() || self.take_reply.is_some() { return Err(refusal("literal inverse cancellation requires its settled original action")); }
        if let Some(route)=self.cancel_route { if route.body!=body { return Err(refusal("literal inverse cancellation changed its pending body")); } return Ok((route.demand,route.work)); }
        if self.terminal_is_empty() { return Ok((RetirementDemand::default(),0)); }
        if self.identifier_output.is_some() && !matches!(self.held,Puzzle2dLiteralIdInverseHeld::Empty) { return Err(refusal("literal inverse cancellation has duplicate identifier owners")); }
        if let Some((owner,begin))=self.cancellation_owner() {
            let (child,child_work)=match owner {
                1 if begin => (self.identifier.begin_close_demand()?,self.identifier.begin_close_work_demand()?),
                1 => (self.identifier.close_demands(body)?,self.identifier.close_work_demand(body)?),
                2 => match &self.held { Puzzle2dLiteralIdInverseHeld::PayloadClose(owner)=>(owner.next_demand(body)?,owner.next_computational_work(body)?),_=>unreachable!() },
                3 => match &self.held { Puzzle2dLiteralIdInverseHeld::InverseClose(owner)=>(owner.next_demand(body)?,owner.next_computational_work(body)?),_=>unreachable!() },
                4 => (RetainedCloneBinding::close_demand(&self.mutation,body)?,RetainedCloneBinding::close_work_demand(&self.mutation,body)?),
                _ => return Err(refusal("literal inverse cancellation owner changed")),
            };
            let prefix=2*size_of::<Option<CancellationRoute>>();let mut demand=child;
            demand.copy_bytes=demand.copy_bytes.checked_add(prefix).ok_or_else(||refusal("literal inverse cancellation copy overflow"))?;
            demand.depth=demand.depth.checked_add(1).ok_or_else(||refusal("literal inverse cancellation depth overflow"))?;
            return Ok((demand,child_work.checked_add(1).ok_or_else(||refusal("literal inverse cancellation Work overflow"))?));
        }
        let bytes=if self.identifier_output.is_some(){size_of::<Option<PagedUtf8<{usize::MAX}>>>()+size_of::<Puzzle2dLiteralIdInverseHeld<O>>()}
            else { match &self.held {
                Puzzle2dLiteralIdInverseHeld::Payload(_)=>2*size_of::<Puzzle2dLiteralIdInverseHeld<O>>()+size_of::<O>(),
                Puzzle2dLiteralIdInverseHeld::PayloadClose(_)|Puzzle2dLiteralIdInverseHeld::InverseClose(_)=>size_of::<Puzzle2dLiteralIdInverseHeld<O>>(),
                Puzzle2dLiteralIdInverseHeld::Empty if !self.inverse.terminal_is_empty()=>size_of::<Puzzle2dLiteralIdInverseHeld<O>>()+size_of::<PagedList<O,{usize::MAX}>>(),
                _=>return Err(refusal("literal inverse has no cancellation frontier")),
            }};
        Ok((RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()},1))
    }
    pub fn cancellation_started(&self)->bool { self.closing }
    pub fn cancellation_pending(&self)->bool { self.cancel_route.is_some() }
    pub fn cancellation_requires_original_birth(&self)->bool {
        if self.cancel_route.is_some(){return false;}
        match self.cancellation_owner() {
            Some((1,false))=>self.identifier.requires_original_birth(),
            Some((2,false))=>matches!(&self.held,Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) if owner.requires_original_birth()),
            Some((3,false))=>matches!(&self.held,Puzzle2dLiteralIdInverseHeld::InverseClose(owner) if owner.requires_original_birth()),
            Some((4,false))=>RetainedCloneBinding::requires_original_birth(&self.mutation),_=>false,
        }
    }
    pub fn cancellation_requires_original_control(&self)->bool {
        if let Some(route)=self.cancel_route { return route.loan.is_some(); }
        match self.cancellation_owner() {
            Some((1,false))=>self.identifier.requires_original_control(),
            Some((2,false))=>matches!(&self.held,Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) if ErasedControlledRetirement::requires_original_control(owner)),
            Some((3,false))=>matches!(&self.held,Puzzle2dLiteralIdInverseHeld::InverseClose(owner) if ErasedControlledRetirement::requires_original_control(owner)),
            Some((4,false))=>RetainedCloneBinding::requires_original_control(&self.mutation),_=>false,
        }
    }
    /// 📐️ Quotes only the selected original Birth, before its later routed close.
    pub fn cancellation_original_birth_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError> {
        if !self.cancellation_requires_original_birth() { return Err(refusal("literal inverse cancellation has no selected original birth")); }
        let (mut demand,work)=self.cancellation_demand(body)?;
        demand.copy_bytes=demand.copy_bytes.checked_sub(2*size_of::<Option<CancellationRoute>>()).ok_or_else(||refusal("literal inverse birth copy underflow"))?;
        demand.depth=demand.depth.checked_sub(1).ok_or_else(||refusal("literal inverse birth depth underflow"))?;
        Ok((demand,work.checked_sub(1).ok_or_else(||refusal("literal inverse birth Work underflow"))?))
    }

    /// 🌱️ Continues the selected actual original retirement birth.
    pub fn cancellation_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll {
        if !self.closing || self.pending.is_some() || self.cancel_route.is_some() { return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(refusal("literal inverse cancellation birth is not selected").into()),work:0}); }
        match self.cancellation_owner() {
            Some((1,false))=>self.identifier.close_original_birth_step(original,grant),
            Some((2,false))=>match &mut self.held { Puzzle2dLiteralIdInverseHeld::PayloadClose(owner)=>owner.step_original_birth(original,grant),_=>unreachable!() },
            Some((3,false))=>match &mut self.held { Puzzle2dLiteralIdInverseHeld::InverseClose(owner)=>owner.step_original_birth(original,grant),_=>unreachable!() },
            Some((4,false))=>RetainedCloneBinding::close_original_birth_step(&mut self.mutation,original,grant),
            _=>semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(refusal("literal inverse cancellation birth has no owner").into()),work:0}),
        }
    }

    /// 📥️ Begins a cancellation close inside the original caller reply.
    pub fn cancellation_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.cancellation_reply(body,None,effect,reply,false)}
    /// 🔁️ Resumes the same resident cancellation action.
    pub fn recover_cancellation_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.cancellation_reply(body,None,effect,reply,true)}
    /// 🔐️ Begins cancellation with the selected original retirement loan.
    pub fn cancellation_original_into<'r>(&mut self,body:usize,original:&mut OriginalRetirementCloseLoan<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.cancellation_reply(body,Some(original),effect,reply,false)}
    /// ♻️ Resumes cancellation with the same original retirement loan.
    pub fn recover_cancellation_original_into<'r>(&mut self,body:usize,original:&mut OriginalRetirementCloseLoan<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Complete<'r>,ValueError>{self.cancellation_reply(body,Some(original),effect,reply,true)}

    fn cancellation_reply<'r>(&mut self,body:usize,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Complete<'r>,ValueError> {
        if !self.closing || self.pending.is_some() || self.take_reply.is_some() { return Err(refusal("literal inverse cancellation requires its settled original action")); }
        let invocation=effect.invocation().ok_or_else(||refusal("literal inverse cancellation requires an invocation"))?;
        if invocation.mode()!=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive} { return Err(refusal("literal inverse cancellation invocation mode changed")); }
        let invocation_identity=invocation.identity();
        let loan=match original.as_deref_mut() { Some(loan)=>{let binding=loan.original_work().binding_identity()?;if !binding.matches_effect(effect){return Err(refusal("literal inverse cancellation loan changed Work"));}Some((loan.ledger_identity(),loan.retirement_recipient_identity(),binding))},None=>None };
        if self.cancel_route.is_none() && self.cancellation_owner().is_none() {
            if recover || original.is_some() { return Err(refusal("literal inverse scalar cancellation changed its route")); }
            let (demand,work)=self.cancellation_demand(body)?;
            if work==0 { return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))); }
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
            if !effect.performed(work)? { return Err(refusal("literal inverse scalar cancellation exceeded Work")); }
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            let result=self.cancel_scalar().map(|()|RetainedCloneStep::Progress(progress)).map_err(|error|OriginalRetirementFailure::from(error.with_retained_progress(progress)));
            return Ok(reply.complete(result));
        }
        let route=if let Some(route)=self.cancel_route {
            if !recover || route.invocation!=invocation_identity || route.phase!=self.phase || route.body!=body || route.grant!=effect.grant() || route.binding!=OriginalWorkBindingIdentity::from_effect(effect) || route.loan!=loan { return Err(refusal("literal inverse cancellation recovery changed its action")); }
            route
        } else {
            if recover { return Err(refusal("literal inverse cancellation has no pending action")); }
            if self.cancellation_requires_original_birth() { return Err(refusal("literal inverse cancellation requires original birth")); }
            if self.cancellation_requires_original_control()!=loan.is_some() { return Err(refusal("literal inverse cancellation has the wrong original loan")); }
            let (owner,begin)=self.cancellation_owner().ok_or_else(||refusal("literal inverse cancellation owner absent"))?;
            let (demand,work)=self.cancellation_demand(body)?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
            let prefix=2*size_of::<Option<CancellationRoute>>();let mut child=demand;child.copy_bytes-=prefix;child.depth-=1;
            if !effect.performed(1)? { return Err(refusal("literal inverse cancellation route exceeded Work")); }
            CancellationRoute { invocation:invocation_identity,phase:self.phase,owner,begin,body,grant:effect.grant(),binding:OriginalWorkBindingIdentity::from_effect(effect),loan,child,demand,child_work:work-1,work,prefix }
        };
        let state=&mut *self.state;
        let mut scope=reply.scope_mapped(&mut state.cancel_route,route,move |result| {
            let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:route.child.copy_bytes,maximum_capacity_bytes:route.child.capacity_bytes,maximum_release_bytes:route.child.release_bytes,maximum_depth:route.child.depth};
            let child=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
            let violation=match &result{Ok(_)=>admit_retained_clone_progress(grant,child,"literal inverse cancellation child").err(),Err(_)=>None};
            let mut progress=child.checked_add(RetainedCloneProgress{copied_bytes:route.prefix,..Default::default()}).map_err(|_|OriginalRetirementFailure::from(refusal("literal inverse cancellation receipt overflow")))?;progress.copied_items=progress.copied_items.max(1);
            if let Some(error)=violation{return Err(OriginalRetirementFailure::from(error).with_retained_progress(progress));}
            result.map(|_|RetainedCloneStep::Progress(progress)).map_err(|error|error.with_retained_progress(progress))
        })?;
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:route.child.copy_bytes,maximum_capacity_bytes:route.child.capacity_bytes,maximum_release_bytes:route.child.release_bytes,maximum_depth:route.child.depth};
        let remaining=effect.remaining_work_units()?;let mut child=effect.reborrow(grant,route.child_work.min(remaining))?;let token=scope.borrow()?;
        match route.owner {
            1 if route.begin=>{drop(if recover{state.identifier.recover_begin_close_into(&mut child,token)}else{state.identifier.begin_close_into(&mut child,token)}?);},
            1=>{drop(match original.as_deref_mut(){Some(loan)=>if recover{state.identifier.recover_close_original_into(loan,body,&mut child,token)}else{state.identifier.close_original_into(loan,body,&mut child,token)},None=>if recover{state.identifier.recover_close_into(body,&mut child,token)}else{state.identifier.close_into(body,&mut child,token)}}?);},
            2=>match &mut state.held{Puzzle2dLiteralIdInverseHeld::PayloadClose(owner)=>{drop(match original.as_deref_mut(){Some(loan)=>if recover{owner.recover_step_original_into(loan,body,&mut child,token)}else{owner.step_original_into(loan,body,&mut child,token)},None=>if recover{owner.recover_step_into(body,&mut child,token)}else{owner.step_into(body,&mut child,token)}}?);},_=>return Err(refusal("literal inverse payload close changed"))},
            3=>match &mut state.held{Puzzle2dLiteralIdInverseHeld::InverseClose(owner)=>{drop(match original.as_deref_mut(){Some(loan)=>if recover{owner.recover_step_original_into(loan,body,&mut child,token)}else{owner.step_original_into(loan,body,&mut child,token)},None=>if recover{owner.recover_step_into(body,&mut child,token)}else{owner.step_into(body,&mut child,token)}}?);},_=>return Err(refusal("literal inverse list close changed"))},
            4=>{drop(match original.as_deref_mut(){Some(loan)=>if recover{RetainedCloneBinding::recover_close_original_into(&mut state.mutation,loan,body,&mut child,token)}else{RetainedCloneBinding::close_original_into(&mut state.mutation,loan,body,&mut child,token)},None=>if recover{RetainedCloneBinding::recover_close_into(&mut state.mutation,body,&mut child,token)}else{RetainedCloneBinding::close_into(&mut state.mutation,body,&mut child,token)}}?);},
            _=>return Err(refusal("literal inverse cancellation owner changed")),
        }
        Ok(scope.forwarded())
    }

    fn cancel_scalar(&mut self)->Result<(),ValueError> {
        if let Some(id)=self.identifier_output.take() { self.held=Puzzle2dLiteralIdInverseHeld::Payload(M::inverse_payload(id)); return Ok(()); }
        match std::mem::replace(&mut self.held,Puzzle2dLiteralIdInverseHeld::Empty) {
            Puzzle2dLiteralIdInverseHeld::Payload(payload)=>match ControlledRetirement::new(payload){Ok(owner)=>{self.held=Puzzle2dLiteralIdInverseHeld::PayloadClose(owner);Ok(())},Err((error,payload))=>{self.held=Puzzle2dLiteralIdInverseHeld::Payload(payload);Err(error)}},
            Puzzle2dLiteralIdInverseHeld::PayloadClose(owner) if owner.terminal_is_empty()=>Ok(()),
            Puzzle2dLiteralIdInverseHeld::InverseClose(owner) if owner.terminal_is_empty()=>Ok(()),
            Puzzle2dLiteralIdInverseHeld::Empty if !self.inverse.terminal_is_empty()=>match ControlledRetirement::new(std::mem::take(&mut self.inverse)){Ok(owner)=>{self.held=Puzzle2dLiteralIdInverseHeld::InverseClose(owner);Ok(())},Err((error,inverse))=>{self.inverse=inverse;Err(error)}},
            held=>{self.held=held;Err(refusal("literal inverse scalar cancellation owner changed"))},
        }
    }
}

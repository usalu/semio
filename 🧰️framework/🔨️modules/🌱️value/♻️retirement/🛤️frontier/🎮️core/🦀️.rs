//! 🎮️ One non-generic frontier machine retires every typed owner, so it compiles once instead of once per owner type.

use crate::{RetirementCursor,RetirementStep,ValueError,ValueRefusalKind,list::PagedList,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use std::mem::ManuallyDrop;

/// 🚫️ Names an invariant refusal raised by the frontier or its typed owner.
pub fn refusal(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

/// 🧷️ Type-erased view of the original owner so the frontier machine is compiled once instead of once per owner type.
pub trait OriginalSlot{
    fn present(&self)->bool;
    fn ready(&self)->bool;
    fn supported(&self)->bool;
    fn birth_demand(&self)->Result<crate::RetirementDemand,ValueError>;
    fn cold_bytes(&self)->Option<usize>;
    fn cold_drop(&mut self)->Option<usize>;
    fn admit(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn RetirementCursor>,RetainedCloneProgress)>>;
}

pub type Reserve<'a>=&'a mut dyn FnMut(&mut PagedList<Box<dyn RetirementCursor>,{usize::MAX}>,&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<crate::list::PagedListReservationOutcome,crate::list::PagedListReservationFailure>;
pub type Invoke<'a>=&'a mut dyn FnMut(&mut dyn RetirementCursor,&mut crate::RetainedAllocationEffect<'_>,&mut Option<Result<RetirementStep,crate::OriginalRetirementFailure>>,&mut Option<RetainedCloneGrant>,&mut Option<(crate::OriginalWorkActionBoundary,u64)>)->RetirementStep;


/// 🚨️ Identical consecutive denials tolerated before the cursor faults.
const DENIAL_REPEAT_LIMIT:u16=256;
/// 🎮️ The non-generic retirement frontier machine every typed controlled owner embeds.
pub struct ControlledCore {
    pub cursors: ManuallyDrop<PagedList<Box<dyn RetirementCursor>, {usize::MAX}>>,
    pending_cursor:ManuallyDrop<Option<Box<dyn RetirementCursor>>>,
    pub step_progress: RetainedCloneProgress,
    pub last_work:u128,
    pub child_reply:ManuallyDrop<Option<Result<RetirementStep,crate::OriginalRetirementFailure>>>,
    pub close_invocation:Option<semio_framework_value_control_contract::OriginalEffectInvocationIdentity>,
    pub close_body:Option<usize>,
    close_original:Option<(crate::NativeAllocationIdentity,Option<u64>)>,
    pub child_work:Option<(crate::OriginalWorkActionBoundary,u64)>,
    close_selected:Option<(crate::RetirementDemand,u64)>,
    pending_child_grant:Option<RetainedCloneGrant>,
    last_denial:Option<((RetainedCloneGrant,usize,u64,Option<crate::RetirementDemand>),u16)>,
}

impl ControlledCore {
    pub fn new()->Self{Self{cursors:ManuallyDrop::new(PagedList::with_page_items(8)),pending_cursor:ManuallyDrop::new(None),step_progress:RetainedCloneProgress::default(),last_work:0,child_reply:ManuallyDrop::new(None),close_invocation:None,close_body:None,close_original:None,child_work:None,close_selected:None,pending_child_grant:None,last_denial:None}}
    pub fn terminal_is_empty(&self,owner:&dyn OriginalSlot)->bool{!owner.present()&&self.pending_cursor.is_none()&&self.cursors.terminal_is_empty()}
    pub fn original_is_untouched(&self,owner:&dyn OriginalSlot)->bool{owner.present()&&self.pending_cursor.is_none()&&self.cursors.terminal_is_empty()}
    pub fn can_surrender_original(&self)->bool{self.pending_cursor.is_none()&&self.cursors.terminal_is_empty()}
    pub unsafe fn release(&mut self){unsafe{ManuallyDrop::drop(&mut self.pending_cursor);ManuallyDrop::drop(&mut self.cursors);ManuallyDrop::drop(&mut self.child_reply)}}
    pub unsafe fn abandon_release(&mut self){unsafe{ManuallyDrop::drop(&mut self.pending_cursor);ManuallyDrop::drop(&mut self.cursors)}}
    pub fn close_controlled(&mut self,owner:&mut dyn OriginalSlot,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->crate::OriginalRetirementPoll{if !self.requires_original_control(owner){return crate::RetainedWorkPoll::Complete(crate::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"controlled frontier has no selected original child").into()),work:0})}self.step_with(owner,body,effect,&mut |cursor,effect,_reply,_selected,_work|cursor.close_step_controlled(body,effect,control))}
    pub fn close_original_loan(&mut self,owner:&mut dyn OriginalSlot,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{if !self.requires_original_control(owner){return crate::RetainedWorkPoll::Complete(crate::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"controlled frontier has no selected original child").into()),work:0})}self.step_with(owner,body,effect,&mut |cursor,effect,_reply,_selected,_work|cursor.close_original_step(original,body,effect))}
    fn cursor_reserve_demand(&self)->Result<crate::RetirementDemand,ValueError>{Ok(crate::RetirementDemand{copy_bytes:self.cursors.next_reserve_copy_byte_demand().map_err(ValueError::from)?,capacity_bytes:self.cursors.next_allocation_bytes().map_err(ValueError::from)?,depth:self.cursors.next_reserve_depth_demand().map_err(ValueError::from)?,..Default::default()})}

    /// 🔂️ Visits only the original active child once and preserves one actual body hint.
    pub fn next_demand(&self,owner:&dyn OriginalSlot,body:usize)->Result<crate::RetirementDemand,ValueError>{
        use crate::RetirementDemand;
        if self.pending_child_grant.is_some(){return self.close_selected.map(|selected|selected.0).ok_or_else(||ValueError::invariant("controlled recovery lost its original quote"))}
        if !owner.ready(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original owner requires recovery before retirement"))}
        if owner.present()&&!owner.supported(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"typed owner has no controlled retirement authority"))}
        if self.terminal_is_empty(owner){return Ok(Default::default());}
        if self.original_is_untouched(owner){if let Some(release_bytes)=owner.cold_bytes(){return Ok(RetirementDemand{release_bytes,depth:1,..Default::default()})}}
        if self.pending_cursor.is_some(){return Ok(if self.cursors.has_reserved_slot(){RetirementDemand{copy_bytes:2*size_of::<Option<Box<dyn RetirementCursor>>>()+size_of::<usize>(),depth:1,..Default::default()}}else{self.cursor_reserve_demand()?})}
        if owner.present(){if !self.cursors.has_reserved_slot(){return Ok(self.cursor_reserve_demand()?)}return owner.birth_demand();}
        if self.cursors.is_empty(){return Ok(RetirementDemand{copy_bytes:self.cursors.next_release_copy_byte_demand().map_err(ValueError::from)?,release_bytes:self.cursors.next_release_allocation_bytes().map_err(ValueError::from)?,depth:self.cursors.next_release_depth_demand().map_err(ValueError::from)?,..Default::default()});}
        let cursor=self.cursors.get(self.cursors.len()-1).unwrap();
        if cursor.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:2*size_of::<usize>()+size_of::<Box<dyn RetirementCursor>>(),release_bytes:cursor.terminal_release_bytes().ok_or_else(||refusal("retirement owner has no controlled terminal release authority"))?,depth:1,..Default::default()});}
        let mut d=cursor.next_demand(body)?;d.depth=d.depth.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"retirement frontier depth overflow"))?;
        if !self.cursors.has_reserved_slot(){return Ok(self.cursor_reserve_demand()?);}Ok(d)
    }

    /// ⛽️ Quotes the selected native retirement operation or its original child.
    pub fn next_computational_work(&self,owner:&dyn OriginalSlot,body:usize)->Result<u64,ValueError>{
        if self.pending_child_grant.is_none(){if !owner.ready(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original owner requires recovery before retirement"))}if owner.present()&&!owner.supported(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"typed owner has no controlled retirement authority"))}}
        self.selected_work(owner,body)
    }

    /// ⛽️ The work of the operation a demand already quoted, so a step asks for its demand once.
    fn selected_work(&self,owner:&dyn OriginalSlot,body:usize)->Result<u64,ValueError>{
        if self.pending_child_grant.is_some(){return self.close_selected.map(|selected|selected.1).ok_or_else(||ValueError::invariant("controlled recovery lost its Work quote"))}if self.terminal_is_empty(owner){return Ok(0)}
        if self.pending_cursor.is_some()||owner.present()||self.cursors.is_empty()||!self.cursors.has_reserved_slot(){return Ok(1)}
        let cursor=self.cursors.get(self.cursors.len()-1).ok_or_else(||ValueError::invariant("retirement cursor absent"))?;
        if cursor.terminal_is_empty(){Ok(1)}else{cursor.next_computational_work(body)}
    }

    pub fn step(&mut self,owner:&mut dyn OriginalSlot,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.step_with(owner,body,effect,&mut |cursor,effect,reply,_selected,_work|{let before=effect.performed_boundary();match borrowed_child_step(cursor,body,effect,reply,None,false){Ok(Some(step))=>step,Ok(None)=>RetirementStep::Pending(effect.performed_since(before).expect("same controlled receipt")),Err(error)=>RetirementStep::Failure(error.into(),effect.performed_since(before).expect("same controlled receipt"))}})}
    pub fn requires_original_control(&self,owner:&dyn OriginalSlot)->bool{if self.close_invocation.is_some(){return self.close_original.is_some()}!owner.present()&&self.cursors.has_reserved_slot()&&self.cursors.get(self.cursors.len().saturating_sub(1)).is_some_and(|cursor|!cursor.terminal_is_empty()&&cursor.requires_original_control())}
    fn step_with(&mut self,owner:&mut dyn OriginalSlot,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,invoke:Invoke<'_>)->crate::OriginalRetirementPoll{
        self.step_progress=Default::default();self.last_work=0;
        let probe=(effect.grant(),body,effect.maximum_work_units());
        let mut work_denied=false;
        let result=(||{
          if !owner.ready(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original owner requires recovery before retirement").into())}
          if owner.present()&&!owner.supported(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"typed owner has no controlled retirement authority").into())}
          let demand=self.next_demand(owner,body)?;
          let need=self.selected_work(owner,body)?;
          if need>effect.maximum_work_units(){
              work_denied=true;
              return Ok(Some(RetainedCloneStep::Progress(Default::default())));
          }
          self.step_original(owner,body,effect,invoke,demand,need)
        })();
        let result=self.refuse_repeated_denial(owner,probe,result,work_denied);
        self.finish_step_result(result)
    }

    /// 🚨️ The same denied grant against an unchanged quote [`DENIAL_REPEAT_LIMIT`] times in a row is a livelock, so it faults; grant [`ControlledRetirement::next_demand`].
    fn refuse_repeated_denial(&mut self,owner:&dyn OriginalSlot,probe:(RetainedCloneGrant,usize,u64),result:Result<Option<RetainedCloneStep>,crate::OriginalRetirementFailure>,work_denied:bool)->Result<Option<RetainedCloneStep>,crate::OriginalRetirementFailure>{
        if !(matches!(&result,Ok(Some(RetainedCloneStep::Progress(p))) if *p==Default::default())&&self.last_work==0&&!self.terminal_is_empty(owner)){self.last_denial=None;return result}
        let key=(probe.0,probe.1,probe.2,self.next_demand(owner,probe.1).ok());
        let count=self.last_denial.filter(|(last,_)|*last==key).map_or(1,|(_,count)|count+1);
        if count>=DENIAL_REPEAT_LIMIT{
            self.last_denial=None;
            let scope=if work_denied{
                "retirement-work-demand"
            }else{
                match key.3{
                    Some(demand) if !crate::retained_clone::retained_clone_grant_admits(probe.0,demand)=>"retirement-physical-demand",
                    Some(_)=>"retirement-child-no-progress",
                    None=>"retirement-demand-unavailable",
                }
            };
            return Err(refusal("same insufficient grant repeated; grant next_demand").with_scope(scope).into());
        }
        self.last_denial=Some((key,count));result
    }



    pub fn step_reply<'reply>(&mut self,owner:&mut dyn OriginalSlot,mut original:Option<&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{
        if let Some(original)=original.as_deref_mut(){if !original.original_work().binding_identity()?.matches_effect(effect){return Err(ValueError::invariant("controlled original loan changed its actual Work action"))}}
        let body=if recover{self.close_body.ok_or_else(||ValueError::invariant("controlled close recovery lost its selected body"))?}else{body};
        let selected=if recover{None}else{Some((self.next_demand(owner,body)?,self.next_computational_work(owner,body)?))};
        let original_binding=original.as_ref().map(|loan|(loan.ledger_identity(),loan.retirement_recipient_identity()));
        let invocation=effect.invocation().ok_or_else(||ValueError::invariant("controlled close requires its original producer invocation"))?.identity();
        if recover{if self.close_invocation!=Some(invocation)||self.close_original!=original_binding{return Err(ValueError::invariant("controlled close recovery changed its original invocation"))}}else{if self.close_invocation.is_some(){return Err(ValueError::invariant("controlled close already retains an invocation"))}self.close_invocation=Some(invocation);self.close_body=Some(body);self.close_original=original_binding;self.close_selected=selected}
        let boundary=effect.performed_boundary();
        let turn=if let Some(grant)=self.pending_child_grant{
            let index=self.cursors.len().checked_sub(1).ok_or_else(||ValueError::invariant("recovering controlled child lost its resident cursor"))?;
            let (start,maximum)=self.child_work.ok_or_else(||ValueError::invariant("controlled child lost its selected Work boundary"))?;let spent=effect.performed_since_action(start)?;let remaining=u128::from(maximum).checked_sub(spent).ok_or_else(||ValueError::invariant("controlled child exceeded its selected Work"))?;let remaining=u64::try_from(remaining).map_err(|_|ValueError::invariant("controlled child Work does not fit"))?;let quote=self.close_selected.ok_or_else(||ValueError::invariant("controlled recovery lost its original quote"))?.0;if !crate::retained_clone::retained_clone_grant_admits(effect.grant(),quote)||remaining>effect.remaining_work_units()?{self.last_work=0;return Ok(reply.pending())}let mut child=effect.reborrow(grant.restricted_by(effect.grant()),remaining)?;
            let step=borrowed_child_step(self.cursors.get_mut(index).expect("same resident controlled child").as_mut(),body,&mut child,&mut self.child_reply,original.as_deref_mut(),true)?;
            match step{None=>crate::RetainedWorkPoll::Pending{work:effect.performed_since(boundary)?},Some(step)=>{self.pending_child_grant=None;self.child_work=None;let result=self.process_child_step(index,step,effect.grant(),grant,grant.maximum_capacity_bytes);self.finish_step_result(result)}}
        }else{
            let mut protocol_failure=None;
            let turn=self.step_with(owner,body,effect,&mut |cursor,effect,slot,selected,selected_work|{
                *selected=Some(effect.grant());*selected_work=Some((effect.action_boundary(),effect.maximum_work_units()));let boundary=effect.performed_boundary();
                match borrowed_child_step(cursor,body,effect,slot,original.as_deref_mut(),false){Ok(Some(step))=>{*selected=None;*selected_work=None;step},Ok(None)=>RetirementStep::Pending(effect.performed_since(boundary).expect("same child receipt boundary")),Err(error)=>{protocol_failure=Some(error);RetirementStep::Pending(effect.performed_since(boundary).expect("same child receipt boundary"))}}
            });
            if let Some(error)=protocol_failure{return Err(error)}turn
        };
        let work=effect.performed_since(boundary)?;self.last_work=work;
        match turn{crate::RetainedWorkPoll::Pending{..}=>Ok(reply.pending()),crate::RetainedWorkPoll::Complete(turn)=>{self.close_invocation=None;self.close_body=None;self.close_original=None;self.close_selected=None;Ok(reply.complete(turn.result))}}
    }

    /// 🎰️ Reserves one frontier cursor slot through the caller's reservation strategy, recording the physical receipt of the turn.
    fn reserve_cursor_slot(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneStep>,ValueError>{self.reserve_cursor_slot_with(effect,&mut PagedList::reserve_one)}

    /// 🎰️ Reserves one frontier cursor slot through an explicit reservation strategy without instantiating the stepping machine per owner type.
    pub fn reserve_cursor_slot_with(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reserve:Reserve<'_>)->Result<Option<RetainedCloneStep>,ValueError>{
        self.last_work=0;self.step_progress=Default::default();let before=effect.performed_work();let turn=reserve(&mut self.cursors,effect);self.last_work=effect.performed_work().checked_sub(before).ok_or_else(||ValueError::invariant("original frontier work moved backwards"))?;match turn.result{
              Ok(crate::list::PagedListReservationOutcome::Denied)=>{if turn.work!=self.last_work{return Err(ValueError::invariant("frontier denial work differs from its original receipt"))}Ok(Some(RetainedCloneStep::Progress(Default::default())))},
              Ok(crate::list::PagedListReservationOutcome::Ready(step))=>{if turn.work!=self.last_work{return Err(ValueError::invariant("frontier work differs from its original receipt"))}self.step_progress=RetainedCloneProgress{copied_items:usize::from(step.progressed),copied_bytes:step.placed_bytes,retained_capacity_bytes:step.allocated_bytes,..Default::default()};if u128::from(step.work)!=self.last_work{return Err(ValueError::invariant("frontier reservation work differs from its original receipt").with_retained_progress(self.step_progress))}Ok(Some(RetainedCloneStep::Progress(self.step_progress)))},
              Err(crate::list::PagedListReservationFailure::Allocation{error,copied_bytes})=>{self.step_progress=RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0||copied_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()};Err(ValueError::from(error.refusal()).with_retained_progress(self.step_progress))},
              Err(crate::list::PagedListReservationFailure::Work(error))=>Err(error),
        }
    }

    fn step_original(&mut self,owner:&mut dyn OriginalSlot,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,invoke:Invoke<'_>,demand:crate::RetirementDemand,need:u64)->Result<Option<RetainedCloneStep>,crate::OriginalRetirementFailure>{
        let grant=effect.grant();
        let empty = RetainedCloneProgress::default();
        if self.terminal_is_empty(owner) { return Ok(Some(RetainedCloneStep::Complete(empty))); }
        if grant.maximum_items == 0 { return Ok(Some(RetainedCloneStep::Progress(empty))); }
        if !crate::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(Some(RetainedCloneStep::Progress(empty)))}
        if self.original_is_untouched(owner){if owner.cold_bytes().is_some(){self.last_work=match crate::record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>{self.last_work=work;return Err(error.into())}};let Some(released_bytes)=owner.cold_drop()else{return Err(refusal("cold original lost its quote before its release").into())};return Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes,..empty})))}}
        if self.pending_cursor.is_some(){if !self.cursors.has_reserved_slot(){return self.reserve_cursor_slot(effect).map_err(Into::into)}if grant.maximum_copy_bytes<demand.copy_bytes{return Ok(Some(RetainedCloneStep::Progress(empty)))}self.last_work=match crate::record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>{self.last_work=work;return Err(error.into())}};let cursor=self.pending_cursor.take().expect("resident completed cursor");self.cursors.push_reserved(cursor).map_err(|_|refusal("retirement pending cursor lost its reserved publication slot"))?;return Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))}
        if !owner.present() && self.cursors.is_empty() {
            let before=effect.performed_work();let turn=self.cursors.release_empty_page(effect);self.last_work=effect.performed_work().checked_sub(before).ok_or_else(||ValueError::invariant("original frontier release work moved backwards"))?;let reported=turn.work;let step=match turn.result{Ok(crate::list::PagedListReleaseOutcome::Denied)=>{if reported!=self.last_work{return Err(ValueError::invariant("frontier release denial work differs from its original receipt").into())}return Ok(Some(RetainedCloneStep::Progress(Default::default())))},Ok(crate::list::PagedListReleaseOutcome::Ready(step))=>{if reported!=self.last_work{return Err(ValueError::invariant("frontier release work differs from its original receipt").into())}step},Err(crate::list::PagedListReleaseFailure::Work(error))=>return Err(error.into()),Err(crate::list::PagedListReleaseFailure::Release(error))=>return Err(ValueError::from(error).into())};if u128::from(step.work)!=self.last_work{return Err(ValueError::invariant("frontier release work differs from its original receipt").into())}return Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:usize::from(step.progressed),copied_bytes:step.placed_bytes,retained_capacity_bytes:0,released_bytes:step.released_allocation_bytes})));
        }
        if !owner.present() && self.cursors.get(self.cursors.len() - 1).is_some_and(|cursor| cursor.terminal_is_empty()) {
            let bytes = self.cursors.get(self.cursors.len() - 1).and_then(|cursor| cursor.terminal_release_bytes()).ok_or_else(|| refusal("retirement terminal scaffold has no controlled release authority"))?;
            if bytes > grant.maximum_release_bytes||demand.copy_bytes>grant.maximum_copy_bytes { return Ok(Some(RetainedCloneStep::Progress(empty))); }
            self.last_work=match crate::record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>{self.last_work=work;return Err(error.into())}};
            drop(self.cursors.pop());
            return Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: 0, released_bytes: bytes })));
        }
        if !self.cursors.has_reserved_slot() {
            let demand = self.cursors.next_allocation_bytes().map_err(ValueError::from)?;
            if demand > grant.maximum_capacity_bytes { return Ok(Some(RetainedCloneStep::Progress(empty))); }
            return self.reserve_cursor_slot(effect).map_err(Into::into);
        }
        if owner.present(){let turn=owner.admit(effect);self.last_work=turn.work;return match turn.result{Ok(Some((cursor,progress)))=>{*self.pending_cursor=Some(cursor);Ok(Some(RetainedCloneStep::Progress(progress)))},Ok(None)=>Ok(Some(RetainedCloneStep::Progress(empty))),Err(error)=>Err(error.into())}}
        let index = self.cursors.len() - 1;
        let minimum_work_bytes = demand.copy_bytes;
        let work = minimum_work_bytes != 0;
        let body_bytes = grant.maximum_copy_bytes;
        let birth = demand.capacity_bytes;
        if work && body_bytes < minimum_work_bytes && (birth==0 || !self.cursors.get(index).unwrap().allows_admitted_narrow_work()) { return Ok(Some(RetainedCloneStep::Progress(empty))); }
        if birth > grant.maximum_capacity_bytes { return Ok(Some(RetainedCloneStep::Progress(empty))); }
        let resuming=self.pending_child_grant.is_some();
        let cursor_grant = RetainedCloneGrant { maximum_capacity_bytes: birth, maximum_depth: grant.maximum_depth - 1, ..grant };
        let cursor=self.cursors.get_mut(index).ok_or_else(||ValueError::invariant("get_mut target absent"))?;let maximum_work=if resuming{cursor.next_computational_work(body)?}else{need};
let mut child=effect.reborrow(cursor_grant,maximum_work)?;let step=invoke(cursor.as_mut(),&mut child,&mut self.child_reply,&mut self.pending_child_grant,&mut self.child_work);
        self.process_child_step(index,step,grant,cursor_grant,birth)
    }
    fn process_child_step(&mut self,index:usize,step:RetirementStep,grant:RetainedCloneGrant,cursor_grant:RetainedCloneGrant,birth:usize)->Result<Option<RetainedCloneStep>,crate::OriginalRetirementFailure>{
        self.last_work=step.work();
        let (processed, bytes, progressed) = match step {
            RetirementStep::Pending(_) => return Ok(None),
            RetirementStep::Progress(progress,_) => {
                self.step_progress = progress;
                if !progress.fits(cursor_grant) || (progress.copied_items!=0 && progress.retained_capacity_bytes!=birth && progress.retained_capacity_bytes!=0) { return Err(refusal("typed retirement receipt exceeded or changed its declared full grant").into()); }
                return Ok(Some(RetainedCloneStep::Progress(progress)));
            }
            RetirementStep::Child(child) => { self.cursors.push_reserved(child).map_err(|_| refusal("retirement child lost its admitted frontier slot"))?; (0, 0, true) }
            RetirementStep::ChildProgress(child,progress,_)=>{self.step_progress=progress;self.cursors.push_reserved(child).map_err(|_|refusal("original child lost its admitted frontier slot"))?;if !progress.fits(cursor_grant)||progress.copied_items!=1||progress.retained_capacity_bytes!=birth{return Err(refusal("original child receipt differs from its admitted physical transfer").into());}return Ok(Some(RetainedCloneStep::Progress(progress)));}
            RetirementStep::Advanced => (0, 0, true),
            RetirementStep::Failure(error,_) => return Err(error),
            RetirementStep::Bytes(bytes) if bytes <= grant.maximum_release_bytes => (0, bytes, true),
            RetirementStep::Bytes(_) => return Err(refusal("retirement body exceeded its admitted release grant").into()),
            RetirementStep::ProcessedBytes(bytes) if bytes <= grant.maximum_copy_bytes => (bytes, 0, true),
            RetirementStep::ProcessedBytes(_) => return Err(refusal("retirement body exceeded its admitted work grant").into()),
            RetirementStep::Complete(_) if self.cursors.get(index).ok_or_else(||ValueError::invariant("get target absent"))?.terminal_is_empty() => (0, 0, true),
            RetirementStep::Complete(_) => return Err(refusal("retirement body has no terminal-empty witness").into()),
            RetirementStep::BudgetExhausted => (0, 0, false),
        };
        Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(progressed), copied_bytes: processed, retained_capacity_bytes: if progressed { birth } else { 0 }, released_bytes: bytes })))
    }
    /// 👶️ Selects only the live frontier cursor that already owns the original birth.
    pub fn requires_original_birth(&self,owner:&dyn OriginalSlot)->bool{self.close_invocation.is_none()&&!owner.present()&&self.pending_cursor.is_none()&&self.cursors.has_reserved_slot()&&self.cursors.len().checked_sub(1).and_then(|index|self.cursors.get(index)).is_some_and(|cursor|!cursor.terminal_is_empty()&&cursor.requires_original_birth())}
    /// 🧵️ Drives the selected birth directly through the original loan before any ordinary effect.
    pub fn step_original_birth(&mut self,owner:&mut dyn OriginalSlot,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{
      self.step_progress=Default::default();self.last_work=0;let result=(||{if !self.requires_original_birth(owner){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"controlled frontier has no selected original birth").into())}if grant.maximum_items==0{return if original.failure_storage_birth().terminal_is_empty(){Ok(Some(RetainedCloneStep::Progress(Default::default())))}else{Ok(None)}}let demand=self.next_demand(owner,grant.maximum_copy_bytes)?;if grant.maximum_depth<demand.depth{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"controlled birth exceeds its admitted depth").into())}if grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_copy_bytes<demand.copy_bytes{return if original.failure_storage_birth().terminal_is_empty(){Ok(Some(RetainedCloneStep::Progress(Default::default())))}else{Ok(None)}}let index=self.cursors.len()-1;let child_grant=RetainedCloneGrant{maximum_items:1,maximum_capacity_bytes:demand.capacity_bytes,maximum_depth:grant.maximum_depth-1,..grant};let step=self.cursors.get_mut(index).ok_or_else(||ValueError::invariant("original birth cursor absent"))?.close_original_birth_step(original,child_grant);self.process_child_step(index,step,grant,child_grant,demand.capacity_bytes)})();self.finish_step_result(result)
    }
    fn finish_step_result(&mut self,result:Result<Option<RetainedCloneStep>,crate::OriginalRetirementFailure>)->crate::OriginalRetirementPoll{match result{Ok(None)=>crate::RetainedWorkPoll::Pending{work:self.last_work},Ok(Some(step))=>{self.step_progress=step.progress();crate::RetainedWorkPoll::Complete(crate::RetainedWorkOutcome{result:Ok(step),work:self.last_work})},Err(error)=>{if error.retained_progress()!=Default::default(){self.step_progress=error.retained_progress()}crate::RetainedWorkPoll::Complete(crate::RetainedWorkOutcome{result:Err(error.with_retained_progress(self.step_progress)),work:self.last_work})}}}

}

/// 📬️ Drives one borrowed child close and returns its recorded step, or `None` while its original action is pending.
pub fn borrowed_child_step(cursor:&mut dyn RetirementCursor,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,slot:&mut Option<Result<RetirementStep,crate::OriginalRetirementFailure>>,original:Option<&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>>,recover:bool)->Result<Option<RetirementStep>,ValueError>{
 let start=effect.performed_boundary();
 if slot.is_none(){
  let token=semio_framework_value_control_contract::OriginalEffectReply::borrow(slot)?;
  let maximum=effect.remaining_work_units()?;let complete=match original{Some(original)=>original.with_work_limit(maximum,|original|if recover{cursor.recover_close_original_into(original,body,effect,token)}else{cursor.close_original_into(original,body,effect,token)})?,None=>if recover{cursor.recover_close_into(body,effect,token)}else{cursor.close_into(body,effect,token)}}?;drop(complete);
 }
 let work=effect.performed_since(start)?;
 Ok(slot.take().map(|result|match result{Ok(step)=>step,Err(error)=>RetirementStep::Failure(error,work)}))
}

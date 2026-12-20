//! 🔗️ A shared typed root clones into a deep, uniquely owned copy: the typed record clones through its own cursor, moves into one funded `Arc` backing and is published into a fresh root with empty caches.
use super::*;
use crate::retirement::allocation_return::{publish_uninitialized_arc_from,release_uninitialized_arc_from,shared_arc_publication_demand,shared_arc_publication_work_demand,shared_uninitialized_demand,shared_uninitialized_work_demand,try_uninitialized_arc_into,uninitialized_arc_release_demand};
use std::mem::MaybeUninit;
use std::sync::Arc;

/// 🌱️ A root that shares one typed record through an `Arc` and caches forms derived from it.
pub trait SharedTypedRoot:RetainedClone{
    type Typed:RetainedClone;
    /// 👁️ The shared typed record.
    fn typed(&self)->&Self::Typed;
    /// ✏️ The typed record in place, only while its `Arc` is unique.
    fn typed_mut(&mut self)->Option<&mut Self::Typed>;
    /// 🌱️ Wraps an already funded typed `Arc` with empty caches.
    fn from_shared_typed(typed:Arc<Self::Typed>)->Self;
    /// 🧹️ Drops every cache derived from the typed record after it changed in place.
    fn forget_derived(&mut self);
}

/// 🔗️ Deep clone cursor of a shared typed root: child clone, staged record, empty backing, publication, resident root.
pub struct SharedRootCursor<W:SharedTypedRoot>{
    child:ManuallyDrop<RetainedFieldCursor<W::Typed>>,
    child_value:ManuallyDrop<Option<W::Typed>>,
    storage:ManuallyDrop<Option<Arc<MaybeUninit<W::Typed>>>>,
    route:Option<(semio_framework_value_control_contract::OriginalEffectInvocationIdentity,u8)>,
    selected:Option<(RetirementDemand,u64)>,
    child_reply:ManuallyDrop<Option<Result<RetainedCloneStep,ValueError>>>,
    output:ManuallyDrop<Option<W>>,
    source:ManuallyDrop<Option<RetainedCloneBinding>>,
    spent:bool,
    closing:bool,
    close:ManuallyDrop<RetainedCloneClose>,
}

impl<W:SharedTypedRoot> Default for SharedRootCursor<W>{
    fn default()->Self{Self{child:ManuallyDrop::new(RetainedFieldCursor::default()),child_value:ManuallyDrop::new(None),storage:ManuallyDrop::new(None),route:None,selected:None,child_reply:ManuallyDrop::new(None),output:ManuallyDrop::new(None),source:ManuallyDrop::new(None),spent:false,closing:false,close:ManuallyDrop::new(RetainedCloneClose::default())}}
}

impl<W:SharedTypedRoot> SharedRootCursor<W>{
    fn allocation_demand()->Result<RetirementDemand,ValueError>{shared_uninitialized_demand::<W::Typed>()}
    fn extra_publication_bytes()->usize{size_of::<Option<Arc<W::Typed>>>()+size_of::<W>()+size_of::<Option<W>>()}
    fn publication_demand()->Result<RetirementDemand,ValueError>{let mut demand=shared_arc_publication_demand::<W::Typed>()?;demand.copy_bytes=demand.copy_bytes.checked_add(Self::extra_publication_bytes()).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"shared root publication extent overflow"))?;Ok(demand)}
    fn publication_work()->u64{shared_arc_publication_work_demand()+1}
    fn publish(storage:&mut Option<Arc<MaybeUninit<W::Typed>>>,input:&mut Option<W::Typed>,output:&mut Option<W>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if storage.is_none()||input.is_none()||output.is_some(){return Err(ValueError::invariant("shared root publication requires its backing, record and empty output"))}
        let demand=Self::publication_demand()?;
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<Self::publication_work(){return Ok(RetainedCloneStep::Progress(Default::default()))}
        let mut typed=None;
        let step=publish_uninitialized_arc_from(storage,input,&mut typed,effect).result?;
        let Some(typed)=typed else{return Ok(step)};
        *output=Some(W::from_shared_typed(typed));
        if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"shared root publication exceeded its original work"))}
        let mut progress=step.progress();progress.copied_bytes+=Self::extra_publication_bytes();
        Ok(RetainedCloneStep::Complete(progress))
    }
    fn storage_release_work()->u64{1}
    fn key(&self,effect:&RetainedAllocationEffect<'_>,code:u8)->Result<(semio_framework_value_control_contract::OriginalEffectInvocationIdentity,u8),ValueError>{let key=(effect.invocation().ok_or_else(||ValueError::invariant("shared root child requires its original invocation"))?.identity(),code);if self.route.is_some_and(|original|original!=key){return Err(ValueError::invariant("shared root child invocation changed"))}Ok(key)}
    fn staged(&self)->bool{self.child_value.is_some()&&self.child.terminal_is_empty()}
    fn advance_reply<'r>(&mut self,source:RetainedCloneRef<'_,W>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,recover:bool,pre:Option<RetainedCloneSelection>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{
        let code=if let Some((_,code))=self.route{code}else{
            if recover{return Err(ValueError::invariant("shared root advance recovery has no original action"))}
            let(demand,work)=match pre{Some(pre)=>(pre.demand(),pre.work()),None=>(self.advance_demands(source,body,maximum)?,self.advance_work_demand(source,body,maximum)?)};
            if work==0&&!self.output_ready()||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
            if self.output_ready(){return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
            if self.source.is_none(){let turn=source.bind(&mut self.source,effect);return Ok(reply.complete(turn.result.map(|p|RetainedCloneStep::Progress(p.unwrap_or_default())).map_err(Into::into)))}
            if self.staged(){
                if self.storage.is_none(){let turn=try_uninitialized_arc_into(&mut self.storage,effect);return Ok(reply.complete(turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)))}
                return Ok(reply.complete(Self::publish(&mut self.storage,&mut self.child_value,&mut self.output,effect).map_err(Into::into)))
            }
            self.selected=Some((demand,work));if self.child_value.is_some(){if self.child.close_started(){3}else{2}}else if self.child.output_ready(){1}else{0}
        };
        let key=self.key(effect,code)?;
        if code==1{
            self.route=Some(key);
            if self.child_reply.is_none(){let child=OriginalEffectReply::borrow(&mut self.child_reply)?;if recover{self.child.recover_take(&mut self.child_value,effect,child)?;}else{self.child.take(&mut self.child_value,effect,child)?;}}
            let Some(result)=self.child_reply.take()else{return Ok(reply.pending())};let mut scope=reply.progress().scope(&mut self.route,key)?;scope.borrow()?.complete(result.map_err(Into::into));return Ok(scope.forwarded())
        }
        let mut scope=reply.progress().scope(&mut self.route,key)?;let child=scope.borrow()?;
        match code{
            0=>{let projected=source.project(1,|root|root.typed());if recover{self.child.recover_advance_into(projected,body,maximum,effect,child)?;}else{let selected=self.selected.ok_or_else(||ValueError::invariant("shared root selected quote missing"))?;self.child.advance_selected_into(projected,body,maximum,RetainedCloneSelection::new(selected.0,selected.1),effect,child)?;}},
            2=>{if recover{self.child.recover_begin_close_into(effect,child)?;}else{self.child.begin_close_into(effect,child)?;}},
            3=>{if recover{self.child.recover_close_into(body,effect,child)?;}else{self.child.close_into(body,effect,child)?;}},
            _=>return Err(ValueError::invariant("shared root advance route invalid"))
        }
        Ok(scope.forwarded())
    }
    fn close_reply<'r>(&mut self,original:Option<&mut crate::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{
        if !self.closing{return Err(ValueError::invariant("shared root close has not started"))}
        let code=if let Some((_,code))=self.route{code}else{
            if recover{return Err(ValueError::invariant("shared root close recovery has no original action"))}
            let demand=self.close_demands(body)?;let work=self.close_work_demand(body)?;
            if effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
            if !self.child.terminal_is_empty(){self.selected=Some((demand,work));if self.child.close_started(){11}else{10}}
            else if self.storage.is_some(){let turn=release_uninitialized_arc_from(&mut self.storage,effect);return Ok(reply.complete(turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)))}
            else if !self.close.is_empty(){self.selected=Some((demand,work));12}
            else if self.child_value.is_some(){let turn=self.close.begin_granted(&mut self.child_value,effect);return Ok(reply.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)))}
            else if self.output.is_some(){let turn=self.close.begin_granted(&mut self.output,effect);return Ok(reply.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)))}
            else{self.selected=Some((demand,work));13}
        };
        let key=self.key(effect,code)?;let reply=if code==13{reply}else{reply.progress()};let mut scope=reply.scope(&mut self.route,key)?;let child=scope.borrow()?;
        match(code,original){
            (10,_)=>{if recover{self.child.recover_begin_close_into(effect,child)?;}else{self.child.begin_close_into(effect,child)?;}},
            (11,Some(original))=>{if recover{self.child.recover_close_original_into(original,body,effect,child)?;}else{self.child.close_original_into(original,body,effect,child)?;}},
            (11,None)=>{if recover{self.child.recover_close_into(body,effect,child)?;}else{self.child.close_into(body,effect,child)?;}},
            (12,Some(original))=>{if recover{self.close.recover_step_original_into(original,body,effect,child)?;}else{self.close.step_original_into(original,body,effect,child)?;}},
            (12,None)=>{if recover{self.close.recover_step_into(body,effect,child)?;}else{self.close.step_into(body,effect,child)?;}},
            (13,Some(original))=>{if recover{RetainedCloneBinding::recover_close_original_into(&mut self.source,original,body,effect,child)?;}else{RetainedCloneBinding::close_original_into(&mut self.source,original,body,effect,child)?;}},
            (13,None)=>{if recover{RetainedCloneBinding::recover_close_into(&mut self.source,body,effect,child)?;}else{RetainedCloneBinding::close_into(&mut self.source,body,effect,child)?;}},
            _=>return Err(ValueError::invariant("shared root close route invalid"))
        }
        Ok(scope.forwarded())
    }
}

impl<W:SharedTypedRoot> RetainedCloneCursor<W> for SharedRootCursor<W>{
    fn native_terminal_release(&self)->Option<RetainedCursorRelease<Self>>{let terminal=|cursor:&Self|cursor.terminal_is_empty()&&cursor.child.native_terminal_release().is_some_and(|release|release.validates(&*cursor.child));terminal(self).then(||unsafe{RetainedCursorRelease::native(terminal)})}
    fn output_ready(&self)->bool{!self.closing&&!self.spent&&self.output.is_some()}
    fn advance_demands(&self,source:RetainedCloneRef<'_,W>,body:usize,maximum:u64)->Result<RetirementDemand,ValueError>{Ok(self.advance_selection(source,body,maximum)?.demand())}
    fn advance_work_demand(&self,source:RetainedCloneRef<'_,W>,body:usize,maximum:u64)->Result<u64,ValueError>{Ok(self.advance_selection(source,body,maximum)?.work())}
    fn captured_advance_selection(&self,source:RetainedCloneRef<'_,W>,body:usize,maximum:u64)->Result<RetainedCloneSelection,ValueError>{self.advance_selection(source,body,maximum)}
    fn advance_selection(&self,source:RetainedCloneRef<'_,W>,body:usize,maximum:u64)->Result<RetainedCloneSelection,ValueError>{
        if self.route.is_some(){let selected=self.selected.ok_or_else(||ValueError::invariant("shared root selected quote missing"))?;return Ok(RetainedCloneSelection::new(selected.0,selected.1))}
        let binding=source.binding_demand(&self.source)?;if self.closing||self.spent{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"shared root original clone is closing or spent"))}
        if self.output.is_some()||maximum==0{return Ok(RetainedCloneSelection::new(Default::default(),0))}
        if self.source.is_none(){let work=source.binding_work_demand(&self.source)?;return Ok(RetainedCloneSelection::new(if work==0{Default::default()}else{binding.unwrap_or_default()},work))}
        let quote=|demand:RetirementDemand,work:u64|{let work=if work<=maximum{work}else{0};Ok(RetainedCloneSelection::new(if work==0{Default::default()}else{demand},work))};
        if self.child_value.is_some(){
            if !self.child.close_started(){return quote(child_close_start_demand(&*self.child)?,child_close_start_work(&*self.child)?)}
            if self.child.terminal_is_empty(){return if self.storage.is_some(){quote(Self::publication_demand()?,Self::publication_work())}else{quote(Self::allocation_demand()?,shared_uninitialized_work_demand())}}
            let mut demand=clone_cursor_close_demand::<W::Typed>(&*self.child,body)?;demand.depth=demand.depth.max(1);return quote(demand,self.child.close_work_demand(body)?)
        }
        if self.child.output_ready(){return quote(self.child.take_demand()?,self.child.take_work_demand()?)}
        let child=self.child.advance_selection(source.project(1,|root|root.typed()),body,maximum)?;Ok(RetainedCloneSelection::new(if child.work()==0{Default::default()}else{child.demand()},child.work()))
    }
    fn advance_into<'r>(&mut self,source:RetainedCloneRef<'_,W>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.advance_reply(source,body,maximum,effect,reply,false,None)}
    fn advance_captured_into<'r>(&mut self,source:RetainedCapturedSource<'_,W,Self>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{let(source,selection)=source.into_selected(self,effect,OriginalEffectCallbackMode::Receive)?;self.advance_reply(source,body,maximum,effect,reply,false,Some(selection))}
    fn recover_advance_captured_into<'r>(&mut self,source:RetainedCapturedSource<'_,W,Self>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{let(source,selection)=source.into_selected(self,effect,OriginalEffectCallbackMode::Recover)?;self.advance_reply(source,body,maximum,effect,reply,true,Some(selection))}
    fn recover_advance_into<'r>(&mut self,source:RetainedCloneRef<'_,W>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.advance_reply(source,body,maximum,effect,reply,true,None)}
    fn begin_close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{if self.route.is_some(){return Err(ValueError::invariant("shared root original action remains pending"))}let turn=crate::retained_clone::start_retained_close(&mut self.closing,effect);Ok(reply.complete(turn.result.map(RetainedCloneStep::Progress).map_err(Into::into)))}
    fn recover_begin_close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.begin_close_into(effect,reply)}
    fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_reply(None,body,effect,reply,false)}
    fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_reply(None,body,effect,reply,true)}
    fn close_original_into<'r>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_reply(Some(original),body,effect,reply,false)}
    fn recover_close_original_into<'r>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_reply(Some(original),body,effect,reply,true)}
    fn requires_original_birth(&self)->bool{if self.route.is_some(){return false}if !self.child.terminal_is_empty(){return self.child.requires_original_birth()}if self.storage.is_some(){return false}if !self.close.is_empty(){return self.close.requires_original_birth()}self.child_value.is_none()&&self.output.is_none()&&RetainedCloneBinding::requires_original_birth(&self.source)}
    fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if self.route.is_some(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("shared root original action must settle before birth").into()),work:0})}if !self.child.terminal_is_empty(){return self.child.close_original_birth_step(original,grant)}if !self.close.is_empty(){return self.close.step_original_birth(original,grant)}RetainedCloneBinding::close_original_birth_step(&mut self.source,original,grant)}
    fn requires_original_control(&self)->bool{if let Some((_,code))=self.route{return match code{11=>self.child.requires_original_control(),12=>self.close.requires_original_control(),13=>RetainedCloneBinding::requires_original_control(&self.source),_=>false}}if !self.child.terminal_is_empty(){return self.child.requires_original_control()}if self.storage.is_some(){return false}if !self.close.is_empty(){return self.close.requires_original_control()}self.child_value.is_none()&&self.output.is_none()&&RetainedCloneBinding::requires_original_control(&self.source)}
    fn take_work_demand(&self)->Result<u64,ValueError>{Ok(u64::from(self.output_ready()))}
    fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if self.route.is_some(){return self.selected.map(|s|s.1).ok_or_else(||ValueError::invariant("shared root selected close work missing"))}if !self.closing{return Ok(0)}if !self.child.terminal_is_empty(){return if self.child.close_started(){self.child.close_work_demand(body)}else{child_close_start_work(&*self.child)}}if self.storage.is_some(){return Ok(Self::storage_release_work())}if !self.close.is_empty(){return self.close.next_owner_work::<W::Typed>(false,&None,body)}if self.child_value.is_some(){return self.close.next_owner_work::<W::Typed>(true,&None,body)}self.close.next_owner_work::<W>(self.output.is_some(),&self.source,body)}
    fn take_demand(&self)->Result<RetirementDemand,ValueError>{crate::retained_clone::retained_clone_cursor_take_demand::<W,bool>()}
    fn take<'reply>(&mut self,output:&mut Option<W>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::OriginalEffectReply<'reply,RetainedCloneStep,ValueError>)->Result<crate::retained_clone::OriginalEffectReplyComplete<'reply,RetainedCloneStep,ValueError>,ValueError>{crate::retained_clone::take_retained_clone_cursor_output!(self.output_ready(),self.output,output,self.spent,true,effect,reply,W,bool)}
    fn close_started(&self)->bool{self.closing}
    fn begin_close_work_demand(&self)->Result<u64,ValueError>{Ok(u64::from(!self.closing))}
    fn begin_close_demand(&self)->Result<crate::RetirementDemand,crate::ValueError>{let flags=usize::from(!self.closing);Ok(crate::RetirementDemand{copy_bytes:flags*size_of::<bool>(),depth:usize::from(flags!=0),..Default::default()})}
    fn begin_close_paid(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<crate::RetainedCloneProgress,crate::ValueError>{crate::retained_clone::start_retained_close(&mut self.closing,effect)}
    fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if self.route.is_some(){return self.selected.map(|s|s.0).ok_or_else(||ValueError::invariant("shared root selected close demand missing"))}if !self.closing{return Ok(Default::default())}
        if !self.child.terminal_is_empty(){if !self.child.close_started(){return child_close_start_demand(&*self.child)}let mut d=self.child.close_demands(body)?;d.depth=d.depth.max(1);return Ok(d)}
        if self.storage.is_some(){return Ok(uninitialized_arc_release_demand(&self.storage))}if !self.close.is_empty(){return self.close.next_owner_demands::<W::Typed>(false,&None,body)}
        if self.child_value.is_some(){return self.close.next_owner_demands::<W::Typed>(true,&None,body)}
        self.close.next_owner_demands::<W>(self.output.is_some(),&self.source,body)
    }
    fn next_close_depth_demand(&self)->Result<usize,ValueError>{if !self.closing{return Ok(0)}if !self.child.terminal_is_empty(){return self.child.next_close_depth_demand()}if self.storage.is_some(){return Ok(1)}self.close.next_owner_depth_with_binding(self.child_value.is_some()||self.output.is_some(),&self.source)}
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{if !self.closing{return Ok(0)}if !self.child.terminal_is_empty(){return self.child.next_close_copy_byte_demand()}if self.storage.is_some(){return Ok(uninitialized_arc_release_demand(&self.storage).copy_bytes)}self.close.next_copy_with_binding(&self.source)}
    fn next_close_capacity_byte_demand(&self,maximum_release_bytes:usize)->Result<usize,ValueError>{if !self.closing{return Ok(0)}if !self.child.terminal_is_empty(){return self.child.next_close_capacity_byte_demand(maximum_release_bytes)}if self.storage.is_some(){return Ok(0)}if !self.close.is_empty(){return self.close.next_capacity_byte_demand(maximum_release_bytes)}if self.child_value.is_some(){return self.close.next_owner_capacity_with_binding::<W::Typed>(true,maximum_release_bytes,&self.source)}self.close.next_owner_capacity_with_binding::<W>(self.output.is_some(),maximum_release_bytes,&self.source)}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{if !self.closing{return Ok(0)}if !self.child.terminal_is_empty(){return self.child.next_close_release_byte_demand()}if self.storage.is_some(){return Ok(uninitialized_arc_release_demand(&self.storage).release_bytes)}self.close.next_release_with_binding(&self.source)}
    fn terminal_is_empty(&self)->bool{self.closing&&self.route.is_none()&&self.storage.is_none()&&self.child_reply.is_none()&&self.child.terminal_is_empty()&&self.child_value.is_none()&&self.output.is_none()&&self.close.is_empty()&&self.source.is_none()}
}

impl<W:SharedTypedRoot> Drop for SharedRootCursor<W>{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(empty||std::thread::panicking(),"shared root cursor requires paid closure");if empty{unsafe{ManuallyDrop::drop(&mut self.child);ManuallyDrop::drop(&mut self.child_value);ManuallyDrop::drop(&mut self.storage);ManuallyDrop::drop(&mut self.output);ManuallyDrop::drop(&mut self.source);ManuallyDrop::drop(&mut self.close);ManuallyDrop::drop(&mut self.child_reply);}}}}

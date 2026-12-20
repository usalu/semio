//! 👁️ One resident producer drives the captured candidate through original Source reads and returns it unchanged.
type Failure=semio_framework_value::OriginalRetirementFailure;
use semio_framework_value::{RetirementDemand,ValueError,retirement::RetireOwned,retained_clone::{OriginalEffectAction,OriginalEffectAuthority,OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep}};
use semio_framework_value_snapshot_projection::snapshot_projection::post::{OriginalPostRead,PagedOneItemPost,PagedOneItemPostMode,PagedOneItemPostRead};
use std::{marker::PhantomData,mem::ManuallyDrop};
use semio_framework_value::native_decoding::{NativeDecodeControl,NativeReceivingEffect,NativeReceivingEffectOutcome,NativeReceivingEffectState};use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
/// 🎯️ Selects the exact owner action behind one granted post turn.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum PostOp{Capture,Prepare(PagedOneItemPostMode),Drive(PagedOneItemPostMode),Return}
/// 🧭️ Names the caller stage; the custody picks Drive or Prepare from its actual frontier.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum PostWant{Capture,Edit(PagedOneItemPostMode),Close}
type Key=(OriginalEffectInvocationIdentity,PostOp,usize);
#[derive(Default)]
struct PostDrive{inner:Option<OriginalEffectAction<RetainedCloneStep,ValueError>>,reply:Option<Result<RetainedCloneStep,ValueError>>,selected:Option<Key>}
struct PostCall<'a,P:RetireOwned+Sync+'static>{read:&'a mut OriginalPostRead<P>,post:&'a mut Option<P>,drive:&'a mut PostDrive,turn:OriginalSourceTurnIdentity,op:PostOp,body:usize}
struct PostProducer<P>{turn:Option<OriginalSourceTurnIdentity>,marker:PhantomData<fn()->P>}
fn fault(reason:&'static str)->ValueError{ValueError::invariant(reason)}
fn forward<'r>(resident:&mut Option<Result<RetainedCloneStep,ValueError>>,reply:OriginalEffectReply<'r,RetainedCloneStep,Failure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,Failure>,ValueError>{match resident.take(){Some(result)=>Ok(reply.complete(result.map_err(Failure::from_primary))),None=>Ok(reply.pending())}}
fn dispatch<'r,P:RetireOwned+Sync+'static>(c:&mut PostCall<'_,P>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,Failure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,Failure>,ValueError>{
 let invocation=effect.invocation().ok_or_else(||fault("post custody invocation absent"))?;
 let mode=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive};
 if invocation.mode()!=mode{return Err(fault("post custody invocation changed"))}
 let key=(invocation.identity(),c.op,c.body);
 let PostDrive{inner,reply:answer,selected}=&mut *c.drive;
 if recover{if *selected!=Some(key){return Err(fault("post custody recovery changed"))}}else if selected.is_some(){return Err(fault("post custody action occupied"))}
 let mut scope=reply.progress().scope(selected,key)?;
 match c.op{
  PostOp::Capture|PostOp::Return=>{
   if recover{return Err(fault("post custody transfer cannot recover without a reply"))}
   let mut result=None;let child=OriginalEffectReply::borrow(&mut result)?;
   let done=if c.op==PostOp::Capture{c.read.capture_into(c.post,effect,child)?}else{c.read.return_into(c.post,effect,child)?};drop(done);
   let done=forward(&mut result,scope.borrow()?)?;drop(done)
  },
  PostOp::Prepare(mode)=>{
   let done=if recover{c.read.recover_prepare_into(mode,c.body,effect,scope.borrow()?)?}else{c.read.prepare_into(mode,c.body,effect,scope.borrow()?)?};drop(done)
  },
  PostOp::Drive(_)=>{
   let frame=c.read.projection_frame(effect)?;let mut context=frame.context()?;
   let ready=frame.authority()?.drive(&mut context,effect,inner)?;
   if ready{
    if !inner.as_mut().ok_or_else(||fault("post custody nested action absent"))?.transfer_reply(answer)?{return Ok(scope.forwarded())}
    frame.authority()?.finish(inner)?;
    let done=forward(answer,scope.borrow()?)?;drop(done)
   }
  },
 }
 Ok(scope.forwarded())
}
impl<P:RetireOwned+Sync+'static> OriginalEffectProducer for PostProducer<P>{
 type Output=RetainedCloneStep;type Failure=Failure;type Context<'a,'b>=PostCall<'a,P> where 'b:'a;
 fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{if self.turn.is_some_and(|turn|c.turn.issuer()!=turn.issuer()){return Err(fault("post custody changed its original Source"))}Ok(())}
 fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(c.turn)}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.turn.get_or_insert(c.turn);dispatch(c,e,r,false)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{dispatch(c,e,r,true)}
}
/// 🧳️ Retains the post owner, its resident producer and the selected action until the candidate returns.
pub struct PostCustody<P:RetireOwned+Sync+'static>{read:OriginalPostRead<P>,authority:Option<OriginalEffectAuthority<PostProducer<P>>>,frame:NativeReceivingEffect<Failure>,outcome:ManuallyDrop<Option<NativeReceivingEffectOutcome<Failure>>>,failure_close:semio_framework_value::retained_clone::RetainedCloneClose,drive:PostDrive,pending:Option<(PostOp,RetirementDemand,u64,usize)>,settled_reported:bool,last_work:u128}
impl<P:RetireOwned+Sync+'static> Default for PostCustody<P>{fn default()->Self{Self{read:OriginalPostRead::default(),authority:None,frame:NativeReceivingEffect::default(),outcome:ManuallyDrop::new(None),failure_close:Default::default(),drive:PostDrive::default(),pending:None,settled_reported:false,last_work:0}}}
impl<P:RetireOwned+Sync+'static> PostCustody<P>{
 #[cfg(any(test,feature="test-support"))]
 pub fn projection_drive_required(&self,mode:PagedOneItemPostMode)->Result<bool,ValueError>{self.read.projection_drive_required(mode)}
 pub fn captured(&self)->bool{!self.read.terminal_is_empty()}
 pub fn capture_quote()->(RetirementDemand,u64){(OriginalPostRead::<P>::capture_demand(),1)}
 pub fn capture_due(&self)->Result<RetirementDemand,ValueError>{if self.frame.transfer_ready()&&self.settled_reported{return self.transfer_demand()}Ok(self.pending.map_or(Self::capture_quote().0,|(_,demand,_,_)|demand))}
 pub fn read(&self,mode:PagedOneItemPostMode)->Result<PagedOneItemPostRead<'_,P>,ValueError>{self.read.read(mode)}
 pub fn access(&mut self,mode:PagedOneItemPostMode)->Result<PagedOneItemPost<'_,P>,ValueError>{self.read.access(mode)}
 pub fn terminal_is_empty(&self)->bool{self.read.terminal_is_empty()&&self.authority.is_none()&&!self.frame.has_pending_recovery()&&self.outcome.is_none()&&self.failure_close.is_empty()&&self.pending.is_none()&&self.drive.inner.is_none()&&self.drive.reply.is_none()&&self.drive.selected.is_none()}
 pub fn due(&self,mode:PagedOneItemPostMode,body:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{
  if self.idle_authority_pending(){return Ok(Some((self.idle_authority_demand(),1)))}
  if self.frame.transfer_ready()&&self.settled_reported{return Ok(Some((self.transfer_demand()?,self.transfer_work())))}
  if let Some((_,demand,work,_))=self.pending{return Ok(Some((demand,work)))}
  match self.read.demand(mode,body)?{Some(demand)=>Ok(Some((demand,self.read.work_demand(mode,body)?))),None=>Ok(None)}
 }
 pub fn closing_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
  if self.idle_authority_pending(){return Ok((self.idle_authority_demand(),1))}
  if self.frame.transfer_ready()&&self.settled_reported{return Ok((self.transfer_demand()?,self.transfer_work()))}
  if let Some((_,demand,work,_))=self.pending{return Ok((demand,work))}
  match self.read.demand(PagedOneItemPostMode::Mutable,body)?{Some(demand)=>Ok((demand,self.read.work_demand(PagedOneItemPostMode::Mutable,body)?)),None=>Ok((self.read.return_demand(),1))}
 }
 fn select(&self,want:PostWant,body:usize)->Result<PostOp,ValueError>{
  let prepare=|mode|Ok::<_,ValueError>(if self.read.projection_drive_required(mode)?{PostOp::Drive(mode)}else{PostOp::Prepare(mode)});
  match want{PostWant::Capture=>Ok(PostOp::Capture),PostWant::Edit(mode)=>prepare(mode),PostWant::Close=>if self.read.demand(PagedOneItemPostMode::Mutable,body)?.is_some(){prepare(PagedOneItemPostMode::Mutable)}else{Ok(PostOp::Return)}}
 }
 fn quote(&self,op:PostOp,body:usize)->Result<(RetirementDemand,u64),ValueError>{
  match op{
   PostOp::Capture=>Ok(Self::capture_quote()),
   PostOp::Prepare(mode)|PostOp::Drive(mode)=>Ok((self.read.demand(mode,body)?.ok_or_else(||fault("post custody has no pending read frontier"))?,self.read.work_demand(mode,body)?)),
   PostOp::Return=>Ok((self.read.return_demand(),1)),
  }
 }
 /// 📏️ Quotes the paid result transfer and success-slot movement.
 pub fn transfer_demand(&self)->Result<RetirementDemand,ValueError>{let mut demand=self.frame.transfer_demand()?;if self.frame.resident_success_step().is_some(){demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<NativeReceivingEffectOutcome<Failure>>>()).ok_or_else(||fault("post outcome transfer extent overflow"))?;}Ok(demand)}
 pub fn transfer_work(&self)->u64{1+u64::from(self.frame.resident_success_step().is_some())}
 #[cfg(any(test,feature="test-support"))]
 pub fn transfer_ready(&self)->bool{self.frame.transfer_ready()}
 fn transfer(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let demand=self.transfer_demand()?;let success=self.frame.resident_success_step().is_some();if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<self.transfer_work(){return Ok(Default::default())}
  let mut reply=None;drop(self.frame.transfer_into(&mut self.outcome,effect,OriginalEffectReply::<RetainedCloneStep,ValueError>::borrow(&mut reply)?)?);
  let step=reply.ok_or_else(||fault("post outcome transfer omitted reply"))??;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(step.progress())}
  if success{if self.outcome.as_ref().is_none_or(|outcome|outcome.result.is_err()){return Err(fault("post success outcome changed"))}if !effect.performed(1)?{return Err(fault("post outcome transfer exceeded Work"))}self.outcome.take();self.pending=None;self.settled_reported=false;}
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }
 fn after_transfer(&mut self,progress:RetainedCloneProgress)->Result<Option<RetainedCloneProgress>,Failure>{if self.outcome.as_ref().is_some_and(|outcome|outcome.result.is_err()){self.pending=None;self.settled_reported=false;return Err(Failure::from_primary(fault("post native receiving failed").with_retained_progress(progress)))}Ok(Some(progress))}
 fn settled(&mut self,state:NativeReceivingEffectState)->Result<(Option<RetainedCloneProgress>,u128),Failure>{match state{NativeReceivingEffectState::Pending{work}=>Ok((None,work)),NativeReceivingEffectState::Ready{work}=>{let progress=if self.settled_reported{None}else{self.settled_reported=true;Some(self.frame.settled_progress().ok_or_else(||fault("post receipt progress absent"))?)};Ok((progress,work))}}}
 /// ⏯️ Retains the exact native Work action until the selected post action settles.
 pub fn run_native(&mut self,want:PostWant,body:usize,post:&mut Option<P>,grant:semio_framework_value::RetainedCloneGrant,control:&mut NativeDecodeControl<'_>)->Result<(Option<RetainedCloneProgress>,u128),Failure>{
  self.last_work=0;control.checkpoint()?;
  if self.frame.transfer_ready()&&!self.settled_reported{let progress=self.frame.settled_progress().ok_or_else(||fault("post receipt progress absent"))?;self.settled_reported=true;let work=self.frame.claim_child_work();self.last_work=work;return Ok((Some(progress),work))}
  if self.idle_authority_pending(){if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,self.idle_authority_demand()){return Ok((None,0))}let Some((result,work))=control.with_effect_reported(grant,1,|_,effect|self.close_idle_authority(effect))?else{return Ok((None,0))};self.last_work=work;return Ok((Some(result?),work))}
  if self.frame.transfer_ready(){if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,self.transfer_demand()?){return Ok((None,0))}let work_quote=self.transfer_work();let Some((result,work))=control.with_effect_reported(grant,work_quote,|_,effect|self.transfer(effect))?else{return Ok((None,0))};self.last_work=work;return Ok((self.after_transfer(result?)?,work))}
  let (op,demand,work,body)=match self.pending{Some(pending)=>pending,None=>{let op=self.select(want,body)?;let(demand,work)=self.quote(op,body)?;let pending=(op,demand,work,body);self.pending=Some(pending);pending}};
  let authority=self.authority.get_or_insert_with(||OriginalEffectAuthority::new(PostProducer{turn:None,marker:PhantomData}));let read=&mut self.read;let drive=&mut self.drive;
  let state=control.receive_original_effect_retained_with(demand,work,&mut self.frame,authority,|_,effect,authority,slot|{let turn=effect.work_source_turn().ok_or_else(||fault("post custody requires its original Source"))?;authority.drive(&mut PostCall{read,post,drive,turn,op,body},effect,slot)})?;
  self.last_work=match &state{NativeReceivingEffectState::Pending{work}|NativeReceivingEffectState::Ready{work}=>*work};self.settled(state)
 }
 #[cfg(any(test,feature="test-support"))]
 pub fn has_pending_callback(&self)->bool{self.frame.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::EffectStarted&&self.authority.as_ref().is_some_and(OriginalEffectAuthority::has_pending_action)}
 pub fn pending_receiving_recovery(&self)->bool{self.frame.has_pending_recovery()}
 pub fn pending_receiving_demand(&self)->Option<RetirementDemand>{if self.frame.transfer_ready()&&self.settled_reported{self.transfer_demand().ok()}else{self.frame.pending_demand().or_else(||self.pending.map(|(_,demand,_,_)|demand))}}
 pub fn recover_receiving(&mut self,body:usize,post:&mut Option<P>,control:&mut NativeRetirementDecodeControl<'_, '_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,Failure>{
  if self.frame.transfer_ready()&&!self.settled_reported{self.settled_reported=true;return semio_framework_value::RetainedWorkOutcome{result:self.frame.settled_progress().ok_or_else(||fault("post receipt progress absent").into()),work:self.frame.claim_child_work()}}
  if self.idle_authority_pending(){let result=control.with_original_effect(self.idle_authority_demand(),1,|effect|{let result=self.close_idle_authority(effect);(result,effect.performed_work())});return match result{Ok(Some((result,work)))=>semio_framework_value::RetainedWorkOutcome{result:result.map_err(Into::into),work},Ok(None)=>semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work:0},Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}}
  if self.frame.transfer_ready(){let demand=match self.transfer_demand(){Ok(demand)=>demand,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};let work_quote=self.transfer_work();let result=control.with_original_effect(demand,work_quote,|effect|{let result=self.transfer(effect);(result,effect.performed_work())});return match result{Ok(Some((result,work)))=>semio_framework_value::RetainedWorkOutcome{result:result.map_err(Into::into).and_then(|progress|self.after_transfer(progress).map(|p|p.unwrap_or_default())),work},Ok(None)=>semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work:0},Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}}
  let (op,demand,work,body)=match self.pending{Some(pending)=>pending,None=>{let op=match self.select(PostWant::Close,body){Ok(op)=>op,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};let(demand,work)=match self.quote(op,body){Ok(quote)=>quote,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};let pending=(op,demand,work,body);self.pending=Some(pending);pending}};
  let authority=self.authority.get_or_insert_with(||OriginalEffectAuthority::new(PostProducer{turn:None,marker:PhantomData}));let read=&mut self.read;let drive=&mut self.drive;
  let state=control.receive_original_effect_retained_with(demand,work,&mut self.frame,authority,|_,effect,authority,slot|{let turn=effect.work_source_turn().ok_or_else(||fault("post recovery requires its original Source"))?;authority.drive(&mut PostCall{read,post,drive,turn,op,body},effect,slot)});
  match state{Ok(state)=>match self.settled(state){Ok((progress,work))=>semio_framework_value::RetainedWorkOutcome{result:Ok(progress.unwrap_or_default()),work},Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}},Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}
 }
 pub fn last_work(&self)->u128{self.last_work}
 pub fn idle_authority_pending(&self)->bool{self.read.terminal_is_empty()&&self.authority.as_ref().is_some_and(|authority|!authority.has_pending_action())&&!self.frame.has_pending_recovery()&&self.pending.is_none()&&!self.failure_pending()}
 pub fn idle_authority_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<OriginalEffectAuthority<PostProducer<P>>>>(),depth:1,..Default::default()}}
 pub fn close_idle_authority(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{let demand=self.idle_authority_demand();if !self.idle_authority_pending()||!semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(Default::default())}let authority=self.authority.take().ok_or_else(||fault("post custody producer absent"))?;authority.into_producer().map_err(|_|fault("post custody producer retains an action"))?;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})}
 pub fn failure_requires_original_birth(&self)->bool{self.failure_close.requires_original_birth()}
 pub fn failure_original_birth(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:semio_framework_value::RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll{self.failure_close.step_original_birth(original,grant)}
 pub fn failure_delegates(&self)->bool{!self.failure_close.is_empty()}
 pub fn failure_pending(&self)->bool{self.outcome.is_some()||!self.failure_close.is_empty()}
 pub fn failure_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.failure_close.next_owner_demands::<NativeReceivingEffectOutcome<Failure>>(self.outcome.is_some(),&None,body)}
 pub fn failure_work(&self,body:usize)->Result<u64,ValueError>{self.failure_close.next_owner_work::<NativeReceivingEffectOutcome<Failure>>(self.outcome.is_some(),&None,body)}
 pub fn close_failure_original(&mut self,effect:&mut RetainedAllocationEffect<'_>,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>)->Result<RetainedCloneProgress,semio_framework_value::RetirementPollExit>{if !self.failure_close.is_empty(){return semio_framework_value::RetirementPollExit::resume(self.failure_close.step_original(original,effect.grant().maximum_copy_bytes,effect)).map(|step|step.progress())}Ok(self.failure_close.begin_granted(&mut self.outcome,effect).result?.map_or(Default::default(),|step|step.progress()))}
 pub fn close_failure(&mut self,effect:&mut RetainedAllocationEffect<'_>,control:&mut dyn semio_framework_value::OriginalRetirementControl)->Result<RetainedCloneProgress,semio_framework_value::RetirementPollExit>{if !self.failure_close.is_empty(){return semio_framework_value::RetirementPollExit::resume(self.failure_close.select(effect.grant().maximum_copy_bytes)?.step_controlled(effect,control)).map(|step|step.progress())}Ok(self.failure_close.begin_granted(&mut self.outcome,effect).result?.map_or(Default::default(),|step|step.progress()))}
}
impl<P:RetireOwned+Sync+'static> Drop for PostCustody<P>{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"post custody retains original owners");if self.outcome.is_none(){unsafe{ManuallyDrop::drop(&mut self.outcome)}}}}
#[cfg(test)]
mod layout_audit{
 use super::*;use std::mem::size_of;
 #[test]
 fn post_custody_layout_sizes(){
  type Primary=semio_framework_value::OriginalReceivingPrimary;
  let sizes=[("PostCustody",size_of::<PostCustody<u64>>()),("OriginalPostRead",size_of::<OriginalPostRead<u64>>()),("authority",size_of::<Option<OriginalEffectAuthority<PostProducer<u64>>>>()),("frame",size_of::<NativeReceivingEffect<Failure>>()),("frame<ValueError>",size_of::<NativeReceivingEffect<ValueError>>()),("outcome",size_of::<NativeReceivingEffectOutcome<Failure>>()),("close",size_of::<semio_framework_value::retained_clone::RetainedCloneClose>()),("PostDrive",size_of::<PostDrive>()),("Primary",size_of::<Primary>()),("ValueError",size_of::<ValueError>()),("OriginalRetirementFailure",size_of::<Failure>()),("NativeDecodeAllocationOutcome",size_of::<semio_framework_value::native_decoding::NativeDecodeAllocationOutcome>()),("NativeDecodeAllocationProgress",size_of::<semio_framework_value::native_decoding::NativeDecodeAllocationProgress>()),("EffectAction",size_of::<OriginalEffectAction<RetainedCloneStep,Failure>>())];
  eprintln!("layout {sizes:?}");assert!(sizes.iter().all(|(_,size)|*size>0))
 }
}

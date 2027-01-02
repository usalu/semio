//! 🎟️ The same Original Source retains every borrowed-output receiving phase and its consuming decoder ledger.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::*;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity;
#[path = "🪪️staged-origin.rs"]
mod staged_origin;
pub use staged_origin::OriginalJsonStagedSource;
use semio_framework_job_native_decode::{OriginalNativeDecodeSource,OriginalNativeDecodePolicy,OriginalNativeDecodeIssued,OriginalNativeDecodeOutcome,OriginalReceivingRefusal};
use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffect,NativeReceivingEffectFailure,NativeReceivingEffectPhase,NativeReceivingEffectPoll};
pub type OriginalJsonOutputOutcome=OriginalNativeDecodeOutcome<RetainedCloneStep,OriginalJsonOutputFailure>;
pub enum OriginalJsonOutputClose{Producer(Option<OriginalNativeDecodeOutcome<RetainedCloneStep>>),Source(RetainedCloneStep)}
/// 🧳️ Admission creates no parser or allocation before the containing native payload belongs to its actual Source.
pub struct OriginalJsonOutputSource<T:NativeReceive<DslValue>+Sync>{decode:OriginalNativeDecodeSource,receiver:Option<OriginalJsonOutputReceiving<T>>,limits:JsonReadLimits,frame:Option<NativeReceivingEffect<ValueError>>,authority:Option<NativeLocalAuthority<ValueError>>,retirement:Option<RetainedCloneClose>}
fn effect_error(failure:NativeReceivingEffectFailure<ValueError>)->ValueError{let progress=failure.retained_progress();failure.child.or(failure.producer_refusal).or(failure.work_refusal).unwrap_or_else(||refused(failure.receiving)).with_retained_progress(progress)}
fn finished(polled:NativeReceivingEffectPoll<ValueError>,work:&mut u128)->Result<RetainedCloneStep,ValueError>{match polled{NativeReceivingEffectPoll::Pending{work:0}=>Ok(RetainedCloneStep::Progress(Default::default())),NativeReceivingEffectPoll::Pending{work:pending}=>{*work=pending;Err(invalid())},NativeReceivingEffectPoll::Complete(turn)=>{*work=turn.work;turn.result.map_err(effect_error)}}}
fn polled(poll:OriginalRetirementPoll)->RetainedWorkPoll<RetainedCloneStep,ValueError>{match poll{RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::into_value_error),work:turn.work})}}
fn operation<'a>(identity:Option<OriginalSourceTurnIdentity>,run:&'a mut dyn FnMut(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneStep,ValueError>)->NativeLocalOperation<'a,ValueError>{match identity{Some(identity)=>NativeLocalOperation::Sourced(identity,run),None=>NativeLocalOperation::Poll(run)}}
fn merge_close_demands(a:RetirementDemand,b:RetirementDemand)->RetirementDemand{RetirementDemand{copy_bytes:a.copy_bytes.max(b.copy_bytes),capacity_bytes:a.capacity_bytes.max(b.capacity_bytes),release_bytes:a.release_bytes.max(b.release_bytes),depth:a.depth.max(b.depth)}}
fn narrow(work:u128)->u64{u64::try_from(work).unwrap_or(u64::MAX)}
fn issued(poll:RetainedWorkPoll<RetainedCloneStep,OriginalJsonOutputFailure>,grant:RetainedCloneGrant)->OriginalNativeDecodeIssued<RetainedCloneStep,OriginalJsonOutputFailure>{
 let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work:0}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0},RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Err(invalid().into()),work}};
 let progress=turn.result.as_ref().map(|step|step.progress()).unwrap_or_else(OriginalJsonOutputFailure::retained_progress);
 OriginalNativeDecodeIssued{value:turn.result,grant,progress,work:narrow(turn.work)}
}
pub(super) fn issued_close(value:Result<RetainedCloneStep,ValueError>,work:u128,grant:RetainedCloneGrant)->OriginalNativeDecodeIssued<RetainedCloneStep>{
 let progress=value.as_ref().map(|step|step.progress()).unwrap_or_else(ValueError::retained_progress);
 OriginalNativeDecodeIssued{value,grant,progress,work:narrow(work)}
}
pub(super) fn settled(poll:OriginalRetirementPoll)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{match RetirementPollExit::settled(poll){Ok(turn)=>RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::into_value_error),work:turn.work},Err(_)=>RetainedWorkOutcome{result:Err(invalid()),work:0}}}
impl<T:NativeReceive<DslValue>+Sync> OriginalJsonOutputSource<T>{
 pub const fn new(policy:OriginalNativeDecodePolicy,limits:JsonReadLimits)->Self{Self{decode:OriginalNativeDecodeSource::empty(policy),receiver:None,limits,frame:None,authority:None,retirement:None}}
 /// 🪡️ Runs one caller-owned receiving step under this exact decoder recipient and Source.
 pub fn receive_effect_step<U,E>(&mut self,cx:&mut StepContext<'_>,run:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>)->OriginalNativeDecodeIssued<U,E>)->Result<Option<OriginalNativeDecodeOutcome<U,E>>,OriginalTurnFailure>{self.decode.receive_effect_step(cx,run)}
 /// 📐️ Quotes both the original grammar receiver and its caller-owned slot.
 pub fn paid_receiver_demand<V:semio_framework_pack_json::JsonParsedValue>()->Result<(RetirementDemand,u64),ValueError>{
  let mut demand=semio_framework_pack_json::JsonPaidGrammarReceiver::<V>::constructor_demand();
  demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<semio_framework_pack_json::JsonPaidGrammarReceiver<V>>>()).ok_or_else(invalid)?;
  let work=semio_framework_pack_json::JsonPaidGrammarReceiver::<V>::constructor_work()?.checked_add(1).ok_or_else(invalid)?;
  Ok((demand,work))
 }
 /// 🌱️ Admits an immutable source into the caller slot under this source and turn's original effect.
 pub fn paid_receiver_step<V:semio_framework_pack_json::JsonParsedValue,S:semio_framework_pack_json::JsonReadSource+?Sized>(&mut self,input:&S,policy:JsonMemberPolicy,limits:JsonReadLimits,owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::JsonPaidGrammarReceiver<V>>,cx:&mut StepContext<'_>)->Result<Option<OriginalJsonOutputOutcome>,OriginalTurnFailure>{
  self.decode.receive_effect_step(cx,|control,effect|{
   let grant=effect.grant();
   let value=(||{
    let slot=owner.original_slot_mut().ok_or_else(invalid)?;
    if slot.is_some(){return Err(invalid())}
    let(demand,work)=Self::paid_receiver_demand::<V>()?;
    if !effect.funds(demand,work)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
    if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
    let turn=semio_framework_pack_json::JsonPaidGrammarReceiver::admit(input,policy,limits,control,effect);
    match turn.result?{
     Some((receiver,mut progress))=>{progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<Option<semio_framework_pack_json::JsonPaidGrammarReceiver<V>>>()).ok_or_else(invalid)?;*slot=Some(receiver);Ok(RetainedCloneStep::Progress(progress))},
     None=>Ok(RetainedCloneStep::Progress(Default::default())),
    }
   })().map_err(OriginalJsonOutputFailure::from);
   let progress=value.as_ref().map(|step|step.progress()).unwrap_or_else(OriginalJsonOutputFailure::retained_progress);
   OriginalNativeDecodeIssued{value,grant,progress,work:narrow(effect.performed_work())}
  })
 }
 /// 📐️ Quotes session construction and both controlled slot transitions.
 pub fn paid_session_demand<V:semio_framework_pack_json::JsonParsedValue>()->Result<(RetirementDemand,u64),ValueError>{
  let mut demand=semio_framework_pack_json::JsonPaidGrammarSession::<V>::constructor_demand();
  demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<semio_framework_pack_json::JsonPaidGrammarReceiver<V>>>()).and_then(|bytes|bytes.checked_add(size_of::<Option<semio_framework_pack_json::JsonPaidGrammarSession<V>>>())).ok_or_else(invalid)?;
  let work=semio_framework_pack_json::JsonPaidGrammarSession::<V>::constructor_work()?.checked_add(1).ok_or_else(invalid)?;
  Ok((demand,work))
 }
 /// 🧳️ Moves the original receiver to its caller-owned session only when the complete handoff is funded.
 pub fn paid_session_step<V:semio_framework_pack_json::JsonParsedValue>(&mut self,receiver:&mut semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::JsonPaidGrammarReceiver<V>>,owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::JsonPaidGrammarSession<V>>,cx:&mut StepContext<'_>)->Result<Option<OriginalJsonOutputOutcome>,OriginalTurnFailure>{
  self.decode.receive_effect_step(cx,|control,effect|{
   let grant=effect.grant();
   let value=(||{
    let source=receiver.original_slot_mut().ok_or_else(invalid)?;
    let target=owner.original_slot_mut().ok_or_else(invalid)?;
    if source.is_none()||target.is_some(){return Err(invalid())}
    let(demand,work)=Self::paid_session_demand::<V>()?;
    if !effect.funds(demand,work)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
    if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
    let turn=semio_framework_pack_json::JsonPaidGrammarSession::admit(source,control,effect);
    match turn.result?{
     Some((session,mut progress))=>{progress.copied_bytes=demand.copy_bytes;*target=Some(session);Ok(RetainedCloneStep::Progress(progress))},
     None=>Ok(RetainedCloneStep::Progress(Default::default())),
    }
   })().map_err(OriginalJsonOutputFailure::from);
   let progress=value.as_ref().map(|step|step.progress()).unwrap_or_else(OriginalJsonOutputFailure::retained_progress);
   OriginalNativeDecodeIssued{value,grant,progress,work:narrow(effect.performed_work())}
  })
 }
 /// ▶️ Advances the source-bound session through the original turn and retains syntax errors in the session.
 pub fn paid_session_advance<V:semio_framework_pack_json::JsonParsedValue,S:semio_framework_pack_json::JsonReadSource+?Sized>(&mut self,input:&S,owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::JsonPaidGrammarSession<V>>,cx:&mut StepContext<'_>)->Result<Option<OriginalNativeDecodeOutcome<RetainedCloneStep,JsonError>>,OriginalTurnFailure>{
  self.decode.receive_effect_step(cx,|control,effect|{
   let grant=effect.grant();
   let value=match owner.original_slot_mut().and_then(Option::as_mut){
    Some(session)=>session.advance(input,control,effect).result.map(|step|match step{
     semio_framework_pack_json::JsonPaidSessionStep::Progress(progress)|semio_framework_pack_json::JsonPaidSessionStep::Fault(progress)=>RetainedCloneStep::Progress(progress),
     semio_framework_pack_json::JsonPaidSessionStep::Yielded=>RetainedCloneStep::Progress(Default::default()),
     semio_framework_pack_json::JsonPaidSessionStep::Ready=>RetainedCloneStep::Complete(Default::default()),
    }),
    None=>Err(invalid().into()),
   };
   let progress=value.as_ref().map(|step|step.progress()).unwrap_or_else(|error|match error{JsonError::Native(error)=>error.retained_progress(),_=>Default::default()});
   OriginalNativeDecodeIssued{value,grant,progress,work:narrow(effect.performed_work())}
  })
 }
 /// 📤️ Moves a completed paid grammar value into its original controlled output slot.
 pub fn paid_session_output_step<V:semio_framework_pack_json::JsonParsedValue+semio_framework_value::retirement::RetireOwned>(&mut self,session:&mut semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::JsonPaidGrammarSession<V>>,output:&mut semio_framework_value::retirement::controlled::ControlledRetirement<V>,cx:&mut StepContext<'_>)->Result<Option<OriginalJsonOutputOutcome>,OriginalTurnFailure>{
  self.decode.receive_effect_step(cx,|control,effect|{
   let grant=effect.grant();
   let value=(|| -> Result<RetainedCloneStep, ValueError> {
    let source=session.original_slot_mut().and_then(Option::as_mut).ok_or_else(invalid)?;
    let target=output.original_slot_mut().ok_or_else(invalid)?;
    let turn=source.take_output_into(target,control,effect);
    Ok(match turn.result?{Some(progress)=>RetainedCloneStep::Complete(progress),None=>RetainedCloneStep::Progress(Default::default())})
   })().map_err(OriginalJsonOutputFailure::from);
   let progress=value.as_ref().map(|step|step.progress()).unwrap_or_else(OriginalJsonOutputFailure::retained_progress);
   OriginalNativeDecodeIssued{value,grant,progress,work:narrow(effect.performed_work())}
  })
 }
 /// 📐️ Quotes the grammar handoff, controlled value move and issuing Source identity.
 pub fn paid_session_typed_source_demand<V:semio_framework_pack_json::JsonParsedValue+semio_framework_value::retirement::RetireOwned+Sync+Send+'static>(
  session:&semio_framework_pack_json::JsonPaidGrammarSession<V>,
 )->Result<Option<(RetirementDemand,u64)>,ValueError>{
  let Some((mut demand,work))=session.slot_handoff_demand()? else{return Ok(None)};
  demand.copy_bytes=demand.copy_bytes.checked_add(OriginalJsonStagedSource::<V>::handoff_copy_bytes()).ok_or_else(invalid)?;
  Ok(Some((demand,work.checked_add(1).ok_or_else(invalid)?)))
 }

 /// 🧷️ Moves the original session value and the paid Source identity into the same staged owner.
 pub fn paid_session_typed_source_step<V:semio_framework_pack_json::JsonParsedValue+semio_framework_value::retirement::RetireOwned+Sync+Send+'static,S:semio_framework_pack_json::JsonReadSource+?Sized>(
  &mut self,
  input:&S,
  session:&mut semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::JsonPaidGrammarSession<V>>,
  source:&mut OriginalJsonStagedSource<V>,
  cx:&mut StepContext<'_>,
 )->Result<Option<OriginalJsonOutputOutcome>,OriginalTurnFailure>{
  self.decode.receive_effect_step(cx,|control,effect|{
   let grant=effect.grant();
   let value=(||{
    let session=session.original_slot_mut().and_then(Option::as_mut).ok_or_else(invalid)?;
    let target=source.owner.original_slot_mut().ok_or_else(invalid)?;
    if target.is_some()||source.origin.is_some(){return Err(invalid());}
    session.validate_source(input)?;
    let origin = effect.work_source_turn().ok_or_else(invalid)?;
    let(demand,work)=Self::paid_session_typed_source_demand(session)?.ok_or_else(invalid)?;
    if !effect.funds(demand,work)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
    control.checkpoint()?;
    if !effect.performed(1)?{return Err(invalid());}
    let mut value=None;
    let turn=session.take_output_into(&mut value,control,effect);
    match turn.result?{
     Some(mut progress)=>{
      progress.copied_bytes+=OriginalJsonStagedSource::<V>::handoff_copy_bytes();
      *target=Some(semio_framework_value::retained_clone::StagedSourceAdmission::owned(value.expect("paid session output")));
      source.origin = Some(origin);
      Ok(RetainedCloneStep::Complete(progress))
     }
     None=>Ok(RetainedCloneStep::Progress(Default::default())),
    }
   })().map_err(OriginalJsonOutputFailure::from);
   let progress=value.as_ref().map(|step|step.progress()).unwrap_or_else(OriginalJsonOutputFailure::retained_progress);
   OriginalNativeDecodeIssued{value,grant,progress,work:narrow(effect.performed_work())}
  })
 }

 /// 🔐️ Retires an unconsumed staged value only in a turn of its issuing Source.
 pub fn close_staged_source_step<V:semio_framework_value::retirement::RetireOwned+Sync+Send+'static>(
  &mut self,
  source:&mut OriginalJsonStagedSource<V>,
  cx:&mut StepContext<'_>,
 )->Result<Option<OriginalNativeDecodeOutcome<RetainedCloneStep>>,OriginalTurnFailure>{
  if source.terminal_is_empty(){return Ok(None);}
  source.validate_source(cx.original_source_turn_identity())?;
  self.close_owned_step(&mut source.owner, cx)
 }

 pub fn receive_step(&mut self,input:&[u8],cx:&mut StepContext<'_>)->Result<Option<OriginalJsonOutputOutcome>,OriginalTurnFailure>{let receiver=&mut self.receiver;let limits=self.limits;let fuel=cx.fuel_remaining();self.decode.receive_step(cx,|control,grant|{if let Some(receiver)=receiver.as_mut(){return match control.source_witness(){Ok(witness)=>issued(receiver.advance(input,control,witness,grant.maximum_copy_bytes,fuel,grant),grant),Err(error)=>issued(done(Err(error.into()),0),grant)}}if !retained_clone_grant_admits(grant,OriginalJsonOutputReceiving::<T>::constructor_demand()){return issued(done(Ok(RetainedCloneStep::Progress(Default::default())),0),grant)}match OriginalJsonOutputReceiving::admit(input,limits,control,grant){Ok((owner,progress))=>{*receiver=Some(owner);issued(done(Ok(RetainedCloneStep::Progress(progress)),1),grant)},Err(error)=>issued(done(Err(error.into()),0),grant)}})}
 pub fn take_step(&mut self,output:&mut Option<T>,cx:&mut StepContext<'_>)->Result<Option<OriginalJsonOutputOutcome>,OriginalTurnFailure>{let receiver=&mut self.receiver;self.decode.receive_step(cx,|control,grant|{let Some(receiver)=receiver.as_mut()else{return issued(done(Err(invalid().into()),0),grant)};let before=control.actual_work();let ran=control.with_effect(grant,1,|_,effect|receiver.take_into(output,effect));let work=control.actual_work().saturating_sub(before);let turn=match ran{Ok(Some(turn))=>RetainedWorkOutcome{result:turn.result.map_err(Into::into),work},Ok(None)=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work}};issued(RetainedWorkPoll::Complete(turn),grant)})}
 pub fn ready(&self)->bool{self.receiver.as_ref().is_some_and(OriginalJsonOutputReceiving::ready)}
 /// 🔎️ Borrows the terminal receiving failure that a stored outcome ticket names.
 pub fn failure(&self)->Option<&NativeReceivingFailure>{self.receiver.as_ref().and_then(OriginalJsonOutputReceiving::failure)}
 pub fn receiver(&self)->Option<&OriginalJsonOutputReceiving<T>>{self.receiver.as_ref()}
 /// 🎫️ Borrows the receiving refusal that an outcome ticket names from this Source's funded slot.
 pub fn receiving_refusal(&self,ticket:&OriginalReceivingRefusal)->Option<&OriginalTurnFailure>{self.decode.receiving_refusal(ticket)}
 /// 🫳️ Takes the receiving refusal that an outcome ticket names out of this Source's funded slot.
 pub fn take_receiving_refusal(&mut self,ticket:OriginalReceivingRefusal)->OriginalTurnFailure{self.decode.take_receiving_refusal(ticket)}
 /// 📏️ Quotes the exact next retained producer or decoder close owner.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let demand=if let Some(receiver)=self.receiver.as_ref().filter(|receiver|!receiver.terminal_is_empty()){receiver.close_demands(body)?}else if (self.authority.is_some()||self.retirement.as_ref().is_some_and(|close|!close.is_empty()))&&self.frame.as_ref().is_none_or(|frame|frame.phase()==NativeReceivingEffectPhase::Empty){match self.retirement.as_ref(){Some(close)=>close.next_owner_demands::<NativeLocalAuthority<ValueError>>(true,&None,body)?,None=>RetainedCloneClose::default().next_owner_demands::<NativeLocalAuthority<ValueError>>(true,&None,body)?}}else{return self.decode.retirement_demands(body)};
  Ok(self.frame.as_ref().and_then(NativeReceivingEffect::pending_request).map_or(demand,|(pending,_)|merge_close_demands(demand,pending)))
 }
 /// 📐️ Quotes the exact controlled owner selected by the original decoder.
 pub fn close_owned_demands<U:semio_framework_value::retirement::RetireOwned>(&self,owner:&semio_framework_value::retirement::controlled::ControlledRetirement<U>,body:usize)->Result<RetirementDemand,ValueError>{
  if self.receiver.as_ref().is_some_and(OriginalJsonOutputReceiving::pending){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original JSON receiver must settle its pending action before owned close"))}
  let demand=owner.next_demand(body)?;Ok(self.frame.as_ref().and_then(NativeReceivingEffect::pending_request).map_or(demand,|(pending,_)|merge_close_demands(demand,pending)))
 }
 pub fn close_owned_step<U:semio_framework_value::retirement::RetireOwned>(&mut self,owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<U>,cx:&mut StepContext<'_>)->Result<Option<OriginalNativeDecodeOutcome<RetainedCloneStep>>,OriginalTurnFailure>{
  if self.receiver.as_ref().is_some_and(OriginalJsonOutputReceiving::pending){return Ok(None)}
  let frame=self.frame.get_or_insert_with(Default::default);let authority=&mut self.authority;
  self.decode.close_producer_step(cx,|control,grant|{let mut work=0;let identity=control.source_witness().ok().map(|witness|witness.identity());let value=control.with_retirement(grant,|retirement|{let body=grant.maximum_copy_bytes;let demand=owner.next_demand(body)?;if !retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}let quote=owner.next_computational_work(body)?;let authority=authority.get_or_insert_with(||OriginalEffectAuthority::new(NativeLocalProducer::new()));let outcome=retirement.receive_original_effect(demand,quote,frame,authority,|_,effect,authority,action|authority.drive(&mut operation(identity,&mut |effect|polled(owner.step(body,effect))),effect,action))?;finished(outcome,&mut work)});issued_close(value,work,grant)})
 }
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<OriginalJsonOutputClose,OriginalTurnFailure>{
  if let Some(receiver)=self.receiver.as_mut(){if !receiver.terminal_is_empty(){receiver.begin_close();let frame=self.frame.get_or_insert_with(Default::default);let authority=&mut self.authority;return self.decode.close_producer_step(cx,|control,grant|{let mut work=0;let identity=control.source_witness().ok().map(|witness|witness.identity());let value=control.with_retirement(grant,|retirement|{let body=grant.maximum_copy_bytes;let demand=receiver.close_demands(body)?;if !retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}let quote=receiver.close_work_demand(body)?;let authority=authority.get_or_insert_with(||OriginalEffectAuthority::new(NativeLocalProducer::new()));let outcome=retirement.receive_original_effect(demand,quote,frame,authority,|control,effect,authority,action|authority.drive(&mut operation(identity,&mut |effect|polled(receiver.close_step(control,effect))),effect,action))?;finished(outcome,&mut work)});issued_close(value,work,grant)}).map(OriginalJsonOutputClose::Producer)}}
  if (self.authority.is_some()||self.retirement.as_ref().is_some_and(|close|!close.is_empty()))&&self.frame.as_ref().is_none_or(|frame|frame.phase()==NativeReceivingEffectPhase::Empty){
   let (authority,close)=(&mut self.authority,self.retirement.get_or_insert_with(Default::default));
   return self.decode.close_producer_effect_step(cx,|_,effect|{let grant=effect.grant();let body=grant.maximum_copy_bytes;let value=(||{let demand=close.next_owner_demands::<NativeLocalAuthority<ValueError>>(true,&None,body)?;if !retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}if !close.is_empty(){return settled(close.step_granted(body,effect)).result}Ok(close.begin_granted(authority,effect).result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))})();issued_close(value,effect.performed_work(),grant)}).map(OriginalJsonOutputClose::Producer)
  }
  self.decode.close_step(cx).map(OriginalJsonOutputClose::Source)
 }
 pub fn terminal_is_empty(&self)->bool{self.decode.terminal_is_empty()&&self.receiver.as_ref().is_none_or(OriginalJsonOutputReceiving::terminal_is_empty)&&self.authority.is_none()&&self.frame.as_ref().is_none_or(|frame|frame.phase()==NativeReceivingEffectPhase::Empty)&&self.retirement.as_ref().is_none_or(RetainedCloneClose::is_empty)}
}

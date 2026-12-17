//! 🧷 Drives the exact Canvas raster sequence under a same-source native receiving action.
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneStep,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value_native_owned::{OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeReceivingEffect,NativeReceivingEffectPoll,NativeRetirementDecodeControl,OriginalEffectAuthority};
use crate::canvas_raster_source_sequence::{CanvasRasterSequencePoll,CanvasRasterSourceSequence};

pub struct CanvasRasterSequenceProducer { sequence:usize }
pub struct CanvasRasterSequenceCall<'a,'b> { pub(crate) sequence:&'a mut CanvasRasterSourceSequence, pub(crate) control:&'a mut NativeDecodeControl<'b>, pub(crate) source:Option<OriginalSourceTurnIdentity> }
impl CanvasRasterSequenceProducer {
 pub fn new(sequence:&CanvasRasterSourceSequence)->Self {Self{sequence:sequence as *const _ as usize}}
 fn run<'r>(call:&mut CanvasRasterSequenceCall<'_,'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  Ok(match call.sequence.step_original(call.control,effect)?{
   CanvasRasterSequencePoll::Pending(progress)=>reply.complete(Ok(RetainedCloneStep::Progress(progress))),
   CanvasRasterSequencePoll::Retire(RetainedWorkPoll::Pending{..})=>reply.pending(),
   CanvasRasterSequencePoll::Retire(RetainedWorkPoll::Complete(turn))=>reply.complete(turn.result),
   CanvasRasterSequencePoll::Ready|CanvasRasterSequencePoll::Fault(_)|CanvasRasterSequencePoll::Closed=>reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))),
  })
 }
 pub fn step(control:&mut NativeDecodeControl<'_>,sequence:&mut CanvasRasterSourceSequence,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<OriginalRetirementFailure>,authority:&mut OriginalEffectAuthority<Self>)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  if demand.capacity_bytes!=0{return Err(ValueError::invariant("Canvas raster receiving outer capacity must be zero"))}
  control.receive_original_effect(demand,work,frame,authority,|control,effect,authority,action|{let source=Some(effect.work_source_turn().ok_or_else(||ValueError::invariant("Canvas raster receiving original Source absent"))?);authority.drive(&mut CanvasRasterSequenceCall{sequence,control,source},effect,action)})
 }
 pub fn recover(control:&mut NativeRetirementDecodeControl<'_,'_>,sequence:&mut CanvasRasterSourceSequence,frame:&mut NativeReceivingEffect<OriginalRetirementFailure>,authority:&mut OriginalEffectAuthority<Self>)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  control.recover_original_effect(frame,authority,|control,effect,authority,action|{let source=Some(effect.work_source_turn().ok_or_else(||ValueError::invariant("Canvas raster receiving original Source absent"))?);authority.drive(&mut CanvasRasterSequenceCall{sequence,control,source},effect,action)})
 }
}
impl OriginalEffectProducer for CanvasRasterSequenceProducer {
 type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;
 type Context<'a,'b>=CanvasRasterSequenceCall<'a,'b> where 'b:'a;
 fn validate_context<'a,'b>(&self,call:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{if self.sequence!=call.sequence as *const _ as usize{return Err(ValueError::invariant("Canvas raster receiving sequence changed"))}Ok(())}
 fn source_turn<'a,'b>(&self,call:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{call.source}
 fn receive<'r,'a,'b>(&mut self,call:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{Self::run(call,effect,reply)}
 fn recover<'r,'a,'b>(&mut self,call:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{Self::run(call,effect,reply)}
}

use std::{alloc::{alloc,Layout},mem::size_of,ptr::NonNull};
use semio_framework_job::RetainedCloneProgress;
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPhase;
use crate::canvas_raster_source_sequence::CanvasRasterSequenceStatus;

struct CanvasRasterSequenceBoxState {
 sequence:CanvasRasterSourceSequence,
 frame:NativeReceivingEffect<OriginalRetirementFailure>,
 authority:Option<OriginalEffectAuthority<CanvasRasterSequenceProducer>>,
}
/// 📦 Owns a stationary sequence and its persistent original receiving action.
pub struct CanvasRasterSequenceBox { inner:Option<Box<CanvasRasterSequenceBoxState>> }
impl CanvasRasterSequenceBox {
 /// 📥 Admits the actual allocation and transfers the sequence into its final address.
 pub fn begin_original(sequence:&mut Option<CanvasRasterSourceSequence>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  if sequence.is_none(){return Ok(None)}
  let layout=Layout::new::<CanvasRasterSequenceBoxState>();
  let copied=size_of::<CanvasRasterSequenceBoxState>()+size_of::<Option<CanvasRasterSourceSequence>>();
  let grant=effect.grant();
  if grant.maximum_items<1||grant.maximum_copy_bytes<copied||grant.maximum_capacity_bytes<layout.size()||grant.maximum_depth<1||effect.actual().is_some()||!effect.performed(1)?{return Ok(None)}
  *effect.actual()=Some(0);
  let Some(pointer)=NonNull::new(unsafe{alloc(layout)}.cast::<CanvasRasterSequenceBoxState>()) else{return Err(ValueError::invariant("Canvas raster sequence owner allocation failed"))};
  unsafe{pointer.as_ptr().write(CanvasRasterSequenceBoxState{sequence:sequence.take().expect("checked sequence"),frame:Default::default(),authority:None})};
  let mut inner=unsafe{Box::from_raw(pointer.as_ptr())};
  inner.authority=Some(OriginalEffectAuthority::new(CanvasRasterSequenceProducer::new(&inner.sequence)));
  *effect.actual()=Some(layout.size());
  Ok(Some((Self{inner:Some(inner)},RetainedCloneProgress{copied_items:1,copied_bytes:copied,retained_capacity_bytes:layout.size(),..Default::default()})))
 }
 #[cfg(test)]
 pub fn interrupt_after_release_for_test(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,work:u64)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  let inner=self.inner.as_mut().expect("live Canvas raster sequence box");
  control.receive_original_effect(demand,work,&mut inner.frame,inner.authority.as_mut().expect("live Canvas raster sequence authority"),|control,effect,authority,action|{
   let source=Some(effect.work_source_turn().ok_or_else(||ValueError::invariant("Canvas raster receiving original Source absent"))?);
   let done=authority.drive(&mut CanvasRasterSequenceCall{sequence:&mut inner.sequence,control,source},effect,action)?;
   if action.as_ref().and_then(|a|a.recorded_reply()).is_some_and(|r|r.as_ref().is_ok_and(|s|s.progress().released_bytes>0)){panic!("interrupt the recorded owned sequence receipt")}
   Ok(done)
  })
 }
 pub fn status(&self)->CanvasRasterSequenceStatus {self.inner.as_ref().expect("live Canvas raster sequence box").sequence.status()}
 pub fn pending_action(&self)->bool {let inner=self.inner.as_ref().expect("live Canvas raster sequence box");inner.frame.phase()!=NativeReceivingEffectPhase::Empty||inner.authority.as_ref().is_some_and(|authority|authority.has_pending_action())}
 pub fn step(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,work:u64)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  let inner=self.inner.as_mut().expect("live Canvas raster sequence box");
  CanvasRasterSequenceProducer::step(control,&mut inner.sequence,demand,work,&mut inner.frame,inner.authority.as_mut().expect("live Canvas raster sequence authority"))
 }
 pub fn recover(&mut self,control:&mut NativeRetirementDecodeControl<'_,'_>)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  let inner=self.inner.as_mut().expect("live Canvas raster sequence box");
  CanvasRasterSequenceProducer::recover(control,&mut inner.sequence,&mut inner.frame,inner.authority.as_mut().expect("live Canvas raster sequence authority"))
 }
 pub fn take_ready_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Vec<(String,String)>,RetainedCloneProgress)>,ValueError>{
  if self.pending_action(){return Ok(None)}
  self.inner.as_mut().expect("live Canvas raster sequence box").sequence.take_ready_original(effect)
 }
 pub fn begin_close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.pending_action(){return Ok(None)}
  self.inner.as_mut().expect("live Canvas raster sequence box").sequence.begin_close_original(effect)
 }
 pub fn close_step_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<CanvasRasterSequencePoll>,ValueError>{
  if self.pending_action(){return Ok(None)}
  Ok(Some(self.inner.as_mut().expect("live Canvas raster sequence box").sequence.close_step_original(effect)?))
 }
 /// 🧹 Releases only an idle authority and a sequence already taken or closed.
 pub fn release_original(owner:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some(outer)=owner.as_ref() else{return Ok(None)};
  if outer.pending_action()||outer.status()!=CanvasRasterSequenceStatus::Closed{return Ok(None)}
  let bytes=size_of::<CanvasRasterSequenceBoxState>();
  let copied=bytes+size_of::<Option<Self>>();
  let grant=effect.grant();
  if grant.maximum_items<1||grant.maximum_copy_bytes<copied||grant.maximum_release_bytes<bytes||grant.maximum_depth<1||!effect.performed(1)?{return Ok(None)}
  let mut outer=owner.take().expect("checked Canvas raster sequence owner");
  let mut inner=outer.inner.take().expect("live Canvas raster sequence box");
  let authority=inner.authority.take().expect("live Canvas raster sequence authority");
  if authority.into_producer().is_err(){unreachable!("idle Canvas raster authority was checked")}
  drop(inner);
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:copied,released_bytes:bytes,..Default::default()}))
 }
}
impl Drop for CanvasRasterSequenceBox {fn drop(&mut self){assert!(self.inner.is_none()||std::thread::panicking(),"Canvas raster sequence box requires original retirement")}}

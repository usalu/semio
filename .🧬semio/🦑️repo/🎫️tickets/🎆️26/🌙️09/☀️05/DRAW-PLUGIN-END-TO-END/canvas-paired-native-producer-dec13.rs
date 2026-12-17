//! 🧷 Drives the exact Canvas sequence under a same-source native receiving action.
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneStep,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value_native_owned::{OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeReceivingEffect,NativeReceivingEffectPoll,NativeRetirementDecodeControl,OriginalEffectAuthority};
use crate::canvas_typed_layers::{CanvasLayerSequencePoll,CanvasTypedLayerSequence};

pub struct CanvasSequenceProducer { sequence:usize }
pub struct CanvasSequenceCall<'a,'b> { pub(crate) sequence:&'a mut CanvasTypedLayerSequence, pub(crate) control:&'a mut NativeDecodeControl<'b>, pub(crate) source:Option<OriginalSourceTurnIdentity> }
impl CanvasSequenceProducer {
 pub fn new(sequence:&CanvasTypedLayerSequence)->Self {Self{sequence:sequence as *const _ as usize}}
 fn run<'r>(call:&mut CanvasSequenceCall<'_,'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  Ok(match call.sequence.step_original(call.control,effect)?{
   CanvasLayerSequencePoll::Pending(progress)=>reply.complete(Ok(RetainedCloneStep::Progress(progress))),
   CanvasLayerSequencePoll::Retire(RetainedWorkPoll::Pending{..})=>reply.pending(),
   CanvasLayerSequencePoll::Retire(RetainedWorkPoll::Complete(turn))=>reply.complete(turn.result),
   CanvasLayerSequencePoll::Ready|CanvasLayerSequencePoll::Fault(_)|CanvasLayerSequencePoll::Closed=>reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))),
  })
 }
 pub fn step(control:&mut NativeDecodeControl<'_>,sequence:&mut CanvasTypedLayerSequence,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<OriginalRetirementFailure>,authority:&mut OriginalEffectAuthority<Self>)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  if demand.capacity_bytes!=0{return Err(ValueError::invariant("Canvas receiving outer capacity must be zero"))}
  control.receive_original_effect(demand,work,frame,authority,|control,effect,authority,action|{let source=Some(effect.work_source_turn().ok_or_else(||ValueError::invariant("Canvas receiving original Source absent"))?);authority.drive(&mut CanvasSequenceCall{sequence,control,source},effect,action)})
 }
 pub fn recover(control:&mut NativeRetirementDecodeControl<'_,'_>,sequence:&mut CanvasTypedLayerSequence,frame:&mut NativeReceivingEffect<OriginalRetirementFailure>,authority:&mut OriginalEffectAuthority<Self>)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  control.recover_original_effect(frame,authority,|control,effect,authority,action|{let source=Some(effect.work_source_turn().ok_or_else(||ValueError::invariant("Canvas receiving original Source absent"))?);authority.drive(&mut CanvasSequenceCall{sequence,control,source},effect,action)})
 }
}
impl OriginalEffectProducer for CanvasSequenceProducer {
 type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;
 type Context<'a,'b>=CanvasSequenceCall<'a,'b> where 'b:'a;
 fn validate_context<'a,'b>(&self,call:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{if self.sequence!=call.sequence as *const _ as usize{return Err(ValueError::invariant("Canvas receiving sequence changed"))}Ok(())}
 fn source_turn<'a,'b>(&self,call:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{call.source}
 fn receive<'r,'a,'b>(&mut self,call:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{Self::run(call,effect,reply)}
 fn recover<'r,'a,'b>(&mut self,call:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{Self::run(call,effect,reply)}
}

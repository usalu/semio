
use std::{alloc::{alloc,Layout},mem::size_of,ptr::NonNull};
use semio_framework_job::RetainedCloneProgress;
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPhase;
use crate::canvas_typed_layers::CanvasTypedLayerStatus;

struct CanvasSequenceBoxState {
 sequence:CanvasTypedLayerSequence,
 frame:NativeReceivingEffect<OriginalRetirementFailure>,
 authority:Option<OriginalEffectAuthority<CanvasSequenceProducer>>,
}
/// 📦 Owns a stationary sequence and its persistent original receiving action.
pub struct CanvasSequenceBox { inner:Option<Box<CanvasSequenceBoxState>> }
impl CanvasSequenceBox {
 /// 📥 Admits the actual allocation and transfers the sequence into its final address.
 pub fn begin_original(sequence:&mut Option<CanvasTypedLayerSequence>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  if sequence.is_none(){return Ok(None)}
  let layout=Layout::new::<CanvasSequenceBoxState>();
  let copied=size_of::<CanvasSequenceBoxState>()+size_of::<Option<CanvasTypedLayerSequence>>();
  let grant=effect.grant();
  if grant.maximum_items<1||grant.maximum_copy_bytes<copied||grant.maximum_capacity_bytes<layout.size()||grant.maximum_depth<1||effect.actual().is_some()||!effect.performed(1)?{return Ok(None)}
  *effect.actual()=Some(0);
  let Some(pointer)=NonNull::new(unsafe{alloc(layout)}.cast::<CanvasSequenceBoxState>()) else{return Err(ValueError::invariant("Canvas sequence owner allocation failed"))};
  unsafe{pointer.as_ptr().write(CanvasSequenceBoxState{sequence:sequence.take().expect("checked sequence"),frame:Default::default(),authority:None})};
  let mut inner=unsafe{Box::from_raw(pointer.as_ptr())};
  inner.authority=Some(OriginalEffectAuthority::new(CanvasSequenceProducer::new(&inner.sequence)));
  *effect.actual()=Some(layout.size());
  Ok(Some((Self{inner:Some(inner)},RetainedCloneProgress{copied_items:1,copied_bytes:copied,retained_capacity_bytes:layout.size(),..Default::default()})))
 }
 #[cfg(test)]
 pub fn interrupt_after_release_for_test(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,work:u64)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  let inner=self.inner.as_mut().expect("live Canvas sequence box");
  control.receive_original_effect(demand,work,&mut inner.frame,inner.authority.as_mut().expect("live Canvas sequence authority"),|control,effect,authority,action|{
   let source=Some(effect.work_source_turn().ok_or_else(||ValueError::invariant("Canvas receiving original Source absent"))?);
   let done=authority.drive(&mut CanvasSequenceCall{sequence:&mut inner.sequence,control,source},effect,action)?;
   if action.as_ref().and_then(|a|a.recorded_reply()).is_some_and(|r|r.as_ref().is_ok_and(|s|s.progress().released_bytes>0)){panic!("interrupt the recorded owned sequence receipt")}
   Ok(done)
  })
 }
 pub fn status(&self)->CanvasTypedLayerStatus {self.inner.as_ref().expect("live Canvas sequence box").sequence.status()}
 pub fn pending_action(&self)->bool {let inner=self.inner.as_ref().expect("live Canvas sequence box");inner.frame.phase()!=NativeReceivingEffectPhase::Empty||inner.authority.as_ref().is_some_and(|authority|authority.has_pending_action())}
 pub fn step(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,work:u64)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  let inner=self.inner.as_mut().expect("live Canvas sequence box");
  CanvasSequenceProducer::step(control,&mut inner.sequence,demand,work,&mut inner.frame,inner.authority.as_mut().expect("live Canvas sequence authority"))
 }
 pub fn recover(&mut self,control:&mut NativeRetirementDecodeControl<'_,'_>)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
  let inner=self.inner.as_mut().expect("live Canvas sequence box");
  CanvasSequenceProducer::recover(control,&mut inner.sequence,&mut inner.frame,inner.authority.as_mut().expect("live Canvas sequence authority"))
 }
 pub fn take_ready_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Vec<semio_renderer_wgpu_scene_state::CanvasLayer>,RetainedCloneProgress)>,ValueError>{
  if self.pending_action(){return Ok(None)}
  self.inner.as_mut().expect("live Canvas sequence box").sequence.take_ready_original(effect)
 }
 pub fn begin_close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.pending_action(){return Ok(None)}
  self.inner.as_mut().expect("live Canvas sequence box").sequence.begin_close_original(effect)
 }
 pub fn close_step_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<CanvasLayerSequencePoll>,ValueError>{
  if self.pending_action(){return Ok(None)}
  Ok(Some(self.inner.as_mut().expect("live Canvas sequence box").sequence.close_step_original(effect)?))
 }
 /// 🧹 Releases only an idle authority and a sequence already taken or closed.
 pub fn release_original(owner:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some(outer)=owner.as_ref() else{return Ok(None)};
  if outer.pending_action()||outer.status()!=CanvasTypedLayerStatus::Closed{return Ok(None)}
  let bytes=size_of::<CanvasSequenceBoxState>();
  let copied=bytes+size_of::<Option<Self>>();
  let grant=effect.grant();
  if grant.maximum_items<1||grant.maximum_copy_bytes<copied||grant.maximum_release_bytes<bytes||grant.maximum_depth<1||!effect.performed(1)?{return Ok(None)}
  let mut outer=owner.take().expect("checked Canvas sequence owner");
  let mut inner=outer.inner.take().expect("live Canvas sequence box");
  let authority=inner.authority.take().expect("live Canvas sequence authority");
  if authority.into_producer().is_err(){unreachable!("idle Canvas authority was checked")}
  drop(inner);
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:copied,released_bytes:bytes,..Default::default()}))
 }
}
impl Drop for CanvasSequenceBox {fn drop(&mut self){assert!(self.inner.is_none()||std::thread::panicking(),"Canvas sequence box requires original retirement")}}

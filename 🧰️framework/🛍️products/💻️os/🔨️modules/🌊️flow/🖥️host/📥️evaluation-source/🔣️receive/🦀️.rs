//! 🔣️ Original borrowed JSON becomes one typed Flow field under the initiating context, with no lease left behind a turn.
use semio_framework_value::{DslValue,OriginalRetirementPoll,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneClose,retained_clone_grant_admits};
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectError;
use semio_framework_value_native_owned::native_decoding::owned::NativeReceive;
use semio_framework_pack_json::JsonReadLimits;
use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose,OriginalJsonOutputFailure,OriginalJsonOutputOutcome,OriginalJsonOutputSource};
use semio_framework_job::{InteractiveJobCloseStep,StepContext,OriginalTurnFailure};
use semio_framework_job_native_decode::OriginalNativeDecodePolicy;
use std::mem::{ManuallyDrop,size_of};
/// 📏️ The cumulative ownership one field may retain while it is decoded.
const MAXIMUM_OWNED_BYTES:usize=1<<26;
/// 📏️ The wire one field may read.
const LIMITS:JsonReadLimits=JsonReadLimits{maximum_bytes:1<<24,maximum_allocation_bytes:MAXIMUM_OWNED_BYTES,maximum_depth:128,maximum_items:1<<20};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original Flow JSON field changed its funded source frontier")}
fn fixed()->RetirementDemand{RetirementDemand{depth:1,..Default::default()}}
fn spent(before:RetainedCloneProgress,after:RetainedCloneProgress)->RetainedCloneProgress{RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}}
/// 🫴️ One typed field over [`OriginalJsonOutputSource`]: every turn borrows the decoder and returns it, so the caller
/// closes it with nothing but its context.
pub struct JsonField<T:NativeReceive<DslValue>+Sync>{source:OriginalJsonOutputSource<T>,output:ManuallyDrop<Option<T>>,retirement:RetainedCloneClose,closing:bool}
impl<T:NativeReceive<DslValue>+Sync> JsonField<T>{
 pub fn new()->Self{Self{source:OriginalJsonOutputSource::new(OriginalNativeDecodePolicy{maximum_owned_bytes:MAXIMUM_OWNED_BYTES},LIMITS),output:ManuallyDrop::new(None),retirement:Default::default(),closing:false}}
 /// ⏱️ Advances by one turn; `input` must keep its address and length until the field is closed.
 pub fn step(&mut self,input:&[u8],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.closing{return Err(invalid().into())}if self.output.is_some(){return Ok(true)}
  let outcome=if self.source.ready(){self.source.take_step(&mut self.output,cx)?}else{self.source.receive_step(input,cx)?};
  if let Some(outcome)=outcome{self.settle(outcome)?}
  Ok(self.output.is_some())
 }
 fn settle(&mut self,outcome:OriginalJsonOutputOutcome)->Result<(),OriginalTurnFailure>{
  if let Some(ticket)=outcome.receiving_refusal{return Err(self.source.take_receiving_refusal(ticket))}
  match outcome.value{
   Ok(_)=>Ok(()),
   Err(OriginalJsonOutputFailure::Refused(error))=>Err(error.into()),
   Err(OriginalJsonOutputFailure::Stored(progress))=>Err(self.source.failure().and_then(NativeReceivingEffectError::cause).cloned().unwrap_or_else(invalid).with_retained_progress(progress).into()),
  }
 }
 /// 🔎️ Names the receiving phase and the bytes read, once the decoder owns a receiver.
 pub fn frontier(&self)->Option<(&'static str,usize)>{self.source.receiver().map(|receiver|(receiver.phase(),receiver.bytes_read()))}
 pub fn ready(&self)->bool{!self.closing&&self.output.is_some()}
 pub fn take_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),..fixed()}}
 pub fn take(&mut self,grant:RetainedCloneGrant)->Result<Option<(T,RetainedCloneProgress)>,ValueError>{if !self.ready(){return Err(invalid())}let d=self.take_demand();if !retained_clone_grant_admits(grant,d){return Ok(None)}Ok(self.output.take().map(|value|(value,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}
 pub fn begin_close(&mut self){self.closing=true}
 pub fn close_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<DslValue>(false,&None,copy)}
  if !self.source.terminal_is_empty(){return self.source.close_demands(copy)}
  if self.output.is_some(){return self.retirement.next_owner_demands::<T>(true,&None,copy)}
  Ok(fixed())
 }
 /// 🧹️ Returns the decoder first, then retires an output nobody took.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  if !self.closing{return Err(invalid().into())}
  if !self.source.terminal_is_empty(){
   let before=cx.retained_progress();
   if let OriginalJsonOutputClose::Producer(Some(outcome))=self.source.close_step(cx)?{if let Some(ticket)=outcome.receiving_refusal{return Err(self.source.take_receiving_refusal(ticket))}outcome.value?;}
   return Ok(InteractiveJobCloseStep::Pending{progress:spent(before,cx.retained_progress())})
  }
  if self.output.is_none()&&self.retirement.is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
  let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
  let(retirement,output)=(&mut self.retirement,&mut *self.output);
  semio_framework_job::close_original_effect_step(cx,demand,|effect|->OriginalRetirementPoll{
   let body=effect.grant().maximum_copy_bytes;
   let turn=if retirement.is_empty(){let issued=retirement.begin_granted(output,effect);RetainedWorkOutcome{result:issued.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))),work:issued.work}}else{crate::poll_outcome(retirement.step_granted(body,effect))};
   RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})
  })
 }
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.source.terminal_is_empty()&&self.output.is_none()&&self.retirement.is_empty()}
}
impl<T:NativeReceive<DslValue>+Sync> Drop for JsonField<T>{fn drop(&mut self){assert!(std::thread::panicking()||self.output.is_none()&&self.retirement.is_empty()&&self.source.terminal_is_empty(),"original composed JSON field must close its receiving custody");if self.output.is_none(){unsafe{ManuallyDrop::drop(&mut self.output)}}}}


#[cfg(test)]
#[path="🧪️laws/🦀️.rs"]
mod tests;

//! 🔎️ A checked edge job retains the candidate and every paid recipient through close.
use super::*;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_plugin::reactor::jobs::{BoundedJob,IoRunControl,SqliteSnapshotControl,JobStep};
use semio_plugin_runtime_ops_document::OriginalEdgeContextReceiver;
use semio_framework_schema_composition::{ChildRefFields,PostApplyEdgeRef};
use std::mem::{size_of,size_of_val};
fn paid(cx:&mut StepContext<'_>,copy:usize,capacity:usize,release:usize,retiring:bool)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<release||cx.fuel_remaining()==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,released_bytes:release,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
/// 🧵️ The body and expected metadata remain with one checked Source through output and close.
pub(super) struct LayoutEdgeJob{inputs:LayoutQueryInputs,body:LayoutOriginalBody,envelope:Option<LayoutOriginalEnvelopeAdmission>,replay:Option<Box<dyn LayoutOriginalReplayRecipient>>,expected:Option<Box<LayoutEdgeExpected>>,context:Option<Box<OriginalEdgeContextReceiver>>,failure:semio_framework_job::OriginalDomainReservation<OriginalArtifactPairFailure>,result:Option<bool>,response:Vec<u8>,sent:bool,cancelled:bool}
impl LayoutEdgeJob{
 fn publish_failure(&mut self,cx:&mut StepContext<'_>)->Result<Option<OriginalTurnFailure>,OriginalTurnFailure>{if !self.failure.prepare(cx)?{return Ok(None)}if !self.failure.pending(){let source=if self.body.failure.value.is_some(){&mut self.body.failure.value}else{&mut self.body.close_failure.value};if source.is_none(){return Ok(None)}if !self.failure.capture_original(cx,||source.take().unwrap())?{return Ok(None)}}semio_framework_job::admit_original_domain_failure(&mut self.failure,cx)}

}
fn emit_edge_response(result:Option<bool>,response:&mut Vec<u8>,sent:&mut bool,cx:&mut StepContext<'_>)->Result<Option<Vec<u8>>,OriginalTurnFailure>{let Some(result)=result else{return Ok(None)};if *sent{return Err(invalid("edge response already transferred").into())}if response.capacity()==0{let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<1{return Ok(None)}let Some((turn,work))=cx.with_original_source_effect(grant,|_,effect|->Result<Option<RetainedCloneProgress>,ValueError>{if !effect.performed(1)?{return Ok(None)}*effect.actual()=Some(0);response.try_reserve_exact(1).map_err(|_|invalid("edge response allocation failed"))?;*effect.actual()=Some(response.capacity());let progress=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:response.capacity(),..Default::default()};if response.capacity()>grant.maximum_capacity_bytes{return Err(invalid("edge response allocation exceeded its grant").with_retained_progress(progress))}Ok(Some(progress))})? else{return Ok(None)};cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));match turn{Ok(Some(progress))=>cx.consume_retained(progress)?,Ok(None)=>{},Err(error)=>return Err(OriginalTurnFailure::debit_original(error,cx))}return Ok(None)}if response.is_empty(){if !paid(cx,1,0,0,false)?{return Ok(None)}response.push(u8::from(result));return Ok(None)}if !paid(cx,size_of::<Vec<u8>>()+size_of::<bool>(),0,0,false)?{return Ok(None)}*sent=true;Ok(Some(std::mem::take(response)))}
impl BoundedJob for LayoutEdgeJob{
 fn step(&mut self,_:&mut IoRunControl<'_,'_>,_:&mut SqliteSnapshotControl<'_>,cx:&mut StepContext<'_>)->Result<JobStep,OriginalTurnFailure>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.body.matches_context(cx){return Err(invalid("edge job changed its Source").into())}
  if self.body.failure.value.is_some()||self.body.close_failure.value.is_some()||self.failure.pending(){if let Some(failure)=self.publish_failure(cx)?{return Err(failure)}return Ok(JobStep::Running(None))}
  if self.cancelled||cx.is_cancelled(){return Ok(JobStep::Running(None))}if !self.failure.prepare(cx)?{return Ok(JobStep::Running(None))}
  match self.body.phase(){
   LayoutOriginalBodyPhase::Pair|LayoutOriginalBodyPhase::Identity|LayoutOriginalBodyPhase::Take|LayoutOriginalBodyPhase::ClosePair|LayoutOriginalBodyPhase::Genesis=>self.body.drive_pair(cx)?,
   LayoutOriginalBodyPhase::Envelope=>self.envelope.as_mut().ok_or_else(||invalid("edge envelope is absent"))?.drive(&mut self.body,cx)?,
   LayoutOriginalBodyPhase::Hydrating=>{let replay=self.replay.as_mut().ok_or_else(||invalid("edge replay is absent"))?;if replay.source()!=self.body.source{return Err(invalid("edge replay changed its Source").into())}let grant=cx.retained_grant();match self.body.transfer_hydration_step(cx,grant,|output|replay.receive(output))?{LayoutHydrationTransfer::Rejected(_)=>return Err(invalid("edge hydration rejected; its causes remain owned").into()),_=>{}}},
   LayoutOriginalBodyPhase::Transferred=>{if self.result.is_none(){let replay=self.replay.as_mut().ok_or_else(||invalid("edge replay is absent"))?;if replay.source()!=self.body.source{return Err(invalid("edge replay changed its Source").into())}if !replay.advance_current(cx)?{return Ok(JobStep::Running(None))}let expected=self.expected.as_ref().ok_or_else(||invalid("edge expectation is absent"))?;let Some(value)=expected.view(cx)? else{return Ok(JobStep::Running(None))};let edge=PostApplyEdgeRef{owner:value.owner,slot:value.slot,entry_id:value.entry,entry_index:value.entry_index,child:ChildRefFields{child_id:value.child,artifact_id:value.artifact,artifact_kind:value.kind,standard:value.standard,subset:value.subset}};let replay=self.replay.as_mut().ok_or_else(||invalid("edge replay is absent"))?;if replay.source()!=self.body.source{return Err(invalid("edge replay changed its Source").into())}if let Some(result)=replay.step_edge(cx,&edge)?{if !paid(cx,size_of::<Option<bool>>(),0,0,false)?{return Ok(JobStep::Running(None))}self.result=Some(result)}}if let Some(bytes)=emit_edge_response(self.result,&mut self.response,&mut self.sent,cx)?{return Ok(JobStep::Done(bytes))}},
   LayoutOriginalBodyPhase::Failed=>{},
  }Ok(JobStep::Running(None))
 }
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.body.matches_context(cx){return Err(invalid("edge close changed its Source").into())}
  if !self.inputs.close_step(cx)?{return Ok(false)}
  if self.response.capacity()!=0{let bytes=self.response.capacity();if !paid(cx,0,0,bytes,true)?{return Ok(false)}drop(std::mem::take(&mut self.response));return Ok(false)}
  if let Some(owner)=self.expected.as_mut(){if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}if !paid(cx,size_of::<Option<Box<LayoutEdgeExpected>>>(),0,size_of::<LayoutEdgeExpected>(),true)?{return Ok(false)}self.expected.take();return Ok(false)}
  if let Some(owner)=self.context.as_mut(){if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}if !paid(cx,size_of::<Option<Box<OriginalEdgeContextReceiver>>>(),0,size_of::<OriginalEdgeContextReceiver>(),true)?{return Ok(false)}self.context.take();return Ok(false)}
  if let Some(owner)=self.envelope.as_mut(){if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}}
  if let Some(owner)=self.replay.as_mut(){if owner.source()!=self.body.source{return Err(invalid("edge replay close changed its Source").into())}if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}let size=size_of_val(owner.as_ref());if !paid(cx,size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(),0,size,true)?{return Ok(false)}self.replay.take();return Ok(false)}
  if !self.failure.terminal_is_empty(){let demand=self.failure.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|self.failure.close_step(effect.grant().maximum_copy_bytes,effect))?;return Ok(false)}
  if self.body.failure.value.is_some()||self.body.close_failure.value.is_some(){if self.cancelled{self.body.close_slots_step(cx)?;return Ok(false)}if let Some(failure)=self.publish_failure(cx)?{return Err(failure)}return Ok(false)}
  self.body.close_original_step(cx)
 }
 fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{if !self.inputs.terminal_is_empty(){return self.inputs.retirement_demands(copy)}if self.response.capacity()!=0{return Ok(RetirementDemand{release_bytes:self.response.capacity(),depth:1,..Default::default()})}if let Some(owner)=self.expected.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<LayoutEdgeExpected>>>(),release_bytes:size_of::<LayoutEdgeExpected>(),depth:1,..Default::default()})}else{Ok(owner.retirement_demands())}}if let Some(owner)=self.context.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<OriginalEdgeContextReceiver>>>(),release_bytes:size_of::<OriginalEdgeContextReceiver>(),depth:1,..Default::default()})}else{Ok(owner.retirement_demands())}}if let Some(owner)=self.envelope.as_ref(){if !owner.terminal_is_empty(){return owner.retirement_demands(copy)}}if let Some(owner)=self.replay.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(),release_bytes:size_of_val(owner.as_ref()),depth:1,..Default::default()})}else{owner.retirement_demands(copy)}}if !self.failure.terminal_is_empty(){return self.failure.retirement_demands(copy)}Ok(RetirementDemand{depth:1,..Default::default()})}
 fn cancel(&mut self){self.cancelled=true}
 fn checkpoint(&self)->Option<Vec<u8>>{None}
 fn replay_input(&self)->Option<&[u8]>{self.inputs.request()}
 fn terminal_drop_is_shallow(&self)->bool{self.inputs.terminal_is_empty()&&self.response.capacity()==0&&self.expected.is_none()&&self.context.is_none()&&self.envelope.as_ref().is_none_or(LayoutOriginalEnvelopeAdmission::terminal_is_empty)&&self.replay.is_none()&&self.failure.terminal_is_empty()&&self.body.hydration.is_none()&&self.body.hydration_failure_retirement.is_none()&&self.body.pair_terminal_is_empty()&&self.body.slots_terminal_are_empty()}
}
/// 🎟️ Moves only owners checked by the private factory into a paid child.
pub(super) fn prepare_edge_job(request:&mut Option<Vec<u8>>,actor:&mut Option<ActorId>,body:&mut Option<LayoutOriginalBody>,envelope:&mut Option<LayoutOriginalEnvelopeAdmission>,replay:&mut Option<Box<dyn LayoutOriginalReplayRecipient>>,expected:&mut Option<Box<LayoutEdgeExpected>>,context:&mut Option<Box<OriginalEdgeContextReceiver>>,output:&mut Option<Box<dyn BoundedJob>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 cx.original_source_parent()?.validate_borrowed_context(cx)?;let source=OriginalSourceBinding::borrow(cx);if output.is_some()||request.is_none()||actor.is_none()||body.as_ref().is_none_or(|value|!value.matches_context(cx))||envelope.as_ref().is_none_or(|value|value.source!=source)||replay.as_ref().is_none_or(|value|value.source()!=source)||expected.is_none()||context.is_none(){return Err(invalid("edge job requires its checked Source owners").into())}
 let bytes=size_of::<LayoutEdgeJob>();if !paid(cx,bytes,bytes,0,false)?{return Ok(false)}*output=Some(Box::new(LayoutEdgeJob{inputs:LayoutQueryInputs::take(request,actor),body:body.take().unwrap(),envelope:envelope.take(),replay:replay.take(),expected:expected.take(),context:context.take(),failure:Default::default(),result:None,response:Vec::new(),sent:false,cancelled:false}));Ok(true)
}

#[cfg(test)]
mod tests{
 use super::*;use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};use semio_framework_value::RetainedCloneGrant;
 fn clock()->Option<u64>{Some(1)}
 #[test]
 fn edge_response_transfers_exactly_one_byte_once(){
  let grant=RetainedCloneGrant{maximum_items:20000,maximum_copy_bytes:2000000,maximum_capacity_bytes:2000000,maximum_release_bytes:2000000,maximum_depth:64};
  for value in [false,true]{let mut caller=OriginalJobFixtureCaller::admit(OperationId(1450),Generation(1),grant,clock,100000,1000000);let mut response=Vec::new();let mut sent=false;let mut output=None;
   for epoch in 1..16{let next=caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;emit_edge_response(Some(value),&mut response,&mut sent,cx)}).unwrap();if next.is_some(){output=next;break}}
   assert_eq!(output.as_deref(),Some(&[u8::from(value)][..]));assert!(sent);assert_eq!(response.capacity(),0);caller.retire(grant);
  }
 }
}

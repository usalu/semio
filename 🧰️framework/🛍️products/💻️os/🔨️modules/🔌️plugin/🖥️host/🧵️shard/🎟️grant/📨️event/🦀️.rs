//! 📨️ One selected Event stays owned until its guest finishes and its physical source closes.
use semio_framework_actor::{OriginalActorInput,RetainedTurnInput,RetainedTurnReceipt,ActorGuestPhase};
use semio_framework::kernel::{Event,TurnResult,Effect};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_ui_runtime::{UiNativeMeshMessage,UI_NATIVE_MESH_MESSAGE_BYTES};
use semio_framework_value::{ErasedSnapshotRetirement,OriginalRetirementFailure,RetainedAllocationEffect,RetainedWorkPoll,ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress};
use semio_framework_job::OriginalRetirementPump;
use std::mem::ManuallyDrop;
use semio_plugin_guest_contract::TurnFault;

#[allow(dead_code)]
#[path = "range-source.rs"]
pub mod range_source;
use range_source::{RangeCapture, RangePhase, RangeSource, RANGE_SOURCE_BYTES};

struct OriginalShardMeshSending{input:RetainedTurnInput,policy:RetainedCloneGrant,index:usize,sequence:u64,source:(usize,usize,usize),bytes:[u8;UI_NATIVE_MESH_MESSAGE_BYTES],offset:usize,spent:RetainedCloneProgress,work:u64,fuel:u64,sent:bool,accepted:bool,close:ManuallyDrop<Option<ControlledRetirement<Effect>>>}
pub struct OriginalShardEvent{#[cfg(any(test, feature="testkit"))] range_packet:ManuallyDrop<Option<super::ShardOutcome>>,#[cfg(any(test, feature="testkit"))] range_wire:ManuallyDrop<Option<Vec<u8>>>,#[cfg(any(test, feature="testkit"))] range_copy:Option<range_source::OriginRangeCopy>,#[cfg(any(test, feature="testkit"))] range_copy_receipt:Option<range_source::OriginRangeCopyReceipt>,range:Option<RangeCapture>,range_sequence:u64,range_refused:bool,mesh:Option<OriginalShardMeshSending>,mesh_sequence:u64,input:OriginalActorInput<Event>,pending:ManuallyDrop<Option<TurnResult>>,retirement:ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,frame_bytes:usize,trap:ManuallyDrop<Option<TurnFault>>,failed:Option<semio_plugin_guest_contract::original_actor_context::OriginalActorFixedCall>,receiving_refusal:ManuallyDrop<Option<ValueError>>,source_refusal:ManuallyDrop<Option<ValueError>>}
impl std::fmt::Debug for OriginalShardEvent{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.debug_struct("OriginalShardEvent").field("input",&self.input).field("pending",&self.pending.is_some()).field("retirement",&self.retirement.is_some()).finish()}}
impl OriginalShardEvent{
 pub fn new(event:Event,issued:RetainedTurnInput)->Result<Self,(ValueError,Event)>{OriginalActorInput::new(event,issued).map(|input|Self{#[cfg(any(test, feature="testkit"))] range_packet:ManuallyDrop::new(None),#[cfg(any(test, feature="testkit"))] range_wire:ManuallyDrop::new(None),#[cfg(any(test, feature="testkit"))] range_copy:None,#[cfg(any(test, feature="testkit"))] range_copy_receipt:None,range:None,range_sequence:1,range_refused:false,mesh:None,mesh_sequence:1,input,pending:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),frame_bytes:0,trap:ManuallyDrop::new(None),failed:None,receiving_refusal:ManuallyDrop::new(None),source_refusal:ManuallyDrop::new(None)})}
 pub fn receive_next_issued(&mut self,input:RetainedTurnInput)->Result<(),ValueError>{self.input.receive_next_issued(input)}
 pub fn is_retiring(&self)->bool{self.pending.is_some()}
 pub fn retain_dispatched_result(&mut self,result:TurnResult)->Result<(),ValueError>{assert!(self.pending.is_none(),"original Event has one returned result");*self.pending=Some(result);let receipt=self.pending.as_ref().unwrap().retained_receipt;self.input.receive_guest(receipt,ActorGuestPhase::Dispatched)}
 pub(crate) fn checkout_result_receiving(&mut self,policy:RetainedCloneGrant)->Result<Option<RetainedTurnInput>,ValueError>{if self.pending.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original receiving has no held guest result"))}self.input.checkout_guest(policy)}
 pub(crate) fn pending_result_for_receiving(&mut self,input:RetainedTurnInput)->Result<&mut TurnResult,ValueError>{self.input.original_mut_for_guest(input)?;self.pending.as_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original receiving result has no held owner"))}
 pub(crate) fn receive_result_progress(&mut self,input:RetainedTurnInput,progress:RetainedCloneProgress,work_units_spent:u64)->Result<(),ValueError>{self.input.receive_guest_spent(input,progress,work_units_spent,ActorGuestPhase::Dispatched)}
 pub fn take_received_more_work(&mut self,receipt:RetainedTurnReceipt)->Option<TurnResult>{if !self.pending.as_ref().is_some_and(|result|matches!(result.status,semio_framework::kernel::TurnStatus::MoreWork)){return None}let mut result=self.pending.take()?;result.retained_receipt=receipt;Some(result)}
 pub fn receive_failed_call(&mut self,call:semio_plugin_guest_contract::original_actor_context::OriginalActorFixedCall)->Result<RetainedTurnReceipt,ValueError>{assert!(self.failed.is_none(),"original Event has one returned failure");self.failed=Some(call);self.input.receive_guest_spent(call.input,call.spent,call.work_units_spent,ActorGuestPhase::Dispatched)?;self.input.return_actor_turn()}
 pub fn abandon_trapped(&mut self)->Option<Event>{self.input.void_trapped_checkout()}
 pub fn retain_trap(&mut self,trap:TurnFault){assert!(self.trap.is_none(),"original Event has one unreturned trap");*self.trap=Some(trap);}
 pub fn retain_receiving_refusal(&mut self,error:ValueError){assert!(self.receiving_refusal.is_none(),"original Event has one held receiving refusal");*self.receiving_refusal=Some(error);}
 pub fn retain_source_refusal(&mut self,error:ValueError){assert!(self.source_refusal.is_none(),"original Event has one held source close refusal");*self.source_refusal=Some(error);}
 pub fn retain_fixed_call(&mut self,call:semio_plugin_guest_contract::original_actor_context::OriginalActorFixedCall){if self.failed.is_none(){self.failed=Some(call);}}
 pub fn pending_raw_return(&self)->Option<semio_framework_actor::OriginalActorGuestReturn>{self.pending.as_ref().map(|result|{let receipt=result.retained_receipt;semio_framework_actor::OriginalActorGuestReturn{input:receipt.input,spent:receipt.spent,work_units_spent:receipt.work_units_spent,claimed_remaining:Some(receipt.remaining),claimed_remaining_fuel:Some(receipt.remaining_fuel)}})}
 pub fn terminal_is_empty(&self)->bool{self.local_range_copy_empty()&&self.range.is_none()&&self.mesh.is_none()&&self.input.original().is_none()&&self.retirement.is_none()&&self.pending.is_none()&&self.trap.is_none()&&self.failed.is_none()&&self.receiving_refusal.is_none()&&self.source_refusal.is_none()}
 fn local_range_copy_empty(&self)->bool {
  #[cfg(any(test, feature="testkit"))] { self.range_packet.is_none() && self.range_wire.is_none() && self.range_copy.is_none() && self.range_copy_receipt.is_none() }
  #[cfg(not(any(test, feature="testkit")))] { true }
 }
 pub fn source_close_turn(&mut self,fuel:u64,grant:RetainedCloneGrant)->(Result<RetainedCloneProgress,ValueError>,u64){
  match pumped(fuel,grant,|effect|self.close_in_effect(effect)){Ok(Some((result,work)))=>(result,work),Ok(None)=>(Ok(Default::default()),0),Err(error)=>(Err(error),0)}
 }
 fn close_in_effect(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if let Some(progress)=self.release_empty_cursor(effect)?{return Ok(progress)}
  self.source_close_step(effect)
 }
 fn source_close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let grant=effect.grant();
  if self.pending.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original Event has no terminal guest result"))}
  if let Some(cursor)=self.retirement.as_mut(){if cursor.terminal_is_empty(){return Ok(Default::default())}let body=grant.maximum_copy_bytes;let demand=cursor.next_demand(body)?;if !mesh_fits(grant,demand){return Ok(Default::default())}return match cursor.close_step(body,effect){RetainedWorkPoll::Pending{..}=>Ok(Default::default()),RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|step.progress()).map_err(OriginalRetirementFailure::into_value_error)}}
  if self.input.original().is_some(){let bytes=semio_framework_value::retirement::owned_retirement_birth_bytes::<Event>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<bytes{return Ok(Default::default())}let mut slot=self.input.take_dispatched_input()?;let outcome=semio_framework_value::retirement::admit_owned_retirement(&mut slot,effect);let admitted=match outcome.result{Ok(Some((cursor,progress)))=>{self.frame_bytes=progress.retained_capacity_bytes;*self.retirement=Some(cursor);Ok(progress)},Ok(None)=>Ok(Default::default()),Err(error)=>Err(error)};if let Some(event)=slot{self.input.restore_dispatched_input(event).unwrap_or_else(|_|panic!("refused original Event retirement returns its exact source"));}return admitted}
  Ok(Default::default())
 }
 fn release_empty_cursor(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let grant=effect.grant();let Some(cursor)=self.retirement.as_ref()else{return Ok(None)};if !cursor.terminal_is_empty()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_release_bytes<self.frame_bytes||!effect.performed(1)?{return Ok(None)}let bytes=self.frame_bytes;drop(self.retirement.take());self.frame_bytes=0;Ok(Some(RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}))}
 pub fn take_closed_result(&mut self,receipt:RetainedTurnReceipt)->Option<TurnResult>{if self.input.original().is_some()||self.retirement.is_some(){return None}let mut result=self.pending.take()?;result.retained_receipt=receipt;Some(result)}
}
impl Drop for OriginalShardEvent{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original Event reached Drop before source and pending result returned")}}

impl OriginalShardEvent {
 /// 🔎️ Finds the next range unless this actor event has already been refused.
 #[cfg(any(test, feature = "testkit"))]
 pub fn next_range_index(&self) -> Result<Option<usize>, ValueError> {
  if self.range_refused { return Ok(None); }
  let Some(result) = self.pending.as_ref() else { return Ok(None) };
  if result.effects.len() > 256 { return Err(mesh_refusal("original range Effect scan exceeds its bounded frontier")); }
  Ok(result.effects.iter().position(|effect| matches!(effect, Effect::CurrentByteRange { .. })))
 }
 /// ⛓️ Whether the capture currently holds its original actor checkout.
 #[cfg(any(test, feature = "testkit"))]
 pub fn has_range_capture(&self) -> bool { self.range.is_some() }
 /// ✅️ Whether the packet has a matching accepted receipt.
 #[cfg(any(test, feature = "testkit"))]
 pub fn range_is_accepted(&self) -> bool { self.range.as_ref().is_some_and(|capture| capture.phase == RangePhase::Accepted) }
 /// 🧷️ Checks out the actual returned actor Source while keeping its range Effect resident.
 #[allow(dead_code)]
 pub fn begin_range_capture(&mut self, index: usize, policy: RetainedCloneGrant, work_fuel: u64, deadline_us: u64, observed_now: Option<u64>) -> Result<bool, ValueError> {
  if self.range.is_some() || self.mesh.is_some() { return Err(mesh_refusal("original range source is already checked out")); }
  let issued = *self.input.issued_input().ok_or_else(|| mesh_refusal("original range has no held issued input"))?;
  if deadline_us == 0 || deadline_us > issued.work.absolute_deadline_us { return Err(mesh_refusal("original range deadline exceeds its source")); }
  if observed_now.is_none_or(|now| now >= deadline_us) || self.input.work_units_spent() >= work_fuel { return Ok(false); }
  let source = self.pending.as_ref().and_then(|result| result.effects.get(index)).ok_or_else(|| mesh_refusal("original range Effect source is absent"))?;
  let stamp = RangeSource::from_effect(source)?.stamp();
  let copy = size_of::<RangeCapture>() + RANGE_SOURCE_BYTES * 2 + size_of::<Option<RangeCapture>>();
  if policy.maximum_items < 6 || policy.maximum_depth == 0 || policy.maximum_copy_bytes < copy || work_fuel - self.input.work_units_spent() < 6 { return Ok(false); }
  let Some(input) = self.checkout_result_receiving(policy)? else { return Ok(false) };
  let policy = self.input.guest_policy(input)?;
  if policy.maximum_items < 6 || policy.maximum_depth == 0 || policy.maximum_copy_bytes < copy || input.work.fuel < 6 {
   self.input.receive_guest_spent(input, Default::default(), 0, ActorGuestPhase::Dispatched)?;
   return Ok(false);
  }
  let fuel = (work_fuel - self.input.work_units_spent()).min(input.work.fuel);
  self.range = Some(RangeCapture { input, policy, index, stamp, bytes: [0; RANGE_SOURCE_BYTES], offset: 0, spent: RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<RangeCapture>(), ..Default::default() }, work: 1, fuel, deadline_us, sequence: self.range_sequence, phase: RangePhase::Ready, fixed_preparation: false, local_copy_recorded: false, wire_recorded: false, wire_reserved: std::cell::Cell::new(false), close: ManuallyDrop::new(None) });
  Ok(true)
 }
 /// 👣️ Copies one bounded segment while the same actor Source remains checked out.
 #[allow(dead_code)]
 pub fn capture_range_step(&mut self, deadline_us: u64, observed_now: Option<u64>) -> Result<bool, ValueError> {
  let capture = self.range.as_mut().ok_or_else(|| mesh_refusal("original range Source is not checked out"))?;
  if deadline_us != capture.deadline_us { return Err(mesh_refusal("original range deadline changed during capture")); }
  if observed_now.is_none_or(|now| now >= deadline_us) { return Ok(false); }
  let source = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("original range Effect source disappeared"))?;
  let source = RangeSource::from_effect(source)?;
  if source.stamp() != capture.stamp { return Err(mesh_refusal("original range Effect source was replaced")); }
  if capture.offset == RANGE_SOURCE_BYTES { return Ok(true); }
  let remaining = mesh_remaining(capture.policy, capture.spent)?;
  let amount = (RANGE_SOURCE_BYTES - capture.offset).min(64);
  if remaining.maximum_items == 0 || remaining.maximum_depth == 0 || remaining.maximum_copy_bytes < amount || capture.work >= capture.fuel { return Ok(false); }
  for index in capture.offset..capture.offset + amount { capture.bytes[index] = source.byte(index); }
  capture.offset += amount;
  capture.work += 1;
  capture.spent = capture.spent.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: amount, ..Default::default() })?;
  Ok(capture.offset == RANGE_SOURCE_BYTES)
 }
 /// 📄️ Borrows the fixed packet only while the original actor checkout is still held.
 #[allow(dead_code)]
 pub(crate) fn captured_range(&self) -> Option<&[u8; RANGE_SOURCE_BYTES]> {
  self.range.as_ref().filter(|capture| capture.offset == RANGE_SOURCE_BYTES).map(|capture| &capture.bytes)
 }
 /// 🔍️ Checks the exact pending capture against its still-owned Effect without allocating.
 pub fn range_checkout_matches(&self, input: RetainedTurnInput, sequence: u64, bytes: &[u8]) -> bool {
  let Some(capture) = self.range.as_ref() else { return false };
  if capture.phase != RangePhase::Sent || capture.input != input || capture.sequence != sequence || capture.bytes.as_slice() != bytes || self.input.guest_policy(input).is_err() { return false; }
  let Some(effect) = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)) else { return false };
  RangeSource::from_effect(effect).is_ok_and(|source| source.stamp() == capture.stamp)
 }
 /// 📏️ Marks the exact captured range for direct fixed-wire preparation without constructing a packet.
 pub fn mark_fixed_range_sent(&mut self, observed_now: Option<u64>) -> Result<bool, ValueError> {
  let capture = self.range.as_mut().ok_or_else(|| mesh_refusal("fixed range Source is not checked out"))?;
  if capture.phase != RangePhase::Ready || capture.offset != RANGE_SOURCE_BYTES || observed_now.is_none_or(|now| now >= capture.deadline_us) { return Ok(false); }
  let effect = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("fixed range Effect is absent"))?;
  if RangeSource::from_effect(effect)?.stamp() != capture.stamp { return Err(mesh_refusal("fixed range Effect changed")); }
  let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<RangePhase>(), ..Default::default() };
  let spent = capture.spent.checked_add(progress)?;
  let work = capture.work.checked_add(1).ok_or_else(|| mesh_refusal("fixed range phase work overflow"))?;
  if !spent.fits(capture.policy) || work >= capture.fuel { return Ok(false); }
  let remaining = mesh_remaining(capture.policy, spent)?;
  if remaining.maximum_items == 0 || remaining.maximum_copy_bytes < size_of::<Option<RangeCapture>>() || capture.fuel - work <= 1 { return Ok(false); }
  capture.spent = spent;
  capture.work = work;
  capture.phase = RangePhase::Sent;
  capture.fixed_preparation = true;
  Ok(true)
 }
 /// 📌 Identifies a captured Source that has not yet funded its direct fixed wire.
 #[cfg(any(test, feature = "testkit"))]
 pub fn fixed_range_preparation(&self) -> Option<(RetainedTurnInput, u64)> {
  let capture = self.range.as_ref()?;
  (capture.fixed_preparation && capture.phase == RangePhase::Sent && !capture.wire_recorded && !capture.wire_reserved.get()).then_some((capture.input, capture.sequence))
 }
 /// ⏳️ Whether the exact packet still awaits its host receipt.
 #[allow(dead_code)]
 pub fn range_awaits_host(&self) -> bool { self.range.as_ref().is_some_and(|capture| capture.phase == RangePhase::Sent) }
 /// 📤️ Produces one bounded outcome while retaining the checked-out source.
 #[allow(dead_code)]
 pub fn take_range_packet(&mut self, actor: u64) -> Result<Option<super::ShardOutcome>, ValueError> {
  let capture = self.range.as_mut().ok_or_else(|| mesh_refusal("original range Source is not checked out"))?;
  if capture.offset != RANGE_SOURCE_BYTES || capture.phase != RangePhase::Ready { return Ok(None); }
  let source = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("original range Effect source disappeared"))?;
  if RangeSource::from_effect(source)?.stamp() != capture.stamp { return Err(mesh_refusal("original range Effect source was replaced")); }
  let remaining = mesh_remaining(capture.policy, capture.spent)?;
  if remaining.maximum_items == 0 || remaining.maximum_copy_bytes < RANGE_SOURCE_BYTES || capture.work >= capture.fuel { return Ok(None); }
  let spent = capture.spent.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: RANGE_SOURCE_BYTES, ..Default::default() })?;
  let work = capture.work + 1;
  let mut policy = mesh_remaining(capture.policy, spent)?;
  if policy.maximum_items == 0 || policy.maximum_copy_bytes < size_of::<Option<RangeCapture>>() || capture.fuel - work == 0 { return Ok(None); }
  policy.maximum_items -= 1;
  policy.maximum_copy_bytes -= size_of::<Option<RangeCapture>>();
  capture.spent = spent;
  capture.work = work;
  capture.phase = capture.phase.send().map_err(|_| mesh_refusal("original range packet was already sent"))?;
  Ok(Some(super::ShardOutcome::OriginalRange { actor, input: capture.input, retained_policy: policy, work_fuel: capture.fuel - work - 1, deadline_us: capture.deadline_us, receiving_sequence: capture.sequence, source_spent: spent, source_work_units_spent: work, bytes: capture.bytes }))
 }
 /// 📩️ Accepts only the exact pending checkout and sequence; a refusal returns the original Effect untouched.
 #[allow(dead_code)]
 pub fn receive_range_progress(&mut self, input: RetainedTurnInput, sequence: u64, spent: RetainedCloneProgress, work: u64, accepted: bool) -> Result<(), ValueError> {
  let capture = self.range.as_mut().ok_or_else(|| mesh_refusal("original range receipt has no checkout"))?;
  if capture.input != input { return Err(mesh_refusal("original range receipt Source differs")); }
  let phase = capture.phase.receive(capture.sequence, sequence, accepted).map_err(|_| mesh_refusal("original range receipt sequence differs"))?;
  let mut offered = mesh_remaining(capture.policy, capture.spent)?;
  offered.maximum_items = offered.maximum_items.checked_sub(1).ok_or_else(|| mesh_refusal("original range receipt reserve missing"))?;
  offered.maximum_copy_bytes = offered.maximum_copy_bytes.checked_sub(size_of::<Option<RangeCapture>>()).ok_or_else(|| mesh_refusal("original range receipt reserve missing"))?;
  let mut offered_work = capture.fuel.checked_sub(capture.work).and_then(|remaining| remaining.checked_sub(1)).ok_or_else(|| mesh_refusal("original range receipt reserve missing"))?;
  if capture.wire_recorded {
   offered = mesh_remaining(offered, range_source::fixed_wire_reserve_demand())?;
   offered_work = offered_work.checked_sub(3).ok_or_else(|| mesh_refusal("fixed wire close work reserve missing"))?;
  }
  if !spent.fits(offered) || work > offered_work { return Err(mesh_refusal("original range receipt exceeds its offered loan")); }
  let mut total = capture.spent.checked_add(spent)?;
  let mut total_work = capture.work.checked_add(work).ok_or_else(|| mesh_refusal("original range receipt work overflow"))?;
  if !accepted && !capture.wire_recorded {
   total = total.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<RangeCapture>>(), ..Default::default() })?;
   total_work = total_work.checked_add(1).ok_or_else(|| mesh_refusal("original range refusal work overflow"))?;
  }
  if !total.fits(capture.policy) || total_work > capture.fuel { return Err(mesh_refusal("original range receipt exceeds its source loan")); }
  let fixed_refused = !accepted && capture.wire_recorded;
  let next = if accepted || fixed_refused { None } else { Some(capture.sequence.checked_add(1).ok_or_else(|| mesh_refusal("original range sequence exhausted"))?) };
  self.input.receive_guest_spent(input, total, total_work, ActorGuestPhase::Dispatched)?;
  if let Some(next) = next { self.range = None; self.range_sequence = next; self.range_refused = true; } else { self.range.as_mut().unwrap().phase = phase; if fixed_refused { self.range_refused = true; } }
  Ok(())
 }
 /// ♻️ Retires an accepted Effect in funded source turns before releasing the ordinary result.
 #[allow(dead_code)]
 pub fn close_accepted_range_step(&mut self, policy: RetainedCloneGrant) -> Result<bool, ValueError> {
  if !self.range.as_ref().is_some_and(|capture| capture.phase == RangePhase::Accepted) { return Err(mesh_refusal("original range was not accepted")); }
  let Some(input) = self.input.checkout_guest(policy)? else { return Ok(false) };
  let grant = self.input.guest_policy(input)?;
  let ran = if input.work.fuel == 0 { None } else { pumped(input.work.fuel, grant, |effect| self.close_range_in_effect(effect))? };
  let (result, work) = ran.unwrap_or((Ok((false, Default::default())), 0));
  let progress = match &result { Ok((_, progress)) => *progress, Err(error) => error.retained_progress() };
  self.input.receive_guest_spent(input, progress, work, ActorGuestPhase::Dispatched)?;
  result.map(|(complete, _)| complete)
 }
 fn close_range_in_effect(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
  let grant = effect.grant();
  let capture = self.range.as_mut().unwrap();
  if let Some(close) = capture.close.as_mut() {
   if !close.terminal_is_empty() {
    let demand = close.selected_demand(grant.maximum_copy_bytes)?;
    if !mesh_fits(grant, demand) { return Ok((false, Default::default())); }
    let mut child = effect.nested(RetainedCloneGrant { maximum_items: 1, ..grant });
    return match close.step(grant.maximum_copy_bytes, &mut child) { RetainedWorkPoll::Pending { .. } => Ok((false, Default::default())), RetainedWorkPoll::Complete(turn) => turn.result.map(|step| (false, step.progress())).map_err(OriginalRetirementFailure::into_value_error) };
   }
   let next = capture.sequence.checked_add(1).ok_or_else(|| mesh_refusal("original range sequence exhausted"))?;
   let copied = size_of::<Option<RangeCapture>>();
   if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || !effect.performed(1)? { return Ok((false, Default::default())); }
   capture.phase.retire().map_err(|_| mesh_refusal("original range retirement phase differs"))?;
   capture.close.take();
   self.range = None;
   self.range_sequence = next;
   return Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }));
  }
  let result = self.pending.as_mut().ok_or_else(|| mesh_refusal("original range source result disappeared"))?;
  let source = result.effects.get(capture.index).ok_or_else(|| mesh_refusal("original range Effect disappeared"))?;
  if RangeSource::from_effect(source)?.stamp() != capture.stamp { return Err(mesh_refusal("original range Effect source was replaced")); }
  let copied = (result.effects.len() - capture.index - 1).checked_mul(size_of::<Effect>()).ok_or_else(|| mesh_refusal("original range Effect relocation overflow"))?;
  if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied.checked_mul(2).ok_or_else(|| mesh_refusal("original range refusal relocation overflow"))? || !effect.performed(1)? { return Ok((false, Default::default())); }
  let item = result.effects.remove(capture.index);
  let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() };
  match ControlledRetirement::new(item) { Ok(close) => { *capture.close = Some(close); Ok((false, progress)) }, Err((error, item)) => { result.effects.insert(capture.index, item); Err(error.with_retained_progress(RetainedCloneProgress { copied_bytes: copied * 2, ..progress })) } }
 }
 /// 🚫 Returns an unpublished fixed capture and keeps its original Effect for normal continuation.
 #[cfg(any(test, feature = "testkit"))]
 pub fn refuse_unpublished_fixed_range(&mut self) -> Result<(), ValueError> {
  if let Some(capture) = self.range.as_ref() {
   if !matches!(capture.phase, RangePhase::Ready | RangePhase::Sent) || capture.wire_recorded || capture.wire_reserved.get() { return Err(mesh_refusal("fixed range already owns or published a wire")); }
   let effect = self.pending.as_ref().and_then(|result| result.effects.get(capture.index)).ok_or_else(|| mesh_refusal("unpublished fixed range Effect is absent"))?;
   if RangeSource::from_effect(effect)?.stamp() != capture.stamp { return Err(mesh_refusal("unpublished fixed range Effect changed")); }
   let next = capture.sequence.checked_add(1).ok_or_else(|| mesh_refusal("original range sequence exhausted"))?;
   let spent = capture.spent.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<RangeCapture>>(), ..Default::default() })?;
   let work = capture.work.checked_add(1).ok_or_else(|| mesh_refusal("original range close work overflow"))?;
   if !spent.fits(capture.policy) || work > capture.fuel { return Err(mesh_refusal("unpublished fixed range close exceeds its Source")); }
   self.input.receive_guest_spent(capture.input, spent, work, ActorGuestPhase::Dispatched)?;
   self.range = None;
   self.range_sequence = next;
  }
  self.range_refused = true;
  Ok(())
 }
 /// ♻️ Returns the same checkout and its exact actual work without removing the Effect.
 #[allow(dead_code)]
 pub(crate) fn close_range_capture(&mut self) -> Result<(), ValueError> {
  let Some(capture) = self.range.as_ref() else { return Ok(()) };
  if capture.phase != RangePhase::Ready { return Err(mesh_refusal("sent original range awaits its receipt")); }
  let spent = capture.spent.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<RangeCapture>>(), ..Default::default() })?;
  let work = capture.work.checked_add(1).ok_or_else(|| mesh_refusal("original range close work overflow"))?;
  if !spent.fits(capture.policy) || work > capture.fuel { return Err(mesh_refusal("original range close exceeds its held source loan")); }
  self.input.receive_guest_spent(capture.input, spent, work, ActorGuestPhase::Dispatched)?;
  self.range = None;
  Ok(())
 }
}

impl OriginalShardEvent{
 pub fn has_mesh_receiving(&self)->bool{self.mesh.is_some()||self.pending.as_ref().is_some_and(|result|result.effects.iter().any(|effect|matches!(effect,Effect::SendMessage{target:semio_framework::kernel::MessageEndpoint::Shell{..},payload, .. }if UiNativeMeshMessage::is_mesh_message(payload))))}
 pub fn mesh_awaits_host(&self)->bool{self.mesh.as_ref().is_some_and(|mesh|mesh.sent&&!mesh.accepted)}
 pub fn mesh_is_accepted(&self)->bool{self.mesh.as_ref().is_some_and(|mesh|mesh.accepted)}
 pub fn prepare_mesh_packet_step(&mut self,actor:u64,policy:RetainedCloneGrant,work_fuel:u64,deadline_us:u64,observed_now:Option<u64>)->Result<Option<super::ShardOutcome>,ValueError>{
  let issued=*self.input.issued_input().ok_or_else(||mesh_refusal("original mesh has no held issued input"))?;if deadline_us==0||deadline_us>issued.work.absolute_deadline_us{return Err(mesh_refusal("original mesh semantic deadline exceeds its immutable source"))}if observed_now.is_none_or(|now|now>=deadline_us){return Ok(None)}
  if self.mesh.is_none(){if self.input.work_units_spent()>=work_fuel{return Ok(None)}if issued.return_original(self.input.spent(),self.input.work_units_spent())?.remaining_fuel==0{return Ok(None)}let Some((index,payload))=self.pending.as_ref().and_then(|result|result.effects.iter().enumerate().find_map(|(index,effect)|match effect{Effect::SendMessage{target:semio_framework::kernel::MessageEndpoint::Shell{..},payload, .. }if UiNativeMeshMessage::is_mesh_message(payload)=>Some((index,payload)),_=>None}))else{return Ok(None)};if payload.len()!=UI_NATIVE_MESH_MESSAGE_BYTES{return Err(mesh_refusal("original mesh source fixed extent is malformed"))}let source=(payload.as_ptr()as usize,payload.len(),payload.capacity());let Some(input)=self.checkout_result_receiving(policy)?else{return Ok(None)};let policy=self.input.guest_policy(input)?;self.mesh=Some(OriginalShardMeshSending{input,policy,index,sequence:self.mesh_sequence,source,bytes:[0;UI_NATIVE_MESH_MESSAGE_BYTES],offset:0,spent:RetainedCloneProgress{copied_items:1,..Default::default()},work:1,fuel:work_fuel-self.input.work_units_spent(),sent:false,accepted:false,close:ManuallyDrop::new(None)});return Ok(None)}
  let mesh=self.mesh.as_mut().unwrap();if mesh.sent{return Ok(None)}let remaining=mesh_remaining(mesh.policy,mesh.spent)?;if remaining.maximum_items==0||remaining.maximum_depth==0||mesh.work>=mesh.fuel{return Ok(None)}let payload=match self.pending.as_ref().and_then(|result|result.effects.get(mesh.index)){Some(Effect::SendMessage{payload,..})=>payload,_=>return Err(mesh_refusal("original mesh Effect source changed before return"))};if (payload.as_ptr()as usize,payload.len(),payload.capacity())!=mesh.source{return Err(mesh_refusal("original mesh payload source was replaced"))}
  if mesh.offset<UI_NATIVE_MESH_MESSAGE_BYTES{let length=(UI_NATIVE_MESH_MESSAGE_BYTES-mesh.offset).min(64);if remaining.maximum_copy_bytes<length{return Ok(None)}mesh.bytes[mesh.offset..mesh.offset+length].copy_from_slice(&payload[mesh.offset..mesh.offset+length]);mesh.offset+=length;mesh.work+=1;mesh.spent=mesh.spent.checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:length,..Default::default()})?;return Ok(None)}
  if remaining.maximum_copy_bytes<UI_NATIVE_MESH_MESSAGE_BYTES{return Ok(None)}mesh.work+=1;mesh.spent=mesh.spent.checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:UI_NATIVE_MESH_MESSAGE_BYTES,..Default::default()})?;mesh.sent=true;Ok(Some(super::ShardOutcome::OriginalMesh{actor,input:mesh.input,retained_policy:mesh_remaining(mesh.policy,mesh.spent)?,work_fuel:mesh.fuel-mesh.work,deadline_us,receiving_sequence:mesh.sequence,source_spent:mesh.spent,source_work_units_spent:mesh.work,bytes:mesh.bytes}))
 }
 pub fn receive_mesh_progress(&mut self,input:RetainedTurnInput,sequence:u64,spent:RetainedCloneProgress,work:u64,accepted:bool)->Result<(),ValueError>{let mesh=self.mesh.as_mut().ok_or_else(||mesh_refusal("original mesh receiving has no stationary source"))?;if !mesh.sent||mesh.accepted||mesh.input!=input||mesh.sequence!=sequence{return Err(mesh_refusal("original mesh receive delta differs from its exclusive checkout and sequence"))}let total=mesh.spent.checked_add(spent)?;let work=mesh.work.checked_add(work).ok_or_else(||mesh_refusal("original mesh receive actual work overflow"))?;self.input.receive_guest_spent(input,total,work,ActorGuestPhase::Dispatched)?;if work>mesh.fuel{return Err(mesh_refusal("original mesh receive actual work exceeds its held business loan"))}if !accepted{return Err(mesh_refusal("original mesh destination refused its whole pending source"))}mesh.accepted=true;Ok(())}
 pub fn close_mesh_effect_step(&mut self,policy:RetainedCloneGrant)->Result<bool,ValueError>{
  if !self.mesh_is_accepted(){return Err(mesh_refusal("original mesh source cannot retire before funded receiving handoff"))}
  let Some(input)=self.input.checkout_guest(policy)?else{return Ok(false)};let grant=self.input.guest_policy(input)?;
  let ran=if input.work.fuel==0{None}else{pumped(input.work.fuel,grant,|effect|self.close_mesh_in_effect(effect))?};
  let(result,work)=ran.unwrap_or((Ok((false,Default::default())),0));
  let progress=match &result{Ok((_,progress))=>*progress,Err(error)=>error.retained_progress()};
  self.input.receive_guest_spent(input,progress,work,ActorGuestPhase::Dispatched)?;result.map(|(complete,_)|complete)
 }
 fn close_mesh_in_effect(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{
  let grant=effect.grant();let mesh=self.mesh.as_mut().unwrap();
  if let Some(close)=mesh.close.as_mut(){
   if !close.terminal_is_empty(){let demand=close.selected_demand(grant.maximum_copy_bytes)?;if !mesh_fits(grant,demand){return Ok((false,Default::default()))}let mut child=effect.nested(RetainedCloneGrant{maximum_items:1,..grant});return match close.step(grant.maximum_copy_bytes,&mut child){RetainedWorkPoll::Pending{..}=>Ok((false,Default::default())),RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|(false,step.progress())).map_err(OriginalRetirementFailure::into_value_error)}}
   if grant.maximum_items==0||grant.maximum_depth==0||!effect.performed(1)?{return Ok((false,Default::default()))}
   mesh.close.take();self.mesh=None;self.mesh_sequence=self.mesh_sequence.checked_add(1).ok_or_else(||mesh_refusal("original mesh transport sequence exhausted"))?;return Ok((true,RetainedCloneProgress{copied_items:1,..Default::default()}))
  }
  let result=self.pending.as_mut().unwrap();let copied=(result.effects.len()-mesh.index-1).checked_mul(size_of::<Effect>()).ok_or_else(||mesh_refusal("original mesh Effect relocation extent overflow"))?;
  if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copied.checked_mul(2).ok_or_else(||mesh_refusal("original mesh refused relocation extent overflow"))?||!effect.performed(1)?{return Ok((false,Default::default()))}
  let item=result.effects.remove(mesh.index);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()};
  match ControlledRetirement::new(item){Ok(close)=>{*mesh.close=Some(close);Ok((false,progress))},Err((error,item))=>{result.effects.insert(mesh.index,item);Err(error.with_retained_progress(RetainedCloneProgress{copied_bytes:copied*2,..progress}))}}
 }
}
fn mesh_refusal(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn mesh_remaining(grant:RetainedCloneGrant,spent:RetainedCloneProgress)->Result<RetainedCloneGrant,ValueError>{if !spent.fits(grant){return Err(mesh_refusal("original mesh source exceeds its held loan"))}Ok(RetainedCloneGrant{maximum_items:grant.maximum_items-spent.copied_items,maximum_copy_bytes:grant.maximum_copy_bytes-spent.copied_bytes,maximum_capacity_bytes:grant.maximum_capacity_bytes-spent.retained_capacity_bytes,maximum_release_bytes:grant.maximum_release_bytes-spent.released_bytes,maximum_depth:grant.maximum_depth})}
fn mesh_fits(grant:RetainedCloneGrant,demand:semio_framework_value::RetirementDemand)->bool{grant.maximum_items!=0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}

/// 🪙️ Runs one owner-less shard close step inside one host-funded retirement turn; an unadmitted quote keeps every owner intact and reports no work.
fn pumped<R>(fuel:u64,grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u64)>,ValueError>{
 Ok(OriginalRetirementPump::new().turn(fuel,u64::MAX,||Some(0),grant)?.with_effect(run)?.map(|(output,work)|(output,u64::try_from(work).unwrap_or(u64::MAX))))
}

impl OriginalShardEvent {
 /// 🎟️ Borrows the exact issued source token.
 pub fn issued_input(&self)->Option<&RetainedTurnInput>{self.input.issued_input()}
 /// ⛽️ Reports the original actor work already settled.
 pub fn work_units_spent(&self)->u64{self.input.work_units_spent()}
 /// 🚫️ Borrows the original refused guest return.
 pub fn refused_receipt(&self)->Option<&semio_framework_actor::OriginalActorGuestReturn>{self.input.refused_receipt()}
 /// 🔖️ Reads the retained guest phase.
 pub fn phase(&self)->ActorGuestPhase{self.input.phase()}
 /// 🧷️ Checks out the original guest input under the bounded policy.
 pub fn checkout_guest(&mut self,policy:RetainedCloneGrant)->Result<Option<RetainedTurnInput>,ValueError>{self.input.checkout_guest(policy)}
 /// 📏️ Reads the policy for the exact checked-out input.
 pub fn guest_policy(&self,input:RetainedTurnInput)->Result<RetainedCloneGrant,ValueError>{self.input.guest_policy(input)}
 /// 🎭️ Borrows the original Event only for its checked-out guest.
 pub fn original_mut_for_guest(&mut self,input:RetainedTurnInput)->Result<&mut Event,ValueError>{self.input.original_mut_for_guest(input)}
 /// 🧾️ Settles the exact checked-out guest receipt.
 pub fn receive_dispatched(&mut self,input:RetainedTurnInput,spent:RetainedCloneProgress,work:u64)->Result<(),ValueError>{self.input.receive_guest_spent(input,spent,work,ActorGuestPhase::Dispatched)}
 /// ↩️ Returns the original actor turn once its guest is settled.
 pub fn return_actor_turn(&mut self)->Result<RetainedTurnReceipt,ValueError>{self.input.return_actor_turn()}
 /// 🏭️ Admits the resident actor Event through its original identity.
 pub async fn admit_actor(&mut self,identity:&mut crate::identity::OriginalShardIdentity,runtime:&semio_plugin_host_guest_runtime::GuestRuntimes,instance:&mut semio_plugin_host_guest_runtime::GuestInstance,budget:semio_framework::kernel::Budget,policy:RetainedCloneGrant)->Result<Option<crate::identity::OriginalShardActorAdmission>,ValueError>{identity.admit_actor_original(runtime,instance,&mut self.input,budget,policy).await}
 /// 🧳️ Retains the exact owners of a refused local range copy.
 #[cfg(any(test,feature="testkit"))]
 pub fn retain_copy_failure(&mut self,copy:Option<range_source::OriginRangeCopy>,receipt:Option<range_source::OriginRangeCopyReceipt>,packet:super::ShardOutcome){self.range_copy=copy;self.range_copy_receipt=receipt;*self.range_packet=Some(packet)}
 /// 🧾️ Retains the exact receipt and packet after rejected settlement.
 #[cfg(any(test,feature="testkit"))]
 pub fn retain_copy_receipt_failure(&mut self,receipt:Option<range_source::OriginRangeCopyReceipt>,packet:super::ShardOutcome){self.range_copy_receipt=receipt;*self.range_packet=Some(packet)}
 /// 📦️ Retains the exact wire and packet after refused publication.
 #[cfg(any(test,feature="testkit"))]
 pub fn retain_wire_failure(&mut self,wire:Vec<u8>,packet:super::ShardOutcome){*self.range_wire=Some(wire);*self.range_packet=Some(packet)}
}

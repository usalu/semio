//! 🎬️ Owned JSON capture and semantic proof for a spatial archive import.
use super::{receiving::SpatialJsonPreparation, validation::SpatialModelspaceValidation, SpatialModelspaceWire};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_job_native_decode::{OriginalNativeDecodeOutcome, OriginalNativeDecodePolicy};
use semio_framework_pack_json::JsonReadLimits;
use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose, OriginalJsonOutputOutcome};
use semio_framework_value::{retained_clone::RetainedCloneStep, retirement::controlled::ControlledRetirement, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::{size_of, size_of_val, ManuallyDrop};

fn invalid(message: &'static str)->OriginalTurnFailure{ValueError::literal(ValueRefusalKind::InvariantViolated,message).into()}
fn paid(cx:&mut StepContext<'_>,bytes:usize,retiring:bool)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||cx.fuel_remaining()==0||grant.maximum_depth==0||!progress.fits(grant){return Ok(false)}cx.retained_progress().checked_add(progress)?;cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(true)}

fn receipt_loan(cx:&mut StepContext<'_>)->Result<Option<RetainedCloneGrant>,OriginalTurnFailure>{let bytes=size_of::<Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>();let grant=cx.retained_grant();if cx.retirement_should_yield()||cx.fuel_remaining()<2||grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(None)}let current=cx.retained_progress();current.checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;let loan=RetainedCloneGrant{maximum_items:(grant.maximum_items-1).min(usize::MAX-current.copied_items-1),maximum_copy_bytes:(grant.maximum_copy_bytes-bytes).min(usize::MAX-current.copied_bytes-bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.min(usize::MAX-current.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.min(usize::MAX-current.released_bytes),..grant};cx.consume_fuel(1);Ok(Some(loan))}
fn receipt_post(cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>(),..Default::default()})?;Ok(())}

/// 📏️ Checks the inclusive recursive archive roster limit without overflow.
pub fn archive_member_count_allowed(models:usize,breps:usize)->bool{models.checked_add(breps).is_some_and(|count|count<=semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS)}

/// 🧳️ Holds the exact source, typed wire, decoder receipts and proof at a stable owner address.
pub struct SpatialOwnedInput{
 binding:OriginalSourceBinding,decoder:SpatialJsonPreparation,source:(usize,usize),witness:(u64,u64),wire:ManuallyDrop<Option<SpatialModelspaceWire>>,
 outcome:ManuallyDrop<Option<ControlledRetirement<OriginalJsonOutputOutcome>>>,settlement:ManuallyDrop<Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>,
 wire_close:ManuallyDrop<Option<ControlledRetirement<SpatialModelspaceWire>>>,validation:Option<SpatialModelspaceValidation>,closing:bool,
}
impl SpatialOwnedInput{
 /// 🌱️ Binds an existing byte range without allocating or borrowing it across turns.
 pub fn new(bytes:&[u8],witness:(u64,u64),policy:OriginalNativeDecodePolicy,limits:JsonReadLimits,cx:&StepContext<'_>)->Self{Self{binding:OriginalSourceBinding::borrow(cx),decoder:SpatialJsonPreparation::new(bytes,policy,limits),source:(bytes.as_ptr() as usize,bytes.len()),witness,wire:ManuallyDrop::new(None),outcome:ManuallyDrop::new(None),settlement:ManuallyDrop::new(None),wire_close:ManuallyDrop::new(None),validation:None,closing:false}}
 fn validate(&self,witness:(u64,u64),cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.binding.matches(cx)||self.witness!=witness||self.closing{return Err(invalid("spatial input changed its original source or mounted target"))}Ok(())}
 /// ⏭️ Captures JSON receipts and advances the semantic proof without replacing an owner.
 pub fn advance(&mut self,bytes:&[u8],witness:(u64,u64),cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(witness,cx)?;if self.source!=(bytes.as_ptr() as usize,bytes.len()){return Err(invalid("spatial input changed its original byte allocation"))}
  if let Some(outcome)=self.outcome.as_ref().and_then(ControlledRetirement::original){if outcome.value.is_err()||outcome.receiving_refusal.is_some(){return Err(invalid("spatial JSON source refused its typed capture"))}if !paid(cx,size_of::<Option<ControlledRetirement<OriginalJsonOutputOutcome>>>(),true)?{return Ok(false)}self.outcome.as_mut().and_then(ControlledRetirement::original_slot_mut).expect("successful receipt has no retirement cursor").take();self.outcome.take();return Ok(false)}
  if self.wire.is_none(){
   let reserve=size_of::<Option<ControlledRetirement<OriginalJsonOutputOutcome>>>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()<2||grant.maximum_items<2||grant.maximum_copy_bytes<reserve||grant.maximum_depth==0{return Ok(false)}
   let current=cx.retained_progress();current.checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:reserve,..Default::default()})?;
   let loan=RetainedCloneGrant{maximum_items:(grant.maximum_items-1).min(usize::MAX-current.copied_items-1),maximum_copy_bytes:(grant.maximum_copy_bytes-reserve).min(usize::MAX-current.copied_bytes-reserve),maximum_capacity_bytes:grant.maximum_capacity_bytes.min(usize::MAX-current.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.min(usize::MAX-current.released_bytes),..grant};
   let mut captured=false;cx.consume_fuel(1);let result=cx.with_retained_loan(loan,|cx|{if let Some(received)=self.decoder.advance(bytes,&mut self.wire,cx)?{*self.outcome=Some(ControlledRetirement::retain(received));captured=true}Ok(())});
   if captured{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:reserve,..Default::default()})?;}result?;return Ok(false)
  }
  let wire=self.wire.as_ref().expect("captured wire remains in its stable owner");
  if !archive_member_count_allowed(wire.models.len(),wire.breps.len()){return Err(invalid("spatial input exceeds its archive member limit"))}
  if self.validation.is_none(){if !paid(cx,size_of::<Option<SpatialModelspaceValidation>>(),false)?{return Ok(false)}self.validation=Some(SpatialModelspaceValidation::new(wire,cx));return Ok(false)}
  let proof=self.validation.as_mut().expect("validation is retained");if !proof.matches_completed(wire,cx){proof.advance(wire,cx)?;return Ok(false)}Ok(true)
 }
 /// 🪪️ Borrows the same validated wire and proof for subsequent funded assembly.
 pub fn completed(&self,cx:&StepContext<'_>)->Option<(&SpatialModelspaceWire,&SpatialModelspaceValidation)>{let wire=self.wire.as_ref()?;let proof=self.validation.as_ref()?;proof.matches_completed(wire,cx).then_some((wire,proof))}
 /// 📏️ Quotes the selected original close action and its captured receipt.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let fixed=|bytes|RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
  let add=|mut demand:RetirementDemand,bytes:usize|->Result<RetirementDemand,ValueError>{demand.copy_bytes=demand.copy_bytes.checked_add(bytes).ok_or_else(||ValueError::invariant("spatial input close quote overflow"))?;demand.depth=demand.depth.max(1);Ok(demand)};
  if !self.closing{return Ok(fixed(size_of::<bool>()))}
  if let Some(proof)=self.validation.as_ref(){return if proof.terminal_is_empty(){Ok(fixed(size_of::<Option<SpatialModelspaceValidation>>()))}else{proof.close_demands(body)}}
  if let Some(settlement)=self.settlement.as_ref(){return if settlement.terminal_is_empty(){Ok(fixed(size_of_val(&self.settlement)))}else{settlement.next_demand(body)}}
  if self.outcome.as_ref().and_then(ControlledRetirement::original).is_some_and(|outcome|outcome.value.is_ok()&&outcome.receiving_refusal.is_none()){return Ok(fixed(size_of_val(&self.outcome)))}
  let reserve=size_of::<Option<ControlledRetirement<OriginalNativeDecodeOutcome<RetainedCloneStep>>>>();
  if self.decoder.pending(){return add(self.decoder.close_demands(body.saturating_sub(reserve))?,reserve)}
  if let Some(outcome)=self.outcome.as_ref(){return if outcome.terminal_is_empty(){Ok(fixed(size_of_val(&self.outcome)))}else{add(self.decoder.close_owned_demands(outcome,body.saturating_sub(reserve))?,reserve)}}
  if self.wire.is_some()&&self.wire_close.is_none(){return Ok(fixed(size_of::<Option<ControlledRetirement<SpatialModelspaceWire>>>()))}
  if let Some(close)=self.wire_close.as_ref(){return if close.terminal_is_empty(){Ok(fixed(size_of_val(&self.wire_close)))}else{add(self.decoder.close_owned_demands(close,body.saturating_sub(reserve))?,reserve)}}
  if !self.decoder.terminal_is_empty(){return add(self.decoder.close_demands(body.saturating_sub(reserve))?,reserve)}
  Ok(Default::default())
 }
 /// 🧹️ Returns receipts, typed input and decoder on the original retirement source.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.binding.matches(cx){return Err(invalid("spatial input close changed its original source"))}if !self.closing{if !paid(cx,size_of::<bool>(),true)?{return Ok(false)}self.closing=true;return Ok(false)}
  if let Some(proof)=self.validation.as_mut(){if !proof.terminal_is_empty(){proof.close_step(cx)?;return Ok(false)}if !paid(cx,size_of::<Option<SpatialModelspaceValidation>>(),true)?{return Ok(false)}self.validation.take();return Ok(false)}
  if let Some(settlement)=self.settlement.as_mut(){if !settlement.terminal_is_empty(){let grant=cx.retained_grant();if let Some((poll,_))=cx.with_original_effect(grant,|_,effect|settlement.step(grant.maximum_copy_bytes,effect))?{let outcome=match poll{RetainedWorkPoll::Complete(outcome)=>outcome,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};semio_framework_job::receive_original_retained_work(cx,outcome)?;}return Ok(false)}if !paid(cx,size_of_val(&self.settlement),true)?{return Ok(false)}self.settlement.take();return Ok(false)}
  if self.outcome.as_ref().and_then(ControlledRetirement::original).is_some_and(|outcome|outcome.value.is_ok()&&outcome.receiving_refusal.is_none()){if !paid(cx,size_of_val(&self.outcome),true)?{return Ok(false)}self.outcome.as_mut().and_then(ControlledRetirement::original_slot_mut).expect("successful receipt has no retirement cursor").take();self.outcome.take();return Ok(false)}
  if self.decoder.pending(){let Some(loan)=receipt_loan(cx)?else{return Ok(false)};let mut captured=false;let result=cx.with_retained_loan(loan,|cx|{if let OriginalJsonOutputClose::Producer(Some(result))=self.decoder.close_step(cx)?{*self.settlement=Some(ControlledRetirement::retain(result));captured=true}Ok(())});if captured{receipt_post(cx)?;}result?;return Ok(false)}
  if let Some(outcome)=self.outcome.as_mut(){if outcome.terminal_is_empty(){if !paid(cx,size_of_val(&self.outcome),true)?{return Ok(false)}self.outcome.take();return Ok(false)}let Some(loan)=receipt_loan(cx)?else{return Ok(false)};let mut captured=false;let result=cx.with_retained_loan(loan,|cx|{if let Some(result)=self.decoder.close_owned_step(outcome,cx)?{*self.settlement=Some(ControlledRetirement::retain(result));captured=true}Ok(())});if captured{receipt_post(cx)?;}result?;return Ok(false)}
  if self.wire.is_some()&&self.wire_close.is_none(){if !paid(cx,size_of::<Option<ControlledRetirement<SpatialModelspaceWire>>>(),true)?{return Ok(false)}*self.wire_close=Some(ControlledRetirement::retain(self.wire.take().expect("wire is retained")));return Ok(false)}
  if let Some(close)=self.wire_close.as_mut(){if close.terminal_is_empty(){if !paid(cx,size_of_val(&self.wire_close),true)?{return Ok(false)}self.wire_close.take();return Ok(false)}let Some(loan)=receipt_loan(cx)?else{return Ok(false)};let mut captured=false;let result=cx.with_retained_loan(loan,|cx|{if let Some(result)=self.decoder.close_owned_step(close,cx)?{*self.settlement=Some(ControlledRetirement::retain(result));captured=true}Ok(())});if captured{receipt_post(cx)?;}result?;return Ok(false)}
  if !self.decoder.terminal_is_empty(){let Some(loan)=receipt_loan(cx)?else{return Ok(false)};let mut captured=false;let result=cx.with_retained_loan(loan,|cx|{if let OriginalJsonOutputClose::Producer(Some(result))=self.decoder.close_step(cx)?{*self.settlement=Some(ControlledRetirement::retain(result));captured=true}Ok(())});if captured{receipt_post(cx)?;}result?;return Ok(false)}Ok(true)
 }
 /// 🪫️ Reports whether all owned input allocations have returned.
 pub fn terminal_is_empty(&self)->bool{self.validation.is_none()&&self.outcome.is_none()&&self.settlement.is_none()&&self.wire.is_none()&&self.wire_close.is_none()&&self.decoder.terminal_is_empty()}
}
impl Drop for SpatialOwnedInput{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"spatial input requires its paid original close")}}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

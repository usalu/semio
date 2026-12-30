//! 🧳️ Experimental funded projection of an original natural Layout source.
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_effect_step, receive_original_retained_work};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, paged::PagedBytes, retained_clone::{RetainedCloneClose, RetainedCloneRef, RetainedCloneSource, RetainedCloneSourceAdmission}};
use source_reader::NaturalPagedRead;
use semio_framework_value::{RetainedAllocationEffect, retirement::controlled::ControlledRetirement, retained_clone::retained_clone_grant_admits};
use semio_framework_job::OriginalSourceBinding;
type Input<const K: usize> = ControlledRetirement<PagedBytes<K>>;
pub type NaturalFilePagedSource = ControlledRetirement<PagedBytes<N>>;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/📖️source-reader.rs"]
pub mod source_reader;
fn validate_source(binding: OriginalSourceBinding,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if !binding.matches(cx){return Err(ValueError::invariant("source authority changed").into())}Ok(())}
fn run<R>(cx:&mut StepContext<'_>,step:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(R,RetainedCloneProgress),ValueError>)->Result<Option<R>,OriginalTurnFailure>{if cx.is_cancelled()||cx.should_yield(){return Ok(None)}let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|step(effect))? else{return Ok(None)};cx.consume_fuel(u64::try_from(work).map_err(|_|ValueError::invariant("work overflow"))?);let(value,progress)=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(Some(value))}
fn copy_demand<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn paid(effect:&mut RetainedAllocationEffect<'_>,demand:RetirementDemand,work:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),demand)&&effect.remaining_work_units()?>=work&&effect.performed(work)?)}
fn moved(demand:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}
use std::mem::size_of;
const N: usize = 512 * 1024 * 1024;
type Bytes = PagedBytes<N>;
type Admission = RetainedCloneSourceAdmission<Bytes, Bytes>;

fn paid_turn(cx:&mut StepContext<'_>,bytes:usize,retiring:bool)->Result<bool,OriginalTurnFailure>{
 let grant=cx.retained_grant();let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
 if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()}) || cx.fuel_remaining()==0 || grant.maximum_depth==0 || !progress.fits(grant){return Ok(false)}
 cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(true)
}
/// 🪢️ Owns the exact paged source and produces a retained borrow without copying file bytes.
#[derive(Default)]
pub struct LayoutPagedProjection {
 reader:Option<NaturalPagedRead<N>>,raw:Option<NaturalFilePagedSource>,admission:Option<Admission>,source:Option<RetainedCloneSource<Bytes>>,returned:Option<(Bytes,())>,retirement:RetainedCloneClose,closing:bool,
}
impl LayoutPagedProjection {
 /// ⏩️ Moves the original source through paid reader and clone-source admission.
 pub fn step(&mut self,input:&mut Option<NaturalFilePagedSource>,maximum:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.closing{return Err(ValueError::invariant("paged projection is closing").into())}
  if self.source.is_some() && self.admission.is_none(){return Ok(true)}
  if self.reader.is_none() && self.raw.is_none() && self.admission.is_none() && self.source.is_none(){
   let length=input.as_ref().and_then(|owner|owner.original()).ok_or_else(||ValueError::invariant("paged source absent"))?.len();
   if length>maximum{return Err(ValueError::invariant("paged source exceeds maximum").into())}
   NaturalPagedRead::admit(input,&mut self.reader,cx)?;return Ok(false)
  }
  if let Some(reader)=self.reader.as_mut(){
   if self.raw.is_none(){reader.return_source(&mut self.raw,cx)?;return Ok(false)}
   if !paid_turn(cx,size_of::<Option<NaturalPagedRead<N>>>(),false)?{return Ok(false)}
   self.reader=None;return Ok(false)
  }
  if self.admission.is_none() && self.source.is_none(){
   if !self.raw.as_ref().is_some_and(|owner|owner.original_is_untouched()){return Err(ValueError::invariant("paged source is not transferable").into())}
   if !paid_turn(cx,size_of::<Option<Admission>>()+size_of::<Bytes>(),false)?{return Ok(false)}
   let bytes=self.raw.as_mut().and_then(|owner|owner.take_original()).ok_or_else(||ValueError::invariant("paged original handoff failed"))?;
   self.admission=Some(RetainedCloneSource::admission_owned(bytes,()));return Ok(false)
  }
  if let Some(admission)=self.admission.as_mut(){
   if admission.terminal_is_empty(){if !paid_turn(cx,size_of::<Option<Admission>>(),false)?{return Ok(false)}self.admission=None;return Ok(self.source.is_some())}
   let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|match admission.phase(){"projectionStart"=>admission.project_owned(effect),"ready"=>admission.take_output(&mut self.source,effect),_=>admission.advance(effect)})? else{return Ok(false)};
   receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result,work})?;return Ok(false)
  }
  Ok(false)
 }
 /// 🔍️ Borrows the genuine retained original while this owner remains alive.
 pub fn borrow(&self)->Result<RetainedCloneRef<'_,Bytes>,ValueError>{self.source.as_ref().ok_or_else(||ValueError::invariant("paged projection is not ready"))?.try_borrow()}
 /// ♻️ Requests cancellation or final retirement.
 pub fn begin_close(&mut self){self.closing=true}
 /// 🧹️ Retires one bounded owner; caller must close every consumer before this source.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.closing{return Err(ValueError::invariant("paged projection is not closing").into())}
  let body=cx.retained_grant().maximum_copy_bytes;
  if let Some(reader)=self.reader.as_mut(){if self.raw.is_none(){reader.return_source(&mut self.raw,cx)?;return Ok(false)}if !paid_turn(cx,size_of::<Option<NaturalPagedRead<N>>>(),true)?{return Ok(false)}self.reader=None;return Ok(false)}
  if let Some(admission)=self.admission.as_mut(){
   if !admission.terminal_is_empty(){if admission.phase()=="ready"{let demand=admission.take_output_demand();close_original_effect_step(cx,demand,|effect|RetainedWorkPoll::Complete(admission.take_output(&mut self.source,effect)))?;}else{let demand=admission.next_return_demand()?;close_original_effect_step(cx,demand,|effect|RetainedWorkPoll::Complete(admission.return_inputs(&mut self.returned,effect)))?;}return Ok(false)}
   if !paid_turn(cx,size_of::<Option<Admission>>(),true)?{return Ok(false)}self.admission=None;return Ok(false)
  }
  if let Some(source)=self.source.as_mut(){
   if !source.terminal_is_empty(){close_original_effect_step(cx,source.next_close_demand(body)?,|effect|source.close_step(body,effect))?;return Ok(false)}
   if !paid_turn(cx,size_of::<Option<RetainedCloneSource<Bytes>>>(),true)?{return Ok(false)}self.source=None;return Ok(false)
  }
  if self.returned.is_some()||!self.retirement.is_empty(){let demand=self.retirement.next_owner_demands::<(Bytes,())>(self.returned.is_some(),&None,body)?;close_original_effect_step(cx,demand,|effect|if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.returned,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into)})}else{self.retirement.step_granted(body,effect)})?;return Ok(false)}
  if let Some(raw)=self.raw.as_mut(){if !raw.terminal_is_empty(){close_original_effect_step(cx,raw.next_demand(body)?,|effect|raw.step(body,effect))?;return Ok(false)}if !paid_turn(cx,size_of::<Option<NaturalFilePagedSource>>(),true)?{return Ok(false)}self.raw=None;}
  Ok(self.terminal_is_empty())
 }
 /// 📏️ Quotes the next original source-retirement action.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.reader.is_some(){return Ok(if self.raw.is_none(){copy_demand::<(Option<NaturalFilePagedSource>,Option<NaturalFilePagedSource>)>()}else{copy_demand::<Option<NaturalPagedRead<N>>>()})}
  if let Some(admission)=self.admission.as_ref(){return if admission.terminal_is_empty(){Ok(copy_demand::<Option<Admission>>())}else if admission.phase()=="ready"{Ok(admission.take_output_demand())}else{admission.next_return_demand()}}
  if let Some(source)=self.source.as_ref(){return if source.terminal_is_empty(){Ok(copy_demand::<Option<RetainedCloneSource<Bytes>>>())}else{source.next_close_demand(body)}}
  if self.returned.is_some()||!self.retirement.is_empty(){return self.retirement.next_owner_demands::<(Bytes,())>(self.returned.is_some(),&None,body)}
  if let Some(raw)=self.raw.as_ref(){return if raw.terminal_is_empty(){Ok(copy_demand::<Option<NaturalFilePagedSource>>())}else{raw.next_demand(body)}}
  Ok(Default::default())
 }
 /// ✅️ Every owned source frontier is retired.
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.reader.is_none()&&self.raw.is_none()&&self.admission.is_none()&&self.source.is_none()&&self.returned.is_none()&&self.retirement.is_empty()}
}
impl Drop for LayoutPagedProjection {fn drop(&mut self){assert!(std::thread::panicking()||self.reader.is_none()&&self.raw.is_none()&&self.admission.is_none()&&self.source.is_none()&&self.returned.is_none()&&self.retirement.is_empty(),"paged projection requires funded closure")}}

/// 📦️ Connects the genuine paged projection to the funded contiguous receiver input.
pub struct LayoutPagedCopy { projection: LayoutPagedProjection, copy: semio_framework_value::paged::PaidPagedBytesCopy, maximum:usize, closing: bool, copy_close_started:bool }
impl LayoutPagedCopy {
 /// 🌱️ Constructs the bounded copy owner.
 pub fn new(maximum:usize)->Self{Self{projection:LayoutPagedProjection::default(),copy:semio_framework_value::paged::PaidPagedBytesCopy::new(maximum),maximum,closing:false,copy_close_started:false}}
 /// 📏️ Reports bytes actually copied from the original source.
 pub fn copied_bytes(&self)->usize{self.copy.copied_bytes()}
 /// ⏩️ Advances genuine source admission or one funded copy action.
 pub fn step(&mut self,input:&mut Option<NaturalFilePagedSource>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.closing{return Err(ValueError::invariant("paged Layout copy is closing").into())}
  if !self.projection.step(input,self.maximum,cx)?{return Ok(false)}
  if self.copy.is_complete(){return Ok(true)}
  let source=self.projection.borrow()?;let grant=cx.retained_grant();
  let Some((turn,work))=cx.with_original_source_effect(grant,|_,effect|self.copy.advance(source,effect))? else{return Ok(false)};
  receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result,work})?;Ok(self.copy.is_complete())
 }
 /// 🎁️ Hands the complete Vec to an empty receiver slot under the original Source.
 pub fn take(&mut self,output:&mut Option<Vec<u8>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let demand=self.copy.take_demand()?;if cx.is_cancelled()||cx.should_yield()||!semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false)}
  let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_source_effect(grant,|_,effect|self.copy.take(output,effect))? else{return Ok(false)};
  receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result,work})?;if output.is_some(){self.copy_close_started=true}Ok(output.is_some())
 }
 /// ♻️ Requests cancellation or final retirement.
 pub fn begin_close(&mut self){self.closing=true}
 /// 🧹️ Retires the copy before the borrowed original source.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.closing{return Err(ValueError::invariant("paged Layout copy is not closing").into())}
  if !self.copy.terminal_is_empty(){
   let body=cx.retained_grant().maximum_copy_bytes;
   if self.copy_close_started{let demand=self.copy.close_demand(body)?;semio_framework_job::close_original_source_effect_step(cx,demand,|effect|self.copy.close_step(body,effect))?;return Ok(false)}
   let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};
   let step=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|{RetainedWorkPoll::Complete(self.copy.begin_close(effect))})?;
   if step.progress().copied_items != 0 {self.copy_close_started=true}return Ok(false)
  }
  self.projection.begin_close();self.projection.close_step(cx)
 }
 /// 📏️ Quotes the next bounded copy or original source retirement.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.copy.terminal_is_empty(){return if self.copy_close_started{self.copy.close_demand(body)}else{Ok(copy_demand::<bool>())}}
  self.projection.close_demand(body)
 }
 /// ✅️ No copy or original source remains.
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.copy.terminal_is_empty()&&self.projection.terminal_is_empty()}
}

#[cfg(test)] mod tests {
 use super::*;
 use semio_framework_job::{default_now_us,Generation,OperationId,OriginalJobFixtureCaller};
 use semio_framework_value::{RetainedCloneGrant,retirement::controlled::ControlledRetirement};
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
 #[test] fn transfers_the_original_without_copy_and_retires_at_every_cut(){
  let input=vec![42u8;50000];
  for cut in [0,1,2,3,7,usize::MAX]{
   let bytes=Bytes::try_from_slice(&input).unwrap();let address=bytes.retained_bytes().contiguous_at(0).unwrap().as_ptr();let mut original=Some(ControlledRetirement::retain(bytes));
   let mut caller=OriginalJobFixtureCaller::admit(OperationId(991),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut owner=LayoutPagedProjection::default();let mut turns=0;
   while turns<cut {if caller.turn(grant(),|cx|owner.step(&mut original,2*1024*1024,cx)).unwrap(){break}turns+=1;assert!(turns<10000)}
   if cut==usize::MAX{assert!(turns>1);assert_eq!(owner.borrow().unwrap().get().retained_bytes().contiguous_at(0).unwrap().as_ptr(),address)}
   if cut!=usize::MAX{caller.cancel().cancel_now()}
   owner.begin_close();for _ in 0..10000{if owner.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|owner.close_step(cx))).unwrap();}assert!(owner.terminal_is_empty());
   if let Some(mut pending)=original.take(){for _ in 0..10000{if pending.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;close_original_effect_step(cx,pending.next_demand(body)?,|effect|pending.step(body,effect))?;Ok(())})).unwrap()}assert!(pending.terminal_is_empty())}caller.retire(grant());
  }
 }
 #[test] fn paid_copy_moves_exact_bytes_and_closes_source(){
  let input=vec![42u8;50000];
  for cut in [0,1,5,usize::MAX]{
   let mut original=Some(ControlledRetirement::retain(Bytes::try_from_slice(&input).unwrap()));
   let mut caller=OriginalJobFixtureCaller::admit(OperationId(992),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut owner=LayoutPagedCopy::new(2*1024*1024);let mut turns=0;
   while turns<cut {if caller.turn(grant(),|cx|owner.step(&mut original,cx)).unwrap(){break}turns+=1;assert!(turns<100000)}
   if cut==usize::MAX{assert!(turns>1);assert_eq!(owner.copied_bytes(),input.len());let mut output=None;for _ in 0..1000{if output.is_some(){break}caller.turn(grant(),|cx|owner.take(&mut output,cx)).unwrap();}assert_eq!(output.as_deref(),Some(input.as_slice()));let mut handed=ControlledRetirement::new(output.take().unwrap()).unwrap_or_else(|_|panic!("handoff retirement"));for _ in 0..10000{if handed.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;close_original_effect_step(cx,handed.next_demand(body)?,|effect|handed.step(body,effect))?;Ok(())})).unwrap()}assert!(handed.terminal_is_empty());}
   else{caller.cancel().cancel_now()}
   owner.begin_close();for _ in 0..100000{if owner.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|owner.close_step(cx))).unwrap();}assert!(owner.terminal_is_empty());
   if let Some(mut pending)=original.take(){for _ in 0..10000{if pending.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;close_original_effect_step(cx,pending.next_demand(body)?,|effect|pending.step(body,effect))?;Ok(())})).unwrap()}assert!(pending.terminal_is_empty())}caller.retire(grant());
  }
 }

}

#[cfg(test)] #[path="typed-receive.rs"] mod typed_receive;

#[path="receiving-source.rs"] mod receiving_source;
#[path="receiving-owner.rs"] mod receiving_owner;

extern crate self as semio_plugin_decl_media;
pub mod original_media { pub mod natural_source { pub use crate::{NaturalFilePagedSource, source_reader::NaturalPagedRead}; } }
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/natural-json-core.rs"]
pub mod product_natural_json;

extern crate self as pack;
pub use semio_framework_pack_json as json;

#[cfg(test)]
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/♻️retirement/paged-action-policy.rs"]
mod paged_action_policy_test;

#[cfg(test)]
mod real_layout_wire_test {
    use super::product_natural_json::{NaturalJsonAdvance,NaturalJsonOwner,NoValidation};
    use semio_framework_job::{default_now_us,Generation,OperationId,OriginalJobFixtureCaller};
    use semio_framework_value::{DslValue,RetainedCloneGrant,retirement::controlled::ControlledRetirement};
    use semio_framework_pack_json::ArtifactCanonicalJsonTree;
    fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:65536,maximum_capacity_bytes:4<<20,maximum_release_bytes:4<<20,maximum_depth:128}}
    #[test]
    fn actual_layout_json_receives_as_intrinsic_value_with_bound_source(){
        let bytes=include_bytes!("../🗑️generated/layout-en.json").to_vec();
        let stock=RetainedCloneGrant{maximum_items:usize::MAX/4,maximum_copy_bytes:usize::MAX/4,maximum_capacity_bytes:usize::MAX/4,maximum_release_bytes:usize::MAX/4,maximum_depth:128};
        let mut caller=OriginalJobFixtureCaller::admit(OperationId(1011),Generation(1),stock,default_now_us,u64::MAX,u64::MAX);caller.retain_dispatch().unwrap();
        let mut decoder=caller.receipted_decoder(grant());
        let mut owner=NaturalJsonOwner::<DslValue>::with_owned_bytes_and_budget(bytes.clone(),2<<20,32<<20,|value|value as &dyn ArtifactCanonicalJsonTree,NoValidation);
        caller.turn(grant(),|cx|{cx.admit_supply(NaturalJsonOwner::<DslValue>::original_binding_demand())?;assert!(owner.bind_original_source(cx)?);Ok(())}).unwrap();
        for _ in 0..100000 {if owner.output().is_some(){break}caller.turn_with_decoder(grant(),&mut decoder,|cx|{owner.check_original_source(cx)?;if let Some(d)=owner.next_work_demand()?{cx.admit_supply(d)?;if !cx.retained_work_can_enter(d){return Ok(NaturalJsonAdvance::Yield)}}owner.advance_measured(cx)}).unwrap();}
        let output=owner.output().expect("actual Layout input completes");assert_eq!(output.get("schema").and_then(DslValue::as_str),Some("layout.layout"));
        let reference:serde_json::Value=serde_json::from_slice(&bytes).unwrap();assert_eq!(output,&DslValue::from(reference));
        let mut taken=None;for _ in 0..1000{if taken.is_some(){break}caller.turn_with_decoder(grant(),&mut decoder,|cx|owner.take_output(&mut taken,cx)).unwrap();}assert!(taken.is_some());
        owner.begin_close();for _ in 0..100000{if owner.terminal_is_empty(){break}caller.retirement_turn_with_decoder(grant(),&mut decoder,|cx|owner.close_measured(cx)).unwrap();}assert!(owner.terminal_is_empty());caller.close_decoder(&mut decoder,grant());
        let mut taken=ControlledRetirement::new(taken.unwrap()).unwrap_or_else(|_|panic!("DslValue retirement"));for _ in 0..100000{if taken.terminal_is_empty(){break}caller.retirement_turn(grant(),|cx|{let body=cx.retained_grant().maximum_copy_bytes;semio_framework_job::close_original_effect_step(cx,taken.next_demand(body)?,|effect|taken.step(body,effect))?;Ok(())}).unwrap();}assert!(taken.terminal_is_empty());caller.retire(stock);
    }
}

#[cfg(test)]
#[path = "tender-receive-interop.rs"]
mod tender_receive_interop;

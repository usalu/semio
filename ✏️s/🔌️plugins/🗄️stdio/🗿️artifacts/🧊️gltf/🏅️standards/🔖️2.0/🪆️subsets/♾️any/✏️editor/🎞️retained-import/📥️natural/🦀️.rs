//! 📥️ Controlled natural-file decoding over the original single-file owner.
use super::{file_work::FileWork,pending::Files,retirement};
use super::super::GltfSnapshot;
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalTurnFailure,InteractiveJobCloseStep,StepContext};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retirement::controlled::ControlledRetirement};
use semio_framework_value_control_contract::allocation::backing::{allocate_exact_vector,exact_vector_bytes};
use semio_plugin::{NaturalFileDecodeCursor,NaturalFileDecodeFailure,NaturalFileDecodeProgress,NaturalFileDecodeStep,PluginLifecycleStep};
use std::mem::size_of;

/// 📂️ The original source, bounded file preparation and unpublished snapshot.
pub(super) struct NaturalDecoder{raw:ControlledRetirement<Vec<u8>>,files:ControlledRetirement<Files>,admission:OriginalConstructionAdmission,work:FileWork,directory_ready:bool,staged:bool,done:bool,closing:bool,length:usize,units:u64}
impl NaturalDecoder{
 pub(super) fn new(bytes:Vec<u8>)->Self{let length=bytes.len();Self{raw:ControlledRetirement::retain(bytes),files:ControlledRetirement::empty(),admission:Default::default(),work:FileWork::natural(),directory_ready:false,staged:false,done:false,closing:false,length,units:0}}
 fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.admission.terminal_is_empty(){Ok(self.admission.close_demand())}else if !self.raw.terminal_is_empty(){self.raw.selected_demand(body)}else if !self.files.terminal_is_empty(){self.files.selected_demand(body)}else{self.work.natural_demands(body)}}
 fn empty(&self)->bool{self.admission.terminal_is_empty()&&self.raw.terminal_is_empty()&&self.files.terminal_is_empty()&&self.work.natural_empty()}
}
impl NaturalDecoder{
 fn advance_inner(&mut self,cx:&mut StepContext<'_>)->Result<NaturalFileDecodeStep<GltfSnapshot>,OriginalTurnFailure>{
  if self.closing||self.done{return Err(OriginalTurnFailure::from(ValueError::invariant("natural glTF decoder is closed")).into())}if cx.is_cancelled()||cx.should_yield(){return Ok(NaturalFileDecodeStep::Yield)}
  if !self.staged{
   if !self.directory_ready{let capacity=exact_vector_bytes::<(String,Vec<u8>)>(1)?;let copy=size_of::<Files>()+size_of::<Option<Vec<u8>>>();let slot=self.files.original_slot_mut().ok_or_else(||ValueError::invariant("natural glTF file directory is closing"))?;
   let ready=admit_original_construction_settled(cx,&mut self.admission,slot,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:capacity,release_bytes:0,depth:1},1,|_,actual|{let result=(||{*actual=Some(0);let mut files=allocate_exact_vector(1)?;*actual=Some(capacity);let raw=self.raw.original_slot_mut().and_then(Option::take).ok_or_else(||ValueError::invariant("natural glTF original input is absent"))?;files.push((String::new(),raw));Ok((files,RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,..Default::default()}))})();RetainedWorkOutcome{result,work:1}})?;
   if !ready{return Ok(NaturalFileDecodeStep::Yield)}self.directory_ready=true;}let files=self.files.original_slot_mut().ok_or_else(||ValueError::invariant("natural file directory is closing"))?;if self.work.admit_natural(files,cx)?{self.staged=true}return Ok(NaturalFileDecodeStep::Yield)
  }
  let before=cx.original_work_units_spent();let ready=self.work.advance_natural(cx)?;let spent=cx.original_work_units_spent().saturating_sub(before);self.units=self.units.saturating_add(u64::try_from(spent).unwrap_or(u64::MAX));if !ready{return Ok(if spent==0{NaturalFileDecodeStep::Yield}else{NaturalFileDecodeStep::Progress(NaturalFileDecodeProgress{completed_work_units:self.units,..Default::default()})})}
  let copy=size_of::<Option<GltfSnapshot>>();let grant=cx.retained_grant();if cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(NaturalFileDecodeStep::Yield)}let slot=self.work.natural_slot(cx).ok_or_else(||ValueError::invariant("natural glTF snapshot slot is absent"))?;if slot.is_none(){return Err(OriginalTurnFailure::from(ValueError::invariant("natural glTF snapshot is absent")).into())}cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;let snapshot=slot.take().expect("confirmed natural snapshot");self.done=true;Ok(NaturalFileDecodeStep::Complete{snapshot,progress:NaturalFileDecodeProgress{consumed_input_bytes:self.length,decoded_items:1,owned_output_bytes:0,completed_work_units:self.units}})
 }
}
impl NaturalFileDecodeCursor<GltfSnapshot> for NaturalDecoder{
 fn advance(&mut self,cx:&mut StepContext<'_>)->Result<NaturalFileDecodeStep<GltfSnapshot>,NaturalFileDecodeFailure>{self.advance_inner(cx).map_err(Into::into)}
 fn begin_close(&mut self){self.closing=true}
 fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.demands(body)}
 fn original_close_demand(&self)->Option<RetirementDemand>{if self.empty(){None}else{self.demands(4096).ok()}}
 fn close_original_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let before=cx.retained_progress();if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;}else if !self.raw.terminal_is_empty(){retirement::step(&mut self.raw,cx)?;}else if !self.files.terminal_is_empty(){retirement::step(&mut self.files,cx)?;}else{return self.work.natural_close(cx)}let after=cx.retained_progress();let progress=RetainedCloneProgress{copied_items:after.copied_items.saturating_sub(before.copied_items),copied_bytes:after.copied_bytes.saturating_sub(before.copied_bytes),retained_capacity_bytes:after.retained_capacity_bytes.saturating_sub(before.retained_capacity_bytes),released_bytes:after.released_bytes.saturating_sub(before.released_bytes)};Ok(InteractiveJobCloseStep::Pending{progress})}
 fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->Result<PluginLifecycleStep,ValueError>{if self.empty(){Ok(PluginLifecycleStep::Complete(Default::default()))}else{Err(ValueError::invariant("natural glTF requires original close"))}}
 fn terminal_is_empty(&self)->bool{self.empty()}
}
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

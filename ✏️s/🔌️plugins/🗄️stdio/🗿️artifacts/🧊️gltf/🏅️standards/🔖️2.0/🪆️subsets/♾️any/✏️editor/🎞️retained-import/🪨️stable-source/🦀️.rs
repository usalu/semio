//! 🪨️ Immutable original source custody across mounted work turns.
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retirement::controlled::ControlledRetirement};
use std::mem::size_of;

pub use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{SourceExclusive, StableSource, retirement_step};

/// 🫴️ Admits a single original file only after its exact JSON wire has been returned.
pub(super) struct DirectTransfer{admission:OriginalConstructionAdmission,owner:ControlledRetirement<(String,Vec<u8>)>,permit:ControlledRetirement<SourceExclusive>,ready:bool}
impl Default for DirectTransfer{fn default()->Self{Self{admission:Default::default(),owner:ControlledRetirement::empty(),permit:ControlledRetirement::empty(),ready:false}}}
impl DirectTransfer{
 pub(super) fn ready(&self)->bool{self.ready}
 /// 📦️ Lends the settled original file slot to the next paid owner.
 pub(super) fn file_mut(&mut self)->Option<&mut Option<(String,Vec<u8>)>>{if self.ready{self.owner.original_slot_mut()}else{None}}
 /// 🎟️ Verifies the returned wire and moves the one file without copying its vector allocation.
 pub(super) fn step(&mut self,source:&mut StableSource<super::pending::Files>,proof:&super::wire_receive::WireReleaseProof<'_>,json:std::ops::Range<usize>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.ready{return Ok(true)}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}if !source.owns(cx)||!source.ready(){return Err(ValueError::invariant("direct source owner changed").into())}
  if self.permit.original().is_none(){
   let Some(files)=source.source(cx)? else{return Ok(false)};if files.len()!=1{return Err(ValueError::invariant("direct source requires one file").into())}
   let wire=files[0].1.get(json.clone()).ok_or_else(||ValueError::invariant("direct JSON range changed"))?;if !proof.matches(wire,cx){return Err(ValueError::invariant("direct JSON wire was not released").into())}
   let slot=self.permit.original_slot_mut().ok_or_else(||ValueError::invariant("exclusive permit is closing"))?;if !source.begin_exclusive(slot,cx)?{return Ok(false)}
  }
  let permit=self.permit.original().ok_or_else(||ValueError::invariant("exclusive permit is absent"))?;
  let Some(files)=source.exclusive_mut(permit,cx)? else{return Ok(false)};if self.owner.original().is_none()&&files.len()!=1{return Err(ValueError::invariant("direct source file is absent").into())}
  let slot=self.owner.original_slot_mut().ok_or_else(||ValueError::invariant("direct file is closing"))?;let copy=size_of::<(String,Vec<u8>)>()+size_of::<Option<(String,Vec<u8>)>>();
  let ready=admit_original_construction_settled(cx,&mut self.admission,slot,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let file=files.pop().ok_or_else(||ValueError::invariant("direct source file vanished"));RetainedWorkOutcome{result:file.map(|file|(file,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;self.ready=ready;Ok(ready)
 }
 pub(super) fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.admission.terminal_is_empty(){return Ok(self.admission.close_demand())}if !self.owner.terminal_is_empty(){return self.owner.selected_demand(body)}self.permit.selected_demand(body)}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.permit.original().is_some_and(|permit|!permit.belongs_to(cx)){return Err(ValueError::invariant("exclusive permit caller changed").into())}
  if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}
  if !self.owner.terminal_is_empty(){super::retirement::step(&mut self.owner,cx)?;return Ok(false)}
  super::retirement::step(&mut self.permit,cx)
 }
 pub(super) fn empty(&self)->bool{self.admission.terminal_is_empty()&&self.owner.terminal_is_empty()&&self.permit.terminal_is_empty()}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

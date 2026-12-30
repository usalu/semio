//! 📦️ Funded bounded copy of selected original image bytes into unpublished ownership.
use super::{file_transaction::FileTransaction,image_admission::ImageAdmission,image_compatibility::ReplacementCompatibility,image_placement::{ImagePlacement,ImagePlacementStep},image_target::ImageTarget,retirement};
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retirement::controlled::ControlledRetirement};
use semio_framework_value_control_contract::allocation::backing::allocate_exact_vector;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use std::mem::size_of;
const PAGE:usize=4096;
pub(super) struct ImageBytes{admission:OriginalConstructionAdmission,output:ControlledRetirement<Vec<u8>>,binding:Option<OriginalSourceBinding>,source:usize,length:usize,allocated:bool,handed:bool,closing:bool}
impl Default for ImageBytes{fn default()->Self{Self{admission:Default::default(),output:ControlledRetirement::empty(),binding:None,source:0,length:0,allocated:false,handed:false,closing:false}}}
impl ImageBytes{
 pub(super) fn advance_pick(&mut self,placement:&mut ImagePlacement,target:&ImageTarget,source:&ImageAdmission,pick:&FileTransaction,proof:&ReplacementCompatibility,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Ok(false)}if !matches!(placement.advance_pick(target,source,pick,proof,snapshot,cx)?,ImagePlacementStep::Ready{..}){return Ok(false)}let(_,files)=pick.completed(cx).ok_or_else(||ValueError::invariant("image pick is not complete"))?;let(_,bytes)=source.selected(files,cx).ok_or_else(||ValueError::invariant("image bytes are not selected"))?;self.advance(bytes,cx)
 }
 fn advance(&mut self,bytes:&[u8],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closing||self.handed||self.binding.is_some_and(|binding|!binding.matches(cx)||self.source!=bytes.as_ptr() as usize||self.length!=bytes.len()){return Err(ValueError::invariant("image byte source changed").into())}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  if !self.allocated{let len=bytes.len();let copy=size_of::<Vec<u8>>()+size_of::<Option<OriginalSourceBinding>>();let source=bytes.as_ptr() as usize;let binding=OriginalSourceBinding::borrow(cx);let bound=&mut self.binding;let source_binding=&mut self.source;let length_binding=&mut self.length;let slot=self.output.original_slot_mut().ok_or_else(||ValueError::invariant("image bytes are closing"))?;let ready=admit_original_construction_settled(cx,&mut self.admission,slot,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:len,release_bytes:0,depth:1},1,|_,actual|{*actual=Some(0);let result=allocate_exact_vector::<u8>(len).map(|value|{*actual=Some(len);*bound=Some(binding);*source_binding=source;*length_binding=len;(value,RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:len,..Default::default()})});RetainedWorkOutcome{result,work:1}})?;self.allocated=ready;return Ok(false)}
  let output=self.output.original_mut().ok_or_else(||ValueError::invariant("image byte owner is absent"))?;let start=output.len();if start==bytes.len(){return Ok(true)}let count=(bytes.len()-start).min(PAGE).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX)).min(cx.retained_grant().maximum_copy_bytes);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()};if count==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_work(count as u128);cx.consume_retained(progress)?;output.extend_from_slice(&bytes[start..start+count]);Ok(output.len()==bytes.len())
 }
 pub(super) fn output(&self,cx:&StepContext<'_>)->Option<&[u8]>{if self.closing||cx.is_cancelled()||!self.allocated||self.binding.is_none_or(|binding|!binding.matches(cx)){return None}let bytes=self.output.original()?;if bytes.len()!=self.length{return None}Some(bytes)}
 pub(super) fn transfer_slot(&mut self,cx:&StepContext<'_>)->Option<&mut Option<Vec<u8>>>{if self.closing||self.handed||cx.is_cancelled()||!self.allocated||self.binding.is_none_or(|binding|!binding.matches(cx)){return None}let slot=self.output.original_slot_mut()?;if slot.as_ref().is_some_and(|bytes|bytes.len()!=self.length){return None}Some(slot)}
 pub(super) fn transferred(&mut self){self.handed=true}
 pub(super) fn empty(&self)->bool{self.admission.terminal_is_empty()&&self.output.terminal_is_empty()}
 pub(super) fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.admission.terminal_is_empty(){Ok(self.admission.close_demand())}else{self.output.selected_demand(body)}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("image bytes retirement source changed").into())}self.closing=true;if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}retirement::step(&mut self.output,cx)}
}
#[path="image-bytes-tests.rs"]
mod tests;

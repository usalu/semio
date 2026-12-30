//! 🤝️ Paid one-shot custody transfer into a private image mutation input.
use super::{file_transaction::FileTransaction,image_admission::ImageAdmission,image_bytes::ImageBytes,image_compatibility::ReplacementCompatibility,image_placement::{ImagePlacement,ImagePlacementStep},image_target::ImageTarget,retirement};
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retirement::controlled::ControlledRetirement};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use std::mem::size_of;

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct ImageMutationInput{pub(super) buffer:usize,pub(super) create:bool,pub(super) offset:usize,pub(super) padding:usize,pub(super) bytes:Vec<u8>}
pub(super) struct ImageTransfer{admission:OriginalConstructionAdmission,output:ControlledRetirement<ImageMutationInput>,binding:Option<OriginalSourceBinding>,donor:usize,placement:usize,ready:bool,done:bool,handed:bool,closing:bool}
impl Default for ImageTransfer{fn default()->Self{Self{admission:Default::default(),output:ControlledRetirement::empty(),binding:None,donor:0,placement:0,ready:false,done:false,handed:false,closing:false}}}
impl ImageTransfer{
 pub(super) fn quote()->usize{size_of::<ImageMutationInput>()+size_of::<Option<Vec<u8>>>()+size_of::<Option<OriginalSourceBinding>>()}
 pub(super) fn advance(&mut self,bytes:&mut ImageBytes,placement:&mut ImagePlacement,target:&ImageTarget,source:&ImageAdmission,pick:&FileTransaction,proof:&ReplacementCompatibility,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;let donor=bytes as *const _ as usize;let plan=placement as *const _ as usize;if self.closing||self.handed||self.binding.is_some_and(|binding|!binding.matches(cx)||self.donor!=donor||self.placement!=plan){return Err(ValueError::invariant("image transfer original changed").into())}if cx.is_cancelled(){return Ok(false)}let ImagePlacementStep::Ready{buffer,create,offset,padding,length}=placement.advance_pick(target,source,pick,proof,snapshot,cx)? else{return Ok(false)};if self.done{return Ok(true)}if self.ready{let progress=RetainedCloneProgress{copied_items:1,copied_bytes:2*size_of::<bool>(),..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(progress)?;self.done=true;bytes.transferred();return Ok(true)}
  let input=bytes.transfer_slot(cx).ok_or_else(||ValueError::invariant("image transfer source is unavailable"))?;if input.is_none()&&self.output.original().is_none(){return Err(ValueError::invariant("image transfer source is absent").into())}if input.as_ref().is_some_and(|value|value.len()!=length){return Err(ValueError::invariant("image transfer extent changed").into())}
  let copy=Self::quote();let owner=OriginalSourceBinding::borrow(cx);let bound=&mut self.binding;let donor_bound=&mut self.donor;let plan_bound=&mut self.placement;let output=self.output.original_slot_mut().ok_or_else(||ValueError::invariant("image transfer is closing"))?;
  let ready=admit_original_construction_settled(cx,&mut self.admission,output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let bytes=input.take().expect("settled original image bytes remain owned");*bound=Some(owner);*donor_bound=donor;*plan_bound=plan;RetainedWorkOutcome{result:Ok((ImageMutationInput{buffer,create,offset,padding,bytes},RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;self.ready=ready;Ok(false)
 }
 pub(super) fn in_flight(&self)->bool{self.ready&&!self.done&&!self.closing}
 pub(super) fn output(&self,cx:&StepContext<'_>)->Option<&ImageMutationInput>{if self.closing||!self.done||cx.is_cancelled()||self.binding.is_none_or(|binding|!binding.matches(cx)){return None}self.output.original()}
 pub(super) fn output_for(&self,placement:&ImagePlacement,cx:&StepContext<'_>)->Option<&ImageMutationInput>{if self.placement!=placement as *const _ as usize{return None}self.output(cx)}
 pub(super) fn transfer_slot(&mut self,placement:&ImagePlacement,cx:&StepContext<'_>)->Option<&mut Option<ImageMutationInput>>{if self.closing||self.handed||!self.done||cx.is_cancelled()||self.placement!=placement as *const _ as usize||self.binding.is_none_or(|binding|!binding.matches(cx)){return None}self.output.original_slot_mut()}
 pub(super) fn transferred(&mut self){self.handed=true}
 pub(super) fn empty(&self)->bool{self.admission.terminal_is_empty()&&self.output.terminal_is_empty()}
 pub(super) fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.admission.terminal_is_empty(){Ok(self.admission.close_demand())}else{self.output.selected_demand(body)}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("image transfer retirement source changed").into())}self.closing=true;if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}retirement::step(&mut self.output,cx)}
}

//! 🧺️ Atomic private ownership of replacement bytes and paired typed payloads.
use super::{image_payloads::{ImagePayloads,ImagePayloadStage},image_replacement_input::{ReplacementHandoff,ReplacementInput},retirement};
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retirement::controlled::ControlledRetirement};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{snapshot::GltfImage,snapshot_root::GltfSnapshot};
use std::mem::size_of;
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct ImageEditInput{pub(super) binary:ReplacementInput,pub(super) payloads:ImagePayloads}
pub(super) struct ImageEditStage{admission:OriginalConstructionAdmission,output:ControlledRetirement<ImageEditInput>,binding:Option<OriginalSourceBinding>,binary:usize,payloads:usize,snapshot:usize,images:usize,count:usize,done:bool,handed:bool,closing:bool}
impl Default for ImageEditStage{fn default()->Self{Self{admission:Default::default(),output:ControlledRetirement::empty(),binding:None,binary:0,payloads:0,snapshot:0,images:0,count:0,done:false,handed:false,closing:false}}}
impl ImageEditStage{
 pub(super) fn quote()->usize{size_of::<ImageEditInput>()+size_of::<Option<ReplacementInput>>()+size_of::<Option<ImagePayloads>>()+size_of::<Option<OriginalSourceBinding>>()}
 pub(super) fn advance(&mut self,payloads:&mut ImagePayloadStage,binary:&mut ReplacementHandoff,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;let payload_id=payloads as *const _ as usize;let binary_id=binary as *const _ as usize;if self.closing||self.handed||self.binding.is_some_and(|binding|!binding.matches(cx)||self.payloads!=payload_id||self.binary!=binary_id||self.snapshot!=snapshot as *const _ as usize||self.images!=snapshot.document.images.as_ptr() as usize||self.count!=snapshot.document.images.len()){return Err(ValueError::invariant("image edit input original changed").into())}if cx.is_cancelled(){return Ok(false)}if self.done{return Ok(true)}
  if self.binding.is_none(){let(input,_)=binary.output(snapshot,cx).ok_or_else(||ValueError::invariant("image binary input is not settled"))?;let pair=payloads.output(binary,snapshot,cx).ok_or_else(||ValueError::invariant("image payload pair is not settled"))?;if (pair.image.image,pair.image.buffer_view,pair.view.position,pair.view.buffer,pair.view.byte_offset,pair.view.byte_length)!=(input.image,Some(input.view),input.view,input.binary.buffer,input.binary.offset,input.binary.bytes.len()){return Err(ValueError::invariant("image edit pair does not match binary input").into())}}
  let pair_slot=payloads.transfer_slot(binary,snapshot,cx).ok_or_else(||ValueError::invariant("image payload pair is unavailable"))?;let binary_slot=binary.transfer_slot(snapshot,cx).ok_or_else(||ValueError::invariant("image binary input is unavailable"))?;if (pair_slot.is_none()||binary_slot.is_none())&&self.output.original().is_none(){return Err(ValueError::invariant("image edit source is absent").into())}
  let copy=Self::quote();let owner=OriginalSourceBinding::borrow(cx);let bound=&mut self.binding;let saved_payload=&mut self.payloads;let saved_binary=&mut self.binary;let saved_snapshot=&mut self.snapshot;let images=&mut self.images;let count=&mut self.count;let output=self.output.original_slot_mut().ok_or_else(||ValueError::invariant("image edit input is closing"))?;let ready=admit_original_construction_settled(cx,&mut self.admission,output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let pair=pair_slot.take().expect("settled image payload remains owned");let input=binary_slot.take().expect("settled image binary remains owned");*bound=Some(owner);*saved_payload=payload_id;*saved_binary=binary_id;*saved_snapshot=snapshot as *const _ as usize;*images=snapshot.document.images.as_ptr() as usize;*count=snapshot.document.images.len();RetainedWorkOutcome{result:Ok((ImageEditInput{binary:input,payloads:pair},RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;if ready{self.done=true;payloads.transferred();binary.transferred()}Ok(ready)
 }
 pub(super) fn output<'a>(&'a self,snapshot:&'a GltfSnapshot,cx:&StepContext<'_>)->Option<(&'a ImageEditInput,&'a GltfImage)>{if self.closing||self.handed||!self.done||cx.is_cancelled()||self.binding.is_none_or(|binding|!binding.matches(cx))||self.snapshot!=snapshot as *const _ as usize||self.images!=snapshot.document.images.as_ptr() as usize||self.count!=snapshot.document.images.len(){return None}let input=self.output.original()?;Some((input,snapshot.document.images.get(input.binary.image)?))}
 pub(super) fn transfer_slot(&mut self,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->Option<&mut Option<ImageEditInput>>{if self.closing||self.handed||!self.done||cx.is_cancelled()||self.binding.is_none_or(|binding|!binding.matches(cx))||self.snapshot!=snapshot as *const _ as usize||self.images!=snapshot.document.images.as_ptr() as usize||self.count!=snapshot.document.images.len(){return None}self.output.original_slot_mut()}
 pub(super) fn transferred(&mut self){self.handed=true}
 pub(super) fn empty(&self)->bool{self.admission.terminal_is_empty()&&self.output.terminal_is_empty()}
 pub(super) fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.admission.terminal_is_empty(){Ok(self.admission.close_demand())}else{self.output.selected_demand(body)}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("image edit input retirement source changed").into())}self.closing=true;if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}retirement::step(&mut self.output,cx)}
}

#[path="image-create-events.rs"]
pub(super) mod create_events;

#[path="image-old-view.rs"]
pub(super) mod old_view;

#[path="image-append-events.rs"]
pub(super) mod append_events;

#[path="image-revision.rs"]
pub(super) mod revision;

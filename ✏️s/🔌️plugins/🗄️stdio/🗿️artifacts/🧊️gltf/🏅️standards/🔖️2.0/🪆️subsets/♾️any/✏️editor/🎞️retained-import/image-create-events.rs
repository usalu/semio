//! 🧬️ Unpublished ordered create-buffer image replacement events.
use super::{ImageEditInput,ImageEditStage};
use super::super::retirement;
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retirement::controlled::ControlledRetirement};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::{self as kinds,GltfMutation,create_buffer::GltfCreateBufferPayload};
use std::mem::size_of;

#[derive(semio_framework_value::RetireOwned)]
pub(in super::super) struct ImageCreateEvents{pub(in super::super) buffer:GltfMutation,pub(in super::super) view:GltfMutation,pub(in super::super) image:GltfMutation}
pub(in super::super) struct ImageCreateEventStage{admission:OriginalConstructionAdmission,output:ControlledRetirement<ImageCreateEvents>,binding:Option<OriginalSourceBinding>,donor:usize,snapshot:usize,views:usize,done:bool,handed:bool,closing:bool}
impl Default for ImageCreateEventStage{fn default()->Self{Self{admission:Default::default(),output:ControlledRetirement::empty(),binding:None,donor:0,snapshot:0,views:0,done:false,handed:false,closing:false}}}
impl ImageCreateEventStage{
 pub(in super::super) fn quote()->usize{size_of::<ImageCreateEvents>()+size_of::<Option<ImageEditInput>>()+size_of::<Option<OriginalSourceBinding>>()}
 pub(in super::super) fn advance(&mut self,edit:&mut ImageEditStage,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;let donor=edit as *const _ as usize;if self.closing||self.handed||self.binding.is_some_and(|binding|!binding.matches(cx)||self.donor!=donor||self.snapshot!=snapshot as *const _ as usize||self.views!=snapshot.document.buffer_views.len()){return Err(ValueError::invariant("image create event source changed").into())}if cx.is_cancelled(){return Ok(false)}if !snapshot.document.buffers.is_empty()||!snapshot.buffers.is_empty(){return Err(ValueError::invariant("image create destination changed").into())}if self.done{return Ok(true)}
  if self.binding.is_none(){let(input,_)=edit.output(snapshot,cx).ok_or_else(||ValueError::invariant("image edit is not settled"))?;let data=&input.binary.binary;let pair=&input.payloads;if !data.create||data.buffer!=0||data.offset!=0||data.padding!=0||input.binary.old_view.is_some()||pair.view.position!=snapshot.document.buffer_views.len()||pair.view.byte_offset!=0||pair.view.byte_length!=data.bytes.len()||pair.image.buffer_view!=Some(pair.view.position){return Err(ValueError::invariant("image create event extent changed").into())}}
  let slot=edit.transfer_slot(snapshot,cx).ok_or_else(||ValueError::invariant("image edit is unavailable"))?;if slot.is_none()&&self.output.original().is_none(){return Err(ValueError::invariant("image edit is absent").into())}let copy=Self::quote();let owner=OriginalSourceBinding::borrow(cx);let bound=&mut self.binding;let saved_donor=&mut self.donor;let saved_snapshot=&mut self.snapshot;let views=&mut self.views;let output=self.output.original_slot_mut().ok_or_else(||ValueError::invariant("image events are closing"))?;
  let ready=admit_original_construction_settled(cx,&mut self.admission,output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let input=slot.take().expect("settled image edit remains owned");*bound=Some(owner);*saved_donor=donor;*saved_snapshot=snapshot as *const _ as usize;*views=snapshot.document.buffer_views.len();let buffer=kinds::create_buffer::mutation(GltfCreateBufferPayload{position:0,bytes:input.binary.binary.bytes,buffer:None});let view=kinds::create_buffer_view::mutation(input.payloads.view);let image=kinds::change_image::mutation(input.payloads.image);RetainedWorkOutcome{result:Ok((ImageCreateEvents{buffer,view,image},RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;if ready{self.done=true;edit.transferred()}Ok(ready)
 }
 pub(in super::super) fn output<'a>(&'a self,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->Option<&'a ImageCreateEvents>{if self.closing||self.handed||!self.done||cx.is_cancelled()||self.binding.is_none_or(|binding|!binding.matches(cx))||self.snapshot!=snapshot as *const _ as usize||self.views!=snapshot.document.buffer_views.len()||!snapshot.document.buffers.is_empty()||!snapshot.buffers.is_empty(){return None}self.output.original()}
 pub(in super::super) fn transfer_slot(&mut self,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->Option<&mut Option<ImageCreateEvents>>{self.output(snapshot,cx)?;self.output.original_slot_mut()}
 pub(in super::super) fn transferred(&mut self){self.handed=true}
 pub(in super::super) fn empty(&self)->bool{self.admission.terminal_is_empty()&&self.output.terminal_is_empty()}
 pub(in super::super) fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.admission.terminal_is_empty(){Ok(self.admission.close_demand())}else{self.output.selected_demand(body)}}
 pub(in super::super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("image event retirement source changed").into())}self.closing=true;if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}retirement::step(&mut self.output,cx)}
}

#[path="image-revision-claim-tests.rs"]
mod revision_claim_tests;

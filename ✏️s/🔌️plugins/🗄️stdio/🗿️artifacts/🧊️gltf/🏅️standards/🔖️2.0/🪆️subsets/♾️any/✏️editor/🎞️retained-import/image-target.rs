//! 🎯️ Paid target election for an admitted original image pick.
use super::image_admission::{ImageAdmission,ImageStep};
use super::file_transaction::FileTransaction;
use super::pending::{Files,ImportMode,PickDecision};
use crate::editor::gltf::commands::extensions::TEXTURE_SLOTS;
use crate::viewer::gltf::surface::entity_index;
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use std::mem::size_of;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ImageTargetStep{Pending,WrongMode,MissingTarget,InvalidImage,InvalidMaterial,InvalidSlot,Replace(usize),Material{index:usize,slot:usize,extension:bool}}
#[derive(Default)]
pub(super) struct ImageTarget{binding:Option<OriginalSourceBinding>,source:usize,pick:usize,snapshot:usize,images:usize,image_count:usize,materials:usize,material_count:usize,mode:Option<ImportMode>,id:Option<(usize,usize)>,slot:Option<(usize,usize)>,result:Option<ImageTargetStep>,closed:bool}
fn text_binding(text:Option<&str>)->Option<(usize,usize)>{text.map(|text|(text.as_ptr() as usize,text.len()))}
impl ImageTarget{
 pub(super) fn quote()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()}}
 fn bound(&self,source:&ImageAdmission,snapshot:&GltfSnapshot,decision:PickDecision<'_>,cx:&StepContext<'_>)->bool{self.binding.is_none_or(|binding|binding.matches(cx)&&self.source==source as *const _ as usize&&self.snapshot==snapshot as *const _ as usize&&self.images==snapshot.document.images.as_ptr() as usize&&self.image_count==snapshot.document.images.len()&&self.materials==snapshot.document.materials.as_ptr() as usize&&self.material_count==snapshot.document.materials.len()&&self.mode==Some(decision.mode)&&self.id==text_binding(decision.id)&&self.slot==text_binding(decision.slot))}
 pub(super) fn advance_pick(&mut self,source:&ImageAdmission,pick:&FileTransaction,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<ImageTargetStep,OriginalTurnFailure>{if cx.is_cancelled(){return Ok(ImageTargetStep::Pending)}if self.binding.is_some()&&self.pick!=pick as *const _ as usize{return Err(ValueError::invariant("image pick original changed").into())}let(decision,files)=pick.completed(cx).ok_or_else(||ValueError::invariant("image pick is not complete"))?;let result=self.advance(source,files,snapshot,decision,cx)?;if self.binding.is_some(){self.pick=pick as *const _ as usize}Ok(result)}
 fn advance(&mut self,source:&ImageAdmission,files:&Files,snapshot:&GltfSnapshot,decision:PickDecision<'_>,cx:&mut StepContext<'_>)->Result<ImageTargetStep,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closed||!self.bound(source,snapshot,decision,cx){return Err(ValueError::invariant("image target original changed").into())}if cx.is_cancelled(){return Ok(ImageTargetStep::Pending)}
  if !matches!(source.classification(files,cx),Some(ImageStep::Ready(_))){return Err(ValueError::invariant("image selection is not admitted").into())}if let Some(result)=self.result{return Ok(result)}
  let length=decision.id.map_or(0,str::len).saturating_add(decision.slot.map_or(0,str::len).saturating_mul(TEXTURE_SLOTS.len()));let work=32usize.saturating_add(length);let progress=Self::quote();if cx.should_yield()||cx.fuel_remaining()<(work as u64)||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(ImageTargetStep::Pending)}
  cx.consume_work(work as u128);cx.consume_retained(progress)?;self.binding=Some(OriginalSourceBinding::borrow(cx));self.source=source as *const _ as usize;self.snapshot=snapshot as *const _ as usize;self.images=snapshot.document.images.as_ptr() as usize;self.image_count=snapshot.document.images.len();self.materials=snapshot.document.materials.as_ptr() as usize;self.material_count=snapshot.document.materials.len();self.mode=Some(decision.mode);self.id=text_binding(decision.id);self.slot=text_binding(decision.slot);
  let result=if decision.mode!=ImportMode::Image{ImageTargetStep::WrongMode}else if let Some(id)=decision.id{if let Some(index)=entity_index(id,"image"){if index<self.image_count{ImageTargetStep::Replace(index)}else{ImageTargetStep::InvalidImage}}else if let Some(index)=entity_index(id,"material"){if index>=self.material_count{ImageTargetStep::InvalidMaterial}else{let slot=decision.slot.unwrap_or("baseColor");match TEXTURE_SLOTS.iter().position(|row|row.0==slot){Some(slot)=>ImageTargetStep::Material{index,slot,extension:!TEXTURE_SLOTS[slot].1.is_empty()},None=>ImageTargetStep::InvalidSlot}}}else{ImageTargetStep::InvalidMaterial}}else{ImageTargetStep::MissingTarget};self.result=Some(result);Ok(result)
 }
 pub(super) fn replacement_pick(&self,source:&ImageAdmission,pick:&FileTransaction,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->Option<(usize,bool)>{
  if self.closed||cx.is_cancelled()||self.pick!=pick as *const _ as usize{return None}let(decision,files)=pick.completed(cx)?;if !self.bound(source,snapshot,decision,cx){return None}let ImageTargetStep::Replace(image)=self.result? else{return None};let ImageStep::Ready(mime)=source.classification(files,cx)? else{return None};Some((image,mime=="image/webp"))
 }
 pub(super) fn empty(&self)->bool{self.binding.is_none()||self.closed}
 pub(super) fn close_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("image target retirement source changed").into())}if self.empty(){return Ok(true)}let demand=self.close_demands();let progress=Self::quote();if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth<demand.depth||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(progress)?;self.closed=true;Ok(true)}
}
#[path="image-target-tests.rs"]
mod tests;

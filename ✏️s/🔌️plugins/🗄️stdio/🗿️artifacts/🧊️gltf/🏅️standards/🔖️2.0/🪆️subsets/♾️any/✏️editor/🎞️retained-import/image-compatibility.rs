//! 🧵️ Paid, original-bound replacement texture compatibility.
use super::file_transaction::FileTransaction;
use super::image_admission::ImageAdmission;
use super::image_target::ImageTarget;
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::composite::{ImageCompatibility,ImageCompatibilityStep};
use std::mem::size_of;

#[derive(Default)]
pub(super) struct ReplacementCompatibility{cursor:ImageCompatibility,binding:Option<OriginalSourceBinding>,target:usize,snapshot:usize,textures:usize,count:usize,image:usize,webp:bool,result:Option<ImageCompatibilityStep>,closed:bool}
impl ReplacementCompatibility{
 pub(super) fn quote()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()}}
 pub(super) fn advance_pick(&mut self,target:&ImageTarget,source:&ImageAdmission,pick:&FileTransaction,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<ImageCompatibilityStep,OriginalTurnFailure>{
  if cx.is_cancelled(){return Ok(ImageCompatibilityStep::Pending)}let(image,webp)=target.replacement_pick(source,pick,snapshot,cx).ok_or_else(||ValueError::invariant("image replacement target is not admitted"))?;self.advance(target as *const _ as usize,snapshot,image,webp,cx)
 }
 fn advance(&mut self,target:usize,snapshot:&GltfSnapshot,image:usize,webp:bool,cx:&mut StepContext<'_>)->Result<ImageCompatibilityStep,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closed||self.binding.is_some_and(|binding|!binding.matches(cx)||self.target!=target||self.snapshot!=snapshot as *const _ as usize||self.textures!=snapshot.document.textures.as_ptr() as usize||self.count!=snapshot.document.textures.len()||self.image!=image||self.webp!=webp){return Err(ValueError::invariant("image compatibility original changed").into())}
  let progress=Self::quote();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(ImageCompatibilityStep::Pending)}cx.consume_fuel(1);cx.consume_retained(progress)?;if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.target=target;self.snapshot=snapshot as *const _ as usize;self.textures=snapshot.document.textures.as_ptr() as usize;self.count=snapshot.document.textures.len();self.image=image;self.webp=webp}let result=self.cursor.step(&snapshot.document,image,webp);if result!=ImageCompatibilityStep::Pending{self.result=Some(result)}Ok(result)
 }
 pub(super) fn verified_pick(&self,target:&ImageTarget,source:&ImageAdmission,pick:&FileTransaction,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->bool{
  if self.closed||cx.is_cancelled()||self.result!=Some(ImageCompatibilityStep::Compatible)||self.binding.is_none_or(|binding|!binding.matches(cx))||self.target!=target as *const _ as usize||self.snapshot!=snapshot as *const _ as usize||self.textures!=snapshot.document.textures.as_ptr() as usize||self.count!=snapshot.document.textures.len(){return false}target.replacement_pick(source,pick,snapshot,cx)==Some((self.image,self.webp))
 }
 pub(super) fn empty(&self)->bool{self.binding.is_none()||self.closed}
 pub(super) fn close_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("image compatibility retirement source changed").into())}if self.empty(){return Ok(true)}let demand=self.close_demands();let progress=Self::quote();if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth<demand.depth||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(progress)?;self.closed=true;Ok(true)}
}
#[path="image-compatibility-tests.rs"]
mod tests;

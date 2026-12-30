//! 📐️ Original-bound, paid image binary view placement.
use super::{file_transaction::FileTransaction,image_admission::ImageAdmission,image_target::ImageTarget,image_compatibility::ReplacementCompatibility};
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::composite::{BinaryDestination,BinaryDestinationStep,binary_placement};
use std::mem::size_of;
const MAXIMUM:usize=256*1024*1024;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ImagePlacementStep{Pending,Unavailable,Size,Ready{buffer:usize,create:bool,offset:usize,padding:usize,length:usize}}
#[derive(Default)]
pub(super) struct ImagePlacement{cursor:BinaryDestination,binding:Option<OriginalSourceBinding>,target:usize,proof:usize,snapshot:usize,descriptors:usize,descriptor_count:usize,rows:usize,row_count:usize,length:usize,closed:bool}
impl ImagePlacement{
 pub(super) fn quote()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()}}
 pub(super) fn advance_pick(&mut self,target:&ImageTarget,source:&ImageAdmission,pick:&FileTransaction,proof:&ReplacementCompatibility,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<ImagePlacementStep,OriginalTurnFailure>{if cx.is_cancelled(){return Ok(ImagePlacementStep::Pending)}if self.binding.is_some()&&self.proof!=proof as *const _ as usize{return Err(ValueError::invariant("image compatibility proof changed").into())}if !proof.verified_pick(target,source,pick,snapshot,cx){return Err(ValueError::invariant("image compatibility is not verified").into())}let(_,files)=pick.completed(cx).ok_or_else(||ValueError::invariant("image pick is not complete"))?;let(_,bytes)=source.selected(files,cx).ok_or_else(||ValueError::invariant("image source is not admitted"))?;let result=self.advance(target as *const _ as usize,snapshot,bytes.len(),cx)?;if self.binding.is_some(){self.proof=proof as *const _ as usize}Ok(result)}
 fn advance(&mut self,target:usize,snapshot:&GltfSnapshot,length:usize,cx:&mut StepContext<'_>)->Result<ImagePlacementStep,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closed||self.binding.is_some_and(|binding|!binding.matches(cx)||self.target!=target||self.snapshot!=snapshot as *const _ as usize||self.descriptors!=snapshot.document.buffers.as_ptr() as usize||self.descriptor_count!=snapshot.document.buffers.len()||self.rows!=snapshot.buffers.as_ptr() as usize||self.row_count!=snapshot.buffers.len()||self.length!=length){return Err(ValueError::invariant("image placement original changed").into())}let progress=Self::quote();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(ImagePlacementStep::Pending)}cx.consume_fuel(1);cx.consume_retained(progress)?;if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.target=target;self.snapshot=snapshot as *const _ as usize;self.descriptors=snapshot.document.buffers.as_ptr() as usize;self.descriptor_count=snapshot.document.buffers.len();self.rows=snapshot.buffers.as_ptr() as usize;self.row_count=snapshot.buffers.len();self.length=length}
  let(buffer,create,start)=match self.cursor.step(snapshot){BinaryDestinationStep::Pending=>return Ok(ImagePlacementStep::Pending),BinaryDestinationStep::Unavailable=>return Ok(ImagePlacementStep::Unavailable),BinaryDestinationStep::Create=>(0,true,0),BinaryDestinationStep::Existing{index,length}=>(index,false,length)};Ok(match binary_placement(start,0,length,MAXIMUM){Some(placement)=>ImagePlacementStep::Ready{buffer,create,offset:placement.offset,padding:placement.padding,length},None=>ImagePlacementStep::Size})
 }
 pub(super) fn empty(&self)->bool{self.binding.is_none()||self.closed}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("image placement retirement source changed").into())}if self.empty(){return Ok(true)}let demand=RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()};let progress=Self::quote();if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth<demand.depth||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(progress)?;self.closed=true;Ok(true)}
}
#[path="image-placement-tests.rs"]
mod tests;

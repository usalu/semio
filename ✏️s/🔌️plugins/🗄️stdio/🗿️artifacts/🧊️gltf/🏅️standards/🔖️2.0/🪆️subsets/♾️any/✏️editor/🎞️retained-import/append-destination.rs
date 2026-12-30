//! 🎯️ Source-bound paid destination election for future retained Add planning.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::composite::{BinaryDestination,BinaryDestinationStep};
use std::mem::size_of;
#[derive(Default)]
pub(super) struct AppendDestination { cursor:BinaryDestination, binding:Option<OriginalSourceBinding>,snapshot:usize,descriptors:usize,descriptor_count:usize,rows:usize,row_count:usize,closed:bool }
impl AppendDestination {
 fn bound(&self,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->bool{self.binding.is_none_or(|binding|binding.matches(cx)&&self.snapshot==snapshot as *const _ as usize&&self.descriptors==snapshot.document.buffers.as_ptr() as usize&&self.descriptor_count==snapshot.document.buffers.len()&&self.rows==snapshot.buffers.as_ptr() as usize&&self.row_count==snapshot.buffers.len())}
 pub(super) fn advance(&mut self,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<BinaryDestinationStep,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closed||!self.bound(snapshot,cx){return Err(ValueError::invariant("Add destination original changed").into())}
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()};
  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(BinaryDestinationStep::Pending)}
  cx.consume_fuel(1);cx.consume_retained(progress)?;
  if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.snapshot=snapshot as *const _ as usize;self.descriptors=snapshot.document.buffers.as_ptr() as usize;self.descriptor_count=snapshot.document.buffers.len();self.rows=snapshot.buffers.as_ptr() as usize;self.row_count=snapshot.buffers.len();}
  Ok(self.cursor.step(snapshot))
 }
 pub(super) fn empty(&self)->bool{self.binding.is_none()||self.closed}
 pub(super) fn close_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("Add destination retirement source changed").into())}if self.empty(){return Ok(true)}let demand=self.close_demands();let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth<demand.depth||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(progress)?;self.closed=true;Ok(true)
 }
}
#[path="append-destination-tests.rs"]
mod tests;

//! 🔎️ Source-bound paid Add reference-tail traversal, test-mounted only.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::composite::{ReferenceTail,ReferenceStep};
use std::mem::size_of;
#[derive(Default)]
pub(super) struct AppendReferences { cursor:ReferenceTail,binding:Option<OriginalSourceBinding>,snapshot:usize,closed:bool }
impl AppendReferences {
 pub(super) fn quote()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()}}
 pub(super) fn advance(&mut self,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<ReferenceStep,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closed||self.binding.is_some_and(|binding|!binding.matches(cx)||self.snapshot!=snapshot as *const _ as usize){return Err(ValueError::invariant("Add reference original changed").into())}
  let progress=Self::quote();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(ReferenceStep::Pending)}
  cx.consume_fuel(1);cx.consume_retained(progress)?;if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.snapshot=snapshot as *const _ as usize}Ok(self.cursor.step(&snapshot.document))
 }
 pub(super) fn empty(&self)->bool{self.binding.is_none()||self.closed}
 pub(super) fn close_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("Add reference retirement source changed").into())}if self.empty(){return Ok(true)}let demand=self.close_demands();let progress=Self::quote();if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth<demand.depth||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(progress)?;self.closed=true;Ok(true)
 }
}
#[path="append-reference-tests.rs"]
mod tests;

//! 📐️ Paid scalar view placement for retained Add planning.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,ValueError};
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::composite::{binary_placement,BinaryPlacement};
use std::mem::size_of;
#[derive(Default)]
pub(super) struct Placement { binding:Option<OriginalSourceBinding>,start:usize,staged:usize,maximum:usize,closed:bool }
impl Placement {
 pub(super) fn quote()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>()+size_of::<BinaryPlacement>(),..Default::default()}}
 pub(super) fn step(&mut self,start:usize,maximum:usize,length:usize,cx:&mut StepContext<'_>)->Result<Option<BinaryPlacement>,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closed||self.binding.is_some_and(|b|!b.matches(cx))||self.binding.is_some()&&(self.start!=start||self.maximum!=maximum){return Err(ValueError::invariant("placement source changed").into())}let p=Self::quote();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(None)}let next=binary_placement(start,self.staged,length,maximum).ok_or_else(||ValueError::invariant("view placement refused"))?;cx.consume_fuel(1);cx.consume_retained(p)?;if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.start=start;self.maximum=maximum}self.staged=next.staged_length;Ok(Some(next))
 }
 pub(super) fn empty(&self)->bool{self.closed||self.binding.is_none()}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|b|!b.matches(cx)){return Err(ValueError::invariant("placement retirement source changed").into())}if self.closed||self.binding.is_none(){return Ok(true)}let p=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(p)?;self.closed=true;Ok(true)}
}
#[path="placement-tests.rs"] mod tests;

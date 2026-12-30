//! 🧭️ Original-source paid owner for model view admission.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{io::view_admission::{ViewAdmission,ViewAdmissionStep},schema::snapshot_root::GltfSnapshot};
use std::mem::size_of;
const WORK:u64=1+"EXT_meshopt_compression".len() as u64;
#[derive(Default)]
pub(super) struct OwnedViewAdmission { cursor:ViewAdmission,binding:Option<OriginalSourceBinding>,source:usize,views:usize,view_count:usize,rows:usize,row_count:usize,view:usize,maximum:usize,started:bool,closed:bool }
impl OwnedViewAdmission {
 pub(super) fn quote()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()}}
 fn bound(&self,s:&GltfSnapshot,index:usize,maximum:usize,cx:&StepContext<'_>)->bool{self.binding.is_none_or(|b|b.matches(cx)&&self.source==s as *const _ as usize&&self.views==s.document.buffer_views.as_ptr() as usize&&self.view_count==s.document.buffer_views.len()&&self.rows==s.buffers.as_ptr() as usize&&self.row_count==s.buffers.len()&&self.view==index&&self.maximum==maximum)}
 pub(super) fn advance(&mut self,s:&GltfSnapshot,index:usize,maximum:usize,cx:&mut StepContext<'_>)->Result<ViewAdmissionStep,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closed||!self.bound(s,index,maximum,cx){return Err(ValueError::invariant("view admission original changed").into())}let progress=Self::quote();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()<WORK||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(ViewAdmissionStep::Pending)}cx.consume_fuel(WORK);cx.consume_retained(progress)?;
  if !self.started{self.binding=Some(OriginalSourceBinding::borrow(cx));self.source=s as *const _ as usize;self.views=s.document.buffer_views.as_ptr() as usize;self.view_count=s.document.buffer_views.len();self.rows=s.buffers.as_ptr() as usize;self.row_count=s.buffers.len();self.view=index;self.maximum=maximum;self.started=true}Ok(self.cursor.step(&s.document,&s.buffers,index,maximum))
 }
 pub(super) fn empty(&self)->bool{!self.started||self.closed}
 pub(super) fn close_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.binding.is_some_and(|b|!b.matches(cx)){return Err(ValueError::invariant("view admission retirement source changed").into())}if self.empty(){return Ok(true)}let progress=Self::quote();if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(progress)?;self.closed=true;Ok(true)
 }
}
#[path="view-admission-tests.rs"]
mod tests;

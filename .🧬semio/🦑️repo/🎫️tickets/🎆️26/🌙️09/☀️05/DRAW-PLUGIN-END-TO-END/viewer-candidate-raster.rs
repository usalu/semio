//! 🎬 Candidate-scene raster stage held by the original geometry job.
use semio_s_artifact_draw_drawing_scene::{asset::{PreparedRasterSourceWork,PreparedRasterUri},identity::SceneIdentity,preparation::DocumentScenePlan};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
fn fault()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.candidate-raster-stale")}
/// 🧷 The work retains its raster lease and exact plan/build until paid close.
pub struct CandidateRasterSource{source:SceneIdentity,build:u64,index:usize,plan:usize,work:PreparedRasterSourceWork}
impl CandidateRasterSource{
 /// 🎟️ Admits one candidate asset with the source worker's original funded lease.
 pub fn admit(source:SceneIdentity,build:u64,index:usize,plan:&DocumentScenePlan,png_limit:usize,uri_limit:usize,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Self,RetainedCloneProgress)>>{
  if !source.matches(source)||build==0{return RetainedWorkOutcome{result:Err(fault()),work:0}}
  let Some(asset)=plan.assets.get(index)else{return RetainedWorkOutcome{result:Err(fault()),work:0}};
  let bytes=PreparedRasterSourceWork::admission_copy_bytes()+std::mem::size_of::<Self>();
  if grant.maximum_items<4||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return RetainedWorkOutcome{result:Ok(None),work:0}}
  let turn=PreparedRasterSourceWork::admit(source,index,asset,png_limit,uri_limit,grant);
  match turn.result{Err(e)=>RetainedWorkOutcome{result:Err(e),work:turn.work},Ok(None)=>RetainedWorkOutcome{result:Ok(None),work:turn.work},Ok(Some((work,mut progress)))=>{progress.copied_items+=1;progress.copied_bytes+=std::mem::size_of::<Self>();RetainedWorkOutcome{result:Ok(Some((Self{source,build,index,plan:std::ptr::from_ref(plan) as usize,work},progress))),work:turn.work+1}}}
 }
 fn current(&self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan)->bool{
  self.source.matches(source)&&self.build==build&&self.plan==std::ptr::from_ref(plan) as usize&&plan.assets.get(self.index).is_some_and(|asset|self.work.source().is_some_and(|held|std::ptr::eq(held,asset.image.as_ref())))
 }
 pub fn output_ready(&self)->bool{self.work.output_ready()}
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.work.demands(body)}
 /// ▶️ The caller settles the returned retained progress and work on the original turn.
 pub fn advance(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,body:usize,grant:RetainedCloneGrant)->RetainedWorkOutcome{
  if !self.current(source,build,plan){return RetainedWorkOutcome{result:Err(fault()),work:0}}self.work.advance(body,grant)
 }
 /// ⛽️ Advances one original turn, debiting actual child work and its retained receipt.
 pub fn advance_original(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,cx:&mut semio_framework_job::StepContext<'_>)->Result<RetainedCloneStep,semio_framework_job::OriginalTurnFailure>{
  if cx.should_yield()||cx.fuel_remaining()<43{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let body=usize::try_from(cx.fuel_remaining().min(4096)).unwrap_or(4096);
  let turn=self.advance(source,build,plan,body,cx.retained_grant());
  semio_framework_job::receive_original_retained_work(cx,turn)
 }
 /// 📤️ The source must still be the same candidate before the funded URI moves.
 pub fn take(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(PreparedRasterUri,RetainedCloneProgress)>>{
  if !self.current(source,build,plan){return RetainedWorkOutcome{result:Err(fault()),work:0}}self.work.take_output(source,self.index,grant)
 }
 pub fn cancel(&mut self){self.work.cancel()}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.work.close_demands(body)}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{self.work.close_step(body,effect)}
 pub fn terminal_is_empty(&self)->bool{self.work.terminal_is_empty()}
}

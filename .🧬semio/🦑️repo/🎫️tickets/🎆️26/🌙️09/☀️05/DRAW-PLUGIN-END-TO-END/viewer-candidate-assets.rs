//! 🧮 Progressive candidate-owned image URI table for the mounted geometry job.
use super::candidate_raster::CandidateRasterSource;
use semio_s_artifact_draw_drawing_scene::{asset::PreparedRasterUri,identity::SceneIdentity,preparation::DocumentScenePlan};
use semio_framework_job::{StepContext,OriginalTurnFailure,receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_plugin::{PluginLifecycleFailure,app::{plugin_pay_unit,plugin_settle_poll}};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.candidate-assets-invalid")}
/// 🧺 Every partial URI and active source stays inside the candidate shell.
pub struct CandidateAssets{
 source:SceneIdentity,build:u64,plan:usize,maximum_png_bytes:usize,maximum_uri_bytes:usize,
 slots:Option<Vec<PreparedRasterUri>>,active:Option<CandidateRasterSource>,retiring:Option<ControlledRetirement<Vec<PreparedRasterUri>>>,
 next:usize,draining:bool,closing:bool,
}
impl CandidateAssets{
 /// 🌱 Construction is allocation-free; the table grows only on a funded original turn.
 pub fn new(source:SceneIdentity,build:u64,plan:&DocumentScenePlan,maximum_png_bytes:usize,maximum_uri_bytes:usize)->Self{
  Self{source,build,plan:std::ptr::from_ref(plan) as usize,maximum_png_bytes,maximum_uri_bytes,slots:Some(Vec::new()),active:None,retiring:None,next:0,draining:false,closing:false}
 }
 fn valid(&self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan)->bool{self.source.matches(source)&&build!=0&&self.build==build&&self.plan==std::ptr::from_ref(plan) as usize}
 pub fn ready(&self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan)->bool{!self.closing&&self.valid(source,build,plan)&&self.next==plan.assets.len()&&self.active.is_none()&&self.slots.is_some()}
 /// ▶️ Executes at most one funded admission, encoding, take or close action.
 pub fn advance(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.closing||!self.valid(source,build,plan){return Err(invalid().into())}
  if cx.should_yield(){return Ok(false)}
  if self.draining{
   let active=self.active.as_mut().ok_or_else(invalid)?;
   if active.terminal_is_empty(){
    let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<CandidateRasterSource>>()+std::mem::size_of::<bool>();
    if g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes||cx.fuel_remaining()==0{return Ok(false)}
    self.active=None;self.draining=false;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
   }
   let g=cx.retained_grant();let body=g.maximum_copy_bytes.min(4096).max(1);let demand=active.close_demands(body)?;
   if cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth<demand.depth||g.maximum_copy_bytes<demand.copy_bytes||g.maximum_capacity_bytes<demand.capacity_bytes||g.maximum_release_bytes<demand.release_bytes{return Ok(false)}
   let Some((poll,performed))=cx.with_original_effect(g,|_,effect|active.close_step(body,effect))?else{return Ok(false)};
   let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};
   if performed>turn.work{return Err(invalid().into())}
   receive_original_retained_work(cx,turn)?;return Ok(false)
  }
  let slots=self.slots.as_mut().ok_or_else(invalid)?;
  if slots.capacity()<plan.assets.len(){
   let capacity=plan.assets.len().checked_mul(std::mem::size_of::<PreparedRasterUri>()).ok_or_else(invalid)?;
   let g=cx.retained_grant();if g.maximum_items==0||g.maximum_depth==0||g.maximum_capacity_bytes<capacity||cx.fuel_remaining()==0{return Ok(false)}
   let result=slots.try_reserve_exact(plan.assets.len());
   let progress=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:slots.capacity()*std::mem::size_of::<PreparedRasterUri>(),..Default::default()};
   cx.consume_retained(progress)?;cx.consume_fuel(1);if result.is_err(){return Err(invalid().into())}return Ok(false)
  }
  if self.next==plan.assets.len(){return Ok(true)}
  if self.active.is_none(){
   let grant=cx.retained_grant();let overhead=std::mem::size_of::<Option<CandidateRasterSource>>();
   if grant.maximum_items<5||grant.maximum_copy_bytes<overhead||grant.maximum_depth==0||cx.fuel_remaining()<5{return Ok(false)}
   let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};
   let turn=CandidateRasterSource::admit(source,build,self.next,plan,self.maximum_png_bytes,self.maximum_uri_bytes,child);
   let mut work=turn.work;let result=match turn.result{Err(e)=>Err(e),Ok(None)=>Ok(RetainedCloneStep::Progress(Default::default())),Ok(Some((owner,mut progress)))=>{self.active=Some(owner);progress.copied_items+=1;progress.copied_bytes+=overhead;work+=1;Ok(RetainedCloneStep::Progress(progress))}};
   receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;return Ok(false)
  }
  let active=self.active.as_mut().ok_or_else(invalid)?;
  if !active.output_ready(){active.advance_original(source,build,plan,cx)?;return Ok(false)}
  let grant=cx.retained_grant();let overhead=std::mem::size_of::<PreparedRasterUri>()+std::mem::size_of::<usize>()+std::mem::size_of::<bool>();
  if grant.maximum_items<3||grant.maximum_copy_bytes<overhead||grant.maximum_depth==0||cx.fuel_remaining()<3{return Ok(false)}
  let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};
  let turn=active.take(source,build,plan,child);
  let mut work=turn.work;let result=match turn.result{Err(e)=>Err(e),Ok(None)=>Ok(RetainedCloneStep::Progress(Default::default())),Ok(Some((uri,mut progress)))=>{slots.push(uri);active.cancel();self.next+=1;self.draining=true;progress.copied_items+=1;progress.copied_bytes+=overhead;work+=1;Ok(RetainedCloneStep::Progress(progress))}};
  receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(false)
 }
 /// 📤️ The caller must retain the exact plan and settle the returned move on the original turn.
 pub fn take(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,grant:RetainedCloneGrant)->Option<(Vec<PreparedRasterUri>,RetainedCloneProgress)>{
  let bytes=std::mem::size_of::<Option<Vec<PreparedRasterUri>>>()+std::mem::size_of::<Vec<PreparedRasterUri>>();
  if !self.ready(source,build,plan)||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return None}
  Some((self.slots.take()?,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
 pub fn cancel(&mut self){self.closing=true;if let Some(work)=self.active.as_mut(){work.cancel()}}
 pub fn terminal_is_empty(&self)->bool{self.active.as_ref().is_none_or(CandidateRasterSource::terminal_is_empty)&&self.slots.is_none()&&self.retiring.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
 /// 📏️ Quotes the next retirement item; the shell pays its separate wrapper movement.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(active)=&self.active{if !active.terminal_is_empty(){return active.close_demands(body)}return Ok(RetirementDemand{depth:1,..Default::default()})}
  if let Some(retiring)=&self.retiring{if !retiring.terminal_is_empty(){return retiring.next_demand(body)}return Ok(RetirementDemand{depth:1,..Default::default()})}
  if self.slots.is_some(){return Ok(RetirementDemand{depth:1,..Default::default()})}Ok(Default::default())
 }
 /// ♻️ Returns one owned worker or table retirement step to the mounted lifecycle.
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{
  if !self.closing{return Err(invalid().into())}
  if let Some(active)=self.active.as_mut(){if !active.terminal_is_empty(){return plugin_settle_poll(active.close_step(body,effect))}plugin_pay_unit(effect)?;self.active=None;return Ok(RetainedCloneStep::Progress(Default::default()))}
  if let Some(retiring)=self.retiring.as_mut(){if !retiring.terminal_is_empty(){return plugin_settle_poll(retiring.step(body,effect))}plugin_pay_unit(effect)?;self.retiring=None;return Ok(RetainedCloneStep::Progress(Default::default()))}
  if self.slots.is_some(){plugin_pay_unit(effect)?;self.retiring=Some(ControlledRetirement::retain(self.slots.take().unwrap()));return Ok(RetainedCloneStep::Progress(Default::default()))}
  Ok(RetainedCloneStep::Complete(Default::default()))
 }
}

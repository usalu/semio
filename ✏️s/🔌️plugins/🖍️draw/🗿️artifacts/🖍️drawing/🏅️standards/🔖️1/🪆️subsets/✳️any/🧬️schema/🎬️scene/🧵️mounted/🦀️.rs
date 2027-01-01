//! 🧵️ Retained document geometry drives every app that shows a drawing through the real reactor.
extern crate semio_os_kernel as store;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use semio_s_artifact_draw_drawing_scene::identity::admission::{scene_admission, SceneAdmissionStatus};
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentVectorJob, DocumentVectorRetirement, DocumentSceneLimits, DocumentAlgorithmLimits, DocumentSceneNode, DocumentScenePlan, RasterDetailSelection, RasterRefinementBudget};
use semio_s_artifact_draw_drawing_scene::keys::{scene_delta, SceneDelta, SceneKeyScan, SceneKeys};
use semio_s_artifact_draw_drawing_scene::retirement::ScenePlanCloseJob;
use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
use semio_s_artifact_draw_drawing_scene_paint::scene::{ScenePaintJob, ScenePaintRetirement, PreparedScene, PreparedSceneCloseJob, PaintedSceneLimits};
use semio_framework::kernel::{Effect,JobPlacement};
use semio_plugin::{AppRenderOperationContext,Fault,PluginLifecycleFailure,PluginLifecycleStep};
use semio_plugin::app::{original_lifecycle_effect_step,plugin_pay_unit,plugin_settle_poll};
use semio_plugin::reactor::jobs::{BoundedJob,BoundedJobFactory,IoRunControl,JobStep,SqliteSnapshotControl};
use semio_framework_job::{OriginalDomainFailure,OriginalTurnFailure,StepContext};
use std::{cell::RefCell,rc::Rc};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
pub use semio_s_artifact_draw_drawing_scene_canvas_output::excess;
pub use semio_s_artifact_draw_drawing_scene_canvas_output::candidates;
use candidates::SceneCandidates;
use semio_s_artifact_draw_drawing_scene_canvas_output::lane::SceneLaneBytes;
pub use semio_s_artifact_draw_drawing_scene_canvas_output::lane::{LaneSegment,LaneView};
#[path="📃scene-json-source/🦀️.rs"]
mod scene_json_source;
use scene_json_source::RasterText;
#[path="🗺scene-bindings/🦀️.rs"]
mod scene_bindings;
#[path="✍scene-json-turn/🦀️.rs"]
mod scene_json_turn;
#[path="🖼️candidate-assets/🦀️.rs"]
mod candidate_assets;
#[path="🧮candidate-json/🦀️.rs"]
mod candidate_json;
#[path="🖼️publication/🦀️.rs"]
mod publication;
#[path="🔎️picker-jobs/🦀️.rs"]
mod picker_jobs;
pub use picker_jobs::{PickerInterest,PickerPreview,set_picker_interest,take_picker_retry,with_picker_preview};
use semio_s_artifact_draw_drawing_scene_canvas_output::picker_previews::{PickerPreviews,PickerReuse,PickerReuseStatus};
const KIND:&str="semio.draw.mounted-vector";
const INSTANCES:usize=64;
#[path="🧮️occupancy/🦀️.rs"]
mod occupancy;
const SHELLS:usize=256;
const TAG:u64=0x000d_0000_0000_0000;
const COUNTER_MAX:u64=u32::MAX as u64;
pub fn identity(render:AppRenderOperationContext)->SceneIdentity{SceneIdentity{instance:render.app_instance_id,base:render.base_revision.0,generation:render.generation.0,revision:render.canonical_base_revision}}
/// 📏️ The coarsest flatness every canvas consumer accepts: picking asks for a tenth of a pixel at the largest camera zoom.
pub const CANVAS_FLATNESS:f64=0.1/32.0;
pub const BASE_RASTER_SIDE:u32=2048;
pub const DETAIL_RASTER_SIDE:u32=3072;
pub fn limits()->DocumentSceneLimits{Default::default()}
pub fn algorithms()->DocumentAlgorithmLimits{Default::default()}
pub fn paint_limits()->PaintedSceneLimits{PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:excess::SCENE_MAX_POINTS,max_contours:65536,max_work:1000000000}}
#[derive(Clone,Copy)]
struct PublicationPlan<'a>{owner:usize,assets:&'a [RasterSceneAsset],nodes:&'a [DocumentSceneNode]}
#[derive(Clone,Copy,PartialEq,Eq,semio_framework_value::RetireOwned)]
struct PublicationPlanBinding{owner:usize,assets:usize,asset_count:usize,nodes:usize,node_count:usize}
impl<'a> From<&'a DocumentScenePlan> for PublicationPlan<'a>{
 fn from(plan:&'a DocumentScenePlan)->Self{Self::using_nodes(plan,&plan.nodes)}
}
impl<'a> PublicationPlan<'a>{
 fn using_nodes(plan:&'a DocumentScenePlan,nodes:&'a [DocumentSceneNode])->Self{Self{owner:std::ptr::from_ref(plan) as usize,assets:&plan.assets,nodes}}
 fn binding(self)->PublicationPlanBinding{
  PublicationPlanBinding{owner:self.owner,assets:self.assets.as_ptr() as usize,asset_count:self.assets.len(),nodes:self.nodes.as_ptr() as usize,node_count:self.nodes.len()}
 }
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum RasterDemand{All,Assets(RasterDetailSelection)}
impl RasterDemand{
 fn selection(self)->Option<RasterDetailSelection>{match self{Self::All=>None,Self::Assets(selection)=>Some(selection)}}
 fn covers(self,wanted:Self)->bool{match(self,wanted){
  (Self::All,_)=>true,
  (Self::Assets(shown),Self::Assets(wanted))=>shown.covers(wanted),
  (Self::Assets(_),Self::All)=>false,
 }}
}
#[derive(Clone,Copy)]
struct RefinementBudget{baseline_job:u64,additional_bytes:usize,demand:RasterDemand}
struct State{
 identity:SceneIdentity,job_id:u64,side:u32,refinement:bool,refinement_budget:Option<RefinementBudget>,producer:Option<DocumentVectorJob<'static>>,cache:Option<ScenePaintJob>,paint_cleanup:Option<ScenePaintRetirement>,cleanup:Option<DocumentVectorRetirement<'static>>,returned:Option<ControlledRetirement<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>>,
 visual:Option<PreparedScene>,previews:PickerPreviews,picker_reuse:PickerReuse,publication:Option<publication::Publication>,discard:Option<PreparedSceneCloseJob>,raw_discard:Option<ScenePlanCloseJob>,cancelled:bool,work:u64,
 scan:Option<SceneKeyScan>,keys:Option<SceneKeys>,delta:Option<SceneDelta>,basis:Option<u64>,decided:bool,staged:Option<DocumentScenePlan>,alias:Option<SceneIdentity>,candidates:SceneCandidates,indexing:bool,
}
impl State{
 /// 🔬️ Detail is admitted only when the exact screen baseline has a reduced raster, so it has no authored trace requiring Whole pixels.
 fn new(identity:SceneIdentity,job_id:u64,read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,side:u32,refinement_budget:Option<RefinementBudget>)->Self{
  let mut requested=limits();
  let refinement=refinement_budget.is_some();
  let producer=if refinement{
   let baseline_pictures=requested.pictures;
   requested.pictures=semio_s_artifact_draw_drawing_scene::picture::PicturePixels::ScreenSide(side);
   DocumentVectorJob::from_raster_snapshot_read(read,requested,algorithms(),false,baseline_pictures)
  }else{DocumentVectorJob::from_snapshot_read(read,requested,algorithms())};
  Self{identity,job_id,side,refinement,refinement_budget,producer:Some(producer),cache:None,paint_cleanup:None,cleanup:None,returned:None,visual:None,previews:PickerPreviews::default(),picker_reuse:PickerReuse::default(),publication:None,discard:None,raw_discard:None,cancelled:false,work:0,scan:(!refinement).then(||SceneKeyScan::new(limits().max_nodes,limits().max_references)),keys:None,delta:None,basis:None,decided:false,staged:None,alias:None,candidates:Default::default(),indexing:false}}
 fn transfer(&mut self,adopt:bool){if !adopt{if let Some(publication)=&mut self.publication{publication.cancel();}}if let Some(mut cache)=self.cache.take(){if !adopt{cache.cancel();}let(cleanup,output)=cache.into_retirement();self.paint_cleanup=Some(cleanup);if adopt{self.visual=Some(output.expect("only complete cache output may publish"));}else if let Some(scene)=output{self.discard=Some(PreparedSceneCloseJob::new(scene));}}if let Some(job)=self.producer.take(){let(cleanup,output)=job.into_retirement();self.cleanup=Some(cleanup);if let Some(plan)=output{self.raw_discard=Some(ScenePlanCloseJob::new(plan));}}if let Some(plan)=self.staged.take(){self.raw_discard=Some(ScenePlanCloseJob::new(plan));}}
 fn cleanup_pending(&self)->bool{self.cancelled&&(self.publication.is_some()||!self.previews.terminal_is_empty())||self.paint_cleanup.is_some()||self.discard.is_some()||self.raw_discard.is_some()||self.cleanup.is_some()||self.returned.is_some()}
 fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{
  let grant=effect.grant();
  if grant.maximum_items==0||grant.maximum_depth==0{return Ok(RetainedCloneStep::Progress(Default::default()));}
  let progress=RetainedCloneProgress{copied_items:1,..Default::default()};
  if let Some(child)=&mut self.returned{
   if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect));}
   plugin_pay_unit(effect)?;
   self.returned=None;
  }else if let Some(read)=self.cleanup.as_mut().and_then(DocumentVectorRetirement::release_snapshot_read){
   plugin_pay_unit(effect)?;
   self.returned=Some(ControlledRetirement::retain(read));
  }else if let Some(child)=&mut self.paint_cleanup{
   if !child.terminal_is_empty(){return plugin_settle_poll(child.close_step(body,effect));}
   plugin_pay_unit(effect)?;
   self.paint_cleanup=None;
  }else if self.cancelled&&!self.previews.terminal_is_empty(){
   return self.previews.close_step(body,effect);
  }else if self.cancelled&&self.publication.is_some(){
   let child=self.publication.as_mut().unwrap();
   if !child.terminal_is_empty(){return child.close_step(body,effect);}
   plugin_pay_unit(effect)?;
   self.publication=None;
  }else if let Some(child)=&mut self.discard{
   if !child.terminal_is_empty(){return plugin_settle_poll(child.close_step(body,effect));}
   plugin_pay_unit(effect)?;
   self.discard=None;
  }else if let Some(child)=&mut self.raw_discard{
   if !child.terminal_is_empty(){return plugin_settle_poll(child.close_step(body,effect));}
   plugin_pay_unit(effect)?;
   self.raw_discard=None;
  }else if let Some(child)=&mut self.cleanup{
   if !child.private_is_empty(){return plugin_settle_poll(child.close_step(body,effect));}
   plugin_pay_unit(effect)?;
   self.cleanup=None;
  }else{
   return Ok(RetainedCloneStep::Complete(Default::default()));
  }
  Ok(if self.cleanup_pending(){RetainedCloneStep::Progress(progress)}else{RetainedCloneStep::Complete(progress)})
 }
 fn demands(&self,body:usize)->Result<[usize;4],ValueError>{
  macro_rules! child{($child:expr)=>{if let Some(child)=$child{if child.terminal_is_empty(){return Ok([0,0,0,1]);}let demand=child.next_demand(body)?;return Ok([demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,demand.depth]);}}}
  child!(&self.returned);
  if self.cleanup.as_ref().is_some_and(DocumentVectorRetirement::source_pending){return Ok([0,0,0,1]);}
  child!(&self.paint_cleanup);
  if self.cancelled&&!self.previews.terminal_is_empty(){let demand=self.previews.close_demands(body)?;return Ok([demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,demand.depth]);}
  if self.cancelled{if let Some(child)=&self.publication{if child.terminal_is_empty(){return Ok([0,0,0,1]);}let demand=child.close_demand(body)?;return Ok([demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,demand.depth]);}}
  child!(&self.discard);child!(&self.raw_discard);child!(&self.cleanup);
  Ok([0;4])
 }
 fn begin_close(&mut self){self.cancelled=true;self.indexing=false;self.candidates=Default::default();self.transfer(false);if let Some(scene)=self.visual.take(){self.discard=Some(PreparedSceneCloseJob::new(scene));}}
 fn empty(&self)->bool{self.producer.is_none()&&self.cache.is_none()&&self.paint_cleanup.is_none()&&self.cleanup.is_none()&&self.returned.is_none()&&self.visual.is_none()&&self.publication.is_none()&&self.discard.is_none()&&self.raw_discard.is_none()&&self.staged.is_none()&&self.previews.terminal_is_empty()}
}
#[derive(Clone,Copy)]
enum PreparationFailure { Unclassified, Limit(excess::SceneExcess) }
#[derive(Clone,Copy)]
struct Instance{identity:SceneIdentity,candidate:Option<usize>,visual:Option<usize>,detail:Option<usize>,pending:Option<usize>,pending_side:u32,pending_budget:Option<RefinementBudget>,wanted:Option<RasterDemand>,blocked_demand:Option<RasterDemand>,raster_retry:bool,cancel_job:Option<u64>,failure:Option<PreparationFailure>,properties_refresh:bool}
struct Registry{instances:[Option<Instance>;INSTANCES],shells:[Rc<RefCell<Option<State>>>;SHELLS],retiring:[bool;SHELLS],occupied:occupancy::Occupancy,counter:u64,cursor:usize}
impl Registry{fn new()->Self{Self{instances:[None;INSTANCES],shells:std::array::from_fn(|_|Rc::new(RefCell::new(None))),retiring:[false;SHELLS],occupied:Default::default(),counter:0,cursor:0}}
 fn instance_index(&self,instance:u32)->Option<usize>{(0..INSTANCES).map(|offset|(instance as usize%INSTANCES+offset)%INSTANCES).find(|&index|self.instances[index].is_some_and(|entry|entry.identity.instance==instance))}
 fn instance_slot(&self,instance:u32)->Option<usize>{let mut vacant=None;for offset in 0..INSTANCES{let index=(instance as usize%INSTANCES+offset)%INSTANCES;match self.instances[index]{Some(entry) if entry.identity.instance==instance=>return Some(index),None if vacant.is_none()=>vacant=Some(index),_=>{}}}vacant}
 fn instance(&self,instance:u32)->Option<Instance>{self.instance_index(instance).and_then(|index|self.instances[index])}
 #[cfg(test)]
 fn instance_mut(&mut self,instance:u32)->Option<&mut Instance>{let index=self.instance_index(instance)?;self.instances[index].as_mut()}
 fn occupied_shells(&self)->impl Iterator<Item=(usize,&Rc<RefCell<Option<State>>>)>{self.occupied.from(0).map(|slot|(slot,&self.shells[slot]))}
 fn free_shell(&self)->Option<usize>{
  self.shells.iter().enumerate().find_map(|(slot,shell)|(!self.retiring[slot]
   &&shell.try_borrow().is_ok_and(|owner|owner.is_none())
   &&!self.instances.iter().flatten().any(|entry|entry.pending==Some(slot))).then_some(slot))
 }
 fn raster_retry_ready(&self,instance:u32)->bool{
  self.instance(instance).is_some_and(|entry|entry.raster_retry&&entry.visual.is_some()&&entry.pending.is_none()&&entry.candidate.is_none())
   &&self.free_shell().is_some()
 }
}
thread_local!{static MOUNTED:RefCell<Registry>=RefCell::new(Registry::new());}
struct GeometryJob{shell:Rc<RefCell<Option<State>>>,slot:usize,identity:SceneIdentity,job:u64,input:Option<Vec<u8>>,restored:Option<Vec<u8>>}
fn fail_current(identity:SceneIdentity,slot:usize,refinement:Option<RefinementBudget>,reason:Option<&str>){MOUNTED.with(|r|{let mut r=r.borrow_mut();let Some(index)=r.instance_index(identity.instance)else{return};if let Some(mut i)=r.instances[index].filter(|i|i.identity.matches(identity)&&i.candidate==Some(slot)){if let Some(budget)=refinement{i.raster_retry=false;i.blocked_demand=Some(budget.demand);i.candidate=None;r.retiring[slot]=true;}else{i.failure=Some(reason.and_then(excess::preparation_limit).map_or(PreparationFailure::Unclassified,PreparationFailure::Limit));i.properties_refresh=true;}r.instances[index]=Some(i);}});}
fn retire_visual(registry:&mut Registry,slot:usize){registry.retiring[slot]=true;let mut gone=false;if let Ok(mut owner)=registry.shells[slot].try_borrow_mut(){if let Some(state)=owner.as_mut(){state.begin_close();if state.empty(){*owner=None;gone=true;}}}if gone{registry.retiring[slot]=false;registry.occupied.clear(slot);}}
/// 🔁️ The complete previous picture of the instance, if it is another shell than the candidate's own.
fn visual_shell(identity:SceneIdentity,slot:usize)->Option<Rc<RefCell<Option<State>>>>{MOUNTED.with(|r|{let r=r.borrow();let visual=r.instance(identity.instance)?.visual.filter(|visual|*visual!=slot)?;Some(r.shells[visual].clone())})}
/// 🚚️ Moves the reused geometry out of the previous picture at publication: `None` while that shell is busy, `Some(false)` when the source is gone or no longer matches.
fn adopt(identity:SceneIdentity,slot:usize,cache:&mut ScenePaintJob,previews:&mut PickerPreviews,probe:&mut PickerReuse,cx:&mut StepContext<'_>)->Option<bool>{
 let needs_geometry=cache.reused_count()!=0;
 if !needs_geometry&&cache.result().is_ok_and(|scene|scene.plan.assets.is_empty()){return Some(true)}
 let Some(old)=visual_shell(identity,slot)else{return Some(!needs_geometry)};
 let Ok(mut owner)=old.try_borrow_mut()else{return None};
 let Some(previous)=owner.as_mut()else{return Some(!needs_geometry)};
 let Some(scene)=previous.visual.as_mut()else{return Some(!needs_geometry)};
 let status=cache.result().ok().filter(|_|!previous.cancelled).and_then(|candidate|probe.advance(previous.job_id,&previous.previews,&scene.plan.assets,&candidate.plan.assets,cx).ok());
 if matches!(status,Some(PickerReuseStatus::Pending)){return None}
 if needs_geometry&&!cache.adopt_reused(scene){return Some(false)}
 if matches!(status,Some(PickerReuseStatus::Ready)){
  let _=probe.transfer(previous.job_id,&mut previous.previews,previews,cx);
 }
 Some(true)
}
/// 🧮️ Compares the keys of a new revision with the visible picture; when no root changes geometry the picture answers queries for the new revision at once. `None` while the picture's shell is busy, `Some(None)` when the revision needs a full rebuild.
fn decide(identity:SceneIdentity,slot:usize,keys:&SceneKeys)->Option<Option<SceneDelta>>{
 let Some(old)=visual_shell(identity,slot)else{return Some(None)};
 let Ok(mut owner)=old.try_borrow_mut()else{return None};
 let Some(previous)=owner.as_mut().filter(|previous|previous.visual.as_ref().is_some_and(|scene|scene.flatness.to_bits()==CANVAS_FLATNESS.to_bits()))else{return Some(None)};
 if keys.roots.iter().any(|root|root.assets)||previous.keys.as_ref().is_some_and(|old|old.roots.iter().any(|root|root.assets)){return Some(None)}
 let delta=previous.keys.as_ref().and_then(|old|scene_delta(old,keys));
 if delta.as_ref().is_some_and(|delta|!delta.geometry){previous.alias=Some(identity);}
 Some(delta)
}
/// 🩹️ Moves the visible picture into the candidate and replaces the roots the revision changed: `None` while the picture's shell is busy, `Some(false)` when the picture is gone or the roots no longer fit.
fn patch(identity:SceneIdentity,slot:usize,state:&mut State)->Option<bool>{
 let Some(delta)=state.delta.as_ref()else{return Some(false)};
 let Some(old)=visual_shell(identity,slot)else{return Some(false)};
 let Ok(mut owner)=old.try_borrow_mut()else{return None};
 let Some(previous)=owner.as_mut()else{return Some(false)};
 let Some(scene)=previous.visual.as_mut()else{return Some(false)};
 let applied=match(state.cache.as_mut(),state.staged.as_mut()){
  (Some(cache),_)=>delta.geometry&&cache.patch_into(scene,&delta.roots,&paint_limits()),
  (None,Some(plan))=>!delta.geometry&&scene.patch_roots(&delta.roots,plan,None,&paint_limits()),
  _=>false,
 };
 if !applied{return Some(false)}
 state.basis=Some(previous.job_id);state.visual=previous.visual.take();state.candidates=std::mem::take(&mut previous.candidates);if let Some(scene)=state.visual.as_ref(){state.candidates.invalidate(scene,&delta.roots);}previous.keys=None;previous.alias=None;
 Some(true)
}
/// 🛑️ Retires the candidate and fails its job with `reason`.
fn abort(state:&mut State,identity:SceneIdentity,slot:usize,reason:&[u8])->JobStep{state.transfer(false);state.cancelled=true;fail_current(identity,slot,state.refinement_budget,None);JobStep::Failed(reason.to_vec())}
/// 🧲️ Indexes the published picture's snapping candidates within the turn's budget; the job ends with the last node.
fn index_candidates(state:&mut State,cx:&mut StepContext<'_>)->JobStep{
 let previous_work=state.work;
 while !cx.should_yield(){
  let cost=state.visual.as_ref().map_or(0,|scene|state.candidates.advance(scene)) as u64;
  if cost==0{state.indexing=false;return JobStep::Done(Vec::new());}
  state.work+=cost;
  let mut clock=cx.clock_stride();clock.note_work(cost);cx.restore_clock_stride(clock);
 }
 JobStep::Running((state.work!=previous_work).then(||state.work.to_le_bytes().to_vec()))
}
impl GeometryJob{
 fn advance(&mut self,cx:&mut StepContext<'_>)->JobStep{
  let (current,visual,wanted)=MOUNTED.with(|r|r.borrow().instance(self.identity.instance).filter(|i|i.identity.matches(self.identity)).map_or((false,false,None),|i|(i.candidate==Some(self.slot),i.visual==Some(self.slot),i.wanted)));
  let mut shell=match self.shell.try_borrow_mut(){Ok(shell)=>shell,Err(_)=>return JobStep::Running(None)};
  let Some(state)=shell.as_mut()else{return JobStep::Failed(b"drawing.geometry.owner-missing".to_vec())};
  if state.job_id!=self.job||!state.identity.matches(self.identity){return JobStep::Failed(b"drawing.geometry.factory-stale".to_vec());}
  if state.indexing{return if visual&&!state.cancelled{index_candidates(state,cx)}else{JobStep::Done(Vec::new())};}
  if !current||state.cancelled{state.transfer(false);fail_current(self.identity,self.slot,state.refinement_budget,None);return JobStep::Failed(b"drawing.geometry.cancelled".to_vec());}
  if state.refinement_budget.is_some_and(|budget|wanted.is_none_or(|wanted|!budget.demand.covers(wanted))){
   state.cancelled=true;state.transfer(false);
   MOUNTED.with(|r|{let mut r=r.borrow_mut();let Some(index)=r.instance_index(self.identity.instance)else{return};if let Some(mut i)=r.instances[index].filter(|i|i.identity.matches(self.identity)&&i.candidate==Some(self.slot)){i.candidate=None;i.raster_retry=i.wanted.is_some();i.blocked_demand=None;r.retiring[self.slot]=true;r.instances[index]=Some(i);}});
   return JobStep::Failed(b"drawing.raster-demand-superseded".to_vec());
  }
  let baseline = if state.refinement_budget.is_some() {
   let Some(baseline)=visual_shell(self.identity,self.slot)else{return abort(state,self.identity,self.slot,b"drawing.raster-baseline-missing")};
   Some(baseline)
  }else{None};
  let baseline_owner=match &baseline{
   Some(baseline)=>match baseline.try_borrow(){Ok(owner)=>Some(owner),Err(_)=>return JobStep::Running(None)},
   None=>None,
  };
  let (refinement,publication_baseline)=match state.refinement_budget{
   Some(budget)=>{
    let exact=baseline_owner.as_deref().and_then(Option::as_ref)
     .filter(|base|base.job_id==budget.baseline_job&&base.identity.matches(self.identity)&&!base.cancelled);
    let Some(base)=exact else{return abort(state,self.identity,self.slot,b"drawing.raster-baseline-stale")};
    let Some(visual)=base.visual.as_ref()else{return abort(state,self.identity,self.slot,b"drawing.raster-baseline-stale")};
    let budget=RasterRefinementBudget{baseline:&visual.plan.assets,additional_bytes:budget.additional_bytes,selection:budget.demand.selection()};
    let publication=base.publication.as_ref().filter(|publication|publication.ready()).map(|publication|(visual,publication));
    (Some(budget),publication)
   },
   None=>(None,None),
  };
  let previous_work=state.work;
  while !cx.should_yield(){
   if let Some(scan)=state.scan.as_mut(){
    let Some(document)=state.producer.as_ref().and_then(|producer|producer.document())else{return abort(state,self.identity,self.slot,b"drawing.geometry.owner-missing")};
    let(done,cost)=scan.step(document);
    let mut clock=cx.clock_stride();clock.note_work(cost);cx.restore_clock_stride(clock);
    if done{state.keys=state.scan.take().map(SceneKeyScan::finish);}
    continue;
   }
   if !state.decided{
    if state.refinement{state.decided=true;continue;}
    let Some(keys)=state.keys.as_ref()else{return abort(state,self.identity,self.slot,b"drawing.geometry.owner-missing")};
    let Some(delta)=decide(self.identity,self.slot,keys)else{return JobStep::Running(None)};
    if let Some(delta)=&delta{if state.producer.as_mut().is_none_or(|producer|producer.restrict(&delta.roots).is_err()){return abort(state,self.identity,self.slot,b"drawing.geometry.owner-missing")}}
    state.delta=delta;state.decided=true;
    continue;
   }
   if state.refinement&&state.staged.is_some(){
    let Some((base,baseline))=publication_baseline else{return abort(state,self.identity,self.slot,b"drawing.raster-baseline-missing")};
    let Some(producer)=state.producer.as_ref().filter(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision))else{return abort(state,self.identity,self.slot,b"drawing.geometry.stale-source")};
    let Some(document)=producer.document()else{return abort(state,self.identity,self.slot,b"drawing.raster-frame-source")};
    let Some(staged)=state.staged.as_ref().filter(|plan|plan.nodes.is_empty())else{return abort(state,self.identity,self.slot,b"drawing.raster-unexpected-nodes")};
    let plan=PublicationPlan::using_nodes(staged,&base.plan.nodes);
    if state.publication.is_none(){
     let bytes=std::mem::size_of::<Option<publication::Publication>>();let grant=cx.retained_grant();
     if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||cx.fuel_remaining()==0{return JobStep::Running(None)}
     state.publication=Some(publication::Publication::new_with_plan(self.identity,self.job,plan,document));
     if cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}).is_err(){return abort(state,self.identity,self.slot,b"drawing.raster-publication-funding")}
     cx.consume_fuel(1);state.work+=1;continue;
    }
    let publication=state.publication.as_mut().unwrap();
    if !publication.ready(){
     let before=cx.fuel_remaining();
     if publication.advance_rasters(plan,base,document,baseline,cx).is_err(){return abort(state,self.identity,self.slot,b"drawing.raster-publication-failed")}
     let actual=before.saturating_sub(cx.fuel_remaining());state.work+=actual;if actual==0{return JobStep::Running(None)}continue;
    }
    state.transfer(true);drop(shell);
    MOUNTED.with(|r|{let mut r=r.borrow_mut();let Some(index)=r.instance_index(self.identity.instance)else{return};if let Some(mut i)=r.instances[index]{if i.identity.matches(self.identity)&&i.candidate==Some(self.slot){if let Some(old)=i.detail.replace(self.slot){retire_visual(&mut r,old);}i.candidate=None;r.instances[index]=Some(i);}}});
    return JobStep::Done(Vec::new());
   }
   if state.cache.is_some()||state.staged.is_some(){
    if !state.producer.as_ref().is_some_and(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision)){state.transfer(false);state.cancelled=true;fail_current(self.identity,self.slot,state.refinement_budget,None);return JobStep::Failed(b"drawing.geometry.stale-source".to_vec());}
    if state.cache.as_ref().is_some_and(|cache|cache.result().is_err()){
     let old=if state.delta.is_none()&&!state.refinement{visual_shell(self.identity,self.slot)}else{None};
     let guard=old.as_ref().and_then(|shell|shell.try_borrow().ok());
     let source=guard.as_ref().and_then(|owner|(**owner).as_ref()).and_then(|owner|owner.visual.as_ref());
     let Some(cache)=state.cache.as_mut()else{return JobStep::Failed(b"drawing.geometry.owner-missing".to_vec())};let result=cache.advance_original_reusing(cx,source);let actual=cache.last_turn_work();state.work+=actual;match result{
      Ok(_)=>{if actual==0{return JobStep::Running(None);}}
      Err(error)=>{state.transfer(false);state.cancelled=true;fail_current(self.identity,self.slot,state.refinement_budget,Some(error.domain_message()));return JobStep::Failed(error.domain_message().as_bytes().to_vec());}
     }
    }
    if state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())||state.cache.is_none()&&state.staged.is_some(){
     if state.delta.is_none()&&state.cache.as_ref().and_then(|cache|cache.result().ok()).is_some_and(|scene|!scene.plan.assets.is_empty()){
      if state.publication.is_none(){
       let bytes=std::mem::size_of::<Option<publication::Publication>>();let grant=cx.retained_grant();
       if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||cx.fuel_remaining()==0{return JobStep::Running(None)}
       let plan=&state.cache.as_ref().unwrap().result().unwrap().plan;
       let Some(document)=state.producer.as_ref().and_then(|producer|producer.document())else{return abort(state,self.identity,self.slot,b"drawing.raster-frame-source")};
       state.publication=Some(publication::Publication::new(self.identity,self.job,plan,document));
       if cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}).is_err(){return abort(state,self.identity,self.slot,b"drawing.raster-publication-funding")}
       cx.consume_fuel(1);state.work+=1;continue;
      }
      if !state.publication.as_ref().unwrap().ready(){
       let before=cx.fuel_remaining();let scene=state.cache.as_ref().unwrap().result().unwrap();
       let Some(document)=state.producer.as_ref().and_then(|producer|producer.document())else{return abort(state,self.identity,self.slot,b"drawing.raster-frame-source")};
       if state.publication.as_mut().unwrap().advance(&scene.plan,scene,document,cx).is_err(){return abort(state,self.identity,self.slot,b"drawing.raster-publication-failed")}
       let actual=before.saturating_sub(cx.fuel_remaining());state.work+=actual;if actual==0{return JobStep::Running(None)}continue;
      }
     }
     let authority=state.producer.as_ref().is_some_and(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision));
     if authority&&state.delta.is_some(){match patch(self.identity,self.slot,state){None=>return JobStep::Running(None),Some(false)=>return abort(state,self.identity,self.slot,b"drawing.geometry.patch-lost"),Some(true)=>{}}}
     else if authority{let Some(cache)=state.cache.as_mut()else{return JobStep::Failed(b"drawing.geometry.owner-missing".to_vec())};let before=cx.fuel_remaining();let ready=adopt(self.identity,self.slot,cache,&mut state.previews,&mut state.picker_reuse,cx);state.work+=before.saturating_sub(cx.fuel_remaining());match ready{None=>return JobStep::Running(None),Some(false)=>{if cache.forgo_reuse(){state.picker_reuse=PickerReuse::default();continue;}state.transfer(false);state.cancelled=true;fail_current(self.identity,self.slot,state.refinement_budget,None);return JobStep::Failed(b"drawing.geometry.reuse-lost".to_vec());},Some(true)=>{}}}
     state.transfer(authority&&state.delta.is_none());if !authority{state.cancelled=true;fail_current(self.identity,self.slot,state.refinement_budget,None);return JobStep::Failed(b"drawing.geometry.stale-source".to_vec());}state.indexing=true;let refresh=state.visual.as_ref().is_some_and(|scene|!scene.plan.assets.is_empty());drop(shell);
     MOUNTED.with(|r|{let mut r=r.borrow_mut();let Some(index)=r.instance_index(self.identity.instance)else{return};if let Some(mut i)=r.instances[index]{if i.identity.matches(self.identity)&&i.candidate==Some(self.slot){if let Some(old)=i.visual.filter(|old|*old!=self.slot){retire_visual(&mut r,old);}if let Some(detail)=i.detail.take(){retire_visual(&mut r,detail);}i.visual=Some(self.slot);i.failure=None;i.properties_refresh|=refresh;r.instances[index]=Some(i);}}});return self.shell.try_borrow_mut().ok().and_then(|mut shell|shell.as_mut().filter(|state|state.indexing).map(|state|index_candidates(state,cx))).unwrap_or(JobStep::Done(Vec::new()));
    }
   }else{
    let Some(producer)=&mut state.producer else{return JobStep::Done(Vec::new())};
    match producer.advance_original_refining(cx,refinement){
     Ok(progress)=>{let actual=producer.last_turn_work();state.work+=actual;if actual==0{return JobStep::Running(None);}if progress.done{if !producer.snapshot_authority_matches(self.identity.generation,self.identity.revision){state.transfer(false);state.cancelled=true;fail_current(self.identity,self.slot,state.refinement_budget,None);return JobStep::Failed(b"drawing.geometry.stale-source".to_vec());}let Ok(plan)=producer.result()else{state.transfer(false);state.cancelled=true;fail_current(self.identity,self.slot,state.refinement_budget,None);return JobStep::Failed(b"drawing.geometry.owner-missing".to_vec())};if state.refinement||state.delta.as_ref().is_some_and(|delta|!delta.geometry){state.staged=Some(plan);}else{state.cache=Some(ScenePaintJob::new(plan,CANVAS_FLATNESS,paint_limits()));}}}
     Err(error)=>{state.transfer(false);state.cancelled=true;fail_current(self.identity,self.slot,state.refinement_budget,Some(error.domain_message()));return JobStep::Failed(error.domain_message().as_bytes().to_vec());}
    }
   }
  }JobStep::Running((state.work!=previous_work).then(||state.work.to_le_bytes().to_vec()))
 }
 }
impl BoundedJob for GeometryJob{
 fn step(&mut self,_original:&mut IoRunControl<'_,'_>,_snapshot:&mut SqliteSnapshotControl<'_>,cx:&mut StepContext<'_>)->Result<JobStep,OriginalTurnFailure>{Ok(self.advance(cx))}
 /// 🧹️ The retained scene owners close through the registry ladder; this handle releases its two original input buffers and itself.
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let grant=cx.retained_grant();let demand=self.retirement_demands(0)?;
  if grant.maximum_items==0||grant.maximum_depth<demand.depth||grant.maximum_release_bytes<demand.release_bytes{return Ok(false);}
  if let Some(input)=self.input.take(){cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:input.capacity(),..Default::default()})?;return Ok(false);}
  if let Some(restored)=self.restored.take(){cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:restored.capacity(),..Default::default()})?;return Ok(false);}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;Ok(true)
 }
 fn retirement_demands(&self,_copy:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{release_bytes:self.input.as_ref().map_or_else(||self.restored.as_ref().map_or(0,Vec::capacity),Vec::capacity),depth:1,..Default::default()})}
 fn cancel(&mut self){if let Ok(mut shell)=self.shell.try_borrow_mut(){if let Some(state)=shell.as_mut().filter(|state|state.job_id==self.job&&state.identity.matches(self.identity)){state.cancelled=true;}}}
 fn checkpoint(&self)->Option<Vec<u8>>{Some(input(self.slot,self.identity,self.job))}
 fn replay_input(&self)->Option<&[u8]>{self.input.as_deref()}
 fn terminal_drop_is_shallow(&self)->bool{self.input.is_none()&&self.restored.is_none()}
}
fn input(slot:usize,identity:SceneIdentity,job:u64)->Vec<u8>{let mut bytes=Vec::with_capacity(63);bytes.push(1);bytes.extend_from_slice(&(slot as u16).to_le_bytes());bytes.extend_from_slice(&identity.instance.to_le_bytes());bytes.extend_from_slice(&identity.base.to_le_bytes());bytes.extend_from_slice(&identity.generation.to_le_bytes());bytes.extend_from_slice(&identity.revision);bytes.extend_from_slice(&job.to_le_bytes());bytes}
fn geometry_demands(_job:u64,input:&Option<Vec<u8>>,restored:&Option<Vec<u8>>,_cx:&StepContext<'_>)->Result<RetainedCloneGrant,ValueError>{semio_plugin::reactor::jobs::original_job_admission_demands::<GeometryJob>(input,restored)}
fn decode_input(input:Option<&[u8]>,job:u64)->Result<(usize,SceneIdentity),ValueError>{
 let invalid=|message:&'static str|ValueError::literal(ValueRefusalKind::InvalidValue,message);
 let bytes=input.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.geometry.input"))?;
 if bytes.len()!=63||bytes[0]!=1||u64::from_le_bytes(bytes[55..63].try_into().unwrap())!=job||job&!COUNTER_MAX!=TAG{return Err(invalid("drawing.geometry.input"));}
 let slot=usize::from(u16::from_le_bytes(bytes[1..3].try_into().unwrap()));let identity=SceneIdentity{instance:u32::from_le_bytes(bytes[3..7].try_into().unwrap()),base:u64::from_le_bytes(bytes[7..15].try_into().unwrap()),generation:u64::from_le_bytes(bytes[15..23].try_into().unwrap()),revision:bytes[23..55].try_into().unwrap()};
 Ok((slot,identity))
}
fn geometry_admit(job:u64,input:&mut Option<Vec<u8>>,restored:&mut Option<Vec<u8>>,cx:&mut StepContext<'_>)->Result<Option<Box<dyn BoundedJob>>,ValueError>{
 let invalid=|message:&'static str|ValueError::literal(ValueRefusalKind::InvalidValue,message);
 let(slot,identity)=decode_input(input.as_deref(),job)?;
 let shell=MOUNTED.with(|r|{let r=r.borrow();let shell=r.shells.get(slot).ok_or_else(||invalid("drawing.geometry.slot"))?.clone();if !shell.try_borrow().is_ok_and(|owner|owner.as_ref().is_some_and(|state|state.job_id==job&&state.identity.matches(identity))){return Err(invalid("drawing.geometry.stale-factory"));}Ok(shell)})?;
 semio_plugin::reactor::jobs::admit_original_job(input,restored,cx,move |input,restored|GeometryJob{shell,slot,identity,job,input:Some(input),restored})
}
thread_local!{static REGISTERED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
/// 🏭️ Register the genuine host factory before any render can spawn work.
pub fn initialize(){MOUNTED.with(|r|{let _=r.borrow().counter;});picker_jobs::initialize();if !REGISTERED.with(std::cell::Cell::get)&&semio_plugin::reactor::jobs::register_bounded_job_kind(KIND,BoundedJobFactory{admit:geometry_admit,demands:geometry_demands}){REGISTERED.with(|registered|registered.set(true));}}
/// 🔍️ Reserve a free retained shell before requesting the genuine source read.
pub fn prepare(render:AppRenderOperationContext,document:&DrawingSnapshot)->bool{prepare_source(identity(render),document)}
fn prepare_source(id:SceneIdentity,document:&DrawingSnapshot)->bool{
 initialize();
 MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();if let Some(index)=registry.instance_index(id.instance){if let Some(entry)=registry.instances[index].as_mut(){if !entry.identity.matches(id){entry.properties_refresh=false;}}}});
 if id.instance==0||document.layers.len()>excess::SCENE_MAX_NODES||document.assets.len()>excess::SCENE_MAX_ASSETS{return false;}
 MOUNTED.with(|r|{let mut r=r.borrow_mut();let Some(index)=r.instance_slot(id.instance)else{return false};let mut i=match r.instances[index]{Some(i)if i.identity.matches(id)=>return i.pending.is_some(),Some(i)=>i,None=>Instance{identity:id,candidate:None,visual:None,detail:None,pending:None,pending_side:BASE_RASTER_SIDE,pending_budget:None,wanted:None,blocked_demand:None,raster_retry:false,cancel_job:None,failure:None,properties_refresh:false}};
  i.raster_retry=false;i.properties_refresh=false;
  let recycled=i.pending.take();
  if let Some(slot)=recycled{r.retiring[slot]=false;}
  let Some(slot)=recycled.or_else(||r.free_shell())else{
   if r.instances[index].is_some(){r.instances[index]=Some(i);}
   return false;
  };
  i.identity=id;i.pending=Some(slot);i.pending_side=BASE_RASTER_SIDE;i.pending_budget=None;i.wanted=None;i.blocked_demand=None;i.failure=None;r.instances[index]=Some(i);true
 })
}
/// 🔎️ Decide whether a view detail demand needs private work.
fn quality_decision(visible:u32,want:u32,pending:bool,running:bool,blocked:bool)->&'static str{
 if want!=BASE_RASTER_SIDE&&want!=DETAIL_RASTER_SIDE{return "invalid"}
 if want<=visible{return if pending||running{"cancel"}else{"keep"}}
 if pending{return "pending"}if running{return "running"}if blocked{return "blocked"}"start"
}
/// 🖼️ Reserve a bounded same-document refinement without changing the document identity.
pub fn prepare_quality(render:AppRenderOperationContext,document:&DrawingSnapshot,side:u32)->bool{
 let wanted=match side{BASE_RASTER_SIDE=>None,DETAIL_RASTER_SIDE=>Some(RasterDemand::All),_=>return false};
 prepare_raster_demand(render,document,wanted)
}
/// 🔎️ Refine only the source ordinals demanded by panes of this exact mounted scene.
pub fn prepare_asset_quality(render:AppRenderOperationContext,document:&DrawingSnapshot,selection:RasterDetailSelection)->bool{
 let wanted=(selection!=RasterDetailSelection::empty()).then_some(RasterDemand::Assets(selection));
 prepare_raster_demand(render,document,wanted)
}
fn prepare_raster_demand(render:AppRenderOperationContext,document:&DrawingSnapshot,wanted:Option<RasterDemand>)->bool{
 let side=if wanted.is_some(){DETAIL_RASTER_SIDE}else{BASE_RASTER_SIDE};
 let id=identity(render);
 let known=MOUNTED.with(|r|r.borrow().instance(id.instance).is_some_and(|i|i.identity.matches(id)));
 if !known{return prepare_source(id,document)}
 MOUNTED.with(|r|{let mut r=r.borrow_mut();let Some(index)=r.instance_index(id.instance)else{return false};let Some(mut i)=r.instances[index].filter(|i|i.identity.matches(id))else{return false};
  if i.wanted!=wanted{i.blocked_demand=None;}
  if wanted.is_none(){i.raster_retry=false;}
  i.wanted=wanted;r.instances[index]=Some(i);
  let Some(visual)=i.visual else{r.instances[index]=Some(i);return i.pending.is_some()};
  let (baseline_job,used,can_refine)={
   let Ok(owner)=r.shells[visual].try_borrow()else{return false};
   let Some(state)=owner.as_ref().filter(|state|state.identity.matches(id))else{return i.pending.is_some()};
   let Some(visual)=state.visual.as_ref()else{return i.pending.is_some()};
   let assets=&visual.plan.assets;
   let used=assets.iter().fold(0_usize,|sum,asset|sum.saturating_add(asset.image.samples.len().saturating_mul(4)));
   let can_refine=assets.iter().enumerate().any(|(ordinal,asset)|{
    let [width,height]=asset.extent();
    wanted.is_some_and(|demand|demand.selection().is_none_or(|selection|selection.contains(ordinal)))
     && (asset.image.width<width||asset.image.height<height)
   });
   (state.job_id,used,can_refine)
  };
  let shown=if let Some(slot)=i.detail{
   let Ok(owner)=r.shells[slot].try_borrow()else{return false};
   owner.as_ref().filter(|state|state.identity.matches(id)&&state.publication.as_ref().is_some_and(publication::Publication::ready))
    .and_then(|state|state.refinement_budget).map(|budget|budget.demand)
  }else{None};
  let visible=if wanted.is_some_and(|wanted|shown.is_some_and(|shown|shown.covers(wanted))){DETAIL_RASTER_SIDE}else{BASE_RASTER_SIDE};
  let pending_budget=wanted.map(|demand|RefinementBudget{baseline_job,additional_bytes:limits().max_source_bytes.saturating_sub(used),demand});
  let candidate=i.candidate.filter(|slot|*slot!=visual);
  let running_demand=if let Some(slot)=candidate{let Ok(owner)=r.shells[slot].try_borrow()else{return false};owner.as_ref().filter(|state|state.refinement).and_then(|state|state.refinement_budget).map(|budget|budget.demand)}else{None};
  let obsolete=running_demand.is_some_and(|running|!can_refine||wanted.is_none_or(|wanted|!running.covers(wanted)));
  if obsolete{let slot=candidate.unwrap();let Ok(mut owner)=r.shells[slot].try_borrow_mut()else{return false};if let Some(state)=owner.as_mut(){state.cancelled=true;state.transfer(false);i.cancel_job=Some(state.job_id);}drop(owner);r.retiring[slot]=true;i.candidate=None;}
  let running=running_demand.is_some()&&!obsolete;
  if wanted.is_some()&&!can_refine{if let Some(slot)=i.pending.take(){r.retiring[slot]=false;}i.pending_budget=None;i.raster_retry=false;i.blocked_demand=wanted;r.instances[index]=Some(i);return false}
  let pending=i.pending.is_some()&&i.pending_side>BASE_RASTER_SIDE;
  let decision=quality_decision(visible,side,pending,running,wanted.is_some()&&i.blocked_demand==wanted);
  if decision=="cancel"{
   if pending{if let Some(slot)=i.pending.take(){r.retiring[slot]=false;}i.pending_budget=None;}
   if running{let slot=candidate.unwrap();let Ok(mut owner)=r.shells[slot].try_borrow_mut()else{return false};if let Some(state)=owner.as_mut(){state.cancelled=true;state.transfer(false);i.cancel_job=Some(state.job_id);}drop(owner);r.retiring[slot]=true;i.candidate=None;}
   i.raster_retry=false;i.blocked_demand=None;r.instances[index]=Some(i);return false;
  }
  if decision=="pending"{i.raster_retry=false;i.pending_budget=pending_budget;r.instances[index]=Some(i);return true}
  if decision!="start"{
   if side<=visible{i.blocked_demand=None;}
   i.raster_retry=false;r.instances[index]=Some(i);return false;
  }
  if i.pending.is_some()||i.candidate.is_some_and(|slot|slot!=visual){r.instances[index]=Some(i);return false}
  let Some(slot)=r.free_shell()else{i.raster_retry=true;r.instances[index]=Some(i);return false};
  i.raster_retry=false;
  i.pending=Some(slot);i.pending_side=side;i.pending_budget=pending_budget;r.instances[index]=Some(i);true
 })
}
/// 🖱️ Reserve the current pointer source before the host supplies its genuine read.
pub fn prepare_query(source:SceneIdentity,document:&DrawingSnapshot)->bool{
 let newer=MOUNTED.with(|r|r.borrow().instance(source.instance).is_some_and(|i|i.identity.instance==source.instance&&i.identity.generation>source.generation));
 !newer&&prepare_source(source,document)
}
/// 🔁️ Start one revision job and cancel only its superseded private candidate.
pub fn reconcile(render:Option<AppRenderOperationContext>,take:impl FnOnce()->Result<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,Fault>)->Vec<Effect>{let Some(render)=render else{return Vec::new()};MOUNTED.with(|r|{let mut r=r.borrow_mut();let Some(index)=r.instance_index(render.app_instance_id)else{return Vec::new()};let Some(mut i)=r.instances[index].filter(|i|i.identity.matches(identity(render)))else{return Vec::new()};let mut effects=Vec::with_capacity(2);if let Some(job)=i.cancel_job.take(){effects.push(Effect::CancelJob{job});r.instances[index]=Some(i);}let Some(slot)=i.pending else{if let Some(preview)=picker_jobs::schedule(&mut r,&i){effects.push(preview);}return effects};let Some(next)=r.counter.checked_add(1).filter(|next|*next<=COUNTER_MAX)else{return effects};let Ok(read)=take()else{return effects};r.counter=next;let job=TAG|next;
 if let Some(old)=i.candidate.filter(|old|Some(*old)!=i.visual){r.retiring[old]=true;if let Some(state)=r.shells[old].borrow_mut().as_mut(){state.cancelled=true;effects.push(Effect::CancelJob{job:state.job_id});}}
 *r.shells[slot].borrow_mut()=Some(State::new(i.identity,job,read,i.pending_side,i.pending_budget.take()));r.occupied.set(slot);i.pending=None;i.candidate=Some(slot);r.instances[index]=Some(i);effects.push(Effect::SpawnJob{job,kind:KIND.to_string(),input:input(slot,i.identity,job),placement:JobPlacement::Isolated});effects
})}
/// 👁️ Borrow the last complete picture while the current revision prepares its replacement.
pub fn with_visual<R>(render:Option<AppRenderOperationContext>,build:impl FnOnce(Option<&PreparedScene>,u32,bool)->R)->R{let shell=render.and_then(|render|MOUNTED.with(|r|{let r=r.borrow();let i=r.instance(render.app_instance_id)?;Some(r.shells[i.visual?].clone())}));let Some(shell)=shell else{return build(None,0,false)};let Ok(owner)=shell.try_borrow()else{return build(None,0,false)};let Some(state)=owner.as_ref()else{return build(None,0,false)};build(state.visual.as_ref(),(state.job_id&COUNTER_MAX)as u32,render.is_some_and(|render|state.identity.matches(identity(render))))}
/// 🔤️ The text rectangles of the prepared scene that draws exactly this instance's `revision`; empty while none is prepared.
pub fn text_rectangles(instance:u32,revision:[u8;32])->std::collections::BTreeMap<String,[f64;4]>{MOUNTED.with(|r|r.borrow().shells.iter().find_map(|shell|{let owner=shell.try_borrow().ok()?;let state=owner.as_ref()?;if state.identity.instance!=instance||state.identity.revision!=revision{return None;}state.visual.as_ref().map(|scene|semio_s_artifact_draw_drawing_scene::view::text_rectangles(&scene.plan))}).unwrap_or_default())}
/// 🔖️ The build of the complete visual being borrowed, the build it patched and the roots that patch replaced; `None` when `scene` is not a mounted one.
pub fn changes_of(scene:&PreparedScene)->Option<(u64,Option<u64>,Vec<usize>)>{MOUNTED.with(|r|r.borrow().shells.iter().find_map(|shell|{let owner=shell.try_borrow().ok()?;let state=owner.as_ref()?;state.visual.as_ref().filter(|visual|std::ptr::eq(*visual,scene))?;Some((state.job_id,state.basis,state.delta.as_ref().map(|delta|delta.roots.clone()).unwrap_or_default()))}))}
/// 🖼️ Dimensions and visible world bounds owned by one complete raster visual.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MountedFrame{pub dimensions:[f64;2],pub bounds:[f64;4]}
/// 🖼️ Borrow the complete visual and its sealed raster lane from the same publication.
pub fn with_visual_raster<R>(render:Option<AppRenderOperationContext>,build:impl FnOnce(Option<&PreparedScene>,u32,bool,Option<LaneView<'_>>,Option<MountedFrame>)->R)->R{let shells=render.and_then(|render|MOUNTED.with(|r|{let r=r.borrow();let i=r.instance(render.app_instance_id)?;Some((r.shells[i.visual?].clone(),i.detail.map(|slot|r.shells[slot].clone())))}));let Some((shell,detail))=shells else{return build(None,0,false,None,None)};let Ok(owner)=shell.try_borrow()else{return build(None,0,false,None,None)};let Some(state)=owner.as_ref()else{return build(None,0,false,None,None)};let detail_owner=detail.as_ref().and_then(|shell|shell.try_borrow().ok());let lane=detail_owner.as_ref().and_then(|owner|owner.as_ref()).filter(|detail|detail.identity.matches(state.alias.unwrap_or(state.identity))).and_then(|detail|detail.publication.as_ref()).and_then(publication::Publication::view).or_else(||state.publication.as_ref().and_then(publication::Publication::view));let frame=state.publication.as_ref().and_then(publication::Publication::frame);build(state.visual.as_ref(),(state.job_id&COUNTER_MAX)as u32,render.is_some_and(|render|state.identity.matches(identity(render))),lane,frame)}
/// 🎯️ Borrow geometry only while every captured source lane matches the mounted live revision.
pub struct MountedSceneQuery<'a>{pub scene:&'a PreparedScene,pub source:SceneIdentity,pub build:u64}
impl MountedSceneQuery<'_>{
 pub fn stamp(&self,entry:usize)->Option<semio_s_artifact_draw_drawing_scene_paint::PreparedRegionStamp>{(entry<self.scene.geometry.len()).then_some(semio_s_artifact_draw_drawing_scene_paint::PreparedRegionStamp{source:self.source,build:self.build,entry,flatness:self.scene.flatness})}
}
/// 🔐️ A short borrow supplies the actual complete cache and its exact source/build authority.
pub fn with_query<R>(captured:SceneIdentity,query:impl FnOnce(SceneAdmissionStatus,Option<MountedSceneQuery<'_>>)->R)->R{
 let observed=MOUNTED.with(|r|{let r=r.borrow();let i=r.instance(captured.instance)?;Some((i,i.visual.map(|slot|r.shells[slot].clone())))});
 let Some((i,shell))=observed else{return query(scene_admission(captured,None,None,false,false),None)};
 let preparing=i.pending.is_some()||i.candidate.is_some();let baseline=scene_admission(captured,Some(i.identity),None,preparing,i.failure.is_some());
 if matches!(baseline,SceneAdmissionStatus::Stale)||captured.instance==0{return query(baseline,None);}
 let Some(shell)=shell else{return query(baseline,None)};let Ok(owner)=shell.try_borrow()else{return query(if baseline==SceneAdmissionStatus::Failed{baseline}else{SceneAdmissionStatus::Pending},None)};
 let state=owner.as_ref();let plan=state.and_then(|state|state.visual.as_ref());let visual=state.filter(|_|plan.is_some()).map(|state|state.alias.unwrap_or(state.identity));let status=scene_admission(captured,Some(i.identity),visual,preparing,i.failure.is_some());query(status,if status==SceneAdmissionStatus::Ready{Some(MountedSceneQuery{scene:plan.unwrap(),source:visual.unwrap(),build:state.unwrap().job_id})}else{None})
}
/// 🧲️ Borrow the snapping candidates of the instance's picture, as far as the scene job has indexed them.
pub fn with_candidates<R>(captured:SceneIdentity,read:impl FnOnce(Option<&SceneCandidates>)->R)->R{
 let shell=MOUNTED.with(|r|{let r=r.borrow();let i=r.instance(captured.instance)?;Some(r.shells[i.visual?].clone())});
 let Some(shell)=shell else{return read(None)};let Ok(owner)=shell.try_borrow()else{return read(None)};
 read(owner.as_ref().map(|state|&state.candidates))
}
/// 🎟️ The exact mounted owner delegates each cleanup currency to its original child.
pub struct GeometryOwner{instance:u32}
impl GeometryOwner{
 pub fn new(instance:u32)->Self{Self{instance}}
 fn terminal(registry:&Registry,instance:u32)->bool{!registry.instances.iter().flatten().any(|entry|entry.identity.instance==instance)&&registry.shells.iter().all(|shell|shell.try_borrow().is_ok_and(|owner|owner.as_ref().is_none_or(|state|state.identity.instance!=instance)))}
 fn slot(registry:&Registry,instance:u32)->Result<Option<usize>,ValueError>{for slot in registry.occupied.from(registry.cursor){let owner=registry.shells[slot].try_borrow().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"Drawing geometry worker is checked out"))?;if owner.as_ref().is_some_and(|state|state.identity.instance==instance&&state.cleanup_pending()){return Ok(Some(slot));}}Ok(None)}
 fn demands(&self,body:usize)->Result<[usize;4],ValueError>{MOUNTED.with(|registry|{let registry=registry.borrow();let Some(slot)=Self::slot(&registry,self.instance)?else{return Ok([0;4])};let owner=registry.shells[slot].try_borrow().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"Drawing geometry worker is checked out"))?;owner.as_ref().unwrap().demands(body)})}
 pub fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?[0])}
 pub fn next_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.demands(body)?[1])}
 pub fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?[2])}
 pub fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?[3])}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();let Some(slot)=Self::slot(&registry,self.instance)?else{return Ok(if Self::terminal(&registry,self.instance){RetainedCloneStep::Complete(Default::default())}else{RetainedCloneStep::Progress(Default::default())})};let mut owner=registry.shells[slot].try_borrow_mut().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"Drawing geometry worker is checked out"))?;let state=owner.as_mut().unwrap();let step=state.close_step(body,effect)?;let empty=state.empty();if empty{*owner=None;}drop(owner);if empty{for instance in registry.instances.iter_mut().flatten(){if instance.candidate==Some(slot){instance.candidate=None;}if instance.visual==Some(slot){instance.visual=None;}if instance.detail==Some(slot){instance.detail=None;}}registry.occupied.clear(slot);registry.retiring[slot]=false;}Ok(if Self::terminal(&registry,self.instance){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})})}
 /// 🚪️ Normal lifecycle handoff retains private children before caller-funded cleanup.
 pub fn begin_close(&mut self)->Result<(),ValueError>{MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();if let Some(index)=registry.instance_index(self.instance){registry.instances[index]=None;}for slot in 0..SHELLS{let mut owner=registry.shells[slot].try_borrow_mut().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"Drawing geometry worker is checked out"))?;if let Some(state)=owner.as_mut().filter(|state|state.identity.instance==self.instance){state.begin_close();drop(owner);registry.retiring[slot]=true;}}Ok(())})}
 pub fn terminal_is_empty(&self)->bool{terminal_is_empty(self.instance)}
}
fn demand_of(demands:[usize;4])->RetirementDemand{RetirementDemand{copy_bytes:demands[0],capacity_bytes:demands[1],release_bytes:demands[2],depth:demands[3]}}
fn lifecycle(step:RetainedCloneStep)->PluginLifecycleStep{match step{RetainedCloneStep::Complete(progress)=>PluginLifecycleStep::Complete(progress),RetainedCloneStep::Progress(progress)=>PluginLifecycleStep::Progress(progress)}}
/// 🚧️ Returns a preparation limit only for the exact mounted render operation.
pub fn preparation_excess(render: Option<AppRenderOperationContext>) -> Option<excess::SceneExcess> {
    let source=identity(render?);
    MOUNTED.with(|registry| {
        let registry=registry.borrow();
        let entry=registry.instance(source.instance).filter(|entry| entry.identity.matches(source))?;
        match entry.failure? {
            PreparationFailure::Limit(limit) => Some(limit),
            PreparationFailure::Unclassified => None,
        }
    })
}
/// 🖼️ Whether a complete scene has made cached image previews available to this instance.
pub fn properties_refresh_pending(instance:u32)->bool{MOUNTED.with(|registry|registry.borrow().instance(instance).is_some_and(|entry|entry.properties_refresh))}
/// 🎫️ Consumes the current instance's pending properties refresh.
pub fn take_properties_refresh(instance:u32)->bool{MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();let Some(index)=registry.instance_index(instance)else{return false};std::mem::take(&mut registry.instances[index].as_mut().unwrap().properties_refresh)})}
/// 🛎️ Reports deferred refinement only when allocation could make progress now.
pub fn raster_preparation_retry_ready(instance:u32)->bool{MOUNTED.with(|registry|registry.borrow().raster_retry_ready(instance))}
/// 🎫️ Consumes one opportunity to reconsider the current panes after scene capacity returns.
pub fn take_raster_preparation_retry(instance:u32)->bool{
 MOUNTED.with(|registry|{
  let mut registry=registry.borrow_mut();
  if !registry.raster_retry_ready(instance){return false}
  let Some(index)=registry.instance_index(instance)else{return false};
  registry.instances[index].as_mut().unwrap().raster_retry=false;
  true
 })
}
/// 🧹️ True while any retained scene shell of the instance still owns cleanup work, including its store read lease.
pub fn maintenance_pending(instance:u32)->bool{sweep(instance);MOUNTED.with(|r|{let registry=r.borrow();registry.raster_retry_ready(instance)||registry.occupied_shells().any(|(_,shell)|shell.try_borrow().is_ok_and(|owner|owner.as_ref().is_some_and(|state|state.identity.instance==instance&&state.cleanup_pending())))})}
/// 🧹️ Closes every superseded picture whose publication-time close was refused because its shell was borrowed.
fn sweep(instance:u32){MOUNTED.with(|r|{let r=r.borrow();for (slot,shell) in r.occupied_shells(){if r.retiring[slot]{if let Ok(mut owner)=shell.try_borrow_mut(){if let Some(state)=owner.as_mut().filter(|state|state.identity.instance==instance&&(state.visual.is_some()||state.refinement&&state.publication.is_some())&&state.discard.is_none()){state.begin_close();}}}}})}
/// 📏️ Quotes the next retained scene cleanup turn from the source owner.
pub fn maintenance_demands(instance:u32,body:usize)->Result<RetirementDemand,ValueError>{sweep(instance);GeometryOwner::new(instance).demands(body).map(demand_of)}
/// 🧹️ Pays the original cleanup action for a finished or superseded scene job.
pub fn maintenance(instance:u32,cx:&mut StepContext<'_>,grant:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
 let body=grant.maximum_copy_bytes;
 let demand=maintenance_demands(instance,body)?;
 let mut owner=GeometryOwner::new(instance);
 original_lifecycle_effect_step(cx,grant,demand,|_,effect|{
  let step=owner.close_step(body,effect)?;
  Ok((lifecycle(step),owner.terminal_is_empty()))
 })
}
/// 📏️ Quotes the next action of the same cleanup owner used by maintenance.
pub fn close_demands(instance:u32,body:usize)->Result<RetirementDemand,ValueError>{maintenance_demands(instance,body)}
/// 🚪️ Detaches the instance and settles each original scene owner through its SDK effect.
pub fn close(instance:u32,cx:&mut StepContext<'_>,grant:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
 GeometryOwner::new(instance).begin_close()?;
 maintenance(instance,cx,grant)
}
/// 🧾️ Completion includes every retained shell and genuine source return witness.
pub fn terminal_is_empty(instance:u32)->bool{MOUNTED.with(|r|{let r=r.borrow();!r.instances.iter().flatten().any(|i|i.identity.instance==instance)&&r.shells.iter().all(|shell|shell.try_borrow().is_ok_and(|owner|owner.as_ref().is_none_or(|state|state.identity.instance!=instance)))})}
#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

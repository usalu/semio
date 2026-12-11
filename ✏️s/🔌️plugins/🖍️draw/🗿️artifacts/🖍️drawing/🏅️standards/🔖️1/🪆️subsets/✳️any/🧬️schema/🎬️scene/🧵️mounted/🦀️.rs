//! 🧵️ Retained document geometry drives every app that shows a drawing through the real reactor.
extern crate semio_os_kernel as store;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use semio_s_artifact_draw_drawing_scene::identity::admission::{scene_admission, SceneAdmissionStatus};
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentVectorJob, DocumentVectorRetirement, DocumentSceneLimits, DocumentAlgorithmLimits, DocumentScenePlan};
use semio_s_artifact_draw_drawing_scene::keys::{scene_delta, SceneDelta, SceneKeyScan, SceneKeys};
use semio_s_artifact_draw_drawing_scene::retirement::ScenePlanCloseJob;
use semio_s_artifact_draw_drawing_scene_paint::scene::{ScenePaintJob, ScenePaintRetirement, PreparedScene, PreparedSceneCloseJob, PaintedSceneLimits};
use semio_framework::kernel::{Effect,JobPlacement};
use semio_plugin::{AppRenderOperationContext,Fault,PluginLifecycleFailure,PluginLifecycleStep};
use semio_plugin::app::{original_lifecycle_effect_step,plugin_pay_unit,plugin_settle_poll};
use semio_plugin::reactor::jobs::{BoundedJob,BoundedJobFactory,IoRunControl,JobStep,SqliteSnapshotControl};
use semio_framework_job::{OriginalDomainFailure,OriginalTurnFailure,StepContext};
use std::{cell::RefCell,rc::Rc};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
#[path="🖼️candidate-raster/🦀️.rs"]
mod candidate_raster;
#[path="🖼️candidate-assets/🦀️.rs"]
mod candidate_assets;
use candidate_assets::CandidateAssets;
#[path="🧮candidate-json/🦀️.rs"]
mod candidate_json;
#[path="🗺scene-bindings/🦀️.rs"]
mod scene_bindings;
#[path="📃scene-json-source/🦀️.rs"]
mod scene_json_source;
#[path="✍scene-json-turn/🦀️.rs"]
mod scene_json_turn;
#[path="📐artboard-work/🦀️.rs"]
mod artboard_work;
#[path="📦owned-lane/🦀️.rs"]
mod owned_lane;
use owned_lane::{OwnedLane,LaneSegment,SceneLaneBytes};
pub use owned_lane::LaneView;
#[path="🖼framing-work/🦀️.rs"]
mod framing_work;
use framing_work::FramingWork;
use artboard_work::ArtboardWork;
use candidate_json::CandidateJson;
use scene_json_source::{RasterText,SceneFrame};

const KIND:&str="semio.draw.mounted-vector";
const INSTANCES:usize=64;
const SHELLS:usize=256;
const TAG:u64=0x000d_0000_0000_0000;
const COUNTER_MAX:u64=u32::MAX as u64;
pub fn identity(render:AppRenderOperationContext)->SceneIdentity{SceneIdentity{instance:render.app_instance_id,base:render.base_revision.0,generation:render.generation.0,revision:render.canonical_base_revision}}
/// 📏️ The coarsest flatness every canvas consumer accepts: picking asks for a tenth of a pixel at the largest camera zoom.
pub const CANVAS_FLATNESS:f64=0.1/32.0;
pub fn limits()->DocumentSceneLimits{Default::default()}
pub fn algorithms()->DocumentAlgorithmLimits{Default::default()}
pub fn paint_limits()->PaintedSceneLimits{PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:262144,max_contours:65536,max_work:1000000000}}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum SceneProjection{Geometry,EditorSources,ViewerLayers}
#[derive(Clone,Copy,PartialEq,Eq)]
enum SceneTransfer{Publish,Patch,Discard}
/// 🖼️ Artboard dimensions from the same complete geometry and asset revision.
#[derive(Clone,Copy)]
pub struct MountedEditorArtboard{pub dimensions:[f64;2],pub authored:Option<[f64;2]>}
struct State{
 identity:SceneIdentity,job_id:u64,projection:SceneProjection,producer:Option<DocumentVectorJob<'static>>,cache:Option<ScenePaintJob>,paint_cleanup:Option<ScenePaintRetirement>,cleanup:Option<DocumentVectorRetirement<'static>>,returned:Option<ControlledRetirement<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>>,
 raster:Option<CandidateAssets>,assets:Option<Vec<RasterText>>,assets_retire:Option<ControlledRetirement<Vec<RasterText>>>,retire_assets:bool,
 lane_spare:Option<Vec<LaneSegment>>,lane_spare_retire:Option<ControlledRetirement<Vec<LaneSegment>>>,lane:Option<OwnedLane>,lane_retire:Option<ControlledRetirement<OwnedLane>>,
 framing_work:Option<FramingWork>,framing:Option<[f64;4]>,artboard_work:Option<ArtboardWork>,json_stage:Option<CandidateJson>,frame:Option<SceneFrame>,json:Option<SceneLaneBytes>,json_retire:Option<ControlledRetirement<SceneLaneBytes>>,retire_json:bool,
 visual:Option<PreparedScene>,discard:Option<PreparedSceneCloseJob>,raw_discard:Option<ScenePlanCloseJob>,cancelled:bool,work:u64,
 scan:Option<SceneKeyScan>,keys:Option<SceneKeys>,delta:Option<SceneDelta>,decided:bool,staged:Option<DocumentScenePlan>,alias:Option<SceneIdentity>,
}
impl State{
 fn new(identity:SceneIdentity,job_id:u64,projection:SceneProjection,read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>)->Self{Self{identity,job_id,projection,producer:Some(DocumentVectorJob::from_snapshot_read(read,limits(),algorithms())),cache:None,paint_cleanup:None,cleanup:None,returned:None,raster:None,assets:None,assets_retire:None,retire_assets:false,lane_spare:None,lane_spare_retire:None,lane:None,lane_retire:None,framing_work:None,framing:None,artboard_work:None,json_stage:None,frame:None,json:None,json_retire:None,retire_json:false,visual:None,discard:None,raw_discard:None,cancelled:false,work:0,scan:Some(SceneKeyScan::new(limits().max_nodes,limits().max_references)),keys:None,delta:None,decided:false,staged:None,alias:None}}
 fn prepare_frame(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
    let document=self.producer.as_ref().and_then(|producer|producer.document()).ok_or_else(||ValueError::invariant("drawing.viewer.snapshot-missing"))?;
    let authored=document.artboard.as_ref().filter(|a|a.width>0.0&&a.height>0.0).map(|a|[a.width,a.height]);let dimensions=if authored.is_some(){authored}else{
     if self.artboard_work.is_none(){let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<ArtboardWork>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(())}self.artboard_work=Some(ArtboardWork::new());cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())}
     let work=self.artboard_work.as_mut().unwrap();if !work.done(){let g=cx.retained_grant();let bytes=std::mem::size_of::<ArtboardWork>();if cx.should_yield()||cx.fuel_remaining()<64||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(())}let progress=work.step(document,g);cx.consume_retained(progress)?;cx.consume_fuel(64);return Ok(())}
     Some(work.dimensions().ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"drawing.viewer.artboard-depth"))?)
    };
    let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<SceneFrame>>()+std::mem::size_of::<Option<ArtboardWork>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(())}let [w,h]=dimensions.unwrap();self.frame=Some(SceneFrame::new(w,h).with_authored(authored));self.artboard_work=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
    }
 fn transfer(&mut self,outcome:SceneTransfer){let adopt=outcome==SceneTransfer::Publish;if outcome==SceneTransfer::Discard{self.cancelled=true;if let Some(stage)=self.json_stage.as_mut(){stage.cancel()}self.retire_json=true;if let Some(raster)=self.raster.as_mut(){raster.cancel();}self.retire_assets=true;}if let Some(mut cache)=self.cache.take(){if !adopt{cache.cancel();}let(cleanup,output)=cache.into_retirement();self.paint_cleanup=Some(cleanup);if adopt{self.visual=Some(output.expect("only complete cache output may publish"));}else if let Some(scene)=output{self.discard=Some(PreparedSceneCloseJob::new(scene));}}if let Some(job)=self.producer.take(){let(cleanup,output)=job.into_retirement();self.cleanup=Some(cleanup);if let Some(plan)=output{self.raw_discard=Some(ScenePlanCloseJob::new(plan));}}if let Some(plan)=self.staged.take(){self.raw_discard=Some(ScenePlanCloseJob::new(plan));}}
 fn cleanup_pending(&self)->bool{self.paint_cleanup.is_some()||self.discard.is_some()||self.raw_discard.is_some()||self.cleanup.is_some()||self.returned.is_some()||self.cancelled&&self.raster.is_some()||self.assets_retire.is_some()||self.retire_assets&&self.assets.is_some()||self.retire_json&&(self.json_stage.is_some()||self.json.is_some())||self.json_retire.is_some()||self.retire_json&&(self.artboard_work.is_some()||self.frame.is_some()||self.framing_work.is_some()||self.framing.is_some()||self.lane.is_some()||self.lane_spare.is_some())||self.lane_retire.is_some()||self.lane_spare_retire.is_some()}
 fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{
  let grant=effect.grant();
  if grant.maximum_items==0||grant.maximum_depth==0{return Ok(RetainedCloneStep::Progress(Default::default()));}
  let progress=RetainedCloneProgress{copied_items:1,..Default::default()};
  if let Some(child)=&mut self.lane_retire{if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}plugin_pay_unit(effect)?;self.lane_retire=None;
  }else if self.retire_json&&self.lane.is_some(){plugin_pay_unit(effect)?;self.lane_retire=Some(ControlledRetirement::retain(self.lane.take().unwrap()));
  }else if let Some(child)=&mut self.lane_spare_retire{if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}plugin_pay_unit(effect)?;self.lane_spare_retire=None;
  }else if self.retire_json&&self.lane_spare.is_some(){plugin_pay_unit(effect)?;self.lane_spare_retire=Some(ControlledRetirement::retain(self.lane_spare.take().unwrap()));
  }else if self.retire_json&&self.json_stage.is_none()&&(self.artboard_work.is_some()||self.frame.is_some()||self.framing_work.is_some()||self.framing.is_some()){
   plugin_pay_unit(effect)?;if self.artboard_work.is_some(){self.artboard_work=None}else if self.frame.is_some(){self.frame=None}else if self.framing_work.is_some(){self.framing_work=None}else{self.framing=None}
  }else if self.retire_json&&self.json_stage.is_some(){
   let child=self.json_stage.as_mut().unwrap();
   if !child.terminal_is_empty(){return child.close_step(body,effect)}
   plugin_pay_unit(effect)?;self.json_stage=None;
  }else if let Some(child)=&mut self.json_retire{
   if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}
   plugin_pay_unit(effect)?;self.json_retire=None;
  }else if self.retire_json&&self.json.is_some(){
   plugin_pay_unit(effect)?;self.json_retire=Some(ControlledRetirement::retain(self.json.take().unwrap()));
  }else if self.cancelled&&self.raster.is_some(){
   let child=self.raster.as_mut().unwrap();
   if !child.terminal_is_empty(){return child.close_step(body,effect)}
   plugin_pay_unit(effect)?;self.raster=None;
  }else if let Some(child)=&mut self.assets_retire{
   if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}
   plugin_pay_unit(effect)?;self.assets_retire=None;
  }else if self.retire_assets&&self.assets.is_some(){
   plugin_pay_unit(effect)?;self.assets_retire=Some(ControlledRetirement::retain(self.assets.take().unwrap()));
  }else if let Some(child)=&mut self.returned{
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
  child!(&self.lane_retire);if self.retire_json&&self.lane.is_some(){return Ok([0,0,0,1])}
  child!(&self.lane_spare_retire);if self.retire_json&&self.lane_spare.is_some(){return Ok([0,0,0,1])}
  if self.retire_json&&self.json_stage.is_none()&&(self.artboard_work.is_some()||self.frame.is_some()||self.framing_work.is_some()||self.framing.is_some()){return Ok([0,0,0,1])}
  if self.retire_json{if let Some(child)=&self.json_stage{if child.terminal_is_empty(){return Ok([0,0,0,1])}let d=child.close_demand(body)?;return Ok([d.copy_bytes,d.capacity_bytes,d.release_bytes,d.depth]);}}
  child!(&self.json_retire);
  if self.retire_json&&self.json.is_some(){return Ok([0,0,0,1])}
  if self.cancelled{if let Some(child)=&self.raster{if child.terminal_is_empty(){return Ok([0,0,0,1])}let d=child.close_demand(body)?;return Ok([d.copy_bytes,d.capacity_bytes,d.release_bytes,d.depth]);}}
  child!(&self.assets_retire);
  if self.retire_assets&&self.assets.is_some(){return Ok([0,0,0,1]);}
  child!(&self.returned);
  if self.cleanup.as_ref().is_some_and(DocumentVectorRetirement::source_pending){return Ok([0,0,0,1]);}
  child!(&self.paint_cleanup);child!(&self.discard);child!(&self.raw_discard);child!(&self.cleanup);
  Ok([0;4])
 }
 fn begin_close(&mut self){self.cancelled=true;self.transfer(SceneTransfer::Discard);if let Some(scene)=self.visual.take(){self.discard=Some(PreparedSceneCloseJob::new(scene));}}
 fn empty(&self)->bool{self.producer.is_none()&&self.cache.is_none()&&self.paint_cleanup.is_none()&&self.cleanup.is_none()&&self.returned.is_none()&&self.visual.is_none()&&self.discard.is_none()&&self.raw_discard.is_none()&&self.staged.is_none()&&self.raster.is_none()&&self.assets.is_none()&&self.assets_retire.is_none()&&self.json_stage.is_none()&&self.json.is_none()&&self.json_retire.is_none()&&self.artboard_work.is_none()&&self.frame.is_none()&&self.framing_work.is_none()&&self.framing.is_none()&&self.lane_spare.is_none()&&self.lane_spare_retire.is_none()&&self.lane.is_none()&&self.lane_retire.is_none()}
}
#[derive(Clone,Copy)]
struct Instance{identity:SceneIdentity,candidate:Option<usize>,visual:Option<usize>,pending:Option<usize>,pending_projection:SceneProjection,failed:bool}
struct Registry{instances:[Option<Instance>;INSTANCES],shells:[Rc<RefCell<Option<State>>>;SHELLS],retiring:[bool;SHELLS],counter:u64,cursor:usize}
impl Registry{fn new()->Self{Self{instances:[None;INSTANCES],shells:std::array::from_fn(|_|Rc::new(RefCell::new(None))),retiring:[false;SHELLS],counter:0,cursor:0}}}
thread_local!{static MOUNTED:RefCell<Registry>=RefCell::new(Registry::new());}
struct GeometryJob{shell:Rc<RefCell<Option<State>>>,slot:usize,identity:SceneIdentity,job:u64,input:Option<Vec<u8>>,restored:Option<Vec<u8>>}
fn fail_current(identity:SceneIdentity,slot:usize){MOUNTED.with(|r|{if let Some(i)=r.borrow_mut().instances[identity.instance as usize%INSTANCES].as_mut().filter(|i|i.identity.matches(identity)&&i.candidate==Some(slot)){i.failed=true;}});}
/// 🔁️ The complete previous picture of the instance, if it is another shell than the candidate's own.
fn visual_shell(identity:SceneIdentity,slot:usize)->Option<Rc<RefCell<Option<State>>>>{MOUNTED.with(|r|{let r=r.borrow();let visual=r.instances[identity.instance as usize%INSTANCES]?.visual.filter(|visual|*visual!=slot)?;Some(r.shells[visual].clone())})}
/// 🚚️ Moves the reused geometry out of the previous picture at publication: `None` while that shell is busy, `Some(false)` when the source is gone or no longer matches.
fn adopt(identity:SceneIdentity,slot:usize,cache:&mut ScenePaintJob)->Option<bool>{
 if cache.reused_count()==0{return Some(true)}
 let Some(old)=visual_shell(identity,slot)else{return Some(false)};
 let Ok(mut owner)=old.try_borrow_mut()else{return None};
 Some(owner.as_mut().and_then(|owner|owner.visual.as_mut()).is_some_and(|scene|cache.adopt_reused(scene)))
}
/// 🧮️ Compares the keys of a new revision with the visible picture; when no root changes geometry the picture answers queries for the new revision at once. `None` while the picture's shell is busy, `Some(None)` when the revision needs a full rebuild.
fn decide(identity:SceneIdentity,slot:usize,projection:SceneProjection,keys:&SceneKeys)->Option<Option<SceneDelta>>{
 let Some(old)=visual_shell(identity,slot)else{return Some(None)};
 let Ok(mut owner)=old.try_borrow_mut()else{return None};
 let Some(previous)=owner.as_mut().filter(|previous|previous.projection==projection&&previous.visual.as_ref().is_some_and(|scene|scene.flatness.to_bits()==CANVAS_FLATNESS.to_bits()))else{return Some(None)};
 let delta=previous.keys.as_ref().and_then(|old|scene_delta(old,keys));
 if delta.as_ref().is_some_and(|delta|!delta.geometry){previous.alias=Some(identity);}
 Some(delta)
}
/// 🩹️ Moves the visible picture into the candidate and replaces the roots the revision changed: `None` while the picture's shell is busy, `Some(false)` when the picture is gone or the roots no longer fit.
fn patch(identity:SceneIdentity,slot:usize,state:&mut State,cx:&mut StepContext<'_>)->Option<bool>{
 let Some(delta)=state.delta.as_ref()else{return Some(false)};
 let Some(old)=visual_shell(identity,slot)else{return Some(false)};
 let Ok(mut owner)=old.try_borrow_mut()else{return None};
 let Some(previous)=owner.as_mut()else{return Some(false)};
   let Some(scene)=previous.visual.as_mut()else{return Some(false)};
  if state.projection==SceneProjection::EditorSources{
   if previous.projection!=SceneProjection::EditorSources||previous.lane.as_ref().and_then(|lane|lane.view(previous.identity,previous.job_id)).is_none(){return Some(false)}
   let grant=cx.retained_grant();
   let bytes=std::mem::size_of::<Option<OwnedLane>>();
   if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||cx.fuel_remaining()==0{return None}
   if cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}).is_err(){return Some(false)}
   cx.consume_fuel(1);
  }
  let applied=match(state.cache.as_mut(),state.staged.as_mut()){
  (Some(cache),_)=>delta.geometry&&cache.patch_into(scene,&delta.roots,&paint_limits()),
  (None,Some(plan))=>!delta.geometry&&scene.patch_roots(&delta.roots,plan,None,&paint_limits()),
  _=>false,
 };
 if !applied{return Some(false)}
   if state.projection==SceneProjection::EditorSources{
   let lane=previous.lane.as_mut().expect("verified complete asset lane");
   assert!(lane.rebind(previous.identity,previous.job_id,state.identity,state.job_id));
   state.lane=previous.lane.take();
  }
  state.visual=previous.visual.take();previous.keys=None;previous.alias=None;
 Some(true)
}
/// 🛑️ Retires the candidate and fails its job with `reason`.
fn abort(state:&mut State,identity:SceneIdentity,slot:usize,reason:&[u8])->JobStep{state.transfer(SceneTransfer::Discard);state.cancelled=true;fail_current(identity,slot);JobStep::Failed(reason.to_vec())}
impl GeometryJob{
 fn advance(&mut self,cx:&mut StepContext<'_>)->JobStep{
  let current=MOUNTED.with(|r|r.borrow().instances[self.identity.instance as usize%INSTANCES].is_some_and(|i|i.identity.matches(self.identity)&&i.candidate==Some(self.slot)));
  let mut shell=match self.shell.try_borrow_mut(){Ok(shell)=>shell,Err(_)=>return JobStep::Running(None)};
  let Some(state)=shell.as_mut()else{return JobStep::Failed(b"drawing.geometry.owner-missing".to_vec())};
  if state.job_id!=self.job||!state.identity.matches(self.identity){return JobStep::Failed(b"drawing.geometry.factory-stale".to_vec());}
  if !current||state.cancelled{state.transfer(SceneTransfer::Discard);fail_current(self.identity,self.slot);return JobStep::Failed(b"drawing.geometry.cancelled".to_vec());}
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
    let Some(keys)=state.keys.as_ref()else{return abort(state,self.identity,self.slot,b"drawing.geometry.owner-missing")};
     let delta=if state.projection==SceneProjection::ViewerLayers{None}else{let Some(delta)=decide(self.identity,self.slot,state.projection,keys)else{return JobStep::Running(None)};delta};
    if let Some(delta)=&delta{if state.producer.as_mut().is_none_or(|producer|producer.restrict(&delta.roots).is_err()){return abort(state,self.identity,self.slot,b"drawing.geometry.owner-missing")}}
    state.delta=delta;state.decided=true;
    continue;
   }
   if state.cache.is_some()||state.staged.is_some(){
    if !state.producer.as_ref().is_some_and(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision)){state.transfer(SceneTransfer::Discard);state.cancelled=true;fail_current(self.identity,self.slot);return JobStep::Failed(b"drawing.geometry.stale-source".to_vec());}
    if state.cache.as_ref().is_some_and(|cache|cache.result().is_err()){
      let old=if state.delta.is_none()&&state.projection!=SceneProjection::ViewerLayers{visual_shell(self.identity,self.slot)}else{None};
     let guard=old.as_ref().and_then(|shell|shell.try_borrow().ok());
     let source=guard.as_ref().and_then(|owner|(**owner).as_ref()).and_then(|owner|owner.visual.as_ref());
     let Some(cache)=state.cache.as_mut()else{return JobStep::Failed(b"drawing.geometry.owner-missing".to_vec())};let result=cache.advance_original_reusing(cx,source);let actual=cache.last_turn_work();state.work+=actual;match result{
      Ok(_)=>{if actual==0{return JobStep::Running(None);}}
      Err(error)=>{state.transfer(SceneTransfer::Discard);state.cancelled=true;fail_current(self.identity,self.slot);return JobStep::Failed(error.domain_message().as_bytes().to_vec());}
     }
    }
           if state.projection!=SceneProjection::Geometry&&state.delta.is_none()&&state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())&&(state.assets.is_none()||state.raster.is_some()||state.lane.as_ref().is_none_or(|lane|!lane.ready())){return JobStep::Running(None)}
     if state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())||state.cache.is_none()&&state.staged.is_some(){
     let authority=state.producer.as_ref().is_some_and(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision));
     if authority&&state.delta.is_some(){match patch(self.identity,self.slot,state,cx){None=>return JobStep::Running(None),Some(false)=>return abort(state,self.identity,self.slot,b"drawing.geometry.patch-lost"),Some(true)=>{}}}
     else if authority{let Some(cache)=state.cache.as_mut()else{return JobStep::Failed(b"drawing.geometry.owner-missing".to_vec())};match adopt(self.identity,self.slot,cache){None=>return JobStep::Running(None),Some(false)=>{if cache.forgo_reuse(){continue;}state.transfer(SceneTransfer::Discard);state.cancelled=true;fail_current(self.identity,self.slot);return JobStep::Failed(b"drawing.geometry.reuse-lost".to_vec());},Some(true)=>{}}}
     state.transfer(if !authority{SceneTransfer::Discard}else if state.delta.is_some(){SceneTransfer::Patch}else{SceneTransfer::Publish});
     if authority{state.retire_assets=true;}
     if !authority{state.cancelled=true;fail_current(self.identity,self.slot);return JobStep::Failed(b"drawing.geometry.stale-source".to_vec());}drop(shell);
     MOUNTED.with(|r|{let mut r=r.borrow_mut();let index=self.identity.instance as usize%INSTANCES;if let Some(mut i)=r.instances[index]{if i.identity.matches(self.identity)&&i.candidate==Some(self.slot){if let Some(old)=i.visual.filter(|old|*old!=self.slot){r.retiring[old]=true;let mut gone=false;if let Ok(mut owner)=r.shells[old].try_borrow_mut(){if let Some(previous)=owner.as_mut(){previous.begin_close();if previous.empty(){*owner=None;gone=true;}}}if gone{r.retiring[old]=false;}}i.visual=Some(self.slot);r.instances[index]=Some(i);}}});return JobStep::Done(Vec::new());
    }
   }else{
    let Some(producer)=&mut state.producer else{return JobStep::Done(Vec::new())};
    match producer.advance_original(cx){
     Ok(progress)=>{let actual=producer.last_turn_work();state.work+=actual;if actual==0{return JobStep::Running(None);}if progress.done{if !producer.snapshot_authority_matches(self.identity.generation,self.identity.revision){state.transfer(SceneTransfer::Discard);state.cancelled=true;fail_current(self.identity,self.slot);return JobStep::Failed(b"drawing.geometry.stale-source".to_vec());}let Ok(plan)=producer.result()else{state.transfer(SceneTransfer::Discard);state.cancelled=true;fail_current(self.identity,self.slot);return JobStep::Failed(b"drawing.geometry.owner-missing".to_vec())};match &state.delta{Some(delta) if !delta.geometry=>state.staged=Some(plan),_=>state.cache=Some(ScenePaintJob::new(plan,CANVAS_FLATNESS,paint_limits()))}}}
     Err(error)=>{state.transfer(SceneTransfer::Discard);state.cancelled=true;fail_current(self.identity,self.slot);return JobStep::Failed(error.domain_message().as_bytes().to_vec());}
    }
   }
  }JobStep::Running((state.work!=previous_work).then(||state.work.to_le_bytes().to_vec()))
 }
 }
impl GeometryJob{
 /// 🖼️ Prepares the complete URI table while the candidate scene remains private and stable.
 fn raster_phase(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let current=MOUNTED.with(|r|r.borrow().instances[self.identity.instance as usize%INSTANCES].is_some_and(|i|i.identity.matches(self.identity)&&i.candidate==Some(self.slot)));
  if !current{return Ok(true)}
  let mut shell=match self.shell.try_borrow_mut(){Ok(shell)=>shell,Err(_)=>return Ok(false)};
  let Some(state)=shell.as_mut()else{return Ok(true)};
  if state.projection==SceneProjection::Geometry||state.cancelled||state.job_id!=self.job||!state.identity.matches(self.identity){return Ok(true)}
  let viewer=state.projection==SceneProjection::ViewerLayers;
  if !state.producer.as_ref().is_some_and(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision)){return Ok(true)}
  if state.frame.is_none()&&(!viewer||state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())){
   let result=state.prepare_frame(cx);
   if result.is_err(){state.transfer(SceneTransfer::Discard);fail_current(self.identity,self.slot);}
   return result.map(|_|false)
  }
  if state.delta.is_some(){return Ok(true)}
  let Some(cache)=state.cache.as_ref()else{return Ok(true)};
  let Ok(scene)=cache.result()else{return Ok(true)};
  let plan=&scene.plan;

  let result=(||->Result<bool,OriginalTurnFailure>{
   if state.raster.is_none()&&state.assets.is_none(){
    let grant=cx.retained_grant();let bytes=std::mem::size_of::<Option<CandidateAssets>>()+std::mem::size_of::<CandidateAssets>();
    if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
    state.raster=Some(CandidateAssets::new(self.identity,self.job,plan,67_108_864,89_478_488));
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
   }
   if let Some(stage)=state.raster.as_mut(){
    if state.assets.is_none(){
     if !stage.ready(self.identity,self.job,plan){stage.advance(self.identity,self.job,plan,cx)?;return Ok(false)}
     let grant=cx.retained_grant();let extra=std::mem::size_of::<Option<Vec<RasterText>>>();
     if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items<2||grant.maximum_copy_bytes<extra||grant.maximum_depth==0{return Ok(false)}
     let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant};
     let Some((assets,mut progress))=stage.take(self.identity,self.job,plan,child)else{return Ok(false)};
     state.assets=Some(assets);progress.copied_items+=1;progress.copied_bytes+=extra;
     cx.consume_retained(progress)?;cx.consume_fuel(1);return Ok(false)
    }
    if !stage.terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.candidate-assets-not-closed").into())}
    let grant=cx.retained_grant();let bytes=std::mem::size_of::<Option<CandidateAssets>>();
    if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
    state.raster=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);
   }
   if state.assets.is_none(){return Ok(false)}
       if viewer&&state.framing.is_none(){
    if state.framing_work.is_none(){let document=state.producer.as_ref().and_then(|producer|producer.document()).ok_or_else(||ValueError::invariant("drawing.viewer.snapshot-missing"))?;let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<FramingWork>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.framing_work=Some(FramingWork::new(document));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
    let work=state.framing_work.as_mut().unwrap();if !work.done(){let g=cx.retained_grant();let bytes=std::mem::size_of::<FramingWork>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}let p=work.step(scene,g);cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
    let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<FramingWork>>()+std::mem::size_of::<Option<[f64;4]>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.framing=work.result();state.framing_work=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
   }
   if let Some(lane)=state.lane.as_mut(){if lane.ready(){return Ok(true)}let fuel=cx.fuel_remaining();if fuel==0||cx.should_yield(){return Ok(false)}let units=usize::try_from(fuel.min(1024)).unwrap_or(1024);let turn=lane.step(self.identity,self.job,units,cx.retained_grant());semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(false)}
   if state.json.is_some(){
    if state.lane_spare.is_none(){let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<Vec<LaneSegment>>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.lane_spare=Some(Vec::new());cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
    let length=state.json.as_ref().unwrap().len();let count=length.div_ceil(semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES-3);if length>u32::MAX as usize||count>semio_plugin::canvas2d_borrowed_page_segment_limit(){return Err(ValueError::invariant("drawing.viewer.lane-capacity").into())}let spare=state.lane_spare.as_mut().unwrap();
    if spare.capacity()<count{let g=cx.retained_grant();let capacity=count.checked_mul(std::mem::size_of::<LaneSegment>()).ok_or_else(||ValueError::invariant("drawing.viewer.lane-capacity"))?;if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_capacity_bytes<capacity{return Ok(false)}let result=spare.try_reserve_exact(count);let p=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:spare.capacity()*std::mem::size_of::<LaneSegment>(),..Default::default()};cx.consume_retained(p)?;cx.consume_fuel(1);if result.is_err(){return Err(ValueError::invariant("drawing.viewer.lane-allocation").into())}return Ok(false)}
    let g=cx.retained_grant();let extra=std::mem::size_of::<Option<OwnedLane>>()+std::mem::size_of::<Option<SceneLaneBytes>>()+std::mem::size_of::<Option<Vec<LaneSegment>>>();if cx.should_yield()||cx.fuel_remaining()<2||g.maximum_items<2||g.maximum_depth==0||g.maximum_copy_bytes<extra{return Ok(false)}let child=RetainedCloneGrant{maximum_items:g.maximum_items-1,maximum_copy_bytes:g.maximum_copy_bytes-extra,..g};
    let json=state.json.take().unwrap();let spare=state.lane_spare.take().unwrap();match OwnedLane::admit(self.identity,self.job,json,spare,child){Ok((lane,mut p))=>{state.lane=Some(lane);p.copied_items+=1;p.copied_bytes+=extra;cx.consume_retained(p)?;cx.consume_fuel(2);return Ok(false)},Err((json,spare))=>{state.json=Some(json);state.lane_spare=Some(spare);return Ok(false)}}
   }
   if state.json_stage.is_none(){let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<CandidateJson>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.json_stage=Some(CandidateJson::new(self.identity,self.job,plan,!viewer));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
   let stage=state.json_stage.as_mut().ok_or_else(||ValueError::invariant("drawing.viewer.json-owner-missing"))?;
   if !stage.ready(){stage.advance(self.identity,self.job,plan,state.assets.as_deref().unwrap_or(&[]),state.frame.as_ref(),cx)?;return Ok(false)}
   let grant=cx.retained_grant();let extra=std::mem::size_of::<Option<SceneLaneBytes>>();if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items<2||grant.maximum_depth==0||grant.maximum_copy_bytes<extra{return Ok(false)}
   let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant};let Some((json,mut p))=stage.take(self.identity,self.job,plan,child)else{return Ok(false)};
   state.json=Some(json);p.copied_items+=1;p.copied_bytes+=extra;cx.consume_retained(p)?;cx.consume_fuel(1);Ok(false)
  })();
  if result.is_err(){state.transfer(SceneTransfer::Discard);state.cancelled=true;fail_current(self.identity,self.slot);}
  result
 }
}
impl BoundedJob for GeometryJob{
 fn step(&mut self,_original:&mut IoRunControl<'_,'_>,_snapshot:&mut SqliteSnapshotControl<'_>,cx:&mut StepContext<'_>)->Result<JobStep,OriginalTurnFailure>{if !self.raster_phase(cx)?{return Ok(JobStep::Running(None))}Ok(self.advance(cx))}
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
fn geometry_admit(job:u64,input:&mut Option<Vec<u8>>,restored:&mut Option<Vec<u8>>,cx:&mut StepContext<'_>)->Result<Option<Box<dyn BoundedJob>>,ValueError>{
 let invalid=|message:&'static str|ValueError::literal(ValueRefusalKind::InvalidValue,message);
 let bytes=input.as_deref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.geometry.input"))?;
 if bytes.len()!=63||bytes[0]!=1||u64::from_le_bytes(bytes[55..63].try_into().unwrap())!=job||job&!COUNTER_MAX!=TAG{return Err(invalid("drawing.geometry.input"));}
 let slot=usize::from(u16::from_le_bytes(bytes[1..3].try_into().unwrap()));let identity=SceneIdentity{instance:u32::from_le_bytes(bytes[3..7].try_into().unwrap()),base:u64::from_le_bytes(bytes[7..15].try_into().unwrap()),generation:u64::from_le_bytes(bytes[15..23].try_into().unwrap()),revision:bytes[23..55].try_into().unwrap()};
 let shell=MOUNTED.with(|r|{let r=r.borrow();let shell=r.shells.get(slot).ok_or_else(||invalid("drawing.geometry.slot"))?.clone();if !shell.try_borrow().is_ok_and(|owner|owner.as_ref().is_some_and(|state|state.job_id==job&&state.identity.matches(identity))){return Err(invalid("drawing.geometry.stale-factory"));}Ok(shell)})?;
 semio_plugin::reactor::jobs::admit_original_job(input,restored,cx,move |input,restored|GeometryJob{shell,slot,identity,job,input:Some(input),restored})
}
thread_local!{static REGISTERED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
/// 🏭️ Register the genuine host factory before any render can spawn work.
pub fn initialize(){MOUNTED.with(|r|{let _=r.borrow().counter;});if !REGISTERED.with(std::cell::Cell::get)&&semio_plugin::reactor::jobs::register_bounded_job_kind(KIND,BoundedJobFactory{admit:geometry_admit,demands:geometry_demands}){REGISTERED.with(|registered|registered.set(true));}}
/// 🔍️ Reserve a free retained shell before requesting the genuine source read.
pub fn prepare(render:AppRenderOperationContext,document:&DrawingSnapshot)->bool{prepare_source(identity(render),document,if document.assets.is_empty(){SceneProjection::Geometry}else{SceneProjection::EditorSources})}
/// 👁️ Reserves a viewer lane with the genuine source read.
pub fn prepare_viewer(render:AppRenderOperationContext,document:&DrawingSnapshot)->bool{prepare_source(identity(render),document,SceneProjection::ViewerLayers)}
fn prepare_source(id:SceneIdentity,document:&DrawingSnapshot,projection:SceneProjection)->bool{
 initialize();
 if id.instance==0||document.layers.len()>1024||document.assets.len()>1024{return false;}
 MOUNTED.with(|r|{let mut r=r.borrow_mut();let index=id.instance as usize%INSTANCES;let mut i=match r.instances[index]{Some(i)if i.identity.instance!=id.instance=>return false,Some(mut i)if i.identity.matches(id)=>{i.pending_projection=i.pending_projection.max(projection);let pending=i.pending.is_some();r.instances[index]=Some(i);return pending},Some(i)=>i,None=>Instance{identity:id,candidate:None,visual:None,pending:None,pending_projection:SceneProjection::Geometry,failed:false}};
  if let Some(old)=i.pending.take(){r.retiring[old]=false;}
  let Some(slot)=r.shells.iter().enumerate().find_map(|(slot,shell)|(!r.retiring[slot]&&shell.try_borrow().is_ok_and(|owner|owner.is_none())&&!r.instances.iter().flatten().any(|i|i.pending==Some(slot))).then_some(slot))else{return false};
  i.identity=id;i.pending=Some(slot);i.pending_projection=projection;i.failed=false;r.instances[index]=Some(i);true
 })
}
/// 🖱️ Reserve the current pointer source before the host supplies its genuine read.
pub fn prepare_query(source:SceneIdentity,document:&DrawingSnapshot)->bool{prepare_source(source,document,SceneProjection::Geometry)}
/// 🔁️ Start one revision job and cancel only its superseded private candidate.
pub fn reconcile(render:Option<AppRenderOperationContext>,take:impl FnOnce()->Result<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,Fault>)->Vec<Effect>{let Some(render)=render else{return Vec::new()};MOUNTED.with(|r|{let mut r=r.borrow_mut();let index=render.app_instance_id as usize%INSTANCES;let Some(mut i)=r.instances[index].filter(|i|i.identity.matches(identity(render)))else{return Vec::new()};let Some(slot)=i.pending else{return Vec::new()};let Some(next)=r.counter.checked_add(1).filter(|next|*next<=COUNTER_MAX)else{return Vec::new()};let Ok(read)=take()else{return Vec::new()};r.counter=next;let job=TAG|next;let mut effects=Vec::with_capacity(2);
 if let Some(old)=i.candidate.filter(|old|Some(*old)!=i.visual){r.retiring[old]=true;if let Some(state)=r.shells[old].borrow_mut().as_mut(){state.cancelled=true;effects.push(Effect::CancelJob{job:state.job_id});}}
 *r.shells[slot].borrow_mut()=Some(State::new(i.identity,job,i.pending_projection,read));i.pending=None;i.candidate=Some(slot);r.instances[index]=Some(i);effects.push(Effect::SpawnJob{job,kind:KIND.to_string(),input:input(slot,i.identity,job),placement:JobPlacement::Isolated});effects
})}
/// 👁️ Borrow the last complete picture while the current revision prepares its replacement.
pub fn with_visual<R>(render:Option<AppRenderOperationContext>,build:impl FnOnce(Option<&PreparedScene>,u32,bool,Option<LaneView<'_>>,Option<MountedEditorArtboard>)->R)->R{let shell=render.and_then(|render|MOUNTED.with(|r|{let r=r.borrow();let i=r.instances[render.app_instance_id as usize%INSTANCES]?;if i.identity.instance!=render.app_instance_id{return None;}Some(r.shells[i.visual?].clone())}));let Some(shell)=shell else{return build(None,0,false,None,None)};let Ok(owner)=shell.try_borrow()else{return build(None,0,false,None,None)};let Some(state)=owner.as_ref()else{return build(None,0,false,None,None)};
 let lane=(state.projection==SceneProjection::EditorSources).then(||state.lane.as_ref().and_then(|lane|lane.view(state.identity,state.job_id))).flatten();
 let artboard=state.frame.as_ref().map(|frame|MountedEditorArtboard{dimensions:frame.dimensions,authored:frame.authored});
 build(state.visual.as_ref(),(state.job_id&COUNTER_MAX)as u32,render.is_some_and(|render|state.identity.matches(identity(render))),lane,artboard)}
/// 🔐️ Borrows the authenticated displayed Viewer lane and the bounds of that same visual.
pub fn with_viewer_lane<R>(render:AppRenderOperationContext,build:impl FnOnce(LaneView<'_>,[f64;4])->R)->Option<R>{
 let captured=identity(render);
 let shell=MOUNTED.with(|registry|{
  let registry=registry.borrow();
  let entry=registry.instances[captured.instance as usize%INSTANCES]?;
  if !entry.identity.matches(captured){return None}
  Some(registry.shells[entry.visual?].clone())
 })?;
 let owner=shell.try_borrow().ok()?;
 let state=owner.as_ref()?;
 if state.identity.instance!=captured.instance||state.projection!=SceneProjection::ViewerLayers||state.visual.is_none(){return None}
 let lane=state.lane.as_ref()?.view(state.identity,state.job_id)?;
 Some(build(lane,state.framing?))
}

/// 🎯️ Borrow geometry only while every captured source lane matches the mounted live revision.
pub struct MountedSceneQuery<'a>{pub scene:&'a PreparedScene,pub source:SceneIdentity,pub build:u64}
impl MountedSceneQuery<'_>{
 pub fn stamp(&self,entry:usize)->Option<semio_s_artifact_draw_drawing_scene_paint::PreparedRegionStamp>{(entry<self.scene.geometry.len()).then_some(semio_s_artifact_draw_drawing_scene_paint::PreparedRegionStamp{source:self.source,build:self.build,entry,flatness:self.scene.flatness})}
}
/// 🔐️ A short borrow supplies the actual complete cache and its exact source/build authority.
pub fn with_query<R>(captured:SceneIdentity,query:impl FnOnce(SceneAdmissionStatus,Option<MountedSceneQuery<'_>>)->R)->R{
 let observed=MOUNTED.with(|r|{let r=r.borrow();let i=r.instances[captured.instance as usize%INSTANCES].filter(|i|i.identity.instance==captured.instance)?;Some((i,i.visual.map(|slot|r.shells[slot].clone())))});
 let Some((i,shell))=observed else{return query(scene_admission(captured,None,None,false,false),None)};
 let preparing=i.pending.is_some()||i.candidate.is_some();let baseline=scene_admission(captured,Some(i.identity),None,preparing,i.failed);
 if matches!(baseline,SceneAdmissionStatus::Stale)||captured.instance==0{return query(baseline,None);}
 let Some(shell)=shell else{return query(baseline,None)};let Ok(owner)=shell.try_borrow()else{return query(if baseline==SceneAdmissionStatus::Failed{baseline}else{SceneAdmissionStatus::Pending},None)};
 let state=owner.as_ref();let plan=state.and_then(|state|state.visual.as_ref());let visual=state.filter(|_|plan.is_some()).map(|state|state.alias.unwrap_or(state.identity));let status=scene_admission(captured,Some(i.identity),visual,preparing,i.failed);query(status,if status==SceneAdmissionStatus::Ready{Some(MountedSceneQuery{scene:plan.unwrap(),source:visual.unwrap(),build:state.unwrap().job_id})}else{None})
}
/// 🎟️ The exact mounted owner delegates each cleanup currency to its original child.
pub struct GeometryOwner{instance:u32}
impl GeometryOwner{
 pub fn new(instance:u32)->Self{Self{instance}}
 fn terminal(registry:&Registry,instance:u32)->bool{!registry.instances.iter().flatten().any(|entry|entry.identity.instance==instance)&&registry.shells.iter().all(|shell|shell.try_borrow().is_ok_and(|owner|owner.as_ref().is_none_or(|state|state.identity.instance!=instance)))}
 fn slot(registry:&Registry,instance:u32)->Result<Option<usize>,ValueError>{for offset in 0..SHELLS{let slot=(registry.cursor+offset)%SHELLS;let owner=registry.shells[slot].try_borrow().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"Drawing geometry worker is checked out"))?;if owner.as_ref().is_some_and(|state|state.identity.instance==instance&&state.cleanup_pending()){return Ok(Some(slot));}}Ok(None)}
 fn demands(&self,body:usize)->Result<[usize;4],ValueError>{MOUNTED.with(|registry|{let registry=registry.borrow();let Some(slot)=Self::slot(&registry,self.instance)?else{return Ok([0;4])};let owner=registry.shells[slot].try_borrow().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"Drawing geometry worker is checked out"))?;owner.as_ref().unwrap().demands(body)})}
 pub fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?[0])}
 pub fn next_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.demands(body)?[1])}
 pub fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?[2])}
 pub fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?[3])}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();let Some(slot)=Self::slot(&registry,self.instance)?else{return Ok(if Self::terminal(&registry,self.instance){RetainedCloneStep::Complete(Default::default())}else{RetainedCloneStep::Progress(Default::default())})};let mut owner=registry.shells[slot].try_borrow_mut().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"Drawing geometry worker is checked out"))?;let state=owner.as_mut().unwrap();let step=state.close_step(body,effect)?;let empty=state.empty();if empty{*owner=None;}drop(owner);if empty{for instance in registry.instances.iter_mut().flatten(){if instance.candidate==Some(slot){instance.candidate=None;}if instance.visual==Some(slot){instance.visual=None;}}registry.retiring[slot]=false;}Ok(if Self::terminal(&registry,self.instance){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})})}
 /// 🚪️ Normal lifecycle handoff retains private children before caller-funded cleanup.
 pub fn begin_close(&mut self)->Result<(),ValueError>{MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();let index=self.instance as usize%INSTANCES;if registry.instances[index].is_some_and(|instance|instance.identity.instance==self.instance){registry.instances[index]=None;}for slot in 0..SHELLS{let mut owner=registry.shells[slot].try_borrow_mut().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"Drawing geometry worker is checked out"))?;if let Some(state)=owner.as_mut().filter(|state|state.identity.instance==self.instance){state.begin_close();drop(owner);registry.retiring[slot]=true;}}Ok(())})}
 pub fn terminal_is_empty(&self)->bool{terminal_is_empty(self.instance)}
}
fn demand_of(demands:[usize;4])->RetirementDemand{RetirementDemand{copy_bytes:demands[0],capacity_bytes:demands[1],release_bytes:demands[2],depth:demands[3]}}
fn lifecycle(step:RetainedCloneStep)->PluginLifecycleStep{match step{RetainedCloneStep::Complete(progress)=>PluginLifecycleStep::Complete(progress),RetainedCloneStep::Progress(progress)=>PluginLifecycleStep::Progress(progress)}}
/// 🧹️ True while any retained scene shell of the instance still owns cleanup work, including its store read lease.
pub fn maintenance_pending(instance:u32)->bool{sweep(instance);MOUNTED.with(|r|r.borrow().shells.iter().any(|shell|shell.try_borrow().is_ok_and(|owner|owner.as_ref().is_some_and(|state|state.identity.instance==instance&&state.cleanup_pending()))))}
/// 🧹️ Closes every superseded picture whose publication-time close was refused because its shell was borrowed.
fn sweep(instance:u32){MOUNTED.with(|r|{let r=r.borrow();for(slot,shell) in r.shells.iter().enumerate(){if r.retiring[slot]{if let Ok(mut owner)=shell.try_borrow_mut(){if let Some(state)=owner.as_mut().filter(|state|state.identity.instance==instance&&state.visual.is_some()&&state.discard.is_none()){state.begin_close();}}}}})}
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

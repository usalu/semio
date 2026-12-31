//! 🖼️ Builds and retires the exact mounted scene's bounded raster publication.
use super::*;
use semio_framework_value::paged::Utf8Text;
use super::candidate_assets::CandidateAssets;
use super::candidate_json::CandidateJson;
use semio_s_artifact_draw_drawing_scene_canvas_output::{artboard::ArtboardWork, framing::FramingWork, lane::OwnedLane};

pub(super) struct Publication {
 identity:SceneIdentity,job:u64,plan:PublicationPlanBinding,artboard:ArtboardWork,framing:FramingWork,
 frame:Option<MountedFrame>,assets:Option<CandidateAssets>,texts:Option<Vec<RasterText>>,
 json:Option<CandidateJson>,bytes:Option<SceneLaneBytes>,segments:Option<Vec<LaneSegment>>,
 lane:Option<OwnedLane>,texts_close:Option<ControlledRetirement<Vec<RasterText>>>,
 bytes_close:Option<ControlledRetirement<SceneLaneBytes>>,segments_close:Option<ControlledRetirement<Vec<LaneSegment>>>,
 lane_close:Option<ControlledRetirement<OwnedLane>>,reuse_binding:Option<Option<(u64,usize,usize,usize,usize)>>,cancelled:bool,
}
impl Publication {
 pub(super) fn new(identity:SceneIdentity,job:u64,plan:&DocumentScenePlan,document:&DrawingSnapshot)->Self{Self::new_with_plan(identity,job,plan.into(),document)}
 pub(super) fn new_with_plan(identity:SceneIdentity,job:u64,plan:PublicationPlan<'_>,document:&DrawingSnapshot)->Self {
  Self{identity,job,plan:plan.binding(),artboard:ArtboardWork::default(),framing:FramingWork::new(document),frame:None,assets:Some(CandidateAssets::new(identity,job,plan,67_108_864,89_478_488)),texts:None,json:None,bytes:None,segments:None,lane:None,texts_close:None,bytes_close:None,segments_close:None,lane_close:None,reuse_binding:None,cancelled:false}
 }
 pub(super) fn ready(&self)->bool { !self.cancelled&&self.lane.as_ref().is_some_and(OwnedLane::ready) }
 #[cfg(test)]
 pub(super) fn borrowed_raster_count(&self)->usize { self.texts.as_deref().map_or(0,|texts|texts.iter().filter(|text|text.baseline.is_some()).count()) }
 pub(super) fn view(&self)->Option<LaneView<'_>> { self.lane.as_ref()?.view(self.identity,self.job) }
 pub(super) fn frame(&self)->Option<MountedFrame> { self.ready().then_some(self.frame?) }
 pub(super) fn advance(&mut self,plan:&DocumentScenePlan,scene:&PreparedScene,document:&DrawingSnapshot,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{self.advance_plan(plan.into(),scene,document,None,cx)}
 /// 🧱️ Reprojects only pixels while the live baseline retains all nodes and the sealed frame.
 pub(super) fn advance_rasters(&mut self,plan:PublicationPlan<'_>,scene:&PreparedScene,document:&DrawingSnapshot,baseline:&Publication,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !std::ptr::eq(plan.nodes,scene.plan.nodes.as_slice()){return Err(ValueError::invariant("drawing.publication.baseline-nodes").into())}
  self.advance_plan(plan,scene,document,Some((&scene.plan,baseline)),cx)
 }
 fn advance_plan(&mut self,plan:PublicationPlan<'_>,scene:&PreparedScene,document:&DrawingSnapshot,baseline:Option<(&DocumentScenePlan,&Publication)>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if self.cancelled||self.plan!=plan.binding(){return Err(ValueError::invariant("drawing.publication.source-changed").into())}
  if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0{return Ok(())}
  let loan=if let Some((base,owner))=baseline{
   if !owner.ready()||!owner.identity.matches(self.identity)||owner.job==self.job||owner.reuse_binding!=Some(None){return Err(ValueError::invariant("drawing.publication.baseline-stale").into())}
   let texts=owner.texts.as_deref().ok_or_else(||ValueError::invariant("drawing.publication.baseline-missing"))?;Some((base,texts,owner.job))
  }else{None};
  let binding=loan.map(|(base,texts,job)|(job,base.assets.as_ptr() as usize,base.assets.len(),texts.as_ptr() as usize,texts.len()));
  if let Some(known)=self.reuse_binding{if known!=binding{return Err(ValueError::invariant("drawing.publication.baseline-changed").into())}}else{
   let bytes=std::mem::size_of::<Option<Option<(u64,usize,usize,usize,usize)>>>() ;let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(())}
   self.reuse_binding=Some(binding);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
  }
  let base=loan.map(|(plan,texts,_)|(plan,texts));
  if self.frame.is_none(){
   let frame=if let Some((_,owner))=baseline{
    owner.frame().ok_or_else(||ValueError::invariant("drawing.publication.baseline-frame"))?
   }else{
    if !self.framing.done(){let progress=self.framing.step(scene,cx.retained_grant());if progress.copied_items!=0{cx.consume_retained(progress)?;cx.consume_fuel(1)}return Ok(())}
    if document.artboard.is_none()&&!self.artboard.done(){let progress=self.artboard.step(document,|id|scene.plan.nodes.iter().position(|node|id.text_bytes()==node.id.len()&&(0..id.text_chunk_count()).filter_map(|at|id.text_chunk(at)).flat_map(str::bytes).eq(node.id.bytes())).and_then(|at|scene.geometry.get(at)?.geometry_bounds).map(|bounds|[bounds[2],bounds[3]]),cx.retained_grant());if progress.copied_items!=0{cx.consume_retained(progress)?;cx.consume_fuel(1)}return Ok(())}
    let dimensions=if let Some(board)=&document.artboard{[board.width,board.height]}else{self.artboard.dimensions().ok_or_else(||ValueError::invariant("drawing.publication.artboard"))?};
    let bounds=self.framing.result().ok_or_else(||ValueError::invariant("drawing.publication.bounds"))?;
    MountedFrame{dimensions,bounds}
   };
   let bytes=std::mem::size_of::<Option<MountedFrame>>();let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(())}
   cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);self.frame=Some(frame);return Ok(())
  }
  if let Some(assets)=self.assets.as_mut(){
   if self.texts.is_none(){if !assets.ready(self.identity,self.job,plan){return assets.advance_reusing(self.identity,self.job,plan,base,cx)}
    if let Some((texts,progress))=assets.take(self.identity,self.job,plan,cx.retained_grant()){self.texts=Some(texts);cx.consume_retained(progress)?;cx.consume_fuel(1)}return Ok(())}
   if !assets.terminal_is_empty(){assets.cancel();let demand=assets.close_demand(cx.retained_grant().maximum_copy_bytes)?;let grant=cx.retained_grant();original_lifecycle_effect_step(cx,grant,demand,|_,effect|{let step=assets.close_step(effect.grant().maximum_copy_bytes,effect)?;Ok((PluginLifecycleStep::retained(step,assets.terminal_is_empty()),assets.terminal_is_empty()))}).map_err(OriginalTurnFailure::from)?;return Ok(())}
   let bytes=std::mem::size_of::<Option<CandidateAssets>>();let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(())}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);self.assets=None;return Ok(())
  }
  if self.json.is_none()&&self.bytes.is_none()&&self.lane.is_none(){
   let bytes=std::mem::size_of::<Option<CandidateJson>>();let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(())}
   cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);self.json=Some(CandidateJson::new(self.identity,self.job,plan,true,None,semio_plugin::canvas2d_borrowed_page_segment_limit()));return Ok(())
  }
  if let Some(json)=self.json.as_mut(){
   if self.bytes.is_none(){if !json.ready(){return json.advance_reusing(self.identity,self.job,plan,self.texts.as_deref().unwrap_or(&[]),base,cx)}
    if let Some((bytes,progress))=json.take(self.identity,self.job,plan,cx.retained_grant()){self.bytes=Some(bytes);cx.consume_retained(progress)?;cx.consume_fuel(1)}return Ok(())}
   if !json.terminal_is_empty(){json.cancel();let demand=json.close_demand(cx.retained_grant().maximum_copy_bytes)?;let grant=cx.retained_grant();original_lifecycle_effect_step(cx,grant,demand,|_,effect|{let step=json.close_step(effect.grant().maximum_copy_bytes,effect)?;Ok((PluginLifecycleStep::retained(step,json.terminal_is_empty()),json.terminal_is_empty()))}).map_err(OriginalTurnFailure::from)?;return Ok(())}
   let bytes=std::mem::size_of::<Option<CandidateJson>>();let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(())}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);self.json=None;return Ok(())
  }
  if self.segments.is_none()&&self.lane.is_none(){
   let length=self.bytes.as_ref().ok_or_else(||ValueError::invariant("drawing.publication.bytes"))?.len();
   let count=OwnedLane::segment_capacity(length).ok_or_else(||ValueError::invariant("drawing.publication.segment-limit"))?;
   let capacity=count.checked_mul(std::mem::size_of::<LaneSegment>()).ok_or_else(||ValueError::invariant("drawing.publication.segment-extent"))?;
   let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Vec<LaneSegment>>(),capacity_bytes:capacity,depth:1,..Default::default()};if !cx.admit_work_step(demand)?{return Ok(())}
   let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*effect.actual()=Some(0);let mut segments=Vec::new();let result=segments.try_reserve_exact(count);let actual=segments.capacity()*std::mem::size_of::<LaneSegment>();*effect.actual()=Some(actual);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Vec<LaneSegment>>(),retained_capacity_bytes:actual,..Default::default()};self.segments=Some(segments);if result.is_err()||actual>effect.grant().maximum_capacity_bytes{return Err(ValueError::invariant("drawing.publication.segment-allocation").with_retained_progress(progress))}Ok(RetainedCloneStep::Progress(progress))})? else{return Ok(())};semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result,work})?;return Ok(())
  }
  if self.lane.is_none(){
   let grant=cx.retained_grant();let bytes=self.bytes.take().unwrap();let segments=self.segments.take().unwrap();
   let rows=self.texts.as_deref().map_or(0,<[RasterText]>::len);
   match OwnedLane::admit_raster(self.identity,self.job,bytes,segments,rows,grant){Ok((lane,progress))=>{self.lane=Some(lane);cx.consume_retained(progress)?;cx.consume_fuel(1)},Err((bytes,segments))=>{self.bytes=Some(bytes);self.segments=Some(segments)}}return Ok(())
  }
  let lane=self.lane.as_mut().unwrap();if !lane.ready(){let units=usize::try_from(cx.fuel_remaining().min(4096)).unwrap_or(4096);let turn=lane.step(self.identity,self.job,units,cx.retained_grant());semio_framework_job::receive_original_retained_work(cx,turn)?;}Ok(())
 }
 pub(super) fn cancel(&mut self){self.cancelled=true;if let Some(child)=&mut self.assets{child.cancel()}if let Some(child)=&mut self.json{child.cancel()}}
 pub(super) fn terminal_is_empty(&self)->bool{self.assets.is_none()&&self.json.is_none()&&self.texts.is_none()&&self.bytes.is_none()&&self.segments.is_none()&&self.lane.is_none()&&self.texts_close.is_none()&&self.bytes_close.is_none()&&self.segments_close.is_none()&&self.lane_close.is_none()}
 pub(super) fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(child)=&self.assets{if !child.terminal_is_empty(){return child.close_demand(body)}}
  if let Some(child)=&self.json{if !child.terminal_is_empty(){return child.close_demand(body)}}
  macro_rules! owner{($owner:expr)=>{if let Some(owner)=$owner{if !owner.terminal_is_empty(){return owner.next_demand(body)}}}}
  owner!(&self.texts_close);owner!(&self.bytes_close);owner!(&self.segments_close);owner!(&self.lane_close);
  Ok(RetirementDemand{depth:usize::from(!self.terminal_is_empty()),..Default::default()})
 }
 pub(super) fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{
  if !self.cancelled{return Err(ValueError::invariant("drawing.publication.close-intent").into())}
  if let Some(child)=&mut self.assets{if !child.terminal_is_empty(){return child.close_step(body,effect)}plugin_pay_unit(effect)?;self.assets=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if let Some(child)=&mut self.json{if !child.terminal_is_empty(){return child.close_step(body,effect)}plugin_pay_unit(effect)?;self.json=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  macro_rules! owner{($owner:expr)=>{if let Some(owner)=$owner.as_mut(){if !owner.terminal_is_empty(){return plugin_settle_poll(owner.step(body,effect))}plugin_pay_unit(effect)?;*$owner=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}}}
  owner!(&mut self.texts_close);owner!(&mut self.bytes_close);owner!(&mut self.segments_close);owner!(&mut self.lane_close);
  if self.texts.is_some(){plugin_pay_unit(effect)?;self.texts_close=self.texts.take().map(ControlledRetirement::retain)}
  else if self.bytes.is_some(){plugin_pay_unit(effect)?;self.bytes_close=self.bytes.take().map(ControlledRetirement::retain)}
  else if self.segments.is_some(){plugin_pay_unit(effect)?;self.segments_close=self.segments.take().map(ControlledRetirement::retain)}
  else if self.lane.is_some(){plugin_pay_unit(effect)?;self.lane_close=self.lane.take().map(ControlledRetirement::retain)}
  else{return Ok(RetainedCloneStep::Complete(Default::default()))}
  Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};
 use semio_framework_pixels::RasterImage;
 use semio_s_artifact_draw_drawing_model::DrawingArtboard;
 use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent,DocumentSceneNode,testkit::paged_raster_fixture};
 use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
 use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCounts;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
 #[test]
 fn publication_builds_and_retires_its_exact_lane(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../📃scene-json-source/🧪️tests/🔣️.json")).unwrap();
  let raster:serde_json::Value=serde_json::from_str(include_str!("../../🖼️asset/🧪️tests/🔣️.json")).unwrap();
  let width=fixture["frame"][0].as_f64().unwrap();let height=fixture["frame"][1].as_f64().unwrap();
  let asset=raster["id"].as_str().unwrap();let image_width=raster["width"].as_u64().unwrap() as u32;let image_height=raster["height"].as_u64().unwrap() as u32;
  let image=paged_raster_fixture(RasterImage{width:image_width,height:image_height,pixels:serde_json::from_value(raster["original"].clone()).unwrap()});
  let node=DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"test-image".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Image{asset:asset.into(),width:f64::from(image_width),height:f64::from(image_height),crop:None}};
  let identity=SceneIdentity{instance:1,base:2,generation:3,revision:[4;32]};
  let scene=PreparedScene{plan:DocumentScenePlan{assets:vec![RasterSceneAsset{picture:None,id:asset.into(),image}],nodes:vec![node]},geometry:Vec::new(),flatness:CANVAS_FLATNESS,counts:PreparedSceneCounts::default()};
  let document=DrawingSnapshot{artboard:Some(DrawingArtboard{width,height}),..Default::default()};let mut publication=Publication::new(identity,9,&scene.plan,&document);
  let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(735),Generation(1),stock,||Some(1),u64::MAX,1_000_000);
  caller.turn(RetainedCloneGrant{maximum_copy_bytes:0,..grant()},|cx|publication.advance(&scene.plan,&scene,&document,cx)).unwrap();assert!(publication.view().is_none());
  for _ in 0..10000{if publication.ready(){break}caller.turn(grant(),|cx|publication.advance(&scene.plan,&scene,&document,cx)).unwrap()}
  let view=publication.view().unwrap();let bytes:Vec<_>=(0..view.lane.len()).map(|index|*view.lane.retained_bytes().get(index).unwrap()).collect();let value:serde_json::Value=serde_json::from_slice(&bytes).unwrap();
  assert_eq!(value,raster["rasterSources"]);
  assert_eq!(publication.frame(),Some(MountedFrame{dimensions:[width,height],bounds:[0.0,0.0,width,height]}));
  publication.cancel();for _ in 0..10000{if publication.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=publication.close_demand(4096)?;let loan=cx.retained_grant();original_lifecycle_effect_step(cx,loan,demand,|_,effect|{let step=publication.close_step(4096,effect)?;let done=publication.terminal_is_empty();Ok((PluginLifecycleStep::retained(step,done),done))}).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}assert!(publication.terminal_is_empty());caller.retire(grant());
 }

 #[test]
 fn publication_reuses_only_exact_live_baseline_text(){
  let empty=DocumentScenePlan::default();let other=DocumentScenePlan::default();
  assert!(PublicationPlan::from(&empty).binding()!=PublicationPlan::from(&other).binding());
  let input:serde_json::Value=serde_json::from_str(include_str!("../../🖼️asset/🧪️tests/🔣️.json")).unwrap();
  let asset=input["id"].as_str().unwrap();let width=input["width"].as_u64().unwrap() as u32;let height=input["height"].as_u64().unwrap() as u32;
  let image=paged_raster_fixture(RasterImage{width,height,pixels:serde_json::from_value(input["original"].clone()).unwrap()});
  let make_scene=|image|{let node=DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"test-image".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Image{asset:asset.into(),width:f64::from(width),height:f64::from(height),crop:None}};PreparedScene{plan:DocumentScenePlan{assets:vec![RasterSceneAsset{picture:None,id:asset.into(),image}],nodes:vec![node]},geometry:Vec::new(),flatness:CANVAS_FLATNESS,counts:PreparedSceneCounts::default()}};
  let identity=SceneIdentity{instance:1,base:2,generation:3,revision:[4;32]};let document=DrawingSnapshot{artboard:Some(DrawingArtboard{width:8.0,height:8.0}),..Default::default()};
  let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(736),Generation(1),stock,||Some(1),u64::MAX,1_000_000);
  let original=make_scene(image.clone());let mut baseline=Publication::new(identity,9,&original.plan,&document);
  for _ in 0..10000{if baseline.ready(){break}caller.turn(grant(),|cx|baseline.advance(&original.plan,&original,&document,cx)).unwrap()}assert!(baseline.ready());
  let original=Box::new(original);
  let shared=make_scene(image.clone());let plan=PublicationPlan::using_nodes(&shared.plan,&original.plan.nodes);
  let mut candidate=Publication::new_with_plan(identity,10,plan,&document);
  assert!(caller.turn(grant(),|cx|candidate.advance_rasters((&shared.plan).into(),&original,&document,&baseline,cx)).is_err());
  for _ in 0..10000{if candidate.ready(){break}caller.turn(grant(),|cx|candidate.advance_rasters(plan,&original,&document,&baseline,cx)).unwrap()}assert!(candidate.ready());
  let text=&candidate.texts.as_ref().unwrap()[0];assert!(text.uri.is_none());assert_eq!(text.baseline,Some(0));
  assert_eq!(candidate.frame(),baseline.frame());assert!(!candidate.framing.done());
  let bytes=|publication:&Publication|{let view=publication.view().unwrap();(0..view.lane.len()).map(|i|*view.lane.retained_bytes().get(i).unwrap()).collect::<Vec<_>>()};
  assert_eq!(serde_json::from_slice::<serde_json::Value>(&bytes(&candidate)).unwrap(),serde_json::from_slice::<serde_json::Value>(&bytes(&baseline)).unwrap());
  let changed=make_scene(paged_raster_fixture(RasterImage{width,height,pixels:vec![0;4*width as usize*height as usize]}));
  let changed_plan=PublicationPlan::using_nodes(&changed.plan,&original.plan.nodes);
  let mut different=Publication::new_with_plan(identity,11,changed_plan,&document);
  for _ in 0..10000{if different.ready(){break}caller.turn(grant(),|cx|different.advance_rasters(changed_plan,&original,&document,&baseline,cx)).unwrap()}assert!(different.ready());assert!(different.texts.as_ref().unwrap()[0].uri.is_some());
  let mut missing=Publication::new_with_plan(identity,12,plan,&document);caller.turn(grant(),|cx|missing.advance_rasters(plan,&original,&document,&baseline,cx)).unwrap();
  assert!(caller.turn(grant(),|cx|missing.advance_plan(plan,&original,&document,None,cx)).is_err());
  for publication in [&mut missing,&mut different,&mut candidate,&mut baseline]{publication.cancel();for _ in 0..10000{if publication.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=publication.close_demand(4096)?;let loan=cx.retained_grant();original_lifecycle_effect_step(cx,loan,demand,|_,effect|{let step=publication.close_step(4096,effect)?;let done=publication.terminal_is_empty();Ok((PluginLifecycleStep::retained(step,done),done))}).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}assert!(publication.terminal_is_empty());}
  caller.retire(grant());
 }
}

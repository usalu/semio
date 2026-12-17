from pathlib import Path
from difflib import unified_diff
root=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs")
ticket=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END")
original=root.read_text()
s=original
def replace(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a))
 s=s.replace(a,b)
replace('const KIND:&str=', '#[path="🖼️candidate-raster/🦀️.rs"]\nmod candidate_raster;\n#[path="🖼️candidate-assets/🦀️.rs"]\nmod candidate_assets;\nuse candidate_assets::CandidateAssets;\nuse semio_s_artifact_draw_drawing_scene::asset::RasterText;\nconst KIND:&str=')
replace(' visual:Option<PreparedScene>,discard:', ' raster:Option<CandidateAssets>,assets:Option<Vec<RasterText>>,assets_retire:Option<ControlledRetirement<Vec<RasterText>>>,retire_assets:bool,\n visual:Option<PreparedScene>,discard:')
replace('returned:None,visual:None,discard:', 'returned:None,raster:None,assets:None,assets_retire:None,retire_assets:false,visual:None,discard:')
replace(' fn transfer(&mut self,adopt:bool){if let Some(mut cache)', ' fn transfer(&mut self,adopt:bool){if !adopt{if let Some(raster)=self.raster.as_mut(){raster.cancel();}self.retire_assets=true;}if let Some(mut cache)')
replace('self.cleanup.is_some()||self.returned.is_some()}','self.cleanup.is_some()||self.returned.is_some()||self.cancelled&&self.raster.is_some()||self.assets_retire.is_some()||self.retire_assets&&self.assets.is_some()}')
replace('  if let Some(child)=&mut self.returned{','  if self.cancelled&&self.raster.is_some(){\n   let child=self.raster.as_mut().unwrap();\n   if !child.terminal_is_empty(){return child.close_step(body,effect)}\n   plugin_pay_unit(effect)?;self.raster=None;\n  }else if let Some(child)=&mut self.assets_retire{\n   if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}\n   plugin_pay_unit(effect)?;self.assets_retire=None;\n  }else if self.retire_assets&&self.assets.is_some(){\n   plugin_pay_unit(effect)?;self.assets_retire=Some(ControlledRetirement::retain(self.assets.take().unwrap()));\n  }else if let Some(child)=&mut self.returned{')
replace('  child!(&self.returned);','  if self.cancelled{if let Some(child)=&self.raster{if child.terminal_is_empty(){return Ok([0,0,0,1])}let d=child.close_demand(body)?;return Ok([d.copy_bytes,d.capacity_bytes,d.release_bytes,d.depth]);}}\n  child!(&self.assets_retire);\n  if self.retire_assets&&self.assets.is_some(){return Ok([0,0,0,1]);}\n  child!(&self.returned);')
replace('&&self.raw_discard.is_none()&&self.staged.is_none()}','&&self.raw_discard.is_none()&&self.staged.is_none()&&self.raster.is_none()&&self.assets.is_none()&&self.assets_retire.is_none()}')
replace(' let delta=previous.keys.as_ref().and_then(|old|scene_delta(old,keys));',' let delta=if previous.assets.is_some(){None}else{previous.keys.as_ref().and_then(|old|scene_delta(old,keys))};')
replace('    let Some(delta)=decide(self.identity,self.slot,keys)else{return JobStep::Running(None)};','     let has_assets=state.producer.as_ref().and_then(|producer|producer.document()).is_some_and(|document|!document.assets.is_empty());\n     let delta=if has_assets{None}else{let Some(delta)=decide(self.identity,self.slot,keys)else{return JobStep::Running(None)};delta};')
replace('     let old=if state.delta.is_none(){visual_shell(self.identity,self.slot)}else{None};','      let has_assets=state.producer.as_ref().and_then(|producer|producer.document()).is_some_and(|document|!document.assets.is_empty());\n      let old=if state.delta.is_none()&&!has_assets{visual_shell(self.identity,self.slot)}else{None};')
replace('    if state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())||state.cache.is_none()&&state.staged.is_some(){','     if state.cache.as_ref().and_then(|cache|cache.result().ok()).is_some_and(|scene|!scene.plan.assets.is_empty())&&(state.assets.is_none()||state.raster.is_some()){return JobStep::Running(None)}\n     if state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())||state.cache.is_none()&&state.staged.is_some(){')
bundle="""/// 🖼️ An exact displayed scene and the raster sources prepared for that same build.
pub struct MountedSceneRasters<'a>{pub scene:&'a PreparedScene,pub sources:&'a [RasterText],pub source:SceneIdentity,pub build:u64}
/// 🔐️ Borrows raster sources only while the matching current registry entry and visible shell are held.
pub fn with_visual_rasters<R>(render:AppRenderOperationContext,build:impl FnOnce(MountedSceneRasters<'_>)->R)->Option<R>{
 let captured=identity(render);
 let shell=MOUNTED.with(|registry|{let registry=registry.borrow();let entry=registry.instances[captured.instance as usize%INSTANCES]?;if !entry.identity.matches(captured){return None}Some(registry.shells[entry.visual?].clone())})?;
 let owner=shell.try_borrow().ok()?;let state=owner.as_ref()?;let scene=state.visual.as_ref()?;let sources=state.assets.as_deref().unwrap_or(&[]);
 if state.identity.instance!=captured.instance||sources.len()!=scene.plan.assets.len(){return None}
 Some(build(MountedSceneRasters{scene,sources,source:state.identity,build:state.job_id}))
}
"""
replace('/// 🎯️ Borrow geometry only while every captured source lane matches the mounted live revision.',bundle+'\n/// 🎯️ Borrow geometry only while every captured source lane matches the mounted live revision.')
phase="""impl GeometryJob{
 /// 🖼️ Prepares the complete URI table while the candidate scene remains private and stable.
 fn raster_phase(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let current=MOUNTED.with(|r|r.borrow().instances[self.identity.instance as usize%INSTANCES].is_some_and(|i|i.identity.matches(self.identity)&&i.candidate==Some(self.slot)));
  if !current{return Ok(true)}
  let mut shell=match self.shell.try_borrow_mut(){Ok(shell)=>shell,Err(_)=>return Ok(false)};
  let Some(state)=shell.as_mut()else{return Ok(true)};
  if state.cancelled||state.job_id!=self.job||!state.identity.matches(self.identity){return Ok(true)}
  if !state.producer.as_ref().is_some_and(|producer|producer.snapshot_authority_matches(self.identity.generation,self.identity.revision)){return Ok(true)}
  let Some(cache)=state.cache.as_ref()else{return Ok(true)};
  let Ok(scene)=cache.result()else{return Ok(true)};
  let plan=&scene.plan;
  if plan.assets.is_empty(){return Ok(true)}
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
   Ok(state.assets.is_some())
  })();
  if result.is_err(){state.transfer(false);state.cancelled=true;fail_current(self.identity,self.slot);}
  result
 }
}
"""
replace('impl BoundedJob for GeometryJob{',phase+'impl BoundedJob for GeometryJob{')
replace('fn step(&mut self,_original:&mut IoRunControl<\'_ ,\'_>', 'THIS_NEVER') if False else None
replace('fn step(&mut self,_original:&mut IoRunControl<\'_ ,\'_>,_snapshot:', 'THIS_NEVER') if False else None
old="fn step(&mut self,_original:&mut IoRunControl<'_,'_>,_snapshot:&mut SqliteSnapshotControl<'_>,cx:&mut StepContext<'_>)->Result<JobStep,OriginalTurnFailure>{Ok(self.advance(cx))}"
new="fn step(&mut self,_original:&mut IoRunControl<'_,'_>,_snapshot:&mut SqliteSnapshotControl<'_>,cx:&mut StepContext<'_>)->Result<JobStep,OriginalTurnFailure>{if !self.raster_phase(cx)?{return Ok(JobStep::Running(None))}Ok(self.advance(cx))}"
replace(old,new)

replace('use semio_s_artifact_draw_drawing_scene::asset::RasterText;', '''#[path="🧮candidate-json/🦀️.rs"]
mod candidate_json;
#[path="🗺scene-bindings/🦀️.rs"]
mod scene_bindings;
#[path="📃scene-json-source/🦀️.rs"]
mod scene_json_source;
#[path="✍scene-json-turn/🦀️.rs"]
mod scene_json_turn;
use candidate_json::CandidateJson;
use scene_json_source::{RasterText,SceneFrame};
''')
replace(' visual:Option<PreparedScene>,discard:', ' json_stage:Option<CandidateJson>,frame:Option<SceneFrame>,json:Option<String>,json_retire:Option<ControlledRetirement<String>>,retire_json:bool,\n visual:Option<PreparedScene>,discard:')
replace('assets_retire:None,retire_assets:false,visual:', 'assets_retire:None,retire_assets:false,json_stage:None,frame:None,json:None,json_retire:None,retire_json:false,visual:')
replace('if !adopt{if let Some(raster)', 'if !adopt{if let Some(stage)=self.json_stage.as_mut(){stage.cancel()}self.retire_json=true;if let Some(raster)')
replace('||self.retire_assets&&self.assets.is_some()}', '||self.retire_assets&&self.assets.is_some()||self.retire_json&&(self.json_stage.is_some()||self.json.is_some())||self.json_retire.is_some()}')
replace('  if self.cancelled&&self.raster.is_some(){', '''  if self.retire_json&&self.json_stage.is_some(){
   let child=self.json_stage.as_mut().unwrap();
   if !child.terminal_is_empty(){return child.close_step(body,effect)}
   plugin_pay_unit(effect)?;self.json_stage=None;self.frame=None;
  }else if let Some(child)=&mut self.json_retire{
   if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}
   plugin_pay_unit(effect)?;self.json_retire=None;
  }else if self.retire_json&&self.json.is_some(){
   plugin_pay_unit(effect)?;self.json_retire=Some(ControlledRetirement::retain(self.json.take().unwrap()));
  }else if self.cancelled&&self.raster.is_some(){''')
replace('  if self.cancelled{if let Some(child)=&self.raster', '''  if self.retire_json{if let Some(child)=&self.json_stage{if child.terminal_is_empty(){return Ok([0,0,0,1])}let d=child.close_demand(body)?;return Ok([d.copy_bytes,d.capacity_bytes,d.release_bytes,d.depth]);}}
  child!(&self.json_retire);
  if self.retire_json&&self.json.is_some(){return Ok([0,0,0,1])}
  if self.cancelled{if let Some(child)=&self.raster''')
replace('&&self.assets_retire.is_none()}', '&&self.assets_retire.is_none()&&self.json_stage.is_none()&&self.json.is_none()&&self.json_retire.is_none()}')
replace('(state.assets.is_none()||state.raster.is_some())','(state.assets.is_none()||state.raster.is_some()||state.json.is_none())')
replace("pub scene:&'a PreparedScene,pub sources:&'a [RasterText],pub source:SceneIdentity,pub build:u64","pub scene:&'a PreparedScene,pub sources:&'a [RasterText],pub json:Option<&'a str>,pub source:SceneIdentity,pub build:u64")
replace('MountedSceneRasters{scene,sources,source:state.identity,build:state.job_id}', 'MountedSceneRasters{scene,sources,json:state.json.as_deref(),source:state.identity,build:state.job_id}')
replace('   Ok(state.assets.is_some())', '''   if state.assets.is_none(){return Ok(false)}
   if state.json.is_some(){return Ok(true)}
   if state.json_stage.is_none(){
    let artboard=state.producer.as_ref().and_then(|producer|producer.document()).and_then(|document|document.artboard.as_ref()).filter(|a|a.width>0.0&&a.height>0.0).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.viewer.artboard-required"))?;
    let grant=cx.retained_grant();let bytes=std::mem::size_of::<Option<CandidateJson>>()+std::mem::size_of::<Option<SceneFrame>>();
    if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
    state.frame=Some(SceneFrame::new(artboard.width,artboard.height));state.json_stage=Some(CandidateJson::new(self.identity,self.job,plan));
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
   }
   let stage=state.json_stage.as_mut().ok_or_else(||ValueError::invariant("drawing.viewer.json-owner-missing"))?;
   if !stage.ready(){stage.advance(self.identity,self.job,plan,state.assets.as_deref().unwrap_or(&[]),state.frame.as_ref().ok_or_else(||ValueError::invariant("drawing.viewer.frame-missing"))?,cx)?;return Ok(false)}
   let grant=cx.retained_grant();let extra=std::mem::size_of::<Option<String>>();if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items<2||grant.maximum_depth==0||grant.maximum_copy_bytes<extra{return Ok(false)}
   let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant};let Some((json,mut p))=stage.take(self.identity,self.job,plan,child)else{return Ok(false)};
   state.json=Some(json);p.copied_items+=1;p.copied_bytes+=extra;cx.consume_retained(p)?;cx.consume_fuel(1);Ok(true)''')


replace('use candidate_json::CandidateJson;', '#[path="📐artboard-work/🦀️.rs"]\nmod artboard_work;\nuse artboard_work::ArtboardWork;\nuse candidate_json::CandidateJson;')
replace(' json_stage:Option<CandidateJson>,frame:', ' artboard_work:Option<ArtboardWork>,json_stage:Option<CandidateJson>,frame:')
replace('retire_assets:false,json_stage:None,frame:', 'retire_assets:false,artboard_work:None,json_stage:None,frame:')
replace('||self.json_retire.is_some()}', '||self.json_retire.is_some()||self.retire_json&&(self.artboard_work.is_some()||self.frame.is_some())}')
replace('  if self.retire_json&&self.json_stage.is_some(){', '''  if self.retire_json&&self.json_stage.is_none()&&(self.artboard_work.is_some()||self.frame.is_some()){
   plugin_pay_unit(effect)?;self.artboard_work=None;self.frame=None;
  }else if self.retire_json&&self.json_stage.is_some(){''')
replace('  if self.retire_json{if let Some(child)=&self.json_stage', '''  if self.retire_json&&self.json_stage.is_none()&&(self.artboard_work.is_some()||self.frame.is_some()){return Ok([0,0,0,1])}
  if self.retire_json{if let Some(child)=&self.json_stage''')
replace('&&self.json_retire.is_none()}', '&&self.json_retire.is_none()&&self.artboard_work.is_none()&&self.frame.is_none()}')
old='''   if state.json_stage.is_none(){
    let artboard=state.producer.as_ref().and_then(|producer|producer.document()).and_then(|document|document.artboard.as_ref()).filter(|a|a.width>0.0&&a.height>0.0).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.viewer.artboard-required"))?;
    let grant=cx.retained_grant();let bytes=std::mem::size_of::<Option<CandidateJson>>()+std::mem::size_of::<Option<SceneFrame>>();
    if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
    state.frame=Some(SceneFrame::new(artboard.width,artboard.height));state.json_stage=Some(CandidateJson::new(self.identity,self.job,plan));
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
   }'''
new='''   if state.frame.is_none(){
    let document=state.producer.as_ref().and_then(|producer|producer.document()).ok_or_else(||ValueError::invariant("drawing.viewer.snapshot-missing"))?;
    let dimensions=if let Some(a)=document.artboard.as_ref().filter(|a|a.width>0.0&&a.height>0.0){Some([a.width,a.height])}else{
     if state.artboard_work.is_none(){let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<ArtboardWork>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.artboard_work=Some(ArtboardWork::new());cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
     let work=state.artboard_work.as_mut().unwrap();if !work.done(){let g=cx.retained_grant();let bytes=std::mem::size_of::<ArtboardWork>();if cx.should_yield()||cx.fuel_remaining()<64||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}let progress=work.step(document,g);cx.consume_retained(progress)?;cx.consume_fuel(64);return Ok(false)}
     Some(work.dimensions().ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"drawing.viewer.artboard-depth"))?)
    };
    let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<SceneFrame>>()+std::mem::size_of::<Option<ArtboardWork>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}let [w,h]=dimensions.unwrap();state.frame=Some(SceneFrame::new(w,h));state.artboard_work=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
   }
   if state.json_stage.is_none(){let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<CandidateJson>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.json_stage=Some(CandidateJson::new(self.identity,self.job,plan));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}'''
replace(old,new)


replace('use artboard_work::ArtboardWork;', '#[path="📦owned-lane/🦀️.rs"]\nmod owned_lane;\nuse owned_lane::{OwnedLane,LaneSegment,LaneView};\nuse artboard_work::ArtboardWork;')
replace(' artboard_work:Option<ArtboardWork>,json_stage:', ' lane_spare:Option<Vec<LaneSegment>>,lane_spare_retire:Option<ControlledRetirement<Vec<LaneSegment>>>,lane:Option<OwnedLane>,lane_retire:Option<ControlledRetirement<OwnedLane>>,\n artboard_work:Option<ArtboardWork>,json_stage:')
replace('retire_assets:false,artboard_work:None,', 'retire_assets:false,lane_spare:None,lane_spare_retire:None,lane:None,lane_retire:None,artboard_work:None,')
replace('||self.retire_json&&(self.artboard_work.is_some()||self.frame.is_some())}', '||self.retire_json&&(self.artboard_work.is_some()||self.frame.is_some()||self.lane.is_some()||self.lane_spare.is_some())||self.lane_retire.is_some()||self.lane_spare_retire.is_some()}')
replace('  if self.retire_json&&self.json_stage.is_none()&&(self.artboard_work.is_some()||self.frame.is_some()){\n', '''  if let Some(child)=&mut self.lane_retire{if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}plugin_pay_unit(effect)?;self.lane_retire=None;
  }else if self.retire_json&&self.lane.is_some(){plugin_pay_unit(effect)?;self.lane_retire=Some(ControlledRetirement::retain(self.lane.take().unwrap()));
  }else if let Some(child)=&mut self.lane_spare_retire{if !child.terminal_is_empty(){return plugin_settle_poll(child.step(body,effect))}plugin_pay_unit(effect)?;self.lane_spare_retire=None;
  }else if self.retire_json&&self.lane_spare.is_some(){plugin_pay_unit(effect)?;self.lane_spare_retire=Some(ControlledRetirement::retain(self.lane_spare.take().unwrap()));
  }else if self.retire_json&&self.json_stage.is_none()&&(self.artboard_work.is_some()||self.frame.is_some()){\n''')
replace('  if self.retire_json&&self.json_stage.is_none()&&(self.artboard_work.is_some()||self.frame.is_some()){return Ok([0,0,0,1])}', '''  child!(&self.lane_retire);if self.retire_json&&self.lane.is_some(){return Ok([0,0,0,1])}
  child!(&self.lane_spare_retire);if self.retire_json&&self.lane_spare.is_some(){return Ok([0,0,0,1])}
  if self.retire_json&&self.json_stage.is_none()&&(self.artboard_work.is_some()||self.frame.is_some()){return Ok([0,0,0,1])}''')
replace('&&self.artboard_work.is_none()&&self.frame.is_none()}', '&&self.artboard_work.is_none()&&self.frame.is_none()&&self.lane_spare.is_none()&&self.lane_spare_retire.is_none()&&self.lane.is_none()&&self.lane_retire.is_none()}')
replace('state.raster.is_some()||state.json.is_none()', 'state.raster.is_some()||state.lane.as_ref().is_none_or(|lane|!lane.ready())')
replace("pub json:Option<&'a str>,pub source:","pub lane:Option<LaneView<'a>>,pub source:")
replace('json:state.json.as_deref(),source:state.identity','lane:state.lane.as_ref().and_then(|lane|lane.view(state.identity,state.job_id)),source:state.identity')
replace('   if state.json.is_some(){return Ok(true)}', '''   if let Some(lane)=state.lane.as_mut(){if lane.ready(){return Ok(true)}let fuel=cx.fuel_remaining();if fuel==0||cx.should_yield(){return Ok(false)}let units=usize::try_from(fuel.min(1024)).unwrap_or(1024);let turn=lane.step(self.identity,self.job,units,cx.retained_grant());semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(false)}
   if state.json.is_some(){
    if state.lane_spare.is_none(){let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<Vec<LaneSegment>>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.lane_spare=Some(Vec::new());cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
    let spare=state.lane_spare.as_mut().unwrap();let count=state.json.as_ref().unwrap().len().div_ceil(semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES-3);
    if spare.capacity()<count{let g=cx.retained_grant();let capacity=count.checked_mul(std::mem::size_of::<LaneSegment>()).ok_or_else(||ValueError::invariant("drawing.viewer.lane-capacity"))?;if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_capacity_bytes<capacity{return Ok(false)}let result=spare.try_reserve_exact(count);let p=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:spare.capacity()*std::mem::size_of::<LaneSegment>(),..Default::default()};cx.consume_retained(p)?;cx.consume_fuel(1);if result.is_err(){return Err(ValueError::invariant("drawing.viewer.lane-allocation").into())}return Ok(false)}
    let g=cx.retained_grant();let extra=std::mem::size_of::<Option<OwnedLane>>()+std::mem::size_of::<Option<String>>()+std::mem::size_of::<Option<Vec<LaneSegment>>>();if cx.should_yield()||cx.fuel_remaining()<2||g.maximum_items<2||g.maximum_depth==0||g.maximum_copy_bytes<extra{return Ok(false)}let child=RetainedCloneGrant{maximum_items:g.maximum_items-1,maximum_copy_bytes:g.maximum_copy_bytes-extra,..g};
    let json=state.json.take().unwrap();let spare=state.lane_spare.take().unwrap();match OwnedLane::admit(self.identity,self.job,json,spare,child){Ok((lane,mut p))=>{state.lane=Some(lane);p.copied_items+=1;p.copied_bytes+=extra;cx.consume_retained(p)?;cx.consume_fuel(2);return Ok(false)},Err((json,spare))=>{state.json=Some(json);state.lane_spare=Some(spare);return Ok(false)}}
   }''')
replace('state.json=Some(json);p.copied_items+=1;p.copied_bytes+=extra;cx.consume_retained(p)?;cx.consume_fuel(1);Ok(true)', 'state.json=Some(json);p.copied_items+=1;p.copied_bytes+=extra;cx.consume_retained(p)?;cx.consume_fuel(1);Ok(false)')


replace('use artboard_work::ArtboardWork;', '#[path="🖼framing-work/🦀️.rs"]\nmod framing_work;\nuse framing_work::FramingWork;\nuse artboard_work::ArtboardWork;')
replace(' artboard_work:Option<ArtboardWork>,json_stage:', ' framing_work:Option<FramingWork>,framing:Option<[f64;4]>,artboard_work:Option<ArtboardWork>,json_stage:')
replace('lane:None,lane_retire:None,artboard_work:', 'lane:None,lane_retire:None,framing_work:None,framing:None,artboard_work:')
assert s.count('self.artboard_work.is_some()||self.frame.is_some()')==3
s=s.replace('self.artboard_work.is_some()||self.frame.is_some()', 'self.artboard_work.is_some()||self.frame.is_some()||self.framing_work.is_some()||self.framing.is_some()')
replace('self.artboard_work=None;self.frame=None;', 'self.artboard_work=None;self.frame=None;self.framing_work=None;self.framing=None;')
replace('self.json_stage=None;self.frame=None;', 'self.json_stage=None;self.frame=None;self.framing_work=None;self.framing=None;')
replace('&&self.artboard_work.is_none()&&self.frame.is_none()', '&&self.artboard_work.is_none()&&self.frame.is_none()&&self.framing_work.is_none()&&self.framing.is_none()')
replace("pub lane:Option<LaneView<'a>>,pub source:","pub lane:Option<LaneView<'a>>,pub bounds:Option<[f64;4]>,pub source:")
replace('lane:state.lane.as_ref().and_then(|lane|lane.view(state.identity,state.job_id)),source:', 'lane:state.lane.as_ref().and_then(|lane|lane.view(state.identity,state.job_id)),bounds:state.framing,source:')
replace('   if state.assets.is_none(){return Ok(false)}', '''   if state.assets.is_none(){return Ok(false)}
   if state.framing.is_none(){
    if state.framing_work.is_none(){let document=state.producer.as_ref().and_then(|producer|producer.document()).ok_or_else(||ValueError::invariant("drawing.viewer.snapshot-missing"))?;let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<FramingWork>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.framing_work=Some(FramingWork::new(document));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
    let work=state.framing_work.as_mut().unwrap();if !work.done(){let g=cx.retained_grant();let bytes=std::mem::size_of::<FramingWork>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}let p=work.step(scene,g);cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
    let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<FramingWork>>()+std::mem::size_of::<Option<[f64;4]>>();if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}state.framing=work.result();state.framing_work=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
   }''')


replace('plugin_pay_unit(effect)?;self.artboard_work=None;self.frame=None;self.framing_work=None;self.framing=None;', 'plugin_pay_unit(effect)?;if self.artboard_work.is_some(){self.artboard_work=None}else if self.frame.is_some(){self.frame=None}else if self.framing_work.is_some(){self.framing_work=None}else{self.framing=None}')
replace('plugin_pay_unit(effect)?;self.json_stage=None;self.frame=None;self.framing_work=None;self.framing=None;', 'plugin_pay_unit(effect)?;self.json_stage=None;')


replace('fn transfer(&mut self,adopt:bool){if !adopt{if let Some(stage)', 'fn transfer(&mut self,adopt:bool){if !adopt{self.cancelled=true;if let Some(stage)')

patch=''.join(unified_diff(original.splitlines(keepends=True),s.splitlines(keepends=True),fromfile='a/'+str(root),tofile='b/'+str(root)))
for name,source in [('🖼️candidate-raster','viewer-candidate-raster.rs'),('🖼️candidate-assets','viewer-candidate-assets-json.rs'),('🧮candidate-json','viewer-candidate-json.rs'),('🗺scene-bindings','viewer-scene-bindings-json.rs'),('📃scene-json-source','viewer-scene-json-source-owned.rs'),('✍scene-json-turn','viewer-scene-json-turn.rs'),('📐artboard-work','viewer-artboard-work.rs'),('📦owned-lane','viewer-owned-lane.rs'),('🖼framing-work','viewer-framing-work.rs')]:
 path=root.parent/name/'🦀️.rs'
 content=(ticket/source).read_text()
 patch+=''.join(unified_diff([],content.splitlines(keepends=True),fromfile='/dev/null',tofile='b/'+str(path)))
(ticket/'viewer-registry-json.partial.patch').write_text(patch)
output=ticket/'🗑️generated'/'viewer-registry-root.rs'
output.parent.mkdir(exist_ok=True)
output.write_text(s)

cargo=root.parent/'📦️packages'/'🦀️rust'/'Cargo.toml'
cargo_original=cargo.read_text()
cargo_changed=cargo_original.replace('semio-framework-job = { workspace = true }\n','semio-framework-job = { workspace = true }\nsemio-framework-pack-json = { workspace = true }\nsemio-framework-2d = { workspace = true }\nsemio-ui-contract = { workspace = true }\nsemio-s-artifact-draw-drawing-geometry = { workspace = true }\n',1)
assert cargo_changed!=cargo_original
with (ticket/'viewer-registry-json.partial.patch').open('a') as out:out.write(''.join(unified_diff(cargo_original.splitlines(keepends=True),cargo_changed.splitlines(keepends=True),fromfile='a/'+str(cargo),tofile='b/'+str(cargo))))

lock = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock")
lock_original = lock.read_text()
start = lock_original.index("[[package]]\nname = \"semio-s-artifact-draw-drawing-scene-mounted\"\n")
end = lock_original.find("\n[[package]]", start + 1)
assert end > start
entry = lock_original[start:end]
for dependency in ("semio-framework-2d", "semio-framework-pack-json", "semio-ui-contract", "semio-s-artifact-draw-drawing-geometry"):
 assert f' "{dependency}",\n' not in entry
lines = entry.splitlines(keepends=True)
first = next(i for i, line in enumerate(lines) if line.startswith("dependencies = [")) + 1
last = next(i for i in range(first, len(lines)) if lines[i].strip() == "]")
lines[first:last] = sorted(lines[first:last] + [f' "{dependency}",\n' for dependency in ("semio-framework-2d", "semio-framework-pack-json", "semio-ui-contract", "semio-s-artifact-draw-drawing-geometry")])
lock_changed = lock_original[:start] + "".join(lines) + lock_original[end:]
with (ticket / "viewer-registry-json.partial.patch").open("a") as out: out.write("".join(unified_diff(lock_original.splitlines(keepends=True), lock_changed.splitlines(keepends=True), fromfile="a/"+str(lock), tofile="b/"+str(lock))))

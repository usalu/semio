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
replace('const KIND:&str=', '#[path="🖼️candidate-raster/🦀️.rs"]\nmod candidate_raster;\n#[path="🖼️candidate-assets/🦀️.rs"]\nmod candidate_assets;\nuse candidate_assets::CandidateAssets;\nuse semio_s_artifact_draw_drawing_scene::asset::PreparedRasterUri;\nconst KIND:&str=')
replace(' visual:Option<PreparedScene>,discard:', ' raster:Option<CandidateAssets>,assets:Option<Vec<PreparedRasterUri>>,assets_retire:Option<ControlledRetirement<Vec<PreparedRasterUri>>>,retire_assets:bool,\n visual:Option<PreparedScene>,discard:')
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
pub struct MountedSceneRasters<'a>{pub scene:&'a PreparedScene,pub sources:&'a [PreparedRasterUri],pub source:SceneIdentity,pub build:u64}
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
     let grant=cx.retained_grant();let extra=std::mem::size_of::<Option<Vec<PreparedRasterUri>>>();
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
patch=''.join(unified_diff(original.splitlines(keepends=True),s.splitlines(keepends=True),fromfile='a/'+str(root),tofile='b/'+str(root)))
for name,source in [('🖼️candidate-raster','viewer-candidate-raster.rs'),('🖼️candidate-assets','viewer-candidate-assets.rs')]:
 path=root.parent/name/'🦀️.rs'
 content=(ticket/source).read_text()
 patch+=''.join(unified_diff([],content.splitlines(keepends=True),fromfile='/dev/null',tofile='b/'+str(path)))
(ticket/'viewer-registry-assets.partial.patch').write_text(patch)
output=ticket/'🗑️generated'/'viewer-registry-root.rs'
output.parent.mkdir(exist_ok=True)
output.write_text(s)

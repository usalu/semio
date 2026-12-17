'''🔗 Stage the sequential Viewer paired-lane parent without changing live files.'''
from pathlib import Path
import hashlib,json,zipfile
p=Path(__file__).parent;g=p/'🗑️generated';base=g/'draw-raster-graph-reservation-dec12.zip';assert hashlib.sha256(base.read_bytes()).hexdigest()=='323a30700481bc1549206bb67d600a15f8c6b90e3d5399bec63de0356d265509'
with zipfile.ZipFile(base) as z:files={n:z.read(n) for n in z.namelist()}
name=next(n for n in files if n.endswith('/🧵️mounted/🦀️.rs'));path=Path(name.removeprefix('tree/'));live=Path.cwd()/path
raw=live.read_bytes();assert hashlib.sha256(raw).hexdigest()=='d4509e0cc149e698f96fced9ead90b83b9ca7b7ae8fd902d3aea7a5521a65ede';assert raw==files[name]
owned=live.parent/'📦owned-lane/🦀️.rs';assert hashlib.sha256(owned.read_bytes()).hexdigest()=='73236f2798640743b8ee603062ab443731d0122fe5bfb4ac1712e8f53ba547cc'
gate=(p/'viewer-paired-lane-gate-dec12.rs').read_bytes();assert hashlib.sha256(gate).hexdigest()=='902db3e2398a5a8ea2c57adce26418ff98193f8532b24e63ea1cba06a82a7045'
s=raw.decode()
def once(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a));s=s.replace(a,b,1)
once('mod owned_lane;','mod owned_lane;\n#[path = "viewer-paired-lane-gate.rs"]\nmod viewer_lane_pair;')
once('lane:Option<OwnedLane>,lane_retire:Option<ControlledRetirement<OwnedLane>>,','lane:Option<OwnedLane>,viewer_layers:Option<OwnedLane>,lane_retire:Option<ControlledRetirement<OwnedLane>>,')
once('artboard_work:Option<ArtboardWork>,json_stage:Option<CandidateJson>,frame:', 'artboard_work:Option<ArtboardWork>,json_stage:Option<CandidateJson>,viewer_layers_stage:Option<CandidateJson>,frame:')
once('lane:None,lane_retire:None,','lane:None,viewer_layers:None,lane_retire:None,')
once('artboard_work:None,json_stage:None,frame:','artboard_work:None,json_stage:None,viewer_layers_stage:None,frame:')
once('if let Some(stage)=self.json_stage.as_mut(){stage.cancel()}self.retire_json=true;', 'if let Some(stage)=self.json_stage.as_mut(){stage.cancel()}if let Some(stage)=self.viewer_layers_stage.as_mut(){stage.cancel()}self.retire_json=true;')
once('self.retire_json&&(self.json_stage.is_some()||self.json.is_some())','self.retire_json&&(self.json_stage.is_some()||self.viewer_layers_stage.is_some()||self.json.is_some())')
once('||self.lane.is_some()||self.lane_spare.is_some())||self.lane_retire.is_some()', '||self.lane.is_some()||self.viewer_layers.is_some()||self.lane_spare.is_some())||self.lane_retire.is_some()')
once('}else if let Some(child)=&mut self.lane_spare_retire', '}else if self.retire_json&&self.viewer_layers.is_some(){plugin_pay_unit(effect)?;self.lane_retire=Some(ControlledRetirement::retain(self.viewer_layers.take().unwrap()));\n   }else if let Some(child)=&mut self.lane_spare_retire')
once('}else if let Some(child)=&mut self.json_retire{', '''}else if self.retire_json&&self.viewer_layers_stage.is_some(){
   let child=self.viewer_layers_stage.as_mut().unwrap();
   if !child.terminal_is_empty(){return child.close_step(body,effect)}
   plugin_pay_unit(effect)?;self.viewer_layers_stage=None;
  }else if let Some(child)=&mut self.json_retire{''')
once('child!(&self.lane_retire);if self.retire_json&&self.lane.is_some(){return Ok([0,0,0,1])}', 'child!(&self.lane_retire);if self.retire_json&&(self.lane.is_some()||self.viewer_layers.is_some()){return Ok([0,0,0,1])}')
once('  child!(&self.json_retire);', '''   if self.retire_json{if let Some(child)=&self.viewer_layers_stage{if child.terminal_is_empty(){return Ok([0,0,0,1])}let d=child.close_demand(body)?;return Ok([d.copy_bytes,d.capacity_bytes,d.release_bytes,d.depth]);}}
   child!(&self.json_retire);''')
once('self.json_stage.is_none()&&self.json.is_none()', 'self.json_stage.is_none()&&self.viewer_layers_stage.is_none()&&self.json.is_none()')
once('self.lane.is_none()&&self.lane_retire.is_none()', 'self.lane.is_none()&&self.viewer_layers.is_none()&&self.lane_retire.is_none()')
once('state.lane.as_ref().is_none_or(|lane|!lane.ready())){return JobStep::Running(None)}', 'state.lane.as_ref().is_none_or(|lane|!lane.ready())||state.projection==SceneProjection::ViewerLayers&&state.viewer_layers.as_ref().zip(state.lane.as_ref()).and_then(|(layers,sources)|viewer_lane_pair::viewer_lane_pair(state.identity,state.job_id,layers,sources)).is_none()){return JobStep::Running(None)}')
once('if let Some(lane)=state.lane.as_mut(){if lane.ready(){return Ok(true)}let fuel=', '''if let Some(lane)=state.lane.as_mut(){if lane.ready(){
    if viewer&&state.viewer_layers.is_none(){
     let g=cx.retained_grant();let bytes=2*std::mem::size_of::<Option<OwnedLane>>()+2*std::mem::size_of::<Option<CandidateJson>>();
     if cx.should_yield()||cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}
     if state.viewer_layers_stage.is_some(){return Err(ValueError::invariant("drawing.viewer.layers-stage-occupied").into())}
     let mut stage=state.json_stage.take().ok_or_else(||ValueError::invariant("drawing.viewer.layers-stage-missing"))?;stage.cancel();state.viewer_layers_stage=Some(stage);state.viewer_layers=state.lane.take();
     cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
    }
    return Ok(true)
   }let fuel=''' )
once('CandidateJson::new(self.identity,self.job,plan,!viewer)', 'CandidateJson::new(self.identity,self.job,plan,!viewer||state.viewer_layers.is_some())')
once(' let lane=state.lane.as_ref()?.view(state.identity,state.job_id)?;\n Some(build(lane,state.framing?))', ' let lane=state.viewer_layers.as_ref()?.view(state.identity,state.job_id)?;\n Some(build(lane,state.framing?))')
marker='/// 🎯️ Borrow geometry only while every captured source lane matches the mounted live revision.'
new='''/// 🔐 Borrows the paired Viewer lanes and framing from the same published owner.
pub fn with_viewer_lanes<R>(render:AppRenderOperationContext,build:impl FnOnce(LaneView<'_>,LaneView<'_>,[f64;4])->R)->Option<R>{
 let captured=identity(render);
 let shell=MOUNTED.with(|registry|{let registry=registry.borrow();let entry=registry.instances[captured.instance as usize%INSTANCES]?;if !entry.identity.matches(captured){return None}Some(registry.shells[entry.visual?].clone())})?;
 let owner=shell.try_borrow().ok()?;let state=owner.as_ref()?;
 if state.identity.instance!=captured.instance||state.projection!=SceneProjection::ViewerLayers||state.visual.is_none(){return None}
 let pair=viewer_lane_pair::viewer_lane_pair(state.identity,state.job_id,state.viewer_layers.as_ref()?,state.lane.as_ref()?)?;
 Some(build(pair.layers,pair.raster_sources,state.framing?))
}

'''+marker
once(marker,new)
files[name]=s.encode();files['tree/'+str(path.parent/'viewer-paired-lane-gate.rs')]=gate
meta=json.loads(files['stage.json']);meta['id']='draw-viewer-paired-lane-parent-dec12';meta['title']='Stage Viewer Paired Lane Owner';meta['bases'][str(path)]=hashlib.sha256(raw).hexdigest();meta['bases'][str(path.parent/'viewer-paired-lane-gate.rs')]=None;files['stage.json']=json.dumps(meta,ensure_ascii=False).encode()
out=g/'draw-viewer-paired-lane-parent-dec12.zip'
with zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED) as z:
 for n,b in files.items():z.writestr(n,b)
print(json.dumps({'archive':str(out),'sha256':hashlib.sha256(out.read_bytes()).hexdigest(),'root':hashlib.sha256(s.encode()).hexdigest()},ensure_ascii=False))

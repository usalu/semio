from pathlib import Path
import difflib,re,sys

ticket=Path(sys.argv[1])
root=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any")
base=root/"🧬️schema/🎬️scene/🧵️mounted"
patch=[]
def apply_hunks(source,hunks):
 for h in hunks:
  old="".join(l[1:] for l in h if l.startswith((" ","-")))
  new="".join(l[1:] for l in h if l.startswith((" ","+")))
  if old.count("\n")==0 or source.count(old)!=1:
   raise ValueError((old[:450],source.count(old)))
  source=source.replace(old,new,1)
 return source
def overlay(path,filename):
 patch=(ticket/filename).read_text().splitlines(keepends=True)
 candidate=None; hunks=[]; current=None
 for line in patch:
  if line.startswith("*** Update File: "):
   active=line.removeprefix("*** Update File: ").strip()==str(path)
   if candidate is True and not active:break
   candidate=active; current=None
  elif line.startswith(("*** Add File: ","*** End Patch")):
   if candidate is True:break
  elif line.startswith("--- a/"):
   active=line.removeprefix("--- a/").strip()==str(path)
   if candidate is True and not active:break
   candidate=active; current=None
  elif candidate and line.startswith("@@"):
   current=[];hunks.append(current)
  elif candidate and current is not None and line.startswith((" ","-","+")):
   current.append(line)
 if not hunks: return path.read_text()
 return apply_hunks(path.read_text(),hunks)
def stage(p,old,edits):
 new=old
 for before, after in edits:
  assert new.count(before)==1,(str(p),before[:170],new.count(before))
  new=new.replace(before,after,1)
 if p==base/"🦀️.rs":
  new=new.replace(".transfer(false)",".transfer(SceneTransfer::Discard)")
  start=new.rfind("\n",0,new.index("if viewer&&state.frame.is_none(){"))+1
  end=new.rfind("\n",start,new.index("if state.json_stage.is_none(){",start))+1
  frame_step=new[start:end].split("\n",1)[1]
  assert frame_step.rstrip().endswith("}")
  frame_step=frame_step.rstrip()[:-1].replace("state.","self.").replace("Ok(false)","Ok(())")
  frame_step=frame_step.replace("let dimensions=if let Some(a)=document.artboard.as_ref().filter(|a|a.width>0.0&&a.height>0.0){Some([a.width,a.height])}else{", "let authored=document.artboard.as_ref().filter(|a|a.width>0.0&&a.height>0.0).map(|a|[a.width,a.height]);let dimensions=if authored.is_some(){authored}else{")
  frame_step=frame_step.replace("self.frame=Some(SceneFrame::new(w,h));", "self.frame=Some(SceneFrame::new(w,h).with_authored(authored));")
  new=new[:start]+new[end:]
  start=new.index("/// 🖼️ An exact displayed scene and the raster sources")
  end=new.index("/// 🎯️ Borrow geometry only",start)
  new=new[:start]+'''/// 🔐️ Borrows the authenticated displayed Viewer lane and the bounds of that same visual.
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

'''+new[end:]
  marker=" fn transfer(&mut self,outcome:SceneTransfer)"
  assert new.count(marker)==1
  new=new.replace(marker," fn prepare_frame(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{\n"+frame_step+" }\n"+marker,1)
  frontier="if state.projection==SceneProjection::Geometry||state.delta.is_some()||state.cancelled"
  assert new.count(frontier)==1
  new=new.replace(frontier,"if state.projection==SceneProjection::Geometry||state.cancelled",1)
  marker="  let Some(cache)=state.cache.as_ref()else{return Ok(true)};"
  assert new.count(marker)==1
  insert='''  if state.frame.is_none()&&(!viewer||state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())){
   let result=state.prepare_frame(cx);
   if result.is_err(){state.transfer(SceneTransfer::Discard);fail_current(self.identity,self.slot);}
   return result.map(|_|false)
  }
  if state.delta.is_some(){return Ok(true)}
'''
  new=new.replace(marker,insert+marker,1)
 assert len(str(p).encode("utf-16-le"))//2<256 and new!=old
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))

candidate=base/"🧮candidate-json/🦀️.rs"
source=overlay(candidate,"paged-json-integration.patch")
stage(candidate,source,[
 ('use semio_framework_pack_json::JsonBorrowedPagesCursor;', 'use semio_framework_pack_json::{JsonBorrowedPagesCursor, JsonBorrowedTextPairs, JsonTextPairSource};'),
 ('fn invalid()->ValueError', '''struct RasterSources<'a>{plan:&'a DocumentScenePlan,images:&'a [RasterText]}
impl JsonTextPairSource for RasterSources<'_>{
 fn pair_count(&self)->usize{self.plan.assets.len()}
 fn pair_at(&self,index:usize)->Option<(&str,&dyn semio_framework_value::paged::Utf8Text)>{
  let image=self.images.get(index).filter(|image|image.index==index)?;
  Some((self.plan.assets.get(index)?.id.as_str(),image))
 }
}
fn invalid()->ValueError'''),
 ('build:u64,plan:usize,spare:', 'build:u64,plan:usize,asset_sources:bool,spare:'),
 ('pub fn new(source:SceneIdentity,build:u64,plan:&DocumentScenePlan)->Self{Self{source,build,plan:std::ptr::from_ref(plan) as usize,spare:Some(Vec::new()),', 'pub fn new(source:SceneIdentity,build:u64,plan:&DocumentScenePlan,asset_sources:bool)->Self{Self{source,build,plan:std::ptr::from_ref(plan) as usize,asset_sources,spare:(!asset_sources).then(Vec::new),'),
 ('images:&[RasterText],frame:&SceneFrame,cx:', 'images:&[RasterText],frame:Option<&SceneFrame>,cx:'),
 ('  if self.rows.is_none(){let binder=', '  if !self.asset_sources&&self.rows.is_none(){let binder='),
 ('  let rows=self.rows.as_deref().ok_or_else(invalid)?;let input=SceneJsonSource{plan,rows,images,frame};advance_scene_json(&input,self.cursor.as_mut().ok_or_else(invalid)?,self.output.as_mut().ok_or_else(invalid)?,cx)?;Ok(self.ready())', '''  let writer=self.cursor.as_mut().ok_or_else(invalid)?;
  if self.asset_sources{
   let source=RasterSources{plan,images};
   advance_scene_json(&JsonBorrowedTextPairs::new(&source),writer,self.output.as_mut().ok_or_else(invalid)?,cx)?;
  }else{
   let rows=self.rows.as_deref().ok_or_else(invalid)?;
   let input=SceneJsonSource{plan,rows,images,frame:frame.ok_or_else(invalid)?};
   advance_scene_json(&input,writer,self.output.as_mut().ok_or_else(invalid)?,cx)?;
  }
  Ok(self.ready())'''),
])

lane=base/"📦owned-lane/🦀️.rs"
source=overlay(lane,"viewer-paged-owned-lane.guarded.patch")
stage(lane,source,[
 (' pub fn ready(&self)->bool', ''' pub fn rebind(&mut self,prior:SceneIdentity,prior_build:u64,source:SceneIdentity,build:u64)->bool{
  if !self.ready()||!self.valid(prior,prior_build)||prior.instance!=source.instance||build==0{return false}
  self.source=source;
  self.build=build;
  true
 }
 pub fn ready(&self)->bool'''),
])

frame=base/"📃scene-json-source/🦀️.rs"
source=overlay(frame,"paged-json-integration.patch")
stage(frame,source,[
 ('pub struct SceneFrame{segments:', 'pub struct SceneFrame{pub(crate) dimensions:[f64;2],pub(crate) authored:Option<[f64;2]>,segments:'),
 ('Self{segments:[P::Move{to:[0.0,0.0]}', 'Self{dimensions:[w,h],authored:None,segments:[P::Move{to:[0.0,0.0]}'),
 ('impl SceneFrame{', 'impl SceneFrame{\n pub fn with_authored(mut self,authored:Option<[f64;2]>)->Self{self.authored=authored;self}'),
])

owner=base/"🦀️.rs" 
source=overlay(owner,"viewer-paged-owned-lane.guarded.patch")
stage(owner,source,[
 ('use owned_lane::{OwnedLane,LaneSegment,LaneView,SceneLaneBytes};', 'use owned_lane::{OwnedLane,LaneSegment,SceneLaneBytes};\npub use owned_lane::LaneView;'),
 ('struct State{\n identity:SceneIdentity,job_id:u64,viewer:bool,', '''#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum SceneProjection{Geometry,EditorSources,ViewerLayers}
#[derive(Clone,Copy,PartialEq,Eq)]
enum SceneTransfer{Publish,Patch,Discard}
/// 🖼️ Artboard dimensions from the same complete geometry and asset revision.
#[derive(Clone,Copy)]
pub struct MountedEditorArtboard{pub dimensions:[f64;2],pub authored:Option<[f64;2]>}
struct State{
 identity:SceneIdentity,job_id:u64,projection:SceneProjection,'''),
 ("fn new(identity:SceneIdentity,job_id:u64,viewer:bool,read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>)->Self{Self{identity,job_id,viewer,", "fn new(identity:SceneIdentity,job_id:u64,projection:SceneProjection,read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>)->Self{Self{identity,job_id,projection,"),
 ('fn transfer(&mut self,adopt:bool){if !adopt{', 'fn transfer(&mut self,outcome:SceneTransfer){let adopt=outcome==SceneTransfer::Publish;if outcome==SceneTransfer::Discard{'),
 ('fn decide(identity:SceneIdentity,slot:usize,keys:&SceneKeys)->Option<Option<SceneDelta>>', 'fn decide(identity:SceneIdentity,slot:usize,projection:SceneProjection,keys:&SceneKeys)->Option<Option<SceneDelta>>'),
 ('previous.visual.as_ref().is_some_and(|scene|scene.flatness.to_bits()==CANVAS_FLATNESS.to_bits())', 'previous.projection==projection&&previous.visual.as_ref().is_some_and(|scene|scene.flatness.to_bits()==CANVAS_FLATNESS.to_bits())'),
 ('decide(self.identity,self.slot,keys)', 'decide(self.identity,self.slot,state.projection,keys)'),
 ('pending_viewer:bool','pending_projection:SceneProjection'),
 ('     let delta=if state.viewer{None}', '     let delta=if state.projection==SceneProjection::ViewerLayers{None}'),
 ('if state.delta.is_none()&&!state.viewer{visual_shell', 'if state.delta.is_none()&&state.projection!=SceneProjection::ViewerLayers{visual_shell'),
 ('if state.viewer&&state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())&&(state.assets.is_none()||state.raster.is_some()||state.lane.as_ref().is_none_or(|lane|!lane.ready())){return JobStep::Running(None)}',
 '''      if state.projection!=SceneProjection::Geometry&&state.delta.is_none()&&state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())&&(state.assets.is_none()||state.raster.is_some()||state.lane.as_ref().is_none_or(|lane|!lane.ready())){return JobStep::Running(None)}'''),
 ('match patch(self.identity,self.slot,state)','match patch(self.identity,self.slot,state,cx)'),
 ('state.transfer(authority&&state.delta.is_none());if !authority', '''state.transfer(if !authority{SceneTransfer::Discard}else if state.delta.is_some(){SceneTransfer::Patch}else{SceneTransfer::Publish});
     if authority{state.retire_assets=true;}
     if !authority'''),
 ('  if !state.viewer||state.cancelled||state.job_id!=self.job||!state.identity.matches(self.identity){return Ok(true)}', '''  if state.projection==SceneProjection::Geometry||state.delta.is_some()||state.cancelled||state.job_id!=self.job||!state.identity.matches(self.identity){return Ok(true)}
  let viewer=state.projection==SceneProjection::ViewerLayers;'''),
 ('if state.framing.is_none(){','    if viewer&&state.framing.is_none(){'),
 ('if state.frame.is_none(){','    if viewer&&state.frame.is_none(){'),
 ('CandidateJson::new(self.identity,self.job,plan)', 'CandidateJson::new(self.identity,self.job,plan,!viewer)'),
 ('state.frame.as_ref().ok_or_else(||ValueError::invariant("drawing.viewer.frame-missing"))?', 'state.frame.as_ref()'),
 ('fn prepare_source(id:SceneIdentity,document:&DrawingSnapshot,viewer:bool)->bool', 'fn prepare_source(id:SceneIdentity,document:&DrawingSnapshot,projection:SceneProjection)->bool'),
 ('i.pending_viewer|=viewer;', 'i.pending_projection=i.pending_projection.max(projection);'),
 ('pending_viewer:false', 'pending_projection:SceneProjection::Geometry'),
 ('i.pending_viewer=viewer', 'i.pending_projection=projection'),
 ('i.pending_viewer,read', 'i.pending_projection,read'),
 ('prepare_source(identity(render),document,false)', 'prepare_source(identity(render),document,if document.assets.is_empty(){SceneProjection::Geometry}else{SceneProjection::EditorSources})'),
 ('prepare_source(identity(render),document,true)', 'prepare_source(identity(render),document,SceneProjection::ViewerLayers)'),
 ('prepare_source(source,document,false)', 'prepare_source(source,document,SceneProjection::Geometry)'),
 ('fn patch(identity:SceneIdentity,slot:usize,state:&mut State)->Option<bool>', "fn patch(identity:SceneIdentity,slot:usize,state:&mut State,cx:&mut StepContext<'_>)->Option<bool>"),
 ('let Some(scene)=previous.visual.as_mut()else{return Some(false)};\n let applied=', '''  let Some(scene)=previous.visual.as_mut()else{return Some(false)};
  if state.projection==SceneProjection::EditorSources{
   if previous.projection!=SceneProjection::EditorSources||previous.lane.as_ref().and_then(|lane|lane.view(previous.identity,previous.job_id)).is_none(){return Some(false)}
   let grant=cx.retained_grant();
   let bytes=std::mem::size_of::<Option<OwnedLane>>();
   if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||cx.fuel_remaining()==0{return None}
   if cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}).is_err(){return Some(false)}
   cx.consume_fuel(1);
  }
  let applied='''),
 ('state.visual=previous.visual.take();previous.keys=None;previous.alias=None;', '''  if state.projection==SceneProjection::EditorSources{
   let lane=previous.lane.as_mut().expect("verified complete asset lane");
   assert!(lane.rebind(previous.identity,previous.job_id,state.identity,state.job_id));
   state.lane=previous.lane.take();
  }
  state.visual=previous.visual.take();previous.keys=None;previous.alias=None;'''),
 ('build:impl FnOnce(Option<&PreparedScene>,u32,bool)->R', "build:impl FnOnce(Option<&PreparedScene>,u32,bool,Option<LaneView<'_>>,Option<MountedEditorArtboard>)->R"),
 ('build(Some(', 'build(Some(') if False else
 ('let Some(shell)=shell else{return build(None,0,false)};let Ok(owner)=shell.try_borrow()else{return build(None,0,false)};let Some(state)=owner.as_ref()else{return build(None,0,false)};build(state.visual.as_ref(),(state.job_id&COUNTER_MAX)as u32,render.is_some_and(|render|state.identity.matches(identity(render))))', '''let Some(shell)=shell else{return build(None,0,false,None,None)};let Ok(owner)=shell.try_borrow()else{return build(None,0,false,None,None)};let Some(state)=owner.as_ref()else{return build(None,0,false,None,None)};
 let lane=(state.projection==SceneProjection::EditorSources).then(||state.lane.as_ref().and_then(|lane|lane.view(state.identity,state.job_id))).flatten();
 let artboard=state.frame.as_ref().map(|frame|MountedEditorArtboard{dimensions:frame.dimensions,authored:frame.authored});
 build(state.visual.as_ref(),(state.job_id&COUNTER_MAX)as u32,render.is_some_and(|render|state.identity.matches(identity(render))),lane,artboard)'''),
])

(ticket/"editor-raster-source-projection.patch").write_text("".join(patch))
print("staged candidate, lane and mounted registry")

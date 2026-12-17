"""🧩 Stage a funded document-only Editor pair on the guarded point-editing cut."""
from pathlib import Path
import hashlib,json,zipfile
p=Path(__file__).parent;g=p/'🗑️generated';base=g/'draw-editor-point-selection-integrated-dec13.zip';digest=lambda b:hashlib.sha256(b).hexdigest()
assert digest(base.read_bytes())=='e6d7a122019411fc1ff3a01de0cf6ab1fcd1fcbe949f8058179e86119b323da5'
with zipfile.ZipFile(base) as z:data={n:z.read(n) for n in z.namelist()}
paths={key:next(n for n in data if n.endswith(key)) for key in ('🧵️mounted/🦀️.rs','🧮candidate-json/🦀️.rs','📃scene-json-source/🦀️.rs')}
expected={'🧵️mounted/🦀️.rs':'e345728c82621df7c7ba0ab26d6127bd56b309a64df09e0074ae353d87143d55','🧮candidate-json/🦀️.rs':'1324f322c698ddfea5e3dbf23e9b79b510e363146890712954c954877c59c836','📃scene-json-source/🦀️.rs':'08f13033e884bfd44caaf50fd33bc725d10f395ac38fe60b1408ae01798f821f'}
for k,n in paths.items():assert digest(data[n])==expected[k]
def replace(s,a,b):assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
root=data[paths['🧵️mounted/🦀️.rs']].decode();candidate=data[paths['🧮candidate-json/🦀️.rs']].decode();source=data[paths['📃scene-json-source/🦀️.rs']].decode()
root=replace(root,'let delta=if state.projection==SceneProjection::ViewerLayers||state.projection==SceneProjection::EditorSources&&state.producer.as_ref().and_then(|producer|producer.document()).is_none_or(|document|!document.assets.is_empty()){None}', 'let delta=if state.projection!=SceneProjection::Geometry{None}')
root=replace(root,'||state.projection==SceneProjection::ViewerLayers&&state.viewer_layers.as_ref().zip(state.lane.as_ref()).and_then(|(layers,sources)|viewer_lane_pair::viewer_lane_pair(state.identity,state.job_id,layers,sources)).is_none()', '||state.viewer_layers.as_ref().zip(state.lane.as_ref()).and_then(|(layers,sources)|viewer_lane_pair::viewer_lane_pair(state.identity,state.job_id,layers,sources)).is_none()')
root=replace(root,'let viewer=state.projection==SceneProjection::ViewerLayers;','let viewer=state.projection==SceneProjection::ViewerLayers;let paired=state.projection!=SceneProjection::Geometry;')
root=replace(root,'if viewer&&state.viewer_layers.is_none(){','if paired&&state.viewer_layers.is_none(){')
root=replace(root,'CandidateJson::new(self.identity,self.job,plan,!viewer||state.viewer_layers.is_some())','CandidateJson::new(self.identity,self.job,plan,!paired||state.viewer_layers.is_some(),viewer)')
marker='/// 🎯️ Borrow geometry only while every captured source lane matches the mounted live revision.'
addition="""/// 🧷 Same-generation Editor document and raster lanes held by one visual.
pub struct EditorLanePair<'a>{pub layers:LaneView<'a>,pub raster_sources:LaneView<'a>}
/// 🪟 Borrows the Editor visual, revision, coherent pair and artboard from one shell.
pub fn with_editor_visual<R>(render:Option<AppRenderOperationContext>,build:impl FnOnce(Option<&PreparedScene>,u32,bool,Option<EditorLanePair<'_>>,Option<MountedEditorArtboard>)->R)->R{
 let shell=render.and_then(|render|MOUNTED.with(|registry|{let registry=registry.borrow();let entry=registry.instances[render.app_instance_id as usize%INSTANCES]?;if entry.identity.instance!=render.app_instance_id{return None}Some(registry.shells[entry.visual?].clone())}));
 let Some(shell)=shell else{return build(None,0,false,None,None)};let Ok(owner)=shell.try_borrow()else{return build(None,0,false,None,None)};let Some(state)=owner.as_ref()else{return build(None,0,false,None,None)};
 let pair=if state.projection==SceneProjection::EditorSources&&state.visual.is_some(){state.viewer_layers.as_ref().zip(state.lane.as_ref()).and_then(|(layers,sources)|viewer_lane_pair::viewer_lane_pair(state.identity,state.job_id,layers,sources)).map(|pair|EditorLanePair{layers:pair.layers,raster_sources:pair.raster_sources})}else{None};
 let artboard=state.frame.as_ref().map(|frame|MountedEditorArtboard{dimensions:frame.dimensions,authored:frame.authored});
 build(state.visual.as_ref(),(state.job_id&COUNTER_MAX)as u32,render.is_some_and(|render|state.identity.matches(identity(render))),pair,artboard)
}

"""
root=replace(root,marker,addition+marker)
candidate=replace(candidate,'plan:usize,asset_sources:bool,input:', 'plan:usize,asset_sources:bool,include_frame:bool,input:')
candidate=replace(candidate,'plan:&DocumentScenePlan,asset_sources:bool)->Self{Self{source,build,plan:std::ptr::from_ref(plan) as usize,asset_sources,input:', 'plan:&DocumentScenePlan,asset_sources:bool,include_frame:bool)->Self{Self{source,build,plan:std::ptr::from_ref(plan) as usize,asset_sources,include_frame,input:')
candidate=replace(candidate,'let input=SceneJsonSource{plan,rows,frame:frame.ok_or_else(invalid)?};','let input=SceneJsonSource{plan,rows,frame:if self.include_frame{Some(frame.ok_or_else(invalid)?)}else{None}};')
source=replace(source,"pub frame:&'a SceneFrame}","pub frame:Option<&'a SceneFrame>}")
source=replace(source,'if path.is_empty(){return Ok(JsonWriteNode::Array(self.rows.len()+1))}\n  if path[0]==0{return frame_node(self.frame,&path[1..])}\n  let row=self.rows.get(path[0]-1).ok_or_else(bad)?;', 'let offset=usize::from(self.frame.is_some());\n  if path.is_empty(){return Ok(JsonWriteNode::Array(self.rows.len()+offset))}\n  if path[0]==0&&self.frame.is_some(){return frame_node(self.frame.ok_or_else(bad)?,&path[1..])}\n  let row=self.rows.get(path[0].checked_sub(offset).ok_or_else(bad)?).ok_or_else(bad)?;')
source=replace(source,'if path.first()==Some(&0){return frame_key(self.frame,&path[1..],index)}\n  let row=self.rows.get(path.first().copied().ok_or_else(bad)?.checked_sub(1).ok_or_else(bad)?).ok_or_else(bad)?;', 'let offset=usize::from(self.frame.is_some());\n  if path.first()==Some(&0)&&self.frame.is_some(){return frame_key(self.frame.ok_or_else(bad)?,&path[1..],index)}\n  let row=self.rows.get(path.first().copied().ok_or_else(bad)?.checked_sub(offset).ok_or_else(bad)?).ok_or_else(bad)?;')
for k,s in [('🧵️mounted/🦀️.rs',root),('🧮candidate-json/🦀️.rs',candidate),('📃scene-json-source/🦀️.rs',source)]:data[paths[k]]=s.encode()
meta=json.loads(data['stage.json']);meta['id']='draw-editor-stable-pair-dec13';data['stage.json']=(json.dumps(meta,ensure_ascii=False,indent=2)+'\n').encode();out=g/'draw-editor-stable-pair-dec13.zip'
with zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED) as z:
 for n,b in data.items():z.writestr(n,b)
print('archive',digest(out.read_bytes()))
for k in paths:print(k,digest(data[paths[k]]))

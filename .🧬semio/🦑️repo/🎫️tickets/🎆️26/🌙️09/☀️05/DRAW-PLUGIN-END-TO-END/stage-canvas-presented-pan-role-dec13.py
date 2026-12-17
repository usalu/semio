from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
ticket=Path(__file__).parent; out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-read-only-press-checked-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='6c386d5244a6cd10fe541c26bb9066b6d96059efbb71814a519ee1fb30bed093'
endings=('🧭️indexed-scope-planner/🦀️.rs','📦️compact-scope-buffer/🦀️.rs','🧰️compact-scope-build/🦀️.rs','🔷️shape-fills-and-render/🦀️.rs','🎬️canvas-frame-acceptance/🦀️.rs','🎬️canvas-frame-acceptance/🧰️preparation/🦀️.rs','🧯️surface-state-and-retirement/🦀️.rs','🎭️scene-state/🦀️.rs','🖱️scene-interaction/🦀️.rs')
with ZipFile(parent) as z:
 manifest=json.loads(z.read('stage.json')); names=[next(n for n in z.namelist() if n.endswith(e)) for e in endings]
 old={n.removeprefix('tree/'):z.read(n).decode() for n in names}
paths=list(old); planner,buffer,build,painter,accept,prepare,surface,root,interaction=(old[p] for p in paths)
def ch(s,a,b,n=1):
 assert s.count(a)==n,(a,s.count(a));return s.replace(a,b,n)
planner=ch(planner,'    has_non_meta: bool,','    has_non_meta: bool,\n    first_meta_pan: Option<bool>,')
planner=ch(planner,'has_non_meta: false, index: None','has_non_meta: false, first_meta_pan: None, index: None')
planner=ch(planner,'    fn layout(&self) -> Option<Layout>', '    pub fn host_pan(&self)->Option<bool>{if matches!(self.phase,Phase::Done){Some(self.first_meta_pan.unwrap_or(false))}else{None}}\n\n    fn layout(&self) -> Option<Layout>')
planner=ch(planner,'Count => 3*word+2*flag,','Count => 3*word+2*flag+size_of::<Option<bool>>(),')
planner=ch(planner,'                    self.has_non_meta |= layer.role.as_deref() != Some("meta");','                    self.has_non_meta |= layer.role.as_deref() != Some("meta");\n                    if self.first_meta_pan.is_none() && layer.role.as_deref() == Some("meta") { self.first_meta_pan=Some(layer.utility.as_deref()==Some("transformMove")); }')
buffer=ch(buffer,'    visual_facts: Option<(bool,bool)>,','    visual_facts: Option<(bool,bool)>,\n    host_pan: Option<bool>,')
buffer=ch(buffer,'visual_facts: None }','visual_facts: None, host_pan: None }',2)
buffer=ch(buffer,'facts:(bool,bool)) -> bool','facts:(bool,bool), host_pan:bool) -> bool')
buffer=ch(buffer,'self.visual_facts=Some(facts); self.sealed = true','self.visual_facts=Some(facts); self.host_pan=Some(host_pan); self.sealed = true')
buffer=ch(buffer,'    /// 📖 Reads one initialized operation only from a sealed buffer.','    pub fn host_pan(&self,layers:&[semio_renderer_wgpu_scene_state::CanvasLayer])->Option<bool>{if self.matches_input(layers){self.host_pan}else{None}}\n    /// 📖 Reads one initialized operation only from a sealed buffer.')
buffer=ch(buffer,'self.visual_facts=None;','self.visual_facts=None; self.host_pan=None;')
build=ch(build,'if let (Some(layers),Some(facts))=(self.planner.input(),self.planner.visual_facts()) {\n                if self.buffer.seal(layers,facts)', 'if let (Some(layers),Some(facts),Some(host_pan))=(self.planner.input(),self.planner.visual_facts(),self.planner.host_pan()) {\n                if self.buffer.seal(layers,facts,host_pan)')
painter=ch(painter,'    /// 📐 Checks the immutable geometry captured by the scene effect sink.','    pub fn host_pan(&self)->Option<bool>{self.ops.host_pan(&self.layers)}\n\n    /// 📐 Checks the immutable geometry captured by the scene effect sink.')
accept=ch(accept,'    pub owner: ScenePointerTarget,','    pub owner: ScenePointerTarget,\n    pub host_pan: Option<(bool,u64)>,')
accept=ch(accept,'    state.viewport = update.viewport;','    state.canvas_presented_host_pan = update.host_pan;\n    state.viewport = update.viewport;')
accept=ch(accept,'/// 🏁 Validates all Canvas state under one borrow and applies it only after platform success.','''/// 🪪 Reads a compact classification only for the exact presented owner and document generation.
pub fn presented_canvas_host_pan(owner:semio_ui_retained_tree::reconcile::UiComponentSceneWitness<'_>,node:semio_ui_arena::NodeId,document_generation:u64)->Option<bool>{
    try_scene_state(|cell|cell.try_borrow().ok().and_then(|states|{
        let state=states.get(&owner.host_id)?;
        let mounted=state.mount_owner.as_ref()?;
        if mounted.node!=node || mounted.component_witness()!=owner{return None}
        state.canvas_presented_host_pan.filter(|(_,generation)|*generation==document_generation).map(|(pan,_)|pan)
    })).flatten()
}

/// 🏁 Validates all Canvas state under one borrow and applies it only after platform success.''')
prepare=ch(prepare,'            owner:owner.take().expect("admitted Canvas scene owner"), base, viewport, revision,','            owner:owner.take().expect("admitted Canvas scene owner"), host_pan:None, base, viewport, revision,')
surface=ch(surface,'    pub canvas_framing_revision: Option<u32>,','    pub canvas_framing_revision: Option<u32>,\n    pub(crate) canvas_presented_host_pan: Option<(bool,u64)>,')
root=ch(root,'pub use canvas_frame_acceptance::{accept_canvas_scene_frame, observe_canvas_scene, CanvasNewMountOwners,','pub use canvas_frame_acceptance::{accept_canvas_scene_frame, observe_canvas_scene, presented_canvas_host_pan, CanvasNewMountOwners,')
interaction=ch(interaction,'        let bytes=size_of::<CanvasGroupedMountedScene>()+size_of::<Box<dyn CanvasMountedPayload>>();','        let Some(host_pan)=paint.host_pan() else { return Err(semio_framework_value::ValueError::invariant("Canvas painter metadata is not sealed")); };\n        let bytes=size_of::<CanvasGroupedMountedScene>()+size_of::<Box<dyn CanvasMountedPayload>>()+size_of::<Option<(bool,u64)>>();')
interaction=ch(interaction,'        let mut slot=self.0.take().expect("paid Canvas painter slot");','        update.as_mut().expect("checked scene update").host_pan=Some((host_pan,claim.document_generation));\n        let mut slot=self.0.take().expect("paid Canvas painter slot");')
new=dict(zip(paths,(planner,buffer,build,painter,accept,prepare,surface,root,interaction)))
stage={'version':1,'id':'wgpu-canvas-presented-pan-role-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{p:manifest['bases'][p] for p in new},'dependencies':{p:sha256(old[p].encode()).hexdigest() for p in new},'requires':['managed activation stays gated','no pointer routing change','candidate presentation source guard required','overlay ordering parity requires proof']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
 for k,v in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:s.encode() for p,s in new.items()}}.items()):z.writestr(ZipInfo(k),v,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())

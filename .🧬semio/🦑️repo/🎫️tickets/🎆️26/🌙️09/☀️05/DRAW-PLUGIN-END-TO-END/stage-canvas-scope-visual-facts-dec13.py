from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-managed-loan-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='8f2ca02bc89f823d3cd784f903bbc0794c11ebdb7fd27c79cd3a5c731a45c7d6'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    endings=('🧭️indexed-scope-planner/🦀️.rs','📦️compact-scope-buffer/🦀️.rs','🧰️compact-scope-build/🦀️.rs','🎨️painter-prepare/🦀️.rs')
    names=[next(n for n in z.namelist() if n.endswith(e)) for e in endings]
    old={n.removeprefix('tree/'):z.read(n).decode() for n in names}
planner_path,buffer_path,build_path,painter_path=[n.removeprefix('tree/') for n in names]
planner,buffer,build,painter=(old[p] for p in (planner_path,buffer_path,build_path,painter_path))
def change(source,a,b,count=1):
    assert source.count(a)==count,(a,source.count(a))
    return source.replace(a,b,count)
planner=change(planner,'    input_taken: bool,\n    index:', '    input_taken: bool,\n    has_polyline: bool,\n    has_non_meta: bool,\n    index:')
planner=change(planner,'input_taken: false, index: None','input_taken: false, has_polyline: false, has_non_meta: false, index: None')
planner=change(planner,'    fn layout(&self) -> Option<Layout>', '''    /// 🎨 Returns Count-pass facts only after the full scope plan is validated.
    pub fn visual_facts(&self)->Option<(bool,bool)>{if matches!(self.phase,Phase::Done){Some((self.has_polyline,!self.has_non_meta))}else{None}}

    fn layout(&self) -> Option<Layout>''')
planner=change(planner,'''                    let layer = &self.layers[self.layer];
                    if visible(layer) {''','''                    let layer = &self.layers[self.layer];
                    self.has_polyline |= layer.kind == "polyline";
                    self.has_non_meta |= layer.role.as_deref() != Some("meta");
                    if visible(layer) {''')
buffer=change(buffer,'    binding: Option<(usize, usize)>,','    binding: Option<(usize, usize)>,\n    visual_facts: Option<(bool,bool)>,')
buffer=change(buffer,'sealed: false, binding: None }','sealed: false, binding: None, visual_facts: None }',2)
buffer=change(buffer,'pub(crate) fn seal(&mut self, layers: &[semio_renderer_wgpu_scene_state::CanvasLayer]) -> bool {','pub(crate) fn seal(&mut self, layers: &[semio_renderer_wgpu_scene_state::CanvasLayer], facts:(bool,bool)) -> bool {')
buffer=change(buffer,'self.binding = Some((layers.as_ptr() as usize, layers.len())); self.sealed = true; true','self.binding = Some((layers.as_ptr() as usize, layers.len())); self.visual_facts=Some(facts); self.sealed = true; true')
buffer=change(buffer,'    /// 📖 Reads one initialized operation only from a sealed buffer.','''    /// 🎨 Borrows validated facts only for the exact bound input allocation.
    pub fn visual_facts(&self,layers:&[semio_renderer_wgpu_scene_state::CanvasLayer])->Option<(bool,bool)>{if self.matches_input(layers){self.visual_facts}else{None}}
    /// 📖 Reads one initialized operation only from a sealed buffer.''')
buffer=change(buffer,'self.len = 0; self.binding = None;','self.len = 0; self.binding = None; self.visual_facts=None;')
build=change(build,'enum BuildPhase { Planning, ClosingIndex, Ready,','enum BuildPhase { Planning, ClosingIndex, Seal, Ready,')
build=change(build,'            BuildPhase::ClosingIndex => self.planner.next_close_demand(),','''            BuildPhase::ClosingIndex => { let mut demand=self.planner.next_close_demand()?; demand.maximum_copy_bytes=size_of::<BuildPhase>(); Some(demand) },
            BuildPhase::Seal => Some(RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:size_of::<CanvasCompactScopeBuffer>()+size_of::<BuildPhase>(), maximum_depth:1, ..Default::default() }),''')
build=change(build,'if self.phase != BuildPhase::Planning && self.phase != BuildPhase::ClosingIndex {','if self.phase != BuildPhase::Planning && self.phase != BuildPhase::ClosingIndex && self.phase != BuildPhase::Seal {')
needle='''        if self.phase == BuildPhase::ClosingIndex {
            return match self.planner.close_index_step(grant) {
                Some((true, progress)) => {
                    if self.planner.input().is_some_and(|layers| self.buffer.seal(layers)) { self.phase = BuildPhase::Ready; (CanvasScopeBuildStep::Ready, progress) }
                    else { self.phase = BuildPhase::Rejected; (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Buffer(CanvasCompactBufferError::State)), progress) }
                }
                Some((false, progress)) => (CanvasScopeBuildStep::Pending, progress),
                None => { self.phase = BuildPhase::Rejected; (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Planner(CanvasIndexedPlanError::Capacity)), RetainedCloneProgress::default()) }
            };
        }'''
replacement='''        if self.phase == BuildPhase::Seal {
            let bytes=size_of::<CanvasCompactScopeBuffer>()+size_of::<BuildPhase>();
            if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1{return (CanvasScopeBuildStep::Pending,RetainedCloneProgress::default())}
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
            if let (Some(layers),Some(facts))=(self.planner.input(),self.planner.visual_facts()) {
                if self.buffer.seal(layers,facts){self.phase=BuildPhase::Ready;return (CanvasScopeBuildStep::Ready,progress)}
            }
            self.phase=BuildPhase::Rejected;return (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Buffer(CanvasCompactBufferError::State)),progress)
        }
        if self.phase == BuildPhase::ClosingIndex {
            let Some(demand)=self.next_demand() else{return (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Planner(CanvasIndexedPlanError::Capacity)),RetainedCloneProgress::default())};
            if grant.maximum_items<demand.maximum_items||grant.maximum_copy_bytes<demand.maximum_copy_bytes||grant.maximum_release_bytes<demand.maximum_release_bytes||grant.maximum_depth<demand.maximum_depth{return (CanvasScopeBuildStep::Pending,RetainedCloneProgress::default())}
            return match self.planner.close_index_step(grant) {
                Some((true, mut progress)) => { self.phase=BuildPhase::Seal; progress.copied_items=progress.copied_items.max(1); progress.copied_bytes+=size_of::<BuildPhase>(); (CanvasScopeBuildStep::Pending,progress) }
                Some((false, progress)) => (CanvasScopeBuildStep::Pending, progress),
                None => { self.phase = BuildPhase::Rejected; (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Planner(CanvasIndexedPlanError::Capacity)), RetainedCloneProgress::default()) }
            };
        }'''
build=change(build,needle,replacement)
painter=change(painter,'''            if self.sealed.is_some() {
                let progress=CanvasGroupPainter::assemble_original''','''            if self.sealed.is_some() {
                let (checkerboard,empty)=self.sealed.as_ref().and_then(|(layers,ops)|ops.visual_facts(layers)).ok_or_else(||ValueError::invariant("Canvas visual facts changed their bound layers"))?;
                let progress=CanvasGroupPainter::assemble_original''')
painter=change(painter,'settings.overlay,settings.checkerboard,settings.empty,effect)?;','settings.overlay,checkerboard,empty,effect)?;')
new={planner_path:planner,buffer_path:buffer,build_path:build,painter_path:painter}
stage={'version':1,'id':'wgpu-canvas-scope-visual-facts-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{p:manifest['bases'][p] for p in new},'dependencies':{p:sha256(old[p].encode()).hexdigest() for p in new},'requires':['overlay route still requires capture from the mounted DrawList','managed frame activation stays gated']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:s.encode() for p,s in new.items()}}.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())

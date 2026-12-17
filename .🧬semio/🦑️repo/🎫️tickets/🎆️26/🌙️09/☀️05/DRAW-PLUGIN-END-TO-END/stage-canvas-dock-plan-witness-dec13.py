"""🧭 Guard a derived Shell Dock window plan without claiming other routes."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json,re

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-scene-pan-dock-reuse-candidate-dec13.zip'
parent_hash=sha256(parent.read_bytes()).hexdigest()
assert parent_hash=='709d9b60efebfdc51308f049259d1e8a27c3ddcc8d55d4ef17720ec7bb245793'
with ZipFile(parent) as z:
    stage=json.loads(z.read('stage.json'))
    staged={p:z.read('tree/'+p) for p in stage['bases']}
    assert all(sha256(data).hexdigest()==stage['outputs'][p] for p,data in staged.items())
peer=out/'wgpu-mounted-canvas-scene-pan-dock-reuse-candidate-dec13-dock-plan-dependencies-peer.zip'
with ZipFile(peer) as z:
    capture=json.loads(z.read('manifest.json'));assert not capture['guardFailures']
    extras={}
    for path in capture['supplemental']:
        h=capture['effective'][path]['sha256'];data=z.read('peer/'+h);assert sha256(data).hexdigest()==h
        extras[path]=(h,data)
paths=json.loads((ticket/'canvas-dock-plan-boundary-inputs-dec13.json').read_text())
base={p:(staged[p] if p in staged else extras[p][1]) for p in paths}
changed={}
def one(suffix):
    path,=(p for p in paths if p.endswith(suffix))
    return path,base[path].decode()
def replace(source,old,new):
    assert source.count(old)==1,old
    return source.replace(old,new,1)
component_path,component=one('/⚓️dock/🧬️component/🦀️.rs')
component=replace(component,'    pub dock_window_plan: Vec<(String, Rect)>,','    pub dock_window_plan: TrackedDockWindowPlan,')
component=replace(component,'                dock_window_plan: Vec::new(),','                dock_window_plan: TrackedDockWindowPlan::new(),')
anchor='/// 🪪 Names one publication by its private owner and non-reused checked epoch.'
new='''/// 🪪 Names one checked window-plan publication.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockWindowPlanIdentity { issuer: u64, epoch: u64 }

/// 🪟 Owns the current window plan and clears its view provenance on mutable access.
pub struct TrackedDockWindowPlan {
    value: Vec<(String, Rect)>,
    identity: Option<DockWindowPlanIdentity>,
    source: Option<ResolvedDockViewIdentity>,
}

impl TrackedDockWindowPlan {
    fn new() -> Self {
        Self { value: Vec::new(), identity: new_dock_view_issuer().map(|issuer| DockWindowPlanIdentity { issuer, epoch: 0 }), source: None }
    }
    fn invalidate(&mut self) {
        self.identity = self.identity.and_then(|identity| identity.epoch.checked_add(1).map(|epoch| DockWindowPlanIdentity { epoch, ..identity }));
        self.source = None;
    }
    fn install(&mut self, value: Vec<(String, Rect)>, source: Option<ResolvedDockViewIdentity>) {
        self.invalidate();
        let old = std::mem::replace(&mut self.value, value);
        self.source = source;
        drop(old);
    }
}

impl std::fmt::Debug for TrackedDockWindowPlan {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { std::fmt::Debug::fmt(&self.value, formatter) }
}

impl std::ops::Deref for TrackedDockWindowPlan {
    type Target = Vec<(String, Rect)>;
    fn deref(&self) -> &Self::Target { &self.value }
}

impl std::ops::DerefMut for TrackedDockWindowPlan {
    fn deref_mut(&mut self) -> &mut Self::Target { self.invalidate(); &mut self.value }
}

'''
component=replace(component,anchor,new+anchor)
anchor='    /// 🔄 Reuses an unchanged private view or derives one from the current controlled inputs.'
methods='''    /// 🪟 Builds window bodies from this private view and retains unchanged plans.
    pub fn plan_dock_view(&mut self, bounds: Rect, theme: &Theme, labels: &HashMap<String, String>, atlas: &mut FontAtlas)
        -> (Vec<(Vec<usize>, Rect, String)>, HashMap<String, WindowFrame>) {
        let source = self.dock_view_identity().filter(|identity| self.matches_dock_view_at(*identity, bounds));
        let (bodies, frames) = self.dock_view().stack_body_rects_with_frames(bounds, theme, labels, atlas);
        if source.is_none() || self.dock_window_plan.source != source {
            let plan = bodies.iter().filter(|(_, _, id)| !id.is_empty()).map(|(_, rect, id)| (id.clone(), *rect)).collect();
            self.dock_window_plan.install(plan, source);
        }
        (bodies, frames)
    }
    /// 🪪 Returns the current plan identity only when its originating view is still current.
    pub fn dock_plan_identity(&self, bounds: Rect) -> Option<DockWindowPlanIdentity> {
        let source = self.dock_window_plan.source?;
        if !self.matches_dock_view_at(source, bounds) { return None; }
        self.dock_window_plan.identity
    }
    /// ✅ Checks the plan and all controlled Dock inputs against caller-supplied bounds.
    pub fn matches_dock_plan_at(&self, identity: DockWindowPlanIdentity, bounds: Rect) -> bool {
        self.dock_plan_identity(bounds) == Some(identity)
    }
'''
component=replace(component,anchor,methods+anchor)
changed[component_path]=component.encode()
chrome_path,chrome=one('/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs')
chrome=replace(chrome,'self.dock.dock_window_plan = vec![("spawned".to_string(), rect)];','*self.dock.dock_window_plan = vec![("spawned".to_string(), rect)];')
chrome=replace(chrome,'let (bodies, frames) = self.dock.dock_view().stack_body_rects_with_frames(rect, theme, &labels, atlas);','let (bodies, frames) = self.dock.plan_dock_view(rect, theme, &labels, atlas);')
chrome=replace(chrome,'        self.dock.dock_window_plan = bodies.iter().filter(|(_, _, window_id)| !window_id.is_empty()).map(|(_, body, window_id)| (window_id.clone(), *body)).collect();\n','')
changed[chrome_path]=chrome.encode()
for path,data in base.items():
    if path in changed:continue
    source=data.decode()
    source=re.sub(r'(?<!\*)\b((?:interaction\.)?shell\.dock\.dock_window_plan)\s*=(?!=)',r'*\1 =',source)
    source=source.replace('for (_, rect) in &shell.dock.dock_window_plan {','for (_, rect) in shell.dock.dock_window_plan.iter() {')
    if source.encode()!=data:changed[path]=source.encode()
bases={p:(stage['bases'][p] if p in staged else extras[p][0]) for p in changed}
dependencies={p:stage['outputs'][p] for p in changed if p in staged}
name='wgpu-canvas-dock-plan-witness-dec13'
child=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_hash),bases=bases,dependencies=dependencies,requires=['bind each document and exact viewport to a paid plan receipt','prove current viewport and same-lock presentation across window, pane, panel and dialog routes','fund plan/view construction and retirement','typecheck all WGPU production and test callers'])
entries={'stage.json':json.dumps(child,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:data for p,data in changed.items()}}
target=out/(name+'.zip')
with ZipFile(target,'w') as z:
    for key,data in sorted(entries.items()):z.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
print(name,sha256(target.read_bytes()).hexdigest(),'paths',len(changed))
for path in changed:print(path)

"""🧭 Guard steady Dock view reuse with checked Dock/drag inputs and bounds."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-dock-mutation-candidate-dec13.zip'
parent_hash=sha256(parent.read_bytes()).hexdigest()
assert parent_hash=='1aff5450b83bd0ce792a3d253f5abab14c25688d5e8627b51ff66d8e4ac00b04'
with ZipFile(parent) as z:
    stage=json.loads(z.read('stage.json'))
    def staged(suffix):
        path,=(p for p in stage['bases'] if p.endswith(suffix))
        data=z.read('tree/'+path)
        assert sha256(data).hexdigest()==stage['outputs'][path]
        return path,data.decode()
    component_path,component=staged('/⚓️dock/🧬️component/🦀️.rs')
    chrome_path,chrome=staged('/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs')
peer=out/'wgpu-mounted-canvas-dock-mutation-candidate-dec13-dock-reuse-dependencies-peer.zip'
with ZipFile(peer) as z:
    manifest=json.loads(z.read('manifest.json'));assert not manifest['guardFailures']
    pointer_path,=(p for p in manifest['supplemental'] if p.endswith('/🖐️pointer/🖱️pointer-input/🔑️key-and-move/🦀️.rs'))
    pointer_guard=manifest['effective'][pointer_path]['sha256'];raw=z.read('peer/'+pointer_guard)
    assert sha256(raw).hexdigest()==pointer_guard
    pointer=raw.decode()
def replace(source,old,new):
    assert source.count(old)==1,old
    return source.replace(old,new,1)
component=replace(component,'    pub dock_drag: Option<DockDragState>,','    pub dock_drag: TrackedDockDrag,')
component=replace(component,'                dock_drag: None,','                dock_drag: TrackedDockDrag::new(None),')
anchor='/// 🪪 Names one publication by its private owner and non-reused checked epoch.'
drag='''/// 🪪 Names one private Dock drag owner and its checked mutation epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockDragIdentity { issuer: u64, epoch: u64 }

/// 🖱️ Owns the drag and invalidates its prior identity before any mutable loan.
pub struct TrackedDockDrag { value: Option<DockDragState>, identity: Option<DockDragIdentity> }

impl TrackedDockDrag {
    fn new(value: Option<DockDragState>) -> Self {
        Self { value, identity: new_dock_view_issuer().map(|issuer| DockDragIdentity { issuer, epoch: 0 }) }
    }
    fn identity(&self) -> Option<DockDragIdentity> { self.identity }
}

impl std::ops::Deref for TrackedDockDrag {
    type Target = Option<DockDragState>;
    fn deref(&self) -> &Self::Target { &self.value }
}

impl std::ops::DerefMut for TrackedDockDrag {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.identity = self.identity.and_then(|identity| identity.epoch.checked_add(1).map(|epoch| DockDragIdentity { epoch, ..identity }));
        &mut self.value
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct DockViewInputs { dock: CommittedDockIdentity, drag: DockDragIdentity, mobile: bool, coarse: bool, bounds: [u32; 4] }

'''
component=replace(component,anchor,drag+anchor)
component=replace(component,'struct ResolvedDockView { view: DockState, bounds: Rect, identity: Option<ResolvedDockViewIdentity> }',
    'struct ResolvedDockView { view: DockState, bounds: Rect, identity: Option<ResolvedDockViewIdentity>, inputs: Option<DockViewInputs> }')
component=replace(component,'Self { view, bounds, identity: new_dock_view_issuer().map(|issuer| ResolvedDockViewIdentity { issuer, epoch: 0 }) }',
    'Self { view, bounds, identity: new_dock_view_issuer().map(|issuer| ResolvedDockViewIdentity { issuer, epoch: 0 }), inputs: None }')
component=replace(component,'    fn publish(&mut self, view: DockState, bounds: Rect) {','    fn publish(&mut self, view: DockState, bounds: Rect, inputs: Option<DockViewInputs>) {')
component=replace(component,'        self.bounds = bounds;\n        drop(old);','        self.bounds = bounds;\n        self.inputs = inputs;\n        drop(old);')
old='''    /// ✅ Checks that a captured publication still identifies the current private view.
    pub fn matches_dock_view(&self, identity: ResolvedDockViewIdentity) -> bool { self.dock_view.matches(identity) }
    /// 📥 Publishes one derived view together with its exact input bounds.
    pub fn publish_dock_view(&mut self, view: DockState, bounds: Rect) {
        self.dock_view.publish(view, bounds);
        self.dock_canvas_bounds = bounds;
    }'''
new='''    fn dock_view_inputs(&self, bounds: Rect) -> Option<DockViewInputs> {
        Some(DockViewInputs {
            dock: self.dock.identity()?, drag: self.dock_drag.identity()?, mobile: self.dock.mobile, coarse: self.dock.coarse_pointer,
            bounds: [bounds.x.to_bits(), bounds.y.to_bits(), bounds.w.to_bits(), bounds.h.to_bits()],
        })
    }
    /// ✅ Checks a publication and every controlled Dock input against supplied bounds.
    pub fn matches_dock_view_at(&self, identity: ResolvedDockViewIdentity, bounds: Rect) -> bool {
        let inputs = self.dock_view_inputs(bounds);
        self.dock_view.matches(identity) && inputs.is_some() && self.dock_view.inputs == inputs
    }
    /// ✅ Checks a publication against this Shell's currently recorded Dock bounds.
    pub fn matches_dock_view(&self, identity: ResolvedDockViewIdentity) -> bool { self.matches_dock_view_at(identity, self.dock_canvas_bounds) }
    /// 🔄 Reuses an unchanged private view or derives one from the current controlled inputs.
    pub fn resolve_dock_view(&mut self, bounds: Rect) {
        let inputs = self.dock_view_inputs(bounds);
        if inputs.is_some() && self.dock_view.inputs == inputs {
            self.dock_canvas_bounds = bounds;
            return;
        }
        let view = self.dock.render_view(self.dock_drag.as_ref().map(|drag| &drag.payload));
        self.dock_view.publish(view, bounds, inputs);
        self.dock_canvas_bounds = bounds;
    }'''
component=replace(component,old,new)
chrome=replace(chrome,'''        let dock_view = self.dock.dock.render_view(self.dock.dock_drag.as_ref().map(|drag| &drag.payload));
        self.dock.publish_dock_view(dock_view, rect);''','''        self.dock.resolve_dock_view(rect);''')
pointer=replace(pointer,'self.dock.dock_drag = None;','*self.dock.dock_drag = None;')
pointer=replace(pointer,'self.dock.dock_drag = Some(DockDragState { payload, x: origin.0, y: origin.1, drop_zone: None });','*self.dock.dock_drag = Some(DockDragState { payload, x: origin.0, y: origin.1, drop_zone: None });')
pointer=replace(pointer,'if let Some(drag) = &mut self.dock.dock_drag {','if let Some(drag) = self.dock.dock_drag.as_mut() {')
test_peer=out/'wgpu-mounted-canvas-dock-mutation-candidate-dec13-dock-reuse-tests-dependencies-peer.zip'
test_outputs={};test_guards={}
with ZipFile(test_peer) as z:
    m=json.loads(z.read('manifest.json'));assert not m['guardFailures']
    for test_path in m['supplemental']:
        digest=m['effective'][test_path]['sha256'];data=z.read('peer/'+digest);assert sha256(data).hexdigest()==digest
        text=data.decode();count=text.count('shell.dock.dock_drag = Some(')
        assert count in (1,2),(test_path,count)
        test_outputs[test_path]=text.replace('shell.dock.dock_drag = Some(', '*shell.dock.dock_drag = Some(').encode()
        test_guards[test_path]=digest
assert len(test_outputs)==2
outputs={component_path:component.encode(),chrome_path:chrome.encode(),pointer_path:pointer.encode(),**test_outputs}
extra_guards={pointer_path:pointer_guard,**test_guards}
bases={p:(stage['bases'][p] if p in stage['bases'] else extra_guards[p]) for p in outputs}
dependencies={p:stage['outputs'][p] for p in outputs if p in stage['bases']}
name='wgpu-canvas-dock-view-reuse-dec13'
child=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_hash),bases=bases,dependencies=dependencies,requires=['prove viewport and presented output authority in one operation','fund Dock derivation and old-view retirement','typecheck all WGPU production and test callers'])
entries={'stage.json':json.dumps(child,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:data for p,data in outputs.items()}}
target=out/(name+'.zip')
with ZipFile(target,'w') as z:
    for key,data in sorted(entries.items()): z.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
print(name,sha256(target.read_bytes()).hexdigest(),'pointer guard',pointer_guard)

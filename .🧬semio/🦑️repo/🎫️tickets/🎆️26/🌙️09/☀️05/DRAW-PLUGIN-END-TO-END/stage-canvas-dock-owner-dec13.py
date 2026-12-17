"""🧷 Guarded ownership boundary for the Shell's derived Dock view."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-effective-frame-candidate-dec13.zip'
parent_hash=sha256(parent.read_bytes()).hexdigest()
assert parent_hash=='047ee87d2efc928b21cd9a9d015bee1affebb22f047d79d2307aa4eaa264e6e2'
with ZipFile(parent) as z:
    stage=json.loads(z.read('stage.json'))
    def from_parent(suffix):
        path,=(k for k in stage['bases'] if k.endswith(suffix))
        data=z.read('tree/'+path)
        assert sha256(data).hexdigest()==stage['outputs'][path]
        return path,data.decode()
    chrome_path,chrome=from_parent('/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs')
    panels_path,panels=from_parent('/🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs')
root=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging')
component_path=(root/'⚓️dock/🧬️component/🦀️.rs').as_posix()
state_path=(root/'🐙️state/🧩️session-and-topology/🦀️.rs').as_posix()
component_original=Path(component_path).read_bytes()
state_original=Path(state_path).read_bytes()
component=component_original.decode()
state=state_original.decode()
def replace(source,old,new):
    assert source.count(old)==1,old
    return source.replace(old,new,1)
start=state.index('dock: ShellDockState {')
end=state.index('\n            },',start)+len('\n            }')
literal=state[start:end]
initial=literal.replace('dock: ShellDockState {','Self {',1).replace('dock_view: DockState::default(),','dock_view: ResolvedDockView::new(DockState::default(), Rect::new(0.0, 0.0, 0.0, 0.0)),',1)
state=state[:start]+'dock: ShellDockState::default()'+state[end:]
component=replace(component,'    pub dock_view: DockState,','    dock_view: ResolvedDockView,')
component+='''

struct ResolvedDockView { view: DockState, bounds: Rect }

impl ResolvedDockView {
    fn new(view: DockState, bounds: Rect) -> Self { Self { view, bounds } }
    fn publish(&mut self, view: DockState, bounds: Rect) { self.view = view; self.bounds = bounds; }
    fn snapshot(&self) -> (&DockState, Rect) { (&self.view, self.bounds) }
}

impl Default for ShellDockState {
    fn default() -> Self {
        '''+initial+'''
    }
}

impl ShellDockState {
    /// 🖼️ Borrows the current derived view and its published bounds together.
    pub fn resolved_dock_view(&self) -> (&DockState, Rect) { self.dock_view.snapshot() }
    /// 🧭 Borrows the current derived view for chrome and hit registration.
    pub fn dock_view(&self) -> &DockState { self.dock_view.snapshot().0 }
    /// 📥 Publishes one derived view together with its exact input bounds.
    pub fn publish_dock_view(&mut self, view: DockState, bounds: Rect) {
        self.dock_view.publish(view, bounds);
        self.dock_canvas_bounds = bounds;
    }
}
'''
chrome=replace(chrome,'        self.dock.dock_canvas_bounds = rect;\n','')
chrome=replace(chrome,'        self.dock.dock_view = self.dock.dock.render_view(self.dock.dock_drag.as_ref().map(|drag| &drag.payload));',
'''        let dock_view = self.dock.dock.render_view(self.dock.dock_drag.as_ref().map(|drag| &drag.payload));
        self.dock.publish_dock_view(dock_view, rect);''')
chrome=chrome.replace('self.dock.dock_view.stack_body_rects_with_frames','self.dock.dock_view().stack_body_rects_with_frames').replace('self.dock.dock_view.stack_corner_tab_bar_rects','self.dock.dock_view().stack_corner_tab_bar_rects')
panels=panels.replace('self.dock.dock_view.paint_chrome','self.dock.dock_view().paint_chrome').replace('self.dock.dock_view.register_resize_hits','self.dock.dock_view().register_resize_hits')
outputs={component_path:component.encode(),state_path:state.encode(),chrome_path:chrome.encode(),panels_path:panels.encode()}
originals={component_path:component_original,state_path:state_original}
bases={p:(stage['bases'][p] if p in stage['bases'] else sha256(originals[p]).hexdigest()) for p in outputs}
dependencies={p:stage['outputs'][p] for p in outputs if p in stage['bases']}
name='wgpu-canvas-dock-owner-dec13'
manifest=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_hash),bases=bases,dependencies=dependencies,requires=['resolve exact immutable dock snapshot and current viewport at Canvas presentation','fund resumable dock view transformation and source ownership'])
entries={'stage.json':json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:data for p,data in outputs.items()}}
target=out/(name+'.zip')
with ZipFile(target,'w') as z:
    for key,data in sorted(entries.items()): z.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
print(name,sha256(target.read_bytes()).hexdigest())
print('checkout-guarded bases',[(p,bases[p]) for p in outputs if p not in stage['bases']])

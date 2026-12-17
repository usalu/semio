"""🧷 Guarded first committed-Dock mutable-loan boundary."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-dock-incarnation-candidate-dec13.zip'
parent_hash=sha256(parent.read_bytes()).hexdigest()
assert parent_hash=='97e31135527d8f5606ae63786e6213405454047d392179632ff5eb063616d56d'
with ZipFile(parent) as z:
    stage=json.loads(z.read('stage.json'))
    def staged(suffix):
        path,=(p for p in stage['bases'] if p.endswith(suffix))
        data=z.read('tree/'+path)
        assert sha256(data).hexdigest()==stage['outputs'][path]
        return path,data.decode()
    component_path,component=staged('/⚓️dock/🧬️component/🦀️.rs')
    chrome_path,chrome=staged('/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs')
peer=out/'wgpu-mounted-canvas-dock-incarnation-candidate-dec13-dock-mutation-dependencies-peer.zip'
with ZipFile(peer) as z:
    manifest=json.loads(z.read('manifest.json'))
    assert not manifest['guardFailures']
    session_path,=(p for p in manifest['supplemental'] if p.endswith('/🚶️session/🧩️session-and-topology/🦀️.rs'))
    session_guard=manifest['effective'][session_path]['sha256']
    raw=z.read('peer/'+session_guard)
    assert sha256(raw).hexdigest()==session_guard
    session=raw.decode()
def replace(source,old,new):
    assert source.count(old)==1,old
    return source.replace(old,new,1)
component=replace(component,'    pub dock: DockState,','    pub dock: TrackedDock,')
component=replace(component,'                dock: DockState::default(),','                dock: TrackedDock::new(DockState::default()),')
anchor='/// 🪪 Names one publication by its private owner and non-reused checked epoch.'
tracked='''/// 🪪 Names an exact committed-Dock owner and its checked mutation epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommittedDockIdentity { issuer: u64, epoch: u64 }

/// 🌳 Owns committed Dock state; any mutable loan invalidates its prior identity first.
pub struct TrackedDock { value: DockState, identity: Option<CommittedDockIdentity> }

impl TrackedDock {
    fn new(value: DockState) -> Self {
        Self { value, identity: new_dock_view_issuer().map(|issuer| CommittedDockIdentity { issuer, epoch: 0 }) }
    }
    fn identity(&self) -> Option<CommittedDockIdentity> { self.identity }
}

impl std::ops::Deref for TrackedDock {
    type Target = DockState;
    fn deref(&self) -> &DockState { &self.value }
}

impl std::ops::DerefMut for TrackedDock {
    fn deref_mut(&mut self) -> &mut DockState {
        self.identity = self.identity.and_then(|identity| identity.epoch.checked_add(1).map(|epoch| CommittedDockIdentity { epoch, ..identity }));
        &mut self.value
    }
}

'''
component=replace(component,anchor,tracked+anchor)
anchor='    /// 🪪 Captures this private view publication when checked issuance is available.'
component=replace(component,anchor,'''    /// 🌳 Captures the current committed Dock input identity when issuance is available.
    pub fn committed_dock_identity(&self) -> Option<CommittedDockIdentity> { self.dock.identity() }
'''+anchor)
chrome=replace(chrome,'''        self.dock.dock.mobile = self.chrome.screen_w <= semio_renderer_wgpu_dock::MODE_DOCK_MOBILE_MAX_WIDTH_PX;
        self.dock.dock.coarse_pointer = self.dock.shell_hooks.last_input_was_touch();''','''        let mobile = self.chrome.screen_w <= semio_renderer_wgpu_dock::MODE_DOCK_MOBILE_MAX_WIDTH_PX;
        if self.dock.dock.mobile != mobile { self.dock.dock.mobile = mobile; }
        let coarse_pointer = self.dock.shell_hooks.last_input_was_touch();
        if self.dock.dock.coarse_pointer != coarse_pointer { self.dock.dock.coarse_pointer = coarse_pointer; }''')
session=replace(session,'self.dock.dock = DockState::from_app(&session.app, self.windows.active_window_id.as_deref());','*self.dock.dock = DockState::from_app(&session.app, self.windows.active_window_id.as_deref());')
outputs={component_path:component.encode(),chrome_path:chrome.encode(),session_path:session.encode()}
bases={p:(stage['bases'][p] if p in stage['bases'] else session_guard) for p in outputs}
dependencies={p:stage['outputs'][p] for p in outputs if p in stage['bases']}
name='wgpu-canvas-dock-mutation-dec13'
child=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_hash),bases=bases,dependencies=dependencies,requires=['cover drag payload and authoritative viewport mutation before reuse','fund view derivation, immutable custody and retirement','typecheck all WGPU production and test callers'])
entries={'stage.json':json.dumps(child,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:data for p,data in outputs.items()}}
target=out/(name+'.zip')
with ZipFile(target,'w') as z:
    for key,data in sorted(entries.items()): z.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
print(name,sha256(target.read_bytes()).hexdigest(),'session guard',session_guard)

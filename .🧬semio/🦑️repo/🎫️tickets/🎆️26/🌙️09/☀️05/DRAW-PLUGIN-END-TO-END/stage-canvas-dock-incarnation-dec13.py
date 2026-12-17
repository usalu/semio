"""🪪 Stage a checked identity for each private Shell Dock publication."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-dock-owner-candidate-dec13.zip'
parent_hash=sha256(parent.read_bytes()).hexdigest()
assert parent_hash=='246b96818f49d6f879d97e1427d99dee1f0e60b0ee3e3ae4fabb54f7bc7986a4'
with ZipFile(parent) as z:
    stage=json.loads(z.read('stage.json'))
    path,=(p for p in stage['bases'] if p.endswith('/⚓️dock/🧬️component/🦀️.rs'))
    before=z.read('tree/'+path)
    assert sha256(before).hexdigest()==stage['outputs'][path]
source=before.decode()
old='''struct ResolvedDockView { view: DockState, bounds: Rect }

impl ResolvedDockView {
    fn new(view: DockState, bounds: Rect) -> Self { Self { view, bounds } }
    fn publish(&mut self, view: DockState, bounds: Rect) { self.view = view; self.bounds = bounds; }
    fn snapshot(&self) -> (&DockState, Rect) { (&self.view, self.bounds) }
}'''
new='''/// 🪪 Names one publication by its private owner and non-reused checked epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedDockViewIdentity { issuer: u64, epoch: u64 }

#[cfg(target_has_atomic = "64")]
fn new_dock_view_issuer() -> Option<u64> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let mut current = NEXT.load(Ordering::Relaxed);
    loop {
        let next = current.checked_add(1)?;
        match NEXT.compare_exchange_weak(current, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return Some(current),
            Err(value) => current = value,
        }
    }
}

#[cfg(not(target_has_atomic = "64"))]
fn new_dock_view_issuer() -> Option<u64> { None }

struct ResolvedDockView { view: DockState, bounds: Rect, identity: Option<ResolvedDockViewIdentity> }

impl ResolvedDockView {
    fn new(view: DockState, bounds: Rect) -> Self {
        Self { view, bounds, identity: new_dock_view_issuer().map(|issuer| ResolvedDockViewIdentity { issuer, epoch: 0 }) }
    }
    fn publish(&mut self, view: DockState, bounds: Rect) {
        self.identity = self.identity.and_then(|identity| identity.epoch.checked_add(1).map(|epoch| ResolvedDockViewIdentity { epoch, ..identity }));
        let old = std::mem::replace(&mut self.view, view);
        self.bounds = bounds;
        drop(old);
    }
    fn snapshot(&self) -> (&DockState, Rect) { (&self.view, self.bounds) }
    fn identity(&self) -> Option<ResolvedDockViewIdentity> { self.identity }
    fn matches(&self, identity: ResolvedDockViewIdentity) -> bool { self.identity == Some(identity) }
}'''
assert source.count(old)==1
source=source.replace(old,new,1)
needle='''    /// 📥 Publishes one derived view together with its exact input bounds.
    pub fn publish_dock_view'''
insert='''    /// 🪪 Captures this private view publication when checked issuance is available.
    pub fn dock_view_identity(&self) -> Option<ResolvedDockViewIdentity> { self.dock_view.identity() }
    /// ✅ Checks that a captured publication still identifies the current private view.
    pub fn matches_dock_view(&self, identity: ResolvedDockViewIdentity) -> bool { self.dock_view.matches(identity) }
    /// 📥 Publishes one derived view together with its exact input bounds.
    pub fn publish_dock_view'''
assert source.count(needle)==1
source=source.replace(needle,insert,1)
name='wgpu-canvas-dock-incarnation-dec13'
manifest=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_hash),bases={path:stage['bases'][path]},dependencies={path:stage['outputs'][path]},requires=['fund immutable dock view custody and resume without per-frame starvation','compare live authoritative viewport and rendered output in same present operation','verify exact non-Canvas and WASM integration'])
entries={'stage.json':json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:source.encode()}
target=out/(name+'.zip')
with ZipFile(target,'w') as z:
    for key,data in sorted(entries.items()): z.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
print(name,sha256(target.read_bytes()).hexdigest())

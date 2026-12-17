"""🎬 Stage checked Canvas scene acceptance and serial retirement with exact bases."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
scene = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎭️scene-state')
root = scene / '🦀️.rs'
module = scene / '🎬️canvas-frame-acceptance/🦀️.rs'
assert not module.exists()
assert all(len(str(path.resolve())) <= 256 for path in (root, module))
raw = root.read_bytes()
source = raw.decode()

def replace(text, anchor, update):
    """🔏 Replace a unique authored span."""
    if '\r\n' in text:
        anchor, update = (s.replace('\n', '\r\n') for s in (anchor, update))
    assert text.count(anchor) == 1, anchor
    return text.replace(anchor, update)

source = replace(source, 'use crate::element_contracts::FrameworkWidgetContext;', '''use crate::element_contracts::FrameworkWidgetContext;

#[path = "🎬️canvas-frame-acceptance/🦀️.rs"]
mod canvas_frame_acceptance;
pub use canvas_frame_acceptance::{accept_canvas_scene_frame, observe_canvas_scene, CanvasNewMountOwners,
    CanvasSceneAcceptance, CanvasSceneAdmission, CanvasSceneBase, CanvasSceneUpdate};''')
source = replace(source, '''    pub fn with<R>(&self, f: impl FnOnce(&RefCell<T>) -> R) -> R {''', '''    /// 🚦 Obtains scene state without delaying the final platform opportunity behind a worker.
    pub fn try_with<R>(&self, f: impl FnOnce(&RefCell<T>) -> R) -> Option<R> {
        let state = if cfg!(test) || ISOLATED {
            isolated_cell::<RefCell<T>>(std::ptr::from_ref(self).addr(), || RefCell::new(T::default()))
        } else {
            self.0.get_or_init(|| Mutex::new(RefCell::new(T::default())))
        };
        let guard = match state.try_lock() {
            Ok(guard) => guard,
            Err(std::sync::TryLockError::WouldBlock) => return None,
            Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner(),
        };
        Some(f(&guard))
    }

    pub fn with<R>(&self, f: impl FnOnce(&RefCell<T>) -> R) -> R {''')
start = source.index('    let retired = SCENE_STATE.with', source.index('pub fn retire_scene_identity('))
end = source.index('    let camera_matches =', start)
old = source[start:end].replace('\r\n', '\n')
new = '''    let retained = SCENE_SURFACE_RETIREMENT.with(|retirement| {
        let mut slot = retirement.borrow_mut();
        if slot.is_some() {
            return false;
        }
        let retired = SCENE_STATE.with(|cell| {
            let mut states = cell.borrow_mut();
            let state = states.get(&owner.host_id)?;
            if !state.mount_owner.as_ref().is_some_and(|current| current.same_component_host(owner))
                && !state.canvas_camera_owner.as_ref().is_some_and(|current| current.same_component_host(owner))
            {
                return None;
            }
            let token = states.token(&owner.host_id)?;
            states.take_exact_to_retirement(token)
        });
        let Some(owner) = retired else { return false };
        let external_engine_token = owner.value.engine_token;
        let external_target = (external_engine_token.is_some() || matches!(owner.value.mount_owner.as_ref().map(|owner| owner.kind), Some(SurfaceKind::World3d | SurfaceKind::IconRender))).then(|| owner.value.mount_owner.clone()).flatten();
        let mut values = Vec::new();
        if let Some((key, value)) = take_world_camera_diagnostic(&owner.id) {
            values.push(SceneValueRetirement::Text(key));
            values.push(SceneValueRetirement::Value(value));
        }
        *slot = Some(SceneSurfaceRetirement {
            host_id: owner.id.clone().into_boxed_str(),
            owner,
            external_target,
            external_engine_token,
            external_close: None,
            text: String::new(),
            values,
            gesture: None,
            hover: None,
            raster: None,
            raster_started: false,
            transfer: None,
        });
        true
    });
'''
source = replace(source, old, new)
bases = {root.as_posix(): sha256(raw).hexdigest(), module.as_posix(): None}
stage = dict(version=1, id='wgpu-canvas-scene-acceptance-dec13', lane='agent',
             title='Accept Canvas Mount And Framing With The Presented Surface', bases=bases)
entries = {'stage.json': json.dumps(stage, ensure_ascii=False).encode(),
           'tree/' + root.as_posix(): source.encode(),
           'tree/' + module.as_posix(): (ticket / 'wgpu-canvas-scene-acceptance-dec13.rs').read_bytes()}
out = ticket / '🗑️generated' / 'wgpu-canvas-scene-acceptance-dec13.zip'
with ZipFile(out, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=sha256(out.read_bytes()).hexdigest(), paths=len(bases)), ensure_ascii=False))

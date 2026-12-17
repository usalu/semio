//! 🎬 Holds Canvas mount and framing state until the checked surface turn succeeds.

use super::{AdmittedSurfaceMap, AdmittedSurfaceToken, SCENE_STATE, SCENE_SURFACE_CAPACITY,
    SCENE_SURFACE_ID_BYTE_CAPACITY, SCENE_SURFACE_RETIREMENT, SceneSurfaceState, SurfaceKind, Viewport};
use super::element_contracts::ScenePointerTarget;
use std::cell::RefCell;

const MAX_SCENES: usize = 16;

#[derive(Clone, Copy, Debug)]
pub struct CanvasSceneBase {
    token: Option<AdmittedSurfaceToken>,
    mount_missing: bool,
    camera_missing: bool,
    pub viewport: Viewport,
    pub revision: Option<u32>,
}

pub struct CanvasNewMountOwners {
    pub key: String,
    pub mount: Option<ScenePointerTarget>,
    pub camera: Option<ScenePointerTarget>,
}

pub struct CanvasSceneUpdate {
    pub owner: ScenePointerTarget,
    pub base: CanvasSceneBase,
    pub viewport: Viewport,
    pub revision: Option<u32>,
    pub controller: Option<String>,
    pub new_mount: Option<CanvasNewMountOwners>,
    pub retired_controller: Option<String>,
    pub dispatch_pending: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasSceneAdmission {
    Stale,
    Capacity,
    Invalid,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CanvasSceneAcceptance<E> {
    Pending,
    Refused(CanvasSceneAdmission),
    Surface(E),
    Accepted,
}

fn valid_viewport(viewport: Viewport) -> bool {
    viewport.x.is_finite() && viewport.y.is_finite() && viewport.zoom.is_finite() && viewport.zoom > 0.0
}

fn viewport_matches(a: Viewport, b: Viewport) -> bool {
    a.x.to_bits() == b.x.to_bits() && a.y.to_bits() == b.y.to_bits() && a.zoom.to_bits() == b.zoom.to_bits()
}

fn validate_owner(owner: &ScenePointerTarget) -> Result<(), CanvasSceneAdmission> {
    if owner.kind != SurfaceKind::Canvas2d || owner.host_id.is_empty() {
        return Err(CanvasSceneAdmission::Invalid);
    }
    if owner.host_id.len() > SCENE_SURFACE_ID_BYTE_CAPACITY {
        return Err(CanvasSceneAdmission::Capacity);
    }
    Ok(())
}

fn inspect_base(
    states: &AdmittedSurfaceMap<SceneSurfaceState>, owner: &ScenePointerTarget, authored: Viewport,
) -> Result<CanvasSceneBase, CanvasSceneAdmission> {
    validate_owner(owner)?;
    let state = states.get(&owner.host_id);
    let mount = state.and_then(|state| state.mount_owner.as_ref());
    let camera = state.and_then(|state| state.canvas_camera_owner.as_ref());
    if [mount, camera].into_iter().flatten().any(|current| !current.same_component_host(owner)) {
        return Err(CanvasSceneAdmission::Stale);
    }
    if camera.is_none() && state.is_some_and(|state| {
        state.drag.is_some() || state.canvas_click.is_some()
            || state.pointer_was_down || state.camera_dispatch_controller_id.is_some()
    }) {
        return Err(CanvasSceneAdmission::Stale);
    }
    let viewport = if camera.is_some() { state.map_or(authored, |state| state.viewport) } else { authored };
    if !valid_viewport(viewport) {
        return Err(CanvasSceneAdmission::Invalid);
    }
    Ok(CanvasSceneBase {
        token: states.token(&owner.host_id), mount_missing: mount.is_none(), camera_missing: camera.is_none(),
        viewport, revision: if camera.is_some() { state.and_then(|state| state.canvas_framing_revision) } else { None },
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn try_scene_state<R>(visit: impl FnOnce(&RefCell<AdmittedSurfaceMap<SceneSurfaceState>>) -> R) -> Option<R> {
    SCENE_STATE.try_with(visit)
}

#[cfg(target_arch = "wasm32")]
fn try_scene_state<R>(visit: impl FnOnce(&RefCell<AdmittedSurfaceMap<SceneSurfaceState>>) -> R) -> Option<R> {
    SCENE_STATE.try_with(visit).ok()
}

/// 📸 Reads the actual mount token, viewport and framing revision without inserting a placeholder.
pub fn observe_canvas_scene(
    owner: &ScenePointerTarget, authored: Viewport,
) -> Option<Result<CanvasSceneBase, CanvasSceneAdmission>> {
    try_scene_state(|cell| cell.try_borrow().ok().map(|states| inspect_base(&states, owner, authored))).flatten()
}

fn validate_batch(
    states: &AdmittedSurfaceMap<SceneSurfaceState>, updates: &[CanvasSceneUpdate],
    retiring_host: Option<&str>,
) -> Result<(), CanvasSceneAdmission> {
    if states.closing || updates.len() > MAX_SCENES {
        return Err(CanvasSceneAdmission::Capacity);
    }
    let mut new_count = 0usize;
    for (index, update) in updates.iter().enumerate() {
        let owner = &update.owner;
        if retiring_host == Some(owner.host_id.as_str())
            || updates[..index].iter().any(|earlier| earlier.owner.host_id == owner.host_id)
        {
            return Err(CanvasSceneAdmission::Stale);
        }
        let current = inspect_base(states, owner, update.base.viewport)?;
        if current.token != update.base.token || current.mount_missing != update.base.mount_missing
            || current.camera_missing != update.base.camera_missing || current.revision != update.base.revision
            || !viewport_matches(current.viewport, update.base.viewport)
        {
            return Err(CanvasSceneAdmission::Stale);
        }
        if !valid_viewport(update.viewport) || update.retired_controller.is_some() || update.dispatch_pending {
            return Err(CanvasSceneAdmission::Invalid);
        }
        let framing_changed = update.revision != current.revision;
        if framing_changed != update.controller.is_some()
            || (framing_changed && update.revision.is_none())
            || (!framing_changed && !viewport_matches(update.viewport, current.viewport))
        {
            return Err(CanvasSceneAdmission::Invalid);
        }
        if let Some(mount) = update.new_mount.as_ref() {
            if mount.key != owner.host_id
                || mount.mount.as_ref().is_some_and(|target| target != owner)
                || mount.camera.as_ref().is_some_and(|target| target != owner)
                || mount.mount.is_some() != current.mount_missing || mount.camera.is_some() != current.camera_missing
            {
                return Err(CanvasSceneAdmission::Invalid);
            }
        } else if current.mount_missing || current.camera_missing {
            return Err(CanvasSceneAdmission::Invalid);
        }
        new_count += usize::from(current.token.is_none());
    }
    if states.len().checked_add(states.external_reservations).and_then(|len| len.checked_add(new_count))
        .is_none_or(|len| len > SCENE_SURFACE_CAPACITY)
    {
        return Err(CanvasSceneAdmission::Capacity);
    }
    Ok(())
}

fn apply_update(states: &mut AdmittedSurfaceMap<SceneSurfaceState>, update: &mut CanvasSceneUpdate) {
    let host = &update.owner.host_id;
    if update.base.token.is_none() {
        let mount = update.new_mount.as_mut().expect("checked owned Canvas mount");
        let key = std::mem::take(&mut mount.key);
        assert!(states.try_insert(key, SceneSurfaceState::default()).is_ok(), "checked Canvas capacity under exclusive scene state");
    }
    let state = states.get_mut(host).expect("checked Canvas scene exists");
    if let Some(mount) = update.new_mount.as_mut() {
        if let Some(owner) = mount.mount.take() {
            state.mount_owner = Some(owner);
        }
        if let Some(owner) = mount.camera.take() {
            state.canvas_camera_owner = Some(owner);
        }
    }
    state.viewport = update.viewport;
    state.canvas_framing_revision = update.revision;
    if let Some(controller) = update.controller.take() {
        update.retired_controller = state.camera_dispatch_controller_id.replace(controller);
        update.dispatch_pending = true;
    }
}

fn accept_batch<E>(
    states: &mut AdmittedSurfaceMap<SceneSurfaceState>, updates: &mut [CanvasSceneUpdate],
    retiring_host: Option<&str>, present: impl FnOnce() -> Result<(), E>,
) -> CanvasSceneAcceptance<E> {
    if let Err(fault) = validate_batch(states, updates, retiring_host) {
        return CanvasSceneAcceptance::Refused(fault);
    }
    if let Err(error) = present() {
        return CanvasSceneAcceptance::Surface(error);
    }
    for update in updates {
        apply_update(states, update);
    }
    CanvasSceneAcceptance::Accepted
}

#[cfg(not(target_arch = "wasm32"))]
fn with_retiring_host<R>(visit: impl FnOnce(Option<&str>) -> R) -> Option<R> {
    SCENE_SURFACE_RETIREMENT.try_with(|cell| {
        cell.try_borrow().ok().map(|owner| visit(owner.as_ref().map(|owner| owner.host_id.as_ref())))
    }).flatten()
}

#[cfg(target_arch = "wasm32")]
fn with_retiring_host<R>(visit: impl FnOnce(Option<&str>) -> R) -> Option<R> {
    SCENE_SURFACE_RETIREMENT.try_with(|cell| {
        cell.try_borrow().ok().map(|owner| visit(owner.as_ref().map(|owner| owner.host_id.as_ref())))
    }).ok().flatten()
}

/// 🏁 Validates all Canvas state under one borrow and applies it only after platform success.
pub fn accept_canvas_scene_frame<E>(
    updates: &mut [CanvasSceneUpdate], present: impl FnOnce() -> Result<(), E>,
) -> CanvasSceneAcceptance<E> {
    if updates.is_empty() {
        return present().map_or_else(CanvasSceneAcceptance::Surface, |_| CanvasSceneAcceptance::Accepted);
    }
    with_retiring_host(|retiring| {
        try_scene_state(|cell| cell.try_borrow_mut().ok()
            .map(|mut states| accept_batch(&mut states, updates, retiring, present))).flatten()
    }).flatten().unwrap_or(CanvasSceneAcceptance::Pending)
}

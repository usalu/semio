//! 🚚️ World3d relocate gesture and catalogue drop: what a press grabs, the ghosts drawn meanwhile and the one position a release commits.

use super::*;
use semio_os_infinite_world_components::{World3dRelocatePlane, World3dRelocateSession};
use semio_os_infinite_world_cursors::{world3d_axis_plane_pick, world3d_ground_plane_pick};
use semio_os_infinite_world_model::{WorldCatalogueDropPreviewRecord, WorldFlatAction, WorldFlatActionKind};

/// 📍️ One instance's own world ORIGIN — the translation column of its model matrix. Production since
/// the relocate gesture landed: `world3d_begin_relocate_drag` needs the grabbed object's origin to
/// apply React's `origin + (to - from)` travel (`world3dRelocateDispatchArgsV1`).
pub fn object_world_position(scene_state: &WorldSceneState, object_id: &str) -> Option<[f32; 3]> {
    object_world_instance(scene_state, object_id).map(|(_, model)| {
        let translation = model.cols[3];
        [translation[0], translation[1], translation[2]]
    })
}

/// 🧊️ The mesh key and model matrix of the instance carrying `object_id`.
fn object_world_instance<'a>(scene_state: &'a WorldSceneState, object_id: &str) -> Option<(&'a str, Mat4)> {
    scene_state.draws.iter().find_map(|draw| draw.instances.iter().find(|instance| instance.id == object_id).map(|instance| (draw.mesh_key.as_str(), instance.model)))
}

/// 📏️ `GUMBALL_TRANSFORM_EPSILON` (`🌐️World3dHost/🟦️.tsx:2496`) — a drag that lands within this of
/// where it started writes no document edit.
const WORLD_RELOCATE_EPSILON: f64 = 1e-6;

/// 🚚️ Which object a relocate press grabs — React `world3dRelocateDragTargetV1`
/// (`🌐️World3dHost/🟦️.tsx:4726`). A press on empty canvas relocates the first selected object; a press
/// with no selection relocates what it landed on; a press INSIDE a selection relocates that object,
/// and a press on something outside the selection relocates nothing (it is a selection gesture, and
/// `clearSelection` stays the way to drop a selection).
pub fn world3d_relocate_drag_target(pressed_id: Option<&str>, selected_ids: &[String]) -> Option<String> {
    let Some(pressed_id) = pressed_id.filter(|id| !id.is_empty()) else {
        return selected_ids.first().cloned();
    };
    if selected_ids.is_empty() {
        return Some(pressed_id.to_string());
    }
    selected_ids.iter().any(|id| id == pressed_id).then(|| pressed_id.to_string())
}

/// 🚚️ The ONE `worldRelocate` payload a finished relocate drag commits — React
/// `world3dRelocateDispatchArgsV1` (`🌐️World3dHost/🟦️.tsx:4738`). The ground travel `from → to` is
/// added to the grabbed object's own origin and snapped exactly like a catalogue drop; a drag that
/// lands within [`WORLD_RELOCATE_EPSILON`] of where it started answers `None`, so a click without
/// travel never writes a document edit.
pub fn world3d_relocate_dispatch_args(session: &World3dRelocateSession, to: [f32; 3], grid_snap_enabled: bool, grid_factor: f64) -> Option<[f64; 3]> {
    let moved = [0, 1, 2].map(|axis| session.origin[axis] + (to[axis] - session.from[axis]));
    let mut position = snap_world_point_to_grid(moved, grid_snap_enabled, grid_factor);
    position[session.plane.axis()] = f64::from(session.origin[session.plane.axis()]);
    let unchanged = (0..3).all(|axis| (position[axis] - f64::from(session.origin[axis])).abs() < WORLD_RELOCATE_EPSILON);
    (!unchanged).then_some(position)
}

/// 🚚️ Whether this surface is in React's `relocateMode` — `activeUtility === "worldRelocate"`
/// (`🌐️World3dHost/🟦️.tsx:5656`).
pub fn world3d_relocate_mode(session_state: &WorldSessionState) -> bool {
    session_state.active_utility == "worldRelocate"
}

/// 🚚️ Arms a relocate drag at a primary press. The pressed object is the one this surface's own hover
/// authority last resolved (`local_hover_id`) — the wgpu stand-in for the r3f pointer event's own
/// `object` target, which is the same object by construction since the hover cursor resolves every
/// move before the press lands. Answers `false` when the press grabs nothing, which leaves the press
/// to the ordinary selection route.
pub fn world3d_begin_relocate_drag(session_state: &mut WorldSessionState, camera_state: &mut WorldCameraState, selection_state: &mut WorldSelectionState, gumball_state: &mut WorldGumballState, scene_state: &mut WorldSceneState, x: f32, y: f32) -> bool {
    if !world3d_relocate_mode(session_state) {
        return false;
    }
    let Some(object_id) = world3d_relocate_drag_target(selection_state.local_hover_id.as_deref(), &selection_state.selected_ids) else {
        return false;
    };
    let Some(origin) = object_world_position(scene_state, &object_id) else {
        return false;
    };
    let plane = World3dRelocatePlane::from_projection(camera_state.projection_spec);
    let Some(from) = world3d_axis_plane_pick(session_state, camera_state, x, y, plane.axis(), origin[plane.axis()]) else {
        return false;
    };
    let Some((mesh_key, preview_model)) = object_world_instance(scene_state, &object_id).map(|(mesh_key, model)| (mesh_key.to_owned(), model)) else {
        return false;
    };
    gumball_state.relocate = Some(World3dRelocateSession { object_id, origin, from, plane, mesh_key, preview_model });
    true
}

/// 🚚️ Moves the relocate ghost: the grabbed instance's own mesh and model, translated along the plane captured at the press. Nothing is dispatched until the release.
pub fn world3d_update_relocate_drag(session_state: &mut WorldSessionState, camera_state: &mut WorldCameraState, gumball_state: &mut WorldGumballState, scene_state: &mut WorldSceneState, x: f32, y: f32) -> bool {
    let Some(session) = gumball_state.relocate.as_mut() else {
        return false;
    };
    let axis = session.plane.axis();
    let position = world3d_axis_plane_pick(session_state, camera_state, x, y, axis, session.origin[axis]).and_then(|to| world3d_relocate_dispatch_args(session, to, scene_state.lod.grid_snap_enabled, scene_state.lod.grid_factor)).unwrap_or_else(|| session.origin.map(f64::from));
    session.preview_model.cols[3] = [position[0] as f32, position[1] as f32, position[2] as f32, 1.0];
    true
}

/// 🚚️ Closes the relocate drag and answers the position to commit, or `None` for an abort or a drag
/// that never travelled. `to` is `None` for Escape and for a cancelled pointer — React's
/// `endRelocateDrag(null)`, which drops the ghost and dispatches nothing.
pub fn world3d_end_relocate_drag(session_state: &mut WorldSessionState, camera_state: &mut WorldCameraState, gumball_state: &mut WorldGumballState, scene_state: &mut WorldSceneState, to: Option<(f32, f32)>) -> Option<(String, [f64; 3])> {
    let session = gumball_state.relocate.take()?;
    gumball_state.catalogue_drop_preview = None;
    let (x, y) = to?;
    let axis = session.plane.axis();
    let point = world3d_axis_plane_pick(session_state, camera_state, x, y, axis, session.origin[axis])?;
    let position = world3d_relocate_dispatch_args(&session, point, scene_state.lod.grid_snap_enabled, scene_state.lod.grid_factor)?;
    Some((session.object_id, position))
}

/// ⎋️ Escape drops a live relocate drag and dispatches nothing — React binds it as a CAPTURE-phase
/// `keydown` while `relocateMode` is on (`🌐️World3dHost/🟦️.tsx:6875`). Answers whether a drag was
/// actually cancelled, so the caller can stop the key there exactly as React calls
/// `event.stopPropagation()` only when `endRelocateDrag` returns true.
pub fn world3d_cancel_relocate_drag(session_state: &mut WorldSessionState, camera_state: &mut WorldCameraState, gumball_state: &mut WorldGumballState, scene_state: &mut WorldSceneState) -> bool {
    if gumball_state.relocate.is_none() {
        return false;
    }
    world3d_end_relocate_drag(session_state, camera_state, gumball_state, scene_state, None);
    true
}

/// 🚚️ Whether a relocate drag is live on this surface.
pub fn world3d_relocate_active(gumball_state: &WorldGumballState) -> bool {
    gumball_state.relocate.is_some()
}

/// 🚚️ The `worldRelocate` plan a finished relocate drag publishes.
pub fn plan_world3d_relocate(session_state: &WorldSessionState, generation: u64, object_id: &str, position: [f64; 3]) -> Option<WorldInteractionPlan> {
    let mut plan = WorldInteractionPlan::new(session_state.interaction_revision, generation);
    let controller = plan.push_string(&session_state.controller_id)?;
    let surface = plan.push_string(&session_state.surface_id)?;
    let object = plan.push_string(object_id)?;
    let action = WorldFlatAction { kind: WorldFlatActionKind::Relocate, strings: [Some(controller), Some(surface), Some(object), None, None, None, None, None], numbers: [position[0], position[1], position[2], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] };
    plan.push_action(action).then_some(plan)
}

fn snap_world_point_to_grid(point: [f32; 3], grid_snap_enabled: bool, grid_factor: f64) -> [f64; 3] {
    if !grid_snap_enabled || grid_factor <= 0.0 {
        return [point[0] as f64, point[1] as f64, point[2] as f64];
    }
    let snap = |value: f32| (value as f64 / grid_factor).round() * grid_factor;
    [snap(point[0]), snap(point[1]), snap(point[2])]
}

/// 👻️ Updates the live catalogue-drop ghost for a wgpu `World3d` pane under the pointer.
pub fn world3d_update_catalogue_drop_preview(session_state: &mut WorldSessionState, camera_state: &mut WorldCameraState, gumball_state: &mut WorldGumballState, scene_state: &mut WorldSceneState, client_x: f32, client_y: f32, object_kind: &str, mesh_url: Option<&str>) {
    let Some(hit) = world3d_ground_plane_pick(session_state, camera_state, client_x, client_y, 0.0) else {
        gumball_state.catalogue_drop_preview = None;
        return;
    };
    let origin = snap_world_point_to_grid(hit, scene_state.lod.grid_snap_enabled, scene_state.lod.grid_factor);
    gumball_state.catalogue_drop_preview = Some(WorldCatalogueDropPreviewRecord { object_kind: object_kind.to_string(), mesh_url: mesh_url.filter(|url| !url.is_empty()).map(str::to_string), origin });
}

/// 👻️ Clears the catalogue-drop ghost on one `World3d` pane.
pub fn world3d_clear_catalogue_drop_preview(gumball_state: &mut WorldGumballState) {
    gumball_state.catalogue_drop_preview = None;
}

/// 🎯️ Grid-snapped ground origin for committing a catalogue drop on a wgpu `World3d` pane.
pub fn world3d_catalogue_drop_origin(session_state: &WorldSessionState, camera_state: &WorldCameraState, scene_state: &WorldSceneState, client_x: f32, client_y: f32) -> Option<[f64; 3]> {
    world3d_ground_plane_pick(session_state, camera_state, client_x, client_y, 0.0).map(|hit| snap_world_point_to_grid(hit, scene_state.lod.grid_snap_enabled, scene_state.lod.grid_factor))
}

pub fn preview_scale(scale: Option<&serde_json::Value>) -> [f32; 3] {
    match scale {
        Some(serde_json::Value::Array(values)) if values.len() >= 3 => [values[0].as_f64().unwrap_or(1.0) as f32, values[1].as_f64().unwrap_or(1.0) as f32, values[2].as_f64().unwrap_or(1.0) as f32],
        _ => [1.0, 1.0, 1.0],
    }
}

/// 👻️ Mesh key for `BrushPreviewGhost`: the real GLB's resolved id when a `meshUrl` is given
/// (loaded lazily, same as any other mesh), else the shared "box" primitive fallback ghost.
pub fn brush_preview_mesh_id(mesh_url: Option<&str>) -> String {
    mesh_url.map_or_else(|| "box".to_string(), mesh_id_from_url)
}

/// 👻️ The key a GHOST actually draws through. React's `BrushPreviewGhost` renders a translucent unit
/// box until its GLB resolves and the real mesh after — but React's ghost owns a separate three.js
/// object, while here every draw shares ONE mesh table keyed by mesh id. Minting the ghost's box
/// under a `mesh:…` id the scene is still waiting on would make that id resident, and
/// `offer_missing_mesh_fetches` offers a url only while its key is NOT resident — the ghost would
/// permanently suppress the fetch for the mesh it is standing in for. So a ghost over an unresolved
/// url draws through the shared `box` primitive instead, and switches to the real id the frame its
/// mesh lands.
pub fn ghost_mesh_id(scene_state: &WorldSceneState, mesh_url: Option<&str>) -> String {
    let id = brush_preview_mesh_id(mesh_url);
    if scene_state.meshes.contains_key(&id) || !scene_mesh_awaits_its_asset(scene_state, &id) {
        return id;
    }
    "box".to_string()
}

pub fn append_box_wireframe(lines: &mut Vec<LineVertex3d>, origin: [f64; 3], orientation: [f64; 4], scale: [f64; 3], color: [f32; 4]) {
    let corners = [[-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [-0.5, 0.5, -0.5], [-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]];
    let model = Instance3d::model_from_trs([origin[0] as f32, origin[1] as f32, origin[2] as f32], [orientation[0] as f32, orientation[1] as f32, orientation[2] as f32, orientation[3] as f32], [scale[0] as f32, scale[1] as f32, scale[2] as f32]);
    let world_corners: Vec<[f32; 3]> = corners.iter().map(|corner| model.transform_point(Vec3::new(corner[0], corner[1], corner[2])).to_array()).collect();
    let edges = [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)];
    for (a, b) in edges {
        lines.push(LineVertex3d { position: world_corners[a], color });
        lines.push(LineVertex3d { position: world_corners[b], color });
    }
}

//! 🌪️ World3d vortex arrows, terrain sync and placeholder mesh steps.

use super::*;

/// 🌀️ Selects the vortex pointer lane for brush tools and vertex selection on a vortex scene.
pub fn world3d_vortex_pointer_mode(utility: &str, granularity: &str, has_vortices: bool) -> bool {
    utility == "brush" || (utility == "select" && granularity == "vertex" && has_vortices)
}

//#region PlaceholderMeshAuthority
//#region Terrain
//#region VortexArrow
const VORTEX_ARROW_SHAFT_MESH: &str = "cylinder";

const VORTEX_ARROW_HEAD_MESH: &str = "cone";

pub struct VortexArrowLayout {
    point_radius: f32,
    shaft_radius: f32,
    shaft_length: f32,
    head_length: f32,
    shaft_center: [f32; 3],
    head_base: [f32; 3],
    pub rotation: [f32; 4],
}

fn quat_normalize_f32(quat: [f32; 4]) -> [f32; 4] {
    let len = (quat[0] * quat[0] + quat[1] * quat[1] + quat[2] * quat[2] + quat[3] * quat[3]).sqrt();
    if len < 1e-9 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        [quat[0] / len, quat[1] / len, quat[2] / len, quat[3] / len]
    }
}

fn quat_from_unit_vectors(from: Vec3, to: Vec3) -> [f32; 4] {
    let from = from.normalize();
    let to = to.normalize();
    let r = from.dot(to) + 1.0;
    let quat = if r < 0.000_001 {
        if from.x.abs() > from.z.abs() {
            [-from.y, from.x, 0.0, r]
        } else {
            [0.0, -from.z, from.y, r]
        }
    } else {
        let cross = from.cross(to);
        [cross.x, cross.y, cross.z, r]
    };
    quat_normalize_f32(quat)
}

fn vortex_unit_direction(direction: Option<[f64; 3]>) -> Vec3 {
    let dir = direction.map_or(Vec3::new(0.0, 0.0, -1.0), |value| Vec3::new(value[0] as f32, value[1] as f32, value[2] as f32));
    if dir.dot(dir) < 1e-12 {
        Vec3::new(0.0, 0.0, -1.0)
    } else {
        dir.normalize()
    }
}

fn vortex_arrow_layout(position: [f64; 3], direction: Option<[f64; 3]>, radius: f32, display_direction: Option<&str>) -> VortexArrowLayout {
    let dir = vortex_unit_direction(direction);
    let pos = Vec3::new(position[0] as f32, position[1] as f32, position[2] as f32);
    let arrow_length = radius;
    let head_length = radius * 0.28;
    let shaft_length = (arrow_length - head_length).max(radius * 0.2);
    let shaft_radius = radius * 0.055;
    let point_radius = radius * 0.18;
    let outward = !display_direction.is_some_and(|mode| mode == "inwards");
    let rotation = quat_from_unit_vectors(Vec3::new(0.0, 1.0, 0.0), dir);
    let (shaft_center, head_base) = if outward { (pos.add(dir.scale(shaft_length * 0.5)), pos.add(dir.scale(shaft_length))) } else { (pos.sub(dir.scale(head_length + shaft_length * 0.5)), pos.sub(dir.scale(head_length))) };
    VortexArrowLayout { point_radius, shaft_radius, shaft_length, head_length, shaft_center: shaft_center.to_array(), head_base: head_base.to_array(), rotation }
}

fn ensure_primitive_mesh(session_state: &mut WorldSessionState, authority_state: &mut WorldAuthorityState, retirement_state: &mut WorldRetirementState, scene_state: &mut WorldSceneState, mesh_key: &str) {
    if scene_state.meshes.contains_key(mesh_key) {
        return;
    }
    begin_world_placeholder_mesh(session_state, authority_state, retirement_state, scene_state, mesh_key, WorldPlaceholderKind::resolve(mesh_key));
}

pub fn append_vortex_arrow_draws(session_state: &mut WorldSessionState, selection_state: &mut WorldSelectionState, authority_state: &mut WorldAuthorityState, retirement_state: &mut WorldRetirementState, scene_state: &mut WorldSceneState, gpu: &mut World3dBuildContext, extra_draws: &mut Vec<SceneDraw3d>) {
    if scene_state.vortices.is_empty() {
        return;
    }
    let mut point_instances = Vec::new();
    let mut shaft_instances = Vec::new();
    let mut head_instances = Vec::new();
    for vortex in &scene_state.vortices {
        let position = vortex.position.unwrap_or([0.0, 0.0, 0.0]);
        let radius = vortex.radius.unwrap_or(0.36) as f32;
        let layout = vortex_arrow_layout(position, vortex.direction, radius, vortex.display_direction.as_deref());
        let color = parse_color(vortex.color.as_deref().unwrap_or("#38bdf8"));
        let hovered = selection_state.hovered_vortex_id.as_deref() == Some(vortex.full_id.as_str());
        let id = vortex.full_id.clone();
        point_instances.push(Instance3d { component_source: None,
            id: format!("{id}:point"),
            model: Instance3d::model_from_trs([position[0] as f32, position[1] as f32, position[2] as f32], [0.0, 0.0, 0.0, 1.0], [layout.point_radius, layout.point_radius, layout.point_radius]),
            color,
            selected: false,
            hovered,
         material: Default::default() });
        shaft_instances.push(Instance3d { component_source: None,
            id: format!("{id}:shaft"),
            model: Instance3d::model_from_trs(layout.shaft_center, layout.rotation, [layout.shaft_radius * 2.0, layout.shaft_length, layout.shaft_radius * 2.0]),
            color,
            selected: false,
            hovered,
         material: Default::default() });
        head_instances.push(Instance3d { component_source: None, id: format!("{id}:head"), model: Instance3d::model_from_trs(layout.head_base, layout.rotation, [layout.shaft_radius * 3.6, layout.head_length, layout.shaft_radius * 3.6]), color, selected: false, hovered , material: Default::default() });
    }
    ensure_primitive_mesh(session_state, authority_state, retirement_state, scene_state, "vortex-marker");
    ensure_primitive_mesh(session_state, authority_state, retirement_state, scene_state, VORTEX_ARROW_SHAFT_MESH);
    ensure_primitive_mesh(session_state, authority_state, retirement_state, scene_state, VORTEX_ARROW_HEAD_MESH);
    for (mesh_key, instances) in [("vortex-marker", point_instances), (VORTEX_ARROW_SHAFT_MESH, shaft_instances), (VORTEX_ARROW_HEAD_MESH, head_instances)] {
        let mesh_version = live_world3d_mesh_version(scene_state, mesh_key);
        if let Some(mesh) = scene_state.meshes.get(mesh_key).copied() {
            gpu.ensure_mesh(mesh_key, mesh_version, mesh);
            extra_draws.push(SceneDraw3d { mesh_key: mesh_key.into(), mesh_version, instances, shadow_role: Default::default() });
        }
    }
}
//#endregion VortexArrow

#[cfg(any(test, feature = "testkit"))]
pub fn pick_vortex_at(session_state: &WorldSessionState, camera_state: &WorldCameraState, scene_state: &WorldSceneState, x: f32, y: f32, _inner: Rect) -> Option<String> {
    let (local_x, local_y, viewport) = pointer_in_pick_rect(session_state, x, y)?;
    let camera = camera_state.orbit.to_camera();
    let aspect = (viewport.w / viewport.h.max(1.0)).max(0.1);
    let (origin, dir) = ui_scene::math::projection_spec_ray_from_screen(&camera, camera_state.projection_spec, local_x, local_y, viewport.w, viewport.h);
    let mut best: Option<(f32, String)> = None;
    for vortex in &scene_state.vortices {
        let position = vortex.position.unwrap_or([0.0, 0.0, 0.0]);
        let radius = vortex.radius.unwrap_or(0.36) as f32;
        let center = Vec3::new(position[0] as f32, position[1] as f32, position[2] as f32);
        let min = [center.x - radius, center.y - radius, center.z - radius];
        let max = [center.x + radius, center.y + radius, center.z + radius];
        if let Some(distance) = ray_aabb_slab(origin, dir, min, max) {
            if best.as_ref().is_none_or(|(best_distance, _)| distance < *best_distance) {
                best = Some((distance, vortex.full_id.clone()));
            }
        }
    }
    best.map(|(_, id)| id)
}

/// 🖼️ Ray-vs-quad hit test against visible reference-image planes, returning the closest hit
/// reference's authored `id`. References are flat rectangles lying in the local XY plane (normal +Z,
/// width along X, height along Y) centered at `origin` — matching this renderer's Z-up convention.
#[cfg(any(test, feature = "testkit"))]
pub(super) fn pick_reference_at(session_state: &WorldSessionState, camera_state: &WorldCameraState, scene_state: &WorldSceneState, x: f32, y: f32, _inner: Rect) -> Option<String> {
    let (local_x, local_y, viewport) = pointer_in_pick_rect(session_state, x, y)?;
    let camera = camera_state.orbit.to_camera();
    let aspect = (viewport.w / viewport.h.max(1.0)).max(0.1);
    let (origin, dir) = ui_scene::math::projection_spec_ray_from_screen(&camera, camera_state.projection_spec, local_x, local_y, viewport.w, viewport.h);
    let plane_normal = Vec3::new(0.0, 0.0, 1.0);
    let mut best: Option<(f32, String)> = None;
    for reference in &scene_state.references {
        if reference.hidden.unwrap_or(false) || reference.locked.unwrap_or(false) {
            continue;
        }
        let Some(url) = reference.url.as_deref() else {
            continue;
        };
        let plane_position = reference.origin.unwrap_or([0.0, 0.0, 0.0]);
        let plane_origin = Vec3::new(plane_position[0] as f32, plane_position[1] as f32, plane_position[2] as f32);
        let width = world_reference_width(reference);
        let image_aspect = reference_image_aspect(scene_state, url);
        let height = width / image_aspect.max(0.01);
        let Some(hit) = ray_plane_point(origin, dir, plane_origin, plane_normal) else {
            continue;
        };
        let offset = hit.sub(plane_origin);
        if offset.x.abs() > width * 0.5 || offset.y.abs() > height * 0.5 {
            continue;
        }
        let distance = origin.sub(hit).length();
        if best.as_ref().is_none_or(|(best_distance, _)| distance < *best_distance) {
            best = Some((distance, reference.id.as_deref().unwrap_or(url).to_string()));
        }
    }
    best.map(|(_, id)| id)
}

#[cfg(any(test, feature = "testkit"))]
pub(super) fn update_dragged_instance_position(scene_state: &mut WorldSceneState, object_id: &str, position: [f32; 3]) {
    for draw in &mut scene_state.draws {
        for instance in &mut draw.instances {
            if instance.id == object_id {
                instance.model.cols[3] = [position[0], position[1], position[2], 1.0];
            }
        }
    }
}

pub fn step_world3d_terrain(session_state: &mut WorldSessionState, interaction_state: &mut WorldInteractionState, authority_state: &mut WorldAuthorityState, scene_state: &mut WorldSceneState, terrain_state: &mut WorldTerrainState,grant:semio_framework_value::retained_clone::RetainedCloneGrant,context:&mut semio_framework_job::StepContext<'_>)->WorldTerrainMeshProgress {
    if context.is_cancelled() {if let Some(cursor)=terrain_state.terrain_build.as_mut(){cursor.faulted=Some(WorldDynamicFault::Canceled);}scene_state.dynamic_fault=Some(WorldDynamicFault::Canceled);return WorldTerrainMeshProgress{step:WorldTerrainMeshPublicationStep::Pending,ownership:Default::default()};}
    if scene_state.dynamic_fault==Some(WorldDynamicFault::Canceled) {return step_world3d_terrain_retirement(session_state, terrain_state,grant,context);}
    let mut result=WorldTerrainMeshProgress{step:WorldTerrainMeshPublicationStep::Idle,ownership:Default::default()};
    if context.should_yield() || grant.maximum_items==0 {result.step=WorldTerrainMeshPublicationStep::Pending;return result;}
    if terrain_state.terrain_build.is_none() && terrain_state.terrain_pending.is_some() {
        match begin_world_terrain_pending(session_state, terrain_state,grant,context.is_cancelled()) {
            Ok(progress)=>{context.set_stage("terrainMeshAdmission");context.consume_fuel(1);result.step=WorldTerrainMeshPublicationStep::Pending;result.ownership=progress;return result;}
            Err(fault)=>{result.step=WorldTerrainMeshPublicationStep::Fault(fault);return result;}
        }
    }
    let Some(mut cursor)=terrain_state.terrain_build.take() else{return result};
    if terrain_state.terrain_style_pending() || cursor.terrain_revision != terrain_state.terrain_revision || !terrain_state.terrain_visible_tiles.contains(&(cursor.z,cursor.x,cursor.y)) {
        cursor.faulted = Some(WorldDynamicFault::Canceled);
    } else if scene_state.dynamic_blocked_mesh.is_some() || scene_state.dynamic_mesh_close.is_some() {
        terrain_state.terrain_build = Some(cursor);
        result.step = WorldTerrainMeshPublicationStep::Pending;
        return result;
    }
    match cursor.step(terrain_state.terrain_revision,terrain_state.terrain_revision,grant,context) {
        Ok((step,progress))=>{
            result.ownership=progress;
            match step {
                WorldTerrainMeshStep::Pending=>{terrain_state.terrain_build=Some(cursor);result.step=WorldTerrainMeshPublicationStep::Pending;}
                WorldTerrainMeshStep::Ready(key,lease)=>{
                    if let Err(rejected)=publish_world3d_mesh_lease(interaction_state, scene_state,key,lease) {
                        cursor.faulted=Some(rejected.fault);retain_rejected_world_mesh(session_state, authority_state, scene_state,rejected);
                    }
                    terrain_state.terrain_build=Some(cursor);result.step=WorldTerrainMeshPublicationStep::Pending;
                }
                WorldTerrainMeshStep::Complete(tile)=>{terrain_state.terrain_built_tiles.insert(tile);result.step=WorldTerrainMeshPublicationStep::Complete;}
                WorldTerrainMeshStep::Fault(WorldDynamicFault::Canceled)=>{}
                WorldTerrainMeshStep::Fault(fault)=>{mark_world_dynamic_fault(session_state, authority_state, scene_state,fault);result.step=WorldTerrainMeshPublicationStep::Fault(fault);}
            }
        }
        Err(fault)=>{terrain_state.terrain_build=Some(cursor);result.step=WorldTerrainMeshPublicationStep::Fault(fault);}
    }
    result
}

/// 🏔️ GPU-free half of `sync_terrain`: asks `TerrainSessionCore` which DEM tiles are visible for
/// the current camera, evicts (CPU-side) tiles that scrolled out of view, admits byte-fetches for
/// tiles not yet uploaded (see `reserve_terrain_tile_fetch`), and builds/caches one vertex-coloured
/// mesh per tile whose elevation data is already available. Returns the tiles to draw this frame
/// plus the mesh keys the caller must evict from the GPU.
pub fn sync_terrain_state(session_state: &mut WorldSessionState, authority_state: &mut WorldAuthorityState, scene_state: &mut WorldSceneState, terrain_state: &mut WorldTerrainState, assets_state: &mut WorldAssetsState, camera: &Camera3d) -> (Vec<TerrainTileDraw>, Vec<String>) {
    let Some((tile_url_template, min_zoom, max_zoom)) = terrain_state.tile_source() else {
        return (Vec::new(), Vec::new());
    };
    let tile_url_template = tile_url_template.to_owned();
    let camera_json = json!({
        "position": [camera.position.x as f64, camera.position.y as f64, camera.position.z as f64],
        "target": [camera.target.x as f64, camera.target.y as f64, camera.target.z as f64],
        "minZoom": min_zoom,
        "maxZoom": max_zoom,
    })
    .to_string();
    let visible_json = terrain_state.terrain_session.visible_terrain_tiles_json(&camera_json);
    let visible_rows: Vec<TerrainVisibleTileRow> = serde_json::from_str(&visible_json).unwrap_or_default();
    let visible_set: HashSet<(u32, u32, u32)> = visible_rows.iter().map(|row| (row.z, row.x, row.y)).collect();

    let stale: Vec<(u32, u32, u32)> = terrain_state.terrain_visible_tiles.iter().copied().filter(|key| !visible_set.contains(key)).collect();
    let mut evicted_mesh_keys = Vec::new();
    for (z, x, y) in stale {
        let mesh_key = terrain_tile_mesh_key(&session_state.surface_id, z, x, y);
        if scene_state.meshes.contains_key(&mesh_key) && !retire_world_mesh(scene_state, &mesh_key) {
            continue;
        }
        terrain_state.forget_tile((z, x, y));
        terrain_state.terrain_visible_tiles.remove(&(z, x, y));
        evicted_mesh_keys.push(mesh_key);
    }
    terrain_state.pending_terrain_tile_urls.retain(|_, tile| visible_set.contains(tile));
    terrain_state.terrain_tile_misses.retain(|tile| visible_set.contains(tile));
    terrain_state.terrain_visible_tiles.extend(visible_set);

    let mut tile_draws = Vec::new();
    for TerrainVisibleTileRow { z, x, y } in visible_rows {
        if !terrain_family_visible(terrain_state, (z, x, y)) {
            if !terrain_state.terrain_session.has_elevation_tile(z, x, y) {
                reserve_terrain_tile_fetch(session_state, terrain_state, assets_state, &tile_url_template, (z, x, y));
            } else if terrain_state.terrain_build.is_none() && terrain_state.terrain_pending.is_none() && scene_state.dynamic_mesh_close.is_none() && scene_state.dynamic_blocked_mesh.is_none() && session_state.snapshot_fault.is_none() {
                if let Some(mesh) = terrain_state.terrain_session.terrain_tile_mesh(z, x, y) {
                    let mesh_payload = TerrainTileMeshPayload { colors: terrain_state.terrain_paint().vertex_colours(&mesh), positions: mesh.positions, normals: mesh.normals, indices: mesh.indices };
                    let next = scene_state.placeholder_generation.checked_add(1);
                    if let Some(next) = next {
                        scene_state.placeholder_generation=next;
                        terrain_state.terrain_pending=Some(((z,x,y),mesh_payload,next,terrain_state.terrain_revision,terrain_state.terrain_revision));
                    } else {
                        mark_world_dynamic_fault(session_state, authority_state, scene_state, WorldDynamicFault::StaleToken);
                    }
                }
            }
            continue;
        }
        let mesh_key = terrain_tile_mesh_key(&session_state.surface_id, z, x, y);
        if !scene_state.meshes.contains_key(&mesh_key) {
            continue;
        }
        let mesh_version = live_world3d_mesh_version(scene_state, &mesh_key);
        tile_draws.push(TerrainTileDraw { tile: (z, x, y), mesh_key, mesh_version });
    }
    (tile_draws, evicted_mesh_keys)
}

/// 🏔️ Per-frame terrain sync entry point used by `render_world_3d` — see `sync_terrain_state` for
/// the (unit-testable) tile-visibility/meshing/fetch-admission logic this wraps with GPU upload and
/// eviction calls.
pub fn sync_terrain(session_state: &mut WorldSessionState, authority_state: &mut WorldAuthorityState, scene_state: &mut WorldSceneState, terrain_state: &mut WorldTerrainState, assets_state: &mut WorldAssetsState, gpu: &mut World3dBuildContext, camera: &Camera3d, viewport: Rect, lines: &mut Vec<LineVertex3d>) -> Vec<SceneDraw3d> {
    let (tile_draws, evicted_mesh_keys) = sync_terrain_state(session_state, authority_state, scene_state, terrain_state, assets_state, camera);
    for key in evicted_mesh_keys {
        gpu.evict_mesh(&key);
    }
    let mut overlay_build_available = true;
    tile_draws
        .into_iter()
        .filter_map(|tile| {
            let mesh = scene_state.meshes.get(&tile.mesh_key)?;
            gpu.ensure_mesh(&tile.mesh_key, tile.mesh_version, *mesh);
            if gpu.has_mesh_request(&tile.mesh_key, tile.mesh_version) {
                let needs_build = terrain_state.overlay_tile_needs_build(tile.tile);
                if needs_build && !overlay_build_available {
                    gpu.request_cursor_wake();
                } else {
                    overlay_build_available &= !needs_build;
                    append_terrain_overlay_lines(terrain_state, tile.tile, camera, viewport, lines);
                }
            }
            Some(SceneDraw3d {
                mesh_key: tile.mesh_key.clone(),
                mesh_version: tile.mesh_version,
                instances: vec![Instance3d { component_source: None, id: format!("terrain-{}", tile.mesh_key), model: Mat4::identity(), color: [1.0, 1.0, 1.0, 1.0], selected: false, hovered: false, material: Default::default() }],
                shadow_role: Default::default(),
            })
        })
        .collect()
}

/// ⭕️ Appends the brush footprint under the pointer.
pub fn append_terrain_brush_outline(session: &WorldSessionState, camera: &WorldCameraState, terrain: &WorldTerrainState, [x, y]: [f32; 2], lines: &mut Vec<LineVertex3d>) {
    if terrain.terrain_brush().is_none() {
        return;
    }
    let Some((x, y, viewport)) = pointer_in_pick_rect(session, x, y) else { return };
    let (origin, direction) = ui_scene::math::projection_spec_ray_from_screen(&camera.orbit.to_camera(), camera.projection_spec, x, y, viewport.w, viewport.h);
    let color = [srgb_byte_to_linear(0xff), srgb_byte_to_linear(0x33), srgb_byte_to_linear(0x99), 1.0];
    for path in terrain.terrain_brush_outline(origin.to_array().map(f64::from), direction.to_array().map(f64::from)) {
        lines.extend(path.windows(2).flatten().map(|&position| LineVertex3d { position, color }));
    }
}

//#endregion Terrain

pub fn begin_world_placeholder_mesh(session_state: &mut WorldSessionState, authority_state: &mut WorldAuthorityState, retirement_state: &mut WorldRetirementState, scene_state: &mut WorldSceneState, key: &str, kind: WorldPlaceholderKind) {
    if scene_state.meshes.contains_key(key) || scene_state.placeholder_build.is_some() || retirement_state.dynamic_retirement.is_some() {
        return;
    }
    scene_state.placeholder_generation = scene_state.placeholder_generation.wrapping_add(1).max(1);
    match WorldPlaceholderMeshCursor::new(key, kind, scene_state.placeholder_generation, session_state.interaction_revision) {
        Ok(cursor) => scene_state.placeholder_build = Some(cursor),
        Err(_) => mark_world_dynamic_fault(session_state, authority_state, scene_state, WorldDynamicFault::ByteCapacity),
    }
}

pub fn step_world_placeholder_mesh(session_state: &mut WorldSessionState, interaction_state: &mut WorldInteractionState, authority_state: &mut WorldAuthorityState, scene_state: &mut WorldSceneState, effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) {
    let Some(mut cursor) = scene_state.placeholder_build.take() else { return };
    match cursor.step(effect) {
        WorldPlaceholderMeshStep::Pending => scene_state.placeholder_build = Some(cursor),
        WorldPlaceholderMeshStep::Ready(key,lease,appearance) => {if let Some(appearance)=appearance {let asset=World3dMeshAsset{mesh:lease,appearance};if let Err(rejected)=publish_world3d_inline_asset(interaction_state, scene_state,key,asset){cursor.owner=WorldPlaceholderOwner::Ready(rejected.value.mesh);cursor.appearance=Some(rejected.value.appearance);cursor.faulted=true;scene_state.placeholder_build=Some(cursor);mark_world_dynamic_fault(session_state, authority_state, scene_state,rejected.fault);}}else{store_mesh(session_state, interaction_state, authority_state, scene_state,key,lease)}},
        WorldPlaceholderMeshStep::Fault => mark_world_dynamic_fault(session_state, authority_state, scene_state, WorldDynamicFault::Closing),
    }
}
//#endregion PlaceholderMeshAuthority

//! 🗺️ Tiled map host, tile fetch and interaction.
//!
//! Tiled map tile fetch reservation, the map host accessors, camera and pointer interaction.

use semio_renderer_wgpu_engine_registry::engine_surface_registry::{
    engine_surface_wire_id, MapSyncCache, ENGINE_SURFACES, MAP_TILE_ASSET_FAULT,
};
use crate::element_contracts::{ScenePointerTarget, WorkerCell};
use std::collections::HashMap;
use infinite_world::world::{WorldAssetFault, WorldAssetMetadataId, WorldAssetRequestKind};
use semio_framework_surface::tiled_map::{map_credits, map_legend_text, map_scale_text, tiles as map_tiles, MapEditInput, MapEditKey, MapEditOutcome, MapHost, MapInteractionIntent, MapTileStatus, MapTool};
use serde_json::Value;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;

//#region TiledMap

/// 🩹️ Where a map surface stands after render-device losses: drawing, re-attached once after a loss, or given up until the user retries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MapRendererState {
    #[default]
    Running,
    Reattached,
    Unavailable,
}

/// 🩹️ The recovery record of one map surface — the port of `useMapRenderEffects`' `usingCanvas2d` flag and `recoveryCamera`: a first loss re-attaches the same host with its camera, a loss after that (or any failed re-attach) gives up with the live camera kept, and a retry rebuilds the host at that camera.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapRecovery {
    pub state: MapRendererState,
    pub camera: Option<[f64; 3]>,
}

impl MapRecovery {
    pub fn lost(&mut self, live_camera: Option<[f64; 3]>) -> MapRendererState {
        self.state = match self.state {
            MapRendererState::Running => MapRendererState::Reattached,
            MapRendererState::Reattached | MapRendererState::Unavailable => {
                self.camera = live_camera.or(self.camera);
                MapRendererState::Unavailable
            }
        };
        self.state
    }

    pub fn retry(&mut self) -> Option<[f64; 3]> {
        (self.state == MapRendererState::Unavailable).then(|| {
            self.state = MapRendererState::Running;
            self.camera.unwrap_or_default()
        })
    }
}

static MAP_RECOVERY: WorkerCell<HashMap<String, MapRecovery>> = WorkerCell::new(Default::default);

/// 🩹️ The render device behind a map surface was lost: re-attaches the host once (tiles re-requested, camera kept), else drops the host, keeping its live camera for [`retry_tiled_map`].
pub fn tiled_map_device_lost(surface_id: &str) -> MapRendererState {
    let live = with_map_host(surface_id, MapHost::camera);
    let state = MAP_RECOVERY.with(|cell| cell.borrow_mut().entry(surface_id.to_string()).or_default().lost(live));
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let Some(entry) = map.get_mut(surface_id) else { return };
        match state {
            MapRendererState::Unavailable => {
                entry.map_host = None;
                entry.map_sync_cache = MapSyncCache::default();
                entry.map_interaction_owner = None;
            }
            _ => {
                entry.map_sync_cache.tile_pending.clear();
                entry.map_sync_cache.tile_misses.clear();
                entry.map_sync_cache.raster_tiles_revision = None;
                entry.map_sync_cache.vector_tiles_revision = None;
            }
        }
        entry.scene_revision = entry.scene_revision.wrapping_add(1);
    });
    state
}

/// 🩹️ Whether the surface gave up after losses and shows its unavailable notice with a retry control.
pub fn tiled_map_unavailable(surface_id: &str) -> bool {
    MAP_RECOVERY.with(|cell| cell.borrow().get(surface_id).is_some_and(|record| record.state == MapRendererState::Unavailable))
}

/// 🔁️ The retry control: leaves the unavailable state; the next scene sync rebuilds the host and restores the camera kept at the loss. `true` when a retry was pending.
pub fn retry_tiled_map(surface_id: &str) -> bool {
    let retried = MAP_RECOVERY.with(|cell| cell.borrow_mut().get_mut(surface_id).and_then(MapRecovery::retry)).is_some();
    if retried {
        MAP_NOTICE.with(|cell| cell.borrow_mut().remove(surface_id));
        ENGINE_SURFACES.with(|cell| {
            if let Some(entry) = cell.borrow_mut().get_mut(surface_id) {
                entry.scene_revision = entry.scene_revision.wrapping_add(1);
            }
        });
    }
    retried
}

/// 🩹️ The painted "Canvas unavailable" notice of one given-up map: the localized texts and the two rects the paint, the pointer route and the accessibility projection share.
#[derive(Clone, Debug, PartialEq)]
pub struct MapUnavailableNotice {
    pub message: String,
    pub retry_label: String,
    pub message_rect: Rect,
    pub retry_rect: Rect,
}

static MAP_NOTICE: WorkerCell<HashMap<String, MapUnavailableNotice>> = WorkerCell::new(Default::default);

/// 📐️ React's centred column (`flex-col items-center justify-center gap-2`): the message line over the retry button, the pair centred in `bounds`, each centred horizontally.
pub fn map_unavailable_layout(bounds: Rect, message_size: (f32, f32), retry_width: f32, control_height: f32, gap: f32) -> (Rect, Rect) {
    let top = bounds.y + (bounds.h - (message_size.1 + gap + control_height)) * 0.5;
    let retry_width = retry_width.min(bounds.w);
    (Rect::new(bounds.x + (bounds.w - message_size.0) * 0.5, top, message_size.0, message_size.1), Rect::new(bounds.x + (bounds.w - retry_width) * 0.5, top + message_size.1 + gap, retry_width, control_height))
}

/// 🖌️ Records the notice the latest paint drew for `surface_id`.
pub fn stage_map_unavailable_notice(surface_id: &str, notice: MapUnavailableNotice) {
    MAP_NOTICE.with(|cell| cell.borrow_mut().insert(surface_id.to_string(), notice));
}

/// ♿️ The notice currently painted for a given-up map, `None` while it draws normally.
pub fn map_unavailable_notice(surface_id: &str) -> Option<MapUnavailableNotice> {
    if !tiled_map_unavailable(surface_id) {
        return None;
    }
    MAP_NOTICE.with(|cell| cell.borrow().get(surface_id).cloned())
}

/// 🔁️ Whether a pointer or accessibility activation at `(x, y)` lands on the painted Retry button of `surface_id`.
pub fn map_retry_contains(surface_id: &str, x: f32, y: f32) -> bool {
    map_unavailable_notice(surface_id).is_some_and(|notice| notice.retry_rect.contains(x, y))
}

/// 🎥️ The camera a rebuilt host takes over once, instead of the last published scene camera.
pub fn take_map_recovery_camera(surface_id: &str) -> Option<[f64; 3]> {
    MAP_RECOVERY.with(|cell| cell.borrow_mut().get_mut(surface_id).and_then(|record| record.camera.take()))
}

pub fn take_map_tile_asset_fault() -> Option<WorldAssetFault> {
    MAP_TILE_ASSET_FAULT.with(|cell| cell.borrow_mut().take())
}

/// 🗺️🔗️ `"{z}/{x}/{y}"` substituted into a tile URL template — React's own
/// `urlTemplate.replace("{z}", …)` chain in `MapRenderer.uploadTileRow`.
pub fn map_tile_url(template: &str, z: u32, x: u32, y: u32) -> String {
    template.replace("{z}", &z.to_string()).replace("{x}", &x.to_string()).replace("{y}", &y.to_string())
}

/// 🗺️📡️ Admits ONE visible-but-unheld tile into the bounded renderer-asset pipeline as
/// `WorldAssetRequestKind::MapTile`. The renderer host drains the shared lane
/// (`take_renderer_asset_step`) and hands the bytes back through [`apply_map_tile_bytes`], which is
/// where `MapHost::upload_tile`/`upload_vector_tile` is finally called — the twin of React's
/// `fetch(url)` + `session.uploadTile(...)` pair.
///
/// Back-pressure is not a fault: a full request table leaves the tile un-pended so the next frame
/// re-offers it. Only a structural refusal records a miss.
///
/// @see `🧱️elements/🧭️TiledMapHost/🟦️.tsx` — `MapRenderer.uploadTileRow`
fn reserve_map_tile_fetch(surface: WorldAssetMetadataId, cache: &mut MapSyncCache, held: bool, template: &str, vector: bool, (z, x, y): (u32, u32, u32)) {
    let slot = (vector, z, x, y);
    if held || template.is_empty() || cache.tile_pending.contains(&slot) || cache.tile_misses.contains(&slot) {
        return;
    }
    let Ok(key) = WorldAssetMetadataId::try_from_str(&map_tiles::tile_key(z, x, y)) else {
        cache.tile_misses.insert(slot);
        return;
    };
    let url = map_tile_url(template, z, x, y);
    match crate::asset_authority::reserve_renderer_asset_request(WorldAssetRequestKind::MapTile { surface, key, vector, z, x, y }, &url) {
        Ok(_) => {
            cache.tile_pending.insert(slot);
        }
        Err(WorldAssetFault::ItemCapacity | WorldAssetFault::ByteCapacity | WorldAssetFault::Closing | WorldAssetFault::Stale) => {}
        Err(fault) => {
            cache.tile_misses.insert(slot);
            MAP_TILE_ASSET_FAULT.with(|cell| *cell.borrow_mut() = Some(fault));
        }
    }
}

/// 🗺️📡️ Offers every tile of the live raster and vector visible ranges, obeying the host's own
/// render mode (`image`/`vector`/`combined`) exactly as React's `needsRasterTiles`/
/// `needsVectorTiles` gates do, and clearing a lane's miss set when that lane's visible-range
/// revision changes (React's `refreshRasterTiles`/`refreshVectorTiles` do the same).
pub fn reserve_map_tile_fetches(surface_id: &str, host: &MapHost, cache: &mut MapSyncCache, map: &semio_ui_declaration::ui::TiledMapScene) {
    let Ok(surface) = WorldAssetMetadataId::try_from_str(surface_id) else { return };
    let mode = host.render_mode_str();
    if matches!(mode, "image" | "combined") {
        let revision = host.visible_tiles_revision();
        if cache.raster_tiles_revision != Some(revision) {
            cache.raster_tiles_revision = Some(revision);
            cache.tile_misses.retain(|(vector, ..)| *vector);
        }
        let mut cursor = host.visible_raster_tile_cursor();
        while let Some(tile) = cursor.peek() {
            let held = host.has_tile(&map_tiles::tile_key(tile.z, tile.x, tile.y));
            reserve_map_tile_fetch(surface, cache, held, &map.tile_url_template, false, (tile.z, tile.x, tile.y));
            cursor.advance();
        }
    }
    if !matches!(mode, "vector" | "combined") {
        return;
    }
    let revision = host.visible_vector_tiles_revision();
    if cache.vector_tiles_revision != Some(revision) {
        cache.vector_tiles_revision = Some(revision);
        cache.tile_misses.retain(|(vector, ..)| !*vector);
    }
    let Some(mut cursor) = host.visible_vector_tile_cursor() else { return };
    while let Some(tile) = cursor.peek() {
        let held = host.has_vector_tile(&map_tiles::tile_key(tile.z, tile.x, tile.y));
        reserve_map_tile_fetch(surface, cache, held, &map.vector_tile_url_template, true, (tile.z, tile.x, tile.y));
        cursor.advance();
    }
}

/// 🗺️📥️ Hands one fetched tile to the surface's `MapHost` and clears its pending slot — the wgpu
/// twin of `session.uploadTile`/`uploadVectorTile`. Bytes the host refuses record a miss, so the
/// tile is not re-requested until its lane's visible range changes.
pub fn apply_map_tile_bytes(kind: WorldAssetRequestKind, bytes: &[u8]) {
    let WorldAssetRequestKind::MapTile { surface, key: _, vector, z, x, y } = kind else { return };
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let Some(entry) = map.get_mut(surface.as_str()) else {
            return;
        };
        let slot = (vector, z, x, y);
        entry.map_sync_cache.tile_pending.remove(&slot);
        let Some(host) = entry.map_host.as_mut() else {
            return;
        };
        let refused = bytes.is_empty() || if vector { host.upload_vector_tile(z, x, y, bytes) } else { host.upload_tile(z, x, y, bytes) }.is_err();
        if refused {
            entry.map_sync_cache.tile_misses.insert(slot);
        }
        entry.scene_revision = entry.scene_revision.wrapping_add(1);
    });
}

/// ⏳️ How many visible tiles of the drawn lanes are in place, wanted and given up.
pub fn map_tile_status(surface_id: &str) -> MapTileStatus {
    ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let mut status = MapTileStatus::default();
        let Some(entry) = map.get(surface_id) else { return status };
        let Some(host) = entry.map_host.as_ref() else { return status };
        let mode = host.render_mode_str();
        let raster = matches!(mode, "image" | "combined").then(|| (false, host.visible_raster_tile_cursor()));
        let vector = matches!(mode, "vector" | "combined").then(|| host.visible_vector_tile_cursor()).flatten().map(|cursor| (true, cursor));
        for (vector, mut cursor) in raster.into_iter().chain(vector) {
            while let Some(tile) = cursor.peek() {
                let key = map_tiles::tile_key(tile.z, tile.x, tile.y);
                status.total += 1;
                if if vector { host.has_vector_tile(&key) } else { host.has_tile(&key) } {
                    status.done += 1;
                } else if entry.map_sync_cache.tile_misses.contains(&(vector, tile.z, tile.x, tile.y)) {
                    status.failed += 1;
                }
                cursor.advance();
            }
        }
        status
    })
}

/// 🔁️ Forgets every given-up tile so the next scene sync asks for it again; `true` when there was one.
pub fn retry_map_tiles(surface_id: &str) -> bool {
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let Some(entry) = map.get_mut(surface_id).filter(|entry| !entry.map_sync_cache.tile_misses.is_empty()) else { return false };
        entry.map_sync_cache.tile_misses.clear();
        entry.scene_revision = entry.scene_revision.wrapping_add(1);
        true
    })
}

/// 🎭️ What one painted chrome element is to assistive technology.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapChromeRole {
    Status,
    Text,
    Button,
    Link,
}

/// ♿️ One painted chrome element: its key part, role, localized name, attribution URL and painted rect.
#[derive(Clone, Debug, PartialEq)]
pub struct MapChromeNode {
    pub part: String,
    pub role: MapChromeRole,
    pub label: String,
    pub url: Option<&'static str>,
    pub rect: Rect,
}

static MAP_CHROME_NODES: WorkerCell<HashMap<String, Vec<MapChromeNode>>> = WorkerCell::new(Default::default);
static MAP_OPEN_URL: WorkerCell<Option<&'static str>> = WorkerCell::new(Default::default);

/// 🖌️ Records the chrome elements the latest paint drew for `surface_id`.
pub fn stage_map_chrome_nodes(surface_id: &str, nodes: Vec<MapChromeNode>) {
    MAP_CHROME_NODES.with(|cell| {
        if nodes.is_empty() {
            cell.borrow_mut().remove(surface_id);
        } else {
            cell.borrow_mut().insert(surface_id.to_string(), nodes);
        }
    });
}

/// ♿️ The chrome elements currently painted over a drawing map, none once it gave up.
pub fn map_chrome_nodes(surface_id: &str) -> Vec<MapChromeNode> {
    if tiled_map_unavailable(surface_id) {
        return Vec::new();
    }
    MAP_CHROME_NODES.with(|cell| cell.borrow().get(surface_id).cloned().unwrap_or_default())
}

fn activate_map_chrome(surface_id: &str, node: &MapChromeNode) -> bool {
    match (node.role, node.url) {
        (MapChromeRole::Button, _) => retry_map_tiles(surface_id),
        (MapChromeRole::Link, Some(url)) if url.starts_with("https://") && map_credits("combined", false).iter().any(|(_, credit)| *credit == url) => {
            MAP_OPEN_URL.with(|cell| *cell.borrow_mut() = Some(url));
            true
        }
        _ => false,
    }
}

/// 🔘️ Activates the staged element `part`: the Retry button retries given-up tiles, a credit link requests its URL.
pub fn activate_map_chrome_node(surface_id: &str, part: &str) -> bool {
    map_chrome_nodes(surface_id).iter().find(|node| node.part == part).is_some_and(|node| activate_map_chrome(surface_id, node))
}

/// 👆️ Activates the staged button or link under `(x, y)`.
pub fn activate_map_chrome_at(surface_id: &str, x: f32, y: f32) -> bool {
    map_chrome_nodes(surface_id).iter().find(|node| matches!(node.role, MapChromeRole::Button | MapChromeRole::Link) && node.rect.contains(x, y)).is_some_and(|node| activate_map_chrome(surface_id, node))
}

/// 🔗️ The attribution URL an activated credit link asks the host to open, once; the shell's frame pump hands it to its link opener.
pub fn take_map_open_url() -> Option<String> {
    MAP_OPEN_URL.with(|cell| cell.borrow_mut().take()).map(str::to_string)
}

/// 🧾️ Every text and swatch of the map's always visible chrome, in the label language.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapChrome {
    pub credits: Vec<(&'static str, &'static str)>,
    pub tiles: MapTileStatus,
    pub scale: Option<(String, f32)>,
    pub readout: Option<String>,
    pub measure: Option<String>,
    pub handle: Option<String>,
    pub legend: Vec<(&'static str, [f32; 4])>,
}

/// 🧾️ The chrome of one map surface drawing under `render_mode`.
pub fn map_chrome(surface_id: &str, render_mode: &str, german: bool) -> Option<MapChrome> {
    let tiles = map_tile_status(surface_id);
    with_map_host(surface_id, |host| MapChrome {
        credits: map_credits(render_mode, german),
        tiles,
        scale: host.scale_bar(100.0).map(|(metres, pixels)| (map_scale_text(metres, german), pixels as f32)),
        readout: host.edit_readout(german),
        measure: host.edit_measure_text(german),
        handle: host.edit_session().focus().map(|handle| handle.name(german)),
        legend: host
            .legend()
            .into_iter()
            .map(|(geometry, color)| {
                let rgba = color.to_rgba8();
                (map_legend_text(geometry, german), [rgba.r, rgba.g, rgba.b, rgba.a].map(|channel| f32::from(channel) / 255.0))
            })
            .collect(),
    })
}

/// 🕰️ The clock double clicks are measured on.
pub fn map_edit_now_ms() -> f64 {
    semio_framework_job::default_now_ms().unwrap_or_default() as f64
}

/// 🧰️ The active map tool of one surface.
pub fn tiled_map_tool(surface_id: &str) -> MapTool {
    with_map_host(surface_id, |host| host.edit_session().tool()).unwrap_or_default()
}

/// 🤏️ Whether the active tool would take `input`, leaving it unapplied.
pub fn tiled_map_edit_claims(surface_id: &str, input: MapEditInput) -> bool {
    with_map_host(surface_id, |host| host.plan_edit(input).1.consumed).unwrap_or(false)
}

fn write_map_edit_action(input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>, surface_id: &str, controller_id: &str, outcome: &MapEditOutcome) -> Result<(), semio_ui_action::BoundedActionFault> {
    let Some(command) = &outcome.command else { return Ok(()) };
    let mut strings = vec![controller_id, command.name, "surfaceId", surface_id];
    for (key, value) in &command.args {
        strings.push(key.as_str());
        strings.extend(value.as_str());
    }
    let bytes = semio_ui_action::checked_action_string_bytes(&strings)?;
    let mut reservation = input.reserve_actions(1, semio_ui_action::ACTION_ITEM_BYTE_CAPACITY)?;
    reservation.action(controller_id, command.name, bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), surface_id)?;
        for (key, value) in &command.args {
            match value.as_str() {
                Some(text) => builder.string(Some(key.as_str()), text)?,
                None => builder.number(Some(key.as_str()), value.as_f64().unwrap_or_default())?,
            }
        }
        builder.end_container()
    })?;
    reservation.publish()?;
    Ok(())
}

/// ✏️ Feeds one input to the surface's map tool and publishes its command; the tool advances only once the command is admitted. `true` when the tool took the input.
pub fn tiled_map_edit_into(surface_id: &str, controller_id: &str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>, event: MapEditInput) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some((next, outcome)) = with_map_host(surface_id, |host| host.plan_edit(event)) else { return Ok(false) };
    if outcome.command.is_some() {
        let Some(wire_surface_id) = engine_surface_wire_id(surface_id) else { return Ok(false) };
        write_map_edit_action(input, wire_surface_id.as_str(), controller_id, &outcome)?;
    }
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let Some(entry) = map.get_mut(surface_id) else { return };
        let Some(host) = entry.map_host.as_mut() else { return };
        if *host.edit_session() == next {
            return;
        }
        let repaint = next.tool() != MapTool::Select;
        host.commit_edit(next);
        if repaint {
            entry.scene_revision = entry.scene_revision.wrapping_add(1);
        }
    });
    Ok(outcome.consumed)
}

/// ⌨️ Offers one key press to the map tool of a focused map; Enter or Space otherwise retries given-up tiles. `true` when the map took the key.
pub fn tiled_map_key_into(host_id: &str, controller_id: &str, action: &semio_ui_wgpu_input::KeyAction, shift: bool, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    use semio_ui_wgpu_input::KeyAction;
    let key = match action {
        KeyAction::Enter => MapEditKey::Enter,
        KeyAction::Escape => MapEditKey::Escape,
        KeyAction::Backspace => MapEditKey::Backspace,
        KeyAction::Delete => MapEditKey::Delete,
        KeyAction::Space(true) => MapEditKey::Space,
        KeyAction::Tab => MapEditKey::Tab,
        KeyAction::ArrowLeft => MapEditKey::Left,
        KeyAction::ArrowRight => MapEditKey::Right,
        KeyAction::ArrowUp => MapEditKey::Up,
        KeyAction::ArrowDown => MapEditKey::Down,
        _ => return Ok(false),
    };
    if tiled_map_edit_into(host_id, controller_id, input, MapEditInput::Key { key, shift })? {
        return Ok(true);
    }
    Ok(matches!(key, MapEditKey::Enter | MapEditKey::Space) && retry_map_tiles(host_id))
}

pub fn with_map_host_mut<R>(surface_id: &str, f: impl FnOnce(&mut MapHost) -> R) -> Option<R> {
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let entry = map.get_mut(surface_id)?;
        let host = entry.map_host.as_mut()?;
        Some(f(host))
    })
}

pub fn with_map_host<R>(surface_id: &str, f: impl FnOnce(&MapHost) -> R) -> Option<R> {
    ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let entry = map.get(surface_id)?;
        let host = entry.map_host.as_ref()?;
        Some(f(host))
    })
}

/// 🤏️ Reads one map camera for shared touch math.
pub fn tiled_map_camera(surface_id: &str) -> Option<[f64; 3]> {
    with_map_host(surface_id, MapHost::camera)
}

/// 🤏️ Applies an ephemeral map camera during a pinch without publishing guest state.
pub fn tiled_map_set_camera_silent(surface_id: &str, camera: [f64; 3]) -> bool {
    with_map_host_mut(surface_id, |host| host.set_camera_silent(camera[0], camera[1], camera[2])).is_some()
}

/// 🏁️ Publishes the settled map camera once when the last pinch contact lifts.
pub fn tiled_map_publish_camera_into(surface_id: &str, controller_id: &str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(camera) = tiled_map_camera(surface_id) else { return Ok(false) };
    let Some(wire_surface_id) = engine_surface_wire_id(surface_id) else { return Ok(false) };
    let mut reservation = input.reserve_actions(1, semio_ui_action::ACTION_ITEM_BYTE_CAPACITY)?;
    write_map_camera_action(&mut reservation, wire_surface_id.as_str(), controller_id, camera)?;
    reservation.publish()?;
    Ok(true)
}

pub fn stamp_map_interaction_owner(surface_id: &str, owner: &ScenePointerTarget) -> bool {
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let Some(entry) = map.get_mut(surface_id).filter(|entry| entry.map_host.is_some()) else { return false };
        entry.map_interaction_owner = Some(owner.clone());
        true
    })
}

pub fn retire_map_interaction_owner(owner: &ScenePointerTarget) -> bool {
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let Some(entry) = map.get_mut(&owner.host_id) else { return false };
        if !entry.map_interaction_owner.as_ref().is_some_and(|current| current.same_component_host(owner)) {
            return false;
        }
        entry.map_interaction_owner = None;
        if let Some(host) = entry.map_host.as_mut() {
            host.cancel_interaction();
        }
        true
    })
}

pub fn map_local_pointer(inner: Rect, x: f32, y: f32) -> (f64, f64) {
    ((x - inner.x) as f64, (y - inner.y) as f64)
}

/// ✂️ A board pointer in surface-local pixels, mapped exactly as React's Board2dHost maps a DOM pointer: the position and
/// the surface origin each as the shortest decimal of their f32 value (`board2dFloat32Decimal`), then subtracted — so
/// both hosts hand the board engine the same coordinates and record the same gesture offsets
/// (`🖥️Board2dHost/🧫️fixtures/🧫️float32-decimal`).
pub fn board_local_pointer(inner: Rect, x: f32, y: f32) -> (f64, f64) {
    let decimal = |value: f32| infinite_canvas::board_pointer_offset(f64::from(value));
    (decimal(x) - decimal(inner.x), decimal(y) - decimal(inner.y))
}

/// 🎯️ Port of `marqueeModeFromModifiers` (ui `⚛️react` target) for a map marquee — the unmodified
/// case is `"replace"`, the `MergeMode` variant the guest actually declares; the `"default"` this
/// used to send is in no `MergeMode` taxonomy and never merged anything.
pub fn map_marquee_mode(shift: bool, ctrl_or_meta: bool) -> &'static str {
    if shift && ctrl_or_meta {
        "invertive"
    } else if shift {
        "additive"
    } else if ctrl_or_meta {
        "subtractive"
    } else {
        "replace"
    }
}

pub fn map_marquee_crossing(method: &str, start_x: f32, end_x: f32) -> bool {
    if method == "lasso" {
        end_x < start_x
    } else {
        end_x < start_x
    }
}

/// 🗂️ Every feature id of a rect/polygon hit document (`{ <pickable overlay layer id>: [ids] }`), layer by layer.
pub fn parse_map_feature_hit(hit_json: &str) -> Vec<String> {
    let hit: Value = serde_json::from_str(hit_json).unwrap_or(Value::Null);
    hit.as_object().into_iter().flat_map(|layers| layers.values()).filter_map(Value::as_array).flatten().filter_map(|row| row.as_str().map(str::to_string)).collect()
}

pub fn parse_map_hover(hit_json: &str) -> Value {
    if hit_json == "null" {
        return Value::Null;
    }
    serde_json::from_str(hit_json).unwrap_or(Value::Null)
}

/// 🗺️📷️ The ONE action a map pan/zoom gesture publishes. React's `mirrorSessionCameraToReact`
/// dispatches `setCamera` and nothing else: feature selection and hover ride the generic
/// `interactionSelect`/`interactionHover` verbs from the pointer lane (`🎞️Scenes/🎯️targets/🧊️wgpu`'s
/// `write_tiled_map_selection`/`write_tiled_map_hover`). The deleted `setFeatureSelection`/`setHover`
/// pair this used to also emit on every wheel tick has no handler left in any map app — a map app's
/// `"features"` interaction definition auto-injects the generic verbs instead.
fn write_map_camera_action(batch: &mut semio_ui_action::BoundedActionBatchReservation<'_>, surface_id: &str, controller_id: &str, camera: [f64; 3]) -> Result<(), semio_ui_action::BoundedActionFault> {
    let camera_action = semio_ui_declaration::ui::tiled_map_actions::SET_CAMERA;
    let camera_bytes = semio_ui_action::checked_action_string_bytes(&[controller_id, camera_action, "surfaceId", surface_id, "camera", "x", "y", "zoom"])?;
    batch.action(controller_id, camera_action, camera_bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), surface_id)?;
        builder.begin_object(Some("camera"))?;
        builder.number(Some("x"), camera[0])?;
        builder.number(Some("y"), camera[1])?;
        builder.number(Some("zoom"), camera[2])?;
        builder.end_container()?;
        builder.end_container()
    })
}

pub fn with_map_interaction_into(surface_id: &str, controller_id: &str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>, intent: MapInteractionIntent) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let mut reservation = input.reserve_actions(1, semio_ui_action::ACTION_ITEM_BYTE_CAPACITY)?;
    let planned = ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let host = map.get(surface_id).and_then(|entry| entry.map_host.as_ref())?;
        let plan = host.plan_interaction(intent);
        let camera = plan.camera();
        Some((plan, camera))
    });
    let Some((plan, camera)) = planned else {
        return Ok(false);
    };
    let Some(wire_surface_id) = engine_surface_wire_id(surface_id) else { return Ok(false) };
    write_map_camera_action(&mut reservation, wire_surface_id.as_str(), controller_id, camera)?;
    reservation.publish_with_checked(|| ENGINE_SURFACES.with(|cell| cell.borrow_mut().get_mut(surface_id).and_then(|entry| entry.map_host.as_mut()).is_some_and(|host| host.commit_interaction(plan))))?;
    Ok(true)
}

pub fn tiled_map_wheel_into(surface_id: &str, controller_id: &str, inner: Rect, x: f32, y: f32, delta: f32, ctrl: bool, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let (sx, sy) = map_local_pointer(inner, x, y);
    let delta_y = if ctrl { delta as f64 * 2.5 } else { delta as f64 };
    with_map_interaction_into(surface_id, controller_id, input, MapInteractionIntent::Wheel { sx, sy, delta_y })
}

//#endregion TiledMap

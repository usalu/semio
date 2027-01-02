//! 🗃️ Sync caches and surface helpers: the map, board, raster and editor sync caches, the terminal checks, the surface table and the ensure, token and close helpers. See [`super`].

use super::*;

//#region Registry
#[derive(Default)]
pub struct MapSyncCache {
    pub map_descriptor_json: Option<String>,
    pub camera_json: Option<String>,
    pub render_mode: Option<String>,
    pub vector_style: Option<String>,
    pub lod_mode: Option<String>,
    pub layer_visibility_json: Option<String>,
    pub layer_stroke_scale_json: Option<String>,
    pub selection_json: Option<String>,
    pub hover_json: Option<String>,
    pub theme_json: Option<String>,
    pub size_key: Option<String>,
    /// 📡️ Tiles admitted into the bounded renderer-asset pipeline and not yet applied, keyed
    /// `(vector, z, x, y)` — the port of `MapRenderer`'s in-flight `Promise` set, and what keeps a
    /// per-frame re-offer from reserving the same URL twice.
    pub tile_pending: HashSet<(bool, u32, u32, u32)>,
    /// 🕳️ Tiles the server or the decoder refused — React's `tileMiss`/`vectorTileMiss`, cleared per
    /// lane whenever that lane's visible range revision changes.
    pub tile_misses: HashSet<(bool, u32, u32, u32)>,
    pub raster_tiles_revision: Option<u64>,
    pub vector_tiles_revision: Option<u64>,
}

#[derive(Default)]
pub struct BoardSyncCache {
    pub selection_action_owner: Option<(EngineSurfaceId, EngineSurfaceId, EngineSurfaceId, EngineSurfaceId)>,
    pub selection_revision: u64,
    pub selection_recovery_evaluated: bool,
    pub accepted_selection_ids: Option<std::sync::Arc<Vec<String>>>,
    pub retiring_selection_ids: Option<Vec<String>>,
    pub retiring_selection_arc: Option<std::sync::Arc<Vec<String>>>,
    /// 🎯️ `Board2dScene.domain_id` — the framework interaction domain this board's hovers belong to.
    /// An app that declares none publishes NO `interactionHover`, exactly like React's
    /// `if (!interactionDomainId) return undefined` (`🖥️Board2dHost/🟦️.tsx:777`). Carried here
    /// because the pointer seams are addressed by surface id, not by scene.
    pub domain_id: Option<String>,
    /// 🎯️ Every entity id the snapshot carries, classified into the granularity a hover reports it
    /// under — the port of React's `board2dGranularityById` (`🖥️Board2dHost/🟦️.tsx:190`). Rebuilt
    /// only when the snapshot changes.
    pub granularity_by_id: HashMap<String, String>,
    pub snapshot_json: Option<String>,
    pub snapshot_rejected: bool,
    pub glyph_catalogs_json: Option<String>,
    /// 🏷️ `Board2dScene.placement_naming` — the owning domain's brush id prefixes, so a placement on this lane mints the domain's ids.
    pub placement_naming: Option<String>,
    pub placement_compatibility_json: Option<String>,
    pub selection_json: Option<String>,
    pub highlighted_ids_json: Option<String>,
    pub camera_json: Option<String>,
    pub hovered_id: Option<String>,
    pub active_utility: Option<String>,
    pub selection_method: Option<String>,
    pub selectable_kinds: Option<(bool, bool, bool)>,
    pub grid_visible: Option<bool>,
    pub grid_snap_enabled: Option<bool>,
    pub grid_factor: Option<f64>,
    pub suggestion_offset: Option<f64>,
    pub brush_weights_json: Option<String>,
    pub lod_mode: Option<String>,
    pub transform_flags: Option<String>,
    pub area_brush_size: Option<String>,
    pub size_key: Option<String>,
    pub tool_run_trace_window_id: Option<String>,
    /// 💡️ The open handle-suggestions menu as the scene published it, `None` while it is closed: its window gates the pane's Tab chord (React's `board2dSuggestionMenuOwnsWindow`) and the shell's "suggest" submenu lists its candidates.
    pub suggestion_menu_json: Option<String>,
}

impl BoardSyncCache {
    /// 🚦️ Reports a new selection that must wait for the displaced descriptor's retirement lane.
    pub fn selection_sync_blocked(&self, snapshot_json: &str, selection_json: &str, recovery_enabled: bool) -> bool {
        self.accepted_selection_ids.is_some()
            && (self.retiring_selection_arc.is_some() || self.retiring_selection_ids.is_some())
            && (self.selection_json.as_deref() != Some(selection_json)
                || !recovery_enabled && self.snapshot_json.as_deref() != Some(snapshot_json))
    }
}

/// 🗑️ Retires one accepted selection allocation after claiming its physical release budget.
pub fn retire_board_selection_step(cache: &mut BoardSyncCache, context: &mut semio_framework_job::StepContext<'_>) -> bool {
    if context.should_yield() { return false; }
    if let Some(ids) = cache.retiring_selection_ids.as_mut() {
        let bytes = ids.last().map_or_else(|| ids.capacity().saturating_mul(std::mem::size_of::<String>()), String::capacity);
        if !matches!(context.charge_retained_item(0, 0, bytes), Ok(true)) { return false; }
        if ids.pop().is_none() { cache.retiring_selection_ids = None; }
        context.consume_fuel(1);
        return cache.retiring_selection_arc.is_none() && cache.retiring_selection_ids.is_none();
    }
    if let Some(ids) = cache.retiring_selection_arc.as_ref() {
        if std::sync::Arc::strong_count(ids) != 1 || std::sync::Arc::weak_count(ids) != 0 { return false; }
        let bytes = std::mem::size_of::<Vec<String>>() + 2 * std::mem::size_of::<usize>();
        if !matches!(context.charge_retained_item(0, 0, bytes), Ok(true)) { return false; }
        let ids = cache.retiring_selection_arc.take().expect("owned Board selection retirement");
        match std::sync::Arc::try_unwrap(ids) {
            Ok(ids) => cache.retiring_selection_ids = Some(ids),
            Err(ids) => cache.retiring_selection_arc = Some(ids),
        }
        context.consume_fuel(1);
        return false;
    }
    true
}

/// 🧹️ Gives background selection retirement a bounded turn without waiting for unavailable resources.
pub fn retire_board_selection_slice(cache: &mut BoardSyncCache, context: &mut semio_framework_job::StepContext<'_>) {
    const MAX_RETIREMENTS_PER_SLICE: usize = 64;
    for _ in 0..MAX_RETIREMENTS_PER_SLICE {
        let before = context.fuel_remaining();
        if retire_board_selection_step(cache, context) || context.fuel_remaining() == before {
            break;
        }
    }
}

/** 🖌️ The last `Paint2dScene` fields pushed into this surface's [`RasterHost`] — the wgpu twin of
 * `Paint2dCanvasSurface`'s `documentSyncRef`/`assetsRef` guards plus the plain per-field equality its
 * `syncAll` effect re-runs on. Every entry is an owned `String`, so retirement drains it byte-wise.
 *
 * @see `🧱️elements/🖌️Paint2dHost/🟦️.tsx` — `syncAll` */
#[derive(Default)]
pub struct RasterSyncCache {
    pub document_sync_json: Option<String>,
    pub assets_json: Option<String>,
    pub asset_digests: std::collections::BTreeMap<String, String>,
    /// 🩶️ Keys that show a flat picture: its identity and whether their own can never arrive.
    pub placeholders: std::collections::BTreeMap<String, (Option<usize>, bool)>,
    /// ⏳️ Keys without a picture that get a flat one when due: width, height, never arriving and the due time.
    pub awaited: std::collections::BTreeMap<String, (u32, u32, bool, f64)>,
    /// 🧷️ What every layer and mask last showed, empty for one that never had an image.
    pub slots: std::collections::BTreeMap<String, String>,
    /// 🫙️ First images of a layer or mask that had none: nothing is missing until they arrive.
    pub unpainted: std::collections::BTreeSet<String>,
    pub camera_json: Option<String>,
    pub selection_json: Option<String>,
    pub hovered_id: Option<String>,
    pub active_utility: Option<String>,
    pub view_mode: Option<String>,
    pub brush: Option<(f64, f64, u32, f64)>,
    pub paint_target:Option<PaintTarget>,
    pub mask_value:Option<u8>,
    pub theme_json: Option<String>,
    pub size_key: Option<String>,
    pub composite_viewport_report: Option<(EngineSurfaceId, EngineSurfaceId, u32, u32)>,
}

/** ✍️ The last `TextEditorScene` document pushed into this surface's [`EditorHost`], plus the
 * viewport/theme keys the host is sized and coloured by — the wgpu twin of `TextEditorHost`'s
 * `sceneRef`. */
#[derive(Default)]
pub struct EditorSyncCache {
    pub scene_json: Option<String>,
    pub theme_json: Option<String>,
    pub size_key: Option<String>,
}

pub(super) fn raster_sync_terminal(cache: &RasterSyncCache) -> bool {
    cache.document_sync_json.is_none()
        && cache.assets_json.is_none()
        && cache.asset_digests.is_empty()
        && cache.placeholders.is_empty()
        && cache.awaited.is_empty()
        && cache.slots.is_empty()
        && cache.unpainted.is_empty()
        && cache.camera_json.is_none()
        && cache.selection_json.is_none()
        && cache.hovered_id.is_none()
        && cache.active_utility.is_none()
        && cache.view_mode.is_none()
        && cache.brush.is_none()
        && cache.theme_json.is_none()
        && cache.size_key.is_none()
        && cache.composite_viewport_report.is_none()
}

pub(super) fn editor_sync_terminal(cache: &EditorSyncCache) -> bool {
    cache.scene_json.is_none() && cache.theme_json.is_none() && cache.size_key.is_none()
}

pub(super) fn node_graph_sync_terminal(cache: &NodeGraphSyncCache) -> bool {
    cache.window_id.is_none()
        && cache.snapshot_json.is_none()
        && cache.selection.is_none()
        && cache.selection_granularity.is_none()
        && cache.flow_ports.is_empty()
        && cache.preview_off_json.is_none()
        && cache.computing_json.is_none()
        && cache.status_json.is_none()
        && cache.eval_json.is_none()
        && cache.lod_json.is_none()
        && cache.viewport.is_none()
        && cache.viewport_pixels.is_none()
        && cache.operator_ids.is_none()
        && cache.hover.is_none()
        && cache.hover_source_window_id.is_none()
        && cache.scene_pack.is_none()
        && cache.interaction_domain.is_none()
        && !cache.view_due
        && cache.view_move.is_none()
        && cache.evaluation.is_none()
        && cache.provisional.is_empty()
}

pub(super) fn map_sync_terminal(cache: &MapSyncCache) -> bool {
    cache.map_descriptor_json.is_none()
        && cache.camera_json.is_none()
        && cache.render_mode.is_none()
        && cache.vector_style.is_none()
        && cache.lod_mode.is_none()
        && cache.layer_visibility_json.is_none()
        && cache.layer_stroke_scale_json.is_none()
        && cache.selection_json.is_none()
        && cache.hover_json.is_none()
        && cache.theme_json.is_none()
        && cache.size_key.is_none()
}

pub(super) fn board_sync_terminal(cache: &BoardSyncCache) -> bool {
    cache.selection_action_owner.is_none()
        && cache.accepted_selection_ids.is_none()
        && cache.retiring_selection_ids.is_none()
        && cache.retiring_selection_arc.is_none()
        && cache.snapshot_json.is_none()
        && cache.glyph_catalogs_json.is_none()
        && cache.placement_compatibility_json.is_none()
        && cache.selection_json.is_none()
        && cache.highlighted_ids_json.is_none()
        && cache.camera_json.is_none()
        && cache.hovered_id.is_none()
        && cache.active_utility.is_none()
        && cache.selection_method.is_none()
        && cache.selectable_kinds.is_none()
        && cache.grid_visible.is_none()
        && cache.grid_snap_enabled.is_none()
        && cache.grid_factor.is_none()
        && cache.suggestion_offset.is_none()
        && cache.brush_weights_json.is_none()
        && cache.lod_mode.is_none()
        && cache.transform_flags.is_none()
        && cache.area_brush_size.is_none()
        && cache.suggestion_menu_json.is_none()
        && cache.size_key.is_none()
        && cache.tool_run_trace_window_id.is_none()
}

pub static MAP_TILE_ASSET_FAULT: WorkerCell<Option<WorldAssetFault>> = WorkerCell::new(Default::default);

pub static ENGINE_SURFACES: WorkerCell<EngineSurfaceRegistry> = WorkerCell::new(Default::default);

pub fn empty_engine_surface(pw: u32, ph: u32) -> EngineSurface {
    EngineSurface {
        surface_id: None,
        node_graph: None,
        sync_cache: NodeGraphSyncCache::default(),
        map_host: None,
        map_sync_cache: MapSyncCache::default(),
        map_interaction_owner: None,
        board_host: None,
        board_sync_cache: BoardSyncCache::default(),
        board_pending_events: infinite_canvas::BoardEventQueue::default(),
        board_retiring_events: None,
        board_pointer_inside: false,
        board_pointer_claim: None,
        board_pointer_owned_claim: None,
        board_pointer_controller_id: None,
        board_hover_published: None,
        board_trace: tool_run_trace::ToolRunTraceLayer::default(),
        board_trace_shapes: Vec::new(),
        board_trace_palette: None,
        editor: None,
        editor_scene_pack: None,
        editor_sync_cache: EditorSyncCache::default(),
        editor_delivery: TextEditorDeliveryState::default(),
        raster_host: None,
        raster_sync_cache: RasterSyncCache::default(),
        width: pw.max(1),
        height: ph.max(1),
        metrics_generation: 1,
        document_generation: 0,
        scene_revision: 0,
        last_note_click: None,
        published_graph_interaction: PublishedGraphInteraction::default(),
        published_graph_hit: 0,
        published_graph_geometry: 0,
    }
}

/// 🧱️ Reserves — or resizes — the one fixed registry slot a live scene surface owns, returning the
/// generation-keyed snapshot a frame packet is admitted against. The single production entry into
/// [`ENGINE_SURFACES`]: every per-kind attach path (`sync_node_graph_scene` today) goes through it,
/// so a surface identity can never be published twice or outlive its slot generation.
pub fn ensure_engine_surface(host_id: &str, surface_id: &str, pw: u32, ph: u32) -> Option<EngineSurfaceSnapshot> {
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let surface_id = EngineSurfaceId::try_from_str(surface_id).ok()?;
        let needs_create = !map.contains_key(host_id);
        let needs_resize = map.get(host_id).is_some_and(|entry| entry.width != pw.max(1) || entry.height != ph.max(1));
        if needs_create {
            let Some(token) = map.reserve(host_id) else {
                return None;
            };
            let mut surface = empty_engine_surface(pw, ph);
            surface.surface_id = Some(surface_id);
            if map.publish_reserved(token, surface).is_err() {
                map.faulted = true;
                return None;
            }
        }
        if needs_resize {
            let Some(entry) = map.get_mut(host_id) else {
                map.faulted = true;
                return None;
            };
            let Some(metrics_generation) = entry.metrics_generation.checked_add(1) else {
                map.faulted = true;
                return None;
            };
            entry.width = pw.max(1);
            entry.height = ph.max(1);
            entry.metrics_generation = metrics_generation;
        }
        let entry = map.get_mut(host_id)?;
        entry.surface_id = Some(surface_id);
        let metrics_generation = entry.metrics_generation;
        let identity = map.identity(host_id)?;
        Some(EngineSurfaceSnapshot { identity, metrics_generation })
    })
}

pub fn engine_surface_wire_id(host_id: &str) -> Option<EngineSurfaceId> {
    ENGINE_SURFACES.with(|cell| cell.borrow().get(host_id)?.surface_id)
}

pub fn engine_surface_token(host_id: &str) -> Option<EngineSurfaceToken> {
    ENGINE_SURFACES.with(|cell| cell.borrow().identity(host_id).map(|identity| identity.token))
}

pub(in super::super) fn engine_surface_live_freshness(token: EngineSurfaceToken) -> Result<Option<EngineSurfaceLiveFreshness>, ()> {
    ENGINE_SURFACES.with(|cell| {
        let registry = cell.try_borrow_mut().ok_or(())?;
        let Some(slot) = registry.slots.get(usize::from(token.slot)) else {
            return Ok(None);
        };
        if slot.generation != token.generation {
            return Ok(None);
        }
        let (Some(id), Some(value)) = (slot.id, slot.value.as_ref()) else {
            return Ok(None);
        };
        Ok(Some(EngineSurfaceLiveFreshness { identity: EngineSurfaceIdentity { token, id }, metrics_generation: value.metrics_generation, document_generation: value.document_generation, scene_revision: value.scene_revision }))
    })
}

pub fn engine_surface_token_at(index: usize) -> Result<Option<EngineSurfaceToken>, ()> {
    ENGINE_SURFACES.with(|cell| {
        let registry = cell.try_borrow_mut().ok_or(())?;
        let Some(slot) = registry.slots.get(index) else {
            return Ok(None);
        };
        Ok((slot.id.is_some() || slot.value.is_some() || slot.retirement.is_some()).then_some(EngineSurfaceToken { slot: index as u16, generation: slot.generation }))
    })
}

pub fn begin_engine_surface_close_token(token: EngineSurfaceToken) -> Result<bool, ()> {
    let (begun, identity) = ENGINE_SURFACES.with(|cell| {
        let mut registry = cell.try_borrow_mut().ok_or(())?;
        let identity = registry.identity_for_token(token);
        Ok((registry.begin_close(token), identity))
    })?;
    if begun {
        let Some(identity) = identity else { return Err(()) };
        STAGED_ENGINE_SCENES.with(|cell| {
            let mut staged = cell.try_borrow_mut().ok_or(())?;
            staged.remove_exact(identity);
            Ok(())
        })?;
    }
    Ok(begun)
}

pub fn close_engine_surface_step(token: EngineSurfaceToken, context: &mut semio_framework_job::StepContext<'_>, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> bool {
    ENGINE_SURFACES.with(|cell| cell.try_borrow_mut().is_some_and(|mut registry| registry.close_step(token, context, input)))
}

pub fn engine_surface_terminal_nonopaque_is_empty(token: EngineSurfaceToken) -> Result<bool, ()> {
    ENGINE_SURFACES.with(|cell| cell.try_borrow_mut().map(|registry| registry.terminal_nonopaque_is_empty(token)).ok_or(()))
}
//#endregion Registry

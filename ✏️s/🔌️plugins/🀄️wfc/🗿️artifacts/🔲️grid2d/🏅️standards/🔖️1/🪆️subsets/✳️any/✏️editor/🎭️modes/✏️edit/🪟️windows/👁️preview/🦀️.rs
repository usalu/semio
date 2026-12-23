//! 👁️ 2D-grid editor — the `preview` window: the read-only `Canvas2d` pane over the solved board.
//!
//! While a fill run is live it draws the run's cell domains and what the search is touching, else the
//! committed solve from the app transient over the propagation-consistent candidates — never the
//! document, which persists only the problem.

use crate::editor::grid2d::board::{self, Activity};
use crate::editor::grid2d::cells::{self, CellDomain};
use crate::editor::grid2d::modes::edit::tools::fill::{self, Grid2dCachedSolve, Grid2dFillPayload};
use crate::editor::grid2d::window::Grid2dWindowConfig;
use crate::schema::inferences::Grid2dInferenceCommit;
use crate::schema::snapshot::Grid2dSnapshot;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use serde_json::Value;
use std::collections::HashSet;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "wfc-grid2d-preview";
pub const BODY_KEY: &str = "wfc.grid2d.preview";
pub const SURFACE_ID: &str = "wfc.grid2d.surface.preview";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::grid2d::create_grid2d_editor`.
pub fn definition() -> WindowKindDefinition {
    let mut actions = vec![
        ActionDefinition::bounded_catalog("solve", LocalizedLabel::native("Solve", "Lösen"), ActionKind::View),
        ActionDefinition::bounded_catalog("set-camera", LocalizedLabel::native("Set Camera", "Kamera setzen"), ActionKind::View),
    ];
    actions.extend(super::grid::canvas_actions());
    for action in &mut actions {
        action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
        action.args = super::grid::action_args(&action.id);
    }
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "preview".into(),
        options: WindowOptions::default(),
        actions,
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🔗️ Only a cache bound to the current canonical revision may paint solved cells.
pub fn cached_commit(document: &Grid2dSnapshot, solve_json: &str, current_revision: Option<[u8; 32]>) -> Option<Grid2dInferenceCommit> {
    if solve_json.trim().is_empty() {
        return None;
    }
    let current = current_revision?;
    let cache = semio_framework_pack_json::from_json_str::<Grid2dCachedSolve>(solve_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    if cache.source_revision.as_slice() != current.as_slice() {
        return None;
    }
    cache.unpack(document)
}

/// 🪣 Live fill payload while the run is non-terminal, else `None`.
pub fn select_fill_payload<R:std::io::Read>(tool_id:&str,state:semio_framework_tool_run::ToolRunState,base_revision:&[u8;32],reader:R,current_revision:Option<[u8;32]>)->Option<Grid2dFillPayload>{
    if tool_id!=fill::TOOL_ID || !current_revision.is_some_and(|revision| *base_revision==revision) || matches!(state,semio_framework_tool_run::ToolRunState::Aborting|semio_framework_tool_run::ToolRunState::Aborted|semio_framework_tool_run::ToolRunState::Faulted){return None;}
    let payload:Grid2dFillPayload=serde_json::from_reader(reader).ok()?;
    (state!=semio_framework_tool_run::ToolRunState::Finalized||payload.done).then_some(payload)
}
pub fn live_fill_payload(tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>) -> Option<Grid2dFillPayload> {
    let run=tool_run?;select_fill_payload(run.tool_id,run.state,&run.identity.base_revision,run.payload?.reader()?,current_revision)
}

/// 👁️ The solve the pane shows: the live fill payload first, else `solve_json`.
pub fn paint_commit(document: &Grid2dSnapshot, solve_json: &str, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>) -> Option<Grid2dInferenceCommit> {
    paint_commit_from_payload(document, solve_json, live_fill_payload(tool_run, current_revision), current_revision)
}
pub fn paint_commit_from_payload(document:&Grid2dSnapshot,solve_json:&str,payload:Option<Grid2dFillPayload>,current_revision:Option<[u8;32]>)->Option<Grid2dInferenceCommit>{
    if let Some(payload) = payload { return Some(payload.as_commit()); }
    cached_commit(document, solve_json, current_revision)
}

/// 🎭️ The cell domains and search activity the pane draws: a live run's own, else the committed solve over the consistent candidates.
pub fn board_state(document: &Grid2dSnapshot, solve_json: &str, payload: Option<&Grid2dFillPayload>, current_revision: Option<[u8; 32]>) -> (Vec<CellDomain>, Activity) {
    if let Some(payload) = payload {
        let activity = Activity {
            active: payload.active,
            wave: payload.wave.iter().copied().collect(),
            contradiction: payload.contradiction_cell,
            undone: payload.undone.iter().filter(|_| !payload.done).map(|undone| undone.cell).collect(),
        };
        return (payload.domains(), activity);
    }
    let consistent = cells::consistent(document);
    let mut domains = consistent.domains.clone();
    let commit = cached_commit(document, solve_json, current_revision).filter(|commit| !commit.contradiction);
    if let Some(commit) = commit {
        let tiles: std::collections::HashMap<&str, u32> = document.tiles.iter().enumerate().map(|(index, tile)| (tile.id.as_str(), index as u32)).collect();
        domains.resize(document.width as usize * document.height as usize, CellDomain::full(document.tiles.len()));
        for (x, y, tile_id) in &commit.assignments {
            if let (Some(domain), Some(&tile)) = (domains.get_mut((y * document.width + x) as usize), tiles.get(tile_id.as_str())) {
                *domain = CellDomain { count: 1, tiles: vec![tile] };
            }
        }
    }
    (domains, Activity { contradiction: consistent.contradiction, ..Default::default() })
}

pub fn layers_json(document: &Grid2dSnapshot, solve_json: &str, payload: Option<&Grid2dFillPayload>, current_revision: Option<[u8; 32]>, selected: HashSet<(u32, u32)>, zoom: f64) -> String {
    let (domains, activity) = board_state(document, solve_json, payload, current_revision);
    let mut layers = board::layers(&board::Board { document, domains: &domains, activity, selected, zoom });
    layers.push(super::grid::marquee_layer());
    Value::Array(layers).to_string()
}

pub fn scene(document: &Grid2dSnapshot, config: &Grid2dWindowConfig, solve_json: &str, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>, selected: HashSet<(u32, u32)>) -> Canvas2dScene {
    let payload = live_fill_payload(tool_run, current_revision);
    let (camera_x, camera_y, zoom) = crate::editor::grid2d::window::effective_camera(document, config);
    Canvas2dScene::base(camera_x, camera_y, zoom, layers_json(document, solve_json, payload.as_ref(), current_revision, selected, zoom))
}

pub fn render(document: &Grid2dSnapshot, config: &Grid2dWindowConfig, solve_json: &str, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>, selected: HashSet<(u32, u32)>, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::Canvas2d, &scene(document, config, solve_json, tool_run, current_revision, selected), semio_plugin::surface_name(locale, "Preview", "Vorschau"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests

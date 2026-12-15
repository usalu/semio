//! 👁️ 2D-grid editor — the `preview` window: a read-only `Canvas2d` pane that draws each SOLVED
//! cell's tile media scaled into that cell's rect.
//!
//! The assignment it draws comes from a live fill tool-run payload while the run is non-terminal,
//! else from the app transient solve payload written when fill completes — never from the document,
//! which persists only the problem. Until either source exists the pane draws bare cell outlines.

use crate::editor::grid2d::modes::edit::tools::fill::{self, Grid2dCachedSolve, Grid2dFillPayload};
use crate::editor::grid2d::window::Grid2dWindowConfig;
use crate::schema::inferences::Grid2dInferenceCommit;
use crate::schema::snapshot::{Grid2dSnapshot, WfcColor, WfcPathSegment, WfcTile2d, WfcTileMedia2d};
use crate::standards::v1::subsets::any::io::binary::snapshot::{decode_palette_indices};
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use serde_json::{json, Value};

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "wfc-grid2d-preview";
pub const BODY_KEY: &str = "wfc.grid2d.preview";
pub const SURFACE_ID: &str = "wfc.grid2d.surface.preview";

/// 🎨️ How many bitmap pixels ONE tile may draw as individual rects — a 12×12 board of 8×8 tiles is
/// already 9 216 rects, and the surface doc is fixed-capacity.
const MAX_BITMAP_PIXEL_RECTS: usize = 64;

/// 🧱️ How many layers the WHOLE pane may publish. The per-tile ceiling alone is not a bound: an
/// 8×8 terrain board of 4×4 bitmap tiles is 1 024 rects, which encoded to 87 337 bytes and made the
/// host refuse the entire surface — `ui.fixed-capacity: surface payload exceeds fixed capacity`, so
/// the solve ran and NOTHING was drawn. A board over budget draws one averaged swatch per cell
/// instead, which still shows the solved assignment.
const MAX_BOARD_LAYERS: usize = 256;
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
fn color_rgba(color: WfcColor) -> Value {
    json!([f64::from(color.r) / 255.0, f64::from(color.g) / 255.0, f64::from(color.b) / 255.0, f64::from(color.a) / 255.0])
}

fn color_hex(color: WfcColor) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r.min(255), color.g.min(255), color.b.min(255))
}

/// 🎨️ The palette-weighted average colour of a bitmap tile — the swatch a tile too large to draw
/// pixel-by-pixel falls back to.
fn average_color(palette: &[WfcColor], indices: &[u8]) -> WfcColor {
    if palette.is_empty() {
        return WfcColor { r: 100, g: 116, b: 139, a: 255 };
    }
    let mut totals = [0u64; 4];
    let mut count = 0u64;
    for index in indices {
        let color = palette[usize::from(*index) % palette.len()];
        totals[0] += u64::from(color.r);
        totals[1] += u64::from(color.g);
        totals[2] += u64::from(color.b);
        totals[3] += u64::from(color.a);
        count += 1;
    }
    if count == 0 {
        return palette[0];
    }
    WfcColor { r: (totals[0] / count) as u32, g: (totals[1] / count) as u32, b: (totals[2] / count) as u32, a: (totals[3] / count) as u32 }
}

/// 🖼️ Every canvas layer one solved cell contributes, scaled into its own cell rect.
/// 🧸️ A composed image child is not resolvable from inside the guest render pass, so the cell
/// draws a labelled placeholder rather than silently nothing.
/// 🔁️ `[a, b, c, d, e, f]`: scale unit tile space into the cell rect, then translate.
fn cell_layers(tile: &WfcTile2d, x: u32, y: u32, cell_width: f64, cell_height: f64, pixel_budget: usize) -> Vec<Value> {
    let origin_x = f64::from(x) * cell_width;
    let origin_y = f64::from(y) * cell_height;
    match &tile.media {
        WfcTileMedia2d::Vector { paths } => paths
            .iter()
            .enumerate()
            .map(|(index, path)| {
                let segments: Vec<Value> = path
                    .segments
                    .iter()
                    .map(|segment| match segment {
                        WfcPathSegment::MoveTo { to } => json!({ "kind": "move", "to": [to.x, to.y] }),
                        WfcPathSegment::LineTo { to } => json!({ "kind": "line", "to": [to.x, to.y] }),
                        WfcPathSegment::QuadTo { ctrl, to } => json!({ "kind": "quad", "ctrl": [ctrl.x, ctrl.y], "to": [to.x, to.y] }),
                        WfcPathSegment::CubicTo { ctrl1, ctrl2, to } => json!({ "kind": "cubic", "ctrl1": [ctrl1.x, ctrl1.y], "ctrl2": [ctrl2.x, ctrl2.y], "to": [to.x, to.y] }),
                        WfcPathSegment::Close => json!({ "kind": "close" }),
                    })
                    .collect();
                let mut layer = json!({
                    "id": format!("cell-{x}-{y}-path-{index}"),
                    "transform": [cell_width, 0.0, 0.0, cell_height, origin_x, origin_y],
                    "segments": segments,
                });
                if let Some(fill) = path.fill {
                    layer["fill"] = json!({ "color": color_rgba(fill) });
                }
                if let Some(stroke) = path.stroke {
                    layer["stroke"] = json!({ "color": color_rgba(stroke), "width": path.stroke_width });
                }
                layer
            })
            .collect(),
        WfcTileMedia2d::Bitmap { width, height, palette, pixels } => {
            let indices = decode_palette_indices(pixels);
            let cells = (*width as usize) * (*height as usize);
            if cells == 0 || palette.is_empty() {
                return vec![json!({ "id": format!("cell-{x}-{y}"), "name": tile.id, "x": origin_x, "y": origin_y, "width": cell_width, "height": cell_height, "color": "#64748b" })];
            }
            if cells > MAX_BITMAP_PIXEL_RECTS.min(pixel_budget) {
                return vec![json!({
                    "id": format!("cell-{x}-{y}"),
                    "name": tile.id,
                    "x": origin_x,
                    "y": origin_y,
                    "width": cell_width,
                    "height": cell_height,
                    "color": color_hex(average_color(palette, &indices)),
                })];
            }
            let pixel_width = cell_width / f64::from(*width);
            let pixel_height = cell_height / f64::from(*height);
            (0..cells)
                .map(|offset| {
                    let color = palette[usize::from(*indices.get(offset).unwrap_or(&0)) % palette.len()];
                    let pixel_x = (offset % (*width as usize)) as f64;
                    let pixel_y = (offset / (*width as usize)) as f64;
                    json!({
                        "id": format!("cell-{x}-{y}-px-{offset}"),
                        "x": origin_x + pixel_x * pixel_width,
                        "y": origin_y + pixel_y * pixel_height,
                        "width": pixel_width,
                        "height": pixel_height,
                        "color": color_hex(color),
                    })
                })
                .collect()
        }
        WfcTileMedia2d::Image { child } => vec![json!({
            "id": format!("cell-{x}-{y}"),
            "name": child.child_id,
            "x": origin_x,
            "y": origin_y,
            "width": cell_width,
            "height": cell_height,
            "color": "#0f766e",
        })],
    }
}

/// 🧱️ The canvas layer list — the solved assignment when one is cached, else the bare cell grid.
/// 🧱️ The per-cell pixel budget is the board budget shared out over the cells that will
/// actually be drawn, so a wide board degrades to swatches rather than being refused whole.
pub fn layers_json(document: &Grid2dSnapshot, commit: Option<&Grid2dInferenceCommit>) -> String {
    let mut layers: Vec<Value> = Vec::new();
    match commit {
        Some(commit) if !commit.contradiction && !commit.assignments.is_empty() => {
            let pixel_budget = MAX_BOARD_LAYERS / commit.assignments.len().max(1);
            for (x, y, tile_id) in &commit.assignments {
                match document.tiles.iter().find(|tile| &tile.id == tile_id) {
                    Some(tile) => layers.extend(cell_layers(tile, *x, *y, document.cell_width, document.cell_height, pixel_budget)),
                    None => layers.push(json!({
                        "id": format!("cell-{x}-{y}"),
                        "name": tile_id,
                        "x": f64::from(*x) * document.cell_width,
                        "y": f64::from(*y) * document.cell_height,
                        "width": document.cell_width,
                        "height": document.cell_height,
                        "color": "#7f1d1d",
                    })),
                }
            }
        }
        _ => {
            for y in 0..document.height {
                for x in 0..document.width {
                    if document.masked.iter().any(|cell| cell.x == x && cell.y == y) {
                        continue;
                    }
                    layers.push(json!({
                        "id": format!("cell-{x}-{y}"),
                        "x": f64::from(x) * document.cell_width,
                        "y": f64::from(y) * document.cell_height,
                        "width": document.cell_width,
                        "height": document.cell_height,
                        "color": "#1e293b",
                    }));
                }
            }
        }
    }
    Value::Array(layers).to_string()
}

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
    let commit = cache.commit;
    let fits = commit
        .assignments
        .iter()
        .all(|(x, y, tile_id)| *x < document.width && *y < document.height && document.tiles.iter().any(|tile| &tile.id == tile_id));
    fits.then_some(commit)
}

/// 🪣 Live fill payload while the run is non-terminal, else `None`; a delta tick is resolved through the run's local fold, and is unpainted until the next keyframe when that fold is gone.
pub fn select_fill_payload<R:std::io::Read>(tool_id:&str,state:semio_framework_tool_run::ToolRunState,base_revision:&[u8;32],reader:R,current_revision:Option<[u8;32]>)->Option<Grid2dFillPayload>{
    if tool_id!=fill::TOOL_ID || !current_revision.is_some_and(|revision| *base_revision==revision) || matches!(state,semio_framework_tool_run::ToolRunState::Aborting|semio_framework_tool_run::ToolRunState::Aborted|semio_framework_tool_run::ToolRunState::Faulted){return None;}
    let payload:Grid2dFillPayload=serde_json::from_reader(reader).ok()?;
    (state!=semio_framework_tool_run::ToolRunState::Finalized||payload.done).then_some(payload)
}
pub fn live_fill_payload(tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>) -> Option<Grid2dFillPayload> {
    let run=tool_run?;
    let tick=select_fill_payload(run.tool_id,run.state,&run.identity.base_revision,run.payload?.reader()?,current_revision)?;
    fill::Grid2dFillFolds::resolve(run.identity.id,tick)
}

/// 👁️ The commit the pane paints: live fill payload first, else `solve_json`.
fn commit_with_trace(payload: Grid2dFillPayload) -> Grid2dInferenceCommit {
    let mut commit = payload.as_commit();
    if !payload.done {
        for event in payload.trace {
            commit.assignments.retain(|(x, y, _)| *x != event.x || *y != event.y);
            commit.assignments.push((event.x, event.y, event.tile_id));
        }
    }
    commit
}

pub fn paint_commit(document: &Grid2dSnapshot, solve_json: &str, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>) -> Option<Grid2dInferenceCommit> {
    paint_commit_from_payload(document, solve_json, live_fill_payload(tool_run, current_revision), current_revision)
}
pub fn paint_commit_from_payload(document:&Grid2dSnapshot,solve_json:&str,payload:Option<Grid2dFillPayload>,current_revision:Option<[u8;32]>)->Option<Grid2dInferenceCommit>{
    if let Some(payload) = payload { return Some(commit_with_trace(payload)); }
    cached_commit(document, solve_json, current_revision)
}

pub fn scene(document: &Grid2dSnapshot, config: &Grid2dWindowConfig, solve_json: &str, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>) -> Canvas2dScene {
    let commit = paint_commit(document, solve_json, tool_run, current_revision);
    let (camera_x, camera_y, zoom) = crate::editor::grid2d::window::effective_camera(document, config);
    Canvas2dScene::base(camera_x, camera_y, zoom, layers_json(document, commit.as_ref()))
}

pub fn render(document: &Grid2dSnapshot, config: &Grid2dWindowConfig, solve_json: &str, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::Canvas2d, &scene(document, config, solve_json, tool_run, current_revision), semio_plugin::surface_name(locale, "Preview", "Vorschau"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests

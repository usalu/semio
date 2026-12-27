//! 🖼️ Animate viewer — the tile-editor window: a read-only canvas-2d render of the source figure
//! backdrop plus its crop tiles, built from `crate::presentation_working_scene` (the
//! same artifact-level pure accessor the editor's own tile-editor window uses) — this file itself
//! imports nothing from the sibling editor surface (`policyViewerPurityBreaches` forbids it outright).
//! No engagement bar, no selection overlay, no tile-morph prompt: a viewer has no utilities that edit
//! and emits no mutations by construction (`ViewEmit`).
//!
//! `MediaWindowKit` (contract §2.6) was considered and rejected for this window: its `MediaView`
//! shape (`duration_ms`/`position_ms`/audio-or-video `kind`, rendered as a duration/position key-value
//! summary) models transport state for a playing clip, not a 2D tile-grid layout — forcing this
//! window's real content (a background figure plus positioned crop rectangles) through that shape
//! would lose the layout entirely. A bespoke pure render function, mirroring the editor's own
//! `Canvas2dScene` approach, is the honest fit.

use crate::{FigureTileFrame, PresentationSnapshot};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract::BuiltNode;
use semio_ui_scene::Canvas2dScene;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "animate-view-tile-editor";
pub const BODY_KEY: &str = "animate.view.tile-editor";
const SURFACE_ID: &str = "animate.presentation.view";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::animate::create_animate_presentation_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Tile editor", "Kacheleditor"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "grid-3x3".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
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

//#region 🔖️CanvasLayers
/// 👁️ Read-only twin of the editor's own `TileCanvasLayer` — duplicated on purpose rather than
/// imported through the sibling editor module, which `policyViewerPurityBreaches` forbids outright.
#[derive(value_derive::ToValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
struct AnimateViewTileLayer {
    id: String,
    kind: String,
    name: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    #[value(skip_serializing_if = "Option::is_none")]
    data_url: Option<String>,
}

fn frame_to_canvas(frame: &FigureTileFrame, scale: f64) -> (f64, f64, f64, f64) {
    (frame.x * scale, frame.y * scale, frame.width * scale, frame.height * scale)
}

/// 👁️ Pure `PresentationSnapshot -> layers JSON` read: the same source-figure-plus-crop-tiles content the
/// editor's own canvas renders, with no selection/engagement overlay (a viewer has neither).
pub fn deck_to_canvas_layers(deck: &PresentationSnapshot) -> String {
    const SCALE: f64 = crate::PRESENTATION_CANVAS_SCALE;
    let (source, tiles) = crate::presentation_working_scene(deck);
    let mut layers = Vec::new();
    let (sx, sy, sw, sh) = frame_to_canvas(&source.frame, SCALE);
    let has_image_src = !source.src.trim().is_empty() && source.kind != "pdf";
    layers.push(AnimateViewTileLayer {
        id: "source-frame".into(),
        kind: if has_image_src { "image".into() } else { "source".into() },
        name: source.src.clone(),
        x: sx,
        y: sy,
        width: sw,
        height: sh,
        data_url: has_image_src.then(|| source.src.clone()),
    });
    for tile in &tiles {
        let (x, y, width, height) = frame_to_canvas(&tile.crop, SCALE);
        layers.push(AnimateViewTileLayer { id: tile.id.clone(), kind: "tile".into(), name: tile.name.clone(), x, y, width, height, data_url: None });
    }
    semio_framework_pack_json::to_json_string(&layers)
}
//#endregion 🔖️CanvasLayers

//#region 🔖️Render
pub fn render(deck: &PresentationSnapshot, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let (camera_x, camera_y, zoom) = crate::presentation_canvas_camera(deck);
    let scene = Canvas2dScene { framing: None, camera_x, camera_y, zoom, layers_json: deck_to_canvas_layers(deck), snapshot: None, tool_run_trace: None, selection_outline_json: None, overlay_layers_json: None, raster_sources_json: None, lanes: Vec::new() };
    semio_plugin::scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Slide canvas", "Folienfläche"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

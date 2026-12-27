//! 👁️ Layout play app — the Preview window: a read-only render of the current page with no chrome
//! (no guides, no dashed inherited-frame strokes) and its own independent camera pose.

use crate::canvas::canvas_layers;
use crate::config::LayoutConfig;
use crate::LayoutInteractionSnapshot;
use crate::modes::edit::windows::preview::config::LayoutPreviewWindowConfig;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const LAYOUT_PLAY_WINDOW_PREVIEW: &str = "layout-preview";
pub const LAYOUT_PLAY_BODY_PREVIEW: &str = "layout.play.preview";
pub const LAYOUT_PLAY_SURFACE_PREVIEW: &str = "layout.play.preview";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `create_layout_app`. The static `options` carry no measures: the live
/// page select of this window is published per window by `LayoutPlayApp::window_measures`, and `setActivePage` writes it back to this window's config.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: LAYOUT_PLAY_WINDOW_PREVIEW.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: LAYOUT_PLAY_BODY_PREVIEW.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "preview".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: vec![crate::modes::edit::windows::pan::UTILITY_ID.into()],
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🪢️TaxonomyMounts
#[path = "🎚️config/🦀️.rs"]
pub mod config;
//#endregion 🪢️TaxonomyMounts

//#region 🔖️Render
/// 🏷️ The localized accessible name of this window's canvas.
pub fn canvas_name(locale: semio_plugin::Locale) -> &'static str {
    semio_plugin::surface_name(locale, "Layout preview", "Layoutvorschau")
}

pub fn render(doc: &LayoutSnapshot, app: &LayoutConfig, config: &LayoutPreviewWindowConfig, interaction: &LayoutInteractionSnapshot, active_tool: &str, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let camera = &config.camera;
    semio_plugin::scene_surface(
        LAYOUT_PLAY_SURFACE_PREVIEW,
        semio_ui_contract::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: crate::modes::edit::windows::zoom::window_framing(doc, &config.active_page_id, &config.framing), camera_x: camera.x, camera_y: camera.y, zoom: camera.zoom, layers_json: canvas_layers(doc, app, &config.canvas(), None, interaction, active_tool), snapshot: None, tool_run_trace: None, raster_sources_json: None, selection_outline_json: None, overlay_layers_json: None, lanes: Vec::new() },
        canvas_name(locale),
        None,
    )
}
//#endregion 🔖️Render


//! 👁️ Displays the addressed page through Layout's shared read-only Canvas projection.

use semio_s_artifact_layout_layout_engine::scene::canvas_layers::preview_layers;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "layout-view-preview";
pub const BODY_KEY: &str = "layout.view.preview";
pub const SURFACE_ID: &str = "layout.view.preview";

//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::layout::create_layout_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "preview".into(),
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

//#region 🔖️Render
fn viewer_canvas_layers(doc: &LayoutSnapshot, config: &config::ViewerPageConfig) -> String {
    crate::viewer_page(doc, &config.active_page_id)
        .map_or_else(|| "[]".into(), |page| preview_layers(doc, page, &config.camera))
}

/// 📷️ The selected page and camera belong to the addressed Preview window.
fn canvas_scene(doc: &LayoutSnapshot, config: &config::ViewerPageConfig) -> Canvas2dScene {
    Canvas2dScene { framing: None, camera_x: config.camera.x, camera_y: config.camera.y, zoom: config.camera.zoom, layers_json: viewer_canvas_layers(doc, config), snapshot: None, tool_run_trace: None, raster_sources_json: None, selection_outline_json: None, overlay_layers_json: None, lanes: Vec::new() }
}

pub fn canvas_name(locale: semio_plugin::Locale) -> &'static str {
    semio_plugin::surface_name(locale, "Layout preview", "Layoutvorschau")
}

pub fn render(doc: &LayoutSnapshot, config: &config::ViewerPageConfig, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    semio_plugin::scene_surface(SURFACE_ID, semio_plugin::app::SurfaceKind::Canvas2d, &canvas_scene(doc, config), canvas_name(locale), None)
}
//#endregion 🔖️Render

#[path = "🎚️config/🦀️.rs"]
pub mod config;

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

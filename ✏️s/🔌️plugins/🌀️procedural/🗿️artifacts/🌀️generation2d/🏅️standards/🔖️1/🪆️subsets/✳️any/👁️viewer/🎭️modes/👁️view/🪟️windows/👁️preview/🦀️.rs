//! 👁️ Generation2d read-only preview projects the evaluation held by the viewer's instance.

use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "generation2d-view-preview";
pub const BODY_KEY: &str = "generation2d.view.preview";
const SURFACE_ID: &str = "generation2d.view.preview";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::generation2d::create_generation2d_viewer`.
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
/// 🖼️ Projects a published flow evaluation without starting work during render.
pub fn evaluated_layers(evaluation: Option<&str>) -> Vec<semio_framework_pack_json::Value> {
    evaluation.map_or_else(Vec::new, |text| semio_os_flow_preview::evaluated_drawing_layers(text, WINDOW_KIND_ID))
}

/// 👁️ Renders the canvas from the instance's most recent evaluation.
pub fn render_evaluation(evaluation: Option<&str>, locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let layers = evaluated_layers(evaluation);
    semio_s_procedural_core_semantic_ui::scene_surface(
        SURFACE_ID,
        semio_plugin::plugin_app_close_prelude::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: None, camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json: semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(layers)), snapshot: None, tool_run_trace: None, selection_outline_json: None, overlay_layers_json: None, raster_sources_json: None, lanes: Vec::new() },
        semio_plugin::surface_name(locale, "Preview", "Vorschau"),
        None,
    )
}

//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "./🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

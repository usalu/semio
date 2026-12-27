//! 📐️ Equation play app — the geometry window: the convex-hull/centroid canvas.

use crate::editor::equation::geometry_layers_json;
use crate::EquationGeometry;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const MATH_PLAY_WINDOW_GEOMETRY: &str = "math-geometry";
pub const MATH_PLAY_BODY_GEOMETRY: &str = "equation.play.geometry";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::equation::create_equation_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: MATH_PLAY_WINDOW_GEOMETRY.into(),
        label: LocalizedLabel::native("Geometry", "Geometrie"),
        body_key: MATH_PLAY_BODY_GEOMETRY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "hexagon".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(geometry: &EquationGeometry, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface(
        MATH_PLAY_BODY_GEOMETRY,
        semio_plugin::plugin_app_close_prelude::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: None, camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json: geometry_layers_json(geometry), snapshot: None, tool_run_trace: None, selection_outline_json: None, overlay_layers_json: None, raster_sources_json: None, lanes: Vec::new() },
        semio_plugin::surface_name(locale, "Geometry view", "Geometrieansicht"),
        None,
    )
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests

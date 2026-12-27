//! 📋️ Block 2D viewer board window, showing the authored kind and its handle templates.

use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "block2d-view-board";
pub const BODY_KEY: &str = "block2d.view.board";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::block2d::create_block2d_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Node Kind", "Knotenart"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "layout-grid".into(),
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
/// 👁️ Renders the authored kind as a read-only board scene.
pub fn render(document: &Block2dSnapshot, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface("block2d.view.canvas2d/board", semio_ui_contract::SurfaceKind::Canvas2d, &semio_s_artifact_block_2d_model::canvas_scene(document, false), semio_plugin::surface_name(locale, "Node Kind", "Knotenart"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

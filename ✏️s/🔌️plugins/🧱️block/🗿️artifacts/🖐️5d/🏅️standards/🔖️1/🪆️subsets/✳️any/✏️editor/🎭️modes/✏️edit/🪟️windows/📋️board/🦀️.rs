//! 📋️ Block 5D editor board projection.

use crate::terminology::Block5dLabels;
use semio_plugin::BuiltNode;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const BLOCK5D_WINDOW_BOARD: &str = "block5d-board";
pub const BLOCK5D_BODY_BOARD: &str = "block5d.play.board";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::block5d::create_block5d_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: BLOCK5D_WINDOW_BOARD.into(),
        label: LocalizedLabel::native("Plan", "Grundriss"),
        body_key: BLOCK5D_BODY_BOARD.into(),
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

/// 🗺️ Builds the shared 5D plan with editor interaction.
fn board_scene(document: &Block5dSnapshot) -> semio_plugin::Canvas2dScene {
    semio_s_artifact_block_5d_model::canvas_scene(document, true)
}

/// 🖼️ Mounts the planar part preview in the Semio board host.
pub fn render(definition: &Block5dSnapshot, labels: &Block5dLabels) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface(BLOCK5D_BODY_BOARD, semio_ui_contract::SurfaceKind::Canvas2d, &board_scene(definition), labels.window_board.as_str(), None)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;


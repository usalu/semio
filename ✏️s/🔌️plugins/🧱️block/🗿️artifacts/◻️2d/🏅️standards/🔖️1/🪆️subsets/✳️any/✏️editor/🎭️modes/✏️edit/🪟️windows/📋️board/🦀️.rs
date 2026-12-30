//! 📋️ Block 2D editor board window, showing the authored kind and its handle templates.

use semio_s_artifact_block_2d_model::Block2dSnapshot;
use crate::terminology::Block2dLabels;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const BLOCK2D_WINDOW_BOARD: &str = "block2d-board";
pub const BLOCK2D_BODY_BOARD: &str = "block2d.play.board";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::block2d::create_block2d_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: BLOCK2D_WINDOW_BOARD.into(),
        label: LocalizedLabel::native("Node Kind", "Knotenart"),
        body_key: BLOCK2D_BODY_BOARD.into(),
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
/// 🗺️ Renders the authored kind through the shared interactive board host.
pub fn render(document: &Block2dSnapshot, labels: &Block2dLabels) -> UiAssemblyResult<BuiltNode> {
    render_selected(document, labels, &[])
}

/// 🎯️ [`render`] with the selected targets highlighted and draggable.
pub fn render_selected(document: &Block2dSnapshot, labels: &Block2dLabels, selected: &[String]) -> UiAssemblyResult<BuiltNode> {
    render_kept(document, labels, selected, &crate::board_view::BlockBoardView::default())
}

/// 🎥️ [`render_selected`] at the view this window kept.
pub fn render_kept(document: &Block2dSnapshot, labels: &Block2dLabels, selected: &[String], kept: &crate::board_view::BlockBoardView) -> UiAssemblyResult<BuiltNode> {
    let mut scene = semio_s_artifact_block_2d_model::canvas_scene_selected(document, true, selected, Some((labels.empty_handles.as_str(), labels.add_handle.as_str())));
    crate::board_view::show(kept, &mut scene);
    semio_plugin::scene_surface("block2d.play.canvas2d/board", semio_ui_contract::SurfaceKind::Canvas2d, &scene, labels.summary.as_str(), None)
}
//#endregion 🔖️Render

use semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::set_camera::*;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_frame_cursor;
use semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::set_layer_visibility;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_report_table;
use crate::editor::remodeling::unit_tests::context::{app, dispatch};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;

/// 🕹️ Relocated from the deleted `set-selection` command file (ticket
/// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM): remodeling's selection now lives in the
/// framework-owned "assets" interaction domain, not app config — this asserts the surviving
/// View-kind commands still publish their exact window-config lane and never the document lane.
#[semio_framework_async_macros::async_test]
async fn view_actions_publish_window_config_not_artifact_edits() {
    let mut app = app().await;
    let result = dispatch(&mut app, RemodelingCommand::SetCamera(SetCamera { camera: store::Viewport3dOrbit { position: [1.0, 2.0, 3.0], target: [0.0, 0.0, 0.0], zoom: 1.25, up: None } })).await;
    assert!(result.edited_only_window_config(), "{:?}", result.lanes);
    let result = dispatch(&mut app, RemodelingCommand::SetLayerVisibility(set_layer_visibility::SetLayerVisibility { layer: "dense".into(), visible: false })).await;
    assert!(result.edited_only_window_config(), "{:?}", result.lanes);
    let result = dispatch(&mut app, RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: None, stream_id: Some("stream-1".into()), frame_index: 2 })).await;
    assert!(result.edited_only_window_config(), "{:?}", result.lanes);
    let result = dispatch(&mut app, RemodelingCommand::SetReportTable(set_report_table::SetReportTable { table: "gcps".into() })).await;
    assert!(result.edited_only_window_config(), "{:?}", result.lanes);
}

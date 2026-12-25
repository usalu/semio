use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::mesh::*;
use semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::set_mesh_edit::SetMeshEdit;
use crate::editor::remodeling::unit_tests::context::{app, render as render_body};

#[semio_framework_async_macros::async_test]
async fn the_mesh_panel_offers_the_operation_and_its_setting_and_says_why_it_is_disabled() {
    let mut app = app().await;
    let body = render_body(&mut app, REMODELING_PLAY_BODY_MESH).await;
    assert!(body.contains("remodeling-mesh.operation"), "{body}");
    assert!(body.contains("remodeling-mesh.targetTriangles"), "the default operation shows its setting: {body}");
    assert!(!body.contains("remodeling-mesh.lambda"), "another operation's setting is not offered: {body}");
    assert!(body.contains("Needs a mesh"), "a document without a mesh says why: {body}");
}

#[test]
fn a_setting_outside_its_range_is_refused_by_the_command_payload_route() {
    let edit = SetMeshEdit { field: "iterations".into(), value: "0".into() };
    let settings = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::config::RemodelingMeshEditSettings::default();
    assert!(settings.with(&edit.field, &edit.value).is_none());
}

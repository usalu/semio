use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::params::PARAM_GROUPS;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::parameters::*;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_ingest_params::SetIngestParams;
use crate::editor::remodeling::unit_tests::context::{app, dispatch, render as render_body};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;

#[semio_framework_async_macros::async_test]
async fn the_parameters_panel_offers_a_control_for_every_setting_with_its_current_value() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::SetIngestParams(SetIngestParams { frame_sample_stride: Some(9), max_frames: None, downscale_long_edge_px: None, min_sharpness: None })).await;
    let ingest = app.snapshot().expect("snapshot").params.ingest.clone();
    assert_eq!((ingest.frame_sample_stride, ingest.min_sharpness), (9, 0.3), "one edited setting changes and no other");
    let body = render_body(&mut app, REMODELING_PLAY_BODY_PARAMETERS).await;
    for group in PARAM_GROUPS {
        for field in group.fields {
            assert!(body.contains(&format!("remodeling-parameters.{}.{}", group.record, field.id)), "{} has a control", field.id);
        }
    }
    assert!(body.contains("0.3"), "the current sharpness is shown: {body}");
    let uncomputed: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚫️uncomputed-settings.json")).expect("fixture");
    for id in uncomputed["notOffered"].as_array().expect("settings") {
        let id = id.as_str().expect("setting id");
        assert!(!body.contains(&format!("remodeling-parameters.{id}\"")), "{id} has no control");
    }
}

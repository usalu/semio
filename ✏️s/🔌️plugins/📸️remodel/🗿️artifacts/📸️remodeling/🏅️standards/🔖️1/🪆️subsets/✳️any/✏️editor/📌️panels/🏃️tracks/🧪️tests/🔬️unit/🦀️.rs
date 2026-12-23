use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::tracks::*;
use crate::editor::remodeling::unit_tests::context::{app, render as render_body};

#[semio_framework_async_macros::async_test]
async fn an_empty_track_list_renders_the_documented_gap_message() {
    let mut app = app().await;
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_TRACKS).await.contains("No motion tracks"));
}

#[test]
fn a_track_speed_is_in_metres_only_for_a_metric_reconstruction() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, MotionTrackSummary, QcReportSnapshot, TrackClass};
    use semio_ui_locale::{AppLabels, Locale, Terminology};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧰️kit/🛤️motion-paths/🧪️tests/🧫️fixtures/🔣️.json")).expect("fixture");
    for case in fixture["units"].as_array().expect("unit cases") {
        let locale = Locale::from_language_tag(case["locale"].as_str().unwrap()).unwrap();
        let mut scene = default_remodeling_scene();
        scene.results.tracks = vec![MotionTrackSummary { id: "track-0".into(), length: 12, class: TrackClass::Moving, mean_speed: 0.5 }];
        scene.results.qc = Some(QcReportSnapshot { gcp_checkpoint_rmse: case["checkpointRmse"].as_f64().map(|value| value as _), ..Default::default() });
        let view = semio_plugin::ViewModel::new(locale, Terminology::Native);
        let node = render(&scene, RemodelingLabels::labels(locale, Terminology::Native), &semio_plugin::TreeWindows::for_body(&view, REMODELING_PLAY_BODY_TRACKS)).expect("tracks panel");
        let rows = node.children.iter().flat_map(|section| section.children.iter()).map(|row| format!("{row:?}")).collect::<String>();
        assert!(rows.contains(&format!("0.50 {}", case["unit"].as_str().unwrap())), "{case}: {rows}");
    }
}

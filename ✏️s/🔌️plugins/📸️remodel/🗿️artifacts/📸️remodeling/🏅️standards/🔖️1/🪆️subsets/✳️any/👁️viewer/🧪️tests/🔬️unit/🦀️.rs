use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;

#[semio_framework_async_macros::async_test]
async fn create_remodeling_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_remodeling_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, REMODELING_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<RemodelingViewer as ArtifactViewer>::DIALECT, REMODELING_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn render_renders_the_model_window_body_and_falls_back_by_name_otherwise() {
    let scene = default_remodeling_scene();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&scene, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    let _rendered = <RemodelingViewer as ArtifactViewer>::render(model::BODY_KEY, &doc, &cfg, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let fallback = <RemodelingViewer as ArtifactViewer>::render("nonsense", &doc, &cfg, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    assert!(format!("{fallback:?}").contains("nonsense"));
}

#[semio_framework_async_macros::async_test]
async fn view_commands_change_only_what_the_window_shows() {
    let mut scene = default_remodeling_scene();
    scene.results.trajectory = Some(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraTrajectory { poses: (0..2).map(|at| semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraPosePreview { camera_id: format!("cam-{at}"), ..Default::default() }).collect() });
    let run = |command: RemodelingViewCommand, show| shown_after(&command, &scene, show).expect("view command");
    let show = run(RemodelingViewCommand::ViewCamera, Default::default());
    assert!(show.viewing && show.selected_camera == "cam-0");
    let show = run(RemodelingViewCommand::NextCamera, show);
    assert_eq!(show.selected_camera, "cam-1");
    let show = run(RemodelingViewCommand::SetDisplayMode { display: "normals".into() }, show);
    let show = run(RemodelingViewCommand::PickCamera { instance: "remodeling-result".into() }, show);
    assert!(show.selected_camera.is_empty() && show.display == "normals");
    assert!(shown_after(&RemodelingViewCommand::SetLayerVisibility { layer: "tracks".into(), visible: true }, &scene, show).is_err());
    for command in [RemodelingViewCommand::SetLayerVisibility { layer: "mesh".into(), visible: false }, RemodelingViewCommand::ViewCamera] {
        assert_eq!(<RemodelingViewCommand as protocol::OpBinary>::decode_op(&protocol::OpBinary::encode_op(&command).expect("encode")).expect("decode"), command);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_inspection_choice_is_kept_in_the_window_settings() {
    let scene = default_remodeling_scene();
    let command = RemodelingViewCommand::SetInspection { field: "picture".into(), value: "matches".into() };
    let show = shown_after(&command, &scene, Default::default()).expect("view command");
    assert_eq!(show.frame_picture, "matches");
    assert!(shown_after(&RemodelingViewCommand::SetInspection { field: "picture".into(), value: "sketch".into() }, &scene, show).is_err());
    assert_eq!(<RemodelingViewCommand as protocol::OpBinary>::decode_op(&protocol::OpBinary::encode_op(&command).expect("encode")).expect("decode"), command);
}

#[semio_framework_async_macros::async_test]
async fn number_fields_arrive_as_floats_and_choose_whole_numbers() {
    let table: serde_json::Value = serde_json::from_str(include_str!("../../../🚪️io/🔎️inspection/🧪️tests/🧫️fixtures/🔣️.json")).expect("fixture");
    for row in table["numberArgs"].as_array().expect("rows") {
        let number = semio_framework_value::Number::Float(row["value"].as_f64().expect("number"));
        let args = DslValue::object([("field".to_string(), DslValue::String("viewNumber".into())), ("value".to_string(), DslValue::Number(number))]);
        let command = command_from_action(SET_INSPECTION, Some(&args)).expect("command");
        assert_eq!(command, RemodelingViewCommand::SetInspection { field: "viewNumber".into(), value: row["text"].as_str().expect("text").into() }, "{row}");
    }
}

use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, CameraCapture, CameraPosePreview, CameraTrajectory, FrameRef, MediaStream};

#[test]
fn camera_navigation_retains_headless_identity_and_photo_cursor() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️camera-navigation.json")).unwrap();
    let stream = fixture["stream"].as_str().unwrap();
    let mut scene = default_remodeling_scene();
    scene.streams.push(MediaStream { id: stream.into(), frames: fixture["frames"].as_array().unwrap().iter().map(|frame| FrameRef { index: frame["index"].as_u64().unwrap() as u32, asset_id: frame["asset"].as_str().unwrap().into(), timestamp_ms: 0.0 }).collect(), ..Default::default() });
    scene.results.trajectory = Some(CameraTrajectory { poses: fixture["poses"].as_array().unwrap().iter().map(|pose| CameraPosePreview { camera_id: pose["id"].as_str().unwrap().into(), capture: pose["frame"].as_u64().map(|frame| CameraCapture { stream_id: stream.into(), frame_index: frame as u32, asset_id: pose["asset"].as_str().unwrap().into() }), ..Default::default() }).collect() });
    for case in fixture["cases"].as_array().unwrap() {
        let selected = case["selected"].as_str().unwrap(); let forward = case["forward"].as_bool().unwrap();
        let cursor = transient::RemodelingTransient { stream_id: case["priorStream"].as_str().map(str::to_string), frame_index: case["priorFrame"].as_u64().unwrap() as u32, selected_camera: (!selected.is_empty()).then(|| selected.into()), ..Default::default() };
        let command = if forward { RemodelingCommand::NextCamera(next_camera::NextCamera {}) } else { RemodelingCommand::PreviousCamera(previous_camera::PreviousCamera {}) };
        let (_, changes) = remodeling_camera_command(&command, &scene, None, None, &cursor).unwrap();
        let [transient::RemodelingTransientMutation::Snapshot { transient: next }] = changes.as_slice() else { panic!("expected a cursor publication") };
        assert_eq!(next.selected_camera.as_deref(), case["expected"].as_str(), "{case}");
        assert_eq!(next.stream_id.as_deref(), case["expectedStream"].as_str()); assert_eq!(next.frame_index, case["expectedFrame"].as_u64().unwrap() as u32);
    }
    for case in fixture["resolutions"].as_array().unwrap() {
        let cursor = transient::RemodelingTransient { stream_id: case["priorStream"].as_str().map(str::to_string), frame_index: case["priorFrame"].as_u64().unwrap() as u32, selected_camera: case["selected"].as_str().map(str::to_string), ..Default::default() };
        assert_eq!(model::windows::model::selected_camera(&scene, &cursor).as_deref(), case["expected"].as_str(), "{case}");
        if cursor.selected_camera.is_some() && case["expected"].is_null() {
            assert!(model::windows::model::camera_position_measure(&scene, &cursor, semio_ui_locale::Locale::En).is_none());
        }
    }
    let headless = transient::RemodelingTransient { stream_id: Some(stream.into()), frame_index: 2, selected_camera: Some("headless".into()), ..Default::default() };
    assert_eq!(model::windows::model::selected_camera(&scene, &headless).as_deref(), Some("headless"));
    assert!(model::windows::model::camera_position_measure(&scene, &headless, semio_ui_locale::Locale::En).is_none());
    let model_view = semio_plugin::ViewModel { window_id: Some("model".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "model".into(), window_kind_id: model::windows::model::REMODELING_PLAY_WINDOW_MAIN.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let (emit, changes) = remodeling_camera_command(&RemodelingCommand::ViewCamera(view_camera::ViewCamera {}), &scene, None, Some(&model_view), &headless).unwrap();
    assert_eq!(emit.window_config_mutations.len(), 1); assert!(changes.is_empty());
    let previous_photo = transient::RemodelingTransient { stream_id: Some(stream.into()), frame_index: 2, ..Default::default() };
    let (_, changes) = remodeling_camera_command(&RemodelingCommand::PickCamera(pick_camera::PickCamera { id: Some("headless".into()) }), &scene, None, Some(&model_view), &previous_photo).unwrap();
    let [transient::RemodelingTransientMutation::Snapshot { transient: picked }] = changes.as_slice() else { panic!("expected a camera selection") };
    assert_eq!(picked.selected_camera.as_deref(), Some("headless")); assert_eq!(picked.stream_id, previous_photo.stream_id); assert_eq!(picked.frame_index, previous_photo.frame_index);
    let (_, changes) = remodeling_camera_command(&RemodelingCommand::PickCamera(pick_camera::PickCamera { id: None }), &scene, None, Some(&model_view), &headless).unwrap();
    let [transient::RemodelingTransientMutation::Snapshot { transient: reset }] = changes.as_slice() else { panic!("expected a camera reset") };
    assert_eq!(reset.selected_camera, None);
    assert!(scene.streams[0].frames.iter().any(|frame| frame.index == 2 && frame.asset_id == "two"));
    let view = semio_plugin::ViewModel { window_id: Some("frames".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "frames".into(), window_kind_id: capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let command = RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: None, stream_id: Some(stream.into()), frame_index: 4 });
    let (_, changes) = remodeling_time_cursor(&command, &scene, None, &view, &headless).unwrap();
    let [transient::RemodelingTransientMutation::Snapshot { transient: next }] = changes.as_slice() else { panic!("expected a frame cursor publication") };
    assert_eq!(next.selected_camera, None); assert_eq!(next.frame_index, 4);
    let frustums = semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::remodeling_frustums(&scene, None, "", 8);
    assert!(frustums.instances.iter().any(|instance| instance.contains("headless")));
}

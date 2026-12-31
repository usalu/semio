use super::*;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::MotionPaths;

/// 📷️ The camera of the current frame is marked only while the cameras are shown.
#[test]
fn the_current_camera_is_marked_with_the_cameras_layer_only() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{CameraCapture, CameraPosePreview, CameraTrajectory, FrameRef, MediaStream};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🏗️run-view/🧫️fixtures/🔣️.json")).expect("fixture");
    let mut scene = RemodelingSnapshot::default();
    scene.streams = vec![MediaStream { id: "left".into(), frames: vec![FrameRef { asset_id: "photo".into(), ..Default::default() }], ..Default::default() }];
    scene.results.trajectory = Some(CameraTrajectory { poses: vec![CameraPosePreview { camera_id: "cam-0".into(), capture: Some(CameraCapture { stream_id: "left".into(), frame_index: 0, asset_id: "photo".into() }), ..Default::default() }] });
    for case in fixture["marker"].as_array().expect("marker") {
        let layers = point_layers(&scene, Some("left"), 0, case["camerasShown"].as_bool().expect("shown"));
        assert_eq!(layers.iter().any(|layer| layer.contains("remodeling-current-camera")), case["drawn"].as_bool().expect("drawn"), "{case}");
    }
}

/// 🛤️ A path is dotted up to the cursor, breaks where a sample has no position and marks where the point is now.
#[test]
fn a_path_is_drawn_up_to_the_cursor_and_breaks_where_the_position_is_unknown() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️kit/🛤️motion-paths/🧪️tests/🧫️fixtures/🔣️.json")).expect("fixture");
    let paths: MotionPaths = semio_framework_pack_json::from_json_str(&fixture["paths"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("paths");
    let path = &paths.tracks[0];
    for sample in &path.samples {
        let known = path.samples.iter().filter(|seen| seen.frame_index <= sample.frame_index).collect::<Vec<_>>();
        let segments = known.windows(2).filter(|pair| pair[0].position.is_some() && pair[1].position.is_some()).count();
        let (dots, position) = path_points(path, sample.frame_index);
        assert_eq!((dots.len(), position), (segments * DOTS_PER_SEGMENT, sample.position), "frame {}", sample.frame_index);
    }
}

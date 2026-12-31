use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, CameraTrajectory};

fn scene_with_cameras(count: u64) -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene(); scene.results.trajectory = Some(CameraTrajectory { poses: (0..count).rev().map(|frame| CameraPosePreview { camera_id: format!("cam-{frame}"), capture: Some(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture { stream_id: "capture".into(), frame_index: frame as u32, asset_id: format!("asset-{frame}") }), translation: [frame as f32, 0.0, 0.0], ..Default::default() }).collect() });
    scene
}

#[test]
fn photo_plane_selection_matches_the_language_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/photo-selection.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut scene = scene_with_cameras(case["count"].as_u64().unwrap());
        let selected = case["selected"].as_u64().map(|index| format!("cam-{index}")).unwrap_or_default();
        let budget = case["budget"].as_u64().unwrap() as usize; let through = case["through"].as_bool().unwrap();
        let actual: Vec<u32> = photo_camera_poses(&scene, &selected, through, budget).map(|pose| pose.capture.as_ref().unwrap().frame_index).collect();
        assert_eq!(serde_json::json!(actual), case["shown"], "{case}"); scene.results.trajectory.as_mut().unwrap().poses.reverse();
        let ordered: Vec<u32> = photo_camera_poses(&scene, &selected, through, budget).map(|pose| pose.capture.as_ref().unwrap().frame_index).collect();
        assert_eq!(ordered, actual, "ordered capture differs for {case}");
    }
}

#[test]
fn photo_plane_order_matches_stable_capture_fixture() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/photo-selection-order.json")).unwrap(); let mut scene = default_remodeling_scene();
    scene.results.trajectory = Some(CameraTrajectory { poses: fixture["poses"].as_array().unwrap().iter().enumerate().map(|(ordinal, row)| CameraPosePreview { camera_id: row["id"].as_str().unwrap().into(), capture: row["stream"].as_str().map(|stream| CameraCapture { stream_id: stream.into(), frame_index: row["frame"].as_u64().unwrap() as u32, asset_id: String::new() }), translation: [ordinal as f32, 0.0, 0.0], ..Default::default() }).collect() });
    for case in fixture["cases"].as_array().unwrap() {
        let actual: Vec<u32> = photo_camera_poses(&scene, case["selected"].as_str().unwrap(), case["through"].as_bool().unwrap(), case["budget"].as_u64().unwrap() as usize).map(|pose| pose.translation[0] as u32).collect();
        assert_eq!(serde_json::json!(actual), case["shown"], "{case}"); }
}

#[test]
fn camera_planes_and_frustums_match_calibrated_pixel_corners() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, CameraCalibration, FrameRef, MediaStream, RemodelingDurableArtifact};
    let case: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/camera-plane.json")).unwrap();
    let n = |key: &str| case[key].as_f64().unwrap();
    let mut scene = scene_with_cameras(1);
    scene.streams.push(MediaStream { id: "capture".into(), camera_id: Some("lens".into()), frames: vec![FrameRef { index: 0, asset_id: "asset-0".into(), ..Default::default() }], ..Default::default() });
    scene.assets.cold_insert("asset-0".into(), committed_remodeling_asset_handle("asset-0", "image"));
    scene.durable_artifacts.cold_insert("image".into(), RemodelingDurableArtifact { kind: "image".into(), width: n("width") as u32, height: n("height") as u32, ..Default::default() });
    scene.calibration.cameras.push(CameraCalibration { id: "lens".into(), fx: n("fx"), fy: n("fy"), cx: n("cx"), cy: n("cy"), skew: n("skew"), ..Default::default() });
    let corners = camera_plane(&scene, 0, "asset-0");
    for (point, expected) in corners.iter().zip(case["corners"].as_array().unwrap()) {
        for (coordinate, expected) in point.iter().zip(expected.as_array().unwrap()) {
            assert!((f64::from(*coordinate) - expected.as_f64().unwrap()).abs() < 1e-6);
        }
    }
    let picture: serde_json::Value = serde_json::from_str(&camera_picture_mesh(corners, "texture".into())).unwrap();
    assert_eq!(picture["colors"], serde_json::json!(vec![1.0; 32]));
    assert_eq!(picture["normals"][2], 1.0);
    assert_eq!(picture["normals"][14], -1.0);
    let edges = frustum_edges(corners);
    for (i, point) in corners.iter().enumerate() {
        assert_eq!(&edges[i * 6 + 3..i * 6 + 6], point);
        for axis in 0..3 {
            assert!((picture["positions"][i * 3 + axis].as_f64().unwrap() - f64::from(point[axis])).abs() < 1e-6);
        }
    }
    let pose = &mut scene.results.trajectory.as_mut().unwrap().poses[0];
    pose.rotation_wxyz = std::array::from_fn(|i| case["rotationWxyz"][i].as_f64().unwrap() as f32);
    let instance: serde_json::Value = serde_json::from_str(&instance_json(&scene.placement, "camera", "mesh", pose, 1.0, false)).unwrap();
    for i in 0..4 {
        assert!((instance["rotation"][i].as_f64().unwrap() - case["normalizedRotationXyzw"][i].as_f64().unwrap()).abs() < 1e-6);
    }
    let frustums = remodeling_frustums(&scene, None, "", 8);
    let mesh: serde_json::Value = serde_json::from_str(&frustums.meshes[0]).unwrap();
    for (actual, expected) in mesh["data"]["edgePositions"].as_array().unwrap().iter().zip(edges) {
        assert!((actual.as_f64().unwrap() - f64::from(expected)).abs() < 1e-6);
    }
}

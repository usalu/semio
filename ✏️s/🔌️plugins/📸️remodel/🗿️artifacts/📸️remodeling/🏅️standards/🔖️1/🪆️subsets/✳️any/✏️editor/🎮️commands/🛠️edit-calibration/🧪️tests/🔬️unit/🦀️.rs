use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::edit_calibration::*;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::add_gcp;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::calibrate_cameras;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::place_gcp_observation;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::remove_gcp;
use crate::editor::remodeling::unit_tests::context::{app, dispatch};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;

#[semio_framework_async_macros::async_test]
async fn edit_calibration_inserts_then_updates_the_same_camera_entry() {
    let mut app = app().await;
    let payload =
        |fx: f64| RemodelingCommand::EditCalibration(EditCalibration { camera_id: "cam-1".into(), label: Some("Front".into()), model: Some("pinhole".into()), fx: Some(fx), fy: Some(fx), cx: Some(0.0), cy: Some(0.0), skew: Some(0.0), k1: Some(0.0), k2: Some(0.0), k3: Some(0.0), p1: Some(0.0), p2: Some(0.0), locked: Some(false) });
    dispatch(&mut app, payload(1000.0)).await;
    assert_eq!(app.snapshot().expect("projection").calibration.cameras.len(), 1);
    dispatch(&mut app, payload(2000.0)).await;
    let cameras = app.snapshot().expect("projection").calibration.cameras;
    assert_eq!(cameras.len(), 1, "the same camera id is updated in place, never duplicated");
    assert_eq!(cameras[0].fx, 2000.0);
}

#[semio_framework_async_macros::async_test]
async fn gcps_are_added_observed_and_removed() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::AddStream(semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::add_stream::AddStream { name: "Front".into(), kind: "video".into(), camera_id: String::new() })).await;
    let stream_id = app.snapshot().expect("projection").streams[0].id.clone();
    dispatch(&mut app, RemodelingCommand::AddGcp(add_gcp::AddGcp { name: "Corner".into(), world_x: 1.0, world_y: 2.0, world_z: 3.0 })).await;
    let gcp_id = app.snapshot().expect("projection").gcps[0].id.clone();
    dispatch(&mut app, RemodelingCommand::PlaceGcpObservation(place_gcp_observation::PlaceGcpObservation { gcp_id: gcp_id.clone(), stream_id, frame_index: 0, pixel_x: 10.0, pixel_y: 20.0 })).await;
    assert_eq!(app.snapshot().expect("projection").gcps[0].observations.len(), 1);
    dispatch(&mut app, RemodelingCommand::RemoveGcp(remove_gcp::RemoveGcp { gcp_id })).await;
    assert!(app.snapshot().expect("projection").gcps.is_empty());
}

/// 🎯️ `calibrateCameras` only derives intrinsics for stream-referenced cameras that have a decoded
/// first frame — a stream with no frames contributes nothing.
#[semio_framework_async_macros::async_test]
async fn calibrate_cameras_skips_streams_without_frames() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::AddStream(semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::add_stream::AddStream { name: "Front".into(), kind: "video".into(), camera_id: String::new() })).await;
    dispatch(&mut app, RemodelingCommand::CalibrateCameras(calibrate_cameras::CalibrateCameras {})).await;
    assert!(app.snapshot().expect("projection").calibration.cameras.is_empty());
}

/// 🧩️ Submitting the calibration form with one field leaves every other value of the camera as it was.
#[semio_framework_async_macros::async_test]
async fn editing_one_calibration_value_keeps_the_others() {
    let mut app = app().await;
    let edit = |fx: Option<f64>, label: Option<&str>| RemodelingCommand::EditCalibration(EditCalibration { camera_id: "cam-1".into(), label: label.map(str::to_string), model: None, fx, fy: None, cx: None, cy: None, skew: None, k1: None, k2: None, k3: None, p1: None, p2: None, locked: None });
    dispatch(&mut app, edit(Some(820.0), Some("Phone"))).await;
    dispatch(&mut app, edit(None, Some("Back camera"))).await;
    let camera = app.snapshot().expect("projection").calibration.cameras[0].clone();
    assert_eq!((camera.label.as_str(), camera.fx, camera.fy, camera.model.as_str()), ("Back camera", 820.0, 1000.0, "pinhole"));
}

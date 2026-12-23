use super::*;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::lens_estimates::LensEstimates;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, MediaKind, MediaStream};

const FIXTURE: &str = include_str!("../../../../🧰️kit/🔭️lens-estimates/🧪️tests/🧫️fixtures/🔣️.json");

/// 📏️ A measured lens reaches its stream's camera, a video stream without one gets its own, a locked camera stays.
#[test]
fn measured_lenses_are_written_unless_the_camera_is_locked() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    let estimates: LensEstimates = semio_framework_pack_json::from_json_str(&fixture["estimates"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("estimates");
    let mut scene = default_remodeling_scene();
    scene.streams.push(MediaStream { id: "stream-1".into(), name: "Orbit".into(), kind: MediaKind::Video, camera_id: None, sync_offset_ms: 0.0, fps_hint: 30.0, frames: Vec::new(), source: None });
    let expected: RemodelingMutation = create_camera_calibration(estimates.lenses[0].calibration("stream-1", None));
    assert_eq!(measured_calibrations(&scene, &estimates.lenses), vec![expected]);
    scene.calibration.cameras.push(CameraCalibration { fx: 1.0, locked: true, ..estimates.lenses[0].calibration("stream-1", None) });
    assert!(measured_calibrations(&scene, &estimates.lenses).is_empty());
    scene.calibration.cameras[0].locked = false;
    assert_eq!(measured_calibrations(&scene, &estimates.lenses).len(), 1);
}

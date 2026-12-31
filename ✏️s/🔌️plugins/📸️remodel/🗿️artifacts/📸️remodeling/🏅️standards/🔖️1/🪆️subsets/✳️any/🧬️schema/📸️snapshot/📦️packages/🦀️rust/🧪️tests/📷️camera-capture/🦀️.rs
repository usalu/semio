//! 📷️ The saved camera preserves its stable capture independently of its opaque solver key.
use semio_framework_value::{FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{CameraCapture, CameraPosePreview};

#[test]
fn camera_capture_matches_the_shared_json_and_round_trips() {
    let expected: serde_json::Value = serde_json::from_str(include_str!("🧫️capture.json")).unwrap();
    let pose = CameraPosePreview { camera_id: "opaque-solver-14".into(), rotation_wxyz: [1.0, 0.0, 0.0, 0.0], translation: [1.25, -2.0, 3.5], capture: Some(CameraCapture { stream_id: "rig:left".into(), frame_index: 7, asset_id: "photo-7".into() }) };
    assert_eq!(serde_json::to_value(&pose).unwrap(), expected);
    assert_eq!(serde_json::from_value::<CameraPosePreview>(expected.clone()).unwrap(), pose);
    let own: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&pose.to_value())).unwrap();
    assert_eq!(own, expected);
    assert_eq!(CameraPosePreview::from_value(pose.to_value()).unwrap(), pose);
    let source_less = CameraPosePreview { capture: None, ..pose };
    assert!(serde_json::to_value(&source_less).unwrap().get("capture").is_none());
    let source_less_wire = source_less.to_value();
    let encoded: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&source_less_wire)).unwrap();
    assert!(encoded.get("capture").is_none());
    assert_eq!(CameraPosePreview::from_value(source_less_wire).unwrap(), source_less);
}

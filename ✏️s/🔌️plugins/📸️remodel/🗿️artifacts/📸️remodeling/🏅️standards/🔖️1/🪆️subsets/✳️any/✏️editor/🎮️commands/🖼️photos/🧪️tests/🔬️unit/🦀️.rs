use super::*;

#[test]
fn position_edits_preserve_the_other_capture_facts() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    for case in cases.as_array().expect("cases") {
        let mut prior = FramePrior { asset_id: "photo".into(), file_name: "photo.jpg".into(), pose: Some(CameraPose { position: [1.0, 2.0, 3.0], rotation_wxyz: Some([1.0, 0.0, 0.0, 0.0]), ..Default::default() }), ..Default::default() };
        let axis = case["axis"].as_str().expect("axis");
        set_position(&mut prior, axis, case["value"].as_f64().expect("value")).expect("edit");
        let expected = case["expected"].as_array().expect("expected");
        let pose = prior.pose.expect("pose");
        assert_eq!(pose.position, [expected[0].as_f64().unwrap(), expected[1].as_f64().unwrap(), expected[2].as_f64().unwrap()]);
        assert!(pose.position_fixed);
        assert_eq!(pose.rotation_wxyz, Some([1.0, 0.0, 0.0, 0.0]));
        assert_eq!(prior.file_name, "photo.jpg");
    }
}

#[test]
fn invalid_position_edits_do_not_change_the_prior() {
    let original = FramePrior { asset_id: "photo".into(), pose: Some(CameraPose { position: [1.0, 2.0, 3.0], ..Default::default() }), ..Default::default() };
    for (axis, value) in [("invalid", 4.0), ("x", f64::NAN), ("y", f64::INFINITY)] {
        let mut prior = original.clone();
        assert!(set_position(&mut prior, axis, value).is_err());
        assert_eq!(prior, original);
    }
}

#[test]
fn explicit_pose_mode_preserves_other_photo_facts() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️pose-mode.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut prior = FramePrior { asset_id: "photo".into(), file_name: "photo.jpg".into(), pose: case["before"].as_bool().unwrap().then(|| CameraPose { position: [1.0,2.0,3.0], ..Default::default() }), ..Default::default() };
        apply_pose_mode(&mut prior, case["mode"].as_str().unwrap()).unwrap();
        assert_eq!(prior.pose.is_some(), case["after"].as_bool().unwrap());
        assert_eq!(prior.file_name, "photo.jpg");
        if let Some(pose) = prior.pose { assert_eq!(pose.position, [0.0; 3]); assert!(pose.position_fixed); }
    }
}

#[test]
fn pose_mode_refuses_accidental_reinitialization_and_invalid_clears() {
    for (mode, pose) in [("initialize", Some(CameraPose::default())), ("clear", None), ("unknown", None)] {
        let original = FramePrior { asset_id: "photo".into(), file_name: "photo.jpg".into(), pose, ..Default::default() };
        let mut changed = original.clone();
        assert!(apply_pose_mode(&mut changed, mode).is_err());
        assert_eq!(changed, original);
    }
}

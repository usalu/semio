//! 🧪️ Verifies the editable camera axis for vertical and oblique views.

use super::{apply_field, PatchShotCamera, ShootingCamera};

#[derive(serde::Deserialize)]
struct Case {
    eye: [f64; 3],
    target: [f64; 3],
    implicit: [f64; 3],
    edited: [f64; 3],
}

#[test]
fn sparse_up_edits_follow_the_automatic_preview_axis() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("camera-up.json")).unwrap();
    for case in cases {
        let fallback = ShootingCamera { position: case.eye, target: case.target, ..ShootingCamera::default() };
        assert_eq!(PatchShotCamera::editable_up(&fallback), case.implicit);
        assert!(PatchShotCamera::valid_camera(&fallback));
        let source = ShootingCamera { up: Some(case.edited), ..fallback.clone() };
        let mut edited = fallback.clone();
        assert!(apply_field(&mut edited, "upX", &source));
        assert_eq!(edited.up, Some(case.edited));
        assert!(PatchShotCamera::valid_camera(&edited));
        assert!(apply_field(&mut edited, "upX", &fallback));
        assert_eq!(edited, fallback);
        edited.up = Some(std::array::from_fn(|axis| case.eye[axis] - case.target[axis]));
        assert!(!PatchShotCamera::valid_camera(&edited));
    }
}

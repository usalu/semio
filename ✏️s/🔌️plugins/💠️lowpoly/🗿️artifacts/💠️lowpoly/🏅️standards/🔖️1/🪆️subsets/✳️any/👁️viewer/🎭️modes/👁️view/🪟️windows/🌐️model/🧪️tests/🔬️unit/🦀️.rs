use super::*;
use semio_s_artifact_lowpoly_lowpoly_io::scene::{snapshot_from_scene, Face, Scene, SceneObject};

fn document() -> LowpolySnapshot {
    let object = SceneObject { name: "Tetra".into(), positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]], faces: vec![Face::flat([0, 2, 1]), Face::flat([0, 1, 3]), Face::flat([1, 2, 3]), Face::flat([0, 3, 2])], ..SceneObject::default() };
    snapshot_from_scene(Scene { objects: vec![object] }).expect("tetrahedron")
}

#[semio_framework_async_macros::async_test]
async fn every_display_mode_is_its_own_window_kind() {
    let ids: std::collections::BTreeSet<_> = DisplayMode::ALL.into_iter().map(|mode| definition(mode).id).collect();
    assert_eq!(ids.len(), 3);
}

#[semio_framework_async_macros::async_test]
async fn the_scene_holds_the_real_triangles_of_every_object() {
    let view = scene(&document(), DisplayMode::Textured);
    let meshes: serde_json::Value = serde_json::from_str(&view.meshes_json).unwrap();
    assert_eq!(meshes[0]["data"]["positions"].as_array().unwrap().len(), 4 * 3 * 3);
    assert_eq!(meshes[0]["data"]["indices"].as_array().unwrap().len(), 12);
}

#[semio_framework_async_macros::async_test]
async fn framing_keeps_every_point_inside_the_field_of_view() {
    let points = [[0.0, 0.0, 0.0], [10.0, 4.0, 2.0]];
    let (position, target) = framing(&points);
    let forward: [f64; 3] = std::array::from_fn(|i| target[i] - position[i]);
    let length = |v: [f64; 3]| v.iter().map(|c| c * c).sum::<f64>().sqrt();
    for point in points {
        let to: [f64; 3] = std::array::from_fn(|i| point[i] - position[i]);
        let cosine = (0..3).map(|i| to[i] * forward[i]).sum::<f64>() / length(to) / length(forward);
        assert!(cosine.acos() <= (CAMERA_FOV / 2.0).to_radians());
    }
}

#[semio_framework_async_macros::async_test]
async fn the_paint_revision_changes_with_the_paint_and_only_then() {
    let mut document = document();
    let before = paint_revision(&document.objects[0]);
    document.objects[0].name = "Renamed".into();
    assert_eq!(paint_revision(&document.objects[0]), before);
    document.objects[0].paint_layers[0].opacity = 0.5;
    assert_ne!(paint_revision(&document.objects[0]), before);
}

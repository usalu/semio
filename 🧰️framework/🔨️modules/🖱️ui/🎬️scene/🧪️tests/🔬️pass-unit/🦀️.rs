//! 🪟️ Unit proofs of frustum culling over the scene draw descriptors.

use super::*;
use semio_ui_scene_camera::testkit::concrete_forest_camera;
use semio_ui_scene_camera::Camera3d;

#[test]
fn frustum_contains_origin_box() {
    let camera = Camera3d::default();
    let view_proj = camera.view_proj(800.0, 800.0);
    let planes = frustum_planes(view_proj);
    assert!(aabb_intersects_frustum(&planes, [-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]));
}

#[test]
fn frustum_culls_behind_camera_box() {
    let camera = Camera3d::default();
    let view_proj = camera.view_proj(800.0, 800.0);
    let planes = frustum_planes(view_proj);
    assert!(aabb_intersects_frustum(&planes, [-0.5, -0.5, -0.5], [0.5, 0.5, 0.5]));
    let behind = camera.position.add_m(camera.position.sub_m(camera.target).normalize_m().scale_m(2.0));
    let min = [behind.x - 0.1, behind.y - 0.1, behind.z - 0.1];
    let max = [behind.x + 0.1, behind.y + 0.1, behind.z + 0.1];
    assert!(!aabb_intersects_frustum(&planes, min, max));
}

#[test]
fn concrete_forest_frustum_contains_target_box() {
    let camera = concrete_forest_camera();
    let view_proj = camera.view_proj(800.0, 800.0);
    let planes = frustum_planes(view_proj);
    let target = camera.target;
    for plane in &planes {
        let distance = plane.normal.dot_m(target) + plane.distance;
        assert!(distance >= -1e-3, "look-at must be inside frustum, distance={distance}");
    }
    assert!(aabb_intersects_frustum(&planes, [6.0, -1.0, 2.0], [8.0, 1.0, 4.0]));
}

#[test]
fn concrete_forest_frustum_culls_off_axis_boxes() {
    let camera = concrete_forest_camera();
    let view_proj = camera.view_proj(800.0, 800.0);
    let planes = frustum_planes(view_proj);
    assert!(!aabb_intersects_frustum(&planes, [7.0, 0.0, 200.0], [8.0, 1.0, 201.0]));
    let behind = camera.position.add_m(camera.position.sub_m(camera.target).normalize_m().scale_m(4.0));
    let min = [behind.x - 0.25, behind.y - 0.25, behind.z - 0.25];
    let max = [behind.x + 0.25, behind.y + 0.25, behind.z + 0.25];
    assert!(!aabb_intersects_frustum(&planes, min, max));
}

#[test]
fn only_a_material_without_authored_appearance_takes_the_neutral_colour() {
    let black = SceneAuthoredMaterial3d { base_color: [0.0, 0.0, 0.0, 1.0], emissive: [0.0; 3], metalness: 1.0, roughness: 1.0, alpha: SceneMaterialAlpha3d::Opaque, alpha_cutoff: 0.5, double_sided: true, preserve_vertex_color: false, base_color_texture: None, texture_sampler: Default::default(), metallic_roughness_texture: None, normal_texture: None, occlusion_texture: None, emissive_texture: None, additional_texture_samplers: Default::default(), normal_scale: [1.0; 2], occlusion_strength: 1.0 };
    let neutral = [0.3, 0.35, 0.4, 1.0];
    let shown = black.or_neutral(neutral);
    assert_eq!((shown.base_color, shown.metalness, shown.double_sided), (neutral, 0.0, true));
    assert_eq!(SceneAuthoredMaterial3d { base_color: [1.0; 4], ..black.clone() }.or_neutral(neutral).base_color, neutral);
    for authored in [
        SceneAuthoredMaterial3d { metalness: 0.0, ..black.clone() },
        SceneAuthoredMaterial3d { roughness: 0.2, ..black.clone() },
        SceneAuthoredMaterial3d { base_color: [0.8, 0.2, 0.1, 1.0], ..black.clone() },
        SceneAuthoredMaterial3d { emissive: [0.0, 1.0, 0.0], ..black.clone() },
        SceneAuthoredMaterial3d { preserve_vertex_color: true, ..black.clone() },
    ] {
        assert_eq!(authored.or_neutral(neutral), authored);
    }
}

use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, CameraTrajectory, MediaKind, MediaStream};

const FIXTURE: &str = include_str!("../../🧫️fixtures/🔣️.json");

fn numbers<const N: usize>(value: &serde_json::Value) -> [f64; N] {
    std::array::from_fn(|at| value[at].as_f64().expect("number"))
}

fn close(actual: [f64; 3], expected: [f64; 3], name: &str) {
    assert!((0..3).all(|axis| (actual[axis] - expected[axis]).abs() < 1.0e-6), "{name}: {actual:?} is not {expected:?}");
}

fn scene_with_cameras(count: u64) -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    scene.results.trajectory = Some(CameraTrajectory { poses: (0..count).rev().map(|frame| CameraPosePreview { camera_id: format!("cam-{frame}"), translation: [frame as f32, 0.0, 0.0], ..Default::default() }).collect() });
    scene
}

#[test]
fn camera_views_match_the_language_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let view = remodeling_camera_view(numbers(&case["center"]), numbers(&case["rotationWxyz"]), numbers::<2>(&case["halfTangents"])[1], numbers(&case["focus"]), case["nearest"].as_f64().expect("nearest"));
        close(view.position, numbers(&case["view"]["position"]), name);
        close(view.target, numbers(&case["view"]["target"]), name);
        close(view.up, numbers(&case["view"]["up"]), name);
        assert!((view.fov_degrees - case["view"]["fovDegrees"].as_f64().expect("fov")).abs() < 1.0e-4, "{name}: {}", view.fov_degrees);
    }
}

#[test]
fn cameras_step_in_capture_order_and_wrap() {
    let scene = scene_with_cameras(3);
    assert_eq!(remodeling_step_camera(&scene, "", true), Some("cam-0"));
    assert_eq!(remodeling_step_camera(&scene, "", false), Some("cam-2"));
    assert_eq!(remodeling_step_camera(&scene, "cam-2", true), Some("cam-0"));
    assert_eq!(remodeling_step_camera(&scene, "cam-0", false), Some("cam-2"));
    assert_eq!(remodeling_step_camera(&default_remodeling_scene(), "", true), None);
    assert_eq!(remodeling_camera_frame(&format!("cam-{}", (2u64 << 32) | 7)), Some((2, 7)));
    assert_eq!(remodeling_camera_frame("remodeling-result"), None);
}

#[test]
fn many_cameras_are_thinned_and_keep_the_selected_one() {
    let scene = scene_with_cameras(1_000);
    let frustums = remodeling_frustums(&scene, Some(([0.0; 3], [10.0, 0.0, 0.0])), "cam-5", 16);
    assert!(frustums.instances.len() <= 16, "{}", frustums.instances.len());
    assert!(frustums.instances.iter().any(|instance| instance.contains(r#""id":"cam-5""#) && instance.contains(r#""selected":true"#)));
    assert_eq!(frustums.meshes.len(), 1);
    let mesh: serde_json::Value = serde_json::from_str(&frustums.meshes[0]).expect("mesh record");
    assert_eq!(mesh["data"]["edgePositions"].as_array().expect("edges").len(), 60);
}

#[test]
fn display_modes_paint_the_mesh_in_rgba() {
    let mut mesh = MeshData { positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0], colors: vec![0.5; 9], indices: vec![0, 1, 2], ..Default::default() };
    let mut textured = mesh.clone();
    remodeling_display_mesh(&mut textured, RemodelingDisplay::Textured);
    assert_eq!(textured.colors.len(), 12);
    let mut painted = MeshData { uvs: vec![0.0; mesh.positions.len() / 3 * 2], paint_texture_base64: Some("texture".into()), ..mesh.clone() };
    remodeling_display_mesh(&mut painted, RemodelingDisplay::Textured);
    assert_eq!(painted.colors, vec![1.0; mesh.positions.len() / 3 * 4]);
    remodeling_display_mesh(&mut painted, RemodelingDisplay::Solid);
    assert!(painted.colors.is_empty() && painted.paint_texture_base64.is_none());
    remodeling_display_mesh(&mut mesh, RemodelingDisplay::Normals);
    assert_eq!(&mesh.colors[..4], &[0.5, 0.5, 1.0, 1.0]);
    remodeling_display_mesh(&mut mesh, RemodelingDisplay::Solid);
    assert!(mesh.colors.is_empty());
    for display in RemodelingDisplay::ALL {
        assert_eq!(RemodelingDisplay::from_word(display.word()), Some(display));
    }
    assert!(remodeling_selection_json(RemodelingDisplay::Wireframe).contains(r#""shading":"wireframe""#));
}

#[test]
fn the_time_cursor_and_a_picked_instance_name_a_camera() {
    let mut scene = scene_with_cameras(3);
    assert_eq!(remodeling_cursor_camera(&scene, Some("left"), 1), None);
    scene.streams.push(MediaStream { id: "left".into(), name: "Left".into(), kind: MediaKind::ImageSequence, camera_id: None, sync_offset_ms: 0.0, fps_hint: 0.0, frames: Vec::new(), source: None });
    assert_eq!(remodeling_cursor_camera(&scene, Some("left"), 1).as_deref(), Some("cam-1"));
    assert_eq!(remodeling_cursor_camera(&scene, Some("left"), 9), None);
    assert_eq!(remodeling_cursor_camera(&scene, None, 1), None);
    assert_eq!(remodeling_picked_camera("cam-1"), Some("cam-1"));
    assert_eq!(remodeling_picked_camera("cam-1#picture"), Some("cam-1"));
    assert_eq!(remodeling_picked_camera("remodeling-result"), None);
}

/// ⚪️ White is only a texture's carrier: a mesh without a texture keeps its own colours, and one without colours sends none.
#[test]
fn only_a_textured_surface_is_painted_white() {
    let triangle = MeshData { positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0], indices: vec![0, 1, 2], uvs: vec![0.0, 0.0, 1.0, 0.0, 0.0, 1.0], ..Default::default() };
    let shown = |mesh: &MeshData| {
        let mut mesh = mesh.clone();
        remodeling_display_mesh(&mut mesh, RemodelingDisplay::Textured);
        mesh.colors
    };
    assert!(shown(&triangle).is_empty(), "an untextured mesh without colours");
    let coloured = MeshData { colors: vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], ..triangle.clone() };
    assert_eq!(shown(&coloured), [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0]);
    assert_eq!(shown(&MeshData { paint_texture_base64: Some("iVBOR".into()), ..coloured }), [1.0; 12]);
}

use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::*;
use semio_plugin::MeshData;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, default_remodeling_scene, CameraPosePreview, CameraTrajectory, FrameRef, MediaKind, MediaStream, RemodelingSnapshot};

const FIXTURE: &str = include_str!("../../🧫️fixtures/🔣️.json");

fn numbers<const N: usize>(value: &serde_json::Value) -> [f64; N] {
    std::array::from_fn(|at| value[at].as_f64().expect("number"))
}

fn close(actual: [f64; 3], expected: [f64; 3], name: &str) {
    assert!((0..3).all(|axis| (actual[axis] - expected[axis]).abs() < 1.0e-6), "{name}: {actual:?} is not {expected:?}");
}

fn scene_with_cameras(count: u64) -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    scene.results.trajectory = Some(CameraTrajectory { poses: (0..count).rev().map(|frame| CameraPosePreview { camera_id: format!("cam-{frame}"), capture: Some(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture { stream_id: "capture".into(), frame_index: frame as u32, asset_id: format!("asset-{frame}") }), translation: [frame as f32, 0.0, 0.0], ..Default::default() }).collect() });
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
    assert!(remodeling_camera_frame(&scene, "cam-2").is_none());
    assert!(remodeling_camera_frame(&scene, "remodeling-result").is_none());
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
    scene.streams[0].frames.push(FrameRef { index: 1, timestamp_ms: 0.0, asset_id: "asset-1".into() });
    scene.results.trajectory.as_mut().unwrap().poses.iter_mut().find(|pose| pose.camera_id == "cam-1").unwrap().capture.as_mut().unwrap().stream_id = "left".into();
    assert_eq!(remodeling_cursor_camera(&scene, Some("left"), 1).as_deref(), Some("cam-1"));
    assert_eq!(remodeling_cursor_camera(&scene, Some("left"), 9), None);
    assert_eq!(remodeling_cursor_camera(&scene, None, 1), None);
    assert_eq!(remodeling_picked_camera(&scene, "cam-1"), Some("cam-1"));
    assert_eq!(remodeling_picked_camera(&scene, "cam-1#picture"), Some("cam-1"));
    assert_eq!(remodeling_picked_camera(&scene, "remodeling-result"), None);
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

#[test]
fn capture_identity_survives_reordering_and_rejects_stale_frames() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/camera-capture-identity.json")).unwrap();
    let camera = fixture["camera"].as_str().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut scene = default_remodeling_scene();
        scene.results.trajectory = Some(CameraTrajectory { poses: vec![CameraPosePreview { camera_id: camera.into(), capture: Some(CameraCapture { stream_id: "east".into(), frame_index: 7, asset_id: "photo-e".into() }), ..Default::default() }] });
        for stream in row["streams"].as_array().unwrap() {
            let asset = stream["assetId"].as_str().unwrap();
            scene.assets.cold_insert(asset.into(), committed_remodeling_asset_handle(asset, asset));
            scene.streams.push(MediaStream { id: stream["id"].as_str().unwrap().into(), frames: vec![FrameRef { index: 7, timestamp_ms: 0.0, asset_id: asset.into() }], ..Default::default() });
        }
        let actual = remodeling_camera_frame(&scene, camera).map(|(_, frame)| frame.asset_id.as_str());
        assert_eq!(actual, row["expected"].as_str(), "{}", row["id"]);
        assert_eq!(remodeling_cursor_camera(&scene, Some("east"), 7).as_deref(), row["expected"].as_str().map(|_| camera));
        assert_eq!(remodeling_picked_camera(&scene, camera), Some(camera));
        assert_eq!(remodeling_photo_plane_frames(&scene, "", false).next().map(|frame| frame.asset_id), row["expected"].as_str());
    }
}

#[test]
fn camera_fallback_preserves_pixels_and_format_for_single_and_split_leaves() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{ByteBuffer, RemodelingDurableArtifact};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📷️fallback.json")).unwrap();
    for (name, mime) in [("png", "image/png"), ("jpeg", "image/jpeg"), ("small", "image/png")] {
        let input = fixture[name].as_str().unwrap();
        let bytes = base64_codec::base64_standard_decode(input.as_bytes()).unwrap();
        let expected = remodeling_downscaled_picture(input, fixture["edge"].as_u64().unwrap() as u32).unwrap();
        for split in [false, true] {
            let mut scene = scene_with_cameras(1);
            scene.streams.push(MediaStream { id: "capture".into(), frames: vec![FrameRef { index: 0, asset_id: "asset-0".into(), ..Default::default() }], ..Default::default() });
            let id = format!("fixture-{name}-{split}");
            scene.assets.cold_insert("asset-0".into(), committed_remodeling_asset_handle("asset-0", &id));
            let (width, height) = if name == "small" { (2, 2) } else { (fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32) };
            let size = if split { 97 } else { bytes.len() };
            scene.durable_artifacts.cold_insert(id, RemodelingDurableArtifact { kind: "image".into(), mime: Some(mime.into()), width, height, chunks: bytes.chunks(size).map(ByteBuffer::from_u8_slice).collect() });
            let picture = remodeling_camera_picture(&scene, None, "cam-0").unwrap();
            let mesh: serde_json::Value = serde_json::from_str(&picture.mesh_json).unwrap();
            let texture = mesh["paintTextureBase64"].as_str().unwrap();
            assert_eq!(texture, expected, "{name} split={split}");
            if name == "png" {
                let png = base64_codec::base64_standard_decode(texture.as_bytes()).unwrap();
                let mut reader = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
                let mut pixels = vec![0; reader.output_buffer_size()];
                let info = reader.next_frame(&mut pixels).unwrap();
                assert_eq!([info.width, info.height], [150, 2]);
                assert_eq!(&pixels[..info.buffer_size()], base64_codec::base64_standard_decode(fixture["expectedRgba"].as_str().unwrap().as_bytes()).unwrap());
            }
            if name == "small" { assert_eq!(texture, input); }
        }
    }
}

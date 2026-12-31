use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, default_remodeling_scene, ByteBuffer, CameraCapture, CameraPosePreview, CameraTrajectory, FrameRef, MediaStream, RemodelingDurableArtifact};

#[test]
fn prepared_model_photo_is_source_exact_and_independent_of_camera_visibility() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️model-previews.json")).unwrap();
    let source = fixture["source"].as_str().unwrap();
    let camera = fixture["camera"].as_str().unwrap();
    let png = base64_codec::base64_standard_decode(fixture["png"].as_str().unwrap()).unwrap();
    let mut scene = default_remodeling_scene();
    scene.assets.cold_insert("asset".into(), committed_remodeling_asset_handle("asset", source));
    let original: serde_json::Value = serde_json::from_str(include_str!("../../../../../🚪️io/🎥️views/🧫️fixtures/gallery-plane-source.json")).unwrap();
    let bytes = base64_codec::base64_standard_decode(original["valid"].as_str().unwrap()).unwrap();
    scene.durable_artifacts.cold_insert(source.into(), RemodelingDurableArtifact { kind: "image".into(), mime: Some("image/png".into()), width: 300, height: 150, chunks: bytes.chunks(4096).map(ByteBuffer::from_u8_slice).collect() });
    scene.streams.push(MediaStream { id: "stream".into(), frames: vec![FrameRef { index: 0, asset_id: "asset".into(), ..Default::default() }], ..Default::default() });
    scene.results.trajectory = Some(CameraTrajectory { poses: vec![CameraPosePreview { camera_id: camera.into(), capture: Some(CameraCapture { stream_id: "stream".into(), frame_index: 0, asset_id: "asset".into() }), ..Default::default() }] });
    let mut config = RemodelingModelWindowConfig::default();
    config.layers.cameras = Some(false);
    config.layers.photos = Some(true);
    let view = remodeling_view_data(&scene, config.view.display());
    let selected = RemodelingTransient { selected_camera: Some(camera.into()), ..Default::default() };
    let (unprepared, unprepared_content) = world(&scene, &config, &selected, &view, true, None, None).unwrap();
    assert!(!unprepared.instances_json.contains("#picture"));
    assert_eq!(unprepared_content.references().count(), 0);
    let preview = |id: &str| (id == source).then_some(png.as_slice());
    let (shown, content) = world(&scene, &config, &RemodelingTransient::default(), &view, true, None, Some(&preview)).unwrap();
    assert!(shown.instances_json.contains(&format!("{camera}#picture")));
    assert!(!shown.meshes_json.contains("remodeling-frustum-"));
    assert_eq!(content.references().count(), 1);
    config.layers.cameras = Some(true);
    let (both, _) = world(&scene, &config, &RemodelingTransient::default(), &view, true, None, Some(&preview)).unwrap();
    assert!(both.meshes_json.contains("remodeling-frustum-"));
    assert!(both.instances_json.contains(&format!("{camera}#picture")));
    config.view.viewing = true;
    let cursor = RemodelingTransient { selected_camera: Some(camera.into()), ..Default::default() };
    let (through, _) = world(&scene, &config, &cursor, &view, true, None, Some(&preview)).unwrap();
    assert!(!through.instances_json.contains("#picture"));
    config.view.viewing = false;
    scene.assets.cold_insert("asset".into(), committed_remodeling_asset_handle("asset", fixture["differentSource"].as_str().unwrap()));
    let (stale, content) = world(&scene, &config, &RemodelingTransient::default(), &view, true, None, Some(&preview)).unwrap();
    assert!(!stale.instances_json.contains("#picture"));
    assert_eq!(content.references().count(), 0);
    config.layers.photos = Some(false);
    config.layers.cameras = Some(true);
    let (camera_only, _) = world(&scene, &config, &RemodelingTransient::default(), &view, true, None, Some(&preview)).unwrap();
    assert!(camera_only.meshes_json.contains("remodeling-frustum-"));
    assert!(!camera_only.instances_json.contains("#picture"));
}

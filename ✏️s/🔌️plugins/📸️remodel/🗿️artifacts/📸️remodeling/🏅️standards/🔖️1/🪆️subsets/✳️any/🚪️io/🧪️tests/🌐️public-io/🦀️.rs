//! 🌐️ Public durable mesh and exchange unit laws.

use semio_plugin::{MeshData, SceneContent};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::*;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::*;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::{import_file, model_size};

#[path = "../🕸️mesh-content/🦀️.rs"]
mod mesh_content_tests;
#[path = "../../🎥️views/🧪️tests/🔬️unit/🚦️.rs"]
mod public_view_tests;
#[path = "../../🔀️exchange/🧪️tests/🧫️units/🦀️.rs"]
mod exchange_unit_tests;
#[path = "../📷️png-bridge/🌐️.rs"]
mod png_import_tests;

fn scene_with_cameras(count: u64) -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    scene.results.trajectory = Some(CameraTrajectory { poses: (0..count).rev().map(|frame| CameraPosePreview { camera_id: format!("cam-{frame}"), capture: Some(CameraCapture { stream_id: "capture".into(), frame_index: frame as u32, asset_id: format!("asset-{frame}") }), translation: [frame as f32, 0.0, 0.0], ..Default::default() }).collect() });
    scene
}

#[test]
fn photo_plane_frames_resolve_sparse_frame_indexes_in_camera_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎥️views/🧫️fixtures/photo-selection.json")).unwrap();
    let case = &fixture["sparseFrames"];
    let mut scene = scene_with_cameras(case["count"].as_u64().unwrap());
    scene.streams.push(MediaStream {
        id: "capture".into(),
        frames: case["sourceFrames"].as_array().unwrap().iter().map(|frame| FrameRef {
            index: frame["index"].as_u64().unwrap() as u32,
            asset_id: frame["asset"].as_str().unwrap().into(),
            timestamp_ms: 0.0,
        }).collect(),
        ..Default::default()
    });
    for pose in &mut scene.results.trajectory.as_mut().unwrap().poses { let capture = pose.capture.as_mut().unwrap(); if let Some(frame) = scene.streams[0].frames.iter().find(|frame| frame.index == capture.frame_index) { capture.asset_id = frame.asset_id.clone(); } }
    let selected = case["selected"].as_str().unwrap();
    let camera_assets: Vec<_> = remodeling_photo_plane_frames(&scene, selected, false)
        .map(|frame| (frame.pose.camera_id.as_str(), frame.asset_id))
        .collect();
    assert_eq!(serde_json::json!(camera_assets), case["shown"]);
    let through: Vec<_> = remodeling_photo_plane_frames(&scene, selected, true)
        .map(|frame| (frame.pose.camera_id.as_str(), frame.asset_id))
        .collect();
    assert_eq!(serde_json::json!(through), case["through"]);
}

#[test]
fn world_mesh_json_carries_rgba() {
    let mut mesh = MeshData { positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0], indices: vec![0, 1, 2], colors: vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], ..Default::default() };
    let contents = |mesh: &MeshData| serde_json::from_str::<serde_json::Value>(&remodeling_mesh_data_json(mesh)).unwrap();
    assert_eq!(contents(&mesh)["colors"], serde_json::json!([1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0]));
    mesh.colors = [0.25, 0.5, 0.75, 0.4].repeat(3);
    assert_eq!(serde_json::from_value::<Vec<f32>>(contents(&mesh)["colors"].clone()).unwrap(), mesh.colors);
}

const PHOTO_PLANES_MAX: usize = 8;

fn store_preview_fixture(scene: &mut RemodelingSnapshot, fixture: &serde_json::Value, field: &str) -> ThumbnailBlob {
    let thumbnail = base64_codec::base64_standard_decode(fixture[field].as_str().unwrap().as_bytes()).unwrap();
    let mut digest = RemodelingContentDigest::default();
    digest.record(&thumbnail);
    let content_id = digest.content_id(RemodelingContentKind::Image);
    let blob = ThumbnailBlob { content_id: content_id.clone(), mime: "image/png".into(), width: fixture["width"].as_u64().unwrap() as u32, height: fixture["height"].as_u64().unwrap() as u32, byte_length: thumbnail.len() as u32, leaf_count: 1 };
    scene.durable_artifacts.cold_insert(content_id, RemodelingDurableArtifact { kind: "image".into(), mime: Some(blob.mime.clone()), width: blob.width, height: blob.height, chunks: vec![ByteBuffer::from_u8_slice(&thumbnail)] });
    blob
}

#[test]
fn photo_planes_share_bounded_content_and_keep_distinct_pick_targets() {
    let fixture = serde_json::from_str(include_str!("../../🎥️views/🧫️fixtures/photo-plane-payload.json")).expect("preview fixture");
    let mut scene = scene_with_cameras(11);
    let mut frames = Vec::new();
    let blob = store_preview_fixture(&mut scene, &fixture, "valid");
    for index in 0..11 {
        let asset_id = format!("asset-{index}");
        let source = format!("source-{index}");
        scene.assets.cold_insert(asset_id.clone(), committed_remodeling_asset_handle(&asset_id, &source));
        scene.thumbnail_bindings.cold_insert(thumbnail_binding_key(&source, THUMBNAIL_RECIPE).unwrap(), ThumbnailBinding { source_content_id: source, recipe: THUMBNAIL_RECIPE.into(), blob: Some(blob.clone()), failure: None });
        frames.push(FrameRef { index, timestamp_ms: f64::from(index), asset_id });
    }
    scene.streams.push(MediaStream { id: "capture".into(), frames, ..Default::default() });
    for pose in &mut scene.results.trajectory.as_mut().unwrap().poses { let capture = pose.capture.as_mut().unwrap(); if let Some(frame) = scene.streams[0].frames.iter().find(|frame| frame.index == capture.frame_index) { capture.asset_id = frame.asset_id.clone(); } }
    let mut photos = RemodelingFrustums::default();
    let mut content = SceneContent::default();
    remodeling_photo_planes(&scene, None, "cam-10", false, &mut photos, &mut content).unwrap();
    assert_eq!(photos.meshes.len(), PHOTO_PLANES_MAX);
    assert_eq!(content.references().count(), 1);
    let meshes: std::collections::BTreeSet<_> = photos.meshes.iter().map(|mesh| serde_json::from_str::<serde_json::Value>(mesh).unwrap()["id"].as_str().unwrap().to_owned()).collect();
    assert_eq!(meshes.len(), PHOTO_PLANES_MAX);
    let picked: Vec<_> = photos.instances.iter().map(|instance| remodeling_picked_camera(&scene, serde_json::from_str::<serde_json::Value>(instance).unwrap()["id"].as_str().unwrap()).unwrap().to_owned()).collect();
    assert!(picked.iter().any(|id| id == "cam-10"));

    scene.assets.cold_insert("asset-0".into(), committed_remodeling_asset_handle("asset-0", "replaced"));
    let mut photos = RemodelingFrustums::default();
    let mut content = SceneContent::default();
    remodeling_photo_planes(&scene, None, "cam-10", true, &mut photos, &mut content).unwrap();
    assert_eq!(photos.meshes.len(), PHOTO_PLANES_MAX - 2);
    assert!(!photos.instances.iter().any(|instance| instance.contains("cam-0#") || instance.contains("cam-10#")));
    assert_eq!(content.references().count(), 1);

    let bad = store_preview_fixture(&mut scene, &fixture, "invalidIdatCrc");
    let source = "source-1".to_string();
    scene.thumbnail_bindings.cold_insert(thumbnail_binding_key(&source, THUMBNAIL_RECIPE).unwrap(), ThumbnailBinding { source_content_id: source, recipe: THUMBNAIL_RECIPE.into(), blob: Some(bad), failure: None });
    for _ in 0..2 {
        let mut photos = RemodelingFrustums::default();
        let mut content = SceneContent::default();
        remodeling_photo_planes(&scene, None, "cam-10", true, &mut photos, &mut content).unwrap();
        assert_eq!(photos.meshes.len(), PHOTO_PLANES_MAX - 3);
        assert!(!photos.instances.iter().any(|instance| instance.contains("cam-1#")));
        assert_eq!(content.references().count(), 1);
    }
}

#[test]
fn small_originals_can_publish_multiple_planes_without_a_derived_binding() {
    let fixture = serde_json::from_str(include_str!("../../🎥️views/🧫️fixtures/photo-plane-payload.json")).expect("preview fixture");
    let mut scene = scene_with_cameras(2);
    let source = store_preview_fixture(&mut scene, &fixture, "valid");
    let frames = (0..2).map(|index| {
        let asset_id = format!("asset-{index}");
        scene.assets.cold_insert(asset_id.clone(), committed_remodeling_asset_handle(&asset_id, &source.content_id));
        FrameRef { index, timestamp_ms: f64::from(index), asset_id }
    }).collect();
    scene.streams.push(MediaStream { id: "capture".into(), frames, ..Default::default() });
    for pose in &mut scene.results.trajectory.as_mut().unwrap().poses { let capture = pose.capture.as_mut().unwrap(); if let Some(frame) = scene.streams[0].frames.iter().find(|frame| frame.index == capture.frame_index) { capture.asset_id = frame.asset_id.clone(); } }

    let mut photos = RemodelingFrustums::default();
    let mut content = SceneContent::default();
    remodeling_photo_planes(&scene, None, "cam-1", false, &mut photos, &mut content).unwrap();
    assert!(scene.thumbnail_bindings.is_empty());
    assert_eq!(photos.meshes.len(), 2);
    assert_eq!(content.references().count(), 1);
    assert!(photos.instances.iter().any(|instance| instance.contains("cam-1#picture") && instance.contains(r#""selected":true"#)));
    let corrupt = store_preview_fixture(&mut scene, &fixture, "invalidIdatCrc");
    scene.thumbnail_bindings.cold_insert(
        thumbnail_binding_key(&source.content_id, THUMBNAIL_RECIPE).unwrap(),
        ThumbnailBinding { source_content_id: source.content_id, recipe: THUMBNAIL_RECIPE.into(), blob: Some(corrupt), failure: None },
    );
    let mut photos = RemodelingFrustums::default();
    let mut content = SceneContent::default();
    remodeling_photo_planes(&scene, None, "cam-1", false, &mut photos, &mut content).unwrap();
    let mut cameras: Vec<_> = photos.instances.iter().map(|instance| {
        let instance: serde_json::Value = serde_json::from_str(instance).unwrap();
        remodeling_picked_camera(&scene, instance["id"].as_str().unwrap()).unwrap().to_owned()
    }).collect();
    cameras.sort_unstable();
    assert_eq!(serde_json::json!(cameras), fixture["invalidBindingFallbackCameraIds"]);
    assert_eq!(content.references().count(), 1);
}

#[test]
fn gallery_preparation_adds_planes_for_a_larger_original() {
    let fixture = serde_json::from_str(include_str!("../../🎥️views/🧫️fixtures/gallery-plane-source.json")).expect("gallery fixture");
    let mut scene = scene_with_cameras(2);
    let source = store_preview_fixture(&mut scene, &fixture, "valid");
    let frames = (0..2).map(|index| {
        let asset_id = format!("gallery-{index}");
        scene.assets.cold_insert(asset_id.clone(), committed_remodeling_asset_handle(&asset_id, &source.content_id));
        FrameRef { index, timestamp_ms: f64::from(index), asset_id }
    }).collect();
    scene.streams.push(MediaStream { id: "capture".into(), frames, ..Default::default() });
    for pose in &mut scene.results.trajectory.as_mut().unwrap().poses { let capture = pose.capture.as_mut().unwrap(); if let Some(frame) = scene.streams[0].frames.iter().find(|frame| frame.index == capture.frame_index) { capture.asset_id = frame.asset_id.clone(); } }
    let mut planes = RemodelingFrustums::default();
    let mut content = SceneContent::default();
    remodeling_photo_planes(&scene, None, "", false, &mut planes, &mut content).unwrap();
    assert!(planes.instances.is_empty());

    let mut prepared = RemodelingFrustums::default();
    let mut prepared_content = SceneContent::default();
    remodeling_photo_planes_with_preview(&scene, None, "cam-0", false, &mut prepared, &mut prepared_content, |_| None).unwrap();
    assert!(prepared.instances.is_empty());
    assert_eq!(prepared_content.references().count(), 0);
    let small: serde_json::Value = serde_json::from_str(include_str!("../../🎥️views/🧫️fixtures/photo-plane-payload.json")).unwrap();
    let png = base64_codec::base64_standard_decode(small["valid"].as_str().unwrap()).unwrap();
    remodeling_photo_planes_with_preview(&scene, None, "cam-0", false, &mut prepared, &mut prepared_content, |key| (key == source.content_id).then_some(png.as_slice())).unwrap();
    assert_eq!(prepared.instances.len(), 2);
    assert_eq!(prepared_content.references().count(), 1);
    assert!(prepared.instances.iter().any(|instance| instance.contains("cam-0#picture") && instance.contains(r#""selected":true"#)));

    let mut selected = RemodelingFrustums::default();
    let mut selected_content = SceneContent::default();
    remodeling_photo_planes(&scene, None, "cam-0", false, &mut selected, &mut selected_content).unwrap();
    assert_eq!(selected.instances.len(), 1);
    let fallback: serde_json::Value = serde_json::from_str(&selected.instances[0]).unwrap();
    assert_eq!(fallback["id"], "cam-0#picture");
    assert_eq!(fallback["selected"], true);

    let edge = fixture["galleryEdge"].as_u64().unwrap() as u32;
    assert!(remodeling_gallery_picture(&scene, "gallery-0", edge).unwrap().starts_with("data:image/png;base64,"));
    remodeling_photo_planes(&scene, None, "", false, &mut planes, &mut content).unwrap();
    let camera_ids: Vec<_> = planes.instances.iter().map(|instance| {
        let instance: serde_json::Value = serde_json::from_str(instance).unwrap();
        remodeling_picked_camera(&scene, instance["id"].as_str().unwrap()).unwrap().to_owned()
    }).collect();
    assert_eq!(serde_json::json!(camera_ids), fixture["cameraIds"]);
    assert_eq!(content.references().count(), 1);
}

#[test]
fn gallery_uses_verified_thumbnails_when_original_bytes_are_absent() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎥️views/🧫️fixtures/photo-plane-payload.json")).unwrap();
    let mut scene = default_remodeling_scene();
    for case in fixture["galleryThumbnailCases"].as_array().unwrap() {
        let asset_id = case["asset"].as_str().unwrap();
        let source = case["source"].as_str().unwrap();
        let field = case["field"].as_str().unwrap();
        let thumbnail = store_preview_fixture(&mut scene, &fixture, field);
        scene.assets.cold_insert(asset_id.into(), committed_remodeling_asset_handle(asset_id, source));
        scene.thumbnail_bindings.cold_insert(
            thumbnail_binding_key(source, THUMBNAIL_RECIPE).unwrap(),
            ThumbnailBinding { source_content_id: source.into(), recipe: THUMBNAIL_RECIPE.into(), blob: Some(thumbnail), failure: None },
        );
        let expected = case["ready"].as_bool().unwrap().then(|| format!("data:image/png;base64,{}", fixture[field].as_str().unwrap()));
        assert_eq!(remodeling_gallery_picture(&scene, asset_id, 96), expected);
    }
}

#[test]
fn gallery_downsizes_a_saved_thumbnail_to_the_requested_edge() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎥️views/🧫️fixtures/photo-plane-payload.json")).unwrap();
    let case = &fixture["downsizedGalleryThumbnail"];
    let mut scene = default_remodeling_scene();
    let thumbnail = store_preview_fixture(&mut scene, case, "valid");
    let source = "gallery-original-unavailable-wide";
    scene.assets.cold_insert("wide-preview".into(), committed_remodeling_asset_handle("wide-preview", source));
    scene.thumbnail_bindings.cold_insert(
        thumbnail_binding_key(source, THUMBNAIL_RECIPE).unwrap(),
        ThumbnailBinding { source_content_id: source.into(), recipe: THUMBNAIL_RECIPE.into(), blob: Some(thumbnail), failure: None },
    );
    let edge = case["requestedEdge"].as_u64().unwrap() as u32;
    let url = remodeling_gallery_picture(&scene, "wide-preview", edge).unwrap();
    let encoded = url.strip_prefix("data:image/png;base64,").unwrap();
    let bytes = base64_codec::base64_standard_decode(encoded.as_bytes()).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut rgba).unwrap();
    assert_eq!((info.width, info.height), (edge, edge));
    assert_eq!(serde_json::json!(&rgba[..info.buffer_size()]), case["expectedRgba"]);
}

#[test]
fn transient_photo_previews_follow_the_current_source_without_original_bytes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎥️views/🧫️fixtures/photo-plane-payload.json")).unwrap();
    let case = &fixture["transientViewerPreview"];
    let mut scene = scene_with_cameras(2);
    let sources = case["sources"].as_array().unwrap();
    let frames = sources.iter().enumerate().map(|(index, source)| {
        let asset_id = format!("transient-view-asset-{index}");
        scene.assets.cold_insert(asset_id.clone(), committed_remodeling_asset_handle(&asset_id, source.as_str().unwrap()));
        FrameRef { index: index as u32, timestamp_ms: 0.0, asset_id }
    }).collect();
    scene.streams.push(MediaStream { id: "capture".into(), frames, ..Default::default() });
    for pose in &mut scene.results.trajectory.as_mut().unwrap().poses { let capture = pose.capture.as_mut().unwrap(); if let Some(frame) = scene.streams[0].frames.iter().find(|frame| frame.index == capture.frame_index) { capture.asset_id = frame.asset_id.clone(); } }
    let bytes = base64_codec::base64_standard_decode(fixture["valid"].as_str().unwrap().as_bytes()).unwrap();
    let original = case["preparedSource"].as_str().unwrap();
    let mut planes = RemodelingFrustums::default();
    let mut content = SceneContent::default();
    let prepared = |source: &str| (source == original).then_some(bytes.as_slice());
    remodeling_photo_planes_with_preview(&scene, None, "", false, &mut planes, &mut content, prepared).unwrap();
    let cameras: Vec<_> = planes.instances.iter().map(|instance| {
        let instance: serde_json::Value = serde_json::from_str(instance).unwrap();
        remodeling_picked_camera(&scene, instance["id"].as_str().unwrap()).unwrap().to_owned()
    }).collect();
    assert_eq!(serde_json::json!(cameras), case["visible"]);
    assert_eq!(content.references().count(), 1);
    assert!(scene.thumbnail_bindings.is_empty() && scene.durable_artifacts.is_empty());

    let asset_id = "transient-view-asset-0";
    scene.assets.cold_insert(asset_id.into(), committed_remodeling_asset_handle(asset_id, case["replacementSource"].as_str().unwrap()));
    let mut planes = RemodelingFrustums::default();
    let mut content = SceneContent::default();
    remodeling_photo_planes_with_preview(&scene, None, "", false, &mut planes, &mut content, prepared).unwrap();
    assert!(planes.instances.is_empty());
    assert_eq!(content.references().count(), 0);
}

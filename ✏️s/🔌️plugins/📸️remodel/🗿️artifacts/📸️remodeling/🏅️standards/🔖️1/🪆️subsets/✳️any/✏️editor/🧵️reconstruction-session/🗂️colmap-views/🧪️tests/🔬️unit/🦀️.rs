use super::picture_name;

#[test]
fn pictures_are_named_after_their_file_or_their_video() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).expect("picture names");
    for row in rows.as_array().expect("rows") {
        let text = |key: &str| row[key].as_str().expect("text");
        let name = picture_name(row["file"].as_str(), text("source"), row["index"].as_u64().expect("index") as u32, text("asset"), row["png"].as_bool().expect("png"));
        assert_eq!(name, text("name"), "{row}");
    }
}

#[test]
fn colmap_uses_only_the_live_capture_identity() {
    use super::*;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, default_remodeling_scene, CameraCapture, CameraTrajectory, FrameRef, RemodelingDurableArtifact};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🚪️io/🎥️views/🧫️fixtures/camera-capture-identity.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut scene = default_remodeling_scene();
        scene.results.trajectory = Some(CameraTrajectory { poses: vec![CameraPosePreview { camera_id: fixture["camera"].as_str().unwrap().into(), capture: Some(CameraCapture { stream_id: "east".into(), frame_index: 7, asset_id: "photo-e".into() }), rotation_wxyz: [1.0,0.0,0.0,0.0], ..Default::default() }] });
        for stream in row["streams"].as_array().unwrap() {
            let asset = stream["assetId"].as_str().unwrap();
            scene.assets.cold_insert(asset.into(), committed_remodeling_asset_handle(asset, asset));
            scene.durable_artifacts.cold_insert(asset.into(), RemodelingDurableArtifact { kind: "image".into(), mime: Some("image/png".into()), width: 10, height: 10, chunks: Vec::new() });
            scene.streams.push(MediaStream { id: stream["id"].as_str().unwrap().into(), frames: vec![FrameRef { index: 7, timestamp_ms: 0.0, asset_id: asset.into() }], ..Default::default() });
        }
        let result = colmap_views(&scene, |position, rotation| (position, rotation));
        if row["expected"].is_null() { assert!(matches!(result, Err(ColmapViewsError::NoCameras)), "{}", row["id"]); }
        else { assert!(result.unwrap().1.contains("photo-e.png"), "{}", row["id"]); }
    }
}

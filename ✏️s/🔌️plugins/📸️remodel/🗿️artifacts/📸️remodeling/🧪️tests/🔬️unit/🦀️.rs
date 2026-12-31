use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{
    default_remodeling_scene, mint_and_stash_mesh, remodeling_mesh_workspace, store_remodeling_asset,
    RemodelingContentDigest, RemodelingContentKind, ByteBuffer, CameraCalibration, CameraPosePreview, CameraTrajectory, DenseCloud, Float32Buffer,
    FrameRef, GcpObservation, GeoProducts, GroundControlPoint, ImageAsset, MediaKind, MediaStream,
    MeshSource, MotionTrackSummary, QcReportSnapshot, RemodelingMesh, RemodelingSnapshot, RigExtrinsic,
    SparseCloud, TrackClass, VideoCodec, VideoSource, WatertightReportSnapshot,
};
use std::collections::BTreeMap;

/// 🏗️ Shared fixture for both the JSON and the `.remodeling` DSL round-trip tests: a scene that
/// exercises every optional/collection field at least once, so `assert_dsl_round_trip` (and the
/// pre-existing `populated_scene_roundtrips_through_json`) actually walk the full document shape
/// instead of just `default_remodeling_scene()`'s mostly-empty surface. Duplicated verbatim into every
/// taxonomy node that needs it (`🗣️dsl`, `🔧️op`, `🎒️pack`) since it is a private test-only builder.
fn populated_scene_fixture() -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    scene.streams.push(MediaStream {
        id: "stream-1".into(),
        name: "front".into(),
        kind: MediaKind::Video,
        camera_id: Some("cam-1".into()),
        sync_offset_ms: 12.5,
        fps_hint: 30.0,
        frames: vec![FrameRef { index: 0, timestamp_ms: 0.0, asset_id: "asset-1".into() }],
        source: Some(VideoSource { name: "front.mp4".into(), container: "mp4".into(), codec: VideoCodec::Avc, duration_ms: 6633.3, frame_count: 199, width: 1920, height: 1080 }),
    });
    let asset_one = ImageAsset { mime: "image/jpeg".into(), data: "abcd".into(), width: 4, height: 4 };
    let assets = BTreeMap::from([("asset-1".to_owned(), store_remodeling_asset("asset-1", &asset_one))]);
    scene.assets = from_json_str(&to_json_string(&assets), JsonMemberPolicy::Reject).expect("fixture asset map");
    scene.calibration.cameras.push(CameraCalibration {
        id: "cam-1".into(),
        label: "Front".into(),
        model: "brownConrady".into(),
        fx: 1000.0,
        fy: 1000.0,
        cx: 512.0,
        cy: 384.0,
        skew: 0.0,
        distortion: [0.01, -0.02, 0.0, 0.0, 0.0],
        rms_reprojection_px: Some(0.4),
        locked: false,
    });
    scene.calibration.rig.push(RigExtrinsic { camera_id: "cam-1".into(), ..RigExtrinsic::default() });
    scene.gcps.push(GroundControlPoint { id: "gcp-1".into(), name: "Corner".into(), world_position: [1.0, 2.0, 3.0], observations: vec![GcpObservation { stream_id: "stream-1".into(), frame_index: 0, pixel: [10.0, 20.0] }] });
    scene.params.ingest.min_sharpness = 0.4;
    scene.params.mesh.texture_size = 4096;
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]), colors: Some(ByteBuffer::from_u8_slice(&[255, 0, 0, 0, 255, 0])) });
    scene.results.dense =
        Some(DenseCloud { positions: Float32Buffer::from_f32_slice(&[0.0, 0.0, 0.0]), colors: Some(ByteBuffer::from_u8_slice(&[0, 0, 255])), confidence: Some(Float32Buffer::from_f32_slice(&[0.9])), classification: Some(ByteBuffer::from_u8_slice(&[2])) });
    scene.results.mesh = RemodelingMesh {
        mesh: mint_and_stash_mesh(semio_framework::mesh_from_kind("box")),
        source: MeshSource::Reconstructed,
        texture_asset_id: Some("tex-1".into()),
        watertight: Some(WatertightReportSnapshot {
            vertex_count: 512,
            triangle_count: 1020,
            boundary_edge_count: 0,
            boundary_loop_count: 0,
            non_manifold_edge_count: 0,
            non_manifold_vertex_count: 0,
            connected_components: 1,
            consistently_oriented: true,
            euler_characteristic: 2,
            genus: Some(0),
            signed_volume: 12.5,
            self_intersection_pairs: Some(0),
            closed_fallback_used: false,
            is_closed: true,
            is_two_manifold: true,
            is_watertight: true,
            filled_area_share: None,
        }),
    };
    scene.results.trajectory = Some(CameraTrajectory {
        poses: vec![
            CameraPosePreview { camera_id: "cam-1".into(), rotation_wxyz: [1.0, 0.0, 0.0, 0.0], translation: [0.0, 0.0, 0.0], capture: Some(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture { stream_id: "stream-1".into(), frame_index: 0, asset_id: "asset-1".into() }) },
            CameraPosePreview { camera_id: "cam-1".into(), rotation_wxyz: [0.999, 0.001, 0.0, 0.0], translation: [0.1, 0.0, 0.0], capture: None },
        ],
    });
    scene.results.tracks.push(MotionTrackSummary { id: "track-1".into(), length: 42, class: TrackClass::Moving, mean_speed: 1.2 });
    scene.results.geo = Some(GeoProducts { dsm_asset_id: Some("asset-dsm".into()), dtm_asset_id: Some("asset-dtm".into()), ortho_asset_id: Some("asset-ortho".into()) });
    scene.results.qc = Some(QcReportSnapshot {
        reprojection_rms_px: 0.5,
        gcp_checkpoint_rmse: Some(0.02),
        watertight: scene.results.mesh.watertight.clone(),
        mean_track_length: 6.0,
        registered_frame_ratio: 1.0,
        dense_coverage_ratio: 0.95,
        warnings: vec!["low overlap on frame 12".into()],
    });
    scene
}

#[semio_framework_async_macros::async_test]
async fn default_scene_has_placeholder_mesh() {
    let scene = default_remodeling_scene();
    assert_eq!(scene.results.mesh.source, MeshSource::Placeholder);
    let mesh = remodeling_mesh_workspace(&scene.results.mesh.mesh).expect("working-scene cache warm right after default_remodeling_scene()");
    assert!(!mesh.positions.is_empty());
    assert!(!mesh.indices.is_empty());
    assert_eq!(scene.results.mesh.watertight, None);
    assert!(scene.streams.is_empty());
    assert!(scene.assets.is_empty());
    assert!(scene.gcps.is_empty());
    assert_eq!(scene.results.sparse, None);
    assert_eq!(scene.results.dense, None);
    assert_eq!(scene.results.trajectory, None);
    assert!(scene.results.tracks.is_empty());
    assert_eq!(scene.results.geo, None);
    assert_eq!(scene.results.qc, None);
}

#[semio_framework_async_macros::async_test]
async fn scene_roundtrips_through_json() {
    let scene = default_remodeling_scene();
    let json = to_json_string(&scene);
    let parsed: RemodelingSnapshot = from_json_str(&json, JsonMemberPolicy::Reject).expect("deserialize");
    assert_eq!(parsed, scene);
}

#[semio_framework_async_macros::async_test]
async fn populated_scene_roundtrips_through_json() {
    let scene = populated_scene_fixture();
    let json = to_json_string(&scene);
    let parsed: RemodelingSnapshot = from_json_str(&json, JsonMemberPolicy::Reject).expect("deserialize");
    assert_eq!(parsed, scene);
}

#[semio_framework_async_macros::async_test]
async fn float32_buffer_roundtrips_exactly() {
    let values = vec![1.5_f32, -2.25, 3.0, f32::MIN_POSITIVE, -0.0];
    let packed = Float32Buffer::from_f32_slice(&values);
    let value = serde_json::to_value(&packed).expect("serialize");
    assert_eq!(value, serde_json::json!({"kind":"inline","values":values}));
    let parsed: Float32Buffer = serde_json::from_value(value).expect("deserialize");
    assert_eq!(parsed, packed);
    assert_eq!(parsed.to_f32_vec(), values);

    let empty = Float32Buffer::default();
    assert!(empty.is_empty());
    assert_eq!(empty.to_f32_vec(), Vec::<f32>::new());
}

#[semio_framework_async_macros::async_test]
async fn byte_buffer_roundtrips_exactly() {
    let values = vec![0_u8, 128, 255, 64];
    let packed = ByteBuffer::from_u8_slice(&values);
    let value = serde_json::to_value(&packed).expect("serialize");
    assert_eq!(value, serde_json::json!("AID/QA=="));
    let parsed: ByteBuffer = serde_json::from_value(value).expect("deserialize");
    assert_eq!(parsed, packed);
    assert_eq!(parsed.to_u8_vec(), values);

    let empty = ByteBuffer::default();
    assert!(empty.is_empty());
    assert_eq!(empty.to_u8_vec(), Vec::<u8>::new());
}

/// ⚖️ The neutral vectors: one base64 string in canonical JSON and serde, intrinsic octets in the value form and on the canonical tree,
/// no list of numbers admitted, and content ids that depend on the bytes alone.
#[semio_framework_async_macros::async_test]
async fn byte_buffers_are_base64_text_and_keep_their_content_ids() {
    use semio_framework_value::{DslValue, FromValue, ToValue};
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧮️buffers/🧫️fixtures/🔣️.json")).expect("law");
    for row in law["rows"].as_array().expect("rows") {
        let name = &row["name"];
        let mut digest = RemodelingContentDigest::default();
        for (hex, text) in row["hex"].as_array().expect("hex").iter().zip(row["base64"].as_array().expect("base64")) {
            let hex = hex.as_str().expect("hex leaf");
            let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("octet")).collect();
            let buffer = ByteBuffer::from_u8_slice(&bytes);
            assert_eq!(semio_framework_pack_json::to_json_string(&buffer), format!("\"{}\"", text.as_str().expect("text")), "{name}");
            assert_eq!(&serde_json::to_value(&buffer).expect("serde"), text, "{name}");
            assert_eq!(buffer.to_value(), DslValue::Bytes(bytes.clone()), "{name}");
            assert_eq!(ByteBuffer::from_value(DslValue::String(text.as_str().expect("text").to_string())).expect("base64"), buffer, "{name}");
            assert_eq!(semio_framework_pack_json::ArtifactCanonicalJsonTree::canonical_tree_octets(&buffer), Some(bytes.as_slice()), "{name}");
            digest.record(&ByteBuffer::from_value(DslValue::Bytes(bytes)).expect("octets").0);
        }
        let kind = match row["kind"].as_str() {
            Some("mesh") => RemodelingContentKind::Mesh,
            Some("image") => RemodelingContentKind::Image,
            _ => RemodelingContentKind::Sparse,
        };
        assert_eq!(digest.content_id(kind), row["contentId"].as_str().expect("content id"), "{name}");
    }
    for refused in law["refused"].as_array().expect("refused") {
        let value = match refused.as_str() {
            Some(text) => DslValue::String(text.to_string()),
            None => DslValue::Array(refused.as_array().expect("list").iter().map(|octet| DslValue::uint(octet.as_u64().expect("octet"))).collect()),
        };
        assert!(ByteBuffer::from_value(value).is_err(), "{refused}");
        assert!(serde_json::from_value::<ByteBuffer>(refused.clone()).is_err(), "{refused}");
    }
}


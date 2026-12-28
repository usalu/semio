use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_diff::*;
use semio_s_artifact_raster_raster_model::retire_raster_value_cold;
use semio_s_artifact_raster_raster_model::RasterImageAsset;

#[test]
fn raster_asset_capacity_matches_the_json_oracle() {
    let vectors: serde_json::Value = serde_json::from_str(runtime_fixture_text("../../../../🚪️io/📝️text/🔺️diff/🧪️tests/🧫️fixtures/🔣️asset-capacity.json")).expect("neutral capacity vectors");
    assert_eq!(vectors["capacity"].as_u64(), Some(semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY as u64));
    for vector in vectors["cases"].as_array().expect("cases") {
        let count = usize::try_from(vector["count"].as_u64().expect("count")).expect("bounded count");
        let oracle: serde_json::Map<String, serde_json::Value> = (0..count).map(|index| (format!("asset-{index:03}"), serde_json::json!({"schema":"stdio.semio.image","width":0,"height":0,"colorspace":"rgb","bitDepth":0,"frames":[],"icc":null,"metadata":[]}))).collect();
        let delta: RasterAssetsDelta = semio_framework_pack_json::from_json_str(&serde_json::json!({"entries":oracle}).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("first-party input");
        let diff = RasterDiff { assets: Some(delta), ..Default::default() };
        let base = RasterSnapshot::default();
        match protocol::apply_diff_cold(&diff, &base) {
            Ok(snapshot) => {
                let observed = snapshot.assets.keys().cloned().collect::<Vec<_>>();
                retire_raster_value_cold(snapshot);
                assert_eq!(vector["accepted"], true, "oversized input must fail before creating an owner");
                assert_eq!(observed, oracle.keys().cloned().collect::<Vec<_>>());
            }
            Err(error) => {
                assert_eq!(vector["accepted"], false, "{error}");
                assert!(error.to_string().contains("raster-map.item-capacity"));
            }
        }
        assert!(base.assets.is_empty());
        assert_eq!(diff.assets.as_ref().expect("delta").entries.len(), count);
    }
    let unsupported = RasterImageAsset { mime: "application/octet-stream".into(), data: Vec::new() };
    assert!(semio_s_artifact_raster_raster_io::semio_image_snapshot_from_raster_asset(&unsupported).is_err());
}


#[test]
fn cold_diff_replaces_a_populated_snapshot_without_implicit_map_drop() {
    let delta: RasterAssetsDelta = semio_framework_pack_json::from_json_str(r#"{"entries":{"asset":{"schema":"stdio.semio.image","width":0,"height":0,"colorspace":"rgb","bitDepth":0,"frames":[],"icc":null,"metadata":[]}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let initial = protocol::apply_diff_cold(&RasterDiff { assets: Some(delta), ..Default::default() }, &RasterSnapshot::default()).unwrap();
    let reapplied = protocol::apply_diff_cold(&RasterDiff::default(), &initial).unwrap();
    assert!(reapplied.assets.contains_key("asset"));
    retire_raster_value_cold(reapplied);
    retire_raster_value_cold(initial);
}

#[test]
fn pixel_dimension_inverse_preserves_optional_extents_and_image_reference() {
    use protocol::{ColdDiffAlgebra, MutationDiff};
    use semio_s_artifact_raster_raster_model::{RasterLayerNode, RasterLayerPatch, RasterPixelContent, RasterTransform};
    for (width, height) in [(None, None), (Some(512), Some(512)), (None, Some(9))] {
        let mut base = RasterSnapshot::default();
        base.layers.push(RasterLayerNode::Pixel { id: "pixel".into(), name: "Pixel".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width, height, image_key: Some("asset".into()), content: None, style: None });
        let forward = diff_patch_layer("pixel", RasterLayerPatch { width: Some(256), height: Some(128), ..Default::default() });
        let inverse = forward.inverse(&base);
        let expected = diff_patch_layer("pixel", RasterLayerPatch { pixel_content: Some(RasterPixelContent { image_key: Some("asset".into()), width, height }), ..Default::default() });
        assert_eq!(inverse, expected);
        let changed = protocol::apply_diff_cold(&forward, &base).unwrap();
        let restored = protocol::apply_diff_cold(&inverse, &changed).unwrap();
        assert_eq!(restored, base);
        for value in [forward, inverse, expected] { value.retire_cold(); }
        for value in [base, changed, restored] { retire_raster_value_cold(value).unwrap(); }
    }
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}

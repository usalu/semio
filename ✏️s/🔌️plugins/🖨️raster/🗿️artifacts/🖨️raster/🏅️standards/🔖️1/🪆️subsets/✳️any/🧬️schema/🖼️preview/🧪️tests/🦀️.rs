//! 🧪️ The derived image keeps exact source custody and refuses stale publication.
use super::*;
use crate::retire_raster_value_cold;
use semio_framework_value_native_owned::owned::NativeReceiveMap;

#[test]
fn preview_is_published_only_for_its_exact_current_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let source = &fixture["source"];
    let captured = RasterPreviewVersion { base_revision: source["baseRevision"].as_u64().unwrap(), generation: source["generation"].as_u64().unwrap(), canonical_revision: [source["revisionByte"].as_u64().unwrap() as u8; 32], asset_digest: [source["assetByte"].as_u64().unwrap() as u8; 8] };
    let image = std::sync::Arc::new(SemioImageSnapshot::default());
    let replacement = std::sync::Arc::new(SemioImageSnapshot::default());
    for case in fixture["cases"].as_array().unwrap() {
        let current = RasterPreviewVersion { base_revision: case["baseRevision"].as_u64().unwrap(), generation: case["generation"].as_u64().unwrap(), canonical_revision: [case["revisionByte"].as_u64().unwrap() as u8; 32], asset_digest: [case["assetByte"].as_u64().unwrap() as u8; 8] };
        let actual = if case["source"] == "same" { image.as_ref() } else { replacement.as_ref() };
        let payload = RasterImagePayload::from_native(image.clone());
        let mut cells = [[0; 4]; 256];
        cells[0] = std::array::from_fn(|i| fixture["previewCell"][i].as_u64().unwrap() as u8);
        let demand = RasterPreviewImage::pair_demands();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: if case["grant"].as_bool() == Some(false) { demand.copy_bytes - 1 } else { demand.copy_bytes }, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
        let turn = RasterPreviewImage::admit(payload, cells, captured, current, actual, grant);
        assert_eq!(turn.work, u128::from(case["published"].as_bool().unwrap()));
        match turn.result {
            Ok((owner, receipt)) => {
                assert_eq!(receipt.copied_bytes, demand.copy_bytes);
                assert!(case["published"].as_bool().unwrap());
                assert!(std::ptr::eq(owner.image(), image.as_ref()));
                assert_eq!(owner.cells()[0], cells[0]);
                assert_eq!(owner.version(), captured);
                retire_raster_value_cold(owner).unwrap();
            }
            Err((payload, returned)) => {
                assert!(!case["published"].as_bool().unwrap());
                assert!(std::ptr::eq(payload.image(), image.as_ref()));
                assert_eq!(returned, cells);
                retire_raster_value_cold(payload).unwrap();
            }
        }
    }
}

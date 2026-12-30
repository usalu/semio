//! 🧪️ Canonical field hashing matches independent Node crypto across arbitrary byte grants.
use semio_s_artifact_raster_raster_model::{
    raster_image_child_id, raster_image_content_id, raster_image_key, semio_image_from_rgba8,
    RasterImageContentEquality, RasterImageContentHash, SemioImageSnapshot,
    RASTER_IMAGE_CHILD_ID_BYTES, RASTER_IMAGE_KEY_BYTES,
};

#[path="🟰️equality.rs"]
mod equality;

#[test]
fn canonical_image_hash_matches_the_independent_neutral_digest_per_byte_grant() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let image: SemioImageSnapshot = semio_framework_pack_json::from_json_str(&fixture["image"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for grant in fixture["grants"].as_array().unwrap() {
        let budget = grant.as_u64().unwrap() as usize;
        let mut work = RasterImageContentHash::new();
        let mut turns = 0;
        loop {
            let progress = work.advance(&image,budget).unwrap();
            assert!(progress.processed_bytes <= budget);
            turns += 1;
            assert!(turns < 10_000);
            if progress.done { break; }
        }
        let bytes = work.finish().unwrap();
        let digest = bytes.map(|byte| format!("{byte:02x}")).join("");
        assert_eq!(digest,fixture["digest"].as_str().unwrap());
        assert_eq!(raster_image_content_id("probe",&image),format!("probe-{digest}"));
        let key = raster_image_key(bytes);
        assert_eq!(key,format!("image-{digest}"));
        assert_eq!(key.len(),RASTER_IMAGE_KEY_BYTES);
        assert_eq!(key.capacity(),RASTER_IMAGE_KEY_BYTES);
        let child=raster_image_child_id(bytes);
        assert_eq!(child,format!("raster-asset-{digest}"));
        assert_eq!(child.len(),RASTER_IMAGE_CHILD_ID_BYTES);
        assert_eq!(child.capacity(),RASTER_IMAGE_CHILD_ID_BYTES);
    }
}

#[test]
fn checkpointed_child_keeps_independent_digest_and_cancels_within_bytes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let image: SemioImageSnapshot = semio_framework_pack_json::from_json_str(&fixture["image"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let original = semio_s_artifact_raster_raster_model::image_content_child_handle("fixture", &image);
    let checked = semio_s_artifact_raster_raster_model::image_content_child_handle_with("fixture", &image, &mut || Ok::<(), ()>(())).unwrap();
    assert_eq!(checked.child_id, original.child_id);
    assert_eq!(checked.child_id, format!("raster-asset-{}", fixture["digest"].as_str().unwrap()));
    assert_eq!(checked.target.artifact_id, original.target.artifact_id);
    let image = semio_image_from_rgba8(256, 256, vec![17; 256 * 256 * 4]);
    let mut calls = 0;
    let result = semio_s_artifact_raster_raster_model::image_content_child_handle_with("large", &image, &mut || { calls += 1; if calls == 2 { Err("cancel") } else { Ok(()) } });
    assert!(matches!(result, Err("cancel")));
    assert_eq!(calls, 2);
    let original = semio_s_artifact_raster_raster_model::image_content_child_handle("large", &image);
    let mut turns = 0;
    let checked = semio_s_artifact_raster_raster_model::image_content_child_handle_with("large", &image, &mut || { turns += 1; Ok::<(), ()>(()) }).unwrap();
    assert!(turns > 2);
    assert_eq!(checked.child_id, original.child_id);
}

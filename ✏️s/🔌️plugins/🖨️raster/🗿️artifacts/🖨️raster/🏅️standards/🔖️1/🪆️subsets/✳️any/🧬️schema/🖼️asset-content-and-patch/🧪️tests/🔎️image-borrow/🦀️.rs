//! 🔎️ A Raster child read never clones or substitutes its immutable image owner.
use super::*;

#[test]
fn borrowed_image_is_exact_and_preserves_owner_count() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let image = std::sync::Arc::new(SemioImageSnapshot::default());
    for case in fixture["cases"].as_array().unwrap() {
        let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: "image".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "image".into() } };
        let mut child = RasterAssetChild::new("identity".into(), target);
        match case["owner"].as_str().unwrap() {
            "image" => child.set_local_owner(image.clone()),
            "other" => child.set_local_owner(std::sync::Arc::new(7_u8)),
            "absent" => (),
            _ => panic!("unknown owner"),
        }
        let count = std::sync::Arc::strong_count(&image);
        let found = raster_asset_image_ref(&child);
        assert_eq!(found.is_some(), case["available"].as_bool().unwrap());
        if let Some(found) = found { assert!(std::ptr::eq(found, image.as_ref())); }
        assert_eq!(std::sync::Arc::strong_count(&image), count);
    }
}

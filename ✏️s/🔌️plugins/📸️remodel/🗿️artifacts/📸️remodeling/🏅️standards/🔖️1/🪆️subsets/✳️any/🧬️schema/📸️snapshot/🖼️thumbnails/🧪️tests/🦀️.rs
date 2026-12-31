use super::*;
use crate::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, ByteBuffer, RemodelingContentDigest, RemodelingContentKind, RemodelingDurableArtifact, RemodelingDurableArtifactStore};

#[test]
fn neutral_cases_bound_thumbnail_manifests() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let number = |name| case[name].as_u64().unwrap() as u32;
        let blob = ThumbnailBlob { content_id: "content".into(), mime: "image/png".into(), width: number("width"), height: number("height"), byte_length: number("bytes"), leaf_count: number("leaves") };
        assert_eq!(blob.within_limits(), case["valid"].as_bool().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn bounded_reader_rejects_bad_content_and_never_uses_an_original() {
    let bytes = vec![7u8; 5000];
    let mut digest = RemodelingContentDigest::default();
    digest.record(&bytes);
    let id = digest.content_id(RemodelingContentKind::Image);
    let mut store = RemodelingDurableArtifactStore::new();
    store.cold_insert(id.clone(), RemodelingDurableArtifact { kind: "image".into(), mime: Some("image/png".into()), width: 20, height: 10, chunks: bytes.chunks(4096).map(ByteBuffer::from_u8_slice).collect() });
    let blob = ThumbnailBlob { content_id: id, mime: "image/png".into(), width: 20, height: 10, byte_length: 5000, leaf_count: 2 };
    assert_eq!(read_thumbnail_blob(&store, &blob).unwrap(), bytes);
    let mut bad = blob.clone(); bad.byte_length = 4999;
    assert!(read_thumbnail_blob(&store, &bad).is_none());
    bad = blob.clone(); bad.content_id.push('x');
    assert!(read_thumbnail_blob(&store, &bad).is_none());
    let mut corrupted = RemodelingDurableArtifactStore::new();
    let mut changed = bytes.clone(); changed[0] ^= 1;
    corrupted.cold_insert(blob.content_id.clone(), RemodelingDurableArtifact { kind: "image".into(), mime: Some("image/png".into()), width: 20, height: 10, chunks: changed.chunks(4096).map(ByteBuffer::from_u8_slice).collect() });
    assert!(read_thumbnail_blob(&corrupted, &blob).is_none());
    let mut oversized = RemodelingDurableArtifactStore::new();
    oversized.cold_insert(blob.content_id.clone(), RemodelingDurableArtifact { kind: "image".into(), mime: Some("image/png".into()), width: 20, height: 10, chunks: vec![ByteBuffer::from_u8_slice(&[0; 4097]), ByteBuffer::from_u8_slice(&[0; 903])] });
    assert!(read_thumbnail_blob(&oversized, &blob).is_none());
}

#[test]
fn binding_must_have_one_bounded_result() {
    let blob = ThumbnailBlob { content_id: "content-1".into(), mime: "image/png".into(), width: 1, height: 1, byte_length: 1, leaf_count: 1 };
    let mut binding = ThumbnailBinding { source_content_id: "source-1".into(), recipe: "rgba-box-png-v1".into(), blob: Some(blob), failure: None };
    assert!(binding.within_limits());
    binding.failure = Some("encode-failed".into());
    assert!(!binding.within_limits());
    binding.blob = None;
    assert!(binding.within_limits());
    binding.failure = None;
    assert!(!binding.within_limits());
    binding.failure = Some("invalid code".into());
    assert!(!binding.within_limits());
}

#[test]
fn first_committed_binding_wins_and_replaced_sources_refuse_late_results() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/↔️binding.json")).expect("fixture");
    let binding = |code: &str| ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some(code.into()) };
    for case in fixture["cases"].as_array().expect("cases") {
        let proposed = binding(case["candidate"].as_str().unwrap());
        let existing = case["existing"].as_str().map(binding);
        let result = plan_thumbnail_binding_identity(case["current"].as_str(), existing.as_ref(), &proposed);
        let word = match result { ThumbnailBindingPlan::Insert => "insert", ThumbnailBindingPlan::Unchanged => "unchanged", ThumbnailBindingPlan::Conflict => "conflict", ThumbnailBindingPlan::Stale => "stale", ThumbnailBindingPlan::Invalid => "invalid" };
        assert_eq!(word, case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn indexed_lookup_separates_source_recipe_pairs_and_refuses_miskeyed_entries() {
    let mut store = ThumbnailBindingStore::new();
    let binding = ThumbnailBinding { source_content_id: "a".into(), recipe: "bc".into(), blob: None, failure: Some("failed".into()) };
    let key = thumbnail_binding_key("a", "bc").expect("key");
    assert_ne!(key, thumbnail_binding_key("ab", "c").expect("other key"));
    store.cold_insert(key, binding.clone());
    assert_eq!(find_thumbnail_binding(&store, "a", "bc"), Some(&binding));
    assert!(find_thumbnail_binding(&store, "ab", "c").is_none());
    store.cold_insert(thumbnail_binding_key("ab", "c").unwrap(), binding);
    assert!(find_thumbnail_binding(&store, "ab", "c").is_none());
}

#[test]
fn asset_lookup_uses_the_current_source_identity_without_opening_it() {
    let mut scene = RemodelingSnapshot::default();
    scene.assets.cold_insert("frame".into(), committed_remodeling_asset_handle("frame", "source-a"));
    let mut bindings = ThumbnailBindingStore::new();
    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
    bindings.cold_insert(thumbnail_binding_key("source-a", "rgba-box-png-v1").unwrap(), binding.clone());
    assert_eq!(find_asset_thumbnail_binding(&scene, &bindings, "frame", "rgba-box-png-v1"), Some(&binding));
    scene.assets.cold_insert("frame".into(), committed_remodeling_asset_handle("frame", "source-b"));
    assert!(find_asset_thumbnail_binding(&scene, &bindings, "frame", "rgba-box-png-v1").is_none());
}

use super::*;

#[test]
fn neutral_fixture_preserves_original_and_independent_consumers() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let input = fixture["url"].as_str().unwrap().to_owned();
    let pointer = input.as_ptr();
    let source = RetainedSource::new(input, 1024).unwrap();
    assert_eq!(source.bytes().as_ptr(), pointer);
    let mut first = source.reader(fixture["pageBytes"].as_u64().unwrap() as usize).unwrap();
    let mut second = source.reader(1024).unwrap();
    assert_eq!(first.next().unwrap(), fixture["pages"][0].as_str().unwrap().as_bytes());
    first.cancel();
    assert!(first.next().is_none());
    assert_eq!(second.next().unwrap(), source.bytes());
    assert!(second.next().is_none());
    let mut replay = source.reader(fixture["pageBytes"].as_u64().unwrap() as usize).unwrap();
    let mut pages = Vec::new();
    while let Some(page) = replay.next() { pages.push(std::str::from_utf8(page).unwrap().to_owned()); }
    assert_eq!(pages, fixture["pages"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>());
}

#[test]
fn refusal_returns_original_and_small_pages_are_bounded() {
    let input = "data:application/octet-stream;base64,QUJD".to_owned();
    let pointer = input.as_ptr();
    let rejected = RetainedSource::new(input, 8).unwrap_err();
    assert_eq!(rejected.as_ptr(), pointer);
    assert!(RetainedSource::new("https://example.test/a.glb".into(), 1024).is_err());
}

#[test]
fn shared_request_range_preserves_backing_and_validates_bounds() {
    let backing = std::sync::Arc::new("prefix:data:model/gltf-binary;base64,Z2xURg==:suffix".to_owned());
    let start = "prefix:".len();
    let end = backing.len() - ":suffix".len();
    let source = RetainedSource::from_backing(backing.clone(), start..end, 1024).unwrap();
    assert_eq!(source.bytes(), b"data:model/gltf-binary;base64,Z2xURg==");
    assert_eq!(source.bytes().as_ptr(), backing.as_bytes()[start..].as_ptr());
    let refused = RetainedSource::from_backing(backing.clone(), 0..backing.len() + 1, 1024).unwrap_err();
    assert!(std::sync::Arc::ptr_eq(&refused, &backing));
}

#[test]
fn request_owners_share_exact_source_and_cancel_independently() {
    use super::super::{WorldAssetIoAuthority, WorldAssetRequestKind};
    let source = RetainedSource::new("data:model/gltf-binary;base64,Z2xURg==".into(), 1024).unwrap();
    let pointer = source.bytes().as_ptr();
    let mut authority = WorldAssetIoAuthority::default();
    let first = authority.reserve_inline_request(1, 1, WorldAssetRequestKind::Glb, "asset:inline:first", source.clone()).unwrap();
    let second = authority.reserve_inline_request(2, 1, WorldAssetRequestKind::Glb, "asset:inline:second", source.clone()).unwrap();
    let one = authority.take_next().unwrap();
    let two = authority.take_next().unwrap();
    assert_eq!(one.inline_source().unwrap().bytes().as_ptr(), pointer);
    assert_eq!(two.inline_source().unwrap().bytes(), source.bytes());
    assert!(authority.cancel_request(first));
    assert!(authority.cancellation_requested(first));
    assert!(!authority.cancellation_requested(second));
    authority.return_owner(one).unwrap();
    assert_eq!(two.inline_source().unwrap().bytes(), source.bytes());
    authority.cancel_request(second);
    authority.return_owner(two).unwrap();
    while authority.retire_cancelled_step() {}
    assert!(authority.terminal_is_empty());
}

from pathlib import Path
import base64
import os

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").exists())
authority = next(root.glob("*framework/*products/*os/*modules/*infinite/*world/*scene/*asset-io/🦀️.rs"))
fixture = next(root.glob("*framework/*modules/*assets/*abbau-aufbau/*forest-left.glb"))
generated = ticket / "🗑️generated" / "world-data-url"
generated.mkdir(parents=True, exist_ok=True)
source = authority.read_text()
source = source[source.index("pub const WORLD_ASSET_REQUEST_CAPACITY"):source.index("pub fn reserve_world3d_asset(")]
encoded = "data:model/gltf-binary;base64," + base64.b64encode(fixture.read_bytes()).decode()
(generated / "fixture.txt").write_text(encoded)
head = r'''extern crate self as semio_framework_async_slots;
extern crate self as semio_framework_job;
#[derive(Debug)] pub struct OriginalSuppliedJobPage(Vec<u8>);
impl OriginalSuppliedJobPage { pub fn bytes(&self) -> &[u8] { &self.0 } }
pub fn boxed_fixed_slots<T, const N: usize>(mut f: impl FnMut() -> Option<T>) -> Box<[Option<T>; N]> { Box::new(std::array::from_fn(|_| f())) }
pub struct WorldReferenceRecord { pub url: Option<String> }
'''
retained_path = os.path.relpath(authority.parent / "📦️retained-source" / "🦀️.rs", generated)
head += f'#[path = "{retained_path}"] mod retained_source; pub use retained_source::{{RetainedSource, SourceReader}};\n'
tests = r'''
#[test] fn tiny_data_url_is_admitted() {
    let mut authority = WorldAssetIoAuthority::default();
    assert!(authority.reserve_request(1, 1, WorldAssetRequestKind::Glb, "data:model/gltf-binary;base64,Z2xURg==").is_ok());
}
#[test] fn realistic_persisted_glb_data_url_is_admitted() {
    let mut authority = WorldAssetIoAuthority::default();
    let url = include_str!("fixture.txt");
    assert!(url.len() > WORLD_ASSET_URL_BYTE_CAPACITY);
    assert!(authority.reserve_request(1, 1, WorldAssetRequestKind::Glb, url).is_ok(), "persisted GLB data URI was refused");
}
#[test] fn oversized_network_url_remains_bounded() {
    let mut authority = WorldAssetIoAuthority::default();
    let url = format!("https://example.test/{}", "x".repeat(WORLD_ASSET_URL_BYTE_CAPACITY));
    assert!(matches!(authority.reserve_request(1, 1, WorldAssetRequestKind::Glb, &url), Err(WorldAssetFault::UrlCapacity)));
}
'''
tests += r'''
#[test] fn shared_inline_owners_cancel_independently() {
    let text = include_str!("fixture.txt").to_owned();
    let ptr = text.as_ptr();
    let source = RetainedSource::new(text, 200_000).unwrap();
    assert_eq!(source.bytes().as_ptr(), ptr);
    let mut authority = WorldAssetIoAuthority::default();
    let first = authority.reserve_inline_request(1, 1, WorldAssetRequestKind::Glb, "asset:inline:first", source.clone()).unwrap();
    let second = authority.reserve_inline_request(2, 1, WorldAssetRequestKind::Glb, "asset:inline:second", source.clone()).unwrap();
    let one = authority.take_next().unwrap();
    let two = authority.take_next().unwrap();
    assert_eq!(one.inline_source().unwrap().bytes().as_ptr(), ptr);
    assert_eq!(two.inline_source().unwrap().bytes(), source.bytes());
    assert!(authority.cancel_request(first));
    assert!(!authority.cancellation_requested(second));
    authority.return_owner(one).unwrap();
    assert_eq!(two.inline_source().unwrap().bytes(), source.bytes());
    authority.cancel_request(second);
    authority.return_owner(two).unwrap();
    while authority.retire_cancelled_step() {}
    assert!(authority.terminal_is_empty());
}
#[test] fn replacing_inline_source_cancels_the_old_owner() {
    let mut authority = WorldAssetIoAuthority::default();
    let handle = "asset:inline:mesh-a";
    let original = include_str!("fixture.txt").to_owned();
    assert!(authority.retain_inline_source(handle, original.clone()).unwrap());
    let old = authority.reserve_inline_handle(1, 1, WorldAssetRequestKind::Glb, handle).unwrap();
    let old_owner = authority.take_next().unwrap();
    assert!(!authority.retain_inline_source(handle, original.clone()).unwrap());
    assert!(authority.retain_inline_source(handle, "data:model/gltf-binary;base64,Z2xURg==".into()).unwrap());
    assert!(authority.cancellation_requested(old));
    assert_eq!(old_owner.inline_source().unwrap().bytes(), original.as_bytes());
    authority.return_owner(old_owner).unwrap();
    while authority.retire_cancelled_step() {}
    let next = authority.reserve_inline_handle(2, 2, WorldAssetRequestKind::Glb, handle).unwrap();
    let next_owner = authority.take_next().unwrap();
    assert_ne!(next_owner.inline_source().unwrap().bytes(), original.as_bytes());
    authority.cancel_request(next);
    authority.return_owner(next_owner).unwrap();
    while authority.retire_cancelled_step() {}
    authority.begin_close();
    while !authority.close_step() {}
    assert!(authority.terminal_is_empty());
}
'''
(generated / "probe.rs").write_text(head + source + tests)
print(f"source GLB {fixture.stat().st_size} bytes, encoded URI {len(encoded)} bytes; {generated.relative_to(root)}")

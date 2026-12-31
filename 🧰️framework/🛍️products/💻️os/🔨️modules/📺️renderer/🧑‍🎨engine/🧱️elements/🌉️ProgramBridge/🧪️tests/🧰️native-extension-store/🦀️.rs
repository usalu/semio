//! 🧰️ LAW: the native extension store answers the shared door contract while keeping its immutable packages in a native-only namespace.

use semio_os_kernel as store;
use semio_renderer_wgpu_native_extension_store::{
    directory_name_is_plain, extension_publication_lock, native_extension_install_package,
    native_extension_install_root, native_extension_records, native_extension_store_answer,
    native_extension_uninstall, sha256_hex, verify_extension_evidence,
    NATIVE_EXTENSION_BACKEND_DIRECTORY, NATIVE_EXTENSION_CAPABILITIES_FILE,
    NATIVE_EXTENSION_COMPONENT_FILE, NATIVE_EXTENSION_INSTALL_META, NATIVE_EXTENSION_PACKAGES,
    NATIVE_EXTENSION_WATCH_MARKER,
};
use semio_renderer_wgpu_program_bridge::{
    describe_native_extension, pin_current_native_extensions, prepare_native_extension,
    try_pin_current_native_extensions,
};
use std::path::{Path, PathBuf};
use std::future::Future;
use std::task::{Context, Poll, Waker};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut cx = Context::from_waker(Waker::noop());
    for _ in 0..1_000_000 {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
    panic!("the store door never settled");
}

struct Root(PathBuf);

impl Root {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("semio-extension-store-law-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn answer(root: &Path, request: serde_json::Value) -> Result<serde_json::Value, String> {
    block_on(native_extension_store_answer(&request, root))
}

fn sample_package(component: &[u8]) -> Vec<u8> {
    use semio_framework_value::ToValue;
    use semio_os_kernel::os_component_receipt::{ComponentProfileV1, ComponentReceiptV1, COMPONENT_RECEIPT_SCHEMA, COMPONENT_TARGET};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/📦️archive.json")).unwrap();
    let manifest_json = serde_json::to_vec(&fixture["manifest"]).unwrap();
    let manifest_value = semio_framework_pack_json::parse_bytes(&manifest_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let manifest = semio_os_extension::ExtensionPackageManifest::from_json(&manifest_value).unwrap();
    let descriptor_json = serde_json::to_vec(&fixture["descriptor"]).unwrap();
    let descriptor: semio_framework::manifest::PackageDescriptor = serde_json::from_slice(&descriptor_json).unwrap();
    let descriptor_pack = store::pack_rt::encode_wire_value(&descriptor.to_value());
    let receipt = ComponentReceiptV1 { schema: COMPONENT_RECEIPT_SCHEMA.into(), plugin_id: manifest.extension_id.clone(), package_id: descriptor.package_id, profile: ComponentProfileV1::Prototype, target: COMPONENT_TARGET.into(), wasm_sha256: sha256_hex(component), wasm_bytes: component.len() as u64, semantic_descriptor_sha256: sha256_hex(&descriptor_pack), toolchain: format!("rustc 1.80.0 ({})", "0".repeat(40)), source_tree_digest: "0".repeat(64), provenance_sha256: "1".repeat(64) };
    let evidence = semio_os_extension::ExtensionPackageEvidence { descriptor_json, descriptor_pack, receipt: receipt.encode_canonical() };
    block_on(semio_os_extension::pack(&manifest, component, &evidence, &[])).expect("the sample package packs")
}

#[test]
fn an_sxt_install_materializes_the_store_layout_and_lists_uninstalls_like_the_browser_door() {
    let root = Root::new("install");
    let store = root.0.join("store");
    assert_eq!(answer(&store, serde_json::json!({ "op": "extension-store-list" })).unwrap(), serde_json::json!({ "extensions": [] }), "an absent store lists nothing");
    assert_eq!(answer(&store, serde_json::json!({ "op": "extension-store-install-file" })).unwrap(), serde_json::json!({ "cancelled": true }), "no picked file is a cancelled pick");

    let package = root.0.join("flow-math.sxt");
    let component = b"\0asm-law-component";
    std::fs::write(&package, sample_package(component)).unwrap();
    let installed = answer(&store, serde_json::json!({ "op": "extension-store-install-file", "path": package })).unwrap();
    let record = &installed["extension"];
    assert_eq!((record["extensionId"].as_str(), record["directoryName"].as_str(), record["version"].as_str(), record["extends"].as_str()), (Some("fixture"), Some("🧩️fixture"), Some("1.0.0"), Some("space")));
    let hash = record["packageHash"].as_str().unwrap();
    assert_eq!(hash.len(), 64);
    assert_eq!(record["moduleUrl"], format!("/🧩️extension-modules/🧊️native/📦️packages/🧩️fixture/{hash}/component.wasm"));
    let generation = store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join("📦️packages").join("🧩️fixture").join(hash);
    assert!(record["packageHash"].as_str().is_some_and(|hash| !hash.is_empty()) && record["installedAt"].is_u64());
    assert_eq!(std::fs::read(generation.join(NATIVE_EXTENSION_COMPONENT_FILE)).unwrap(), component, "the raw component is what the native host loads");
    assert!(store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join(NATIVE_EXTENSION_WATCH_MARKER).is_file(), "the watch marker the store's stream reads");
    assert_eq!(serde_json::from_slice::<Vec<String>>(&std::fs::read(generation.join(NATIVE_EXTENSION_CAPABILITIES_FILE)).unwrap()).unwrap(), Vec::<String>::new(), "the package's requested capabilities travel beside the record, to be scoped to the host's grants at activation");

    assert_eq!(answer(&store, serde_json::json!({ "op": "extension-store-list" })).unwrap(), serde_json::json!({ "extensions": [record] }), "the listed record is the installed record");
    assert_eq!(answer(&store, serde_json::json!({ "op": "extension-store-install-url", "url": format!("file://{}", package.display()) })).unwrap()["extension"], *record, "a file:// URL is the same install, idempotent");

    assert_eq!(answer(&store, serde_json::json!({ "op": "extension-store-uninstall", "extensionId": "fixture" })).unwrap(), serde_json::json!({ "extensionId": "fixture" }));
    assert_eq!(std::fs::read(generation.join(NATIVE_EXTENSION_COMPONENT_FILE)).unwrap(), component);
    assert!(!store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join("📦️packages").join("🧩️fixture").join(NATIVE_EXTENSION_INSTALL_META).exists());
    assert_eq!(answer(&store, serde_json::json!({ "op": "extension-store-list" })).unwrap(), serde_json::json!({ "extensions": [] }));
}

#[test]
fn publication_contention_never_blocks_and_guard_holds_the_same_lock() {
    let root = Root::new("contention");
    let store = root.0.join("custom");
    let packages = store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join(NATIVE_EXTENSION_PACKAGES);
    std::fs::create_dir_all(&packages).unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️publication-contention.json")).unwrap();
    let writer = extension_publication_lock(&packages, true).unwrap();
    assert_eq!(try_pin_current_native_extensions(&store, &[]).unwrap().is_some(), cases[0]["available"].as_bool().unwrap());
    drop(writer);
    let publication = try_pin_current_native_extensions(&store, &[]).unwrap();
    assert_eq!(publication.is_some(), cases[1]["available"].as_bool().unwrap());
    let publication = publication.expect("publication proceeds after the writer releases custody");
    let contender = std::fs::OpenOptions::new().read(true).write(true).open(packages.join(".native-publication")).unwrap();
    assert!(matches!(contender.try_lock(), Err(std::fs::TryLockError::WouldBlock)));
    drop(publication);
    contender.try_lock().expect("writer proceeds after publication ends");
}

#[test]
fn native_and_browser_packages_are_disjoint_at_the_same_custom_base() {
    let root = Root::new("backend-namespace");
    let store = root.0.join("custom");
    let layout: serde_json::Value = serde_json::from_str(include_str!("🔣️backend-namespace.json")).unwrap();
    assert_eq!(layout["native"], NATIVE_EXTENSION_BACKEND_DIRECTORY);
    assert_eq!(layout["packages"], NATIVE_EXTENSION_PACKAGES);
    let browser = store.join(layout["packages"].as_str().unwrap()).join("🧩️fixture");
    std::fs::create_dir_all(&browser).unwrap();
    let browser_pointer = browser.join(NATIVE_EXTENSION_INSTALL_META);
    let sentinel = br#"{"owner":"browser"}"#;
    std::fs::write(&browser_pointer, sentinel).unwrap();
    let package = sample_package(b"\0asmnative");
    let installed = block_on(native_extension_install_package(&store, &package)).unwrap();
    assert_eq!(native_extension_records(&store).unwrap(), vec![installed.clone()]);
    assert_eq!(std::fs::read(&browser_pointer).unwrap(), sentinel);
    native_extension_uninstall(&store, &installed.extension_id).unwrap();
    assert!(native_extension_records(&store).unwrap().is_empty());
    assert_eq!(std::fs::read(&browser_pointer).unwrap(), sentinel);
}

#[test]
fn the_door_refuses_what_the_browser_door_refuses() {
    let root = Root::new("refuse");
    let store = root.0.join("store");
    assert!(answer(&store, serde_json::json!({ "op": "extension-store-uninstall" })).unwrap_err().contains("extensionId"));
    assert!(answer(&store, serde_json::json!({ "op": "extension-store-install-url", "url": "https://example.test/a.sxt" })).is_err(), "a native host moves no package bytes over the network here");
    assert!(answer(&store, serde_json::json!({ "op": "nope" })).is_err());
    let garbage = root.0.join("garbage.sxt");
    std::fs::write(&garbage, b"not a package").unwrap();
    assert!(answer(&store, serde_json::json!({ "op": "extension-store-install-file", "path": garbage })).unwrap_err().contains("extension package"));
    let mismatched = store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join("📦️packages").join("📥️wrong");
    std::fs::create_dir_all(&mismatched).unwrap();
    std::fs::write(mismatched.join(NATIVE_EXTENSION_INSTALL_META), r#"{"extensionId":"x","directoryName":"other","version":"1","label":{"native":{"en":"X","de":"X"},"reuse":{"en":"X","de":"X"}},"extends":"flow","moduleUrl":"/m","packageHash":"h","installedAt":1}"#).unwrap();
    assert!(answer(&store, serde_json::json!({ "op": "extension-store-list" })).unwrap_err().contains("identity mismatch"), "a record must name its own directory");
}

#[test]
fn the_install_root_sits_beside_the_plugin_modules_root() {
    assert_eq!(native_extension_install_root(Path::new("/app/🔌️plugin-modules")), PathBuf::from("/app/🧩️extension-modules"));
}

#[test]
fn directory_segments_are_portable() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️paths.json")).unwrap();
    for (field, expected) in [("accepted", true), ("rejected", false)] {
        for row in rows[field].as_array().unwrap() {
            let name = row.as_str().unwrap();
            assert_eq!(directory_name_is_plain(name), expected, "{name}");
        }
    }
}

#[test]
fn replacing_and_uninstalling_keep_immutable_generations() {
    let root = Root::new("generations");
    let store = root.0.join("store");
    let first = block_on(native_extension_install_package(&store, &sample_package(b"\0asmfirst"))).unwrap();
    let old = store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join("📦️packages").join(&first.directory_name).join(&first.package_hash);
    let second = block_on(native_extension_install_package(&store, &sample_package(b"\0asmsecond"))).unwrap();
    let new = store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join("📦️packages").join(&second.directory_name).join(&second.package_hash);
    assert_ne!(first.package_hash, second.package_hash);
    assert_eq!(std::fs::read(old.join(NATIVE_EXTENSION_COMPONENT_FILE)).unwrap(), b"\0asmfirst");
    assert_eq!(std::fs::read(new.join(NATIVE_EXTENSION_COMPONENT_FILE)).unwrap(), b"\0asmsecond");
    assert_eq!(native_extension_records(&store).unwrap(), vec![second]);
    answer(&store, serde_json::json!({"op":"extension-store-uninstall", "extensionId":"fixture"})).unwrap();
    assert!(native_extension_records(&store).unwrap().is_empty());
    assert!(old.join(NATIVE_EXTENSION_COMPONENT_FILE).is_file());
    assert!(new.join(NATIVE_EXTENSION_COMPONENT_FILE).is_file());
}

#[test]
fn failed_update_preserves_current_generation() {
    let root = Root::new("failed-update");
    let store = root.0.join("store");
    let first_bytes = sample_package(b"\0asmfirst");
    let first = block_on(native_extension_install_package(&store, &first_bytes)).unwrap();
    assert_eq!(block_on(native_extension_install_package(&store, &first_bytes)).unwrap(), first);
    let second_bytes = sample_package(b"\0asmsecond");
    let second = store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join("📦️packages").join(&first.directory_name).join(sha256_hex(&second_bytes));
    std::fs::create_dir_all(&second).unwrap();
    std::fs::write(second.join(NATIVE_EXTENSION_COMPONENT_FILE), b"corrupt").unwrap();
    assert!(block_on(native_extension_install_package(&store, &second_bytes)).is_err());
    assert_eq!(native_extension_records(&store).unwrap(), vec![first]);
}

#[test]
fn failed_watch_signal_preserves_current_generation() {
    let root = Root::new("watch-marker");
    let store = root.0.join("store");
    let marker = store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join(NATIVE_EXTENSION_WATCH_MARKER);
    std::fs::create_dir_all(&marker).unwrap();
    let package = sample_package(b"\0asmfirst");
    assert!(block_on(native_extension_install_package(&store, &package)).is_err());
    assert!(native_extension_records(&store).unwrap().is_empty());
    assert!(!store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join(NATIVE_EXTENSION_PACKAGES).join("🧩️fixture").exists());
    std::fs::remove_dir(&marker).unwrap();
    let first = block_on(native_extension_install_package(&store, &package)).unwrap();
    std::fs::remove_file(&marker).unwrap();
    std::fs::create_dir(&marker).unwrap();
    assert!(native_extension_uninstall(&store, "fixture").is_err());
    assert_eq!(native_extension_records(&store).unwrap(), vec![first]);
}

#[test]
fn preparation_is_detached_and_publication_requires_the_current_pointer() {
    let root = Root::new("prepared");
    let store = root.0.join("store");
    let first = block_on(native_extension_install_package(&store, &sample_package(b"\0asmfirst"))).unwrap();
    let prepared = [prepare_native_extension(&store, &first).unwrap()];
    assert_eq!(prepared[0].record(), &first);
    assert_eq!(prepared[0].entry().manifest.tags, ["semio-artifacts"]);
    assert!(pin_current_native_extensions(&store, &prepared).is_ok());
    block_on(native_extension_install_package(&store, &sample_package(b"\0asmsecond"))).unwrap();
    assert!(pin_current_native_extensions(&store, &prepared).is_err());
    assert!(prepare_native_extension(&store, &first).is_ok(), "an issued generation remains usable after replacement");
}

#[test]
fn publication_guard_rejects_unprepared_selected_owners() {
    let root = Root::new("prepared-subset");
    let store = root.0.join("store");
    let record = block_on(native_extension_install_package(&store, &sample_package(b"\0asmfirst"))).unwrap();
    let prepared = [prepare_native_extension(&store, &record).unwrap()];
    let publication = pin_current_native_extensions(&store, &prepared).unwrap();
    assert!(publication.commit_selected_with_removals(&[("foreign".into(), None, true)], &[]).is_err());
    assert!(publication.commit_selected_with_removals(&[(record.extension_id.clone(), None, true), (record.extension_id.clone(), None, true)], &[]).is_err());
    assert!(publication.commit_selected_with_removals(&[], &[]).is_ok());
}

#[test]
fn generation_digest_matches_sha256_standard_vector() {
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn shared_archive_preserves_tags_and_refuses_changed_evidence() {
    let bytes = sample_package(b"\0asm\r\0\x01\0");
    let mut package = block_on(semio_os_extension::unpack(&bytes)).unwrap();
    let (descriptor, _) = verify_extension_evidence(&package.manifest, &package.component_wasm, &package.evidence).unwrap();
    assert_eq!(descriptor.manifest.tags, ["semio-artifacts"]);
    package.component_wasm[0] ^= 1;
    assert!(verify_extension_evidence(&package.manifest, &package.component_wasm, &package.evidence).is_err());
    package.component_wasm[0] ^= 1;
    package.evidence.descriptor_json = b"{}".to_vec();
    assert!(verify_extension_evidence(&package.manifest, &package.component_wasm, &package.evidence).is_err());
}

#[test]
fn store_group_description_does_not_read_component_contents() {
    let root = Root::new("description");
    let store = root.0.join("store");
    let original = b"\0asm-law-component";
    let record = block_on(native_extension_install_package(&store, &sample_package(original))).unwrap();
    let component = store.join(NATIVE_EXTENSION_BACKEND_DIRECTORY).join(NATIVE_EXTENSION_PACKAGES).join(&record.directory_name).join(&record.package_hash).join(NATIVE_EXTENSION_COMPONENT_FILE);
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️group-description.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let mut bytes = b"\0asm-law-".to_vec();
        bytes.extend_from_slice(row["suffix"].as_str().unwrap().as_bytes());
        std::fs::write(&component, bytes).unwrap();
        let description = describe_native_extension(&store, &record);
        assert_eq!(description.is_ok(), row["described"].as_bool().unwrap(), "{}", row["name"]);
        if let Ok(description) = description {
            assert_eq!(description.entry().plugin_id, record.extension_id);
            assert_eq!(description.prepare().is_ok(), row["prepared"].as_bool().unwrap(), "{}", row["name"]);
        }
        assert_eq!(prepare_native_extension(&store, &record).is_ok(), row["prepared"].as_bool().unwrap(), "{}", row["name"]);
    }
}

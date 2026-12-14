//! 🧪️ The shared grouped fixture checks real retained blob bytes and rereads.

use super::*;
use semio_hub_artifact_authority::{AuthorityLimits, AuthorityOperationControl};
use semio_hub_trusted_catalog_contract::TrustedCatalogDataRoot;
use semio_hub_trusted_catalog_contract::plugin_module::grouped::{GroupedModuleFactoryV1, GroupedModuleFileV1};
use semio_hub_trusted_catalog_contract::schema::{factory_roster::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, group_package::read_trusted_bundle_grouped_package_v1, group_transport::{owner::{durable::trusted_release_group_durable_owner_digest_v1, trusted_release_group_owner_digest_v1}, read_trusted_release_group_transport_v1}};
use serde_json::{json, Value};

struct Control(bool);
impl AuthorityOperationControl for Control { fn now_ms(&self) -> u64 { 0 } fn is_cancelled(&self) -> bool { self.0 } fn report(&self, _: AuthorityProgress) {} }

#[tokio::test]
async fn shared_grouped_module_physical_custody() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut roster = fixture["roster"].clone();
    for member in roster["members"].as_array_mut().unwrap() { member["compiler"]["originalArtifact"]["path"] = json!(std::env::temp_dir().join("component.wasm").to_str().unwrap()); }
    let text = |name: &str| roster[name].as_str().unwrap().to_owned(); let members = roster["members"].as_array().unwrap().clone();
    let apps = members.iter().flat_map(|row| row["apps"].as_array().unwrap().iter().map(|app| app.as_str().unwrap().to_owned())).collect();
    let facts = TrustedReleaseFactoryExpectationV1 { source_cut_digest: text("sourceCutDigest"), plugin_id: text("pluginId"), package_id: text("packageId"), descriptor_sha256: text("descriptorSha256"), codec_owner: text("codecOwner"), apps, members };
    let checked = read_trusted_release_factory_roster_v1(roster, &facts).unwrap(); let transport = fixture["transport"].clone(); let descriptor = serde_json::from_value(transport["descriptor"].clone()).unwrap();
    let group = read_trusted_release_group_transport_v1(transport.clone(), &checked, &descriptor).unwrap();
    let package = json!({"pluginId":"example","packageId":"semio:example","version":"1.0.0","role":"plugin","dependencies":[],"executionProtocol":{"appChannelVersion":1},"nativeCodecs":[],"openTargets":[],"groupOwnerSha256":trusted_release_group_durable_owner_digest_v1(&group).unwrap(),"groupEvidenceSha256":trusted_release_group_owner_digest_v1(&group).unwrap(),"group":transport,"pluginModule":fixture["record"],"releaseWitness":{"path":"packages/example/witness.json","byteLength":128,"sha256":"3".repeat(64)}});
    let module_record = package["pluginModule"].clone(); let mut common = package.as_object().unwrap().clone(); for key in ["groupOwnerSha256", "groupEvidenceSha256", "group", "pluginModule"] { common.remove(key); }
    let mut second_value = package.clone(); second_value["pluginModule"]["path"] = json!("packages/example/second.json"); let second_module = second_value["pluginModule"].clone();
    let second = read_trusted_bundle_grouped_package_v1(second_value, &group, &Value::Object(common.clone()), &second_module).unwrap();
    let package = read_trusted_bundle_grouped_package_v1(package, &group, &Value::Object(common), &module_record).unwrap();
    let factories: Vec<GroupedModuleFactoryV1> = serde_json::from_value(fixture["expected"]["factories"].clone()).unwrap(); let files: Vec<GroupedModuleFileV1> = serde_json::from_value(fixture["expected"]["files"].clone()).unwrap();
    let expected = || GroupedModuleExpectedV1 { default_component: "editors", factories: &factories, files: &files };
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(6).unwrap().join(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated");
    std::fs::create_dir_all(&base).unwrap(); let private = base.join(format!("grouped-native-{}", std::process::id())); std::fs::create_dir(&private).unwrap();
    let generation = private.join("trusted-catalog/generations/fixture"); std::fs::create_dir_all(generation.join("packages/example")).unwrap(); std::fs::create_dir_all(generation.join("plugin-modules")).unwrap();
    let manifest: GroupedPluginModuleV1 = serde_json::from_value(fixture["manifest"].clone()).unwrap(); let mut bytes = serde_json::to_vec(&manifest).unwrap(); bytes.push(b'\n'); std::fs::write(generation.join("packages/example/module.json"), &bytes).unwrap(); std::fs::write(generation.join("packages/example/second.json"), &bytes).unwrap();
    for (hash, text) in fixture["contentsText"].as_object().unwrap() { std::fs::write(generation.join("plugin-modules").join(hash), text.as_str().unwrap()).unwrap(); }
    let root = Arc::new(TrustedCatalogDataRoot::open_server_owned(&private).unwrap().open_generation("fixture").unwrap());
    let control = Control(false); let context = OperationContext::new(u64::MAX, AuthorityLimits::maximum(), &control); let mut paths = BTreeSet::new();
    let mut cache = TrustedPluginModuleBlobCacheV1::new(Arc::clone(&root));
    let first = &files[0]; cache.verify(&root, &first.sha256, &first.blake3, first.byte_length, &mut paths, &context).await.unwrap();
    let verified = verify_grouped_plugin_module_v1(&root, &package, &group, expected(), &mut paths, &mut cache, &context).await.unwrap();
    assert!(verify_grouped_plugin_module_v1(&root, &second, &group, expected(), &mut paths, &mut cache, &context).await.is_ok());
    let another_root = Arc::new(TrustedCatalogDataRoot::open_server_owned(&private).unwrap().open_generation("fixture").unwrap());
    assert!(verify_grouped_plugin_module_v1(&another_root, &package, &group, expected(), &mut BTreeSet::new(), &mut cache, &context).await.is_err());
    let mut occupied = BTreeSet::new(); occupied.insert(TrustedCatalogRelativePathV1::parse(&plugin_module_blob_path(&first.sha256)).unwrap());
    assert!(verify_grouped_plugin_module_v1(&root, &package, &group, expected(), &mut occupied, &mut TrustedPluginModuleBlobCacheV1::new(Arc::clone(&root)), &context).await.is_err());
    std::fs::write(generation.join("plugin-modules").join(&first.sha256), b"tampered").unwrap();
    assert!(verified.files[&first.path].read(&context).await.is_err());
    assert!(verify_grouped_plugin_module_v1(&root, &package, &group, expected(), &mut BTreeSet::new(), &mut TrustedPluginModuleBlobCacheV1::new(Arc::clone(&root)), &context).await.is_err());
    let cancelled = Control(true); let cancelled_context = OperationContext::new(u64::MAX, AuthorityLimits::maximum(), &cancelled);
    assert!(verify_grouped_plugin_module_v1(&root, &package, &group, expected(), &mut BTreeSet::new(), &mut TrustedPluginModuleBlobCacheV1::new(Arc::clone(&root)), &cancelled_context).await.is_err());
    std::fs::remove_dir_all(private).unwrap();
}

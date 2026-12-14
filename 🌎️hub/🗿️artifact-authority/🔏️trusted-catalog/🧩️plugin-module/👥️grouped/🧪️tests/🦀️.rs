//! 🧪️ Shared grouped module vectors bind canonical source and receipt facts.

use super::{decode_grouped_plugin_module_v1, GroupedModuleExpectedV1, GroupedModuleFactoryV1, GroupedModuleFileV1};
use crate::schema::{factory_roster::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, group_package::read_trusted_bundle_grouped_package_v1, group_transport::{owner::{durable::trusted_release_group_durable_owner_digest_v1, trusted_release_group_owner_digest_v1}, read_trusted_release_group_transport_v1}};
use serde_json::{json, Value};

#[test]
fn shared_grouped_module_semantic_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧾️descriptor/💾️retained-assets/🧩️grouped-module/🧪️tests/🔣️.json")).unwrap();
    let mut roster = fixture["roster"].clone();
    for member in roster["members"].as_array_mut().unwrap() { member["compiler"]["originalArtifact"]["path"] = json!(std::env::temp_dir().join("component.wasm").to_str().unwrap()); }
    let text = |name: &str| roster[name].as_str().unwrap().to_owned(); let members = roster["members"].as_array().unwrap().clone();
    let apps = members.iter().flat_map(|row| row["apps"].as_array().unwrap().iter().map(|app| app.as_str().unwrap().to_owned())).collect();
    let wanted = TrustedReleaseFactoryExpectationV1 { source_cut_digest: text("sourceCutDigest"), plugin_id: text("pluginId"), package_id: text("packageId"), descriptor_sha256: text("descriptorSha256"), codec_owner: text("codecOwner"), apps, members };
    let checked = read_trusted_release_factory_roster_v1(roster, &wanted).unwrap();
    let transport = fixture["transport"].clone(); let descriptor = serde_json::from_value(transport["descriptor"].clone()).unwrap();
    let group = read_trusted_release_group_transport_v1(transport.clone(), &checked, &descriptor).unwrap();
    let mut package = json!({"pluginId":"example","packageId":"semio:example","version":"1.0.0","role":"plugin","dependencies":[],"executionProtocol":{"appChannelVersion":1},"nativeCodecs":[],"openTargets":[],"groupOwnerSha256":trusted_release_group_durable_owner_digest_v1(&group).unwrap(),"groupEvidenceSha256":trusted_release_group_owner_digest_v1(&group).unwrap(),"group":transport,"pluginModule":fixture["record"],"releaseWitness":{"path":"packages/example/witness.json","byteLength":128,"sha256":"3".repeat(64)}});
    let module = package["pluginModule"].clone(); let mut common = package.as_object().unwrap().clone(); for key in ["groupOwnerSha256", "groupEvidenceSha256", "group", "pluginModule"] { common.remove(key); }
    let package = read_trusted_bundle_grouped_package_v1(package.take(), &group, &Value::Object(common), &module).unwrap();
    let factories: Vec<GroupedModuleFactoryV1> = serde_json::from_value(fixture["expected"]["factories"].clone()).unwrap(); let files: Vec<GroupedModuleFileV1> = serde_json::from_value(fixture["expected"]["files"].clone()).unwrap();
    let expected = || GroupedModuleExpectedV1 { default_component: "editors", factories: &factories, files: &files };
    let encode = |v: &Value| { let parsed: super::GroupedPluginModuleV1 = serde_json::from_value(v.clone()).unwrap(); let mut bytes = serde_json::to_vec(&parsed).unwrap(); bytes.push(b'\n'); bytes };
    let manifest = fixture["manifest"].clone();
    assert!(decode_grouped_plugin_module_v1(&encode(&manifest), &package, &group, expected()).is_ok());
    let mut noncanonical = encode(&manifest); noncanonical.pop(); assert!(decode_grouped_plugin_module_v1(&noncanonical, &package, &group, expected()).is_err());
    for (field, value) in [("sourceCutDigest", json!("0".repeat(64))), ("descriptorSha256", json!("0".repeat(64))), ("defaultComponent", json!("viewers"))] { let mut bad = manifest.clone(); bad[field] = value; assert!(decode_grouped_plugin_module_v1(&encode(&bad), &package, &group, expected()).is_err()); }
    let mut bad = manifest.clone(); bad["factories"][0]["receiptSha256"] = json!("0".repeat(64)); assert!(decode_grouped_plugin_module_v1(&encode(&bad), &package, &group, expected()).is_err());
    let mut bad = manifest.clone(); bad["files"][0]["blake3"] = json!("0".repeat(64)); assert!(decode_grouped_plugin_module_v1(&encode(&bad), &package, &group, expected()).is_err());
    let mut bad = manifest.clone(); bad["extra"] = json!(true); let mut bytes = serde_json::to_vec(&bad).unwrap(); bytes.push(b'\n'); assert!(decode_grouped_plugin_module_v1(&bytes, &package, &group, expected()).is_err());
}

//! 🧪️ Mixed envelope fixtures do not authorize any physical bundle assets.

use super::read_checked_mixed_bundle_candidate_v1;
use crate::schema::{factory_roster::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, group_package::read_trusted_bundle_grouped_package_v1, group_transport::read_trusted_release_group_transport_v1};
use serde_json::{json, Value};

#[test]
fn shared_mixed_bundle_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧩️group-transport/🧪️tests/🔣️.json")).unwrap();
    let cases: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut roster = fixture["roster"].clone();
    for member in roster["members"].as_array_mut().unwrap() { member["compiler"]["originalArtifact"]["path"] = json!(std::env::temp_dir().join("component.wasm").to_str().unwrap()); }
    let text = |name: &str| roster[name].as_str().unwrap().to_owned(); let members = roster["members"].as_array().unwrap().clone();
    let apps = members.iter().flat_map(|row| row["apps"].as_array().unwrap().iter().map(|app| app.as_str().unwrap().to_owned())).collect();
    let expected = TrustedReleaseFactoryExpectationV1 { source_cut_digest: text("sourceCutDigest"), plugin_id: text("pluginId"), package_id: text("packageId"), descriptor_sha256: text("descriptorSha256"), codec_owner: text("codecOwner"), apps, members };
    let checked = read_trusted_release_factory_roster_v1(roster, &expected).unwrap();
    let transport = fixture["transport"].clone(); let descriptor = serde_json::from_value(transport["descriptor"].clone()).unwrap();
    let group = read_trusted_release_group_transport_v1(transport, &checked, &descriptor).unwrap();
    let package = cases["bundle"]["packages"][0].clone(); let module = package["pluginModule"].clone(); let mut common = package.as_object().unwrap().clone();
    for key in ["groupOwnerSha256", "groupEvidenceSha256", "group", "pluginModule"] { common.remove(key); }
    let checked_package = read_trusted_bundle_grouped_package_v1(package, &group, &Value::Object(common), &module).unwrap();
    for row in cases["cases"].as_array().unwrap() {
        let mut bundle = cases["bundle"].clone(); let mut groups = vec![checked_package.clone()];
        match row["mutation"].as_str().unwrap() {
            "none" => {},
            "version" => bundle["schemaVersion"] = json!(4),
            "missing-group-proof" => groups.clear(),
            "group-tamper" => bundle["packages"][0]["group"]["codecOwner"] = json!("viewers"),
            "duplicate-package" => bundle["packages"][1]["pluginId"] = json!("example"),
            "bad-closure" => bundle["profiles"][0]["selectedClosureSha256"] = json!("0".repeat(64)),
            "bad-target" => bundle["profiles"][0]["openTargets"][0]["target"]["appId"] = json!("wrong"),
            "extra" => bundle["extra"] = json!(true),
            name => panic!("unknown case {name}"),
        }
        let bytes = serde_json::to_vec(&bundle).unwrap();
        assert_eq!(read_checked_mixed_bundle_candidate_v1(&bytes, &groups).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["mutation"]);
    }
}

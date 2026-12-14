//! 🧪️ Grouped packages retain exact checked evidence without a representative component.

use super::read_trusted_bundle_grouped_package_v1;
use crate::schema::{factory_roster::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, group_transport::read_trusted_release_group_transport_v1};
use serde_json::{json, Value};

#[test]
fn shared_group_package_cases() {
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
    let mut common = cases["package"].as_object().unwrap().clone();
    for key in ["groupOwnerSha256", "groupEvidenceSha256", "group", "pluginModule"] { common.remove(key); }
    let common = Value::Object(common);
    for row in cases["cases"].as_array().unwrap() {
        let mut package = cases["package"].clone(); let mut module = package["pluginModule"].clone();
        match row["mutation"].as_str().unwrap() {
            "none" => {},
            "wrong-owner" => package["groupOwnerSha256"] = json!("0".repeat(64)),
            "wrong-evidence" => package["groupEvidenceSha256"] = json!("0".repeat(64)),
            "wrong-plugin" => package["pluginId"] = json!("other"),
            "wrong-group" => package["group"]["factories"][0]["component"] = json!("other"),
            "wrong-module" => package["pluginModule"]["sha256"] = json!("0".repeat(64)),
            "module-collision" => { package["pluginModule"]["path"] = package["group"]["descriptor"]["path"].clone(); module = package["pluginModule"].clone(); },
            "representative" => package["component"] = package["group"]["factories"][0]["componentFile"].clone(),
            "extra" => package["untrusted"] = json!(true),
            name => panic!("unknown case {name}"),
        }
        assert_eq!(read_trusted_bundle_grouped_package_v1(package, &group, &common, &module).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["mutation"]);
    }
}

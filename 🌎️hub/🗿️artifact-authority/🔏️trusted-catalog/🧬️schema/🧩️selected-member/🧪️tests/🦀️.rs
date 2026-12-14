//! 🧪️ Selected member proof must follow the checked group, never a caller-selected factory.

use super::read_trusted_release_selected_member_v1;
use crate::schema::{factory_roster::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, group_transport::read_trusted_release_group_transport_v1};
use serde_json::{json, Value};

#[test]
fn shared_selected_member_cases() {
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
    for row in cases["cases"].as_array().unwrap() {
        let mut proof = cases["proof"].clone();
        match row["mutation"].as_str().unwrap() {
            "none" => {},
            "group" => proof["groupOwnerSha256"] = json!("0".repeat(64)),
            "evidence" => proof["groupEvidenceSha256"] = json!("0".repeat(64)),
            "descriptor" => proof["groupDescriptor"]["sha256"] = json!("0".repeat(64)),
            "app" => proof["selectedApp"] = json!("missing"),
            "wrong-member" => proof["member"] = fixture["transport"]["factories"][0].clone(),
            "component" => proof["member"]["componentFile"]["sha256"] = json!("0".repeat(64)),
            "actor" => proof["member"]["browserActor"]["sha256"] = json!("0".repeat(64)),
            "extra" => proof["member"]["hostPath"] = json!("/secret"),
            name => panic!("unknown case {name}"),
        }
        assert_eq!(read_trusted_release_selected_member_v1(proof, &group).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
    }
    let selected = read_trusted_release_selected_member_v1(cases["proof"].clone(), &group).unwrap();
    assert_eq!(selected.app(), "example#viewer"); assert_eq!(selected.member().component(), "viewers");
    assert_ne!(selected.group_owner_sha256(), selected.member().component_file().sha256);
}

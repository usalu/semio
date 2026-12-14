//! 🧪️ Shared grouped transport projection cases.

use super::read_trusted_release_group_transport_v1;
use crate::schema::{factory_roster::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, TrustedBundleFileV1};
use serde_json::{json, Value};

fn checked_fixture() -> (Value, TrustedReleaseFactoryExpectationV1, Value, TrustedBundleFileV1) {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    let mut roster = fixture["roster"].clone();
    for member in roster["members"].as_array_mut().expect("members") { member["compiler"]["originalArtifact"]["path"] = json!(std::env::temp_dir().join("component.wasm").to_str().unwrap()); }
    let text = |name: &str| roster[name].as_str().unwrap().to_owned();
    let members = roster["members"].as_array().unwrap().clone();
    let apps = members.iter().flat_map(|row| row["apps"].as_array().unwrap().iter().map(|app| app.as_str().unwrap().to_owned())).collect();
    let expected = TrustedReleaseFactoryExpectationV1 { source_cut_digest: text("sourceCutDigest"), plugin_id: text("pluginId"), package_id: text("packageId"), descriptor_sha256: text("descriptorSha256"), codec_owner: text("codecOwner"), apps, members };
    let transport = fixture["transport"].clone();
    let descriptor = serde_json::from_value(transport["descriptor"].clone()).expect("descriptor");
    (roster, expected, transport, descriptor)
}

#[test]
fn transport_requires_the_checked_factory_bytes_and_routes() {
    let (roster, expected, original, descriptor) = checked_fixture();
    let checked = read_trusted_release_factory_roster_v1(roster, &expected).expect("roster");
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut candidate = original.clone();
        match row["mutation"].as_str().unwrap() {
            "none" => {},
            "missing" => { candidate["factories"].as_array_mut().unwrap().pop(); },
            "reverse" => candidate["factories"].as_array_mut().unwrap().reverse(),
            "cut" => candidate["sourceCutDigest"] = json!("0".repeat(64)),
            "codec" => candidate["codecOwner"] = json!("foreign"),
            "component" => candidate["factories"][0]["componentFile"]["sha256"] = json!("0".repeat(64)),
            "blake3" => candidate["factories"][0]["componentFile"]["blake3"] = json!("0".repeat(64)),
            "descriptor" => candidate["factories"][0]["descriptorFile"]["sha256"] = json!("0".repeat(64)),
            "actor" => candidate["factories"][0]["browserActor"]["sourceComponentSha256"] = json!("0".repeat(64)),
            "apps" => candidate["factories"][0]["apps"][0] = json!("foreign"),
            "root-descriptor" => candidate["descriptor"]["sha256"] = json!("0".repeat(64)),
            "root-collision" => { let path = candidate["factories"][0]["componentFile"]["path"].clone(); candidate["descriptor"]["path"] = path; },
            "unknown" => { candidate["hostPath"] = json!("/secret"); },
            name => panic!("unknown case {name}"),
        }
        assert_eq!(read_trusted_release_group_transport_v1(candidate, &checked, &descriptor).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
    }
    let admitted = read_trusted_release_group_transport_v1(original, &checked, &descriptor).expect("transport");
    assert_eq!(admitted.factory_for_app("example#viewer").unwrap().component(), "viewers");
    assert_eq!(admitted.codec_owner().component(), "editors");
    assert!(admitted.factory_for_app("missing").is_none());
}

#[test]
fn observed_merged_descriptor_cannot_alias_a_factory_file() {
    let (roster, expected, mut candidate, _) = checked_fixture();
    let checked = read_trusted_release_factory_roster_v1(roster, &expected).unwrap();
    let path = candidate["factories"][0]["componentFile"]["path"].as_str().unwrap().to_ascii_uppercase();
    candidate["descriptor"]["path"] = json!(path);
    let observed = serde_json::from_value(candidate["descriptor"].clone()).unwrap();
    assert!(read_trusted_release_group_transport_v1(candidate, &checked, &observed).is_err());
}

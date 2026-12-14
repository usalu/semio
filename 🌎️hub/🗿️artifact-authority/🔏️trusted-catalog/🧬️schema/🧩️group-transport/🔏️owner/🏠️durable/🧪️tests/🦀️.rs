//! 🧪️ Shared durable identity vector with independently framed bytes.

use super::trusted_release_group_durable_owner_digest_v1;
use crate::schema::{factory_roster::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, group_transport::read_trusted_release_group_transport_v1};
use serde_json::{json, Value};

#[test]
fn shared_durable_identity() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🔣️.json")).unwrap();
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut roster = fixture["roster"].clone();
    for member in roster["members"].as_array_mut().unwrap() { member["compiler"]["originalArtifact"]["path"] = json!(std::env::temp_dir().join("component.wasm").to_str().unwrap()); }
    let text = |name: &str| roster[name].as_str().unwrap().to_owned(); let members = roster["members"].as_array().unwrap().clone();
    let apps = members.iter().flat_map(|row| row["apps"].as_array().unwrap().iter().map(|app| app.as_str().unwrap().to_owned())).collect();
    let expected = TrustedReleaseFactoryExpectationV1 { source_cut_digest: text("sourceCutDigest"), plugin_id: text("pluginId"), package_id: text("packageId"), descriptor_sha256: text("descriptorSha256"), codec_owner: text("codecOwner"), apps, members };
    let checked = read_trusted_release_factory_roster_v1(roster, &expected).unwrap();
    let transport = fixture["transport"].clone(); let descriptor = serde_json::from_value(transport["descriptor"].clone()).unwrap();
    let group = read_trusted_release_group_transport_v1(transport, &checked, &descriptor).unwrap();
    assert_eq!(trusted_release_group_durable_owner_digest_v1(&group).unwrap(), vectors["cases"][0]["sha256"].as_str().unwrap());
}

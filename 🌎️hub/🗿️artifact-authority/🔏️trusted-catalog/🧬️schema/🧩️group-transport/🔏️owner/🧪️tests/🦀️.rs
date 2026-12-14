//! 🧪️ The shared independent owner-digest vectors.

use super::{trusted_release_group_owner_bytes_v1, trusted_release_group_owner_digest_v1};
use crate::schema::{factory_roster::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, group_transport::read_trusted_release_group_transport_v1};
use serde_json::{json, Value};

#[test]
fn shared_independent_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️.json")).unwrap();
    for vector in vectors["vectors"].as_array().unwrap() {
        let mut transport = fixture["transport"].clone(); let mut roster = fixture["roster"].clone();
        for member in roster["members"].as_array_mut().unwrap() { member["compiler"]["originalArtifact"]["path"] = json!(std::env::temp_dir().join("component.wasm").to_str().unwrap()); }
        match vector["mutation"].as_str().unwrap() {
            "none" => {},
            "reorder" => { transport["factories"].as_array_mut().unwrap().reverse(); roster["members"].as_array_mut().unwrap().reverse(); },
            "source" => { transport["sourceCutDigest"] = json!("c".repeat(64)); roster["sourceCutDigest"] = json!("c".repeat(64)); for member in roster["members"].as_array_mut().unwrap() { member["sourceCutDigest"] = json!("c".repeat(64)); } },
            "merged-path" => transport["descriptor"]["path"] = json!("packages/example/merged.semio"),
            "actor" => { transport["factories"][0]["browserActor"]["sha256"] = json!("9".repeat(64)); roster["members"][0]["actor"]["sha256"] = json!("9".repeat(64)); },
            "blake3" => { transport["factories"][0]["componentFile"]["blake3"] = json!("9".repeat(64)); roster["members"][0]["componentFile"]["blake3"] = json!("9".repeat(64)); },
            "receipt" => { transport["factories"][0]["receipt"]["provenanceSha256"] = json!("9".repeat(64)); roster["members"][0]["receipt"]["provenanceSha256"] = json!("9".repeat(64)); },
            "app" => { transport["factories"][0]["apps"][0] = json!("example#alternate"); roster["members"][0]["apps"][0] = json!("example#alternate"); },
            "unicode-app" => { transport["factories"][0]["apps"][0] = json!("exämple#画"); roster["members"][0]["apps"][0] = json!("exämple#画"); },
            "emoji-app" => { transport["factories"][0]["apps"][0] = json!("example#📘"); roster["members"][0]["apps"][0] = json!("example#📘"); },
            "two-apps" => { transport["factories"][0]["apps"].as_array_mut().unwrap().push(json!("example#extra")); roster["members"][0]["apps"].as_array_mut().unwrap().push(json!("example#extra")); },
            "interfaces" => { transport["factories"][0]["browserActor"]["importInterfaces"].as_array_mut().unwrap().push(json!("wasi:cli/stdout@0.2.0")); roster["members"][0]["actor"]["importInterfaces"].as_array_mut().unwrap().push(json!("wasi:cli/stdout@0.2.0")); },
            "codec" => { transport["codecOwner"] = json!("viewers"); roster["codecOwner"] = json!("viewers"); },
            "component-size" => { transport["factories"][0]["componentFile"]["byteLength"] = json!(9); transport["factories"][0]["receipt"]["wasmBytes"] = json!(9); roster["members"][0]["componentFile"]["byteLength"] = json!(9); roster["members"][0]["receipt"]["wasmBytes"] = json!(9); roster["members"][0]["compiler"]["originalArtifact"]["byteLength"] = json!(9); },
            "component-sha" => { for field in ["componentFile", "receipt", "browserActor"] { let key = if field == "receipt" { "wasmSha256" } else if field == "browserActor" { "sourceComponentSha256" } else { "sha256" }; transport["factories"][0][field][key] = json!("9".repeat(64)); } for field in ["componentFile", "receipt", "actor"] { let key = if field == "receipt" { "wasmSha256" } else if field == "actor" { "sourceComponentSha256" } else { "sha256" }; roster["members"][0][field][key] = json!("9".repeat(64)); } roster["members"][0]["compiler"]["originalArtifact"]["sha256"] = json!("9".repeat(64)); },
            "descriptor-sha" => { for field in ["descriptorFile", "receipt", "browserActor"] { let key = if field == "receipt" { "semanticDescriptorSha256" } else if field == "browserActor" { "sourceDescriptorByteSha256" } else { "sha256" }; transport["factories"][0][field][key] = json!("9".repeat(64)); } for field in ["descriptorFile", "receipt", "actor"] { let key = if field == "receipt" { "semanticDescriptorSha256" } else if field == "actor" { "sourceDescriptorByteSha256" } else { "sha256" }; roster["members"][0][field][key] = json!("9".repeat(64)); } },
            "actor-policy" => { transport["factories"][0]["browserActor"]["policySha256"] = json!("9".repeat(64)); roster["members"][0]["actor"]["policySha256"] = json!("9".repeat(64)); },
            name => panic!("unknown vector {name}"),
        }
        let text = |name: &str| roster[name].as_str().unwrap().to_owned(); let members = roster["members"].as_array().unwrap().clone();
        let apps = members.iter().flat_map(|row| row["apps"].as_array().unwrap().iter().map(|app| app.as_str().unwrap().to_owned())).collect();
        let expected = TrustedReleaseFactoryExpectationV1 { source_cut_digest: text("sourceCutDigest"), plugin_id: text("pluginId"), package_id: text("packageId"), descriptor_sha256: text("descriptorSha256"), codec_owner: text("codecOwner"), apps, members };
        let checked = read_trusted_release_factory_roster_v1(roster, &expected).unwrap();
        let descriptor = serde_json::from_value(transport["descriptor"].clone()).unwrap();
        let group = read_trusted_release_group_transport_v1(transport, &checked, &descriptor).unwrap();
        assert_eq!(trusted_release_group_owner_bytes_v1(&group).unwrap().len() as u64, vector["bytes"].as_u64().unwrap());
        assert_eq!(trusted_release_group_owner_digest_v1(&group).unwrap(), vector["sha256"].as_str().unwrap());
    }
}

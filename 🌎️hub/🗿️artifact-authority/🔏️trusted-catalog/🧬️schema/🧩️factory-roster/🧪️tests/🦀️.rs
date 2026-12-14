//! 🧪️ Shared neutral cases for the trusted release factory roster.

use super::{read_trusted_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1};
use serde_json::{json, Value};

fn expected(group: &Value) -> TrustedReleaseFactoryExpectationV1 {
    let text = |name: &str| group[name].as_str().expect("fixture field").to_owned();
    let members = group["members"].as_array().expect("members").clone();
    let apps = members.iter().flat_map(|row| row["apps"].as_array().expect("apps").iter().map(|app| app.as_str().expect("app").to_owned())).collect();
    TrustedReleaseFactoryExpectationV1 { source_cut_digest: text("sourceCutDigest"), plugin_id: text("pluginId"), package_id: text("packageId"), descriptor_sha256: text("descriptorSha256"), codec_owner: text("codecOwner"), apps, members }
}

#[test]
fn shared_neutral_cases_and_routes() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    let mut group = fixture["group"].clone();
    for member in group["members"].as_array_mut().expect("members") {
        member["compiler"]["originalArtifact"]["path"] = json!(std::env::temp_dir().join("component.wasm").to_str().expect("path"));
    }
    let original = expected(&group);
    for row in fixture["cases"].as_array().expect("cases") {
        let mut candidate = group.clone();
        match row["mutation"].as_str().expect("mutation") {
            "none" => {},
            "missing" => { candidate["members"].as_array_mut().unwrap().pop(); },
            "duplicate-app" => { let app = candidate["members"][0]["apps"][0].clone(); candidate["members"][1]["apps"][0] = app; },
            "reverse" => candidate["members"].as_array_mut().unwrap().reverse(),
            "cut" => candidate["sourceCutDigest"] = json!("0".repeat(64)),
            "member-cut" => candidate["members"][0]["sourceCutDigest"] = json!("0".repeat(64)),
            "codec" => candidate["codecOwner"] = json!("foreign"),
            "component-hash" => candidate["members"][0]["receipt"]["wasmSha256"] = json!("0".repeat(64)),
            "actor-hash" => candidate["members"][0]["actor"]["sourceComponentSha256"] = json!("0".repeat(64)),
            "compiler-hash" => candidate["members"][0]["compiler"]["originalArtifact"]["sha256"] = json!("0".repeat(64)),
            "component-file-hash" => candidate["members"][0]["componentFile"]["sha256"] = json!("0".repeat(64)),
            "component-file-size" => candidate["members"][0]["componentFile"]["byteLength"] = json!(9),
            "descriptor-file-hash" => candidate["members"][0]["descriptorFile"]["sha256"] = json!("0".repeat(64)),
            "component-blake3" => candidate["members"][0]["componentFile"]["blake3"] = json!("0".repeat(64)),
            "duplicate-component-path" => { let path = candidate["members"][0]["componentFile"]["path"].clone(); candidate["members"][1]["componentFile"]["path"] = path; },
            "cross-kind-path" => { let path = candidate["members"][1]["actor"]["path"].clone(); candidate["members"][0]["descriptorFile"]["path"] = path; },
            "case-collision" => { let path = candidate["members"][0]["componentFile"]["path"].as_str().unwrap().to_ascii_uppercase(); candidate["members"][1]["descriptorFile"]["path"] = json!(path); },
            "bundle-path" => candidate["members"][0]["componentFile"]["path"] = json!("../escape"),
            "missing-descriptor" => { candidate["members"][0].as_object_mut().unwrap().remove("descriptorFile"); },
            "prototype" => candidate["members"][0]["receipt"]["profile"] = json!("prototype"),
            "path" => candidate["members"][0]["cratePath"] = json!("../foreign"),
            name => panic!("unknown case {name}"),
        }
        assert_eq!(read_trusted_release_factory_roster_v1(candidate, &original).is_ok(), row["accepted"].as_bool().expect("verdict"), "{}", row["name"]);
    }
    let checked = read_trusted_release_factory_roster_v1(group, &original).expect("valid group");
    assert_eq!(checked.factory_for_app("example#viewer").expect("viewer").component(), "viewers");
    assert!(checked.factory_for_app("missing").is_none());
    assert_eq!(checked.codec_owner().component(), "editors");
}

#[test]
fn forged_observations_do_not_repair_broken_bindings() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    let mut group = fixture["group"].clone();
    for member in group["members"].as_array_mut().unwrap() { member["compiler"]["originalArtifact"]["path"] = json!(std::env::temp_dir().join("component.wasm").to_str().unwrap()); }
    for kind in ["actor", "compiler", "profile", "cut", "codec", "path", "file-hash", "file-size", "descriptor", "collision", "cross-kind", "case-collision", "bundle-path"] {
        let mut candidate = group.clone();
        match kind {
            "actor" => candidate["members"][0]["actor"]["sourceComponentSha256"] = json!("0".repeat(64)),
            "compiler" => candidate["members"][0]["compiler"]["originalArtifact"]["sha256"] = json!("0".repeat(64)),
            "profile" => candidate["members"][0]["receipt"]["profile"] = json!("prototype"),
            "cut" => candidate["members"][0]["sourceCutDigest"] = json!("0".repeat(64)),
            "codec" => candidate["codecOwner"] = json!("foreign"),
            "path" => candidate["members"][0]["cratePath"] = json!("../foreign"),
            "file-hash" => candidate["members"][0]["componentFile"]["sha256"] = json!("0".repeat(64)),
            "file-size" => candidate["members"][0]["componentFile"]["byteLength"] = json!(9),
            "descriptor" => candidate["members"][0]["descriptorFile"]["sha256"] = json!("0".repeat(64)),
            "collision" => { let path = candidate["members"][0]["componentFile"]["path"].clone(); candidate["members"][1]["componentFile"]["path"] = path; },
            "cross-kind" => { let path = candidate["members"][1]["actor"]["path"].clone(); candidate["members"][0]["descriptorFile"]["path"] = path; },
            "case-collision" => { let path = candidate["members"][0]["componentFile"]["path"].as_str().unwrap().to_ascii_uppercase(); candidate["members"][1]["descriptorFile"]["path"] = json!(path); },
            "bundle-path" => candidate["members"][0]["componentFile"]["path"] = json!("../escape"),
            _ => unreachable!(),
        }
        let observations = expected(&candidate);
        assert!(read_trusted_release_factory_roster_v1(candidate, &observations).is_err(), "{kind}");
    }
}

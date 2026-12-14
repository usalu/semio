//! 🧪️ Independent mixed-generation framing vectors.

use super::{trusted_mixed_profile_generation_v1, verify_mixed_profile_generation_v1};
use super::super::{CheckedMixedBundleCandidateV1, Envelope};
use serde_json::{json, Value};

#[test]
fn shared_mixed_generation_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️.json")).unwrap();
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let mut bundle = fixture["bundle"].clone();
        match row["mutation"].as_str().unwrap() {
            "none" => {},
            "group-owner" => bundle["packages"][0]["groupOwnerSha256"] = json!("9".repeat(64)),
            "group-evidence" => bundle["packages"][0]["groupEvidenceSha256"] = json!("9".repeat(64)),
            "group-module" => bundle["packages"][0]["pluginModule"]["sha256"] = json!("9".repeat(64)),
            "group-cut" => bundle["packages"][0]["group"]["sourceCutDigest"] = json!("9".repeat(64)),
            "singleton-component" => bundle["packages"][1]["component"]["sha256"] = json!("9".repeat(64)),
            "singleton-actor" => bundle["packages"][1]["browserActor"]["sha256"] = json!("9".repeat(64)),
            "protocol" => bundle["packages"][0]["executionProtocol"]["appChannelVersion"] = json!(2),
            "codec" => bundle["packages"][0]["nativeCodecs"].as_array_mut().unwrap().push(json!({"artifactKind":"example","artifactSchema":"example@1","packSchemaHash":"9".repeat(64)})),
            "target" => bundle["profiles"][0]["openTargets"][0]["target"]["appId"] = json!("s.fixture.document@1/*#editor-alternate"),
            "unicode" => bundle["packages"][0]["pluginModule"]["path"] = json!("packages/é📘/module.json"),
            "escape" => bundle["packages"][0]["pluginModule"]["path"] = json!("packages/quote\"slash\\line\n"),
            name => panic!("unknown vector {name}"),
        }
        let envelope: Envelope = serde_json::from_value(bundle.clone()).unwrap();
        let mut candidate = CheckedMixedBundleCandidateV1 { profiles: envelope.profiles, packages: envelope.packages, value: bundle };
        assert_eq!(trusted_mixed_profile_generation_v1(&candidate, "fixture").unwrap(), row["sha256"].as_str().unwrap(), "{}", row["mutation"]);
        assert!(verify_mixed_profile_generation_v1(&candidate, "fixture").is_err());
        candidate.profiles[0].generation_id = row["sha256"].as_str().unwrap().to_owned();
        assert!(verify_mixed_profile_generation_v1(&candidate, "fixture").is_ok());
    }
}

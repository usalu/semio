//! 🧪️ Shared package-bound private release witness vectors.

use super::{decode_bound_release_witness_v1, index::{verify_release_witness_index_v1, ExpectedReleaseWitnessIndexEntryV1}};
use crate::schema::TrustedBundleFileV1;
use serde_json::{json, Value};

#[test]
fn shared_release_witness_and_index() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let bytes = fixture["utf8"].as_str().unwrap().as_bytes(); let record: TrustedBundleFileV1 = serde_json::from_value(fixture["releaseWitness"].clone()).unwrap(); let cut = fixture["witness"]["roster"]["sourceCutDigest"].as_str().unwrap();
    let bound = decode_bound_release_witness_v1(bytes, &record, cut).unwrap();
    assert_eq!(bound.group().factories().len(), 2); assert_eq!(bound.module_expected().factories.len(), 2);
    assert!(decode_bound_release_witness_v1(bytes, &record, &"0".repeat(64)).is_err());
    let mut altered = bytes.to_vec(); altered.push(b' '); assert!(decode_bound_release_witness_v1(&altered, &record, cut).is_err());
    for kind in ["path", "actor", "component", "extra"] {
        let mut witness = fixture["witness"].clone();
        match kind {
            "path" => witness["roster"]["members"][0]["compiler"]["originalArtifact"]["path"] = json!("/private/compiler.wasm"),
            "actor" => witness["roster"]["members"][0]["actor"]["sha256"] = json!("0".repeat(64)),
            "component" => witness["roster"]["members"][0]["componentFile"]["sha256"] = json!("0".repeat(64)),
            "extra" => witness["untrusted"] = json!(true),
            _ => unreachable!(),
        }
        let encoded = serde_json::to_vec(&witness).unwrap();
        let changed = TrustedBundleFileV1 { path: record.path.clone(), byte_length: encoded.len() as u64, sha256: semio_framework_hash::sha256_hex(&encoded) };
        assert!(decode_bound_release_witness_v1(&encoded, &changed, cut).is_err(), "{kind}");
    }
    let mut preferred = fixture["witness"].clone();
    let app = preferred["transport"]["factories"][0]["apps"][0].as_str().unwrap().to_owned();
    preferred["creationTarget"] = json!({"appId": app, "artifactKind": "test.doc", "artifactSchema": "test.doc.v1"});
    for variant in ["exact", "foreign", "null"] {
        let mut witness = preferred.clone();
        if variant == "foreign" { witness["creationTarget"]["appId"] = json!("foreign-editor"); }
        if variant == "null" { witness["creationTarget"] = Value::Null; }
        let encoded = serde_json::to_vec(&witness).unwrap();
        let changed = TrustedBundleFileV1 { path: record.path.clone(), byte_length: encoded.len() as u64, sha256: semio_framework_hash::sha256_hex(&encoded) };
        let observed = decode_bound_release_witness_v1(&encoded, &changed, cut);
        if variant == "exact" {
            assert_eq!(observed.unwrap().creation_target().unwrap().app_id, app);
        } else {
            assert!(observed.is_err(), "{variant}");
        }
    }
    let index = serde_json::to_vec(&fixture["index"]).unwrap();
    let expected = [ExpectedReleaseWitnessIndexEntryV1 { plugin_id: "example", package_id: "semio:example", release_witness: &record }];
    assert!(verify_release_witness_index_v1(&index, &"1".repeat(64), cut, &expected).is_ok());
    assert!(verify_release_witness_index_v1(&index, &"2".repeat(64), cut, &expected).is_err());
    assert!(verify_release_witness_index_v1(&index, &"1".repeat(64), &"0".repeat(64), &expected).is_err());
    assert!(verify_release_witness_index_v1(&index, &"1".repeat(64), cut, &[]).is_err());
}

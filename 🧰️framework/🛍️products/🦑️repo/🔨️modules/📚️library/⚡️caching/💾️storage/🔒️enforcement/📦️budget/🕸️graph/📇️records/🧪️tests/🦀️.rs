//! 🧪️ Verifies the pinned graph reader against content addressed by Python's gzip and hashlib.

use super::*;
use std::collections::BTreeSet;

fn fixture() -> Value {
    serde_json::from_str(include_str!("pinned-records.json")).unwrap()
}

#[test]
fn closed_manifest_authenticates_the_python_record_inventory() {
    let rows = fixture();
    let given = &rows["closed"];
    let source = given["json"].as_str().unwrap().as_bytes();
    let digest = given["digest"].as_str().unwrap();
    let manifest = read_manifest(source, digest, &|| false).unwrap();
    let ordered: Vec<_> = manifest.projects.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(ordered, ["alpha", "beta", "gamma", "delta", "twin"]);
    assert_eq!(manifest.graph["version"], 1);
    let expected: BTreeSet<_> = rows["records"].as_array().unwrap().iter()
        .map(|row| row["digest"].as_str().unwrap()).collect();
    let found: BTreeSet<_> = manifest.projects.iter().map(|(_, digest)| digest)
        .chain(&manifest.dependencies).chain(manifest.external_nodes.iter().flatten())
        .map(String::as_str).collect();
    assert_eq!(found, expected);
    assert!(matches!(read_manifest(source, &"0".repeat(64), &|| false), Err(ReadError::Digest)));
    assert!(matches!(read_manifest(source, digest, &|| true), Err(ReadError::Cancelled)));
}

#[test]
fn invalid_authority_is_refused_even_under_its_own_digest() {
    for row in fixture()["refused"].as_array().unwrap() {
        let source = row["json"].as_str().unwrap().as_bytes();
        let digest = row["digest"].as_str().unwrap();
        assert!(matches!(read_manifest(source, digest, &|| false), Err(ReadError::Manifest)));
    }
}

#[test]
fn gzip_records_match_the_python_decoder_before_publication() {
    for row in fixture()["records"].as_array().unwrap() {
        let encoded = row["hex"].as_str().unwrap();
        let mut bytes: Vec<_> = (0..encoded.len()).step_by(2)
            .map(|at| u8::from_str_radix(&encoded[at..at + 2], 16).unwrap()).collect();
        let digest = row["digest"].as_str().unwrap();
        let result = read_record(&bytes, digest, &|| false).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&result).unwrap(), row["content"]);
        assert_eq!(read_record(&bytes, digest, &|| true), Err(ReadError::Cancelled));
        bytes[0] ^= 1;
        assert_eq!(read_record(&bytes, digest, &|| false), Err(ReadError::Digest));
    }
}

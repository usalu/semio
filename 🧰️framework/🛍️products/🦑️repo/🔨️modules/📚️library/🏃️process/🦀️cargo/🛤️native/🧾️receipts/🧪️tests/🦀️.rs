//! 🧪 Receipt contract tests: the interned document round trip and the transport.

use super::*;
use serde_json::Value;

fn sample() -> Provenance {
    let hash = "a".repeat(64);
    Provenance {
        manifest: "/w/Cargo.toml".into(), cwd: "/w".into(), command: "check".into(), args: vec!["check".into()], build_directory: None, built_at_ms: 1.0, status: 0.0, cancelled: false,
        units: vec![UnitRow { message: Json::parse("{\"reason\":\"compiler-artifact\"}").unwrap(), observed_at_ms: 2.0, dep_info: vec![DepInfo { path: "/w/a.d".into(), sha256: hash.clone(), base_directory: Some("/w".into()), sources: vec!["src/lib.rs".into()], checksums: vec![Checksum { path: "src/lib.rs".into(), blake3: hash.clone(), length: 3 }] }], inputs: vec![Input { path: "/w/src/lib.rs".into(), kind: Some("file".into()), sha256: Some(hash.clone()) }], artifacts: vec![Artifact { path: "/w/liba.rlib".into(), sha256: None, staged_path: None, staged_sha256: None }] }],
        build_scripts: vec![], observed_at_ms: 3.0, invocation_inputs: vec![("/w/Cargo.toml".into(), Some(hash))], build_resources: vec![], compiler_resource_root: None, compiler_resources: vec![],
    }
}

#[test]
fn encode_decode_round_trips() {
    let text = encode(&sample()).unwrap();
    assert!(text.ends_with("}\n"));
    assert_eq!(decode(&text).unwrap(), sample());
}

#[test]
fn decode_refuses_unknown_fields() { assert!(decode(&encode(&sample()).unwrap().replace("\"strings\"", "\"extra\":1,\"strings\"")).is_err()); }

#[test]
fn merkle_of_one_leaf_is_the_prefixed_hash() {
    let leaf = "b".repeat(64);
    let bytes: Vec<u8> = std::iter::once(0u8).chain((0..32).map(|at| u8::from_str_radix(&leaf[at * 2..at * 2 + 2], 16).unwrap())).collect();
    assert_eq!(merkle_root(&[leaf]).unwrap(), sha256_hex(&bytes));
}

#[test]
fn request_admits_only_the_closed_token() {
    assert!(request("{\"version\":1,\"token\":\"00000000000000000000000000000000\"}").is_ok());
    assert!(request("{\"version\":1,\"token\":\"x\"}").is_err());
}

fn vectors() -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/../../🧪️tests/🧫️fixtures/🔣️.json", env!("CARGO_MANIFEST_DIR"))).expect("fixture")).expect("json") }

fn roots(vectors: &Value) -> [(&'static str, String); 4] {
    let root = |name: &str| vectors["roots"][name].as_str().unwrap().to_owned();
    [("$BUILD", root("build")), ("$CARGO_HOME", root("cargoHome")), ("$REPO", root("repository")), ("$HOME", root("home"))]
}

#[test]
fn the_typescript_document_decodes_and_encodes_to_the_same_bytes() {
    let vectors = vectors();
    let text = vectors["encoded"].as_str().unwrap();
    let decoded = decode(text).unwrap();
    assert_eq!(decoded.units.len(), 2);
    assert_eq!(decoded.compiler_resources[0].producer_unit.as_ref().unwrap().compact(), decoded.units[0].message.compact());
    assert_eq!(encode(&decoded).unwrap(), text);
}

#[test]
fn leaves_digests_and_paths_equal_the_typescript_vectors() {
    let vectors = vectors();
    let decoded = decode(vectors["encoded"].as_str().unwrap()).unwrap();
    let owned = roots(&vectors);
    let roots = [(owned[0].0, owned[0].1.as_str()), (owned[1].0, owned[1].1.as_str()), (owned[2].0, owned[2].1.as_str()), (owned[3].0, owned[3].1.as_str())];
    for (unit, expected) in decoded.units.iter().zip(vectors["unitLeaves"].as_array().unwrap()) { assert_eq!(unit_leaf(unit, &roots), expected.as_str().unwrap()); }
    assert_eq!(invocation_leaf(&decoded.invocation_inputs, &roots), vectors["invocationLeaf"].as_str().unwrap());
    for case in vectors["paths"].as_array().unwrap() { assert_eq!(provenance_path(case["path"].as_str().unwrap(), &roots), case["normalized"].as_str().unwrap(), "{case}"); }
    for case in vectors["merkle"].as_array().unwrap() {
        let leaves: Vec<String> = case["leaves"].as_array().unwrap().iter().map(|leaf| leaf.as_str().unwrap().to_owned()).collect();
        assert_eq!(merkle_root(&leaves).unwrap(), case["root"].as_str().unwrap());
    }
    let rows: Vec<Vec<Option<String>>> = vectors["rowsDigest"]["rows"].as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(|cell| cell.as_str().map(str::to_owned)).collect()).collect();
    assert_eq!(rows_digest(&rows), vectors["rowsDigest"]["digest"].as_str().unwrap());
}

#[test]
fn dep_info_parsing_equals_the_typescript_vectors() {
    let vectors = vectors();
    let case = &vectors["depInfo"];
    let text = case["text"].as_str().unwrap();
    let expected: Vec<&str> = case["sources"].as_array().unwrap().iter().map(|source| source.as_str().unwrap()).collect();
    assert_eq!(dep_info_sources(text), expected);
    let checksums: Vec<(String, String, u64)> = dep_info_checksums(text).into_iter().map(|row| (row.path, row.blake3, row.length)).collect();
    let wanted: Vec<(String, String, u64)> = case["checksums"].as_array().unwrap().iter().map(|row| (row["path"].as_str().unwrap().to_owned(), row["blake3"].as_str().unwrap().to_owned(), row["length"].as_u64().unwrap())).collect();
    assert_eq!(checksums, wanted);
}

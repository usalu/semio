//! 🧪️ The exports of the fixture document are its committed goldens, which the three.js and CPython oracles read independently.

use super::*;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> (Nest3dSnapshot, serde_json::Value) {
    let value: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    (from_json_str(&value["document"].to_string(), JsonMemberPolicy::Reject).unwrap(), value["golden"].clone())
}

#[test]
fn every_text_export_matches_its_golden() {
    let (document, golden) = fixture();
    document.validate().unwrap();
    for (name, actual) in [
        ("obj", obj::serialize(&document).unwrap()),
        ("stl", stl::serialize_ascii(&document).unwrap()),
        ("csvEn", csv::serialize(&document, Locale::En).unwrap()),
        ("csvDe", csv::serialize(&document, Locale::De).unwrap()),
        ("json", json::serialize(&document).unwrap()),
        ("textEn", txt::serialize(&document, Locale::En).unwrap()),
        ("textDe", txt::serialize(&document, Locale::De).unwrap()),
    ] {
        assert_eq!(golden[name], actual, "{name}");
    }
}

#[test]
fn binary_exports_carry_the_whole_layout() {
    let (document, _) = fixture();
    let stl = stl::serialize(&document).unwrap();
    assert_eq!(stl.len(), 84 + 50 * 40);
    assert!(threemf::serialize(&document).unwrap().starts_with(b"PK\x03\x04"));
}

#[test]
fn a_dangling_or_unloaded_document_is_refused() {
    let (mut document, _) = fixture();
    document.placements[0].container_copy = 9;
    assert_eq!(obj::serialize(&document), Err(ExportError::Dangling { part_id: "block".into(), copy: 0 }));
    document.placements.clear();
    document.parts[0].quantity = u32::MAX;
    assert_eq!(report(&document).map(|_| ()), Err(ExportError::Codec(CodecError::TooLarge)));
}

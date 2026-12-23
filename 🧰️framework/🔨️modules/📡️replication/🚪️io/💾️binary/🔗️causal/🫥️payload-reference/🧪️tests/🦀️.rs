//! 🧪️ The shared rows of `🧫️fixtures/🔣️.json`; twin of `🟦️.ts`.

use super::*;

#[test]
fn referenced_payloads_match_the_shared_rows() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in law["rows"].as_array().unwrap() {
        let bytes: Vec<u8> = (0..row["length"].as_u64().unwrap()).map(|index| ((index * 31 + 7) % 251) as u8).collect();
        let reference = PayloadReference::of(&bytes);
        assert_eq!(reference.address(), row["hash"].as_str().unwrap());
        let mut wire = reference.hash.to_vec();
        wire.extend_from_slice(&reference.length.to_le_bytes());
        assert_eq!(semio_framework_hash::hex_lower(&wire), row["reference"].as_str().unwrap());
    }
}

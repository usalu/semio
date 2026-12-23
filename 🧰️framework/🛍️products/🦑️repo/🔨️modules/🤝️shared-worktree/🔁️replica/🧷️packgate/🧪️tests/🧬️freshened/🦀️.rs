//! 🧬️ Plays the freshened pack cases against the resumable pack check.
//! @see ./🔣️.json
//! @see ./🐍️.py

use crate::objectsum::{pack_turn, sha1};
use serde_json::Value;
use std::{collections::HashMap, fs};

fn sealed(seed: u64, length: u64) -> Vec<u8> {
    let mut bytes: Vec<u8> = (0..length).map(|index| (index * 31 + (index >> 8) * seed + seed) as u8).collect();
    let trailer = sha1(&bytes);
    bytes.extend_from_slice(&trailer);
    bytes
}

#[test]
fn a_freshened_pack_keeps_its_progress_and_its_name_is_that_of_the_checked_bytes() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let target = std::env::temp_dir().join(format!("replica-freshened-{}.pack", std::process::id()));
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (mut checks, mut mtime_ms, mut probed) = (HashMap::new(), 0.0, 0);
        for step in case["steps"].as_array().unwrap() {
            if let Some(at) = step["mtimeMs"].as_f64() { mtime_ms = at; }
            match step["do"].as_str().unwrap() {
                "seal" => fs::write(&target, sealed(step["seed"].as_u64().unwrap(), fixture["bodyBytes"].as_u64().unwrap())).unwrap(),
                "damage" => { let mut bytes = fs::read(&target).unwrap(); bytes[step["at"].as_u64().unwrap() as usize] ^= 0xff; fs::write(&target, bytes).unwrap(); }
                "turn" => {
                    let mut budget = step["budget"].as_u64().unwrap();
                    let verdict = pack_turn(&mut checks, "pack", &target, fs::metadata(&target).unwrap().len(), mtime_ms, &mut budget, &|| false, &mut probed).unwrap();
                    assert_eq!(verdict.map(|sound| if sound { "sound" } else { "damaged" }), step["verdict"].as_str(), "{name}: {step}");
                    assert_eq!(checks["pack"].offset, step["offset"].as_u64().unwrap(), "{name}: {step}");
                }
                _ => assert_eq!(step["do"], "touch"),
            }
        }
        let content = fs::read(&target).unwrap();
        let found = checks["pack"].sealed_sha256(content.len() as u64, mtime_ms);
        assert_eq!(found.as_deref(), case["sealed"].as_str().map(|seed| fixture["sha256"][seed].as_str().unwrap()), "{name}");
        if let Some(found) = found { assert_eq!(found != semio_framework_hash::sha256_hex(&content), case["differs"] == true, "{name}"); }
        assert_eq!(checks["pack"].sealed_sha256(content.len() as u64, mtime_ms + 1.0), None, "{name}");
    }
    fs::remove_file(&target).unwrap();
}

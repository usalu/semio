//! 🍽️ The native reader of a stored serve verdict gives the verdict of the shared vectors, the same as the TypeScript reader and the Python model.
//!
//! @see ../🧪️vectors.json

use super::{serving, serving_of};
use serde_json::Value;

#[test]
fn stored_verdicts_match_the_shared_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("../🧪️vectors.json")).unwrap();
    let origin = vectors["origin"].as_str().unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let got = serving_of(&case["record"], origin, case["nowMs"].as_u64().unwrap());
        assert_eq!(serde_json::to_value(&got).unwrap(), case["expected"], "{}", case["name"]);
    }
}

#[test]
fn a_worker_directory_gives_its_fresh_verdict_and_nothing_without_a_record() {
    let vectors: Value = serde_json::from_str(include_str!("../🧪️vectors.json")).unwrap();
    let case = &vectors["cases"][0];
    let directory = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from).join(format!("ready-serving-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    assert!(serving(&directory, "g1-m11", 1_010_000).is_none());
    std::fs::write(directory.join("serving.json"), case["record"].to_string()).unwrap();
    let got = serving(&directory, "g1-m11", 1_010_000);
    let _ = std::fs::remove_dir_all(&directory);
    assert_eq!(serde_json::to_value(&got).unwrap(), case["expected"]);
}

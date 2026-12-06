//! 🧪️ Verifies source identity and single-read custody against the neutral vector.

use super::revision_from;
use serde_json::Value;
use std::fs;

#[test]
fn live_revision_reads_each_participant_once() {
    let case: Value = serde_json::from_str(include_str!("revision.json")).unwrap();
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let root = parent.join(format!("revision-{}-{nonce}", std::process::id()));
    fs::create_dir_all(&parent).unwrap();
    fs::create_dir(&root).unwrap();
    for (name, value) in case["sources"].as_object().unwrap() {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, value.as_str().unwrap()).unwrap();
    }
    let mut reads = Vec::new();
    let digest = revision_from(&root, &case["policy"], |file| {
        reads.push(file.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"));
        fs::read(file)
    }).unwrap();
    let mut expected: Vec<String> = serde_json::from_value(case["reads"].clone()).unwrap();
    reads.sort();
    expected.sort();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(reads, expected);
    assert_eq!(digest, case["sha256"].as_str().unwrap());
}

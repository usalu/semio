//! 🚦 The Rust twin of `hostGrantWriteFormatV1` writes the same format as the independent Python oracle on the shared vectors: the installed reader's format, capped by the source, the oldest supported one for a manifest without a usable field.
//! @see ./🐍️.py
//! @see ./🔣️.json
use semio_framework_capacity_decision::grant_write_format;
use serde_json::Value;
use std::process::Command;

#[test]
fn the_write_format_is_the_installed_readers_capped_by_the_source() {
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let script = format!("{}/../../../🧪️tests/🚦️format-rollout/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let expected: Vec<u64> = serde_json::from_slice(&done.stdout).unwrap();
    for (at, case) in vectors["cases"].as_array().unwrap().iter().enumerate() {
        let written = grant_write_format(vectors["source"].as_u64().unwrap(), vectors["oldest"].as_u64().unwrap(), &case["manifest"]);
        assert_eq!(written, expected[at], "{}", case["name"]);
        assert_eq!(written, case["write"].as_u64().unwrap(), "{}", case["name"]);
    }
}

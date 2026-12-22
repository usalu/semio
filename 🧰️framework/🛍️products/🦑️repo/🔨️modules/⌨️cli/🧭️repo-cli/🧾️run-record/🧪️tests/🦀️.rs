//! 🧾️ The `run-record show` command line and receipt, against the shared vectors.

use super::*;

fn fixture() -> Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }

#[test]
fn command_lines_match_shared_vectors() {
    for row in fixture()["commandLines"].as_array().unwrap() {
        let args: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
        let parsed = request(&args);
        assert_eq!(parsed.is_some(), row["served"] == true, "{row}");
        let Some(parsed) = parsed else { continue };
        assert_eq!(parsed.is_err(), row["usage"] == true, "{row}");
        if let Ok(parsed) = parsed { assert_eq!((parsed.id, parsed.json), (fixture()["id"].as_str().unwrap(), row["json"] == true), "{row}"); }
    }
}

#[test]
fn receipts_and_ids_match_shared_vectors() {
    let fixture = fixture();
    let root = std::env::temp_dir().join(format!("rr-show-{}", std::process::id()));
    for row in fixture["ids"].as_array().unwrap() {
        if row["valid"] == false { assert_eq!(run_record::read(&root, row["id"].as_str().unwrap(), &|_| None), None, "{row}"); }
    }
    for row in fixture["records"].as_array().unwrap() {
        let gone = row["owner"] == "gone";
        let seen = |_: u64| if gone { run_record::Seen::Gone } else { run_record::Seen::Unknown };
        assert_eq!(receipt(&row["record"], run_record::outcome(&row["record"], &seen, 0)), row["receipt"], "{row}");
        for language in ["en", "de"] { assert!(!lines(&row["receipt"], language).join("\n").contains('{'), "{row}"); }
    }
}

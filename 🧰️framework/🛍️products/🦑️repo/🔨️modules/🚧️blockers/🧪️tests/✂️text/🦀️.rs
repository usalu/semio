//! ✂️ The Rust twin of the well-formed text vectors, and the replay of a log that holds a lone surrogate: the refusal names the origin file.
//! @see ../../✂️text/🧪️vectors.json
use crate::{cut_code_points, lone_surrogate_escape, well_formed_json, Blockers, Uninterrupted};
use semio_framework_test_fixtures::fixture_path;
use semio_framework_repo_events::digest;
use serde_json::Value;
use std::fs;

fn vectors() -> Value {
    let path = fixture_path!("../../✂️text/🧪️vectors.json");
    serde_json::from_slice(&fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("vectors json")
}

#[test]
fn cuts_by_code_point_never_split_an_emoji() {
    for row in vectors()["cuts"].as_array().expect("cuts") {
        let got = cut_code_points(row["text"].as_str().expect("text"), row["maximum"].as_u64().expect("maximum") as usize);
        assert_eq!(got, row["expected"].as_str().expect("expected"), "{}", row["name"]);
    }
}

#[test]
fn lone_surrogate_escapes_are_found() {
    for row in vectors()["wellFormed"].as_array().expect("rows") {
        let encoded = row["encoded"].as_str().expect("encoded");
        assert_eq!(well_formed_json(encoded), row["expected"].as_bool().expect("expected"), "{}", row["name"]);
        assert_eq!(lone_surrogate_escape(encoded).is_none(), well_formed_json(encoded));
    }
}

#[test]
fn a_log_with_a_lone_surrogate_names_its_origin_file() {
    let root = std::env::temp_dir().join(format!("semio-blockers-surrogate-{}", std::process::id()));
    let blockers = Blockers::open(&root, "g1-m08").expect("open");
    fs::create_dir_all(blockers.directory()).expect("directory");
    let data = "{\"summary\":\"x\\ud83d\"}";
    let sum = digest(format!("semio.event/1\u{0}1\u{0}report:g1-m08-1\u{0}blocker.report\u{0}{data}").as_bytes());
    let line = format!("{{\"schema\":\"semio.event/1\",\"sequence\":1,\"id\":\"report:g1-m08-1\",\"kind\":\"blocker.report\",\"data\":{data},\"checksum\":\"{sum}\"}}\n");
    fs::write(blockers.directory().join("g1-m08.jsonl"), line).expect("write");
    let message = blockers.events(&Uninterrupted).expect_err("lone surrogate").to_string();
    let _ = fs::remove_dir_all(&root);
    assert!(message.contains("corrupt event log: g1-m08 at sequence 1:"), "{message}");
}

#[test]
fn a_log_with_a_wrong_checksum_names_its_origin_file() {
    let root = std::env::temp_dir().join(format!("semio-blockers-checksum-{}", std::process::id()));
    let blockers = Blockers::open(&root, "g1-m15").expect("open");
    fs::create_dir_all(blockers.directory()).expect("directory");
    let line = "{\"schema\":\"semio.event/1\",\"sequence\":1,\"id\":\"report:g1-m15-1\",\"kind\":\"blocker.report\",\"data\":{},\"checksum\":\"00\"}\n";
    fs::write(blockers.directory().join("g1-m15.jsonl"), line).expect("write");
    let message = blockers.events(&Uninterrupted).expect_err("checksum").to_string();
    let _ = fs::remove_dir_all(&root);
    assert!(message.contains("corrupt event log: g1-m15 at sequence 1"), "{message}");
}

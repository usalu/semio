//! 🪢️ The replica hold rows against the shared cases, and the reader against files that come, go and cannot be read.

use super::*;
use std::time::Instant;

const CASES: &str = include_str!("🧫️fixtures/🔣️cases.json");
const EXPECTED: &str = include_str!("🧫️fixtures/🔣️expected.json");

fn found(value: &Value) -> Record { value.as_str().map_or(Record::Absent, |text| Record::Text(text.to_owned())) }

#[test]
fn every_case_reads_as_the_oracle_says() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let expected: Value = serde_json::from_str(EXPECTED).unwrap();
    for (case, answer) in cases.as_array().unwrap().iter().zip(expected.as_array().unwrap()) {
        let records = Records { sets: found(&case["sets"]), rounds: found(&case["rounds"]) };
        for language in ["en", "de"] {
            assert_eq!(serde_json::json!(rows(&records, language, case["width"].as_u64().unwrap() as u16)), answer[language], "{} {language}", case["name"]);
        }
    }
}

#[test]
fn the_reader_follows_a_record_that_appears_cannot_be_read_and_goes() {
    let root = std::env::temp_dir().join(format!("semio-holds-{}", std::process::id()));
    let folder = root.join(".cache").join("f");
    std::fs::create_dir_all(&folder).unwrap();
    let reader = Reader::start(&root, || {}).unwrap();
    let next = || {
        let started = Instant::now();
        loop {
            if let Some(records) = reader.poll() { return records; }
            assert!(started.elapsed() < Duration::from_secs(20), "no update");
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    std::fs::write(folder.join("new"), r#"{"version":1,"sets":[]}"#).unwrap();
    std::fs::rename(folder.join("new"), folder.join(SETS)).unwrap();
    assert!(matches!(next().sets, Record::Text(_)));
    std::fs::remove_file(folder.join(SETS)).unwrap();
    assert_eq!(next().sets, Record::Absent);
    std::fs::create_dir(folder.join(SETS)).unwrap();
    assert_eq!(next().sets, Record::Unreadable);
    std::fs::remove_dir_all(&root).ok();
}

//! 🧪️ The local status record: missing, fresh, stale and damaged records over a temporary file.

use super::{file, load, publish, Miss};
use semio_framework_io_ordered_json::Json;
use std::fs;

fn facts() -> Json { Json::obj().with("backlog", Json::obj().with("over", Json::Arr(vec![Json::obj().with("origin", Json::str("g1-m03")).with("events", Json::Int(2100)).with("bound", Json::Int(2000)).with("source", Json::str("tickets")).with("share", Json::Int(61))])).with("toolOutput", Json::Arr(Vec::new()))) }

#[test]
fn a_record_serves_while_fresh_and_falls_back_when_missing_stale_or_damaged() {
    let directory = std::env::temp_dir().join(format!("semio-status-record-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let record = file(&directory.join("backlog-observation.json"));
    assert_eq!(load(&record, 1_000).unwrap_err(), Miss::Missing);
    publish(&record, "g1-m03", 1_000, Miss::Missing, &facts());
    assert_eq!(load(&record, 1_000 + 59_000).unwrap().pretty(), facts().pretty(), "a fresh record serves the facts");
    assert_eq!(load(&record, 1_000 + 61_000).unwrap_err(), Miss::Stale);
    publish(&record, "g1-m03", 2_000, Miss::Stale, &Json::obj());
    assert_eq!(load(&record, 2_000).unwrap().pretty(), Json::obj().pretty(), "an empty backlog is an empty fact");
    fs::write(&record, "{\"version\":1}").unwrap();
    assert_eq!(load(&record, 2_000).unwrap_err(), Miss::Damaged);
    let _ = fs::remove_dir_all(directory);
}

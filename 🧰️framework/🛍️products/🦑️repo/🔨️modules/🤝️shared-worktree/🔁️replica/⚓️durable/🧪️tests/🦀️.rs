//! 🧪️ The Rust twin decides every case of the shared fixture and renders every finding like the TypeScript module and the Python oracle.

use super::{finding, verdict, zero_file, Durability, TornLedger};
use serde_json::Value;
use std::fs;

const FIXTURE: &str = include_str!("🔣️.json");

fn bytes_of(content: &Value) -> Vec<u8> {
    let mut bytes = vec![0u8; content["zero"].as_u64().unwrap_or(0) as usize];
    bytes.extend_from_slice(content["text"].as_str().unwrap_or("").as_bytes());
    bytes
}

fn scratch(name: &str) -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(format!("durable-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

#[test]
fn every_case_of_the_shared_fixture_gets_its_verdict_from_the_bytes_on_disk() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let directory = scratch("cases");
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let observed = bytes_of(&case["observed"]);
        let file = directory.join(index.to_string());
        fs::write(&file, &observed).unwrap();
        let before = (case["recorded"]["operation"] == "put").then(|| bytes_of(&case["recorded"]["content"]));
        let recorded = before.as_ref().map(|bytes| (semio_framework_hash::sha256_hex(bytes), bytes.len() as u64));
        let got = verdict(recorded.as_ref().map(|(sha, bytes)| (sha.as_str(), *bytes)), &semio_framework_hash::sha256_hex(&observed), observed.len() as u64, zero_file(&file).unwrap());
        assert_eq!(got.name(), case["verdict"].as_str().unwrap(), "{}", case["name"]);
    }
    fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn the_findings_are_the_bilingual_sentences_of_the_fixture() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for case in fixture["findings"].as_array().unwrap() {
        let sample: Vec<String> = case["torn"]["sample"].as_array().unwrap().iter().map(|path| path.as_str().unwrap().to_owned()).collect();
        assert_eq!(finding(case["origin"].as_str().unwrap(), case["torn"]["count"].as_u64().unwrap(), case["torn"]["sinceMs"].as_u64().unwrap(), &sample), case["finding"], "{}", case["name"]);
    }
}

#[test]
fn the_ledger_reports_restores_within_the_window_and_the_barrier_settles() {
    let mut ledger = TornLedger::default();
    assert!(ledger.findings("o", 0).is_empty());
    ledger.note("a", 10);
    ledger.note("a", 11);
    assert_eq!(ledger.findings("o", 12)[0]["count"], 2);
    assert_eq!(ledger.findings("o", 12)[0]["sample"], serde_json::json!(["a"]));
    assert!(ledger.findings("o", 11 + super::policy("findingMilliseconds")).is_empty());
    let directory = scratch("barrier");
    let mut barrier = Durability::new(directory.clone());
    barrier.note(&directory.join("gone").join("deeper"));
    barrier.note(&directory);
    assert_eq!(barrier.pending(), 2);
    barrier.settle().unwrap();
    assert_eq!(barrier.pending(), 0);
    fs::remove_dir_all(&directory).unwrap();
}

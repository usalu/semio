//! 🧪️ Rust adapter of the fixture update mode: the shared corpus (switch values and mismatch summaries) and both modes on real files.
//!
//! @see ./🔣️.json
//! @see ./🥒️.feature

use super::{check_fixture, fixture_mismatch, fixture_mismatch_text, fixture_mode_of, FixtureError, FixtureMode, FixtureOutcome};
use std::path::PathBuf;

const CORPUS: &str = include_str!("🔣️.json");

fn corpus() -> serde_json::Value {
    serde_json::from_str(CORPUS).expect("the corpus is JSON")
}

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("fixture-update-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("scratch folder");
    path
}

fn optional_number(value: &serde_json::Value) -> Option<usize> {
    value.as_u64().map(|number| usize::try_from(number).expect("fits"))
}

fn optional_text(value: &serde_json::Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

#[test]
fn the_switch_values_of_the_corpus_choose_the_mode() {
    for row in corpus()["switches"].as_array().expect("switches") {
        let mode = fixture_mode_of(row["environment"]["SEMIO_FIXTURES_UPDATE"].as_str());
        let expected = if row["expect"] == "update" { FixtureMode::Update } else { FixtureMode::Normal };
        assert_eq!(mode, expected, "{}", row["name"]);
    }
}

#[test]
fn the_mismatch_summaries_of_the_corpus_match() {
    for row in corpus()["mismatches"].as_array().expect("mismatches") {
        let expected = row["expected"].as_str().map(str::as_bytes);
        let actual = fixture_mismatch(row["path"].as_str().expect("path"), expected, row["actual"].as_str().expect("actual").as_bytes());
        let want = &row["expect"];
        assert_eq!(actual.kind, want["kind"].as_str().expect("kind"), "{}", row["name"]);
        assert_eq!((actual.expected_bytes, Some(actual.actual_bytes), actual.expected_lines, Some(actual.actual_lines)), (optional_number(&want["expectedBytes"]), optional_number(&want["actualBytes"]), optional_number(&want["expectedLines"]), optional_number(&want["actualLines"])), "{}", row["name"]);
        assert_eq!((actual.expected_sha256.clone(), Some(actual.actual_sha256.clone())), (optional_text(&want["expectedSha256"]), optional_text(&want["actualSha256"])), "{}", row["name"]);
        assert_eq!((actual.line, actual.expected_line.clone(), actual.actual_line.clone()), (optional_number(&want["line"]), optional_text(&want["expectedLine"]), optional_text(&want["actualLine"])), "{}", row["name"]);
    }
}

#[test]
fn a_normal_run_refuses_a_changed_or_missing_fixture_and_writes_nothing() {
    let folder = scratch("normal");
    let present = folder.join("present.json");
    std::fs::write(&present, "{\"a\":1}\n").expect("seed");
    let missing = folder.join("nested").join("missing.json");
    assert!(matches!(check_fixture(&present, b"{\"a\":1}\n", FixtureMode::Normal), Ok(FixtureOutcome::Same)));
    match check_fixture(&present, b"{\"a\":2}\n", FixtureMode::Normal) {
        Err(FixtureError::Mismatch(mismatch)) => assert_eq!((mismatch.kind, mismatch.line, mismatch.expected_line.as_deref(), mismatch.actual_line.as_deref()), ("changed", Some(1), Some("{\"a\":1}"), Some("{\"a\":2}"))),
        other => panic!("a changed fixture must be refused: {other:?}"),
    }
    assert_eq!(std::fs::read(&present).expect("kept"), b"{\"a\":1}\n");
    assert!(matches!(check_fixture(&missing, b"x", FixtureMode::Normal), Err(FixtureError::Mismatch(ref mismatch)) if mismatch.kind == "missing"));
    assert!(!missing.exists() && !missing.parent().expect("parent").exists());
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn the_update_mode_writes_only_what_differs() {
    let folder = scratch("update");
    let present = folder.join("present.json");
    std::fs::write(&present, "old\n").expect("seed");
    let missing = folder.join("nested").join("missing.json");
    assert!(matches!(check_fixture(&present, b"new\n", FixtureMode::Update), Ok(FixtureOutcome::Written)));
    assert_eq!(std::fs::read(&present).expect("written"), b"new\n");
    assert!(matches!(check_fixture(&present, b"new\n", FixtureMode::Update), Ok(FixtureOutcome::Same)));
    assert!(matches!(check_fixture(&missing, b"created\n", FixtureMode::Update), Ok(FixtureOutcome::Written)));
    assert_eq!(std::fs::read(&missing).expect("created"), b"created\n");
    let strays: Vec<_> = std::fs::read_dir(&folder).expect("folder").filter_map(Result::ok).filter(|entry| entry.file_name().to_string_lossy().ends_with(".fixture-update")).collect();
    assert!(strays.is_empty(), "no staged file stays behind");
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn the_mismatch_text_names_path_sizes_and_the_switch_in_english_and_german() {
    let mismatch = fixture_mismatch("a/🔣️.json", Some(b"one\n"), b"two\n");
    let english = fixture_mismatch_text(&mismatch, &["en"]);
    let german = fixture_mismatch_text(&mismatch, &["de"]);
    for text in [&english, &german] {
        assert!(text.contains("a/🔣️.json") && text.contains("SEMIO_FIXTURES_UPDATE=1") && text.contains("\"one\"") && text.contains("\"two\""), "{text}");
    }
    assert!(english.contains("would change") && german.contains("würde sich ändern"));
    assert_eq!(fixture_mismatch_text(&mismatch, &["en", "de"]), format!("{english} / {german}"));
    let missing = fixture_mismatch_text(&fixture_mismatch("b.json", None, b"x"), &["en"]);
    assert!(missing.contains("is missing") && missing.contains("b.json"), "{missing}");
}

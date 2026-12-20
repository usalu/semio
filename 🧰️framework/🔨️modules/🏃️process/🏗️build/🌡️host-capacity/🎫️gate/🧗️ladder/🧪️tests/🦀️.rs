use super::*;
use serde_json::json;
use std::fs;

#[test]
fn projection_matches_neutral_vectors() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases {
        let mut grant = case["grant"].clone();
        let ladder = serde_json::to_vec(&case["ladder"]).unwrap();
        let ladder = parse(&ladder, "GrantLadder").unwrap();
        let _ = project(&mut grant, ladder, case["modified"].as_u64().unwrap(), case["now"].as_u64().unwrap());
        assert_eq!(grant, case["expected"], "{}", case["id"]);
    }
}

#[test]
fn reader_projects_only_completed_valid_uncancelled_sidecars() {
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&parent).unwrap();
    let root = parent.canonicalize().unwrap().join(format!("ladder-reader-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let reader = Reader::open(&root).unwrap();
    let path = root.join("test_job-1.ladder");
    let original = json!({"id":"test_job-1","priority":"batch","operation":"interactive-service","admittedAtMs":0});
    let mut row = original.clone();
    assert!(reader.project_locked(&mut row, &|| false).is_none());
    assert_eq!(row, original);
    fs::write(&path, br#"{"priority":"speculative","pausable":true}"#).unwrap();
    assert!(reader.project_locked(&mut row, &|| true).is_none());
    assert_eq!(row, original);
    assert!(reader.project_locked(&mut row, &|| false).is_some());
    assert_eq!(row["priority"], "speculative");
    assert_eq!(row["pausable"], true);
    for malformed in [br#"{"priority":"speculative","priority":"speculative"}"#.as_slice(), br#"{"unexpected":true}"#.as_slice(), b"{".as_slice()] {
        fs::write(&path, malformed).unwrap();
        let mut row = original.clone();
        assert!(reader.project_locked(&mut row, &|| false).is_none());
        assert_eq!(row, original);
    }
    fs::remove_dir_all(root).unwrap();
}

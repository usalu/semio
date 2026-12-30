use super::{Answer, cursor, replay, rows, serve};
use serde_json::Value;
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

fn cases() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("cases")
}

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("change-log-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(".git")).expect("checkout");
    root
}

fn words(value: &Value) -> Option<Vec<String>> {
    value.as_array().map(|items| items.iter().map(|item| item.as_str().expect("word").to_string()).collect())
}

fn quiet(_: &Path, _: &str) -> Option<Answer> {
    Some(Answer { token: "t".to_string(), paths: Some(Vec::new()) })
}

#[test]
fn the_rows_of_an_answer() {
    for case in cases()["rows"].as_array().expect("cases") {
        let found: Vec<Value> = rows(&words(&case["paths"]).expect("paths")).into_iter().map(|change| serde_json::json!([change.path, change.rescan])).collect();
        assert_eq!(Value::from(found), case["rows"], "{}", case["name"]);
    }
}

#[test]
fn a_reader_learns_what_moved_since_its_cursor() {
    for (number, case) in cases()["replay"].as_array().expect("cases").iter().enumerate() {
        let root = scratch(&format!("replay-{number}"));
        let next = RefCell::new(Some(Vec::new()));
        let source = |_: &Path, _: &str| Some(Answer { token: "t".to_string(), paths: next.borrow().clone() });
        let start = cursor(&root, &source).expect("first cursor");
        for kept in case["kept"].as_array().expect("kept") {
            next.replace(words(kept));
            cursor(&root, &source).expect("keep");
        }
        next.replace(words(&case["live"]));
        let found = replay(&root, &start, &source).expect("replay");
        assert_eq!(found.everything, case["everything"] == true, "{}", case["name"]);
        assert_eq!(found.changes.into_iter().map(|change| change.path).collect::<Vec<_>>(), words(&case["changes"]).expect("changes"), "{}", case["name"]);
        fs::remove_dir_all(root).expect("cleanup");
    }
}

#[test]
fn a_foreign_cursor_answers_everything_and_no_source_answers_nothing() {
    let root = scratch("foreign");
    let mut start = cursor(&root, &quiet).expect("cursor");
    start.log.push('x');
    assert!(replay(&root, &start, &quiet).expect("replay").everything);
    assert!(replay(&root, &start, &|_, _| None).is_none());
    fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn the_keeper_ends_when_the_checkout_is_gone() {
    let root = scratch("gone");
    cursor(&root, &quiet).expect("cursor");
    fs::remove_dir(root.join(".git")).expect("gone");
    serve(&root, &quiet, &AtomicBool::new(false)).expect("ends");
    fs::remove_dir_all(root).expect("cleanup");
}

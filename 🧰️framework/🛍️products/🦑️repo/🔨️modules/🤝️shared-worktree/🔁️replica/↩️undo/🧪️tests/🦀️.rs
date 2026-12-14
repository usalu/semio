//! 🧪️ Runs the language-agnostic fixture of `../🧬️schema/🔣️.json`, the same file the TypeScript test reads, against stores written by the Rust journal client.

use super::*;
use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_replica_journal::{append::append_events, hlc::{format_hlc, Clock}};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::json;
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

fn fixture() -> Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!("replica-undo-{name}-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn sha(text: &str) -> String { hex_lower(&{ let mut hash = Sha256::new(); hash.update(text.as_bytes()); hash.finalize() }) }

fn build(row: &Value) -> (PathBuf, PathBuf) {
    let (store, worktree) = (scratch("store"), scratch("tree"));
    let resolve = |base: &Value| -> Value {
        let Some(text) = base.as_str() else { return Value::Null };
        let (mode, name) = text.split_once(':').unwrap();
        let content = row["blobs"][name].as_str().unwrap();
        let digest = sha(content);
        if mode != "missing" {
            let file = blob_path(&store, &digest).unwrap();
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, if mode == "blob" { content.to_owned() } else { format!("corrupt!{content}") }).unwrap();
        }
        json!(digest)
    };
    let mut by_origin: BTreeMap<String, Vec<Event>> = BTreeMap::new();
    for item in row["events"].as_array().unwrap() {
        let origin = item["origin"].as_str().unwrap();
        let hlc = format_hlc(Clock { ms: item["ms"].as_u64().unwrap(), counter: item["counter"].as_u64().unwrap() }, origin).unwrap();
        let mut value = json!({"version": 1, "hlc": hlc, "operation": item["operation"], "path": item["path"]});
        if item["operation"] == "put" {
            let content = item["content"].as_str().unwrap();
            value["sha256"] = json!(sha(content));
            value["bytes"] = json!(content.len());
            value["executable"] = json!(false);
            value["kind"] = json!("file");
            value["base"] = Value::Null;
        } else {
            for key in ["kind", "executable", "target"] { if let Some(found) = item.get(key) { value[key] = found.clone(); } }
            value["base"] = resolve(item.get("base").unwrap_or(&Value::Null));
        }
        by_origin.entry(origin.to_owned()).or_default().push(Event::from_value(&value).unwrap());
    }
    for (origin, events) in by_origin { append_events(&store, &origin, &events, &mut |_| {}, &|| false).unwrap(); }
    for (path, entry) in row["before"].as_object().unwrap() {
        let file = worktree.join(path.split('/').collect::<PathBuf>());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        match entry.get("link") { Some(target) => link_to(target.as_str().unwrap(), &file).unwrap(), None => { fs::write(&file, entry["file"].as_str().unwrap()).unwrap(); set_executable(&file, entry["executable"] == true); } }
    }
    (store, worktree)
}

#[cfg(unix)]
fn set_executable(file: &Path, executable: bool) { use std::os::unix::fs::PermissionsExt; fs::set_permissions(file, fs::Permissions::from_mode(if executable { 0o755 } else { 0o644 })).unwrap(); }

#[cfg(not(unix))]
fn set_executable(_: &Path, _: bool) {}

#[cfg(unix)]
fn is_executable(info: &fs::Metadata) -> bool { use std::os::unix::fs::PermissionsExt; info.permissions().mode() & 0o100 != 0 }

#[cfg(not(unix))]
fn is_executable(_: &fs::Metadata) -> bool { false }

fn tree(root: &Path, directory: &Path, found: &mut serde_json::Map<String, Value>) {
    let mut names: Vec<PathBuf> = fs::read_dir(directory).unwrap().map(|entry| entry.unwrap().path()).collect();
    names.sort();
    for file in names {
        let info = fs::symlink_metadata(&file).unwrap();
        let path = file.strip_prefix(root).unwrap().components().map(|part| part.as_os_str().to_str().unwrap()).collect::<Vec<_>>().join("/");
        if info.file_type().is_symlink() { found.insert(path, json!({"link": fs::read_link(&file).unwrap().to_str().unwrap()})); }
        else if info.is_dir() { tree(root, &file, found); }
        else { found.insert(path, json!({"file": fs::read_to_string(&file).unwrap(), "executable": is_executable(&info)})); }
    }
}

fn tree_of(root: &Path) -> Value { let mut found = serde_json::Map::new(); tree(root, root, &mut found); Value::Object(found) }

fn request(value: &Value) -> Request { Request { origin: value["origin"].as_str().unwrap().to_owned(), since_ms: value["sinceMs"].as_u64().unwrap(), until_ms: value["untilMs"].as_u64().unwrap(), dry_run: value["dryRun"].as_bool().unwrap() } }

#[test]
fn the_fixture_is_closed_against_the_schema() {
    let mut schema: Value = serde_json::from_str(SCHEMA).unwrap();
    schema["$ref"] = json!("#/definitions/Fixture");
    assert!(OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap().validate_json(&fixture().to_string()).is_ok());
}

#[test]
fn every_case_of_the_fixture_restores_the_tree_and_reports_what_the_typescript_undo_does() {
    for row in fixture()["cases"].as_array().unwrap() {
        let (store, worktree) = build(row);
        let report = undo_deletes(&store, &worktree, &request(&row["request"]), &|| false, &mut |_, _, _| {}).unwrap();
        assert_eq!(report.to_value(), row["report"], "{}", row["name"]);
        assert_eq!(tree_of(&worktree), row["after"], "{}", row["name"]);
    }
}

#[test]
fn a_cancelled_undo_keeps_what_it_restored_and_a_second_run_finishes_it() {
    let start = 1_788_000_000_000u64;
    let events: Vec<Value> = (0..300u64).map(|index| json!({"origin": "g1-m06", "ms": start + index, "counter": index, "operation": "delete", "path": format!("bulk/{index:04}.txt"), "kind": "file", "executable": false, "base": "blob:a"})).collect();
    let row = json!({"blobs": {"a": "alpha"}, "events": events, "before": {}});
    let (store, worktree) = build(&row);
    let asked = Request { origin: "g1-m06".into(), since_ms: start, until_ms: start + 300, dry_run: false };
    let stop = AtomicBool::new(false);
    let first = undo_deletes(&store, &worktree, &asked, &|| stop.load(Ordering::Relaxed), &mut |stage, done, _| { if stage == Stage::Restore && done >= 256 { stop.store(true, Ordering::Relaxed); } }).unwrap();
    assert!(first.cancelled && first.restored >= 255 && first.restored < 300);
    assert_eq!(tree_of(&worktree).as_object().unwrap().len() as u64, first.restored);
    let second = undo_deletes(&store, &worktree, &asked, &|| false, &mut |_, _, _| {}).unwrap();
    assert!(!second.cancelled && second.candidates == 300 && second.present == first.restored && second.restored == 300 - first.restored);
    assert_eq!(tree_of(&worktree).as_object().unwrap().len(), 300);
}

#[test]
fn every_message_exists_in_both_languages() {
    for key in ["undo.cancelled", "undo.window", "undo.mode.dry", "undo.mode.apply"] { assert!(!text(Language::En, key).is_empty() && !text(Language::De, key).is_empty()); }
}

#[test]
fn restore_brings_a_path_or_a_batch_back_from_the_delete_ledger_without_the_journal() {
    use semio_framework_replica_delete_breaker::ledger::{write_batch, Batch, Row, RowKind};
    let (store, worktree) = (scratch("trash-store"), scratch("trash-tree"));
    let digest = sha("kept bytes");
    let file = blob_path(&store, &digest).unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "kept bytes").unwrap();
    let rows = vec![Row { path: "d/one.txt".into(), base: Some(digest.clone()), kind: RowKind::File { executable: true } }, Row { path: "d/two.txt".into(), base: Some(digest), kind: RowKind::File { executable: false } }, Row { path: "d/alias".into(), base: None, kind: RowKind::Link { target: "one.txt".into() } }];
    let now = 5_000_000_000_000;
    let batch = Batch { id: format!("{now:013}-abc123"), origin: "m1".into(), wall_ms: now, count: 3, sample: vec![], machine: "m1".into(), pid: 1, reason: "within-limits".into(), process: None, intent: None, note: None };
    write_batch(&store, &batch, &rows).unwrap();
    let never = || false;
    let mut quiet = |_: Stage, _: u64, _: u64| {};
    let dry = restore_deleted(&store, &worktree, &RestoreRequest { target: Some("d/one.txt".into()), batch: None, dry_run: true }, now + 1, &never, &mut quiet).unwrap();
    assert_eq!((dry.candidates, dry.restored), (1, 1));
    assert!(!worktree.join("d").join("one.txt").exists());
    let one = restore_deleted(&store, &worktree, &RestoreRequest { target: Some("d/one.txt".into()), batch: None, dry_run: false }, now + 1, &never, &mut quiet).unwrap();
    assert_eq!(one.restored, 1);
    assert_eq!(fs::read_to_string(worktree.join("d").join("one.txt")).unwrap(), "kept bytes");
    let whole = restore_deleted(&store, &worktree, &RestoreRequest { target: None, batch: Some(batch.id.clone()), dry_run: false }, now + 1, &never, &mut quiet).unwrap();
    assert_eq!((whole.candidates, whole.present, whole.restored, whole.links), (3, 1, 2, 1));
    let expired = restore_deleted(&store, &worktree, &RestoreRequest::default(), now + semio_framework_replica_delete_breaker::ledger::trash_retention_ms() + 1, &never, &mut quiet).unwrap();
    assert_eq!(expired.candidates, 0);
    let _ = fs::remove_dir_all(&store);
    let _ = fs::remove_dir_all(&worktree);
}

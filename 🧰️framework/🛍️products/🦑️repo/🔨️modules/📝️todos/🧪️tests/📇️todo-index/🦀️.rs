//! 📇️ The todo index judged against the scan it replaces and against a history stated as data: `🧫️fixtures/📇️todo-index.json`
//! lists, step by step, the todos, how the listing was answered and how many files it re-read; `serde_json` is the third party
//! reader of the persisted documents.

use super::*;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::time::{Duration, UNIX_EPOCH};

struct Directory(PathBuf);

impl Drop for Directory {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📇️todo-index.json")).unwrap()
}

fn render(todo: &Todo) -> String {
    let location = todo.location.as_ref().map_or("-".to_string(), |location| format!("{}:{}:{}", location.file_path, location.line, location.column));
    format!("{}|{}|{}|{}|{location}", todo.id, todo.name, todo.description, todo.parent_id)
}

fn rendered(todos: &[Todo]) -> Vec<String> { todos.iter().map(render).collect() }

fn expected(step: &Value) -> Vec<String> { step["todos"].as_array().unwrap().iter().map(|row| row.as_str().unwrap().to_string()).collect() }

fn workspace(label: &str) -> (Directory, PathBuf, IndexFiles) {
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let base = Directory(artifacts.join(format!("ti-{label}-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&base.0);
    let root = base.0.join("r");
    std::fs::create_dir_all(&root).unwrap();
    let cache = root.join(".cache").join("t");
    let files = IndexFiles { index: cache.join("i.json"), stamps: cache.join("s.json") };
    (base, root, files)
}

fn fix(path: &Path, seconds: u64) {
    let past = UNIX_EPOCH + Duration::from_secs(1_700_000_000 + seconds);
    std::fs::File::open(path).unwrap().set_modified(past).unwrap();
}

fn apply(root: &Path, step: &Value, number: u64) {
    let mut touched: Vec<PathBuf> = Vec::new();
    for file in step["write"].as_array().into_iter().flatten() {
        let path = file["path"].as_str().unwrap().split('/').fold(root.to_path_buf(), |current, segment| current.join(segment));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, file["content"].as_str().unwrap()).unwrap();
        touched.push(path);
    }
    for path in step["remove"].as_array().into_iter().flatten() {
        let path = path.as_str().unwrap().split('/').fold(root.to_path_buf(), |current, segment| current.join(segment));
        if path.is_dir() { std::fs::remove_dir_all(&path).unwrap(); } else { std::fs::remove_file(&path).unwrap(); }
        touched.push(path);
    }
    if step["fresh"] == true { return; }
    let mut folders: HashSet<PathBuf> = HashSet::new();
    for path in &touched {
        if path.is_file() { fix(path, number * 10); }
        let mut parent = path.parent();
        while let Some(folder) = parent.filter(|folder| folder.starts_with(root)) {
            folders.insert(folder.to_path_buf());
            parent = folder.parent();
        }
    }
    for folder in folders.iter().filter(|folder| folder.is_dir()) { fix(folder, number * 10); }
}

fn history(label: &str, journal: bool) {
    let fixture = fixture();
    let mut answered = 0;
    let (_base, root, files) = workspace(label);
    for (number, step) in fixture["steps"].as_array().unwrap().iter().enumerate() {
        let name = step["name"].as_str().unwrap();
        apply(&root, step, number as u64 + 1);
        let index = TodoIndex::new(&root, files.clone()).with_journal(journal);
        let (listed, report) = index.list_reported().unwrap();
        assert_eq!(rendered(&listed), expected(step), "{name}");
        assert_eq!(listed, scan_todos(&FsTodoTree::new(&root)), "{name} against the full scan");
        if !journal {
            let mode = if step["mode"] == "cold" { IndexMode::Cold } else { IndexMode::Stamps };
            assert_eq!((report.mode, report.extracted), (mode, step["extracted"].as_u64().unwrap() as usize), "{name}");
        } else if report.mode == IndexMode::Journal {
            answered += 1;
        }
        let persisted: Value = serde_json::from_slice(&std::fs::read(&files.index).unwrap()).unwrap();
        assert_eq!(persisted["version"], 1, "{name}");
        let held: usize = persisted["files"].as_array().unwrap().iter().map(|entry| entry["todos"].as_array().unwrap().len()).sum();
        assert_eq!(held, listed.len(), "{name}");
    }
    if journal { assert!(answered >= 5, "the journal answered only {answered} listings"); }
}

#[test]
#[cfg(unix)]
fn the_stamp_validated_index_answers_exactly_the_full_scan_through_every_change() { history("stamps", false); }

#[test]
#[cfg(target_os = "macos")]
fn the_journal_validated_index_answers_exactly_the_full_scan_through_every_change() { history("journal", true); }

#[test]
#[cfg(unix)]
fn an_unreadable_or_foreign_index_is_a_cold_scan_and_a_cancelled_scan_changes_nothing() {
    let fixture = fixture();
    let (_base, root, files) = workspace("cold");
    apply(&root, &fixture["steps"][0], 1);
    let first = TodoIndex::new(&root, files.clone()).with_journal(false);
    assert_eq!(rendered(&first.list().unwrap()), expected(&fixture["steps"][0]));
    std::fs::write(&files.index, "not json").unwrap();
    std::fs::write(&files.stamps, "{\"version\":9,\"at\":0,\"folders\":[]}").unwrap();
    let (listed, report) = TodoIndex::new(&root, files.clone()).with_journal(false).list_reported().unwrap();
    assert_eq!((report.mode, report.extracted), (IndexMode::Cold, 5));
    assert_eq!(rendered(&listed), expected(&fixture["steps"][0]));
    std::fs::remove_file(&files.index).unwrap();
    std::fs::remove_file(&files.stamps).unwrap();
    let entered = std::sync::atomic::AtomicUsize::new(0);
    let stop = |_: &str| entered.fetch_add(1, Ordering::Relaxed) < 2;
    let refused = TodoIndex::new(&root, files.clone()).with_journal(false).with_observer(&stop).list();
    assert_eq!(refused, Err(TodoError::Port("request cancelled".into())));
    assert!(!files.index.exists() && !files.stamps.exists());
    assert_eq!(rendered(&TodoIndex::new(&root, files).with_journal(false).list().unwrap()), expected(&fixture["steps"][0]));
}

#[test]
#[cfg(unix)]
fn a_folder_that_did_not_move_is_pruned_until_the_daily_verification_and_a_locator_finds_todos() {
    let fixture = fixture();
    let (_base, root, files) = workspace("prune");
    apply(&root, &fixture["steps"][0], 1);
    let index = || TodoIndex::new(&root, files.clone()).with_journal(false);
    assert_eq!(index().list().unwrap().len(), 5);
    let folder = root.join("b");
    let before = std::fs::metadata(&folder).unwrap().modified().unwrap();
    std::fs::write(folder.join("c.ts"), "// TODO Beta: edited quietly\n").unwrap();
    fix(&folder.join("c.ts"), 999);
    std::fs::File::open(&folder).unwrap().set_modified(before).unwrap();
    let (pruned, report) = index().list_reported().unwrap();
    assert_eq!((report.mode, report.extracted), (IndexMode::Stamps, 0));
    assert_eq!(pruned.iter().find(|todo| todo.name == "Beta").unwrap().description, "second");
    let mut bytes = std::fs::read(&files.stamps).unwrap();
    bytes[12..20].fill(0);
    std::fs::write(&files.stamps, bytes).unwrap();
    let (verified, report) = index().list_reported().unwrap();
    assert_eq!(report.extracted, 1);
    assert_eq!(verified.iter().find(|todo| todo.name == "Beta").unwrap().description, "edited quietly");
    assert_eq!(index().list_reported().unwrap().1.extracted, 0);
    let located = index().locate("ALPHA").unwrap();
    assert_eq!(located.as_deref(), Some("a/main.rs"));
    assert_eq!(index().locate("MISSING").unwrap(), None);
    let tree = FsTodoTree::new(&root);
    let emitter = MemoryEmitter::new();
    let locator = index();
    let todos = Todos::new(&tree, &emitter, "tester").with_locator(&locator);
    let changed = todos.change(&TodoChangeInput { id: "ALPHA".into(), name: None, description: Some("rewritten".into()) }).unwrap();
    assert_eq!(changed.description, "rewritten");
    assert!(std::fs::read_to_string(root.join("a").join("main.rs")).unwrap().contains("// TODO Alpha: rewritten"));
    assert!(todos.delete("BARE").unwrap());
    assert_eq!(todos.find("BARE"), Err(TodoError::NotFound));
    assert_eq!(todos.find("ALPHA").unwrap().description, "rewritten");
}

#[test]
#[ignore = "reads a whole checkout: SEMIO_REAL_ROOT names it, SEMIO_TEST_ARTIFACT_DIR receives todos-*.json; SEMIO_REAL_SEED names a scratch folder below the root that gets todo files created and removed between rounds; SEMIO_REAL_SCAN=1 also runs the full scan after every round and compares (minutes)"]
fn on_a_real_checkout_the_index_and_the_full_scan_list_the_same_bytes() {
    let root = PathBuf::from(std::env::var_os("SEMIO_REAL_ROOT").expect("SEMIO_REAL_ROOT"));
    let out = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("SEMIO_TEST_ARTIFACT_DIR"));
    let seed = std::env::var_os("SEMIO_REAL_SEED").map(|folder| root.join(folder));
    let cache = root.join(".cache").join("t");
    let files = IndexFiles { index: cache.join("real-todos.json"), stamps: cache.join("real-stamps.bin") };
    let _ = (std::fs::remove_file(&files.index), std::fs::remove_file(&files.stamps));
    let write = |name: &str, todos: &[Todo]| std::fs::write(out.join(name), serde_json::to_vec_pretty(todos).unwrap()).unwrap();
    for (round, journal) in [(0, false), (1, false), (2, false), (3, true), (4, true), (5, true), (6, true)] {
        if let Some(seed) = &seed {
            std::fs::create_dir_all(seed).unwrap();
            std::fs::write(seed.join(format!("seed-{round}.ts")), format!("// TODO Seed {round}: round {round}\n")).unwrap();
            if round % 2 == 1 { let _ = std::fs::remove_file(seed.join(format!("seed-{}.ts", round - 1))); }
            if round == 3 { let _ = std::fs::remove_file(seed.join(".todos.md")); }
            if round == 3 || round == 0 { std::fs::write(seed.join(".todos.md"), format!("- TODO Folder {round}: from round {round}\n")).unwrap(); }
        }
        let started = std::time::Instant::now();
        let (listed, report) = TodoIndex::new(&root, files.clone()).with_journal(journal).list_reported().unwrap();
        eprintln!("index round {round} journal {journal} {:?}: {report:?}, {} todos", started.elapsed(), listed.len());
        write(&format!("todos-index-{round}.json"), &listed);
        if std::env::var_os("SEMIO_REAL_SCAN").is_some() {
            let started = std::time::Instant::now();
            let scanned = scan_todos(&FsTodoTree::new(&root));
            eprintln!("full scan {:?}: {} todos", started.elapsed(), scanned.len());
            write(&format!("todos-scan-{round}.json"), &scanned);
            assert_eq!(listed, scanned, "round {round}");
        }
    }
    if let Some(seed) = &seed { let _ = std::fs::remove_dir_all(seed); }
    let _ = (std::fs::remove_file(&files.index), std::fs::remove_file(&files.stamps));
}

//! 🧪️ Plays the language-agnostic event vectors against every backend of this platform and the polling fallback, and checks the acceptance of the layout the daemon uses.
//! @see ./🧫️fixtures/🔣️.json

use super::*;
use semio_framework_watch_policy::roots::layout;
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, fs, time::{Duration, Instant, SystemTime}};

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn temp(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir().join(format!("watcher-{label}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(path).unwrap()
}

fn replica_layout(fixture: &Value) -> Layout {
    let expanded: BTreeMap<String, Vec<String>> = fixture["expanded"].as_object().unwrap().iter().map(|(name, children)| (name.clone(), children.as_array().unwrap().iter().map(|child| child.as_str().unwrap().to_owned()).collect())).collect();
    layout("replica", expanded)
}

fn apply(root: &Path, op: &Value) {
    let target = |key: &str| op[key].as_str().unwrap().split('/').fold(root.to_owned(), |base, part| base.join(part));
    match op["do"].as_str().unwrap() {
        "mkdir" => fs::create_dir_all(target("path")).unwrap(),
        "write" => { let file = target("path"); fs::create_dir_all(file.parent().unwrap()).unwrap(); fs::write(file, op["text"].as_str().unwrap_or("1")).unwrap(); }
        "remove" => fs::remove_file(target("path")).unwrap(),
        "rename" => fs::rename(target("path"), target("to")).unwrap(),
        #[cfg(unix)]
        "symlink" => std::os::unix::fs::symlink(op["text"].as_str().unwrap(), target("path")).unwrap(),
        #[cfg(not(unix))]
        "symlink" => {}
        _ => std::thread::sleep(Duration::from_millis(op["ms"].as_u64().unwrap())),
    }
}

fn play(choice: Choice, only: Option<&str>) {
    let document = fixture();
    let layout = replica_layout(&document);
    for case in document["cases"].as_array().unwrap() {
        if only.is_some_and(|name| !case["name"].as_str().unwrap().contains(name)) { continue; }
        let root = temp("case");
        for directory in case["dirs"].as_array().unwrap() { fs::create_dir_all(directory.as_str().unwrap().split('/').fold(root.clone(), |base, part| base.join(part))).unwrap(); }
        let mut watch = open_with(&root, &layout, choice, 50).unwrap_or_else(|reason| panic!("{choice:?}: {reason}"));
        std::thread::sleep(Duration::from_millis(300));
        let wanted: BTreeSet<&str> = case["seen"].as_array().unwrap().iter().map(|path| path.as_str().unwrap()).collect();
        let mut seen = BTreeSet::new();
        let mut all = Vec::new();
        for op in case["ops"].as_array().unwrap() {
            apply(&root, op);
            for message in watch.drain() { if let Message::Event { path, .. } = message { all.push(path.clone()); seen.insert(path); } }
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline && !wanted.iter().all(|path| seen.contains(*path)) {
            std::thread::sleep(Duration::from_millis(25));
            for message in watch.drain() { if let Message::Event { path, .. } = message { all.push(path.clone()); seen.insert(path); } }
        }
        std::thread::sleep(Duration::from_millis(300));
        for message in watch.drain() { if let Message::Event { path, .. } = message { all.push(path); } }
        for path in &wanted { assert!(all.iter().any(|seen| seen == path), "{choice:?} {}: {path} missing in {all:?}", case["name"]); }
        for prefix in case["never"].as_array().unwrap() { assert!(!all.iter().any(|path| path.starts_with(prefix.as_str().unwrap())), "{choice:?} {}: {prefix} reported in {all:?}", case["name"]); }
        drop(watch);
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn the_polling_backend_delivers_the_event_vectors() { play(Choice::Poll, None); }

#[test]
fn the_native_backend_delivers_the_event_vectors() {
    let root = temp("probe");
    if let Err(reason) = open_with(&root, &replica_layout(&fixture()), Choice::Native, 50) { panic!("the native backend of this platform cannot be opened: {reason}"); }
    play(Choice::Native, None);
}

#[test]
fn open_falls_back_to_polling_with_a_reason_when_the_native_backend_cannot_open() {
    let missing = temp("gone").join("nowhere");
    let watch = open(&missing, &replica_layout(&fixture()), 50);
    assert_eq!(watch.backend(), "poll");
    assert!(watch.fallback().is_some());
    let root = temp("native");
    assert!(open(&root, &replica_layout(&fixture()), 50).fallback().is_none());
}

#[test]
fn relative_paths_are_posix_and_exclude_the_root() {
    assert_eq!(relative(Path::new("/r"), Path::new("/r/a/b")), Some("a/b".to_owned()));
    assert_eq!(relative(Path::new("/r"), Path::new("/r")), None);
    assert_eq!(relative(Path::new("/r"), Path::new("/other/a")), None);
}

#[cfg(target_os = "macos")]
#[test]
fn closing_the_watcher_waits_for_a_delivery_that_is_still_running() {
    use std::sync::atomic::Ordering::SeqCst;
    let root = temp("close");
    let watch = fsevents::open(&root, &replica_layout(&fixture())).unwrap();
    let probe = watch.probe();
    probe.hold_ms.store(400, SeqCst);
    std::thread::sleep(Duration::from_millis(300));
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut turn = 0;
    while probe.running.load(SeqCst) == 0 && Instant::now() < deadline { fs::write(root.join(format!("a{turn}.txt")), "1").unwrap(); turn += 1; std::thread::sleep(Duration::from_millis(5)); }
    assert_eq!(probe.running.load(SeqCst), 1, "a delivery runs while the watcher closes");
    drop(watch);
    assert_eq!(probe.running.load(SeqCst), 0, "the memory a delivery works on is freed only after it ended");
    let started = probe.started.load(SeqCst);
    fs::write(root.join("late.txt"), "1").unwrap();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(probe.started.load(SeqCst), started, "a closed watcher delivers nothing");
    let _ = fs::remove_dir_all(&root);
}

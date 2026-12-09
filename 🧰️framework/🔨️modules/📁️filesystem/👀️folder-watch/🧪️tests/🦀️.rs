use super::*;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

const QUIET: Duration = Duration::from_millis(500);
const PATIENCE: Duration = Duration::from_secs(5);

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("folder watch fixture") }

fn acceptance(rule: &Value) -> Accept {
    let suffix = rule["suffix"].as_str().expect("suffix").to_owned();
    let hidden = rule["hidden"].as_bool().expect("hidden");
    Arc::new(move |path: &Path| path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.ends_with(&suffix) && (hidden || !name.starts_with('.'))))
}

fn apply(root: &Path, step: &Value) {
    let at = |key: &str| step[key].as_str().map(|relative| root.join(relative));
    if let Some(folder) = at("mkdir") { fs::create_dir_all(folder).unwrap(); }
    if let Some(stage) = at("stage") { fs::create_dir_all(stage.parent().unwrap()).unwrap(); fs::write(stage, "").unwrap(); }
    if let (Some(from), Some(to)) = (at("move"), at("to")) { fs::rename(from, to).unwrap(); }
    if let Some(file) = at("write") { fs::write(file, step["text"].as_str().unwrap_or("")).unwrap(); }
    if let Some(file) = at("remove") { fs::remove_file(file).unwrap(); }
}

fn run(mode: Mode, interval: Duration) {
    let fixture = fixture();
    let accept = acceptance(&fixture["accept"]);
    for (index, scenario) in fixture["scenarios"].as_array().unwrap().iter().enumerate() {
        let root = std::env::temp_dir().join(format!("folder-watch-{}-{index}-{mode:?}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        for step in scenario["setup"].as_array().unwrap() { apply(&root, step); }
        let (sender, receiver) = mpsc::channel();
        let options = Options { mode, debounce: Duration::from_millis(50), interval };
        let watch = Watch::with(vec![Subject { path: root.clone(), depth: scenario["depth"].as_u64().unwrap() as usize }], Arc::clone(&accept), options, move || { let _ = sender.send(()); });
        if mode == Mode::Auto { assert_eq!(watch.backends(), [Backend::Native], "{}", scenario["name"]); }
        std::thread::sleep(Duration::from_millis(400));
        while receiver.try_recv().is_ok() {}
        std::thread::sleep(interval * 2);
        while receiver.try_recv().is_ok() {}
        for step in scenario["steps"].as_array().unwrap() { apply(&root, step); }
        let expected = scenario["notified"].as_bool().unwrap();
        let wait = if expected { PATIENCE } else { QUIET.max(interval * 3) };
        assert_eq!(receiver.recv_timeout(wait).is_ok(), expected, "{} ({mode:?})", scenario["name"]);
        drop(watch);
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn the_operating_system_reports_the_fixture_scenarios() { run(Mode::Auto, Duration::from_millis(100)); }

#[test]
fn the_fingerprint_reports_the_same_scenarios() { run(Mode::Fingerprint, Duration::from_millis(150)); }

#[test]
fn a_burst_is_one_notification_and_a_stopped_watch_is_silent() {
    let root = std::env::temp_dir().join(format!("folder-watch-burst-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    let options = Options { debounce: Duration::from_millis(300), ..Options::default() };
    let watch = Watch::with(vec![Subject { path: root.clone(), depth: 0 }], Arc::new(|_| true), options, move || { seen.fetch_add(1, Ordering::SeqCst); });
    std::thread::sleep(Duration::from_millis(400));
    count.store(0, Ordering::SeqCst);
    for index in 0..20 { fs::write(root.join(format!("{index}.json")), "").unwrap(); }
    std::thread::sleep(Duration::from_millis(1200));
    assert_eq!(count.load(Ordering::SeqCst), 1);
    drop(watch);
    fs::write(root.join("late.json"), "").unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(count.load(Ordering::SeqCst), 1);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_missing_folder_falls_back_and_local_folders_are_not_remote() {
    let missing = std::env::temp_dir().join(format!("folder-watch-missing-{}", std::process::id()));
    let watch = Watch::start(vec![Subject { path: missing, depth: 0 }], Arc::new(|_| true), || {});
    assert_eq!(watch.backends(), [Backend::Fingerprint]);
    assert!(!is_remote(&std::env::temp_dir()));
}

fn vectors() -> Value { serde_json::from_str(include_str!("🧫️fixtures/📜️history-vectors.json")).unwrap() }

fn assert_replay(replay: &crate::Replay, root: &Path, vectors: &Value, label: &str) {
    assert!(!replay.everything, "{label}");
    for want in vectors["expect"].as_array().unwrap() {
        let path = want["path"].as_str().unwrap();
        let found = replay.changes.iter().find(|change| change.path == root.join(path)).unwrap_or_else(|| panic!("{label}: {path} missing in {:?}", replay.changes));
        if let Some(folder) = want["folder"].as_bool() { assert_eq!(found.folder, folder, "{label} {path}"); }
        if let Some(appeared) = want["appeared"].as_bool() { assert_eq!(found.appeared, appeared, "{label} {path}"); }
    }
    assert!(replay.changes.iter().all(|change| !change.path.to_string_lossy().contains(".folder-history-")), "{label}");
}

#[test]
fn the_file_journal_replays_the_vectors_only_while_its_lease_is_fresh() {
    use crate::history::journal::{cursor, replay, Writer, LEASE};
    let vectors = vectors();
    let base = std::env::temp_dir().join(format!("folder-journal-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (root, folder) = (base.join("r"), base.join("r").join(".cache"));
    fs::create_dir_all(&root).unwrap();
    let root = fs::canonicalize(&root).unwrap();
    let mut writer = Writer::start(&folder).unwrap();
    assert!(cursor(&folder).is_none(), "an incomplete lease is not a feed");
    writer.beat(true).unwrap();
    let since = cursor(&folder).expect("a cursor");
    for step in vectors["steps"].as_array().unwrap() {
        let row = step["row"].as_array().unwrap();
        writer.append(&[(row[0].as_str().unwrap().chars().next().unwrap(), row[1] == "d", step["path"].as_str().unwrap())]).unwrap();
    }
    writer.append(&[('m', false, vectors["escapes"][0]["path"].as_str().unwrap())]).unwrap();
    let found = replay(&root, &folder, &since).expect("a replay");
    assert_replay(&found, &root, &vectors, "file journal");
    assert!(found.changes.iter().any(|change| change.path == root.join("odd\\name\twith tab")), "{:?}", found.changes);
    assert_eq!(replay(&root, &folder, &crate::Cursor { volume: "other".into(), id: since.id }), None);
    assert_eq!(replay(&root, &folder, &crate::Cursor { volume: since.volume.clone(), id: 1 << 40 }), None);
    let end = cursor(&folder).unwrap();
    assert_eq!(replay(&root, &folder, &end).unwrap().changes.len(), 0);
    let mut lease: Value = serde_json::from_slice(&fs::read(folder.join(LEASE)).unwrap()).unwrap();
    lease["beatMs"] = 0.into();
    fs::write(folder.join(LEASE), lease.to_string()).unwrap();
    assert!(cursor(&folder).is_none() && replay(&root, &folder, &since).is_none(), "a stale lease is no feed");
    writer.retire();
    let _ = fs::remove_dir_all(&base);
}

#[test]
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
fn the_native_journal_replays_the_vectors_including_the_last_write() {
    let vectors = vectors();
    let base = std::env::temp_dir().join(format!("folder-history-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("sub")).unwrap();
    let root = fs::canonicalize(&base).unwrap();
    let folder = root.join(".cache");
    fs::create_dir_all(&folder).unwrap();
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    #[cfg(target_os = "linux")]
    let recorder = {
        let (root, folder, stop) = (root.clone(), folder.clone(), Arc::clone(&stop));
        let skip: Arc<dyn Fn(&Path) -> bool + Send + Sync> = Arc::new(|_| false);
        std::thread::spawn(move || crate::history::journal::record(&root, &folder, skip, Duration::from_secs(60), &stop))
    };
    #[cfg(target_os = "linux")]
    std::thread::sleep(Duration::from_millis(1500));
    let Some(since) = crate::cursor(&root, &folder) else {
        eprintln!("no readable journal on this machine: the stamp comparison answers instead");
        return;
    };
    for step in vectors["steps"].as_array().unwrap() {
        let path = root.join(step["path"].as_str().unwrap());
        match step["op"].as_str().unwrap() {
            "write" => fs::write(path, "one").unwrap(),
            "mkdir" => fs::create_dir_all(path).unwrap(),
            _ => fs::remove_file(path).unwrap(),
        }
    }
    let replay = crate::replay(&root, &since, &folder, Duration::from_secs(5)).expect("a replay");
    assert_replay(&replay, &root, &vectors, "native journal");
    let other = crate::Cursor { volume: "not a volume".into(), id: since.id };
    assert!(crate::replay(&root, &other, &folder, Duration::from_secs(1)).is_none());
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    #[cfg(target_os = "linux")]
    recorder.join().unwrap().unwrap();
    let _ = fs::remove_dir_all(&base);
}

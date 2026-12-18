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
fn a_full_journal_starts_a_new_one_so_old_cursors_are_dropped() {
    use crate::history::journal::{cursor, replay, Writer};
    let base = std::env::temp_dir().join(format!("folder-journal-limit-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (root, folder) = (base.join("r"), base.join("r").join(".cache"));
    fs::create_dir_all(&root).unwrap();
    let root = fs::canonicalize(&root).unwrap();
    let mut writer = Writer::start(&folder).unwrap().limited(64);
    writer.beat(true).unwrap();
    let since = cursor(&folder).unwrap();
    for step in 0..40 { writer.append(&[('m', false, &format!("file-{step}"))]).unwrap(); }
    assert!(fs::metadata(folder.join("history.journal")).unwrap().len() <= 64);
    assert_eq!(replay(&root, &folder, &since), None);
    let fresh = cursor(&folder).unwrap();
    assert_ne!(fresh.volume, since.volume);
    writer.append(&[('m', false, "last")]).unwrap();
    assert_eq!(replay(&root, &folder, &fresh).unwrap().changes.len(), 1);
    writer.retire();
    let _ = fs::remove_dir_all(&base);
}

#[test]
#[cfg(target_os = "linux")]
fn the_recorder_does_not_record_its_own_journal_writes() {
    let base = std::env::temp_dir().join(format!("folder-journal-self-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let root = fs::canonicalize(&base).unwrap();
    let folder = root.join(".cache");
    fs::create_dir_all(&folder).unwrap();
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let recorder = {
        let (root, folder, stop) = (root.clone(), folder.clone(), Arc::clone(&stop));
        let skip: Arc<dyn Fn(&Path) -> bool + Send + Sync> = Arc::new(|_| false);
        std::thread::spawn(move || crate::history::journal::record(&root, &folder, skip, Duration::from_secs(60), &stop))
    };
    std::thread::sleep(Duration::from_millis(1500));
    fs::write(root.join("seed"), "one").unwrap();
    std::thread::sleep(Duration::from_millis(3000));
    let size = fs::metadata(folder.join("history.journal")).map_or(0, |meta| meta.len());
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    recorder.join().unwrap().unwrap();
    let text = fs::read_to_string(folder.join("history.journal")).unwrap_or_default();
    assert!(size < 4096 && !text.contains("history.journal") && !text.contains("history.lease"), "{size} {text}");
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


#[cfg(target_os = "macos")]
#[test]
fn a_watch_dropped_while_events_are_delivered_never_reads_freed_memory() {
    let root = std::env::temp_dir().join(format!("folder-watch-drop-{}", std::process::id()));
    fs::create_dir_all(&root).expect("temp");
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let writer = { let (stop, path) = (Arc::clone(&stop), root.clone()); std::thread::spawn(move || { let mut index = 0u64; while !stop.load(Ordering::Relaxed) { let _ = fs::write(path.join(format!("f{}", index % 64)), index.to_string()); index += 1; } }) };
    for round in 0..200u64 {
        let seen = Arc::new(AtomicUsize::new(0));
        let slot: Arc<std::sync::Mutex<Option<Watch>>> = Arc::new(std::sync::Mutex::new(None));
        let (counted, holder, on_queue) = (Arc::clone(&seen), Arc::clone(&slot), round % 2 == 1);
        let accept: Accept = Arc::new(move |_| {
            counted.fetch_add(1, Ordering::Relaxed);
            if on_queue { let taken = holder.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take(); drop(taken); }
            true
        });
        *slot.lock().unwrap() = Some(Watch::start(vec![Subject { path: root.clone(), depth: 2 }], accept, || {}));
        if !on_queue { std::thread::sleep(Duration::from_millis(round % 7)); }
        if !on_queue {
            let watch = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
            drop(watch);
            let after = seen.load(Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis(2));
            assert_eq!(seen.load(Ordering::Relaxed), after, "a delivery ran after the watch was dropped");
        } else {
            let mut waited = 0;
            while slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_some() && waited < 400 { std::thread::sleep(Duration::from_millis(5)); waited += 1; }
            assert!(slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none(), "the callback on the queue never dropped the watch");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    stop.store(true, Ordering::Relaxed);
    writer.join().expect("writer");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(target_os = "macos")]
#[test]
fn a_watch_dropped_from_inside_its_own_callback_does_not_wait_for_itself() {
    let root = std::env::temp_dir().join(format!("folder-watch-self-{}", std::process::id()));
    fs::create_dir_all(&root).expect("temp");
    let slot: Arc<std::sync::Mutex<Option<Watch>>> = Arc::new(std::sync::Mutex::new(None));
    let (done, finished) = mpsc::channel();
    let holder = Arc::clone(&slot);
    let accept: Accept = Arc::new(move |_| { let taken = holder.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take(); let dropped = taken.is_some(); drop(taken); if dropped { let _ = done.send(()); } true });
    *slot.lock().unwrap() = Some(Watch::start(vec![Subject { path: root.clone(), depth: 1 }], accept, || {}));
    for index in 0..50 { let _ = fs::write(root.join(format!("g{index}")), "x"); std::thread::sleep(Duration::from_millis(20)); if finished.try_recv().is_ok() { let _ = fs::remove_dir_all(&root); return; } }
    let _ = fs::remove_dir_all(&root);
    panic!("the callback never dropped the watch, or the drop waited for itself");
}

#[cfg(target_os = "macos")]
fn hold_scope() -> std::sync::MutexGuard<'static, ()> {
    let guard = crate::probe::ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    crate::probe::STARTED.store(0, Ordering::SeqCst);
    crate::probe::HOLD_MS.store(400, Ordering::SeqCst);
    guard
}

#[cfg(target_os = "macos")]
#[test]
fn closing_the_watch_waits_for_a_delivery_that_is_still_running() {
    let _scope = hold_scope();
    let root = std::env::temp_dir().join(format!("folder-watch-hold-{}", std::process::id()));
    fs::create_dir_all(&root).expect("temp");
    let accept: Accept = Arc::new(|_| true);
    let watch = Watch::start(vec![Subject { path: root.clone(), depth: 1 }], accept, || {});
    let mut index = 0;
    while crate::probe::STARTED.load(Ordering::SeqCst) == 0 && index < 100 { let _ = fs::write(root.join(format!("a{index}.{}", crate::probe::MARK)), "x"); std::thread::sleep(Duration::from_millis(50)); index += 1; }
    assert!(crate::probe::STARTED.load(Ordering::SeqCst) > 0, "no delivery was held");
    drop(watch);
    let running = crate::probe::RUNNING.load(Ordering::SeqCst);
    crate::probe::HOLD_MS.store(0, Ordering::SeqCst);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(running, 0, "a delivery was still running after the watch was dropped");
}

#[cfg(target_os = "macos")]
#[test]
fn a_watch_dropped_inside_a_held_delivery_is_freed_after_the_delivery() {
    let _scope = hold_scope();
    let root = std::env::temp_dir().join(format!("folder-watch-hold-self-{}", std::process::id()));
    fs::create_dir_all(&root).expect("temp");
    let slot: Arc<std::sync::Mutex<Option<Watch>>> = Arc::new(std::sync::Mutex::new(None));
    let (done, finished) = mpsc::channel();
    let holder = Arc::clone(&slot);
    let accept: Accept = Arc::new(move |_| { let taken = holder.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take(); let dropped = taken.is_some(); drop(taken); if dropped { let _ = done.send(crate::probe::RUNNING.load(Ordering::SeqCst)); } true });
    *slot.lock().unwrap() = Some(Watch::start(vec![Subject { path: root.clone(), depth: 1 }], accept, || {}));
    let mut running = None;
    for index in 0..100 { let _ = fs::write(root.join(format!("b{index}.{}", crate::probe::MARK)), "x"); std::thread::sleep(Duration::from_millis(50)); if let Ok(count) = finished.try_recv() { running = Some(count); break; } }
    std::thread::sleep(Duration::from_millis(600));
    crate::probe::HOLD_MS.store(0, Ordering::SeqCst);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(running, Some(1), "the drop inside the delivery must return while the delivery is still running");
    assert_eq!(crate::probe::RUNNING.load(Ordering::SeqCst), 0, "the held delivery never finished");
}

#[cfg(target_os = "macos")]
#[test]
fn closing_a_replay_waits_for_a_delivery_that_is_still_running() {
    let _scope = hold_scope();
    let base = std::env::temp_dir().join(format!("folder-history-{}-{}", crate::probe::MARK, std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let root = fs::canonicalize(&base).unwrap();
    let folder = root.join(".cache");
    fs::create_dir_all(&folder).unwrap();
    let Some(since) = crate::cursor(&root, &folder) else { eprintln!("no readable journal on this machine"); return; };
    fs::write(root.join("one"), "x").unwrap();
    let replay = crate::replay(&root, &since, &folder, Duration::from_secs(5));
    let (running, started) = (crate::probe::RUNNING.load(Ordering::SeqCst), crate::probe::STARTED.load(Ordering::SeqCst));
    crate::probe::HOLD_MS.store(0, Ordering::SeqCst);
    let _ = fs::remove_dir_all(&base);
    assert!(replay.is_some() && started > 0, "the replay did not reach its held end");
    assert_eq!(running, 0, "a delivery was still running after the replay closed");
}

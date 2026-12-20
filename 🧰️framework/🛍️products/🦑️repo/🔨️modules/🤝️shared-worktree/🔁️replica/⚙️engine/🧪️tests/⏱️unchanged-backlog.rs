//! ⏱️ Plays the unchanged-backlog fixture against the Rust replica: a joiner that holds a tree follows a backlog in which every path was republished many times with the content it already holds; the unchanged content has no blob in the store, so a settle that reads the store never ends, and the files written must be the paths that changed only.
//! @see ./🧫️fixtures/⏱️unchanged-backlog.json
//! @see ./⏱️unchanged-backlog.py
use semio_framework_hash::sha256_hex;
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::{Kill, Settings};
use semio_framework_replica_engine_follow::Budget;
use semio_framework_replica_engine_refresh::follow::Follow;
use semio_framework_replica_journal::{append::append_events, blob::blob_path, event::{Event, Operation}};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, rc::Rc, time::{Duration, SystemTime, UNIX_EPOCH}};

fn temp(label: &str) -> PathBuf {
    let path = option_env!("CARGO_TARGET_TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from).join(format!("unchanged-{label}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir_all(&path).unwrap();
    path
}

fn settings(who: &str, store: &Path, kill: Option<Rc<Kill>>) -> Settings {
    Settings { worktree: temp(who), store: store.to_owned(), origin: who.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64), kill }
}

fn path_of(p: usize, directories: usize) -> String { format!("d{}/f{p}.txt", p % directories) }

fn initial(p: usize) -> String { format!("path {p} {}", "y".repeat(p % 40)) }

fn last(p: usize, every: usize) -> String { if p % every == 0 { format!("{} changed", initial(p)) } else { initial(p) } }

fn put(origin: &str, at: u64, path: String, text: &str) -> Event {
    Event { hlc: format!("{:013}-{:06}-{origin}", 1_797_000_000_000 + at / 1000, at % 1000), path, operation: Operation::Put { sha256: sha256_hex(text.as_bytes()), bytes: text.len() as u64, executable: false }, base: None, kind: None }
}

fn blob(store: &Path, text: &str) {
    let file = blob_path(store, &sha256_hex(text.as_bytes())).unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, text).unwrap();
}

fn turns(replica: &mut Replica, slice: Duration, limit: usize) -> usize {
    for turn in 1..=limit {
        let room = |_: u64| true;
        let followed = replica.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(slice), stop: &|| false, room: &room }).unwrap();
        if replica.queue.is_empty() && !followed.more { return turn; }
    }
    limit
}

fn play(keep_unchanged_blobs: bool) -> (Replica, Rc<Kill>, Value, Vec<(PathBuf, SystemTime)>, usize) {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/⏱️unchanged-backlog.json")).unwrap();
    let number = |key: &str| fixture[key].as_u64().unwrap() as usize;
    let (paths, directories, rounds, every, origin) = (number("paths"), number("directories"), number("rounds"), number("changedEvery"), fixture["origin"].as_str().unwrap().to_owned());
    let (store, slice) = (temp("store"), Duration::from_millis(fixture["sliceMilliseconds"].as_u64().unwrap()));
    let first: Vec<Event> = (0..paths).map(|p| { blob(&store, &initial(p)); put(&origin, p as u64, path_of(p, directories), &initial(p)) }).collect();
    append_events(&store, &origin, &first, &mut |_| {}, &|| false).unwrap();
    let kill = Rc::new(Kill::default());
    let mut joiner = Replica::open(settings("joiner", &store, Some(kill.clone()))).unwrap();
    assert!(turns(&mut joiner, slice, number("maxTurns")) < number("maxTurns"));
    let before: Vec<(PathBuf, SystemTime)> = (0..paths).filter(|p| p % every != 0).map(|p| { let file = joiner.settings.worktree.join(path_of(p, directories)); let at = fs::metadata(&file).unwrap().modified().unwrap(); (file, at) }).collect();
    let mut republish = Vec::with_capacity(paths * rounds);
    for round in 0..rounds {
        for p in 0..paths {
            let text = if round + 1 == rounds { last(p, every) } else { initial(p) };
            republish.push(put(&origin, 100_000 + (round * paths + p) as u64, path_of(p, directories), &text));
        }
    }
    for p in (0..paths).filter(|p| p % every == 0) { blob(&store, &last(p, every)); }
    if !keep_unchanged_blobs { for p in (0..paths).filter(|p| p % every != 0) { let _ = fs::remove_file(blob_path(&store, &sha256_hex(initial(p).as_bytes())).unwrap()); } }
    for chunk in republish.chunks(5000) { append_events(&store, &origin, chunk, &mut |_| {}, &|| false).unwrap(); }
    kill.reset();
    let mut queued = 0;
    for _ in 0..number("maxTurns") { let won = joiner.refresh().unwrap(); queued = queued.max(joiner.queue.len()); if won == 0 { break; } }
    assert!(turns(&mut joiner, slice, number("maxTurns")) < number("maxTurns"), "the backlog did not drain within maxTurns");
    (joiner, kill, fixture, before, queued)
}

fn digest(joiner: &Replica, fixture: &Value) -> String {
    let (paths, directories) = (fixture["paths"].as_u64().unwrap() as usize, fixture["directories"].as_u64().unwrap() as usize);
    let mut rows: Vec<(String, String)> = (0..paths).map(|p| (path_of(p, directories), fs::read_to_string(joiner.settings.worktree.join(path_of(p, directories))).unwrap_or_default())).collect();
    rows.sort();
    sha256_hex(rows.iter().map(|(path, text)| format!("{path}\t{}\n", sha256_hex(text.as_bytes()))).collect::<String>().as_bytes())
}

#[test]
fn a_backlog_of_unchanged_puts_settles_without_a_store_read_and_writes_only_the_changed_files() {
    let (joiner, kill, fixture, before, queued) = play(false);
    let expected = &fixture["expected"];
    assert_eq!(queued as u64, expected["queuedPaths"].as_u64().unwrap(), "one queue row per path however many events came");
    assert!(joiner.queue.is_empty(), "{} paths still queued", joiner.queue.len());
    assert!(!joiner.faults.has_kind("blob-missing"), "an unchanged put read the store");
    assert_eq!(kill.named().iter().filter(|name| *name == "install").count() as u64, expected["changedPaths"].as_u64().unwrap(), "files written");
    assert_eq!(digest(&joiner, &fixture), expected["treeDigest"].as_str().unwrap());
    for (file, at) in before { assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), at, "{} was rewritten", file.display()); }
}

#[test]
fn an_unchanged_put_is_not_rewritten_when_the_blob_is_in_the_store() {
    let (joiner, kill, fixture, before, _) = play(true);
    assert!(joiner.queue.is_empty());
    assert_eq!(kill.named().iter().filter(|name| *name == "install").count() as u64, fixture["expected"]["changedPaths"].as_u64().unwrap());
    assert_eq!(digest(&joiner, &fixture), fixture["expected"]["treeDigest"].as_str().unwrap());
    for (file, at) in before { assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), at); }
}

fn guard_case(name: &str) -> (Option<String>, usize, bool, bool, Option<bool>) {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/⏱️unchanged-backlog.json")).unwrap();
    let case = fixture["guards"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap().clone();
    let (head, other, origin) = (fixture["guardHead"].as_str().unwrap().to_owned(), case["bytes"].as_str().map(str::to_owned), fixture["origin"].as_str().unwrap().to_owned());
    let store = temp("store-guard");
    blob(&store, &head);
    append_events(&store, &origin, &[put(&origin, 1, "g/f.txt".into(), &head)], &mut |_| {}, &|| false).unwrap();
    let kill = Rc::new(Kill::default());
    let mut joiner = Replica::open(settings("guard", &store, Some(kill.clone()))).unwrap();
    assert!(turns(&mut joiner, Duration::from_millis(1000), 10) < 10);
    let file = joiner.settings.worktree.join("g/f.txt");
    let recorded = fs::metadata(&file).unwrap().modified().unwrap();
    if case["trusted"].as_bool().unwrap() { let known = joiner.files.get_mut("g/f.txt").unwrap(); known.seen_ms = Some(known.mtime_ms + 10_000.0); }
    match case["tamper"].as_str().unwrap() {
        "missing" => fs::remove_file(&file).unwrap(),
        _ => fs::write(&file, other.as_deref().unwrap()).unwrap(),
    }
    match case["mtime"].as_str().unwrap() { "recorded" => fs::File::options().write(true).open(&file).unwrap().set_modified(recorded).unwrap(), "new" => fs::File::options().write(true).open(&file).unwrap().set_modified(recorded + Duration::from_secs(5)).unwrap(), _ => {} }
    append_events(&store, &origin, &[put(&origin, 2, "g/f.txt".into(), &head)], &mut |_| {}, &|| false).unwrap();
    kill.reset();
    turns(&mut joiner, Duration::from_millis(1000), 10);
    let after = fs::read_to_string(&file).ok();
    let installs = kill.named().iter().filter(|name| *name == "install").count();
    let lost = joiner.settings.worktree.join(".cache").join("f").join("lost").exists();
    (after, installs, lost, joiner.queue.is_empty(), joiner.files.get("g/f.txt").map(|known| known.unverified))
}

#[test]
fn a_row_whose_file_is_missing_of_another_size_or_not_the_stamped_bytes_is_never_settled_as_unchanged() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/⏱️unchanged-backlog.json")).unwrap();
    for case in fixture["guards"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expected = &fixture["expected"]["guards"][name];
        let (after, installs, lost, drained, unverified) = guard_case(name);
        let local = if expected["fileAfter"] == "absent" { None } else { case["bytes"].as_str().map(str::to_owned) };
        assert_eq!(after, local, "{name}: file after the follow");
        assert_eq!((installs, lost, drained), (0, false, true), "{name}: no file written, nothing set aside, queue drained");
        assert_eq!(unverified, Some(!expected["settledUnchanged"].as_bool().unwrap()), "{name}: a settled row is verified, a kept local state is unverified and publishes");
    }
}

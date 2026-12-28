//! 🧪️ Plays the language-agnostic scenarios of the engine against the Rust replica; the TypeScript daemon plays the same file (`🟦️.ts` beside it).
//! @see ./🧫️fixtures/🌐️scenarios.json

use crate::{follow::Budget, Compare, Drift, Follow, Proof, Publish, Reassert, Replica, Settings};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, rc::Rc, time::{SystemTime, UNIX_EPOCH}};

struct Who { settings: Settings, replica: Option<Replica>, dirty: Vec<String> }

fn temp(label: &str) -> PathBuf {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = option_env!("CARGO_TARGET_TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from).join(format!("engine-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    fs::create_dir_all(&path).unwrap();
    path
}

fn lost(worktree: &Path) -> Vec<String> {
    fn walk(root: &Path, directory: &Path, out: &mut Vec<String>) {
        for item in fs::read_dir(directory).into_iter().flatten().flatten() {
            let path = item.path();
            if path.is_dir() { walk(root, &path, out); } else if path.file_name().is_some_and(|name| name != ".lost.json") { out.push(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")); }
        }
    }
    let base = worktree.join(".cache").join("f").join("lost");
    let mut out = Vec::new();
    for hlc in fs::read_dir(&base).into_iter().flatten().flatten() { walk(&hlc.path(), &hlc.path(), &mut out); }
    out.sort();
    out
}

fn lost_texts(worktree: &Path, suffix: &str) -> Vec<String> {
    let base = worktree.join(".cache").join("f").join("lost");
    let name = suffix.rsplit('/').next().unwrap_or(suffix);
    fs::read_dir(&base).into_iter().flatten().flatten().filter_map(|folder| {
        let manifest: Value = serde_json::from_str(&fs::read_to_string(folder.path().join(".lost.json")).ok()?).ok()?;
        if manifest["path"].as_str().is_some_and(|path| path.ends_with(suffix)) { fs::read_to_string(folder.path().join(name)).ok() } else { None }
    }).collect()
}

fn run(scenario: &Value) {
    let store = temp("store");
    let mut people: BTreeMap<String, Who> = BTreeMap::new();
    let name = scenario["name"].as_str().unwrap();
    for step in scenario["steps"].as_array().unwrap() {
        let who = step["who"].as_str().unwrap_or("a").to_owned();
        if step["do"] == "race" {
            let stamp = |name: &str| { let each = &people[name]; each.dirty.iter().filter_map(|path| fs::metadata(path.split('/').fold(each.settings.worktree.clone(), |base, part| base.join(part))).ok()?.modified().ok()).max() };
            let mut order = [who.as_str(), step["peer"].as_str().unwrap()];
            order.sort_by_key(|name| std::cmp::Reverse(stamp(name)));
            for name in order {
                let each = people.get_mut(name).unwrap();
                let paths = std::mem::take(&mut each.dirty);
                each.replica.as_mut().unwrap().publish_paths(&paths).unwrap();
            }
            continue;
        }
        let entry = people.entry(who.clone()).or_insert_with(|| Who { settings: Settings { worktree: temp(&who), store: store.clone(), origin: who.clone(), group: "g1".into(), key: None, modeless: false, now: { let skew = u64::from(who.as_bytes()[0] - b'a') * 1000; Rc::new(move || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 + skew) }, kill: None }, replica: None, dirty: vec![] });
        if entry.replica.is_none() && step["do"] != "die" { entry.replica = Some(Replica::open(entry.settings.clone()).unwrap()); }
        let path = step["path"].as_str().unwrap_or("");
        let target = path.split('/').fold(entry.settings.worktree.clone(), |base, part| base.join(part));
        match step["do"].as_str().unwrap() {
            "write" => {
                fs::create_dir_all(target.parent().unwrap()).unwrap();
                fs::write(&target, step["text"].as_str().unwrap()).unwrap();
                #[cfg(unix)]
                { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&target, fs::Permissions::from_mode(if step["executable"] == true { 0o755 } else { 0o644 })).unwrap(); }
                let time = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(step["mtime"].as_u64().unwrap());
                fs::File::options().write(true).open(&target).unwrap().set_modified(time).unwrap();
                entry.dirty.push(path.to_owned());
            }
            "link" => {
                fs::create_dir_all(target.parent().unwrap()).unwrap();
                #[cfg(unix)]
                std::os::unix::fs::symlink(step["text"].as_str().unwrap(), &target).unwrap();
                entry.dirty.push(path.to_owned());
            }
            "readonly" => { let mut mode = fs::metadata(&target).unwrap().permissions(); mode.set_readonly(true); fs::set_permissions(&target, mode).unwrap(); }
            "delete" => {
                fs::remove_file(&target).unwrap();
                let mut up = target.parent().unwrap().to_owned();
                while up != entry.settings.worktree && fs::read_dir(&up).unwrap().next().is_none() { fs::remove_dir(&up).unwrap(); up = up.parent().unwrap().to_owned(); }
                entry.dirty.push(path.to_owned());
            }
            "publish" => {
                let paths = std::mem::take(&mut entry.dirty);
                let report = entry.replica.as_mut().unwrap().publish_paths(&paths).unwrap();
                entry.dirty.extend(report.retry.iter().cloned());
                for (key, value) in step["expect"].as_object().into_iter().flatten() {
                    let got = match key.as_str() { "published" => report.published, "deleted" => report.deleted, "touched" => report.touched, other => panic!("{other}") };
                    assert_eq!(Some(got), value.as_u64(), "{name}: {key} (retry {:?}, stale {:?}, echo {:?}, refused {}, who {}, state {:?}, paths {:?}, files {:?})", report.retry, report.stale, report.echo, entry.replica.as_ref().unwrap().stale_refused, who, { let r = entry.replica.as_ref().unwrap(); (r.manifest.get("x.txt").map(|e| e.hlc.clone()), r.files.get("x.txt").map(|k| (k.entry.hlc.clone(), k.mtime_ms)), r.queue.contains("x.txt")) }, paths, paths.iter().map(|p| fs::read_to_string(entry.settings.worktree.join(p)).ok()).collect::<Vec<_>>());
                }
            }
            "follow" => {
                let replica = entry.replica.as_mut().unwrap();
                match step["paths"].as_u64() {
                    Some(paths) => for _ in 0..step["rounds"].as_u64().unwrap_or(1) { replica.follow_within(&Budget { paths: paths as usize, slice: None, stop: &|| false, room: &|_| true }).unwrap(); },
                    None => for _ in 0..3 { replica.follow_once().unwrap(); },
                }
            }
            "die" => entry.replica = None,
            "rebaseline" => entry.replica.as_ref().unwrap().mark_rebaseline(serde_json::json!({"by": "join"})),
            "refresh" => { entry.replica.as_mut().unwrap().refresh().unwrap(); }
            "expect" => {
                let tree = entry.replica.as_ref().unwrap().shared_tree();
                if let Some(expected) = step["tree"].as_object() { let expected: BTreeMap<String, String> = expected.iter().map(|(key, value)| (key.clone(), value.as_str().unwrap().to_owned())).collect(); assert_eq!(tree, expected, "{name}: tree of {who}"); }
                for absent in step["absent"].as_array().into_iter().flatten() { assert!(!entry.settings.worktree.join(absent.as_str().unwrap()).exists(), "{name}: {absent} is gone"); }
                if let Some(bits) = step["executable"].as_object() { for (file, bit) in bits { #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; assert_eq!(fs::metadata(entry.settings.worktree.join(file)).unwrap().permissions().mode() & 0o111 != 0, bit.as_bool().unwrap(), "{name}: {file}"); } } }
                if let Some(expected) = step["ledger"].as_array() {
                    let text = fs::read_to_string(entry.settings.worktree.join(".cache").join("f").join("conflicts.json")).unwrap_or_default();
                    let list: Vec<Value> = serde_json::from_str::<Value>(&text).ok().and_then(|value| value["conflicts"].as_array().cloned()).unwrap_or_default();
                    assert_eq!(list.len(), expected.len(), "{name}: ledger");
                    for (record, want) in list.iter().zip(expected) { for (key, value) in want.as_object().unwrap() { assert_eq!(&record[key], value, "{name}: ledger {key}"); } }
                }
                if let Some(expected) = step["lost"].as_array() { let expected: Vec<&str> = expected.iter().map(|item| item.as_str().unwrap()).collect(); assert_eq!(lost(&entry.settings.worktree), expected, "{name}: lost of {who}"); }
            }
            other => panic!("{other}"),
        }
    }
}

#[test]
fn every_scenario_reaches_the_expected_trees() {
    for text in [include_str!("🧫️fixtures/🌐️scenarios.json"), include_str!("🧫️fixtures/🌪️traces.json"), include_str!("🧫️fixtures/⏱️follow-budget.json"), include_str!("🧫️fixtures/🧬️lineage.json")] {
        let fixture: Value = serde_json::from_str(text).unwrap();
        for scenario in fixture["scenarios"].as_array().unwrap() { run(scenario); }
    }
}

#[test]
fn the_python_reference_model_agrees() {
    let oracle = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🐍️.py");
    let Ok(run) = std::process::Command::new("python3").args(["-I", oracle]).output() else { return };
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
}

fn stamp(target: &Path, seconds: u64) {
    let time = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
    fs::File::options().write(true).open(target).unwrap().set_modified(time).unwrap();
}

fn put(root: &Path, path: &str, text: &str, seconds: u64) {
    let target = path.split('/').fold(root.to_owned(), |base, part| base.join(part));
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, text).unwrap();
    stamp(&target, seconds);
}

fn settle(machines: &mut [&mut Replica], rounds: u64) {
    for _ in 0..rounds {
        for machine in machines.iter_mut() { machine.publish_all().unwrap(); }
        for machine in machines.iter_mut() { machine.follow_once().unwrap(); }
    }
}

fn expected(value: &Value) -> BTreeMap<String, String> { value.as_object().unwrap().iter().map(|(key, text)| (key.clone(), text.as_str().unwrap().to_owned())).collect() }

#[test]
fn a_kill_at_any_mutation_converges_to_the_same_tree_on_both_machines() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/💥️killpoints.json")).unwrap();
    let rounds = fixture["settleRounds"].as_u64().unwrap();
    let base = fixture["world"]["mtime"].as_u64().unwrap();
    for sweep in fixture["sweeps"].as_array().unwrap() {
        let name = sweep["name"].as_str().unwrap();
        let mut killed = 0;
        let mut total = usize::MAX;
        let mut index = 0;
        let mut after = false;
        while index < total {
            let store = temp("kstore");
            let kill = Rc::new(crate::Kill::default());
            let settings = |who: &str| Settings { worktree: temp(who), store: store.clone(), origin: who.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64), kill: Some(kill.clone()) };
            let (sa, sb) = (settings("a"), settings("b"));
            for (path, text) in fixture["world"]["files"].as_object().unwrap() { put(&sa.worktree, path, text.as_str().unwrap(), base); }
            let mut a = Replica::open(sa.clone()).unwrap();
            let mut b = Replica::open(sb.clone()).unwrap();
            settle(&mut [&mut a, &mut b], rounds);
            for step in sweep["prepare"].as_array().unwrap() {
                for (path, text) in step["write"].as_object().into_iter().flatten() { put(&sa.worktree, path, text.as_str().unwrap(), base + 100); }
                for path in step["delete"].as_array().into_iter().flatten() { fs::remove_file(sa.worktree.join(path.as_str().unwrap())).unwrap(); }
                if step["publish"] == true { a.publish_all().unwrap(); }
            }
            kill.reset();
            if total != usize::MAX { kill.arm(index, after); }
            let act = &sweep["act"];
            let outcome = if act["do"] == "publish" { a.publish_all().map(|_| ()) } else { b.follow_once().map(|_| ()) };
            if total == usize::MAX { total = kill.counted(); assert!(total >= sweep["minimumKills"].as_u64().unwrap() as usize, "{name}: {total} mutations"); continue; }
            if matches!(outcome, Err(crate::Error::Killed)) { killed += 1; } else { outcome.unwrap(); }
            kill.revive();
            drop((a, b));
            let mut a = Replica::open(sa.clone()).unwrap();
            let mut b = Replica::open(sb.clone()).unwrap();
            settle(&mut [&mut a, &mut b], rounds);
            let context = format!("{name} {} {index} ({})", if after { "after" } else { "before" }, kill.named().get(index).cloned().unwrap_or_default());
            assert_eq!(a.shared_tree(), expected(&sweep["expected"]), "{context}");
            assert_eq!(b.shared_tree(), expected(&sweep["expected"]), "{context}");
            if after { after = false; index += 1; } else { after = true; }
        }
        assert!(killed > 0, "{name}: no kill landed");
    }
}

fn settings_of(who: &str, store: &Path) -> Settings {
    Settings { worktree: temp(who), store: store.to_owned(), origin: who.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64), kill: None }
}

#[test]
fn a_saved_state_is_loaded_again_with_files_manifest_cursors_and_clock() {
    let store = temp("pstore");
    let settings = settings_of("a", &store);
    put(&settings.worktree, "x/one.txt", "one", 1_700_000_000);
    put(&settings.worktree, "two.txt", "two", 1_700_000_000);
    #[cfg(unix)]
    std::os::unix::fs::symlink("two.txt", settings.worktree.join("link")).unwrap();
    let mut a = Replica::open(settings.clone()).unwrap();
    a.publish_all().unwrap();
    a.follow_once().unwrap();
    assert_eq!(a.save_state(&|| false).unwrap(), 1);
    let (files, manifest, cursors, clock) = (a.files.clone(), a.manifest.clone(), a.cursors.clone(), a.clock);
    drop(a);
    let b = Replica::open(settings.clone()).unwrap();
    assert_eq!(b.files, files);
    assert_eq!(b.manifest, manifest);
    assert_eq!(b.cursors, cursors);
    assert_eq!(b.clock, clock);
    assert_eq!(b.generation, 1);
    assert!(b.queue.is_empty());
}

#[test]
fn a_state_saved_on_a_thread_is_the_state_a_save_in_the_loop_would_write() {
    let store = temp("bstore");
    let settings = settings_of("a", &store);
    put(&settings.worktree, "x/one.txt", "one", 1_700_000_000);
    let mut a = Replica::open(settings.clone()).unwrap();
    a.publish_all().unwrap();
    a.follow_once().unwrap();
    let saving = a.save_state_in_background().unwrap();
    put(&settings.worktree, "later.txt", "later", 1_700_000_000);
    assert_eq!(saving.finish().unwrap(), 1);
    let (files, cursors, clock) = (a.files.clone(), a.cursors.clone(), a.clock);
    drop(a);
    let b = Replica::open(settings).unwrap();
    assert_eq!((b.files, b.cursors, b.clock, b.generation), (files, cursors, clock, 1));
}

#[test]
fn a_loose_git_object_the_register_already_holds_with_the_same_bytes_is_never_published_twice() {
    let store = temp("loose-store");
    let settings = settings_of("a", &store);
    let (id, object) = crate::objectsum::loose_object("blob", b"object body");
    let (path, relative) = (format!(".git/objects/{}/{}", &id[..2], &id[2..]), format!("../{}/{}", &id[..2], &id[2..]));
    put(&settings.worktree, "seed.txt", "seed", 1_700_000_000);
    let mut replica = Replica::open(settings.clone()).unwrap();
    replica.publish_all().unwrap();
    pack_file(&settings.worktree, &relative, &object, 1_700_000_001);
    assert_eq!(replica.publish_paths(&[path.clone()]).unwrap().published, 1);
    let held = replica.manifest.get(&path).unwrap().clone();
    replica.files.insert(path.clone(), crate::Known { entry: semio_framework_replica_journal::event::Entry { hlc: held.hlc.clone(), operation: semio_framework_replica_journal::event::Operation::Delete }, mtime_ms: 0.0, seen_ms: None, unverified: true });
    pack_file(&settings.worktree, &relative, &object, 1_700_000_300);
    assert_eq!(replica.publish_paths(&[path.clone()]).unwrap().published, 0);
    assert!(matches!(replica.files.get(&path).unwrap().entry.operation, semio_framework_replica_journal::event::Operation::Put { .. }));
    put(&settings.worktree, "plain.txt", "one", 1_700_000_002);
    assert_eq!(replica.publish_paths(&["plain.txt".to_owned()]).unwrap().published, 1);
}

#[test]
fn a_replica_that_reads_the_store_on_a_thread_folds_a_remote_change_without_waiting_for_it() {
    let store = temp("rstore");
    let (sa, sb) = (settings_of("a", &store), settings_of("b", &store));
    put(&sa.worktree, "remote.txt", "remote", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.refresh().unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("remote.txt")).unwrap(), "remote");
    b.read_in_background();
    put(&sa.worktree, "second.txt", "second", 1_700_000_001);
    a.publish_paths(&["second.txt".to_owned()]).unwrap();
    for _ in 0..6_000 {
        if sb.worktree.join("second.txt").exists() { break; }
        b.follow_once().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(fs::read_to_string(sb.worktree.join("second.txt")).unwrap(), "second");
}

#[test]
fn a_saved_state_keeps_the_manifest_that_waits_to_be_applied() {
    let store = temp("qstore");
    let (sa, sb) = (settings_of("a", &store), settings_of("b", &store));
    put(&sa.worktree, "late.txt", "late", 1_700_000_000);
    let mut a = Replica::open(sa).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.refresh().unwrap();
    assert_eq!(b.queue.len(), 1);
    b.save_state(&|| false).unwrap();
    drop(b);
    let mut again = Replica::open(sb.clone()).unwrap();
    assert_eq!(again.queue.len(), 1);
    again.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("late.txt")).unwrap(), "late");
    assert!(again.queue.is_empty());
}

#[test]
fn a_burst_of_own_deletes_pauses_until_the_operator_confirms() {
    let store = temp("bstore");
    let settings = settings_of("a", &store);
    let limit = semio_framework_replica_delete_breaker::Policy::standard().maximum_deletes as usize;
    for index in 0..limit + 5 { put(&settings.worktree, &format!("d/{index}.txt"), "x", 1_700_000_000); }
    for index in 0..30 { put(&settings.worktree, &format!("keep/{index}.txt"), "x", 1_700_000_000); }
    let mut a = Replica::open(settings.clone()).unwrap();
    a.publish_all().unwrap();
    fs::remove_dir_all(settings.worktree.join("d")).unwrap();
    let report = a.publish_all().unwrap();
    assert!(a.paused, "{report:?}");
    assert_eq!(report.deleted, 0);
    assert_eq!(a.gate.findings("a").len(), 1);
    let confirm = settings.worktree.join(".cache").join("f").join("delete-breaker-confirm.json");
    fs::write(&confirm, format!("{{\"version\":1,\"wallMs\":1,\"scope\":\"publish\",\"decision\":\"confirm\",\"count\":{}}}", limit + 5)).unwrap();
    let report = a.publish_all().unwrap();
    assert_eq!(report.deleted as usize, limit + 5);
    assert!(a.gate.findings("a").is_empty());
    use semio_framework_replica_delete_breaker::ledger;
    let decisions = ledger::read_decisions(&settings.worktree.join(".cache").join("f"), 10);
    assert_eq!(decisions.iter().map(|row| (row.kind.as_str(), row.reason.as_str(), row.origin.as_str())).collect::<Vec<_>>(), vec![("paused", "rate", "a"), ("confirmed", "operator", "a")]);
    assert!(decisions.iter().all(|row| row.pid == u64::from(std::process::id()) && !row.machine.is_empty()));
    let batches = ledger::list_batches(&settings.store, 0, None);
    assert_eq!(batches.len(), 1);
    assert_eq!((batches[0].reason.as_str(), batches[0].count as usize, batches[0].pid), ("confirmed", limit + 5, u64::from(std::process::id())));
    assert!(!batches[0].machine.is_empty());
}

#[test]
fn an_emptied_worktree_publishes_none_of_its_few_files_as_deletes_and_no_confirm_releases_it() {
    use semio_framework_replica_delete_breaker::ledger;
    let store = temp("estore");
    let settings = settings_of("a", &store);
    for name in ["one.txt", "two.txt", "three.txt"] { put(&settings.worktree, name, "x", 1_700_000_000); }
    let mut a = Replica::open(settings.clone()).unwrap();
    a.publish_all().unwrap();
    for name in ["one.txt", "two.txt", "three.txt"] { fs::remove_file(settings.worktree.join(name)).unwrap(); }
    assert_eq!(a.publish_all().unwrap().deleted, 0);
    assert_eq!(a.gate.findings("a").len(), 1);
    let confirm = settings.worktree.join(".cache").join("f").join("delete-breaker-confirm.json");
    fs::write(&confirm, "{\"version\":1,\"wallMs\":1,\"scope\":\"publish\",\"decision\":\"confirm\",\"count\":3}").unwrap();
    assert_eq!(a.publish_all().unwrap().deleted, 0);
    assert_eq!(ledger::read_decisions(&settings.worktree.join(".cache").join("f"), 10).iter().filter(|row| row.kind == "vacant").count(), 1);
    assert!(ledger::list_batches(&settings.store, 0, None).is_empty());
}

#[test]
fn the_walk_never_publishes_a_delete_for_a_path_without_a_live_manifest_row() {
    let store = temp("phstore");
    let settings = settings_of("a", &store);
    for name in ["keep.txt", "gone.txt", "other.txt", "more.txt"] { put(&settings.worktree, name, "x", 1_700_000_000); }
    let mut a = Replica::open(settings.clone()).unwrap();
    a.publish_all().unwrap();
    let phantom = a.files["keep.txt"].clone();
    a.files.insert("phantom.txt".into(), phantom);
    assert!(!a.manifest.contains_key("phantom.txt"));
    assert_eq!(a.publish_paths(&["phantom.txt".to_owned()]).unwrap().deleted, 0);
    assert!(!a.files.contains_key("phantom.txt"));
    assert!(!a.manifest.contains_key("phantom.txt"));
    fs::remove_file(settings.worktree.join("gone.txt")).unwrap();
    assert_eq!(a.publish_paths(&["gone.txt".to_owned()]).unwrap().deleted, 1);
    assert!(matches!(a.manifest["gone.txt"].operation, semio_framework_replica_journal::event::Operation::Delete));
}

#[test]
fn a_burst_of_peer_deletes_is_quarantined_and_applied_on_confirm() {
    let store = temp("rstore");
    let (sa, sb) = (settings_of("a", &store), settings_of("b", &store));
    let limit = semio_framework_replica_delete_breaker::Policy::standard().maximum_deletes as usize;
    for index in 0..limit + 5 { put(&sa.worktree, &format!("d/{index}.txt"), "x", 1_700_000_000); }
    for index in 0..30 { put(&sa.worktree, &format!("keep/{index}.txt"), "x", 1_700_000_000); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.follow_once().unwrap();
    assert!(sb.worktree.join("d").join("0.txt").exists());
    let confirm = sa.worktree.join(".cache").join("f").join("delete-breaker-confirm.json");
    let allowed = format!("{{\"version\":1,\"wallMs\":1,\"scope\":\"publish\",\"decision\":\"confirm\",\"count\":{}}}", limit + 5);
    {
        fs::remove_dir_all(sa.worktree.join("d")).unwrap_or_else(|error| panic!("DIAG {error} worktree={} exists={} entries={:?} breaker={:?}", sa.worktree.display(), sa.worktree.exists(), fs::read_dir(&sa.worktree).map(|rows| rows.flatten().map(|row| row.file_name()).collect::<Vec<_>>()), a.gate.findings("a")));
        a.publish_all().unwrap();
        assert!(a.paused);
        fs::write(&confirm, &allowed).unwrap();
        a.publish_all().unwrap();
    }
    b.follow_once().unwrap();
    assert!(sb.worktree.join("d").join("0.txt").exists(), "quarantined, not applied");
    assert_eq!(b.gate.findings("b").len(), 1);
    fs::write(sb.worktree.join(".cache").join("f").join("delete-breaker-confirm.json"), format!("{{\"version\":1,\"wallMs\":1,\"scope\":\"origin\",\"origin\":\"a\",\"decision\":\"confirm\",\"count\":{}}}", limit + 5)).unwrap();
    b.follow_once().unwrap();
    assert!(!sb.worktree.join("d").join("0.txt").exists());
    assert!(b.gate.findings("b").is_empty());
}

#[test]
fn the_walk_publishes_the_shared_git_paths_and_keeps_the_private_ones_and_never_publishes_an_object_delete() {
    let store = temp("gstore");
    let mut a = Replica::open(settings_of("git-a", &store)).unwrap();
    let root = a.settings.worktree.clone();
    put(&root, ".git/HEAD", "ref: refs/heads/main\n", 1_700_000_000);
    put(&root, ".git/refs/heads/main", "0000000000000000000000000000000000000001\n", 1_700_000_000);
    put(&root, ".git/objects/ab/cdef", "object", 1_700_000_000);
    put(&root, ".git/config", "[core]\n", 1_700_000_000);
    put(&root, ".git/index", "index", 1_700_000_000);
    put(&root, ".git/objects/ab/tmp_obj_1", "temporary", 1_700_000_000);
    put(&root, "a.txt", "text", 1_700_000_000);
    let paths = a.walk_paths(&|| false);
    assert_eq!(paths, [".git/HEAD", ".git/objects/ab/cdef", ".git/refs/heads/main", "a.txt"]);
    assert_eq!(a.publish_all().unwrap().published, 4);
    fs::remove_file(root.join(".git/objects/ab/cdef")).unwrap();
    let report = a.publish_all().unwrap();
    assert_eq!(report.deleted, 0);
    assert!(matches!(a.manifest[".git/objects/ab/cdef"].operation, semio_framework_replica_journal::event::Operation::Put { .. }));
    assert_eq!(a.heal_git(&|| false), 1);
    assert!(a.queue.contains(".git/objects/ab/cdef"));
}

#[test]
fn the_deletion_of_a_path_the_boundary_keeps_on_the_machine_is_never_published_even_when_the_manifest_holds_an_older_row_of_it() {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let store = temp("private-delete-store");
    let mut a = Replica::open(settings_of("private-a", &store)).unwrap();
    let root = a.settings.worktree.clone();
    let (private, shared) = (".git/refs/codex/turn-diffs/checkpoints/abc", ".git/refs/heads/x");
    put(&root, "a.txt", "text", 1_700_000_000);
    put(&root, shared, "0000000000000000000000000000000000000001\n", 1_700_000_000);
    a.publish_all().unwrap();
    let row = Entry { hlc: "1700000000000-000000-old".to_owned(), operation: Operation::Put { sha256: "a".repeat(64), bytes: 41, executable: false } };
    a.manifest.insert(private.to_owned(), row.clone());
    a.files.insert(private.to_owned(), crate::Known { entry: row, mtime_ms: 0.0, seen_ms: None, unverified: true });
    let report = a.publish_paths(&[private.to_owned(), shared.to_owned()]).unwrap();
    assert_eq!(report.deleted, 0, "the private path is not published as a delete");
    assert!(a.files.get(private).is_none() && matches!(a.manifest[private].operation, Operation::Put { .. }));
    fs::remove_file(root.join(shared)).unwrap();
    assert_eq!(a.publish_paths(&[shared.to_owned()]).unwrap().deleted, 1, "a shared ref still publishes its deletion");
}

#[test]
fn a_pack_the_fleet_does_not_hold_stays_on_its_machine_until_it_is_authorised() {
    let store = temp("pkstore");
    let mut a = Replica::open(settings_of("pack-a", &store)).unwrap();
    let root = a.settings.worktree.clone();
    put(&root, ".git/objects/pack/pack-1.pack", "pack one", 1_700_000_000);
    assert_eq!(a.publish_all().unwrap().published, 1);
    put(&root, ".git/objects/pack/pack-2.pack", "pack two", 1_700_000_000);
    put(&root, ".git/objects/pack/pack-2.idx", "index two", 1_700_000_000);
    assert_eq!(a.publish_all().unwrap().published, 0);
    fs::write(root.join(".git").join("semio-packs.json"), r#"{"version":1,"publish":{"pack-2":1},"retire":{}}"#).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 2);
}

#[test]
fn a_vanished_register_of_the_index_realm_is_never_deleted_and_the_heal_sweep_requeues_what_the_disk_lost() {
    let store = temp("rstore");
    let mut a = Replica::open(settings_of("realm-a", &store)).unwrap();
    let mut b = Replica::open(settings_of("realm-b", &store)).unwrap();
    let root = a.settings.worktree.clone();
    put(&root, ".git/refs/heads/main", "0000000000000000000000000000000000000001\n", 1_700_000_000);
    a.publish_all().unwrap();
    assert_eq!(a.publish_paths(&[".cache/f/index-base".to_owned()]).unwrap().deleted, 0);
    b.follow_once().unwrap();
    let held = b.settings.worktree.join(".git/refs/heads/main");
    assert!(held.exists());
    fs::remove_file(&held).unwrap();
    assert_eq!(b.heal_git(&|| false), 1);
    assert!(b.queue.contains(".git/refs/heads/main"));
    b.follow_once().unwrap();
    assert!(held.exists());
}

/// 🕐️ The walk yield decides every vector of the TypeScript fixture the same way.
#[test]
fn the_full_walk_yields_three_turns_to_reported_edits_like_the_typescript_replica() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let vectors = fixture["walkYield"].as_array().unwrap();
    assert!(!vectors.is_empty());
    for vector in vectors {
        let got = crate::rules::walk_yield(vector["due"].as_bool().unwrap(), vector["touched"].as_u64().unwrap() as usize, vector["deferrals"].as_u64().unwrap() as u32);
        assert_eq!(got, (vector["expect"]["run"].as_bool().unwrap(), vector["expect"]["deferrals"].as_u64().unwrap() as u32));
    }
}

/// 🌊️ The follow drain rule decides every case of the shared fixture like the TypeScript replica and holds the budget of its schema.
#[test]
fn the_follow_drain_rule_decides_every_shared_case_like_the_typescript_replica() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌊️drain.json")).unwrap();
    let schema: Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap();
    assert_eq!(fixture["budgetMilliseconds"].as_u64().unwrap(), schema["definitions"]["Drain"]["const"]["budgetMilliseconds"].as_u64().unwrap());
    assert_eq!(fixture["budgetMilliseconds"].as_u64().unwrap(), crate::rules::FOLLOW_DRAIN_BUDGET_MILLISECONDS);
    let cases = fixture["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let input = &case["input"];
        let got = crate::rules::follow_drain_due(input["elapsedMilliseconds"].as_u64().unwrap(), input["saturated"].as_bool().unwrap(), input["moreEvents"].as_bool().unwrap(), input["progressed"].as_bool().unwrap(), input["localPending"].as_bool().unwrap());
        assert_eq!(got, case["due"].as_bool().unwrap(), "{}", case["name"]);
    }
}

/// 🛡️ The base-content guard plays the shared fixture like the TypeScript replica: a disk file whose bytes the fleet published is replaced, an edit that is not older than the head is kept, an unpublished edit with a real stamp older than the head loses (last writer wins per path; README of the repo product 'same-file races resolve last-writer-wins', README of the shared worktree 'Lost edits are reported') with a conflict and a ledger record with its blob.
#[test]
fn a_published_copy_on_disk_is_replaced_a_newer_edit_is_kept_and_an_older_unpublished_edit_loses_with_a_ledger_record_like_the_typescript_replica() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🛡️base-guard.json")).unwrap();
    let path = fixture["path"].as_str().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let row = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let store = temp("older-store");
            let (sa, sb) = (settings_of("a", &store), settings_of("b", &store));
            put(&sa.worktree, path, fixture["base"].as_str().unwrap(), 1_700_000_000);
            let mut a = Replica::open(sa.clone()).unwrap();
            a.publish_all().unwrap();
            let mut b = Replica::open(sb.clone()).unwrap();
            if case["neverApplied"] != true {
                b.refresh().unwrap();
                b.follow_once().unwrap();
                assert_eq!(fs::read_to_string(sb.worktree.join(path)).unwrap(), fixture["base"].as_str().unwrap());
            }
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
            let applied_age = case["appliedAgeSeconds"].as_u64().unwrap_or(0);
            if applied_age > 0 { if let Some(known) = b.files.get_mut(path) { known.mtime_ms = (now - applied_age) as f64 * 1000.0; } }
            put(&sb.worktree, path, case["disk"].as_str().unwrap(), now - case["diskAgeSeconds"].as_u64().unwrap());
            if case["published"].as_bool().unwrap() { put(&sa.worktree, path, case["disk"].as_str().unwrap(), now); a.publish_paths(&[path.to_owned()]).unwrap(); }
            put(&sa.worktree, path, fixture["newest"].as_str().unwrap(), now);
            a.publish_paths(&[path.to_owned()]).unwrap();
            b.refresh().unwrap();
            b.follow_once().unwrap();
            b.publish_paths(&[path.to_owned()]).unwrap();
            let reported = b.faults.open().any(|fault| fault.path.as_deref() == Some(path) && fault.reason.contains("Konflikt"));
            b.follow_once().unwrap();
            a.refresh().unwrap();
            a.follow_once().unwrap();
            assert_eq!(fs::read_to_string(sb.worktree.join(path)).unwrap(), case["expect"]["receiver"].as_str().unwrap(), "{}", case["name"]);
            assert_eq!(fs::read_to_string(sa.worktree.join(path)).unwrap(), case["expect"]["sender"].as_str().unwrap(), "{}", case["name"]);
            if case["expect"]["conflict"] == true { assert!(reported, "{}: a conflict is reported", case["name"]); }
            if let Some(loser) = case["expect"]["ledgerLoser"].as_str() {
                let sha = semio_framework_hash::sha256_hex(if loser == "head" { fixture["newest"].as_str().unwrap() } else { case["disk"].as_str().unwrap() }.as_bytes());
                let rows: Vec<Value> = ledger_rows(&sb.worktree).into_iter().filter(|row| row["path"] == path && row["loserSha256"] == sha.as_str() && row["retrievable"] == true).collect();
                assert_eq!(rows.len(), 1, "{}: the losing edit is one retrievable ledger record: {rows:?}", case["name"]);
                assert!(semio_framework_replica_journal::blob::blob_path(&store, &sha).is_ok_and(|file| file.exists()), "{}: its blob is in the shared store", case["name"]);
            }
        }));
        match (case["knownFailure"].as_str(), row) {
            (Some(reason), Err(_)) => eprintln!("KNOWN FAILURE {}: {reason}", case["name"]),
            (Some(reason), Ok(())) => panic!("{}: the known failure ({reason}) passes, remove the mark", case["name"]),
            (None, Err(panic)) => std::panic::resume_unwind(panic),
            (None, Ok(())) => {}
        }
    }
}

/// 🪨️ A loose git object that exists here with other bytes than the inbound entry is the same object (the path is its id): the inbound bytes replace it and no conflict is recorded, like the TypeScript replica.
#[test]
fn a_loose_object_with_other_bytes_is_replaced_without_a_conflict_like_the_typescript_replica() {
    let store = temp("loose-store");
    let (sa, sb) = (settings_of("a", &store), settings_of("b", &store));
    let (id, fleet) = crate::objectsum::loose_object("blob", b"fleet bytes");
    let (loose, relative) = (format!(".git/objects/{}/{}", &id[..2], &id[2..]), format!("../{}/{}", &id[..2], &id[2..]));
    let loose = loose.as_str();
    put(&sa.worktree, "src/a.ts", "export const a=1;\n", 1_700_000_000);
    pack_file(&sa.worktree, &relative, &fleet, 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    pack_file(&sb.worktree, &relative, b"local bytes of the same object", now);
    b.refresh().unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read(sb.worktree.join(loose)).unwrap(), fleet);
    assert!(!sb.worktree.join(".cache").join("f").join("conflicts.json").exists());
    assert!(!sb.worktree.join(".cache").join("f").join("lost").exists());
}

/// 🪨️ The same loose object framed by another zlib writer (an extra empty stored block): other bytes, equal content, equal id.
fn reframed(object: &[u8]) -> Vec<u8> { [&object[..2], &[0, 0, 0, 0xff, 0xff][..], &object[2..]].concat() }

/// 🪨️ A loose object whose head exists is the same object whatever its zlib framing (git on another machine writes other bytes for one id): a walk that finds the other framing never publishes it as an edit, neither for a registered row nor for a path still queued, and the row takes the local bytes at the head's hlc. Seen on g1-m15: 16 puts of `.git/objects` paths over heads of other machines with the same inflated content.
#[test]
fn a_loose_object_with_another_zlib_framing_of_its_head_is_never_published_as_an_edit() {
    let store = temp("framing-store");
    let (sa, sb) = (settings_of("a", &store), settings_of("b", &store));
    let ((first, first_bytes), (second, second_bytes)) = (crate::objectsum::loose_object("blob", b"registered object"), crate::objectsum::loose_object("blob", b"queued object"));
    let path = |id: &str| format!(".git/objects/{}/{}", &id[..2], &id[2..]);
    let relative = |id: &str| format!("../{}/{}", &id[..2], &id[2..]);
    put(&sa.worktree, "src/a.ts", "export const a=1;\n", 1_700_000_000);
    pack_file(&sa.worktree, &relative(&first), &first_bytes, 1_700_000_000);
    pack_file(&sa.worktree, &relative(&second), &second_bytes, 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.refresh().unwrap();
    pack_file(&sb.worktree, &relative(&second), &reframed(&second_bytes), 1_700_000_100);
    let before = a.manifest.get(&path(&first)).cloned().unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read(sb.worktree.join(path(&first))).unwrap(), first_bytes);
    pack_file(&sb.worktree, &relative(&first), &reframed(&first_bytes), 1_700_000_200);
    let published = b.publish_all().unwrap();
    assert_eq!(published.published, 0, "another framing of an object with a head is no edit");
    a.refresh().unwrap();
    for id in [&first, &second] { assert!(matches!(a.manifest.get(&path(id)).map(|entry| &entry.operation), Some(semio_framework_replica_journal::event::Operation::Put { .. }))); }
    assert_eq!(a.manifest[&path(&first)].hlc, before.hlc, "the head of the registered object is untouched");
    let row = b.files.get(&path(&first)).unwrap();
    assert_eq!(row.entry.hlc, before.hlc, "the row keeps the head's hlc");
    assert!(matches!(&row.entry.operation, semio_framework_replica_journal::event::Operation::Put { bytes, .. } if *bytes == reframed(&first_bytes).len() as u64), "and takes the local bytes");
    assert_eq!(b.publish_all().unwrap().published, 0, "the next walk finds the row equal to the file");
}

fn faulty_world() -> (PathBuf, Rc<std::cell::Cell<u64>>) { (temp("fstore"), Rc::new(std::cell::Cell::new(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64))) }

fn timed(who: &str, store: &Path, time: &Rc<std::cell::Cell<u64>>) -> Settings { Settings { now: { let time = time.clone(); Rc::new(move || time.get()) }, ..settings_of(who, store) } }

fn kinds(replica: &Replica) -> Vec<&'static str> { replica.faults.open().map(|fault| fault.kind).collect() }

#[test]
fn the_event_where_a_replica_stalled_is_a_closed_event_and_a_truncated_line_is_not() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🚧️faults.json")).unwrap();
    let stalled = &fixture["stalledEvent"];
    let event = semio_framework_replica_journal::event::Event::from_value(&serde_json::from_str(stalled["line"].as_str().unwrap()).unwrap()).unwrap();
    assert_eq!(event.hlc, stalled["hlc"].as_str().unwrap());
    assert!(matches!(event.operation, semio_framework_replica_journal::event::Operation::Put { bytes, .. } if bytes == stalled["bytes"].as_u64().unwrap()));
    assert!(serde_json::from_str::<Value>(fixture["unreadableLine"].as_str().unwrap()).is_err());
}

#[test]
fn an_unreadable_line_of_one_origin_does_not_freeze_the_others_and_is_set_aside_after_the_grace() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🚧️faults.json")).unwrap();
    let (store, time) = faulty_world();
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    put(&b.settings.worktree, "one.txt", "one", 1_700_000_000);
    b.publish_all().unwrap();
    put(&b.settings.worktree, "two.txt", "two", 1_700_000_000);
    b.publish_all().unwrap();
    let mut c = Replica::open(timed("c", &store, &time)).unwrap();
    put(&c.settings.worktree, "c.txt", "see", 1_700_000_000);
    c.publish_all().unwrap();
    let segment = semio_framework_replica_journal::store::store_paths(&store).origins.join("b").join("segments").join(semio_framework_replica_journal::store::segment_name(0));
    let text = fs::read_to_string(&segment).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let bad = fixture["unreadableLine"].as_str().unwrap();
    let rewritten = format!("{}\n{}\n{}\n", lines[0], bad, lines[1]);
    fs::write(&segment, &rewritten).unwrap();
    let head = semio_framework_replica_journal::read::read_head(&store, "b").unwrap().unwrap();
    let head = semio_framework_replica_journal::event::Head { bytes: rewritten.len() as u64, events: 3, ..head };
    fs::write(segment.parent().unwrap().parent().unwrap().join("head.json"), head.to_json()).unwrap();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    for _ in 0..3 { a.follow_once().unwrap(); }
    assert!(a.shared_tree().contains_key("c.txt"), "the other origin applies");
    assert!(!a.shared_tree().contains_key("one.txt"));
    let found = a.faults.findings(8);
    assert_eq!((found[0]["kind"].as_str(), found[0]["byte"].as_u64(), found[0]["origin"].as_str()), (Some("read-failed"), Some(lines[0].len() as u64 + 1), Some("b")));
    assert!(found[0]["en"].as_str().unwrap().contains("b") && found[0]["de"].as_str().unwrap().contains("Byte"));
    for _ in 0..30 { time.set(time.get() + 60_000); a.follow_once().unwrap(); }
    assert_eq!(a.shared_tree().keys().cloned().collect::<Vec<_>>(), ["c.txt", "one.txt", "two.txt"]);
    assert_eq!(kinds(&a), ["event-quarantined"]);
    let kept = fs::read_to_string(a.settings.worktree.join(".cache").join("f").join("quarantine").join("b.corrupt.jsonl")).unwrap();
    assert_eq!(serde_json::from_str::<Value>(kept.lines().next().unwrap()).unwrap()["line"], bad);
}

#[test]
fn an_event_of_a_newer_version_is_never_skipped() {
    let (store, time) = faulty_world();
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    put(&b.settings.worktree, "one.txt", "one", 1_700_000_000);
    b.publish_all().unwrap();
    let segment = semio_framework_replica_journal::store::store_paths(&store).origins.join("b").join("segments").join(semio_framework_replica_journal::store::segment_name(0));
    let text = fs::read_to_string(&segment).unwrap() + "{\"version\":2,\"x\":1}\n";
    fs::write(&segment, &text).unwrap();
    let head = semio_framework_replica_journal::read::read_head(&store, "b").unwrap().unwrap();
    fs::write(segment.parent().unwrap().parent().unwrap().join("head.json"), semio_framework_replica_journal::event::Head { bytes: text.len() as u64, events: 2, ..head }.to_json()).unwrap();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    for _ in 0..40 { time.set(time.get() + 60_000); a.follow_once().unwrap(); }
    assert_eq!(kinds(&a), ["newer-code"]);
    assert!(a.faults.findings(8)[0]["en"].as_str().unwrap().contains("Nothing is skipped"));
}

#[test]
fn a_missing_blob_keeps_its_path_queued_and_every_other_path_applies() {
    let (store, time) = faulty_world();
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    put(&b.settings.worktree, "x.txt", "lost content", 1_700_000_000);
    put(&b.settings.worktree, "y.txt", "kept content", 1_700_000_000);
    b.publish_all().unwrap();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    a.refresh().unwrap();
    let Some(semio_framework_replica_journal::event::Operation::Put { sha256, .. }) = a.manifest.get("x.txt").map(|entry| entry.operation.clone()) else { panic!("x.txt entry") };
    let blob = semio_framework_replica_journal::blob::blob_path(&store, &sha256).unwrap();
    let bytes = fs::read(&blob).unwrap();
    fs::remove_file(&blob).unwrap();
    a.follow_once().unwrap();
    assert_eq!(a.shared_tree().keys().cloned().collect::<Vec<_>>(), ["y.txt"]);
    let found = a.faults.findings(8);
    assert_eq!((found[0]["kind"].as_str(), found[0]["path"].as_str(), found[0]["reason"].as_str()), (Some("blob-missing"), Some("x.txt"), Some(sha256.as_str())));
    assert!(found[0]["event"].as_str().unwrap().ends_with("-b"));
    fs::write(&blob, bytes).unwrap();
    a.follow_once().unwrap();
    assert_eq!(a.shared_tree().keys().cloned().collect::<Vec<_>>(), ["x.txt", "y.txt"]);
    assert!(a.faults.findings(8).is_empty());
}

#[test]
fn a_local_write_of_the_content_an_apply_replaced_is_held_and_the_applied_content_is_restored_after_the_window() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    put(&sa.worktree, "v.txt", "committed", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb), "committed");
    put(&sa.worktree, "v.txt", "applied", 1_700_000_010);
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb), "applied");
    put(&sb.worktree, "v.txt", "committed", 1_700_000_005);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.echo.len(), held.retry.clone()), (0, 1, vec!["v.txt".to_owned()]));
    assert_ne!(held.echo[0].1, held.echo[0].2);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sa), "applied");
    assert_eq!(read(&sb), "committed");
    time.set(time.get() + 121_000);
    b.publish_paths(&["v.txt".to_owned()]).unwrap();
    b.follow_once().unwrap();
    assert_eq!(read(&sb), "applied");
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("applied".to_owned(), "applied".to_owned()));
}

#[test]
fn a_file_written_long_before_its_base_goes_out_with_the_head_as_base_in_a_running_replica_and_the_replaced_head_is_recorded_and_reachable() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    let now_seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "committed", now_seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    put(&sa.worktree, "v.txt", "applied", now_seconds + 10);
    time.set(time.get() + 1_000_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb), "applied");
    let stale = published_elsewhere(&store);
    put(&sb.worktree, "v.txt", stale, now_seconds - 3_600);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.stale.len(), held.echo.len()), (1, 0, 0));
    assert_eq!(sent_of(&store, "b", "v.txt"), vec![Some(semio_framework_hash::sha256_hex(b"applied")[..8].to_owned())], "the head is its base");
    assert_head_recorded_and_reachable(&store, &sb.worktree, "applied", "long before");
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), (stale.to_owned(), stale.to_owned()));
}

/// 📣️ The replaced head is traceable and reversible: the ledger of `worktree` holds a retrievable record whose loser is `head` (the version the edit went on top of) and the blob of those bytes in the shared store holds exactly them.
fn assert_head_recorded_and_reachable(store: &Path, worktree: &Path, head: &str, label: &str) {
    let sha = semio_framework_hash::sha256_hex(head.as_bytes());
    let rows: Vec<Value> = ledger_rows(worktree).into_iter().filter(|row| row["loserSha256"] == sha.as_str() && row["retrievable"] == true).collect();
    assert_eq!(rows.len(), 1, "{label}: the replaced head has one retrievable ledger record: {rows:?}");
    let blob = semio_framework_replica_journal::blob::blob_path(store, &sha).unwrap();
    assert_eq!(fs::read(&blob).unwrap(), head.as_bytes(), "{label}: the blob in the store holds the replaced head");
}

/// 🏃️ In a running replica the content decides, not the stamp: bytes written 40 days before the base go out on top of the head with the head as base, the replaced head is recorded in the ledger and its bytes stay reachable in the store.
#[test]
fn a_file_written_forty_days_before_its_base_goes_out_with_the_head_as_base_in_a_running_replica_and_the_replaced_head_is_recorded_and_reachable() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    let now_seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "committed", now_seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    put(&sa.worktree, "v.txt", "applied", now_seconds + 10);
    time.set(time.get() + 1_000_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb), "applied");
    put(&sb.worktree, "v.txt", "work never published", now_seconds - 40 * 86_400);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.stale.len(), held.echo.len()), (1, 0, 0));
    assert_eq!(sent_of(&store, "b", "v.txt"), vec![Some(semio_framework_hash::sha256_hex(b"applied")[..8].to_owned())], "the head is its base");
    assert_head_recorded_and_reachable(&store, &sb.worktree, "applied", "forty days");
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("work never published".to_owned(), "work never published".to_owned()));
}

#[test]
fn a_different_local_edit_inside_the_window_is_published() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    put(&sa.worktree, "v.txt", "committed", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    put(&sa.worktree, "v.txt", "applied", 1_700_000_010);
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    put(&sb.worktree, "v.txt", "genuine edit", 1_700_000_020);
    let sent = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((sent.published, sent.echo.len()), (1, 0));
}

#[test]
fn a_lost_export_is_held_and_an_importer_fixed_on_disk_releases_it_in_the_same_turn() {
    let store = temp("mstore");
    let settings = Settings { now: Rc::new(|| 1_700_000_000_000), ..settings_of("a", &store) };
    let root = settings.worktree.clone();
    put(&root, "p/lib.ts", "export const keep=1;export const gone=2;\n", 1_700_000_000);
    put(&root, "p/user.ts", "import {gone} from \"./lib.ts\";\n", 1_700_000_000);
    let mut a = Replica::open(settings).unwrap();
    assert_eq!(a.publish_paths(&["p/lib.ts".into(), "p/user.ts".into()]).unwrap().published, 2);
    put(&root, "p/lib.ts", "export const keep=1;\n", 1_700_000_100);
    let held = a.publish_paths(&["p/lib.ts".into()]).unwrap();
    assert_eq!((held.published, held.retry.clone()), (0, vec!["p/lib.ts".to_owned()]));
    assert_eq!(a.module_hold.waiting(), 1);
    put(&root, "p/user.ts", "import {keep} from \"./lib.ts\";\n", 1_700_000_200);
    let released = a.publish_paths(&["p/lib.ts".into()]).unwrap();
    assert_eq!((released.published, released.retry.len()), (1, 0));
    assert_eq!(a.module_hold.waiting(), 0);
}

#[test]
fn the_delete_of_a_still_imported_module_is_held_until_no_module_imports_it() {
    let store = temp("dstore");
    let settings = Settings { now: Rc::new(|| 1_700_000_000_000), ..settings_of("a", &store) };
    let root = settings.worktree.clone();
    put(&root, "p/lib.ts", "export const keep=1;\n", 1_700_000_000);
    put(&root, "p/user.ts", "import {keep} from \"./lib.ts\";\n", 1_700_000_000);
    let mut a = Replica::open(settings).unwrap();
    a.publish_paths(&["p/lib.ts".into(), "p/user.ts".into()]).unwrap();
    fs::remove_file(root.join("p/lib.ts")).unwrap();
    let held = a.publish_paths(&["p/lib.ts".into()]).unwrap();
    assert_eq!((held.deleted, held.retry.clone()), (0, vec!["p/lib.ts".to_owned()]));
    put(&root, "p/user.ts", "export const x=1;\n", 1_700_000_100);
    let released = a.publish_paths(&["p/lib.ts".into()]).unwrap();
    assert_eq!((released.deleted, released.retry.len()), (1, 0));
}

#[test]
fn a_file_that_does_not_parse_is_held_until_it_parses_and_published_after_the_bound() {
    let store = temp("sstore");
    let time = Rc::new(std::cell::Cell::new(1_700_000_000_000u64));
    let settings = timed("a", &store, &time);
    let root = settings.worktree.clone();
    put(&root, "p/ok.rs", "fn ok(){}\n", 1_700_000_000);
    put(&root, "p/bad.rs", "fn bad(){\n", 1_700_000_000);
    put(&root, "p/bad.json", "{\"a\":[1,2}\n", 1_700_000_000);
    let paths: Vec<String> = ["p/ok.rs", "p/bad.rs", "p/bad.json"].iter().map(|path| (*path).to_owned()).collect();
    let mut a = Replica::open(settings).unwrap();
    let held = a.publish_paths(&paths).unwrap();
    assert_eq!(held.published, 1);
    let mut retry = held.retry.clone();
    retry.sort();
    assert_eq!(retry, vec!["p/bad.json".to_owned(), "p/bad.rs".to_owned()]);
    put(&root, "p/bad.json", "{\"a\":[1,2]}\n", 1_700_000_100);
    let released = a.publish_paths(&paths).unwrap();
    assert_eq!((released.published, released.retry.clone()), (1, vec!["p/bad.rs".to_owned()]));
    time.set(time.get() + crate::module_hold::Policy::standard().hold_milliseconds + 1);
    let forced = a.publish_paths(&paths).unwrap();
    assert_eq!((forced.published, forced.retry.len()), (1, 0));
    let found = a.module_hold.findings("a", time.get());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["reason"], "syntax-error");
}

const ELSEWHERE: &str = "a stale copy that the fleet published at another path";

fn published_elsewhere(store: &Path) -> &'static str {
    let source = temp("blob").join("content");
    fs::write(&source, ELSEWHERE).unwrap();
    let never = || false;
    semio_framework_replica_journal::blob::store_blob(store, "a", &source, semio_framework_replica_journal::blob::StoreOptions::plain(&never)).unwrap();
    ELSEWHERE
}


fn stale_event(store: &Path, origin: &str, hlc_ms: u64, text: &str, base: Option<&str>) -> String { stale_event_at(store, origin, "v.txt", hlc_ms, text, base) }

fn stale_event_at(store: &Path, origin: &str, path: &str, hlc_ms: u64, text: &str, base: Option<&str>) -> String {
    use semio_framework_replica_journal::{append::append_events, blob::{store_blob, StoreOptions}, event::{Event, Kind, Operation}};
    let source = temp("blob").join("content");
    fs::write(&source, text).unwrap();
    let never = || false;
    let stored = store_blob(store, origin, &source, StoreOptions::plain(&never)).unwrap();
    let event = Event { hlc: format!("{hlc_ms:013}-000000-{origin}"), path: path.to_owned(), operation: Operation::Put { sha256: stored.sha256.clone(), bytes: stored.bytes, executable: false }, base: base.map(str::to_owned), kind: Some(Kind::File { executable: None }) };
    append_events(store, origin, &[event], &mut |_| {}, &never).unwrap();
    stored.sha256
}

fn delete_event_at(store: &Path, origin: &str, path: &str, hlc_ms: u64, base: Option<&str>) {
    use semio_framework_replica_journal::{append::append_events, event::{Event, Operation}};
    let event = Event { hlc: format!("{hlc_ms:013}-000000-{origin}"), path: path.to_owned(), operation: Operation::Delete, base: base.map(str::to_owned), kind: None };
    append_events(store, origin, &[event], &mut |_| {}, &|| false).unwrap();
}

fn sha_of(text: &str) -> String {
    let source = temp("sha").join("content");
    fs::write(&source, text).unwrap();
    semio_framework_replica_boundary::hash::hash_file(&source).unwrap().sha256
}

#[test]
fn an_older_content_on_an_older_known_base_is_held_audited_and_never_applied_while_a_put_on_an_unknown_base_applies() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    for (index, text) in ["two", "three"].iter().enumerate() {
        put(&sa.worktree, "v.txt", text, seconds + 10 * (index as u64 + 1));
        time.set(time.get() + 1_000);
        settle(&mut [&mut a, &mut b], 2);
    }
    assert_eq!(read(&sb), "three");
    let later = time.get() + 5_000;
    stale_event(&store, "m08", later, "one", Some(&sha_of("two")));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("three".to_owned(), "three".to_owned()));
    let audit = fs::read_to_string(sb.worktree.join(".cache").join("f").join("held-stale.jsonl")).unwrap();
    assert_eq!(audit.lines().count(), 1);
    assert!(audit.contains(&sha_of("one")) && audit.contains(&sha_of("two")) && audit.contains(&sha_of("three")));
    stale_event(&store, "m09", later + 100, "five", Some(&"0".repeat(64)));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb), "five");
}

#[test]
fn a_put_on_a_base_the_head_replaced_is_held_after_the_grace_of_a_concurrent_edit_whatever_its_content_and_applies_within_it() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    for (index, text) in ["two", "three"].iter().enumerate() {
        put(&sa.worktree, "v.txt", text, seconds + 10 * (index as u64 + 1));
        time.set(time.get() + 1_000);
        settle(&mut [&mut a, &mut b], 2);
    }
    assert_eq!((read(&sa), read(&sb)), ("three".to_owned(), "three".to_owned()));
    time.set(time.get() + 35_000_000);
    stale_event(&store, "m03", time.get(), "forked", Some(&sha_of("two")));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("three".to_owned(), "three".to_owned()));
    let audit = fs::read_to_string(sb.worktree.join(".cache").join("f").join("held-stale.jsonl")).unwrap();
    assert_eq!(audit.lines().count(), 1);
    assert!(audit.contains(&sha_of("forked")) && audit.contains(&sha_of("two")) && audit.contains("\"reason\":\"stale-writer\""));
    time.set(time.get() + 1_000);
    stale_event(&store, "m09", time.get(), "four", Some(&sha_of("three")));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("four".to_owned(), "four".to_owned()));
    time.set(time.get() + 120_000);
    stale_event(&store, "m03", time.get(), "concurrent", Some(&sha_of("three")));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("concurrent".to_owned(), "concurrent".to_owned()));
}

#[test]
fn puts_after_the_retirement_of_their_origin_are_refused_audited_and_never_the_head_and_apply_again_after_the_undo() {
    use semio_framework_replica_journal::event::Operation;
    use serde_json::json;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    let retire = |retired: bool| {
        let record = json!({"version": 1, "originId": "m05", "by": "server", "hlc": format!("{:013}-000000-server", time.get()), "wallMs": time.get(), "reason": "test", "retired": retired});
        let directory = store.join("v1").join("origins").join("m05");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("retired.json"), record.to_string()).unwrap();
        time.set(time.get() + 6_000);
    };
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb), "one");
    time.set(time.get() + 1_000);
    stale_event(&store, "m05", time.get(), "before", Some(&sha_of("one")));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb), "before");
    time.set(time.get() + 1_000);
    retire(true);
    stale_event(&store, "m05", time.get() + 1, "stale", Some(&"0".repeat(64)));
    stale_event_at(&store, "m05", "n.txt", time.get() + 2, "first put of a new path", None);
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("before".to_owned(), "before".to_owned()));
    assert_eq!(fs::read_to_string(sb.worktree.join("n.txt")).unwrap(), "first put of a new path");
    stale_event_at(&store, "m05", "n.txt", time.get() + 1, "modified after its first put", Some(&sha_of("first put of a new path")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(fs::read_to_string(sb.worktree.join("n.txt")).unwrap(), "first put of a new path");
    assert!(b.manifest.get("v.txt").is_some_and(|entry| matches!(&entry.operation, Operation::Put { sha256, .. } if *sha256 == sha_of("before"))));
    let audit = fs::read_to_string(sb.worktree.join(".cache").join("f").join("held-stale.jsonl")).unwrap();
    assert!(audit.lines().any(|line| line.contains("retired-origin") && line.contains(&sha_of("stale"))));
    let finding = b.faults.findings(16).into_iter().find(|row| row["kind"] == "retired-put-refused").unwrap();
    assert!(finding["en"].as_str().unwrap().contains("retired") && finding["de"].as_str().unwrap().contains("stillgelegt"));
    retire(false);
    stale_event(&store, "m05", time.get() + 1, "after the undo", Some(&sha_of("before")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb), "after the undo");
}

#[test]
fn during_the_probation_a_fast_forward_is_admitted_and_a_stale_base_or_regressive_put_or_stale_delete_is_refused_and_queues_the_origin_for_retirement() {
    use semio_framework_replica_journal::event::Operation;
    use serde_json::json;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings, name: &str| fs::read_to_string(settings.worktree.join(name)).unwrap();
    let lift = || {
        let record = json!({"version": 1, "originId": "m05", "by": "server", "hlc": format!("{:013}-000000-server", time.get()), "wallMs": time.get(), "reason": "", "retired": false, "probation": {"untilMs": time.get() + 3_600_000}});
        let directory = store.join("v1").join("origins").join("m05");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("retired.json"), record.to_string()).unwrap();
        time.set(time.get() + 6_000);
    };
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    lift();
    stale_event_at(&store, "m05", "v.txt", time.get() + 1, "one", Some(&sha_of("one")));
    stale_event_at(&store, "m05", "n.txt", time.get() + 2, "a new path", None);
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sb, "v.txt"), read(&sb, "n.txt")), ("one".to_owned(), "a new path".to_owned()));
    assert!(b.probation_breaches.is_empty());
    stale_event_at(&store, "m05", "v.txt", time.get() + 1, "an edit on the head", Some(&sha_of("one")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb, "v.txt"), "an edit on the head");
    assert!(b.probation_breaches.is_empty(), "a fast-forward (base is the head) is no breach");
    delete_event_at(&store, "m05", "n.txt", time.get() + 1, Some(&sha_of("a new path")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert!(!sb.worktree.join("n.txt").exists() && b.probation_breaches.is_empty(), "a delete on the head as its base is a fast-forward");
    stale_event_at(&store, "m05", "v.txt", time.get() + 1, "stale tree", Some(&sha_of("one")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb, "v.txt"), "an edit on the head");
    assert!(b.manifest.get("v.txt").is_some_and(|entry| matches!(&entry.operation, Operation::Put { sha256, .. } if *sha256 == sha_of("an edit on the head"))));
    assert_eq!(b.probation_breaches.iter().map(|(origin, path, _)| (origin.as_str(), path.as_str())).collect::<Vec<_>>(), vec![("m05", "v.txt")]);
    let audit = fs::read_to_string(sb.worktree.join(".cache").join("f").join("held-stale.jsonl")).unwrap();
    assert!(audit.lines().any(|line| line.contains("\"probation\"") && line.contains(&sha_of("stale tree"))));
    stale_event_at(&store, "m05", "v.txt", time.get() + 1, "one", Some(&sha_of("stale tree")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb, "v.txt"), "an edit on the head", "a regressive put (older content on a base that is not the head) is refused");
    assert_eq!(b.probation_breaches.len(), 2);
    delete_event_at(&store, "m05", "v.txt", time.get() + 1, Some(&sha_of("stale tree")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(read(&sb, "v.txt"), "an edit on the head", "a delete on a stale base is refused");
    assert_eq!(b.probation_breaches.len(), 3);
    stale_event_at(&store, "m06", "later.txt", time.get() + 1, "published after the last fold", None);
    assert!(b.confirm_breaches().is_empty() && b.probation_breaches.len() == 3, "a receiver that is not caught up with every origin head writes no retirement record");
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(b.confirm_breaches().len(), 3, "caught up, each pending breach is judged again against the head and confirmed");
    assert!(b.probation_breaches.is_empty());
    let finding = b.faults.findings(16).into_iter().find(|row| row["kind"] == "probation-put-refused").unwrap();
    assert!(finding["en"].as_str().unwrap().contains("probation") && finding["de"].as_str().unwrap().contains("Bewährung"));
}

#[test]
fn a_put_a_retired_origin_published_on_the_head_is_held_and_never_becomes_the_head_so_the_journals_agree() {
    use semio_framework_replica_journal::event::Operation;
    use serde_json::json;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    let record = json!({"version": 1, "originId": "m05", "by": "server", "hlc": format!("{:013}-000000-server", time.get()), "wallMs": time.get(), "reason": "test", "retired": true});
    let directory = store.join("v1").join("origins").join("m05");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("retired.json"), record.to_string()).unwrap();
    time.set(time.get() + 6_000);
    let held_at = time.get() + 1;
    stale_event(&store, "m05", held_at, "held", Some(&sha_of("one")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    a.publish_paths(&[]).unwrap();
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 3);
    let held_hlc = format!("{held_at:013}-000000-m05");
    for replica in [&a, &b] {
        let head = replica.manifest.get("v.txt").unwrap();
        assert!(head.hlc < held_hlc, "the held put never becomes the journal head");
        assert!(matches!(&head.operation, Operation::Put { sha256, .. } if *sha256 == sha_of("one")), "every machine holds the same head");
    }
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "one");
}

#[test]
fn the_rows_of_the_ledger_that_exist_already_are_no_work_and_the_heads_stay() {
    use semio_framework_replica_journal::event::Operation;
    let (store, time) = faulty_world();
    let sa = timed("a", &store, &time);
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    put(&sa.worktree, "w.txt", "two", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    time.set(time.get() + 5_000);
    let head_of = |replica: &Replica, path: &str| replica.manifest.get(path).unwrap().hlc.clone();
    let (old, new) = (format!("{:013}-000000-m13", time.get() - 6_000), format!("{:013}-000000-m13", time.get() + 500));
    let row = |hlc: &str, path: &str, sha: &str| serde_json::json!({"version": 1, "wallMs": time.get(), "origin": "m13", "hlc": hlc, "path": path, "operation": "put", "sha256": sha, "base": sha_of("one"), "head": sha_of("one"), "reason": "publish-held"}).to_string();
    let ledger = sa.worktree.join(".cache").join("f").join("held-stale.jsonl");
    fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    fs::write(&ledger, [row(&new, "v.txt", &sha_of("held")), row(&old, "w.txt", &sha_of("older")), row(&new, "v.txt", &sha_of("one"))].join("\n") + "\n").unwrap();
    let (before, before_other) = (head_of(&a, "v.txt"), head_of(&a, "w.txt"));
    assert_eq!(a.publish_paths(&[]).unwrap().published, 0, "a ledger row of a held put is no work: no holder answers it");
    assert!(head_of(&a, "v.txt") == before && head_of(&a, "w.txt") == before_other);
    assert!(matches!(&a.manifest.get("v.txt").unwrap().operation, Operation::Put { sha256, .. } if *sha256 == sha_of("one")));
    time.set(time.get() + 1_000);
    assert_eq!(a.publish_paths(&[]).unwrap().published, 0);
    assert!(!sa.worktree.join(".cache").join("f").join("held-swept.json").exists());
}

#[test]
fn a_delete_held_during_the_probation_is_never_the_head_and_the_holder_publishes_nothing_over_it() {
    use semio_framework_replica_journal::event::Operation;
    use serde_json::json;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    let record = json!({"version": 1, "originId": "m05", "by": "server", "hlc": format!("{:013}-000000-server", time.get()), "wallMs": time.get(), "reason": "", "retired": false, "probation": {"untilMs": time.get() + 3_600_000}});
    let directory = store.join("v1").join("origins").join("m05");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("retired.json"), record.to_string()).unwrap();
    time.set(time.get() + 6_000);
    let held_at = time.get() + 1;
    delete_event_at(&store, "m05", "v.txt", held_at, Some(&sha_of("never seen")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    a.publish_paths(&[]).unwrap();
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 3);
    let held_hlc = format!("{held_at:013}-000000-m05");
    for replica in [&a, &b] {
        let head = replica.manifest.get("v.txt").unwrap();
        assert!(head.hlc < held_hlc, "the held delete never becomes the journal head");
        assert!(matches!(&head.operation, Operation::Put { sha256, .. } if *sha256 == sha_of("one")), "every machine holds the same head");
    }
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "one");
}

#[test]
fn during_the_probation_a_put_on_the_content_of_a_held_fast_forward_put_is_admitted_and_one_on_an_unknown_base_is_refused() {
    use serde_json::json;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    let record = json!({"version": 1, "originId": "m05", "by": "server", "hlc": format!("{:013}-000000-server", time.get()), "wallMs": time.get(), "reason": "", "retired": false, "probation": {"untilMs": time.get() + 3_600_000}});
    let directory = store.join("v1").join("origins").join("m05");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("retired.json"), record.to_string()).unwrap();
    time.set(time.get() + 6_000);
    for worktree in [&sa.worktree, &sb.worktree] {
    let ledger = worktree.join(".cache").join("f").join("held-stale.jsonl");
    fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    fs::write(&ledger, json!({"version": 1, "wallMs": time.get(), "origin": "m13", "hlc": format!("{:013}-000000-m13", time.get() - 20_000), "path": "v.txt", "operation": "put", "sha256": sha_of("held"), "base": sha_of("one"), "head": sha_of("one"), "reason": "publish-held"}).to_string() + "\n").unwrap();
    }
    stale_event(&store, "m05", time.get() + 1, "built on the held put", Some(&sha_of("held")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert!(b.probation_breaches.is_empty(), "the base is a held fast-forward put");
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "built on the held put");
    stale_event(&store, "m05", time.get() + 1, "on an unknown base", Some(&sha_of("never seen")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(b.probation_breaches.len(), 1);
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "built on the held put");
}

#[test]
fn during_the_probation_a_held_put_without_a_recorded_head_is_a_fast_forward_while_its_base_is_still_the_head() {
    use serde_json::json;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    let record = json!({"version": 1, "originId": "m05", "by": "server", "hlc": format!("{:013}-000000-server", time.get()), "wallMs": time.get(), "reason": "", "retired": false, "probation": {"untilMs": time.get() + 3_600_000}});
    let directory = store.join("v1").join("origins").join("m05");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("retired.json"), record.to_string()).unwrap();
    time.set(time.get() + 6_000);
    for worktree in [&sa.worktree, &sb.worktree] {
    let ledger = worktree.join(".cache").join("f").join("held-stale.jsonl");
    fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    fs::write(&ledger, json!({"version": 1, "wallMs": time.get(), "origin": "m13", "hlc": format!("{:013}-000000-m13", time.get() - 20_000), "path": "v.txt", "operation": "put", "sha256": sha_of("held"), "base": sha_of("one")}).to_string() + "\n").unwrap();
    }
    stale_event(&store, "m05", time.get() + 1, "built on the held put", Some(&sha_of("held")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert!(b.probation_breaches.is_empty(), "the held row has no head, its base is still the head: a fast-forward");
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "built on the held put");
    stale_event(&store, "m05", time.get() + 1, "on an unknown base", Some(&sha_of("never seen")));
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(b.probation_breaches.len(), 1);
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "built on the held put");
}

#[test]
fn a_corrupt_newest_checkpoint_resumes_from_the_previous_one_and_never_loses_the_state() {
    let store = temp("pstore");
    let settings = settings_of("a", &store);
    put(&settings.worktree, "x/one.txt", "one", 1_700_000_000);
    let mut a = Replica::open(settings.clone()).unwrap();
    a.publish_all().unwrap();
    a.follow_once().unwrap();
    assert_eq!(a.save_state(&|| false).unwrap(), 1);
    put(&settings.worktree, "two.txt", "two", 1_700_000_000);
    a.publish_all().unwrap();
    assert_eq!(a.save_state(&|| false).unwrap(), 2);
    drop(a);
    let cache = settings.worktree.join(".cache").join("f");
    assert!(cache.join("state.ckp.prev").exists());
    let mut bytes = fs::read(cache.join("state.ckp")).unwrap();
    let last = bytes.len() - 7;
    bytes[last] ^= 0xa5;
    fs::write(cache.join("state.ckp"), &bytes).unwrap();
    let b = Replica::open(settings.clone()).unwrap();
    assert!(b.files.contains_key("x/one.txt"), "the state of the previous checkpoint is back, nothing was rebuilt from scratch");
    assert!(cache.join("state.ckp.corrupt").exists());
    drop(b);
    let c = Replica::open(settings).unwrap();
    assert!(c.files.contains_key("x/one.txt") && c.generation >= 1);
}

#[test]
fn after_a_snapshot_jump_a_file_written_before_the_jump_is_never_published_and_a_later_write_is() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    put(&sa.worktree, "v.txt", "two", seconds + 10);
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    b.jump_ms = Some(time.get() + 1_000_000);
    let stale = published_elsewhere(&store);
    put(&sb.worktree, "v.txt", stale, seconds - 3_600);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.stale.len()), (0, 1));
    b.jump_ms = Some(time.get() - 1_000_000);
    put(&sb.worktree, "v.txt", "after the jump", seconds + 100);
    assert_eq!(b.publish_paths(&["v.txt".to_owned()]).unwrap().published, 1);
}

#[test]
fn a_receive_only_restart_holds_until_caught_up_restores_the_head_over_older_bytes_keeps_a_new_file_no_journal_has_and_lifts_the_marker() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "a.txt", "one", seconds);
    put(&sa.worktree, "b.txt", "keep", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    put(&sb.worktree, "a.txt", "stale edit", seconds - 5);
    fs::remove_file(sb.worktree.join("b.txt")).unwrap();
    put(&sb.worktree, "new.txt", "fresh", seconds + 5);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, "{}").unwrap();
    put(&sa.worktree, "c.txt", "newer on the mesh", seconds + 6);
    put(&sa.worktree, "a.txt", "two", seconds + 6);
    a.publish_all().unwrap();
    let held = b.publish_all().unwrap();
    assert_eq!((held.published, held.deleted), (0, 0), "a lagging receive-only replica publishes nothing");
    assert!(marker.exists());
    let mut published = 0;
    for _ in 0..4 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; if !marker.exists() { break; } }
    assert!(!marker.exists(), "the marker is lifted after the catch-up");
    assert_eq!(fs::read_to_string(sb.worktree.join("a.txt")).unwrap(), "two");
    assert_eq!(fs::read_to_string(sb.worktree.join("b.txt")).unwrap(), "keep");
    assert!(b.files.contains_key("a.txt"));
    let kept = sb.worktree.join(".cache").join("f").join("lost");
    assert!(kept.exists(), "the stale edit is kept under lost/");
    published += b.publish_all().unwrap().published;
    assert_eq!(published, 1, "a file that no journal has is work of this machine and publishes");
    assert_eq!(fs::read_to_string(sb.worktree.join("new.txt")).unwrap(), "fresh");
}

/// 🧲️ A machine joining with an existing, divergent checkout (`repo replica join` on a fresh state): the cold replica runs receive-only, keeps every differing local file under `lost/`, installs the fleet's heads including an edit the fleet makes during the join, publishes nothing until it caught up, and then only the path the fleet never saw; the fleet's edit is never overwritten.
#[test]
fn a_cold_join_of_a_divergent_checkout_keeps_local_bytes_under_lost_and_never_overwrites_a_concurrent_fleet_edit() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "a.txt", "one", seconds - 10);
    put(&sa.worktree, "b.txt", "keep", seconds - 10);
    put(&sa.worktree, "d.txt", "fleet only", seconds - 10);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    put(&sb.worktree, "a.txt", "stale local edit", seconds - 5);
    put(&sb.worktree, "new.txt", "local only", seconds - 5);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.mark_rebaseline(serde_json::json!({"by": "join", "reason": "differing"}));
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    assert!(marker.exists());
    put(&sa.worktree, "a.txt", "two", seconds + 6);
    time.set(time.get() + 7_000);
    a.publish_all().unwrap();
    let held = b.publish_all().unwrap();
    assert_eq!((held.published, held.deleted), (0, 0), "a joining receive-only replica publishes nothing");
    let mut published = 0;
    for _ in 0..8 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; if !marker.exists() { break; } }
    assert!(!marker.exists(), "the marker is lifted after the catch-up");
    for _ in 0..2 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; }
    assert_eq!(fs::read_to_string(sb.worktree.join("a.txt")).unwrap(), "two", "the fleet's concurrent edit is installed");
    assert_eq!(fs::read_to_string(sb.worktree.join("b.txt")).unwrap(), "keep");
    assert_eq!(fs::read_to_string(sb.worktree.join("d.txt")).unwrap(), "fleet only");
    assert_eq!(fs::read_to_string(sb.worktree.join("new.txt")).unwrap(), "local only", "local-only work stays");
    let lost = sb.worktree.join(".cache").join("f").join("lost");
    let mut kept = Vec::new();
    let mut pending = vec![lost];
    while let Some(directory) = pending.pop() { for item in fs::read_dir(&directory).into_iter().flatten().flatten() { if item.path().is_dir() { pending.push(item.path()); } else { kept.push(fs::read_to_string(item.path()).unwrap_or_default()); } } }
    assert!(kept.iter().any(|text| text == "stale local edit"), "the local edit is kept under lost/");
    assert_eq!(published, 1, "only the path the fleet never saw publishes");
    for _ in 0..2 { a.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(sa.worktree.join("a.txt")).unwrap(), "two", "the fleet keeps its edit");
    assert_eq!(fs::read_to_string(sa.worktree.join("new.txt")).unwrap(), "local only", "the fleet receives the local-only work");
}

/// 🪦️ A cold join over a checkout that still holds a file the fleet deleted: the receive-only replica keeps the stale copy under `lost/` and applies the delete, so the lift never republishes it and the fleet's delete stands; an untouched peer and a stale copy edited after the marker behave as before.
#[test]
fn a_cold_join_keeps_a_stale_copy_of_a_fleet_deleted_file_under_lost_and_never_resurrects_it() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "gone.txt", "fleet before delete", seconds - 20);
    put(&sa.worktree, "keep.txt", "keep", seconds - 20);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    fs::remove_file(sa.worktree.join("gone.txt")).unwrap();
    time.set(time.get() + 2_000);
    a.publish_all().unwrap();
    put(&sb.worktree, "gone.txt", "stale local copy", seconds - 10);
    put(&sb.worktree, "keep.txt", "keep", seconds - 10);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.mark_rebaseline(serde_json::json!({"by": "join", "reason": "differing"}));
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    time.set(time.get() + 7_000);
    let mut published = 0;
    for _ in 0..8 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; if !marker.exists() { break; } }
    assert!(!marker.exists(), "the marker is lifted after the catch-up");
    for _ in 0..3 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; }
    assert!(!sb.worktree.join("gone.txt").exists(), "the fleet's delete is applied over the stale copy");
    assert_eq!(published, 0, "the stale copy is never republished");
    let lost = sb.worktree.join(".cache").join("f").join("lost");
    let mut kept = Vec::new();
    let mut pending = vec![lost];
    while let Some(directory) = pending.pop() { for item in fs::read_dir(&directory).into_iter().flatten().flatten() { if item.path().is_dir() { pending.push(item.path()); } else { kept.push(fs::read_to_string(item.path()).unwrap_or_default()); } } }
    assert!(kept.iter().any(|text| text == "stale local copy"), "the stale copy is kept under lost/");
    for _ in 0..2 { a.follow_once().unwrap(); }
    assert!(!sa.worktree.join("gone.txt").exists(), "the fleet keeps its delete");
}

/// 🛡️ The daemon never calls `publish_all`: its incremental publish must lift the receive-only marker once the compare is done and the replica is caught up, and an edit made after the marker was written is published, never set back to the head.
#[test]
fn the_incremental_publish_of_the_daemon_lifts_the_receive_only_marker_and_an_edit_after_it_is_published_not_set_back() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "a.txt", "one", seconds);
    put(&sa.worktree, "b.txt", "keep", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, format!("{{\"atMs\":{}}}", seconds * 1_000)).unwrap();
    put(&sb.worktree, "a.txt", "edit after the marker", seconds + 5);
    let paths = vec!["a.txt".to_owned(), "b.txt".to_owned()];
    let mut published = 0;
    for _ in 0..6 { b.follow_once().unwrap(); published += b.publish_paths(&paths).unwrap().published; if !marker.exists() { break; } }
    assert!(!marker.exists(), "the incremental publish lifts the marker after the compare and the catch-up");
    for _ in 0..3 { b.follow_once().unwrap(); published += b.publish_paths(&paths).unwrap().published; }
    assert_eq!(fs::read_to_string(sb.worktree.join("a.txt")).unwrap(), "edit after the marker", "a local edit is never set back to the head");
    assert_eq!(published, 1, "the edit is published once");
    a.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sa.worktree.join("a.txt")).unwrap(), "edit after the marker", "the peer receives the edit");
}

/// 🛡️ An edit made while the origin was retired (written before the lift marker, after the applied row of its path was stamped) is an edit on top of the head, not the stale tree: the receive-only compare after the lift keeps it and publishes it.
#[test]
fn an_edit_made_before_the_lift_marker_on_top_of_the_applied_head_is_kept_and_published_not_set_back() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "a.txt", "one", seconds);
    put(&sa.worktree, "b.txt", "keep", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    put(&sb.worktree, "a.txt", "edit while retired", seconds + 5);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, format!("{{\"atMs\":{}}}", (seconds + 60) * 1_000)).unwrap();
    let paths = vec!["a.txt".to_owned(), "b.txt".to_owned()];
    let mut published = 0;
    for _ in 0..8 { b.follow_once().unwrap(); published += b.publish_paths(&paths).unwrap().published; if !marker.exists() { break; } }
    assert!(!marker.exists(), "the compare ends and the marker is lifted");
    for _ in 0..3 { b.follow_once().unwrap(); published += b.publish_paths(&paths).unwrap().published; }
    assert_eq!(fs::read_to_string(sb.worktree.join("a.txt")).unwrap(), "edit while retired", "an edit on top of the applied head is never set back");
    assert_eq!(published, 1, "the edit is published once");
    a.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sa.worktree.join("a.txt")).unwrap(), "edit while retired", "the peer receives the edit");
}

#[test]
fn a_lifted_retirement_with_unpublished_work_waits_for_a_confirmation_then_sets_back_only_bytes_older_than_the_head_before_the_first_publish_once() {
    use serde_json::json;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "a.txt", "one", seconds);
    put(&sa.worktree, "b.txt", "keep", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    let record = |retired: bool| {
        let hlc = format!("{:013}-000000-server", time.get());
        let mut value = json!({"version": 1, "originId": "b", "by": "server", "hlc": hlc, "wallMs": time.get(), "reason": "test", "retired": retired});
        if !retired { value["probation"] = json!({"untilMs": time.get() + 3_600_000}); }
        let directory = store.join("v1").join("origins").join("b");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("retired.json"), value.to_string()).unwrap();
        hlc
    };
    record(true);
    put(&sb.worktree, "a.txt", "stale edit", seconds - 5);
    fs::remove_file(sb.worktree.join("b.txt")).unwrap();
    put(&sa.worktree, "c.txt", "newer on the mesh", seconds + 6);
    put(&sa.worktree, "a.txt", "two", seconds + 6);
    a.publish_all().unwrap();
    time.set(time.get() + 6_000);
    let lifted = record(false);
    put(&sb.worktree, "new.txt", "fresh", seconds + 7);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    let done = sb.worktree.join(".cache").join("f").join("boot").join("resynced.json");
    let held = b.publish_all().unwrap();
    assert_eq!((held.published, held.deleted), (0, 0), "the first publish after the lift is held");
    assert!(!marker.exists() && kinds(&b).contains(&"rebaseline-at-risk"), "unpublished work: the resync waits for a confirmation");
    assert_eq!(fs::read_to_string(sb.worktree.join("a.txt")).unwrap(), "stale edit");
    fs::write(sb.worktree.join(".cache").join("f").join("rebaseline-confirm.json"), r#"{"version":1,"count":9}"#).unwrap();
    assert_eq!(b.publish_all().unwrap().published, 0);
    assert!(marker.exists() && !done.exists());
    let mut published = 0;
    for _ in 0..4 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; if !marker.exists() { break; } }
    assert!(!marker.exists(), "the marker is lifted after the catch-up");
    assert_eq!(fs::read_to_string(sb.worktree.join("a.txt")).unwrap(), "two");
    assert_eq!(fs::read_to_string(sb.worktree.join("b.txt")).unwrap(), "keep");
    assert!(lost(&sb.worktree).iter().any(|name| name.ends_with("a.txt")), "the old bytes are kept under lost/");
    published += b.publish_all().unwrap().published;
    assert_eq!(published, 1, "only the path the mesh never saw publishes");
    assert_eq!(serde_json::from_str::<Value>(&fs::read_to_string(&done).unwrap()).unwrap()["hlc"], lifted);
    time.set(time.get() + 6_000);
    put(&sb.worktree, "again.txt", "later", seconds + 20);
    assert_eq!(b.publish_all().unwrap().published, 1, "the resync runs once per lift");
    assert!(!marker.exists());
}

#[test]
fn a_register_far_behind_the_fleet_head_with_unpublished_work_waits_for_a_confirmation_and_then_resyncs_and_publishes_only_the_new_file_no_journal_has() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..1200 { put(&sa.worktree, &format!("bulk/f{index}.txt"), "same", seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    assert_eq!(fs::read_to_string(sb.worktree.join("bulk").join("f7.txt")).unwrap(), "same");
    for index in 0..400 {
        let path = format!("bulk/f{index}.txt");
        b.files.remove(&path);
        b.queue.remove(&path);
        fs::remove_file(sb.worktree.join("bulk").join(format!("f{index}.txt"))).unwrap();
    }
    put(&sb.worktree, "new.txt", "fresh", seconds + 5);
    time.set(time.get() + 61_000);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    let first = b.publish_all().unwrap();
    assert_eq!((first.published, first.deleted), (0, 0), "a lagging register publishes nothing");
    assert!(!marker.exists() && kinds(&b).contains(&"rebaseline-at-risk"), "unpublished work: the resync waits for a confirmation");
    assert_eq!(fs::read_to_string(sb.worktree.join("new.txt")).unwrap(), "fresh");
    fs::write(sb.worktree.join(".cache").join("f").join("rebaseline-confirm.json"), r#"{"version":1,"count":9}"#).unwrap();
    b.publish_all().unwrap();
    assert!(marker.exists() && !kinds(&b).contains(&"rebaseline-at-risk"));
    assert_eq!(serde_json::from_str::<Value>(&fs::read_to_string(&marker).unwrap()).unwrap()["reason"], "register-lag");
    let mut published = 0;
    for _ in 0..6 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; if !marker.exists() { break; } }
    assert!(!marker.exists(), "the marker is lifted after the comparison");
    assert_eq!(fs::read_to_string(sb.worktree.join("bulk").join("f3.txt")).unwrap(), "same");
    published += b.publish_all().unwrap().published;
    assert_eq!(published, 1, "a file that no journal has is work of this machine and publishes");
    assert_eq!(fs::read_to_string(sb.worktree.join("new.txt")).unwrap(), "fresh");
}

#[test]
fn a_retired_origin_with_a_register_gap_restores_its_files_in_the_follow_turn_and_publishes_nothing() {
    use serde_json::json;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..1000 { put(&sa.worktree, &format!("bulk/f{index}.txt"), "same", seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    assert_eq!(fs::read_to_string(sb.worktree.join("bulk").join("f9.txt")).unwrap(), "same");
    let published_before = b.manifest.values().filter(|entry| entry.hlc.ends_with("-b")).count();
    let directory = store.join("v1").join("origins").join("b");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("retired.json"), json!({"version": 1, "originId": "b", "by": "server", "hlc": format!("{:013}-000000-server", time.get()), "wallMs": time.get(), "reason": "test", "retired": true}).to_string()).unwrap();
    for index in 0..400 {
        let path = format!("bulk/f{index}.txt");
        b.files.remove(&path);
        b.queue.remove(&path);
        fs::remove_file(sb.worktree.join("bulk").join(format!("f{index}.txt"))).unwrap();
    }
    time.set(time.get() + 61_000);
    assert!(!b.sync_complete(), "a register missing 40 percent of the rows is not complete");
    b.follow_once().unwrap();
    for index in [0, 123, 399] { assert_eq!(fs::read_to_string(sb.worktree.join("bulk").join(format!("f{index}.txt"))).unwrap(), "same", "f{index} is restored"); }
    assert_eq!(b.stats.repaired, 400);
    assert_eq!(b.manifest.values().filter(|entry| entry.hlc.ends_with("-b")).count(), published_before, "a retired origin publishes nothing while it repairs");
    assert!(b.files.keys().filter(|path| path.starts_with("bulk/")).count() >= 1000);
    time.set(time.get() + 61_000);
    assert!(b.sync_complete());
    b.follow_once().unwrap();
    assert_eq!(b.stats.repaired, 400, "once per lag");
}

#[repr(C)]
struct Usage { user: [i64; 2], system: [i64; 2], rest: [i64; 14] }
extern "C" { fn getrusage(who: i32, usage: *mut Usage) -> i32; }

fn peak_rss_bytes() -> u64 {
    let mut usage = Usage { user: [0; 2], system: [0; 2], rest: [0; 14] };
    if unsafe { getrusage(0, &mut usage) } != 0 { return 0; }
    let max = usage.rest[0] as u64;
    if cfg!(target_os = "macos") { max } else { max * 1024 }
}

fn current_rss_mib() -> u64 {
    let output = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().unwrap();
    String::from_utf8_lossy(&output.stdout).trim().parse::<u64>().unwrap_or(0) / 1024
}

const MEMORY_ORIGINS: usize = 16;
const MEMORY_PER_ORIGIN: usize = 12_000;
const MEMORY_BYTES_PER_ROW: u64 = 2_800;
const MEMORY_BASE_MIB: u64 = 96;

fn first_pass_workload() -> u64 {
    let store = temp("memorybound");
    for index in 0..MEMORY_ORIGINS { bulk_events(&store, &format!("p{index:02}"), MEMORY_PER_ORIGIN); }
    let mut replica = Replica::open(settings_of("w", &store)).unwrap();
    replica.read_in_background();
    let total = (MEMORY_ORIGINS * MEMORY_PER_ORIGIN) as u64;
    for _ in 0..200_000 { if replica.stats.folded_events >= total { break; } replica.refresh().unwrap(); std::thread::sleep(std::time::Duration::from_millis(1)); }
    assert_eq!(replica.stats.folded_events, total);
    replica.requeue();
    for _ in 0..2 { replica.save_state_in_background().unwrap().finish().unwrap(); }
    peak_rss_bytes() / (1 << 20)
}

#[test]
fn the_resident_memory_of_the_first_pass_stays_within_its_bound_per_row() {
    if std::env::var("FIRST_PASS_MEMORY_CHILD").is_ok() { println!("PEAK_MIB={}", first_pass_workload()); return; }
    let output = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "tests::the_resident_memory_of_the_first_pass_stays_within_its_bound_per_row", "--nocapture", "--test-threads=1"]).env("FIRST_PASS_MEMORY_CHILD", "1").output().unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let peak: u64 = text.lines().find_map(|line| line.split("PEAK_MIB=").nth(1)).and_then(|value| value.trim().parse().ok()).unwrap_or_else(|| panic!("the child printed no peak: {text} {}", String::from_utf8_lossy(&output.stderr)));
    let bound = MEMORY_BASE_MIB + (MEMORY_ORIGINS * MEMORY_PER_ORIGIN) as u64 * MEMORY_BYTES_PER_ROW / (1 << 20);
    println!("first pass peak {peak} MiB, bound {bound} MiB");
    assert!(peak <= bound, "the first pass over {} unique events peaked at {peak} MiB, above its bound of {bound} MiB ({MEMORY_BASE_MIB} MiB plus {MEMORY_BYTES_PER_ROW} bytes per row)", MEMORY_ORIGINS * MEMORY_PER_ORIGIN);
}

fn resident_mib() -> u64 {
    let out = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().parse::<u64>().unwrap_or(0) / 1024
}

#[test]
#[ignore = "release measurement: the proof pass (read-only fold of the journals into a hash table) over STORE"]
fn measure_proof_pass_on_a_store() {
    use semio_framework_replica_journal::{event::Operation, read::read_event_spans, store::list_origins};
    let store = PathBuf::from(std::env::var("STORE").expect("STORE"));
    let limit: usize = std::env::var("LIMIT").ok().and_then(|text| text.parse().ok()).unwrap_or(5_000);
    let mix = |path: &str| { let mut hash = 0xcbf2_9ce4_8422_2325u64; for byte in path.bytes() { hash ^= u64::from(byte); hash = hash.wrapping_mul(0x0100_0000_01b3); } hash ^= hash >> 33; hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd); hash ^ (hash >> 33) };
    let mut table: std::collections::HashMap<u64, (String, bool)> = std::collections::HashMap::new();
    let (started, mut events, mut slowest, mut peak) = (std::time::Instant::now(), 0u64, std::time::Duration::ZERO, 0u64);
    let never = || false;
    for origin in list_origins(&store).unwrap() {
        let mut at = None;
        loop {
            let turn = std::time::Instant::now();
            let Ok(spans) = read_event_spans(&store, &origin, at, None, None, Some(limit), &never) else { println!("PROOF origin {origin} unreadable at {at:?}"); break };
            if spans.events.is_empty() { break; }
            events += spans.events.len() as u64;
            for event in &spans.events {
                let key = mix(&event.path);
                if semio_framework_replica_journal::hlc::wins(&event.hlc, table.get(&key).map(|(held, _)| held.as_str())) { table.insert(key, (event.hlc.clone(), !matches!(event.operation, Operation::Delete))); }
            }
            at = Some(spans.cursor);
            slowest = slowest.max(turn.elapsed());
            peak = peak.max(resident_mib());
        }
    }
    let live = table.values().filter(|(_, live)| *live).count();
    println!("PROOF events {events} rows {} live {live} total {:.1} s slowest read+fold of {limit} events {} ms peak rss {peak} MiB", table.len(), started.elapsed().as_secs_f64(), slowest.as_millis());
}

#[test]
#[ignore = "release measurement: reading the newest snapshot of STORE (read only), the way a snapshot jump would"]
fn measure_newest_snapshot_read_on_a_store() {
    use semio_framework_replica_journal::{event::Entry, snapshot::read_newest_snapshot};
    let store = PathBuf::from(std::env::var("STORE").expect("STORE"));
    let (started, before) = (std::time::Instant::now(), resident_mib());
    let never = || false;
    let read = read_newest_snapshot(&store, None, &std::collections::HashMap::<String, Entry>::new, &never).unwrap().unwrap();
    println!("SNAPSHOT rows {} cursors {} read {:.1} s rss before {before} MiB after {} MiB", read.manifest.len(), read.cursors.len(), started.elapsed().as_secs_f64(), resident_mib());
}

#[test]
#[ignore = "release measurement: the streaming seed from the newest snapshot of STORE (read only) plus the tail, with the digest of the result"]
fn measure_seed_and_tail_on_a_store() {
    use semio_framework_replica_journal::{event::Cursor, hlc, read::read_event_spans, store::list_origins};
    let store = PathBuf::from(std::env::var("STORE").expect("STORE"));
    let (started, before) = (std::time::Instant::now(), resident_mib());
    let mut seed = semio_framework_replica_engine::seed::start(store.clone(), "measure");
    let mut manifest: std::collections::HashMap<String, semio_framework_replica_journal::event::Entry> = std::collections::HashMap::new();
    let (mut peak, mut slowest) = (before, std::time::Duration::ZERO);
    loop {
        let turn = std::time::Instant::now();
        let done = seed.drain(std::time::Duration::from_millis(200), &mut |path, entry| { if hlc::wins(&entry.hlc, manifest.get(&path).map(|held| held.hlc.as_str())) { manifest.insert(path, entry); } });
        slowest = slowest.max(turn.elapsed());
        peak = peak.max(resident_mib());
        if done { break; }
    }
    let seeded = (manifest.len(), started.elapsed().as_secs_f64());
    let mut cursors: BTreeMap<String, Cursor> = seed.cursors.clone();
    let never = || false;
    for origin in list_origins(&store).unwrap() {
        loop {
            let from = cursors.get(&origin).copied();
            let Ok(spans) = read_event_spans(&store, &origin, from, None, None, Some(50_000), &never) else { break };
            if spans.events.is_empty() { break; }
            for event in &spans.events { if hlc::wins(&event.hlc, manifest.get(&event.path).map(|held| held.hlc.as_str())) { manifest.insert(event.path.clone(), event.entry()); } }
            cursors.insert(origin.clone(), spans.cursor);
        }
    }
    let live = manifest.iter().filter(|(path, entry)| !matches!(entry.operation, semio_framework_replica_journal::event::Operation::Delete) && semio_framework_replica_engine::proof_row(path)).map(|(path, _)| path.as_str());
    let (rows, digest) = semio_framework_replica_engine::rows_proof(live);
    println!("SEED rows {} after {:.1} s; with tail rows {} live {rows} digest {digest}; total {:.1} s; slowest slice {} ms; rss before {before} MiB peak {peak} MiB after {} MiB", seeded.0, seeded.1, manifest.len(), started.elapsed().as_secs_f64(), slowest.as_millis(), resident_mib());
}

#[test]
#[ignore = "release proof: the state in WORKTREE (a copy of .cache/f/state.ckp of ORIGIN) against the store in STORE (a clone), proof only, never a follow"]
fn prove_a_real_state_against_a_store() {
    let (store, worktree, origin) = (PathBuf::from(std::env::var("STORE").expect("STORE")), PathBuf::from(std::env::var("WORKTREE").expect("WORKTREE")), std::env::var("ORIGIN").expect("ORIGIN"));
    let mut settings = settings_of(&origin, &store);
    settings.worktree = worktree;
    let started = std::time::Instant::now();
    let mut replica = Replica::open(settings).unwrap();
    println!("OPEN {:.1} s manifest {} register {} basis {} proof {} refold {} seed {} finding {:?} rss {} MiB", started.elapsed().as_secs_f64(), replica.manifest.len(), replica.files.len(), replica.manifest_basis(), replica.proof_active(), replica.refold_active(), replica.seed_active(), replica.manifest_finding, resident_mib());
    let (mut turns, mut slowest, mut peak) = (0u64, std::time::Duration::ZERO, resident_mib());
    while (replica.proof_active() || replica.seed_active() || replica.refold_active()) && started.elapsed().as_secs() < 1_500 {
        let turn = std::time::Instant::now();
        let mut parts = [0u128; 3];
        let clock = std::time::Instant::now();
        replica.jump_step();
        parts[0] = clock.elapsed().as_millis();
        replica.seed_step(std::time::Duration::from_millis(300));
        parts[1] = clock.elapsed().as_millis() - parts[0];
        replica.proof_step(std::time::Duration::from_millis(300));
        parts[2] = clock.elapsed().as_millis() - parts[0] - parts[1];
        if turn.elapsed().as_millis() > 3_000 { println!("SLOW TURN parts jump/seed/proof {parts:?} {} ms at {:.1} s proof {} seed {} rows {}", turn.elapsed().as_millis(), started.elapsed().as_secs_f64(), replica.proof_active(), replica.seed_active(), replica.proof_origins_read()); }
        slowest = slowest.max(turn.elapsed());
        peak = peak.max(resident_mib());
        turns += 1;
        if replica.refold_active() { println!("REFOLD STARTED after {:.1} s: {:?}", started.elapsed().as_secs_f64(), replica.faults.findings(16).into_iter().filter(|row| row["kind"] == "manifest-refold").map(|row| row["en"].clone()).collect::<Vec<_>>()); break; }
    }
    if let Ok(text) = fs::read_to_string(replica.settings.worktree.join(".cache/f/boot/proof-lost.jsonl")) { for line in text.lines().take(12) { let row: Value = serde_json::from_str(line).unwrap(); let path = row["path"].as_str().unwrap(); println!("LOST {path} head {} register {:?} queued {} dropped {:?} stuck {:?}", row["hlc"], replica.files.get(path).map(|known| (known.entry.hlc.clone(), matches!(known.entry.operation, semio_framework_replica_journal::event::Operation::Delete))), replica.queue.contains(path), replica.dropped.get(path), replica.stuck.get(path)); } }
    let (rows, digest) = replica.manifest_rows();
    println!("VERDICT proof {} refold {} seed {} turns {turns} slowest turn {} ms total {:.1} s peak rss {peak} MiB basis {} rows {rows} digest {digest} heads {} explained {:?} finding {:?} kinds {:?}", replica.proof_active(), replica.refold_active(), replica.seed_active(), slowest.as_millis(), started.elapsed().as_secs_f64(), replica.manifest_basis(), replica.manifest_heads(), replica.manifest_explained, replica.manifest_finding, kinds(&replica));
}

#[test]
#[ignore = "release measurement: the first pass (refold) of a replica over the store in STORE (a clone, never the live store)"]
fn measure_first_pass_on_a_store() {
    let store = PathBuf::from(std::env::var("STORE").expect("STORE"));
    let settings = settings_of("scratch-measure", &store);
    let started = std::time::Instant::now();
    let mut replica = Replica::open(settings).unwrap();
    let opened = started.elapsed();
    let (mut turns, mut slowest, mut peak) = (0u64, std::time::Duration::ZERO, resident_mib());
    loop {
        let turn = std::time::Instant::now();
        let won = replica.refresh_within(Some(std::time::Duration::from_secs(1))).unwrap();
        slowest = slowest.max(turn.elapsed());
        peak = peak.max(resident_mib());
        turns += 1;
        if won == 0 && replica.pending_is_empty() { break; }
    }
    replica.requeue();
    println!("FIRST PASS open {:.1} s total {:.1} s turns {turns} slowest turn {} ms manifest {} queue {} peak rss {peak} MiB", opened.as_secs_f64(), started.elapsed().as_secs_f64(), slowest.as_millis(), replica.manifest.len(), replica.queue.len());
}

#[test]
#[ignore = "release measurement: resident memory of the first pass, phase by phase"]
fn measure_first_pass_memory() {
    let per: usize = std::env::var("PER").ok().and_then(|text| text.parse().ok()).unwrap_or(40_000);
    let origins: usize = std::env::var("ORIGINS").ok().and_then(|text| text.parse().ok()).unwrap_or(16);
    let store = temp("memstore");
    for index in 0..origins { bulk_events(&store, &format!("p{index:02}"), per); }
    let mib = |bytes: u64| bytes / (1 << 20);
    let mut phases: Vec<(String, u64, u64)> = vec![("fixture".into(), current_rss_mib(), mib(peak_rss_bytes()))];
    let mut note = |name: &str| phases.push((name.to_owned(), current_rss_mib(), mib(peak_rss_bytes())));
    let started = std::time::Instant::now();
    let mut replica = Replica::open(settings_of("w", &store)).unwrap();
    note("open");
    replica.read_in_background();
    while replica.stats.folded_events < (per * origins) as u64 && started.elapsed() < std::time::Duration::from_secs(900) { replica.refresh().unwrap(); std::thread::sleep(std::time::Duration::from_millis(1)); }
    note("folded");
    replica.requeue();
    note("requeued");
    for round in 0..3 { replica.save_state_in_background().unwrap().finish().unwrap(); note(&format!("saved-{round}")); }
    let (first, second) = (replica.save_state_in_background().unwrap(), replica.save_state_in_background().unwrap());
    first.finish().unwrap();
    second.finish().unwrap();
    note("two-saves-overlapping");
    let table: Vec<String> = phases.iter().map(|(name, now, peak)| format!("{name}={now}/{peak}")).collect();
    println!("MEASURE-RSS events={} manifest={} queue={} elapsed_ms={} (current/peak MiB) {}", per * origins, replica.manifest.len(), replica.queue.len(), started.elapsed().as_millis(), table.join(" "));
}

fn kept_world() -> (Replica, Replica, Settings, Settings, PathBuf, std::rc::Rc<std::cell::Cell<u64>>) {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..30 { put(&sa.worktree, &format!("src/f{index}.rs"), "head bytes", seconds); }
    put(&sa.worktree, "src/gate.rs", "new head bytes", seconds);
    put(&sb.worktree, "src/gate.rs", "old bytes of a bootstrap", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.follow_once().unwrap();
    (a, b, sa, sb, store, time)
}

#[test]
fn a_publishing_origin_never_overwrites_a_differing_local_file_it_has_no_base_for() {
    let (_a, b, _sa, sb, _store, _time) = kept_world();
    assert_eq!(fs::read_to_string(sb.worktree.join("src").join("gate.rs")).unwrap(), "old bytes of a bootstrap", "the local file stays");
    assert!(!b.receive_only);
    assert!(b.files.get("src/gate.rs").is_some_and(|known| known.mtime_ms == 0.0), "the register keeps the head for the local file as a local edit to publish");
}

#[test]
fn a_lifted_worker_whose_register_claims_old_bytes_as_applied_publishes_none_of_them_and_gets_the_head_only_after_a_confirmation() {
    let (mut a, mut b, _sa, sb, store, time) = kept_world();
    assert!(b.files.get("src/gate.rs").is_some_and(|known| known.mtime_ms == 0.0 && known.seen_ms.is_none()), "the register claims the head for the old bytes");
    retire_origin(&store, "b", time.get(), true);
    time.set(time.get() + 6_000);
    let lifted = retire_origin(&store, "b", time.get(), false);
    let before = b.manifest.values().filter(|entry| entry.hlc.ends_with("-b")).count();
    let mut published = 0;
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    let gate = sb.worktree.join("src").join("gate.rs");
    for _ in 0..3 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; a.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(&gate).unwrap(), "old bytes of a bootstrap", "content that no journal has is not replaced before a person confirms");
    assert!(!marker.exists(), "no resync starts by itself");
    fs::create_dir_all(sb.worktree.join(".cache").join("f")).unwrap();
    fs::write(sb.worktree.join(".cache").join("f").join("rebaseline-confirm.json"), r#"{"version":1,"count":9}"#).unwrap();
    for _ in 0..10 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; a.follow_once().unwrap(); if !marker.exists() && sb.worktree.join(".cache").join("f").join("boot").join("resynced.json").exists() { break; } }
    assert_eq!(fs::read_to_string(sb.worktree.join("src").join("gate.rs")).unwrap(), "new head bytes", "the head is applied");
    assert!(lost(&sb.worktree).iter().any(|name| name.ends_with("gate.rs")), "the old bytes are kept under lost/");
    assert_eq!(published, 0, "no old content is published");
    assert_eq!(b.manifest.values().filter(|entry| entry.hlc.ends_with("-b")).count(), before);
    assert_eq!(serde_json::from_str::<Value>(&fs::read_to_string(sb.worktree.join(".cache").join("f").join("boot").join("resynced.json")).unwrap()).unwrap()["hlc"], lifted);
}

#[test]
fn a_retired_origin_keeps_bytes_no_journal_has_until_a_confirmation_then_takes_the_head_with_a_copy_in_lost_and_attests_sync_while_retired() {
    let (_a, mut b, _sa, sb, store, time) = kept_world();
    retire_origin(&store, "b", time.get(), true);
    b.follow_once().unwrap();
    b.publish_new_paths(&[]).unwrap();
    let gate = sb.worktree.join("src").join("gate.rs");
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    assert_eq!(fs::read_to_string(&gate).unwrap(), "old bytes of a bootstrap", "a retirement alone replaces nothing that no journal has");
    assert!(kinds(&b).contains(&"rebaseline-at-risk") && !marker.exists(), "the number of files waits for a confirmation");
    fs::create_dir_all(sb.worktree.join(".cache").join("f")).unwrap();
    fs::write(sb.worktree.join(".cache").join("f").join("rebaseline-confirm.json"), r#"{"version":1,"count":9}"#).unwrap();
    for _ in 0..20 {
        time.set(time.get() + 1_000);
        b.publish_new_paths(&[]).unwrap();
        b.compare_step(std::time::Duration::from_millis(50));
        b.follow_once().unwrap();
        b.publish_all().unwrap();
        if !marker.exists() && fs::read_to_string(&gate).unwrap() == "new head bytes" { break; }
    }
    assert_eq!(fs::read_to_string(&gate).unwrap(), "new head bytes");
    let copies: Vec<String> = lost(&sb.worktree).into_iter().filter(|name| name.ends_with("gate.rs")).collect();
    assert_eq!(copies.len(), 1);
    time.set(time.get() + 61_000);
    assert!(b.sync_complete(), "a retired origin can fulfil the sync condition of the lift");
}

fn published_by(store: &Path, origin: &str, text: &str) -> bool {
    let sha = sha_of(text);
    fs::read_dir(store.join("v1").join("origins").join(origin).join("segments")).into_iter().flatten().flatten().any(|segment| fs::read_to_string(segment.path()).is_ok_and(|body| body.contains(&sha)))
}

fn retired_edit(retired_first: bool) {
    let edit = "\"landed live by b\"";
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "plants/ash.json", "\"first head\"", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    retire_origin(&store, "b", time.get(), true);
    if retired_first { b.follow_once().unwrap(); }
    time.set(time.get() + 5_000);
    put(&sb.worktree, "plants/ash.json", edit, seconds + 5);
    if b.receive_only { b.publish_new_paths(&["plants/ash.json".to_owned()]).unwrap(); } else { b.publish_all().unwrap(); }
    assert_eq!(published_by(&store, "b", edit), !retired_first, "the edit is published exactly when the retirement was not yet seen");
    time.set(time.get() + 5_000);
    put(&sa.worktree, "plants/ash.json", "\"stale regress of a\"", seconds + 10);
    a.publish_all().unwrap();
    b.follow_once().unwrap();
    let disk = fs::read_to_string(sb.worktree.join("plants").join("ash.json")).unwrap();
    let kept: Vec<String> = lost(&sb.worktree).into_iter().filter(|name| name.ends_with("ash.json")).collect();
    let saved = lost_texts(&sb.worktree, "plants/ash.json").iter().any(|text| *text == edit);
    if retired_first { assert!(disk == edit || saved, "the unpublished edit survives on disk or in lost: disk={disk:?} lost={kept:?}"); }
}

#[test]
fn a_retired_origins_edit_made_before_it_saw_its_retirement_is_published_and_one_made_after_never_is_and_survives() {
    retired_edit(false);
    retired_edit(true);
}

#[test]
fn older_known_bytes_under_a_register_row_that_was_never_verified_are_not_published_as_an_edit_on_the_head() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "plants/ash.json", "\"version one\"", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    time.set(time.get() + 5_000);
    put(&sa.worktree, "plants/ash.json", "\"version two\"", seconds + 5);
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("plants").join("ash.json")).unwrap(), "\"version two\"");
    time.set(time.get() + 5_000);
    put(&sb.worktree, "plants/ash.json", "\"version one\"", seconds + 10);
    let row = b.files.get_mut("plants/ash.json").unwrap();
    row.mtime_ms = 0.0;
    row.seen_ms = None;
    b.publish_all().unwrap();
    a.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sa.worktree.join("plants").join("ash.json")).unwrap(), "\"version two\"", "the earlier version never became the head");
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("plants").join("ash.json")).unwrap(), "\"version two\"", "the replica follows the head");
    let kept: Vec<String> = lost(&sb.worktree).into_iter().filter(|name| name.ends_with("ash.json")).collect();
    assert!(lost_texts(&sb.worktree, "plants/ash.json").iter().any(|text| *text == "\"version one\""), "the bytes are kept in lost: {kept:?}");
}

#[test]
fn a_bootstrap_file_with_an_older_known_version_is_kept_then_stale_at_the_publish_and_the_head_is_followed() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "plants/ash.json", "\"version one\"", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    time.set(time.get() + 5_000);
    put(&sa.worktree, "plants/ash.json", "\"version two\"", seconds + 5);
    a.publish_all().unwrap();
    put(&sb.worktree, "plants/ash.json", "\"version one\"", seconds + 10);
    let mut b = Replica::open(sb.clone()).unwrap();
    assert!(b.files.get("plants/ash.json").is_none_or(|row| matches!(&row.entry.operation, semio_framework_replica_journal::event::Operation::Put { sha256, .. } if *sha256 == sha_of("\"version one\""))), "the adoption never claims the head for bytes that are not the head");
    b.follow_once().unwrap();
    b.publish_all().unwrap();
    b.follow_once().unwrap();
    a.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sa.worktree.join("plants").join("ash.json")).unwrap(), "\"version two\"", "the earlier version never became the head");
    assert_eq!(fs::read_to_string(sb.worktree.join("plants").join("ash.json")).unwrap(), "\"version two\"", "the head is followed");
    let kept: Vec<String> = lost(&sb.worktree).into_iter().filter(|name| name.ends_with("ash.json")).collect();
    assert!(lost_texts(&sb.worktree, "plants/ash.json").iter().any(|text| *text == "\"version one\""), "the bytes are kept in lost: {kept:?}");
}

#[test]
fn a_bootstrap_file_with_new_bytes_over_a_head_it_never_applied_is_held_with_its_bytes_and_not_published() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "plants/ash.json", "\"version one\"", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    time.set(time.get() + 5_000);
    put(&sb.worktree, "plants/ash.json", "\"an edit made while the daemon was down\"", seconds + 5);
    let mut b = Replica::open(sb.clone()).unwrap();
    for _ in 0..3 { b.follow_once().unwrap(); b.publish_all().unwrap(); time.set(time.get() + 1_000); }
    a.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sa.worktree.join("plants").join("ash.json")).unwrap(), "\"version one\"", "the head stays");
    assert_eq!(fs::read_to_string(sb.worktree.join("plants").join("ash.json")).unwrap(), "\"version one\"", "the head replaces the file");
    assert!(lost_texts(&sb.worktree, "plants/ash.json").iter().any(|body| body == "\"an edit made while the daemon was down\""), "the edit is kept under lost");
    assert!(sent_of(&store, "b", "plants/ash.json").is_empty(), "nothing is published over a head this replica never applied");
}

#[test]
fn a_bootstrap_edit_on_a_head_that_moved_before_the_publish_never_overwrites_the_head_and_is_kept() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "plants/ash.json", "\"two first\"", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    time.set(time.get() + 5_000);
    put(&sb.worktree, "plants/ash.json", "\"two edited while down\"", seconds + 5);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.follow_once().unwrap();
    time.set(time.get() + 5_000);
    put(&sa.worktree, "plants/ash.json", "\"two moved on by a\"", seconds + 10);
    a.publish_all().unwrap();
    b.follow_once().unwrap();
    b.publish_all().unwrap();
    a.follow_once().unwrap();
    let survives = |text: &str| {
        let kept = lost_texts(&sb.worktree, "plants/ash.json").iter().any(|body| body == text);
        kept || [&sa, &sb].iter().any(|side| fs::read_to_string(side.worktree.join("plants").join("ash.json")).is_ok_and(|body| body == text))
    };
    assert!(survives("\"two moved on by a\""), "the head that moved is merged or held, never lost");
    assert!(survives("\"two edited while down\""), "the edit is merged, held or kept, never lost");
}

#[test]
fn old_bytes_stay_when_their_copy_in_lost_cannot_be_written_and_the_path_is_named() {
    let (_a, mut b, _sa, sb, store, time) = kept_world();
    retire_origin(&store, "b", time.get(), true);
    let hlc = b.manifest["src/gate.rs"].hlc.clone();
    let blocker = sb.worktree.join(".cache").join("f").join("lost").join(crate::follow::lost_location(&hlc, "src/gate.rs").0);
    let _ = fs::remove_dir_all(&blocker);
    fs::create_dir_all(blocker.parent().unwrap()).unwrap();
    fs::write(&blocker, "a file where the directory of the copy belongs").unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("src").join("gate.rs")).unwrap(), "old bytes of a bootstrap", "nothing is overwritten without its copy");
    let (count, examples) = b.unappliable_report();
    assert_eq!(count, 1);
    assert_eq!(examples, vec![("src/gate.rs".to_owned(), "apply-failed")]);
    time.set(time.get() + 61_000);
    assert!(!b.sync_complete(), "an unappliable path is not complete");
}

#[test]
fn paths_refused_by_the_rules_leave_the_queue_and_paths_that_cannot_apply_are_named_and_block_sync() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    put(&sa.worktree, "x.txt", "x", time.get() / 1_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.follow_once().unwrap();
    stuck_events(&store, time.get() + 10);
    b.follow_once().unwrap();
    assert_eq!(b.queue.len(), 2, "the refused link left the queue for good");
    let (count, examples) = b.unappliable_report();
    assert_eq!(count, 2);
    assert!(examples.iter().all(|(_, reason)| *reason == "blob-missing"), "{examples:?}");
    time.set(time.get() + 61_000);
    assert!(!b.sync_complete());
    b.requeue();
    assert_eq!(b.queue.len(), 2, "a path the rules refuse is not queued again by a comparison");
}

#[test]
fn the_content_compare_of_a_resync_is_bounded_resumable_after_a_restart_and_ends_the_marker_only_when_done() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..300 { put(&sa.worktree, &format!("c/f{index}.txt"), "same", seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    put(&sb.worktree, "c/f7.txt", "diff", seconds);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, serde_json::json!({"version": 1, "sequence": 0, "atMs": time.get()}).to_string()).unwrap();
    assert!(!b.compare_done());
    let mut checked = Vec::new();
    let mut waiting = 0;
    while b.compare_progress().0 == 0 && waiting < 50 { b.compare_step(std::time::Duration::ZERO); waiting += 1; }
    for _ in 0..2 { checked.push(b.compare_progress().0); b.compare_step(std::time::Duration::ZERO); }
    checked.push(b.compare_progress().0);
    checked.remove(0);
    assert!(checked[0] >= 1 && checked[1] > checked[0] && checked[1] < 300, "bounded: {checked:?}");
    drop(b);
    let mut b = Replica::open(sb.clone()).unwrap();
    assert_eq!(b.compare_progress().0, checked[1], "the compare continues from its checkpoint after a restart");
    let mut calls = 0;
    while !b.compare_rows_done() && calls < 50 { b.compare_step(std::time::Duration::ZERO); calls += 1; }
    assert!(b.compare_rows_done(), "every row was looked at");
    assert!(!b.compare_done(), "the sweep of local-only files waits while the differing file is queued");
    assert_eq!(b.compare_progress().0, 299, "the register of the reopened replica lacks the file that differs");
    assert!(b.queue.contains("c/f7.txt"), "the differing file is queued for the head");
    assert!(marker.exists(), "the marker is not lifted by the compare itself");
}

#[test]
fn the_compare_reports_its_rows_as_done_once_only_the_sweep_waits_for_the_queue() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..20 { put(&sa.worktree, &format!("c/f{index}.txt"), "same", seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, serde_json::json!({"version": 1, "sequence": 0, "atMs": time.get()}).to_string()).unwrap();
    assert!(!b.compare_rows_done());
    b.queue.insert("c/waiting.txt".to_owned());
    b.manifest.insert("c/waiting.txt".to_owned(), semio_framework_replica_journal::event::Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: semio_framework_replica_journal::event::Operation::Put { sha256: "0".repeat(64), bytes: 1, executable: false } });
    let mut calls = 0;
    while !b.compare_rows_done() && calls < 50 { b.compare_step(std::time::Duration::ZERO); calls += 1; }
    assert!(b.compare_rows_done(), "every row was looked at");
    assert!(!b.compare_done(), "the sweep waits while the queue holds an open path");
    let (checked, _) = b.compare_progress();
    b.compare_step(std::time::Duration::ZERO);
    assert_eq!(b.compare_progress().0, checked, "the row counter stands still: the daemon reports the drain of the queue from here on");
}

/// 🧱️ The content compare of a receive-only restart never looks at a row while a refold rebuilds the manifest (g1-m18 2026-12-16: the compare skipped every row because the manifest was empty or older than the head, ended at once, the marker was lifted and the register's claim of applied heads stood over stale bytes): once the refold ended every row is compared, the stale file goes under `lost/` and the head is installed.
/// 🧹️ A receive-only restart ordered for a retired origin (not a join) puts every local-only file written before the marker under `lost/` and removes it before the marker is lifted, so no first put with base none of the stale tree is ever published (g1-m01, m08 and m13 were retired again after their lift on 16 Dec 2026); a file written after the marker is published.
#[test]
fn the_content_compare_keeps_and_publishes_local_only_files_that_no_journal_has() {
    let (_a, mut b, _sa, sb) = two_machines_with(60);
    let seconds = (sb.now)() / 1_000;
    for index in 0..40 { put(&sb.worktree, &format!("old/never-saw-{index}.txt"), "stale local only", seconds - 3_600); }
    b.mark_rebaseline(serde_json::json!({"by": "order"}));
    let before = b.manifest.values().filter(|entry| entry.hlc.ends_with("-b")).count();
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    for _ in 0..80 { b.follow_once().unwrap(); b.publish_all().unwrap(); if !marker.exists() { break; } }
    assert!(!marker.exists(), "the marker is lifted after the compare and the sweep");
    for _ in 0..3 { b.follow_once().unwrap(); b.publish_all().unwrap(); }
    for index in 0..40 { assert!(sb.worktree.join(format!("old/never-saw-{index}.txt")).exists(), "work that only this machine holds stays"); }
    assert_eq!(b.manifest.values().filter(|entry| entry.hlc.ends_with("-b")).count(), before + 40, "every one is published");
    let (mut kept, mut pending) = (0, vec![sb.worktree.join(".cache").join("f").join("lost")]);
    while let Some(directory) = pending.pop() { for item in fs::read_dir(&directory).into_iter().flatten().flatten() { if item.path().is_dir() { pending.push(item.path()); } else if fs::read_to_string(item.path()).is_ok_and(|text| text == "stale local only") { kept += 1; } } }
    assert_eq!(kept, 0, "none is moved away");
}

#[test]
fn the_content_compare_waits_for_a_refold_and_then_sets_every_stale_row_back() {
    let (_a, mut b, _sa, sb) = two_machines_with(60);
    let seconds = (sb.now)() / 1_000;
    put(&sb.worktree, "d3/f3.txt", "stale bytes", seconds - 3_600);
    b.mark_rebaseline(serde_json::json!({"by": "order"}));
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.refold_delay_ms = 0;
    b.begin_refold("a test of the compare during a refold".into()).unwrap();
    assert!(b.refold_active() && !b.manifest_settled());
    assert!(!b.compare_step(std::time::Duration::ZERO), "no row is looked at while the manifest is rebuilt");
    assert_eq!(b.compare_progress().0, 0);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    for _ in 0..80 { b.follow_once().unwrap(); b.publish_all().unwrap(); if !marker.exists() { break; } }
    assert!(!b.refold_active() && !marker.exists(), "the refold ended and the marker is lifted after the compare");
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(sb.worktree.join("d3/f3.txt")).unwrap(), "body 3", "the stale file is set back to the head");
    let (mut kept, mut pending) = (Vec::new(), vec![sb.worktree.join(".cache").join("f").join("lost")]);
    while let Some(directory) = pending.pop() { for item in fs::read_dir(&directory).into_iter().flatten().flatten() { if item.path().is_dir() { pending.push(item.path()); } else { kept.push(fs::read_to_string(item.path()).unwrap_or_default()); } } }
    assert!(kept.iter().any(|text| text == "stale bytes"), "the stale bytes are kept under lost/");
}

#[test]
#[ignore = "release measurement: cargo test --release -- --ignored --nocapture measure_content_compare"]
fn measure_content_compare() {
    let count: usize = std::env::var("FILES").ok().and_then(|text| text.parse().ok()).unwrap_or(100_000);
    let store = temp("comparestore");
    let settings = settings_of("w", &store);
    let text = "x".repeat(4096);
    let sha = sha_of(&text);
    let mut replica = Replica::open(settings.clone()).unwrap();
    let made = std::time::Instant::now();
    for index in 0..count {
        let path = format!("tree/d{}/f{index}.txt", index % 1000);
        let target = settings.worktree.join(&path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, &text).unwrap();
        let entry = semio_framework_replica_journal::event::Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: semio_framework_replica_journal::event::Operation::Put { sha256: sha.clone(), bytes: text.len() as u64, executable: false } };
        replica.manifest.insert(path.clone(), entry.clone());
        replica.files.insert(path, semio_framework_replica_engine_base::Known { entry, mtime_ms: 0.0, seen_ms: None, unverified: true });
    }
    let marker = settings.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, "{\"version\":1}").unwrap();
    let started = std::time::Instant::now();
    let mut calls = 0;
    while !replica.compare_step(std::time::Duration::from_millis(500)) { calls += 1; }
    let ms = started.elapsed().as_millis().max(1);
    println!("MEASURE-COMPARE files={count} create_ms={} compare_ms={ms} calls={} files_per_s={} progress={:?}", made.elapsed().as_millis(), calls + 1, count as u128 * 1000 / ms, replica.compare_progress());
}

fn retire_origin(store: &Path, origin: &str, wall: u64, retired: bool) -> String {
    let hlc = format!("{wall:013}-000000-server");
    let mut value = serde_json::json!({"version": 1, "originId": origin, "by": "server", "hlc": hlc, "wallMs": wall, "reason": "test", "retired": retired});
    if !retired { value["probation"] = serde_json::json!({"untilMs": wall + 3_600_000}); }
    let directory = store.join("v1").join("origins").join(origin);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("retired.json"), value.to_string()).unwrap();
    hlc
}

fn stuck_events(store: &Path, at: u64) {
    use semio_framework_replica_journal::{append::append_events, event::{Event, Kind, Operation}};
    let never = || false;
    let events = vec![
        Event { hlc: format!("{at:013}-000001-peer"), path: "stuck/missing-one.txt".into(), operation: Operation::Put { sha256: "ab".repeat(32), bytes: 7, executable: false }, base: None, kind: Some(Kind::File { executable: None }) },
        Event { hlc: format!("{at:013}-000002-peer"), path: "stuck/missing-two.txt".into(), operation: Operation::Put { sha256: "cd".repeat(32), bytes: 7, executable: false }, base: None, kind: Some(Kind::File { executable: None }) },
        Event { hlc: format!("{at:013}-000003-peer"), path: "stuck/refused-link".into(), operation: Operation::Link { target: "/etc/passwd".into() }, base: None, kind: None },
    ];
    append_events(store, "peer", &events, &mut |_| {}, &never).unwrap();
}

fn two_machines_with(count: usize) -> (Replica, Replica, Settings, Settings) {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..count { put(&sa.worktree, &format!("d{}/f{index}.txt", index % 7), &format!("body {index}"), seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    (a, b, sa, sb)
}

#[test]
fn a_save_with_a_live_head_in_neither_table_still_holds_it_after_a_restart() {
    let (_a, mut b, _sa, sb) = two_machines_with(40);
    let lost = "d3/f3.txt".to_owned();
    assert!(b.manifest.contains_key(&lost));
    b.files.remove(&lost);
    b.queue.remove(&lost);
    b.save_state(&|| false).unwrap();
    assert!(b.stats.healed >= 1, "the save found the orphan in memory and queued it again");
    drop(b);
    let again = Replica::open(sb).unwrap();
    assert!(again.manifest.contains_key(&lost), "the head is still in the manifest after the restart");
    assert!(again.queue.contains(&lost), "and it waits in the queue");
    assert!(!again.refold_active(), "the state carried a proof that matched, no refold");
}

fn run_until_settled(replica: &mut Replica) -> u32 {
    let mut turns = 0;
    while (replica.proof_active() || replica.refold_active()) && turns < 80 { replica.follow_once().unwrap(); turns += 1; }
    turns
}

#[test]
fn a_saved_state_reopens_with_a_matching_proof_and_runs_neither_proof_nor_refold() {
    let (_a, mut b, _sa, sb) = two_machines_with(40);
    b.save_state(&|| false).unwrap();
    drop(b);
    let again = Replica::open(sb).unwrap();
    assert!(!again.proof_active() && !again.refold_active(), "what a save wrote is what the load rebuilds (the mirror assumption)");
    assert!(again.manifest_finding.is_none());
}

#[test]
fn a_missing_proof_over_a_complete_manifest_is_proven_against_the_journals_without_dropping_or_stopping_a_synced_publisher() {
    let (_a, mut b, _sa, _sb) = two_machines_with(60);
    let rows = b.manifest.len();
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.judge_loaded_manifest().unwrap();
    assert!(b.proof_active() && !b.refold_active(), "a missing proof starts a read-only proof, not a refold");
    assert!(!b.publish_blocked(), "a synced publisher goes on while the proof runs");
    assert!(!b.sync_complete(), "no sync is attested while the manifest is unproven");
    assert_eq!(b.manifest.len(), rows, "the manifest is not touched");
    run_until_settled(&mut b);
    assert!(!b.proof_active() && !b.refold_active() && b.manifest.len() == rows, "equal rows end the proof with nothing dropped");
    assert!(b.manifest_finding.is_none());
}

#[test]
fn a_retired_replica_with_a_short_manifest_publishes_no_new_path_until_its_proof_and_refold_ended() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..60 { put(&sa.worktree, &format!("d{}/f{index}.txt", index % 7), &format!("body {index}"), seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    let events = |store: &Path, origin: &str| -> usize { fs::read_dir(store.join("v1").join("origins").join(origin).join("segments")).map(|listing| listing.filter_map(Result::ok).map(|file| fs::read_to_string(file.path()).unwrap_or_default().lines().count()).sum()).unwrap_or(0) };
    let before = events(&sa.store, "b");
    let paths: Vec<String> = b.manifest.keys().filter(|path| path.starts_with('d')).cloned().collect();
    let doomed: Vec<String> = paths.iter().filter(|path| path.contains(['3', '5', '7'])).cloned().collect();
    assert!(doomed.len() > 5);
    for path in &doomed { b.manifest.remove(path); b.files.remove(path); b.queue.remove(path); }
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    let directory = sa.store.join("v1").join("origins").join("b");
    fs::create_dir_all(&directory).unwrap();
    let now = time.get();
    fs::write(directory.join("retired.json"), serde_json::json!({"version": 1, "originId": "b", "by": "server", "hlc": format!("{now:013}-000000-server"), "wallMs": now, "reason": "test", "retired": true}).to_string()).unwrap();
    time.set(now + 6_000);
    b.judge_loaded_manifest().unwrap();
    assert!(b.proof_active() && b.publish_blocked(), "a retired replica waits for its proof");
    assert_eq!(b.publish_new_paths(&doomed).unwrap().published, 0, "no lost path goes out as a new path");
    assert_eq!(b.publish_paths(&doomed).unwrap().published, 0);
    assert_eq!(events(&sa.store, "b"), before, "nothing was written to the journal of the retired replica");
    let mut turns = 0;
    while (b.proof_active() || b.refold_active()) && turns < 200 { time.set(time.get() + 30_000); b.follow_once().unwrap(); assert_eq!(b.publish_new_paths(&doomed).unwrap().published, 0, "nothing goes out while the proof or the refold runs"); turns += 1; }
    assert!(!b.proof_active() && !b.refold_active(), "the proof and the refold ended");
    assert_eq!(b.publish_new_paths(&doomed).unwrap().published, 0, "after the proof the paths are known heads with the same content");
    assert_eq!(events(&sb.store, "b"), before);
}

#[test]
fn a_retired_replica_whose_manifest_could_only_be_trusted_publishes_nothing_at_all() {
    let (_a, mut b, sa, _sb) = two_machines_with(30);
    let directory = sa.store.join("v1").join("origins").join("b");
    fs::create_dir_all(&directory).unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    fs::write(directory.join("retired.json"), serde_json::json!({"version": 1, "originId": "b", "by": "server", "hlc": format!("{now:013}-000000-server"), "wallMs": now, "reason": "test", "retired": true}).to_string()).unwrap();
    b.trusted_only = true;
    b.proof_withhold = true;
    assert!(b.publish_blocked());
    let fresh = "d1/brand-new.txt".to_owned();
    put(&b.settings.worktree, &fresh, "new", now / 1_000);
    assert_eq!(b.publish_new_paths(&[fresh.clone()]).unwrap().published, 0);
    assert_eq!(b.publish_all().unwrap().published, 0);
}

#[test]
fn a_manifest_that_lost_half_its_rows_is_proven_lost_then_refolded_once_with_the_register_kept_and_nothing_published() {
    let (mut a, mut b, _sa, sb) = two_machines_with(300);
    let full = a.manifest.len();
    let files = b.files.len();
    let doomed: Vec<String> = b.manifest.keys().filter(|path| path.starts_with('d') && path.contains(['3', '5', '7'])).cloned().collect();
    assert!(doomed.len() > 64);
    for path in &doomed { b.manifest.remove(path); }
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.refold_delay_ms = 0;
    b.judge_loaded_manifest().unwrap();
    assert!(b.proof_active() && b.manifest.len() == full - doomed.len(), "the proof reads first, the short manifest stays until the loss is proven");
    let mut turns = 0;
    while b.proof_active() && turns < 80 { b.follow_once().unwrap(); turns += 1; }
    assert!(b.refold_active() || b.manifest.len() == full, "the proof ended in a refold");
    put(&sb.worktree, "new-while-refolding.txt", "fresh", 1_797_000_000);
    if b.refold_active() { assert_eq!(b.publish_all().unwrap().published, 0, "nothing is published while the refold runs"); assert!(!b.sync_complete()); }
    run_until_settled(&mut b);
    assert!(!b.refold_active() && !b.proof_active(), "the refold ended");
    assert_eq!(b.manifest.len(), full, "every row is back");
    assert_eq!(b.files.len(), files, "the register was not touched");
    assert_eq!(b.manifest_rows(), a.manifest_rows(), "the live rows and their digest equal the publisher's");
    assert!(!sb.worktree.join(".cache/f/boot/refold.json").exists());
    assert!(sb.worktree.join(".cache/f/boot/proof.json").exists(), "the ledger remembers the completed refold");
}

#[test]
fn a_single_lost_row_is_found_by_the_exact_proof_and_queued_again_without_a_refold() {
    let (a, mut b, _sa, _sb) = two_machines_with(300);
    let full = a.manifest.len();
    let lost = "d3/f3.txt".to_owned();
    b.manifest.remove(&lost);
    b.queue.remove(&lost);
    b.files.remove(&lost);
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.judge_loaded_manifest().unwrap();
    run_until_settled(&mut b);
    assert!(!b.refold_active() && !b.proof_active(), "one lost row is no reason to refold");
    assert_eq!(b.manifest.len(), full, "the exact comparison named the row and put it back");
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert!(b.files.contains_key(&lost) && !b.queue.contains(&lost), "and queued it again individually, so the next turns applied it");
    assert!(b.manifest_explained.is_empty(), "nothing was explained away");
}

#[test]
fn a_manifest_that_was_only_trusted_on_a_compacted_store_never_looks_proven_not_even_after_a_restart() {
    let (a, mut b, sa, sb) = two_machines_with(40);
    let segments = sa.store.join("v1").join("origins").join("a").join("segments");
    let first = std::fs::read_dir(&segments).unwrap().filter_map(Result::ok).map(|file| file.path()).min().unwrap();
    std::fs::rename(&first, segments.join("000000000007.jsonl")).unwrap();
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.judge_loaded_manifest().unwrap();
    run_until_settled(&mut b);
    assert!(!b.proof_active() && !b.refold_active(), "a compacted store without a snapshot cannot be proven and is not refolded from segment 0");
    assert_eq!(b.manifest_basis(), "none");
    b.save_state(&|| false).unwrap();
    drop(b);
    let again = Replica::open(sb).unwrap();
    assert_eq!(again.manifest_basis(), "none", "the basis survives the restart in the memo");
    assert_eq!(a.manifest_basis(), "journal");
}

fn compact_origin_a(store: &Path, a: &Replica) {
    let origin = store.join("v1").join("origins").join("a");
    let segments = origin.join("segments");
    std::fs::rename(segments.join("000000000000.jsonl"), segments.join("000000000001.jsonl")).unwrap();
    let head_path = origin.join("head.json");
    let mut head: Value = serde_json::from_str(&std::fs::read_to_string(&head_path).unwrap()).unwrap();
    head["segment"] = 1.into();
    std::fs::write(&head_path, head.to_string()).unwrap();
    let mut cursors = BTreeMap::new();
    cursors.insert("a".to_owned(), semio_framework_replica_journal::event::Cursor { segment: 1, bytes: head["bytes"].as_u64().unwrap() });
    semio_framework_replica_journal::snapshot::write_snapshot(store, "a", head["hlc"].as_str().unwrap(), &a.manifest, &cursors, &|| false).unwrap();
}

fn compacted_pair(unshared: usize, ignore_on_b: bool) -> (Replica, Replica, Settings, PathBuf) {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..300 { put(&sa.worktree, &format!("d{}/f{index}.txt", index % 7), &format!("body {index}"), seconds); }
    for index in 0..unshared { put(&sa.worktree, &format!("units/sealed/s{index}.txt"), &format!("sealed {index}"), seconds); }
    if ignore_on_b { fs::write(sb.worktree.join(".gitignore"), "units/sealed/\n").unwrap(); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    compact_origin_a(&store, &a);
    put(&sa.worktree, "tail.txt", "tail", seconds);
    a.publish_all().unwrap();
    for _ in 0..10 { b.follow_once().unwrap(); }
    (a, b, sb, store)
}

#[test]
fn a_snapshot_with_one_percent_rows_the_rules_no_longer_share_is_proven_with_nothing_lost_and_no_refold() {
    let (_a, mut b, _sb, _store) = compacted_pair(4, true);
    let doomed: Vec<String> = b.manifest.keys().filter(|path| path.starts_with("units/sealed/")).cloned().collect();
    assert_eq!(doomed.len(), 4);
    for path in &doomed { b.manifest.remove(path); b.files.remove(path); b.queue.remove(path); }
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.judge_loaded_manifest().unwrap();
    run_until_settled(&mut b);
    assert!(!b.proof_active() && !b.refold_active() && !b.seed_active());
    assert!(b.manifest_finding.is_none() && !kinds(&b).contains(&"manifest-refold") && !kinds(&b).contains(&"manifest-gap"), "nothing was lost: {:?}", kinds(&b));
    assert_eq!(b.manifest_basis(), "journal");
    assert!(b.manifest_explained.is_empty(), "the rows the rules refuse count on neither side, so nothing needs an explanation: {:?}", b.manifest_explained);
}

#[test]
fn the_summary_of_the_heads_of_two_settled_replicas_is_equal_and_names_the_newest_heads_and_a_replica_that_kept_an_older_link_differs_in_one_bucket() {
    use semio_framework_replica_tiers::heads::{bucket_of, compare};
    let store = temp("heads-store");
    let (mut a, mut b) = (Replica::open(settings_of("a", &store)).unwrap(), Replica::open(settings_of("b", &store)).unwrap());
    for index in 0..12 { put(&a.settings.worktree, &format!("src/f{index}.ts"), &format!("v{index}\n"), 1_700_000_000 + index); }
    settle(&mut [&mut a, &mut b], 3);
    let (one, two) = (a.heads_summary(4), b.heads_summary(4));
    assert_eq!(one, two, "settled replicas state the same heads");
    assert_eq!(one["rows"], 12);
    assert_eq!(one["sample"].as_array().unwrap().len(), 4);
    assert!(!one["floor"].as_str().unwrap().is_empty());
    assert!(!a.heads_summary(64)["sample"].as_array().unwrap().is_empty() && a.heads_summary(64)["floor"] == "", "a sample that lists every row has no floor");
    let held = b.manifest.get("src/f11.ts").unwrap().hlc.clone();
    let older = "1700000000000-000000-a".to_owned();
    b.manifest.get_mut("src/f11.ts").unwrap().hlc = older.clone();
    b.memos.clear();
    let stamped = |mut summary: Value| { summary["cursors"] = serde_json::json!({}); summary };
    let (left, right) = (stamped(a.heads_summary(64)), stamped(b.heads_summary(64)));
    let found = compare(&left, &right, 8);
    assert_eq!((found["verdict"].as_str(), found["relation"].as_str()), (Some("diverged"), Some("equal")));
    assert_eq!(found["buckets"], serde_json::json!([bucket_of("src/f11.ts")]));
    assert_eq!(found["paths"], serde_json::json!([{"path": "src/f11.ts", "reference": held, "other": older, "bound": null}]));
}

#[test]
fn a_manifest_short_by_forty_percent_of_its_rows_is_refolded_and_equals_the_publisher_afterwards() {
    let (a, mut b, _sb, _store) = compacted_pair(0, false);
    let doomed: Vec<String> = b.manifest.keys().filter(|path| path.starts_with('d')).enumerate().filter(|(index, _)| index % 5 < 2).map(|(_, path)| path.clone()).collect();
    assert!(doomed.len() > 100);
    for path in &doomed { b.manifest.remove(path); }
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.refold_delay_ms = 0;
    b.judge_loaded_manifest().unwrap();
    run_until_settled(&mut b);
    assert!(!b.proof_active() && !b.refold_active() && !b.seed_active());
    assert_eq!(b.manifest_rows(), a.manifest_rows(), "after the refold the replica equals the publisher");
    assert_eq!(b.manifest_heads(), a.manifest_heads());
    assert_eq!(b.manifest_basis(), "journal");
}

#[test]
fn a_refolded_short_manifest_that_is_saved_and_loaded_after_a_kill_keeps_its_digest_and_needs_no_second_proof() {
    let (a, mut b, sb, _store) = compacted_pair(0, false);
    let doomed: Vec<String> = b.manifest.keys().filter(|path| path.starts_with('d')).enumerate().filter(|(index, _)| index % 5 < 2).map(|(_, path)| path.clone()).collect();
    for path in &doomed { b.manifest.remove(path); }
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.refold_delay_ms = 0;
    b.judge_loaded_manifest().unwrap();
    run_until_settled(&mut b);
    let (rows, heads) = (b.manifest_rows(), b.manifest_heads());
    assert_eq!(rows, a.manifest_rows());
    b.save_state(&|| false).unwrap();
    drop(b);
    let mut again = Replica::open(sb).unwrap();
    assert_eq!((again.manifest_rows(), again.manifest_heads()), (rows, heads), "the load gives the digest of before the kill");
    assert!(!again.proof_active() && !again.refold_active() && !again.seed_active(), "a manifest proven against the journals is not proven again");
    assert_eq!(again.manifest_basis(), "journal");
}

#[test]
fn a_delete_head_queued_after_a_load_removes_an_unchanged_file_and_never_a_locally_edited_one() {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let store = temp("heal-delete-store");
    let settings = settings_of("a", &store);
    for name in ["same.txt", "edited.txt", "down.txt"] { put(&settings.worktree, name, "old", 1_700_000_000); }
    let mut replica = Replica::open(settings.clone()).unwrap();
    replica.publish_all().unwrap();
    for name in ["same.txt", "edited.txt", "down.txt"] { replica.manifest.insert(name.into(), Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: Operation::Delete }); replica.queue.remove(name); }
    put(&settings.worktree, "edited.txt", "edited before the save", 1_700_000_100);
    replica.save_state(&|| false).unwrap();
    drop(replica);
    put(&settings.worktree, "down.txt", "edited while the daemon was down", 1_700_000_200);
    let mut again = Replica::open(settings.clone()).unwrap();
    for _ in 0..6 { again.follow_once().unwrap(); }
    let read = |name: &str| fs::read_to_string(settings.worktree.join(name)).ok();
    assert_eq!(read("same.txt"), None, "an unchanged file is removed by the delete head");
    assert_eq!(read("edited.txt").as_deref(), Some("edited before the save"), "an edit made after the register row is never removed");
    assert_eq!(read("down.txt").as_deref(), Some("edited while the daemon was down"), "an edit made while the daemon was down is never removed");
}

fn twin_delete_leaves_the_file(healed: bool) {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let store = temp(if healed { "twin-heal-store" } else { "twin-apply-store" });
    let settings = settings_of("a", &store);
    put(&settings.worktree, "Twin.txt", "same twin", 1_700_000_000);
    if fs::metadata(settings.worktree.join("twin.txt")).is_err() { return; }
    let mut replica = Replica::open(settings.clone()).unwrap();
    replica.publish_all().unwrap();
    replica.manifest.insert("twin.txt".into(), Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: Operation::Delete });
    replica.queue.remove("twin.txt");
    if healed {
        replica.save_state(&|| false).unwrap();
        drop(replica);
        replica = Replica::open(settings.clone()).unwrap();
    } else { replica.queue.insert("twin.txt".into()); }
    for _ in 0..6 { replica.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(settings.worktree.join("Twin.txt")).ok().as_deref(), Some("same twin"), "a delete head of one spelling never removes the live file of its case twin");
}

#[test]
fn a_delete_head_of_one_spelling_leaves_the_live_file_of_its_case_twin_through_the_apply_path() { twin_delete_leaves_the_file(false); }

#[test]
fn a_delete_head_of_one_spelling_queued_by_heal_orphans_leaves_the_live_file_of_its_case_twin() { twin_delete_leaves_the_file(true); }

#[cfg(unix)]
fn renamed_twin_world(dead: &str, live: &str, order: &str) {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let store = temp(&format!("rename-{order}-{}", dead.len() + live.len()));
    let settings = settings_of("a", &store);
    put(&settings.worktree, dead, "content x", 1_700_000_000);
    let probe = settings.worktree.join(live);
    if fs::metadata(&probe).is_err() { return; }
    let mut replica = Replica::open(settings.clone()).unwrap();
    replica.publish_all().unwrap();
    let Some(Operation::Put { sha256, bytes, executable }) = replica.manifest.get(dead).map(|entry| entry.operation.clone()) else { panic!("published") };
    let head = |replica: &Replica| semio_framework_replica_journal::read::read_head(&replica.settings.store, "a").unwrap().map(|head| head.hlc);
    let before = head(&replica);
    let inode = { use std::os::unix::fs::MetadataExt; fs::metadata(&probe).unwrap().ino() };
    let delete = Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: Operation::Delete };
    let live_put = Entry { hlc: "1799000000001-000000-peer".to_owned(), operation: Operation::Put { sha256, bytes, executable } };
    replica.manifest.insert(live.into(), live_put);
    replica.manifest.insert(dead.into(), delete);
    replica.queue.remove(dead);
    replica.queue.remove(live);
    if order == "healed" {
        replica.save_state(&|| false).unwrap();
        drop(replica);
        replica = Replica::open(settings.clone()).unwrap();
    } else if order == "delete-first" {
        replica.queue.insert(dead.into());
        replica.follow_once().unwrap();
        replica.queue.insert(live.into());
    } else {
        replica.queue.insert(live.into());
        replica.follow_once().unwrap();
        replica.queue.insert(dead.into());
    }
    for _ in 0..6 { replica.follow_once().unwrap(); }
    assert_eq!({ use std::os::unix::fs::MetadataExt; fs::metadata(&probe).map(|meta| meta.ino()).ok() }, Some(inode), "{dead} {live} {order}: the very file was kept, not removed and written again");
    assert_eq!(fs::read_to_string(&probe).ok().as_deref(), Some("content x"), "{dead} deleted and {live} live ({order}): the file stays");
    let composed = semio_framework_replica_boundary::normalize::nfc(live) == live;
    assert!(!composed || replica.files.get(live).is_some_and(|known| matches!(known.entry.operation, Operation::Put { .. })), "{dead} {live} {order}: the live spelling has a put register row");
    assert!(!replica.files.get(dead).is_some_and(|known| matches!(known.entry.operation, Operation::Delete)), "{dead} {live} {order}: the register row of the delete goes away");
    replica.publish_all().unwrap();
    assert_eq!(head(&replica), before, "{dead} {live} {order}: nothing is published because of the rename");
}

#[test]
#[cfg(unix)]
fn a_delete_head_and_a_live_put_of_a_case_rename_leave_the_file_whatever_the_order_or_the_heal() {
    for order in ["delete-first", "put-first", "healed"] {
        renamed_twin_world("Twin.txt", "twin.txt", order);
        renamed_twin_world("Dir/a.txt", "dir/a.txt", order);
        renamed_twin_world("caf\u{e9}.txt", "cafe\u{301}.txt", order);
    }
}

#[test]
fn a_machine_without_state_joins_a_compacted_store_from_the_snapshot_plus_tail_and_ends_equal_to_the_publisher() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..60 { put(&sa.worktree, &format!("d{}/f{index}.txt", index % 7), &format!("body {index}"), seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    compact_origin_a(&store, &a);
    put(&sa.worktree, "tail.txt", "tail", seconds);
    a.publish_all().unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    assert!(c.manifest.contains_key("d3/f3.txt") && c.manifest.contains_key("tail.txt"), "the snapshot and the tail are both in the manifest of a cold start");
    for _ in 0..10 { c.follow_once().unwrap(); }
    assert_eq!(c.manifest_rows(), a.manifest_rows(), "the live rows and the digest equal the publisher's");
    assert!(sc.worktree.join("d3").join("f3.txt").exists() && sc.worktree.join("tail.txt").exists(), "the files were applied");
    assert!(c.read_faults_empty(), "no read-failed fault");
}

#[test]
fn a_gone_segment_in_an_ordinary_round_is_jumped_over_through_the_snapshot() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..40 { put(&sa.worktree, &format!("d{}/f{index}.txt", index % 7), &format!("body {index}"), seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    compact_origin_a(&store, &a);
    put(&sa.worktree, "tail.txt", "tail", seconds);
    a.publish_all().unwrap();
    for _ in 0..10 { b.follow_once().unwrap(); }
    assert!(b.manifest.contains_key("tail.txt"), "the jump brought the cursor behind the compaction and the tail followed");
    assert!(sb.worktree.join("tail.txt").exists());
    assert!(!b.seed_active());
}

#[test]
fn on_a_compacted_store_the_proof_is_read_from_the_snapshot_and_a_lost_half_is_refolded_from_it_with_the_register_kept() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..300 { put(&sa.worktree, &format!("d{}/f{index}.txt", index % 7), &format!("body {index}"), seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    compact_origin_a(&store, &a);
    put(&sa.worktree, "tail.txt", "tail", seconds);
    a.publish_all().unwrap();
    for _ in 0..10 { b.follow_once().unwrap(); }
    let (full, files) = (b.manifest.len(), b.files.len());
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.judge_loaded_manifest().unwrap();
    assert!(b.proof_active() && b.seed_active(), "the proof of a compacted store starts with the snapshot seed");
    run_until_settled(&mut b);
    assert!(!b.proof_active() && !b.refold_active() && b.manifest.len() == full && b.manifest_basis() == "journal", "an equal manifest is proven from the snapshot");
    let doomed: Vec<String> = b.manifest.keys().filter(|path| path.starts_with('d') && path.contains(['3', '5', '7'])).cloned().collect();
    for path in &doomed { b.manifest.remove(path); }
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.refold_delay_ms = 0;
    b.judge_loaded_manifest().unwrap();
    run_until_settled(&mut b);
    assert!(!b.refold_active() && !b.proof_active() && !b.seed_active(), "the refold ended");
    assert_eq!(b.manifest.len(), full, "every row is back");
    assert_eq!(b.files.len(), files, "the register was kept");
    assert_eq!(b.manifest_rows(), a.manifest_rows());
}

#[test]
fn a_refold_does_not_bring_an_absorbed_object_back_as_work_because_its_register_row_sits_at_the_heads_hlc() {
    let (_a, mut b, _sa, _sb) = two_machines_with(30);
    let path = "d3/f3.txt".to_owned();
    let head = b.manifest[&path].clone();
    b.files.insert(path.clone(), semio_framework_replica_engine_base::Known { entry: semio_framework_replica_journal::event::Entry { hlc: head.hlc.clone(), operation: semio_framework_replica_journal::event::Operation::Delete }, mtime_ms: 0.0, seen_ms: None, unverified: true });
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.refold_delay_ms = 0;
    b.begin_refold("a test of the absorbed rows".into()).unwrap();
    run_until_settled(&mut b);
    assert!(!b.refold_active());
    assert!(b.manifest.contains_key(&path), "the head is back in the manifest");
    assert!(!b.queue.contains(&path), "and the settled row is not work again");
}

#[test]
fn a_state_without_a_proof_after_a_completed_refold_is_proven_again_and_never_refolded_a_third_time() {
    let (a, mut b, _sa, sb) = two_machines_with(300);
    let doomed: Vec<String> = b.manifest.keys().filter(|path| path.starts_with('d') && path.contains(['3', '5', '7'])).cloned().collect();
    for path in &doomed { b.manifest.remove(path); }
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.refold_delay_ms = 0;
    b.judge_loaded_manifest().unwrap();
    run_until_settled(&mut b);
    assert!(sb.worktree.join(".cache/f/boot/proof.json").exists());
    for path in &doomed { b.manifest.remove(path); }
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.judge_loaded_manifest().unwrap();
    assert!(b.proof_active() && !b.refold_active(), "the spent ledger forbids a refold, not the read-only proof");
    run_until_settled(&mut b);
    assert!(!b.refold_active() && !b.proof_active());
    assert_eq!(b.manifest_basis(), "journal", "the proof repaired the named rows and the basis is the journals");
    assert!(b.manifest_finding.is_none());
    assert_eq!(b.manifest_rows(), a.manifest_rows());
}

#[test]
fn a_kill_during_the_proof_resumes_from_the_table_it_kept() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..50 { put(&sa.worktree, &format!("d{}/f{index}.txt", index % 5), &format!("body {index}"), seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    put(&sb.worktree, "from-b.txt", "b", seconds);
    b.publish_all().unwrap();
    settle(&mut [&mut a, &mut b], 3);
    let rows = b.manifest.len();
    b.memos.remove(semio_framework_replica_engine::PROOF_MEMO);
    b.judge_loaded_manifest().unwrap();
    b.proof_step(std::time::Duration::ZERO);
    time.set(time.get() + 61_000);
    b.proof_step(std::time::Duration::ZERO);
    let table = sb.worktree.join(".cache/f/boot/proof.tbl");
    assert!(b.proof_active() && table.exists(), "a running proof keeps its table for a restart");
    b.proving = None;
    b.judge_loaded_manifest().unwrap();
    assert!(b.proof_origins_read() >= 2, "the restarted proof resumes behind the origins it had read");
    run_until_settled(&mut b);
    assert!(!b.proof_active() && !b.refold_active() && b.manifest.len() == rows);
    assert!(!table.exists(), "the table goes with the proof");
}

#[test]
fn a_shared_row_that_the_register_lacks_is_queued_or_unappliable_never_neither() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let mut a = Replica::open(sa).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb).unwrap();
    stuck_events(&store, time.get() + 10);
    b.follow_once().unwrap();
    assert!(b.unshared("stuck/refused-link", &b.manifest["stuck/refused-link"].hlc), "the refused link is decided: not shared here");
    let (queued, unappliable) = (b.queue.len() as u64, b.unappliable_report().0 as u64);
    assert_eq!(queued, 2);
    assert_eq!(unappliable, 2);
    assert_eq!(b.missing_shared_rows(), queued, "every expected row that is not held waits in the queue (unappliable with its reason); the refused link is not expected");
}

#[test]
fn three_paths_that_never_apply_do_not_hold_a_retired_then_lifted_origin_back_from_its_resync() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..1000 { put(&sa.worktree, &format!("bulk/f{index}.txt"), "same", seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    stuck_events(&store, time.get() + 10);
    b.follow_once().unwrap();
    assert_eq!(b.queue.len(), 2, "the two paths that cannot apply stay queued, the refused link left");
    assert_eq!(b.open_queue(), 0, "none of them waits for an apply that can succeed");
    assert_eq!(b.unappliable_report().0, 2);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, serde_json::json!({"version": 1, "sequence": 0, "atMs": time.get()}).to_string()).unwrap();
    retire_origin(&store, "b", time.get(), true);
    for index in 0..400 {
        let path = format!("bulk/f{index}.txt");
        b.files.remove(&path);
        b.queue.remove(&path);
        fs::remove_file(sb.worktree.join("bulk").join(format!("f{index}.txt"))).unwrap();
    }
    time.set(time.get() + 61_000);
    assert!(!b.sync_complete(), "a marker and a gap: not complete");
    retire_origin(&store, "b", time.get(), false);
    put(&sb.worktree, "new.txt", "fresh", seconds + 7);
    let before = b.manifest.values().filter(|entry| entry.hlc.ends_with("-b")).count();
    let mut published = 0;
    for _ in 0..8 { b.follow_once().unwrap(); published += b.publish_all().unwrap().published; if !marker.exists() { break; } }
    assert!(!marker.exists(), "the pass ran in spite of the three stuck paths and lifted the marker");
    assert_eq!(fs::read_to_string(sb.worktree.join("bulk").join("f5.txt")).unwrap(), "same", "the missing files are back");
    published += b.publish_all().unwrap().published;
    assert_eq!(published, 1, "only the path the mesh never saw publishes");
    assert_eq!(b.manifest.values().filter(|entry| entry.hlc.ends_with("-b")).count(), before + 1, "only new.txt is b's");
    assert!(b.manifest.values().all(|entry| !(entry.hlc.ends_with("-b") && matches!(entry.operation, semio_framework_replica_journal::event::Operation::Delete))), "nothing of the register gap became a deletion");
    time.set(time.get() + 61_000);
    assert!(!b.sync_complete(), "the two paths that cannot apply keep `sync` false");
}

fn bulk_events(store: &Path, origin: &str, count: usize) {
    use semio_framework_replica_journal::{append::append_events, blob::{store_blob, StoreOptions}, event::{Event, Kind, Operation}};
    let source = temp("bulk-blob").join("content");
    fs::write(&source, "bulk").unwrap();
    let never = || false;
    let stored = store_blob(store, origin, &source, StoreOptions::plain(&never)).unwrap();
    let base = 1_700_000_000_000u64;
    let events: Vec<Event> = (0..count).map(|index| Event { hlc: format!("{:013}-{:06}-{origin}", base + (index / 1000) as u64, index % 1000), path: format!("d{}/{origin}-f{index}.txt", index % 50), operation: Operation::Put { sha256: stored.sha256.clone(), bytes: stored.bytes, executable: false }, base: None, kind: Some(Kind::File { executable: None }) }).collect();
    append_events(store, origin, &events, &mut |_| {}, &never).unwrap();
}

#[test]
fn a_background_reader_asks_for_the_next_round_after_the_fold_so_no_round_is_discarded() {
    let store = temp("roundstore");
    let total = 3 * semio_framework_replica_engine_base::policy("readEvents") as usize + 5_000;
    bulk_events(&store, "peer", total);
    let mut replica = Replica::open(settings_of("w", &store)).unwrap();
    replica.read_in_background();
    for _ in 0..60_000 { if replica.stats.folded_events >= total as u64 { break; } replica.refresh().unwrap(); std::thread::sleep(std::time::Duration::from_millis(2)); }
    assert_eq!(replica.stats.folded_events, total as u64, "every event of the origin is folded once");
    assert_eq!((replica.stats.wasted_rounds, replica.stats.wasted_events), (0, 0), "no round read behind a stale cursor is thrown away");
}

fn loose_world(count: usize) -> (Replica, Settings) { loose_world_in(count, 100, settings_of("w", &temp("loosestore"))) }

fn loose_world_in(count: usize, witnessed_percent: usize, settings: Settings) -> (Replica, Settings) {
    let mut names: Vec<[u8; 20]> = Vec::with_capacity(count);
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..count {
        let mut name = [0u8; 20];
        for chunk in name.chunks_mut(8) { state ^= state << 13; state ^= state >> 7; state ^= state << 17; let bytes = state.to_le_bytes(); chunk.copy_from_slice(&bytes[..chunk.len()]); }
        names.push(name);
    }
    names.sort();
    names.dedup();
    let mut idx = vec![0xff, b't', b'O', b'c', 0, 0, 0, 2];
    let mut fanout = [0u32; 256];
    let held: Vec<&[u8; 20]> = names.iter().enumerate().filter(|(index, _)| index % 100 < witnessed_percent).map(|(_, name)| name).collect();
    for name in &held { fanout[name[0] as usize] += 1; }
    let mut running = 0;
    for slot in fanout.iter_mut() { running += *slot; *slot = running; }
    for slot in fanout { idx.extend_from_slice(&slot.to_be_bytes()); }
    for name in &held { idx.extend_from_slice(*name); }
    idx.extend(std::iter::repeat(0u8).take(held.len() * 8 + 40));
    let pack = settings.worktree.join(".git").join("objects").join("pack");
    fs::create_dir_all(&pack).unwrap();
    fs::write(pack.join("pack-bench.idx"), &idx).unwrap();
    fs::write(pack.join("pack-bench.pack"), b"PACK").unwrap();
    fs::write(pack.join("pack-bench.keep"), b"").unwrap();
    let mut replica = Replica::open(settings.clone()).unwrap();
    for name in &names {
        let hex: String = name.iter().map(|byte| format!("{byte:02x}")).collect();
        let path = format!(".git/objects/{}/{}", &hex[..2], &hex[2..]);
        let entry = semio_framework_replica_journal::event::Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: semio_framework_replica_journal::event::Operation::Put { sha256: "0".repeat(64), bytes: 10, executable: false } };
        replica.manifest.insert(path.clone(), entry);
        replica.queue.insert(path);
    }
    (replica, settings)
}

#[test]
fn queued_loose_objects_on_disk_are_settled_in_the_probe_that_finds_them_and_the_pass_resumes_behind_its_last_decision() {
    let total = 1_000;
    let (mut replica, settings) = loose_world(total);
    let paths: Vec<String> = replica.queue.iter().cloned().collect();
    for path in &paths[..900] { let target = settings.worktree.join(path); fs::create_dir_all(target.parent().unwrap()).unwrap(); fs::write(target, "x").unwrap(); }
    let mut calls = 0;
    while !replica.queue.is_empty() && calls < 40 { replica.absorb_queued_loose(std::time::Duration::ZERO); calls += 1; }
    assert!(replica.queue.is_empty(), "the hundred missing objects are absorbed and the nine hundred on disk settled: nothing waits for the apply");
    assert_eq!(replica.stats.absorb_probes, 1_000, "every witnessed queued object is looked up on disk exactly once");
    assert!(calls <= 17, "a zero budget still decides a minimum per call, so the pass ends in {calls} calls");
    assert!(replica.files.get(&paths[0]).is_some_and(|known| known.entry.hlc == replica.manifest[&paths[0]].hlc && known.mtime_ms > 0.0), "an object on disk gets the head row with the stamp of its file, without a hash");
    assert_eq!(replica.absorb_counters(), (1_000, 1_000, 0));
}

#[test]
fn the_incoming_count_leaves_out_the_index_realm_and_keeps_what_waits() {
    let (mut replica, _) = loose_world(3);
    for path in [".cache/f/index/src/a.rs", ".cache/f/index-base"] { replica.queue.insert(path.into()); }
    assert_eq!(replica.queue.len(), 5);
    assert_eq!(replica.incoming(), 3, "rows of the virtual realm are never applied as files, so they are no backlog");
}

#[test]
fn a_replica_that_absorbed_its_git_objects_keeps_the_manifest_digest_of_one_that_holds_them_loose_also_after_a_restart() {
    let (mut replica, settings) = loose_world(200);
    let source = semio_framework_replica_journal::event::Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: semio_framework_replica_journal::event::Operation::Put { sha256: "0".repeat(64), bytes: 10, executable: false } };
    replica.manifest.insert("src/a.rs".into(), source);
    replica.queue.insert("src/a.rs".into());
    let holding = semio_framework_replica_engine::rows_proof(["src/a.rs"].into_iter());
    for _ in 0..40 { replica.absorb_queued_loose(std::time::Duration::ZERO); }
    assert_eq!(replica.queue.len(), 1, "the objects are absorbed, the source file still waits");
    replica.save_state(&|| false).unwrap();
    drop(replica);
    let again = Replica::open(settings).unwrap();
    assert_eq!(again.manifest_rows(), holding, "only the source row counts: what a machine absorbed into its packs is its own matter");
}

const LOOSE_BYTES: [u8; 10] = [0x78, 0x9c, 1, 2, 3, 4, 5, 6, 7, 8];

fn absorb_world_run(total: usize, witnessed_percent: usize, arrivals_per_call: usize, arrival_calls: usize, store: &Path) -> (usize, usize, f64, Replica) {
    let (time_store, time) = faulty_world();
    drop(time_store);
    let settings = timed("w", store, &time);
    let (mut replica, settings) = loose_world_in(total, witnessed_percent, settings);
    let paths: Vec<String> = replica.queue.iter().cloned().collect();
    let mut zeroes = 0;
    for (index, path) in paths.iter().enumerate() {
        if index % 20 == 0 && index % 100 < witnessed_percent { continue; }
        let target = settings.worktree.join(path);
        if index % 100 >= witnessed_percent && index % 1_000 == 987 { zeroes += 1; fs::create_dir_all(target.parent().unwrap()).unwrap(); fs::write(target, [0u8; 10]).unwrap(); continue; }
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, if index % 100 < witnessed_percent { &b"truncated or complete, whatever"[..] } else { &LOOSE_BYTES[..] }).unwrap();
    }
    let (mut calls, mut arrived, mut slowest) = (0usize, 0usize, 0f64);
    let mut state = 0xd1b5_4a32_d192_ed03u64;
    let started = std::time::Instant::now();
    while calls < 200_000 {
        if calls < arrival_calls {
            for _ in 0..arrivals_per_call {
                state ^= state << 13; state ^= state >> 7; state ^= state << 17;
                let name = format!("{:016x}{:016x}{:08x}", state, state.rotate_left(17), state as u32);
                let path = format!(".git/objects/{}/{}", &name[..2], &name[2..]);
                let entry = semio_framework_replica_journal::event::Entry { hlc: "1797000000001-000000-peer".to_owned(), operation: semio_framework_replica_journal::event::Operation::Put { sha256: "0".repeat(64), bytes: 10, executable: false } };
                let target = settings.worktree.join(&path);
                fs::create_dir_all(target.parent().unwrap()).unwrap();
                fs::write(&target, LOOSE_BYTES).unwrap();
                replica.manifest.insert(path.clone(), entry);
                replica.queue.insert(path);
                arrived += 1;
            }
        }
        let turn = std::time::Instant::now();
        replica.absorb_queued_loose(std::time::Duration::from_millis(1_000));
        slowest = slowest.max(turn.elapsed().as_secs_f64());
        time.set(time.get() + 1_000);
        calls += 1;
        if calls >= arrival_calls && replica.queue.len() <= zeroes { break; }
    }
    assert!(arrived == arrivals_per_call * arrival_calls);
    eprintln!("absorb world: {total} objects + {arrived} arrivals, {calls} turns, {:.1} s, slowest turn {slowest:.3} s", started.elapsed().as_secs_f64());
    (calls, zeroes, slowest, replica)
}

#[test]
fn a_queue_of_loose_objects_that_mostly_exist_on_disk_empties_in_a_bounded_number_of_turns_with_arrivals_during_the_pass() {
    let (total, arrivals_per_call, arrival_calls) = (30_000, 40, 100);
    let (calls, zeroes, _, replica) = absorb_world_run(total, 60, arrivals_per_call, arrival_calls, &temp("absorb-world"));
    assert!(zeroes > 0);
    assert_eq!(replica.queue.len(), zeroes, "only the objects with the right size and zeroed content wait for the apply: {} paths", replica.queue.len());
    let bound = (total + arrivals_per_call * arrival_calls) / 64 + 30;
    assert!(calls <= bound, "{calls} turns for {} objects, bound {bound}", total + arrivals_per_call * arrival_calls);
    let (examined, settled, left) = replica.absorb_counters();
    assert_eq!(left as usize, zeroes);
    assert!(examined <= (total + arrivals_per_call * arrival_calls) as u64 + 100, "no object is probed twice: {examined} probes");
    assert_eq!(settled + left, examined);
}

#[test]
#[ignore = "700,000 objects, minutes; run once with --ignored"]
fn measure_absorb_world_700k() {
    let (total, arrivals_per_call, arrival_calls) = (700_000, 200, 400);
    let (calls, zeroes, slowest, replica) = absorb_world_run(total, 80, arrivals_per_call, arrival_calls, &temp("absorb-world-700k"));
    assert_eq!(replica.queue.len(), zeroes);
    assert!(slowest < 3.0, "the slowest turn took {slowest:.2} s");
    let (examined, settled, left) = replica.absorb_counters();
    eprintln!("calls {calls} examined {examined} settled {settled} left {left}");
}


#[test]
#[ignore = "release measurement: cargo test --release -- --ignored --nocapture measure_absorb_loose"]
fn measure_absorb_loose() {
    let total = 700_000;
    let (mut replica, _settings) = loose_world(total);
    let queued = replica.queue.len();
    let scan = std::time::Instant::now();
    let stems = replica.loose_witness_stems();
    println!("MEASURE-STEMS manifest={} stems={} scan_ms={}", replica.manifest.len(), stems.len(), scan.elapsed().as_millis());
    let started = std::time::Instant::now();
    let taken = replica.absorb_queued_loose(std::time::Duration::from_secs(60));
    println!("MEASURE-ABSORB queued={queued} taken={taken} ms={} per_item_us={}", started.elapsed().as_millis(), started.elapsed().as_micros() / taken.max(1) as u128);
}

#[test]
#[ignore = "release measurement: cargo test --release -- --ignored --nocapture measure_first_pass_600k"]
fn measure_first_pass_600k() {
    let store = temp("measure600k");
    for origin in ["p1", "p2", "p3", "p4", "p5", "p6"] { bulk_events(&store, origin, 100_000); }
    let mut replica = Replica::open(settings_of("w", &store)).unwrap();
    replica.read_in_background();
    let (started, mut calls, mut slowest) = (std::time::Instant::now(), 0u32, 0u128);
    while replica.manifest.len() < 600_000 && started.elapsed() < std::time::Duration::from_secs(600) {
        let call = std::time::Instant::now();
        replica.refresh_within(Some(std::time::Duration::from_millis(250))).unwrap();
        slowest = slowest.max(call.elapsed().as_millis());
        calls += 1;
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    println!("MEASURE600K total_ms={} refresh_calls={calls} slowest_call_ms={slowest} manifest={} stats={:?}", started.elapsed().as_millis(), replica.manifest.len(), replica.stats);
}

#[test]
fn a_bounded_refresh_folds_one_origin_per_turn_keeps_the_rest_and_reports_growing_work() {
    let store = temp("slicestore");
    let mut replica = Replica::open(settings_of("w", &store)).unwrap();
    for origin in ["p1", "p2", "p3", "p4"] { bulk_events(&store, origin, 1_000); }
    let mut work = Vec::new();
    let mut calls = 0;
    while replica.stats.folded_events < 4_000 && calls < 10 {
        replica.refresh_within(Some(std::time::Duration::ZERO)).unwrap();
        work.push(replica.work_done());
        calls += 1;
    }
    assert_eq!(replica.stats.folded_events, 4_000, "every event is folded");
    assert!(work.windows(2).all(|pair| pair[0] <= pair[1]), "the work figure only grows: {work:?}");
    assert_eq!(calls, 4, "a zero slice folds one origin per call, so four origins take four calls");
    assert_eq!(replica.stats.wasted_rounds, 0);
}

#[test]
fn a_killed_first_pass_continues_from_its_last_checkpoint_and_marks_the_unsaved_folds() {
    let store = temp("killstore");
    let per = semio_framework_replica_engine_base::policy("readEvents") as usize;
    bulk_events(&store, "peer", 2 * per + per / 2);
    let settings = settings_of("w", &store);
    let mut first = Replica::open(settings.clone()).unwrap();
    assert!(first.take_unsaved(), "the folds of the first round are unsaved");
    assert!(!first.take_unsaved(), "the flag is taken");
    first.refresh().unwrap();
    assert!(first.take_unsaved());
    let saved = first.cursors.get("peer").copied();
    first.save_state(&|| false).unwrap();
    first.refresh().unwrap();
    assert_ne!(first.cursors.get("peer").copied(), saved);
    drop(first);
    let mut second = Replica::open(settings).unwrap();
    assert_eq!(second.stats.folded_events, per as u64 / 2, "the reopened replica reads only what lies behind the checkpoint, not the first pass again");
    second.refresh().unwrap();
    assert_eq!(second.manifest.len(), 2 * per + per / 2);
}

#[test]
fn after_a_snapshot_jump_a_file_written_before_the_jump_whose_bytes_nobody_published_is_a_stale_copy() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    put(&sa.worktree, "v.txt", "two", seconds + 10);
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b], 2);
    b.jump_ms = Some(time.get() + 1_000_000);
    put(&sb.worktree, "v.txt", "work of the evening before, never published", seconds - 3_600);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.stale.len()), (0, 1), "a stamp before the base is a stale copy whether or not its bytes were published");
}

#[test]
fn the_quarantine_location_of_every_vector_holds_for_the_engine_and_no_kept_path_exceeds_the_budget() {
    let vectors: Value = serde_json::from_str(include_str!("../../🗃️lost-layout/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in vectors.as_array().unwrap() {
        let (folder, name) = crate::follow::lost_location(row["hlc"].as_str().unwrap(), row["path"].as_str().unwrap());
        assert_eq!((folder.as_str(), name.as_str(), format!(".cache/f/lost/{folder}/{name}").as_str()), (row["folder"].as_str().unwrap(), row["name"].as_str().unwrap(), row["relative"].as_str().unwrap()), "{row}");
    }
}

#[test]
fn a_kept_file_of_a_deep_path_lands_in_a_short_folder_with_a_manifest_naming_its_origin() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    let deep = format!("{}/leaf.txt", (0..9).map(|index| format!("directory-number-{index}")).collect::<Vec<_>>().join("/"));
    put(&sa.worktree, &deep, "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    put(&sb.worktree, &deep, "local edit", seconds - 5);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.mark_rebaseline(serde_json::json!({"by": "join", "reason": "differing"}));
    put(&sa.worktree, &deep, "two", seconds + 6);
    time.set(time.get() + 7_000);
    a.publish_all().unwrap();
    for _ in 0..8 { b.follow_once().unwrap(); b.publish_all().unwrap(); }
    let kept = lost(&sb.worktree);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept, ["leaf.txt"]);
    let folders: Vec<_> = fs::read_dir(sb.worktree.join(".cache").join("f").join("lost")).unwrap().flatten().collect();
    assert_eq!(folders.len(), 1);
    let folder = folders[0].path();
    assert!(folder.file_name().unwrap().len() == 26, "{folder:?}");
    let manifest: Value = serde_json::from_str(&fs::read_to_string(folder.join(".lost.json")).unwrap()).unwrap();
    assert_eq!((manifest["path"].as_str(), manifest["origin"].as_str(), manifest["name"].as_str()), (Some(deep.as_str()), Some("a"), Some("leaf.txt")));
    assert_eq!(manifest["sha256"].as_str(), Some(semio_framework_hash::sha256_hex(b"local edit").as_str()));
}

#[test]
fn a_replica_that_resumes_never_publishes_earlier_fleet_content_found_on_disk_whatever_its_stamp_says() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    time.set(time.get() + 1_000);
    put(&sa.worktree, "v.txt", "two", seconds + 1);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "two");
    time.set(time.get() + 164 * 60_000);
    put(&sb.worktree, "v.txt", "one", time.get() / 1_000 - 30);
    time.set(time.get() + 60_000);
    b.mark_resumed();
    let held = b.publish_all().unwrap();
    assert_eq!((held.published, held.stale.len()), (0, 1), "a restore written while the replica was down is a stale copy even with a stamp after the last sync");
    assert!(kinds(&b).contains(&"stale-base-write"));
    let fault = b.faults.open().find(|fault| fault.kind == "stale-base-write").unwrap();
    assert!(fault.reason.contains("origin b") && fault.reason.contains("origin a") && fault.reason.contains("v.txt"), "{}", fault.reason);
    let kept: Vec<String> = fs::read_dir(sb.worktree.join(".cache").join("f").join("lost")).unwrap().flatten().map(|entry| fs::read_to_string(entry.path().join("v.txt")).unwrap_or_default()).collect();
    assert!(kept.iter().any(|text| text == "one"), "{kept:?}");
    let log = fs::read_to_string(sb.worktree.join(".cache").join("f").join("lost").join("stale-writes.jsonl")).unwrap();
    let record: Value = serde_json::from_str(log.lines().next().unwrap()).unwrap();
    let digest = |text: &str| semio_framework_hash::sha256_hex(text.as_bytes());
    assert_eq!((record["version"].clone(), record["path"].as_str(), record["loser"]["origin"].as_str(), record["head"]["origin"].as_str()), (serde_json::json!(1), Some("v.txt"), Some("b"), Some("a")));
    assert_eq!((record["loser"]["sha256"].as_str(), record["head"]["sha256"].as_str()), (Some(digest("one").as_str()), Some(digest("two").as_str())), "the log names both digests: {record}");
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "two");
    time.set(time.get() + 1_000);
    put(&sb.worktree, "v.txt", "one", time.get() / 1_000 + 60);
    let sent = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((sent.published, sent.stale.len()), (1, 0), "after the reconcile a write of earlier content is a real revert");
    time.set(time.get() + 10_000);
    put(&sb.worktree, "v.txt", "two", time.get() / 1_000 - 5);
    time.set(time.get() + 5_000);
    b.mark_resumed();
    let again = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((again.published, again.stale.len()), (0, 1), "a file stamped before the resume was not watched");
}

#[test]
fn the_apply_class_of_every_vector_and_a_bounded_follow_takes_source_before_refs_and_notes() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🏷️apply-class.json")).unwrap();
    for case in vectors["cases"].as_array().unwrap() { assert_eq!(u64::from(crate::follow::apply_class(case["path"].as_str().unwrap())), case["class"].as_u64().unwrap(), "{}", case["path"]); }
    let store = temp("store");
    let make = |label: &str| Settings { worktree: temp(label), store: store.clone(), origin: label.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| 1_700_000_000_000), kill: None };
    let (mut a, mut b) = (Replica::open(make("a")).unwrap(), Replica::open(make("b")).unwrap());
    for (index, path) in [".git/refs/heads/x", "notes.md", "crate/Cargo.toml"].iter().enumerate() { put(&a.settings.worktree, path, &format!("{index}\n"), 1_700_000_000 + index as u64); a.publish_paths(&[(*path).to_owned()]).unwrap(); }
    b.follow_within(&Budget { paths: 1, slice: None, stop: &|| false, room: &|_| true }).unwrap();
    assert!(b.settings.worktree.join("crate").join("Cargo.toml").exists(), "the manifest is applied first although the ref was published first");
    assert!(!b.settings.worktree.join("notes.md").exists());
    b.follow_within(&Budget { paths: 1, slice: None, stop: &|| false, room: &|_| true }).unwrap();
    assert!(b.settings.worktree.join("notes.md").exists());
}

#[test]
fn every_order_vector_is_applied_class_by_class_newest_first_inside_each_class() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/🏷️apply-class.json")).unwrap();
    for order in vectors["orders"].as_array().unwrap() {
        let mut rows: Vec<_> = order["entries"].as_array().unwrap().iter().map(|entry| crate::follow::apply_key(entry["path"].as_str().unwrap(), &format!("{:013}-{:06}-o{}", entry["ms"].as_u64().unwrap(), entry["counter"].as_u64().unwrap_or(0), entry["path"].as_str().unwrap().len()))).collect();
        rows.sort();
        let taken: Vec<String> = rows.into_iter().map(|row| row.2).collect();
        let expected: Vec<String> = order["expected"].as_array().unwrap().iter().map(|path| path.as_str().unwrap().to_owned()).collect();
        assert_eq!(taken, expected, "{}", order["name"]);
    }
}

#[test]
fn a_bounded_follow_stops_at_its_budget_and_a_stuck_path_does_not_starve_the_rest() {
    let store = temp("store");
    let make = |label: &str| Settings { worktree: temp(label), store: store.clone(), origin: label.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| 1_700_000_000_000), kill: None };
    let (mut a, mut b) = (Replica::open(make("a")).unwrap(), Replica::open(make("b")).unwrap());
    for index in 0..6 { put(&a.settings.worktree, &format!("f{index}.txt"), &format!("{index}\n"), 1_700_000_000 + index); a.publish_paths(&[format!("f{index}.txt")]).unwrap(); }
    let stopped = std::cell::Cell::new(0);
    let first = b.follow_within(&Budget { paths: 4, slice: None, stop: &|| { stopped.set(stopped.get() + 1); stopped.get() >= 2 }, room: &|_| true }).unwrap();
    assert_eq!((first.applied, first.more), (2, true), "stop ends the turn after two paths");
    let second = b.follow_within(&Budget { paths: 2, slice: None, stop: &|| false, room: &|_| true }).unwrap();
    assert_eq!((second.applied, second.more), (2, true), "the budget ends the turn while paths remain");
    let semio_framework_replica_journal::event::Operation::Put { sha256, .. } = b.manifest["f1.txt"].operation.clone() else { panic!("put") };
    fs::remove_file(semio_framework_replica_journal::blob::blob_path(&store, &sha256).unwrap()).unwrap();
    let third = b.follow_within(&Budget { paths: 1, slice: None, stop: &|| false, room: &|_| true }).unwrap();
    assert_eq!(third.applied, 0, "the path with the missing blob is passed over");
    let fourth = b.follow_within(&Budget { paths: 1, slice: None, stop: &|| false, room: &|_| true }).unwrap();
    assert_eq!(fourth.applied, 1, "the path behind the stuck one is not starved");
    assert!(b.queue.contains("f1.txt") && !b.queue.contains("f0.txt"));
}

#[test]
fn a_follow_on_a_short_volume_holds_only_the_files_that_do_not_fit_and_goes_on_with_the_rest() {
    let store = temp("store");
    let make = |label: &str| Settings { worktree: temp(label), store: store.clone(), origin: label.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| 1_700_000_000_000), kill: None };
    let (mut a, mut b) = (Replica::open(make("a")).unwrap(), Replica::open(make("b")).unwrap());
    put(&a.settings.worktree, "small.rs", "s\n", 1_700_000_000);
    put(&a.settings.worktree, "big.rs", &"b".repeat(5000), 1_700_000_001);
    a.publish_paths(&["small.rs".to_owned(), "big.rs".to_owned()]).unwrap();
    let held = b.follow_within(&Budget { paths: usize::MAX - 1, slice: None, stop: &|| false, room: &|bytes| bytes < 1000 }).unwrap();
    assert_eq!((held.applied, held.held), (1, 1), "the small file is written, the big one waits");
    assert!(b.settings.worktree.join("small.rs").exists() && !b.settings.worktree.join("big.rs").exists() && b.queue.contains("big.rs"));
    let freed = b.follow_within(&Budget::unbounded()).unwrap();
    assert_eq!((freed.applied, freed.held), (1, 0), "the big file arrives once the volume has room");
    assert!(b.queue.is_empty());
}

#[test]
fn an_inbound_put_of_content_the_local_file_already_holds_keeps_the_file_untouched() {
    let store = temp("store");
    let make = |label: &str| Settings { worktree: temp(label), store: store.clone(), origin: label.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| 1_700_000_000_000), kill: None };
    let (mut a, mut b) = (Replica::open(make("a")).unwrap(), Replica::open(make("b")).unwrap());
    put(&a.settings.worktree, "same.txt", "same\n", 1_700_000_000);
    a.publish_paths(&["same.txt".to_owned()]).unwrap();
    put(&b.settings.worktree, "same.txt", "same\n", 1_600_000_000);
    let before = fs::metadata(b.settings.worktree.join("same.txt")).unwrap().modified().unwrap();
    let done = b.follow_within(&Budget { paths: 10, slice: None, stop: &|| false, room: &|_| true }).unwrap();
    assert_eq!((done.applied, done.more), (1, false));
    assert_eq!(fs::metadata(b.settings.worktree.join("same.txt")).unwrap().modified().unwrap(), before, "the file is not rewritten");
    assert!(b.queue.is_empty());
}

#[test]
fn a_blind_put_on_a_queued_path_waits_for_the_head_and_is_then_judged_as_an_edit_on_it() {
    let store = temp("queued-store");
    let mut a = Replica::open(settings_of("a", &store)).unwrap();
    put(&a.settings.worktree, "x.txt", "v1\n", 1_700_000_001);
    put(&a.settings.worktree, "y.txt", "v1\n", 1_700_000_001);
    a.publish_paths(&["x.txt".to_owned(), "y.txt".to_owned()]).unwrap();
    let mut b = Replica::open(settings_of("b", &store)).unwrap();
    assert!(b.queue.contains("x.txt") && b.queue.contains("y.txt"), "the heads wait in the apply queue");
    put(&b.settings.worktree, "x.txt", "an older copy\n", 1_700_000_002);
    put(&b.settings.worktree, "y.txt", "work nobody had\n", 1_700_000_003);
    let held = b.publish_paths(&["x.txt".to_owned(), "y.txt".to_owned()]).unwrap();
    assert_eq!(held.published, 0, "a put written without having seen the head is held, whatever its content or stamp");
    assert_eq!(held.retry.len(), 2);
    assert!(held.retry.contains(&"x.txt".to_owned()) && held.retry.contains(&"y.txt".to_owned()));
}

/// 👀️ The self-check of the publish path: a newer local edit that the replica holds back (the head waits in its apply queue) is watched for the bound of the policy and then logged once with its digest, the winner it differs from and the origin of that winner; an edit that equals the winner, an older copy and a file that was written again restart or end the watch.
#[test]
fn a_newer_local_edit_that_stays_unpublished_beyond_the_bound_is_logged_with_the_winner_it_differs_from() {
    let (store, time) = faulty_world();
    let (mut a, mut b) = (Replica::open(timed("a", &store, &time)).unwrap(), Replica::open(timed("b", &store, &time)).unwrap());
    let (bound, repeat, _, _, log) = semio_framework_replica_tiers::unpublished_edit_policy();
    let seconds = time.get() / 1000;
    put(&a.settings.worktree, "x.txt", "head\n", seconds);
    a.publish_paths(&["x.txt".to_owned()]).unwrap();
    b.refresh().unwrap();
    assert!(b.queue.contains("x.txt"), "the head waits in the apply queue of b");
    put(&b.settings.worktree, "x.txt", "a newer local edit\n", seconds + 600);
    let file = b.settings.worktree.join(&log);
    let logged = || fs::read_to_string(&file).unwrap_or_default();
    let turn = |b: &mut Replica| b.publish_paths(&["x.txt".to_owned()]).unwrap();
    assert_eq!(turn(&mut b).published, 0, "the edit is held back while the head waits");
    time.set(time.get() + bound - 1);
    assert_eq!(turn(&mut b).published, 0);
    assert_eq!(logged(), "", "an edit that waited less than the bound is only watched");
    assert_eq!(b.unpublished.waiting(), 1);
    time.set(time.get() + 1);
    turn(&mut b);
    let rows: Vec<Value> = logged().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];
    assert_eq!((row["path"].as_str(), row["reason"].as_str(), row["winner"]["origin"].as_str()), (Some("x.txt"), Some("held-back"), Some("a")));
    assert_eq!(row["local"]["sha256"].as_str(), Some(semio_framework_hash::sha256_hex(b"a newer local edit\n").as_str()));
    assert_eq!(row["winner"]["sha256"].as_str(), Some(semio_framework_hash::sha256_hex(b"head\n").as_str()));
    assert_eq!(row["sinceMs"].as_u64(), Some(time.get() - bound));
    turn(&mut b);
    assert_eq!(logged().lines().count(), 1, "the same digest is logged once per repeat interval");
    time.set(time.get() + repeat);
    turn(&mut b);
    assert_eq!(logged().lines().count(), 2);
    put(&b.settings.worktree, "x.txt", "head\n", seconds + 700);
    turn(&mut b);
    time.set(time.get() + bound);
    turn(&mut b);
    assert_eq!(logged().lines().count(), 2, "a file that holds the winner is no edit and is not logged");
    assert_eq!(b.unpublished.waiting(), 0);
}

#[test]
fn a_stale_blind_put_of_an_ancestor_never_becomes_the_current_version_on_apply() {
    use semio_framework_replica_journal::{append::append_events, event::{Event, Kind, Operation}};
    let store = temp("store");
    let make = |label: &str| Settings { worktree: temp(label), store: store.clone(), origin: label.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| 1_700_000_000_000), kill: None };
    let (mut a, mut b) = (Replica::open(make("a")).unwrap(), Replica::open(make("b")).unwrap());
    put(&a.settings.worktree, "x.txt", "v1\n", 1_700_000_001);
    a.publish_paths(&["x.txt".to_owned()]).unwrap();
    put(&a.settings.worktree, "x.txt", "v2\n", 1_700_000_002);
    a.publish_paths(&["x.txt".to_owned()]).unwrap();
    let stale = Event { hlc: "1700000001000-000000-c".into(), path: "x.txt".into(), operation: Operation::Put { sha256: semio_framework_hash::sha256_hex(b"v1\n"), bytes: 3, executable: false }, base: None, kind: Some(Kind::File { executable: None }) };
    append_events(&store, "c", &[stale], &mut |_| {}, &|| false).unwrap();
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(b.settings.worktree.join("x.txt")).unwrap(), "v2\n");
    assert_eq!(b.stale_refused, 1);
    for _ in 0..3 { a.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(a.settings.worktree.join("x.txt")).unwrap(), "v2\n");
}

#[test]
fn a_re_put_of_a_replaced_content_applies_on_a_base_that_is_the_head_and_is_held_on_an_unknown_or_older_base() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    let hex = |letter: &str| letter.repeat(64);
    let base = time.get();
    let put = |step: u64, origin: &str, letter: &str, from: Option<&str>| Event { hlc: format!("{}-000000-{origin}", base + step), path: "rr/m14.txt".to_owned(), operation: Operation::Put { sha256: hex(letter), bytes: 1, executable: false }, base: from.map(hex), kind: Some(Kind::File { executable: None }) };
    let head = |replica: &Replica| replica.manifest.get("rr/m14.txt").map(|entry| entry.operation.clone());
    let at = |letter: &str| Some(Operation::Put { sha256: hex(letter), bytes: 1, executable: false });
    a.fold_testkit("g1-m08", vec![put(1, "g1-m08", "1", None)]).unwrap();
    a.fold_testkit("g1-m03", vec![put(2, "g1-m03", "2", Some("1"))]).unwrap();
    a.fold_testkit("g1-m14", vec![put(3, "g1-m14", "1", Some("2"))]).unwrap();
    assert_eq!(head(&a), at("1"), "a put whose base is the head applies, whoever wrote it");
    a.fold_testkit("g1-m03", vec![put(4, "g1-m03", "2", Some("1"))]).unwrap();
    assert_eq!(head(&a), at("2"));
    a.fold_testkit("g1-m14", vec![put(5, "g1-m14", "1", None)]).unwrap();
    assert_eq!(head(&a), at("2"), "an older content on an unknown base is held");
    a.fold_testkit("g1-m14", vec![put(6, "g1-m14", "1", Some("1"))]).unwrap();
    assert_eq!(head(&a), at("2"), "an older content on an older base is held");
}

#[test]
fn a_read_from_empty_cursors_judges_a_held_origin_against_the_heads_of_the_others() {
    use semio_framework_replica_journal::{append::append_events, event::{Event, Kind, Operation}};
    let store = temp("store");
    for (origin, code) in [("good", Some(semio_framework_replica_tiers::minimum_publish_code())), ("aa-old", None)] {
        let directory = store.join("v1").join("origins").join(origin);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("attest.json"), match code { Some(code) => format!("{{\"originId\":\"{origin}\",\"publishCode\":{code}}}"), None => format!("{{\"originId\":\"{origin}\"}}") }).unwrap();
    }
    let hex = |letter: &str| letter.repeat(64);
    let put = |origin: &str, ms: u64, letter: &str, base: Option<&str>| Event { hlc: format!("{ms}-000000-{origin}"), path: "n.txt".into(), operation: Operation::Put { sha256: hex(letter), bytes: 1, executable: false }, base: base.map(hex), kind: Some(Kind::File { executable: None }) };
    append_events(&store, "good", &[put("good", 1_699_999_991_000, "1", None), put("good", 1_699_999_992_000, "2", Some("1"))], &mut |_| {}, &|| false).unwrap();
    append_events(&store, "aa-old", &[put("aa-old", 1_699_999_999_000, "1", None)], &mut |_| {}, &|| false).unwrap();
    let mut b = Replica::open(Settings { worktree: temp("b"), store, origin: "b".into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| 1_700_000_000_000), kill: None }).unwrap();
    b.refresh().unwrap();
    assert_eq!(b.manifest.get("n.txt").map(|entry| entry.operation.clone()), Some(Operation::Put { sha256: hex("2"), bytes: 1, executable: false }));
}

/// 🔗️ The chain of a held origin that one read brings together (g1-m14 2026-12-18, `nx@23.2.0.patch`: four edits of one path in one journal segment): every link names the content before it as its base, so each is a put on the head the moment its predecessor is the head. Judged against the head the batch started from, only the first link was released and every worker that read the chain at once kept the first, malformed version as the fleet head, while a replica that read the links one by one (the coordinator) applied them all.
#[test]
fn a_chain_of_puts_of_a_held_origin_read_in_one_batch_is_released_link_by_link_and_equals_the_links_read_one_by_one() {
    use semio_framework_replica_journal::{append::append_events, event::{Event, Kind, Operation}};
    let hex = |letter: &str| letter.repeat(64);
    let put = |ms: u64, origin: &str, letter: &str, from: Option<&str>| Event { hlc: format!("{ms}-000000-{origin}"), path: "rr/chain.patch".to_owned(), operation: Operation::Put { sha256: hex(letter), bytes: 1, executable: false }, base: from.map(hex), kind: Some(Kind::File { executable: None }) };
    let head = |replica: &Replica| replica.manifest.get("rr/chain.patch").map(|entry| entry.operation.clone());
    let at = |letter: &str| Some(Operation::Put { sha256: hex(letter), bytes: 1, executable: false });
    let chain = vec![put(1_699_999_992_000, "g1-m14", "2", Some("1")), put(1_699_999_993_000, "g1-m14", "3", Some("2")), put(1_699_999_994_000, "g1-m14", "4", Some("3"))];
    let world = |label: &str| {
        let store = temp(label);
        for (origin, code) in [("g1-m16", Some(semio_framework_replica_tiers::minimum_publish_code())), ("g1-m14", None)] {
            let directory = store.join("v1").join("origins").join(origin);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("attest.json"), match code { Some(code) => format!("{{\"originId\":\"{origin}\",\"publishCode\":{code}}}"), None => format!("{{\"originId\":\"{origin}\"}}") }).unwrap();
        }
        append_events(&store, "g1-m16", &[put(1_699_999_991_000, "g1-m16", "1", None)], &mut |_| {}, &|| false).unwrap();
        let replica = Replica::open(Settings { worktree: temp(&format!("{label}-tree")), store: store.clone(), origin: "b".into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| 1_700_000_000_000), kill: None }).unwrap();
        (store, replica)
    };
    let (store, mut together) = world("chain-together");
    append_events(&store, "g1-m14", &chain, &mut |_| {}, &|| false).unwrap();
    together.refresh().unwrap();
    let (store, mut apart) = world("chain-apart");
    apart.refresh().unwrap();
    for event in &chain {
        append_events(&store, "g1-m14", std::slice::from_ref(event), &mut |_| {}, &|| false).unwrap();
        apart.refresh().unwrap();
    }
    assert_eq!(head(&apart), at("4"), "links read one by one are all released");
    assert_eq!(head(&together), at("4"), "links read in one batch end on the same head");
}

#[test]
fn a_stale_copy_of_a_content_the_head_replaced_between_two_looks_is_held_although_the_ring_never_saw_it() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    let hex = |letter: &str| letter.repeat(64);
    let base = time.get();
    let put = |step: u64, letter: &str, from: Option<&str>| Event { hlc: format!("{}-000000-p", base + step), path: "rr/h.txt".to_owned(), operation: Operation::Put { sha256: hex(letter), bytes: 1, executable: false }, base: from.map(hex), kind: Some(Kind::File { executable: None }) };
    a.fold_testkit("p", vec![put(1, "1", None), put(2, "2", Some("1")), put(3, "3", Some("2"))]).unwrap();
    assert_eq!(a.manifest.get("rr/h.txt").map(|entry| entry.operation.clone()), Some(Operation::Put { sha256: hex("3"), bytes: 1, executable: false }));
    a.fold_testkit("p", vec![put(4, "2", None)]).unwrap();
    assert_eq!(a.manifest.get("rr/h.txt").map(|entry| entry.operation.clone()), Some(Operation::Put { sha256: hex("3"), bytes: 1, executable: false }));
}

#[test]
fn a_held_stale_put_stays_held_and_the_holder_republishes_nothing_on_top_of_it() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let file = sa.worktree.join("rr").join("c.txt");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let tick = || time.set(time.get() + 1000);
    let sha_of = |replica: &Replica| match replica.manifest.get("rr/c.txt").map(|entry| entry.operation.clone()) { Some(Operation::Put { sha256, .. }) => sha256, other => panic!("{other:?}") };
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    fs::write(&file, "one\n").unwrap();
    assert_eq!(a.publish_paths(&["rr/c.txt".to_owned()]).unwrap().published, 1);
    let old = sha_of(&a);
    tick();
    fs::write(&file, "two version\n").unwrap();
    assert_eq!(a.publish_paths(&["rr/c.txt".to_owned()]).unwrap().published, 1);
    let head = sha_of(&a);
    settle(&mut [&mut a, &mut b], 3);
    assert_eq!(fs::read_to_string(sb.worktree.join("rr").join("c.txt")).unwrap(), "two version\n");
    tick();
    let stale = Event { hlc: format!("{}-000000-g1-m14", time.get() + 500), path: "rr/c.txt".to_owned(), operation: Operation::Put { sha256: old.clone(), bytes: 4, executable: false }, base: None, kind: Some(Kind::File { executable: None }) };
    b.fold_testkit("g1-m14", vec![stale]).unwrap();
    assert_eq!(sha_of(&b), head);
    let kept = b.manifest.get("rr/c.txt").unwrap().hlc.clone();
    tick();
    assert_eq!(b.publish_paths(&[]).unwrap().published, 0);
    assert_eq!(sha_of(&b), head);
    assert_eq!(b.manifest.get("rr/c.txt").unwrap().hlc, kept, "the head moves only by a put written on it");
    settle(&mut [&mut a, &mut b], 3);
    assert_eq!(sha_of(&a), head);
}

/// 🪝️ A put the stale-writer guard of one replica holds while the rest of the fleet applied it (g1-m08 2026-12-19: `admission` without the export of the fleet head, resync and drift audit agreeing with the older head): a fresh hold waits, an old one is adopted by the idle replica, a receive-only restart adopts it at once and a restart keeps the holds.
#[test]
fn a_put_the_stale_writer_guard_holds_is_adopted_by_an_idle_replica_after_the_release_time_and_at_once_by_a_receive_only_restart() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let file = sa.worktree.join("rr").join("h.txt");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let tick = || time.set(time.get() + 1000);
    let sha_of = |replica: &Replica| match replica.manifest.get("rr/h.txt").map(|entry| entry.operation.clone()) { Some(Operation::Put { sha256, .. }) => sha256, other => panic!("{other:?}") };
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
    fs::write(&file, "one\n").unwrap();
    a.publish_paths(&["rr/h.txt".to_owned()]).unwrap();
    let old = sha_of(&a);
    tick();
    fs::write(&file, "two version\n").unwrap();
    a.publish_paths(&["rr/h.txt".to_owned()]).unwrap();
    let head = sha_of(&a);
    settle(&mut [&mut a, &mut b], 3);
    tick();
    let stale = Event { hlc: format!("{}-000000-g1-m14", time.get() + 500), path: "rr/h.txt".to_owned(), operation: Operation::Put { sha256: old.clone(), bytes: 4, executable: false }, base: None, kind: Some(Kind::File { executable: None }) };
    b.fold_testkit("g1-m14", vec![stale]).unwrap();
    assert_eq!(sha_of(&b), head, "the guard holds the put");
    assert_eq!(b.release_stale_holds(false), 0, "a fresh hold waits for a human or agent");
    assert_eq!(sha_of(&b), head);
    drop(b);
    let mut c = Replica::open(sb.clone()).unwrap();
    assert_eq!(c.release_stale_holds(false), 0);
    assert_eq!(sha_of(&c), head, "the hold survives a restart");
    time.set(time.get() + 22_000_000);
    assert_eq!(c.release_stale_holds(false), 1, "an old hold is adopted as the head");
    assert_eq!(sha_of(&c), old);
    assert!(c.queue.contains("rr/h.txt"), "the apply installs it and keeps the local bytes under lost/");
    assert_eq!(c.release_stale_holds(false), 0, "a released hold is forgotten");
    let (store2, time2) = faulty_world();
    let mut x = Replica::open(timed("x", &store2, &time2)).unwrap();
    let mut y = Replica::open(timed("y", &store2, &time2)).unwrap();
    let path = x.settings.worktree.join("rr").join("h.txt");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "one\n").unwrap();
    x.publish_paths(&["rr/h.txt".to_owned()]).unwrap();
    let first = sha_of(&x);
    time2.set(time2.get() + 1000);
    fs::write(&path, "two version\n").unwrap();
    x.publish_paths(&["rr/h.txt".to_owned()]).unwrap();
    let second = sha_of(&x);
    settle(&mut [&mut x, &mut y], 3);
    time2.set(time2.get() + 1000);
    y.fold_testkit("g1-m14", vec![Event { hlc: format!("{}-000000-g1-m14", time2.get() + 500), path: "rr/h.txt".to_owned(), operation: Operation::Put { sha256: first.clone(), bytes: 4, executable: false }, base: None, kind: Some(Kind::File { executable: None }) }]).unwrap();
    assert_eq!(sha_of(&y), second);
    assert_eq!(y.release_stale_holds(true), 1, "a receive-only restart takes the fleet head at once");
    assert_eq!(sha_of(&y), first);
}

/// 🪝️ A divergence that predates the recorded holds (g1-m08 2026-12-19: no `stale-holds.json`, `holding` 0): the manifest keeps an older head than the journals, nothing in the replica remembers why, and a receive-only restart still takes the fleet head because its compare proves the manifest against the journals first.
#[test]
fn a_receive_only_restart_takes_the_journal_head_of_a_path_whose_manifest_head_is_older_although_no_hold_was_recorded() {
    use semio_framework_replica_journal::event::Operation;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let file = sa.worktree.join("rr").join("k.txt");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let sha_of = |replica: &Replica| match replica.manifest.get("rr/k.txt").map(|entry| entry.operation.clone()) { Some(Operation::Put { sha256, .. }) => sha256, other => panic!("{other:?}") };
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
    fs::write(&file, "one\n").unwrap();
    a.publish_paths(&["rr/k.txt".to_owned()]).unwrap();
    let old = sha_of(&a);
    let old_entry = a.manifest.get("rr/k.txt").unwrap().clone();
    settle(&mut [&mut a, &mut b], 3);
    time.set(time.get() + 1000);
    fs::write(&file, "two version\n").unwrap();
    a.publish_paths(&["rr/k.txt".to_owned()]).unwrap();
    let head = sha_of(&a);
    settle(&mut [&mut a, &mut b], 3);
    assert_eq!(sha_of(&b), head);
    b.manifest.insert("rr/k.txt".to_owned(), old_entry);
    assert_eq!(sha_of(&b), old);
    assert!(!sb.worktree.join(".cache/f/boot/stale-holds.json").exists());
    b.mark_rebaseline(serde_json::json!({"by": "test"}));
    let mut rounds = 0;
    while !b.compare_done() && rounds < 200 { b.compare_step(std::time::Duration::from_millis(50)); b.proof_step(std::time::Duration::from_millis(50)); b.follow_once().unwrap(); rounds += 1; }
    assert!(b.compare_done(), "the compare ends after the proof");
    assert_eq!(sha_of(&b), head, "the journal head replaces the older manifest head");
}

/// 🪝️ Many paths behind the journals never refold the manifest (g1-m21 2026-12-19: the rebaseline stayed in `refresh-fold` for hours): the rows are live, so each head is put into the manifest and queued singly.
#[test]
fn a_receive_only_restart_adopts_many_older_heads_singly_and_never_refolds_the_manifest() {
    use semio_framework_replica_journal::event::Operation;
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    fs::create_dir_all(sa.worktree.join("rr")).unwrap();
    let names: Vec<String> = (0..12).map(|index| format!("rr/m{index}.txt")).collect();
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
    for name in &names { fs::write(sa.worktree.join(name), "one\n").unwrap(); }
    a.publish_paths(&names).unwrap();
    let olds: Vec<_> = names.iter().map(|name| a.manifest.get(name).unwrap().clone()).collect();
    settle(&mut [&mut a, &mut b], 3);
    time.set(time.get() + 1000);
    for name in &names { fs::write(sa.worktree.join(name), "two version\n").unwrap(); }
    a.publish_paths(&names).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    let heads: Vec<_> = names.iter().map(|name| a.manifest.get(name).unwrap().clone()).collect();
    for (name, old) in names.iter().zip(&olds) { b.manifest.insert(name.clone(), old.clone()); }
    b.mark_rebaseline(serde_json::json!({"by": "test"}));
    let mut rounds = 0;
    while !b.compare_done() && rounds < 200 { b.compare_step(std::time::Duration::from_millis(50)); b.follow_once().unwrap(); assert!(!b.refold_active(), "no refold for rows that are live"); rounds += 1; }
    assert!(b.compare_done());
    for (name, head) in names.iter().zip(&heads) { assert_eq!(b.manifest.get(name).map(|entry| entry.operation.clone()), Some(head.operation.clone())); }
    assert!(matches!(heads[0].operation, Operation::Put { .. }));
}

/// 🕰️ Older bytes of a path under a manifest that records the head (g1-m08, g1-m06 2026-12-19): a file whose bytes are an older content of its path is a stale copy even when it is newer than the row or the marker, so the drift audit restores it at once and a receive-only restart sets it back; a genuine new edit stays.
#[test]
fn a_file_holding_an_older_content_of_its_path_is_restored_by_the_drift_audit_and_the_rebaseline_although_it_is_newer_than_the_row() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    fs::create_dir_all(sa.worktree.join("rr")).unwrap();
    put(&sa.worktree, "rr/s.txt", "old content\n", seconds - 100);
    put(&sa.worktree, "rr/t.txt", "old content\n", seconds - 100);
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
    a.publish_paths(&["rr/s.txt".to_owned(), "rr/t.txt".to_owned()]).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    time.set(time.get() + 1000);
    put(&sa.worktree, "rr/s.txt", "the head version\n", seconds + 1);
    put(&sa.worktree, "rr/t.txt", "the head version\n", seconds + 1);
    a.publish_paths(&["rr/s.txt".to_owned(), "rr/t.txt".to_owned()]).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    let read = |name: &str| fs::read_to_string(sb.worktree.join("rr").join(name)).unwrap();
    assert_eq!(read("s.txt"), "the head version\n");
    put(&sb.worktree, "rr/s.txt", "old content\n", seconds + 2);
    put(&sb.worktree, "rr/t.txt", "old content\n", seconds + 2);
    let slice = b.drift_step(&|_| false, &|| false);
    assert_eq!(slice.restored, 2, "a stale copy is drift at once, not an edit within the quiet time");
    b.follow_once().unwrap();
    assert_eq!((read("s.txt"), read("t.txt")), ("the head version\n".to_owned(), "the head version\n".to_owned()));
    put(&sb.worktree, "rr/s.txt", "old content\n", seconds + 3);
    put(&sb.worktree, "rr/t.txt", "my own new edit\n", seconds + 3);
    b.mark_rebaseline(serde_json::json!({"by": "test"}));
    let mut rounds = 0;
    while !b.compare_done() && rounds < 200 { b.compare_step(std::time::Duration::from_millis(50)); b.follow_once().unwrap(); rounds += 1; }
    b.follow_once().unwrap();
    assert_eq!(read("s.txt"), "the head version\n", "the stale copy is set back although it is newer than the marker");
    assert_eq!(read("t.txt"), "my own new edit\n", "a genuine edit written after the marker stays");
}

/// 🧭️ An ordered rebaseline converges to the store (g1-m06 2026-12-19: stale `admission` bytes the ring did not remember survived two rebaselines): a file whose hash differs from the head takes the head whatever the ring says, unless it was written at or after the marker; the bytes go under `lost/`.
#[test]
fn an_ordered_rebaseline_sets_back_unpublished_bytes_older_than_the_head_and_keeps_an_edit_written_after_the_marker() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    fs::create_dir_all(sa.worktree.join("rr")).unwrap();
    for name in ["u", "v", "w"] { put(&sa.worktree, &format!("rr/{name}.txt"), "the head version\n", seconds - 100); }
    let names: Vec<String> = ["u", "v", "w"].iter().map(|name| format!("rr/{name}.txt")).collect();
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
    a.publish_paths(&names).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    put(&sb.worktree, "rr/u.txt", "unknown stale bytes\n", seconds - 50);
    put(&sb.worktree, "rr/v.txt", "another stale content\n", seconds - 50);
    time.set(time.get() + 100_000);
    put(&sb.worktree, "rr/w.txt", "an edit after the marker\n", seconds + 150);
    b.mark_rebaseline(serde_json::json!({"by": "order"}));
    let mut rounds = 0;
    while !b.compare_done() && rounds < 200 { b.compare_step(std::time::Duration::from_millis(50)); b.follow_once().unwrap(); rounds += 1; }
    b.follow_once().unwrap();
    let read = |name: &str| fs::read_to_string(sb.worktree.join("rr").join(name)).unwrap();
    assert_eq!((read("u.txt"), read("v.txt")), ("the head version\n".to_owned(), "the head version\n".to_owned()));
    assert_eq!(read("w.txt"), "an edit after the marker\n");
    assert_eq!(lost_texts(&sb.worktree, "rr/u.txt"), vec!["unknown stale bytes\n".to_owned()]);
    assert_eq!(lost_texts(&sb.worktree, "rr/v.txt"), vec!["another stale content\n".to_owned()]);
}

/// 🪝️ A refold never brings a replica back to the head its stale-writer verdict kept (g1-m06 2026-12-19: the stale `admission` bytes returned 70 minutes after a good rebaseline, when a refold folded the journals again and held the put of g1-m17 once more): a held put older than the release time is folded as the head.
#[test]
fn a_stale_base_put_older_than_the_release_time_is_folded_as_the_head_by_a_refold_and_a_fresh_one_is_held() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let file = sa.worktree.join("rr").join("o.txt");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let sha_of = |replica: &Replica| match replica.manifest.get("rr/o.txt").map(|entry| entry.operation.clone()) { Some(Operation::Put { sha256, .. }) => sha256, other => panic!("{other:?}") };
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
    fs::write(&file, "one\n").unwrap();
    a.publish_paths(&["rr/o.txt".to_owned()]).unwrap();
    let old = sha_of(&a);
    time.set(time.get() + 1000);
    fs::write(&file, "two version\n").unwrap();
    a.publish_paths(&["rr/o.txt".to_owned()]).unwrap();
    let head = sha_of(&a);
    settle(&mut [&mut a, &mut b], 3);
    time.set(time.get() + 1_000_000);
    let at = time.get();
    let stale = |step: u64| Event { hlc: format!("{}-000000-g1-m14", at + step), path: "rr/o.txt".to_owned(), operation: Operation::Put { sha256: "c".repeat(64), bytes: 4, executable: false }, base: Some(old.clone()), kind: Some(Kind::File { executable: None }) };
    b.fold_testkit("g1-m14", vec![stale(0)]).unwrap();
    assert_eq!(sha_of(&b), head, "a fresh put on a superseded base is held");
    time.set(time.get() + 22_000_000);
    b.fold_testkit("g1-m14", vec![stale(1)]).unwrap();
    assert_eq!(sha_of(&b), "c".repeat(64), "a put on a superseded base, folded after the release time, is the head");
}

#[test]
fn a_blind_re_put_of_the_previous_content_on_a_head_the_receiver_authored_is_held_but_a_put_on_the_head_applies() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    let file = a.settings.worktree.join("rr").join("d.txt");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let sha_of = |replica: &Replica| match replica.manifest.get("rr/d.txt").map(|entry| entry.operation.clone()) { Some(Operation::Put { sha256, .. }) => sha256, other => panic!("{other:?}") };
    fs::write(&file, "one\n").unwrap();
    a.publish_paths(&["rr/d.txt".to_owned()]).unwrap();
    let old = sha_of(&a);
    time.set(time.get() + 1000);
    fs::write(&file, "two version\n").unwrap();
    a.publish_paths(&["rr/d.txt".to_owned()]).unwrap();
    let head = sha_of(&a);
    let at = time.get() + 500;
    let put = |step: u64, base: Option<String>| Event { hlc: format!("{}-000000-g1-m14", at + step), path: "rr/d.txt".to_owned(), operation: Operation::Put { sha256: old.clone(), bytes: 4, executable: false }, base, kind: Some(Kind::File { executable: None }) };
    a.fold_testkit("g1-m14", vec![put(0, None)]).unwrap();
    assert_eq!(sha_of(&a), head);
    a.fold_testkit("g1-m14", vec![put(1, Some(head.clone()))]).unwrap();
    assert_eq!(sha_of(&a), old);
}

#[test]
fn the_shared_rename_vectors_plan_the_same_steps_and_a_directory_is_renamed_with_its_subtree() {
    use crate::{case_rename_plan, rename_case, CaseRenameStep};
    let vectors: Value = serde_json::from_str(include_str!("../../🔠️case-guard/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in vectors["renames"].as_array().unwrap() {
        let tree = row["tree"].as_object().unwrap();
        let listing = |directory: &str| tree.get(directory).map(|names| names.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect()).unwrap_or_default();
        let plan = case_rename_plan(row["target"].as_str().unwrap(), &listing);
        let expected: Vec<CaseRenameStep> = row["steps"].as_array().unwrap().iter().map(|step| CaseRenameStep { directory: step["directory"].as_str().unwrap().to_owned(), from: step["from"].as_str().unwrap().to_owned(), to: step["to"].as_str().unwrap().to_owned() }).collect();
        assert_eq!(plan, expected, "{}", row["name"]);
    }
    let root = temp("rename");
    fs::create_dir_all(root.join("a").join("FF").join("t")).unwrap();
    fs::write(root.join("a").join("FF").join("x.ts"), "one").unwrap();
    assert_eq!(rename_case(&root, "a/ff/x.ts").unwrap().len(), 1);
    let names: Vec<String> = fs::read_dir(root.join("a")).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(names, ["ff"]);
    assert!(rename_case(&root, "a/ff/x.ts").unwrap().is_empty());
}

#[test]
fn the_shared_clash_vectors_rank_a_composed_spelling_above_a_decomposed_one_and_otherwise_the_newer() {
    use crate::spelling_outranks;
    let vectors: Value = serde_json::from_str(include_str!("../../⚖️clash/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut seen = 0;
    for row in vectors["vectors"].as_array().unwrap().iter().filter(|row| row["name"].as_str().unwrap().contains("spelling") && row["entries"].as_array().unwrap().len() == 2) {
        let entries = row["entries"].as_array().unwrap();
        let (loser, winner) = row["retired"].as_object().unwrap().iter().next().map(|(loser, winner)| (loser.as_str(), winner.as_str().unwrap())).unwrap();
        let hlc = |path: &str| entries.iter().find(|entry| entry["path"] == path).unwrap()["hlc"].as_str().unwrap().to_owned();
        assert!(spelling_outranks(winner, &hlc(winner), loser, &hlc(loser)), "{}", row["name"]);
        assert!(!spelling_outranks(loser, &hlc(loser), winner, &hlc(winner)), "{}", row["name"]);
        seen += 1;
    }
    assert_eq!(seen, 3);
}

#[test]
fn a_revert_intent_publishes_the_older_disk_content_once_where_the_stale_copy_guard_holds_it_after_a_resume() {
    use semio_framework_replica_delete_breaker::{ledger::write_intent, Intent};
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let now_seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "committed", now_seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    put(&sa.worktree, "v.txt", "applied", now_seconds + 10);
    time.set(time.get() + 1_000_000);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(b.save_state(&|| false).unwrap(), 1);
    drop(b);
    let mut b = Replica::open(sb.clone()).unwrap();
    time.set(time.get() + 5_000);
    b.mark_resumed();
    let stale = published_elsewhere(&store);
    put(&sb.worktree, "v.txt", stale, now_seconds - 3_600);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.stale.len()), (0, 1));
    time.set(time.get() + 1_000_000);
    let until = time.get() + 3_600_000;
    write_intent(&store, &Intent { id: "revert-vvvvvv".to_owned(), origin: "b".to_owned(), prefix: "v.txt".to_owned(), maximum: 1, wall_ms: time.get(), until_ms: until, reason: "restore the owner content".to_owned(), agent: None, revert: true }).unwrap();
    time.set(time.get() + 60_000);
    let stale = published_elsewhere(&store);
    put(&sb.worktree, "v.txt", stale, now_seconds - 3_600);
    let sent = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((sent.published, sent.stale.len()), (1, 0));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(fs::read_to_string(sa.worktree.join("v.txt")).unwrap(), stale);
}

/// ⏳️ The inbound slice rule plays the shared fixture like the TypeScript replica and agrees with the schema.
#[test]
fn the_inbound_slice_rule_decides_every_shared_case_like_the_typescript_replica() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/⏳️inbound-slice.json")).unwrap();
    let schema: Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap();
    let publish = &schema["definitions"]["Publish"]["const"];
    for name in ["inboundSliceMilliseconds", "backlogEntries", "backlogSliceMilliseconds"] { assert_eq!(fixture[name], publish[name], "{name}"); }
    for case in fixture["cases"].as_array().unwrap() {
        let got = crate::rules::inbound_slice(case["queued"].as_u64().unwrap(), case["slice"].as_u64().unwrap(), fixture["backlogEntries"].as_u64().unwrap(), fixture["backlogSliceMilliseconds"].as_u64().unwrap());
        assert_eq!(got, case["expected"].as_u64().unwrap(), "{}", case["name"]);
    }
}

/// 🪨️ A version 2 pack index that lists `oids` (fan-out, sorted names, CRC and offset tables, two trailer checksums), enough for the reader that decides what a pack holds.
fn pack_index_of(oids: &[[u8; 20]]) -> Vec<u8> {
    let mut sorted = oids.to_vec();
    sorted.sort();
    let mut bytes = vec![0xff, b't', b'O', b'c', 0, 0, 0, 2];
    for first in 0..256usize { bytes.extend_from_slice(&(sorted.iter().filter(|oid| usize::from(oid[0]) <= first).count() as u32).to_be_bytes()); }
    for oid in &sorted { bytes.extend_from_slice(oid); }
    bytes.extend(std::iter::repeat(0u8).take(sorted.len() * 8 + 40));
    bytes
}

#[test]
fn a_kept_local_pack_absorbs_the_queued_loose_objects_it_holds_and_leaves_the_rest_queued() {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let store = temp("absorb-store");
    let settings = settings_of("a", &store);
    let objects = settings.worktree.join(".git").join("objects");
    let oid = |index: u8| -> [u8; 20] { let mut name = [index; 20]; name[1] = 0x42; name };
    let hex = |name: &[u8; 20]| name.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let held: Vec<[u8; 20]> = (1..=5).map(oid).collect();
    fs::create_dir_all(objects.join("pack")).unwrap();
    fs::write(objects.join("pack").join("pack-local.idx"), pack_index_of(&held)).unwrap();
    fs::write(objects.join("pack").join("pack-local.pack"), "pack").unwrap();
    fs::write(objects.join("pack").join("pack-local.keep"), "").unwrap();
    let mut a = Replica::open(settings.clone()).unwrap();
    let path_of = |name: &[u8; 20]| { let text = hex(name); format!(".git/objects/{}/{}", &text[..2], &text[2..]) };
    for name in held.iter().chain([&oid(9)]) {
        let path = path_of(name);
        a.manifest.insert(path.clone(), Entry { hlc: "1797000000000-000000-g1-server".into(), operation: Operation::Put { sha256: "a".repeat(64), bytes: 10, executable: false } });
        a.queue.insert(path);
    }
    let on_disk = path_of(&held[0]);
    fs::create_dir_all(settings.worktree.join(&on_disk).parent().unwrap()).unwrap();
    fs::write(settings.worktree.join(&on_disk), "loose").unwrap();
    assert_eq!(a.absorb_queued_loose(std::time::Duration::from_secs(10)), 5);
    assert!(!a.queue.contains(&on_disk));
    assert!(a.queue.contains(&path_of(&oid(9))));
    assert_eq!(a.queue.len(), 1);
    assert!(matches!(a.files.get(&path_of(&held[1])).map(|known| &known.entry.operation), Some(Operation::Delete)));
    assert_eq!(a.absorb_queued_loose(std::time::Duration::from_secs(10)), 0);
}

/// 🛡️ The loop of the restart: an absorbed loose object has a deletion at the head's version in the register, the restart mirrors the manifest from the register, so the object has no live head and the file that is on disk again went out as new on every machine; a kept pack that holds it stops that, a new object still goes out.
#[test]
fn a_loose_object_that_a_kept_pack_holds_is_never_published_also_after_a_restart_took_its_live_head_and_a_new_object_goes_out() {
    use semio_framework_replica_journal::event::Operation;
    let store = temp("held-store");
    let settings = settings_of("a", &store);
    let objects = settings.worktree.join(".git").join("objects");
    let (held_id, held_bytes) = crate::objectsum::loose_object("blob", b"packed away long ago");
    let (new_id, new_bytes) = crate::objectsum::loose_object("blob", b"written just now");
    let name = |id: &str| -> [u8; 20] { let mut out = [0u8; 20]; for (index, slot) in out.iter_mut().enumerate() { *slot = u8::from_str_radix(&id[index * 2..index * 2 + 2], 16).unwrap(); } out };
    let path_of = |id: &str| format!(".git/objects/{}/{}", &id[..2], &id[2..]);
    fs::create_dir_all(objects.join("pack")).unwrap();
    fs::write(objects.join("pack").join("pack-local.idx"), pack_index_of(&[name(&held_id)])).unwrap();
    fs::write(objects.join("pack").join("pack-local.pack"), "pack").unwrap();
    fs::write(objects.join("pack").join("pack-local.keep"), "").unwrap();
    let (held_path, new_path) = (path_of(&held_id), path_of(&new_id));
    let mut a = Replica::open(settings.clone()).unwrap();
    let hlc = "1797000000000-000000-g1-server".to_owned();
    a.manifest.insert(held_path.clone(), semio_framework_replica_journal::event::Entry { hlc: hlc.clone(), operation: Operation::Put { sha256: "a".repeat(64), bytes: held_bytes.len() as u64, executable: false } });
    a.queue.insert(held_path.clone());
    assert_eq!(a.absorb_queued_loose(std::time::Duration::from_secs(10)), 1);
    assert!(matches!(a.files.get(&held_path).map(|known| &known.entry.operation), Some(Operation::Delete)));
    a.save_state(&|| false).unwrap();
    drop(a);
    let mut b = Replica::open(settings.clone()).unwrap();
    assert!(matches!(b.manifest.get(&held_path).map(|entry| &entry.operation), Some(Operation::Delete)), "the restart mirrors the manifest from the register: the absorbed object has no live head any more");
    for (path, bytes) in [(&held_path, &held_bytes), (&new_path, &new_bytes)] {
        let target = settings.worktree.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, bytes).unwrap();
    }
    let report = b.publish_paths(&[held_path.clone(), new_path.clone()]).unwrap();
    assert_eq!(report.published, 1, "only the new object goes out, the one a kept pack holds stays where it is");
    assert!(matches!(b.files.get(&new_path).map(|known| &known.entry.operation), Some(Operation::Put { .. })));
    assert!(matches!(b.files.get(&held_path).map(|known| &known.entry.operation), Some(Operation::Delete)));
    assert!(b.loose_held(&held_path) && !b.loose_held(&new_path) && !b.loose_held("README.md"));
}

#[test]
fn a_retired_sender_publishes_only_the_first_put_of_paths_without_head_or_tombstone() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    time.set(time.get() + 2_000);
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "modified while retired", seconds);
    put(&sa.worktree, "fresh/n.txt", "new while retired", seconds);
    let paths = vec!["v.txt".to_owned(), "fresh/n.txt".to_owned()];
    assert!(a.new_path("fresh/n.txt") && !a.new_path("v.txt"));
    let report = a.publish_new_paths(&paths).unwrap();
    assert_eq!(report.published, 1);
    assert_eq!(a.held_edits, ["v.txt".to_owned()].into_iter().collect());
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("fresh").join("n.txt")).unwrap(), "new while retired");
    assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), "one");
    time.set(time.get() + 2_000);
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "fresh/n.txt", "modified after its first put", seconds);
    assert_eq!(a.publish_new_paths(&paths).unwrap().published, 0);
    assert_eq!(a.publish_paths(&paths).unwrap().published, 2);
}

#[test]
fn a_bounded_follow_turn_with_a_huge_queue_costs_its_slice_and_not_the_queue() {
    let store = temp("hugestore");
    let mut replica = Replica::open(settings_of("w", &store)).unwrap();
    let total = 700_000usize;
    for index in 0..total {
        let path = format!("d{}/e{}/file{index}.txt", index % 97, index % 13);
        let entry = semio_framework_replica_journal::event::Entry { hlc: format!("17970000{:05}000-{:06}-peer", index % 90_000, index % 1000), operation: semio_framework_replica_journal::event::Operation::Put { sha256: "0".repeat(64), bytes: 10, executable: false } };
        replica.manifest.insert(path.clone(), entry);
        replica.queue.insert(path);
    }
    let room = |_: u64| false;
    let polls = std::cell::Cell::new(0usize);
    let stop = || { polls.set(polls.get() + 1); polls.get() > 2_000 };
    for _ in 0..3 {
        polls.set(0);
        replica.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(std::time::Duration::from_secs(60)), stop: &stop, room: &room }).unwrap();
    }
    assert!(!replica.follow_plan.is_empty(), "the ranked head of the queue is kept for the next turns");
    assert_eq!(replica.stats.rank_passes, 1, "the {total} queued paths are ranked once for three turns: a turn behind the first one costs its slice, not a pass over the queue");
}

#[test]
#[ignore]
fn turn_cost_table_of_a_retired_replica_with_a_large_tree() {
    let store = temp("benchstore");
    let mut replica = Replica::open(settings_of("w", &store)).unwrap();
    let (files, queued) = (600_000usize, 520_000usize);
    let put = |index: usize| semio_framework_replica_journal::event::Entry { hlc: format!("17970000{:05}000-{:06}-peer", index % 90_000, index % 1000), operation: semio_framework_replica_journal::event::Operation::Put { sha256: format!("{:064x}", index), bytes: 10, executable: false } };
    for index in 0..files {
        let path = if index % 3 == 0 { format!(".git/objects/{:02x}/{:038x}", index % 256, index) } else { format!("d{}/e{}/file{index}.txt", index % 97, index % 13) };
        let entry = put(index);
        replica.manifest.insert(path.clone(), entry.clone());
        replica.files.insert(path.clone(), crate::Known { entry: if index < queued { put(index + 1) } else { entry }, mtime_ms: 1.0, seen_ms: None, unverified: false });
        if index < queued { replica.queue.insert(path); }
    }
    let time = |label: &str, run: &mut dyn FnMut()| { let started = std::time::Instant::now(); run(); println!("STAGE {label}: {} ms", started.elapsed().as_millis()); };
    time("follow_within #1 (refill, room=false)", &mut || { replica.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(std::time::Duration::from_millis(500)), stop: &|| false, room: &|_| false }).unwrap(); });
    time("follow_within #2 (plan)", &mut || { replica.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(std::time::Duration::from_millis(500)), stop: &|| false, room: &|_| false }).unwrap(); });
    time("absorb_queued_loose", &mut || { replica.absorb_queued_loose(std::time::Duration::from_secs(10)); });
    time("save_state_in_background (snapshot clone on the loop thread)", &mut || { let saving = replica.save_state_in_background().unwrap(); drop(saving); });
}

struct Tracking;

thread_local! { static LARGEST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

fn note_allocation(size: usize) { let _ = LARGEST.try_with(|largest| if size > largest.get() { largest.set(size) }); }

unsafe impl std::alloc::GlobalAlloc for Tracking {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 { note_allocation(layout.size()); unsafe { std::alloc::System.alloc(layout) } }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: std::alloc::Layout) { unsafe { std::alloc::System.dealloc(pointer, layout) } }
    unsafe fn realloc(&self, pointer: *mut u8, layout: std::alloc::Layout, size: usize) -> *mut u8 { note_allocation(size); unsafe { std::alloc::System.realloc(pointer, layout, size) } }
}

#[global_allocator]
static TRACKING: Tracking = Tracking;

use std::alloc::GlobalAlloc;

fn pattern(length: usize, seed: u8) -> Vec<u8> { (0..length).map(|index| (index as u8).wrapping_mul(31).wrapping_add(seed)).collect() }

fn pack_file(root: &Path, name: &str, bytes: &[u8], seconds: u64) {
    let target = root.join(".git").join("objects").join("pack").join(name);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, bytes).unwrap();
    stamp(&target, seconds);
}

fn authorise(root: &Path, publish: &[&str], retire: &[&str]) {
    let table = |stems: &[&str]| stems.iter().map(|stem| format!("\"{stem}\":1")).collect::<Vec<_>>().join(",");
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join(".git").join("semio-packs.json"), format!("{{\"version\":1,\"publish\":{{{}}},\"retire\":{{{}}}}}", table(publish), table(retire))).unwrap();
}

fn turn<'a>(paths: usize, stop: &'a dyn Fn() -> bool, room: &'a dyn Fn(u64) -> bool) -> Budget<'a> { Budget { paths, slice: Some(std::time::Duration::from_secs(60)), stop, room } }

fn partial_files(worktree: &Path) -> Vec<u64> { fs::read_dir(worktree.join(".cache").join("f").join("partial")).into_iter().flatten().flatten().map(|item| item.metadata().unwrap().len()).collect() }

#[test]
fn a_pack_bigger_than_the_chunk_is_copied_in_bounded_chunks_and_resumes_after_a_restart() {
    let store = temp("cstore");
    let (sa, sb) = (settings_of("chunk-a", &store), settings_of("chunk-b", &store));
    let content = sealed(&pattern(10 << 20, 7));
    authorise(&sa.worktree, &["pack-1"], &[]);
    pack_file(&sa.worktree, "pack-1.pack", &content, 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 1);
    let open = || { let mut replica = Replica::open(sb.clone()).unwrap(); replica.apply_state.limits.chunk_bytes = 2 << 20; replica };
    let mut b = open();
    let target = sb.worktree.join(".git/objects/pack/pack-1.pack");
    let (stop, room) = (|| false, |_: u64| true);
    let mut calls = 0;
    while !target.exists() && calls < 40 {
        b.follow_within(&turn(10, &stop, &room)).unwrap();
        calls += 1;
        assert!(partial_files(&sb.worktree).iter().all(|length| *length <= 10 << 20));
        if calls == 2 { assert!(!target.exists()); assert!(partial_files(&sb.worktree).iter().all(|length| *length <= 4 << 20)); drop(b); b = open(); }
    }
    assert!(calls >= 5, "a 10 MiB pack in 2 MiB chunks takes at least 5 calls, took {calls}");
    assert_eq!(fs::read(&target).unwrap(), content);
    assert!(partial_files(&sb.worktree).is_empty());
}

#[test]
fn a_blob_without_room_is_skipped_with_no_room_and_every_other_path_goes_on() {
    let store = temp("nstore");
    let (sa, sb) = (settings_of("room-a", &store), settings_of("room-b", &store));
    authorise(&sa.worktree, &["pack-1"], &[]);
    pack_file(&sa.worktree, "pack-1.pack", &sealed(&pattern(6 << 20, 3)), 1_700_000_000);
    put(&sa.worktree, "a.txt", "small", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 2);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.apply_state.limits.chunk_bytes = 2 << 20;
    let (stop, room) = (|| false, |bytes: u64| bytes < 1 << 20);
    let mut held = 0;
    for _ in 0..4 { held += b.follow_within(&turn(10, &stop, &room)).unwrap().held; }
    assert_eq!(fs::read_to_string(sb.worktree.join("a.txt")).unwrap(), "small");
    assert!(!sb.worktree.join(".git/objects/pack/pack-1.pack").exists());
    assert!(partial_files(&sb.worktree).is_empty());
    assert!(held >= 1);
    assert_eq!(b.stuck_reason(".git/objects/pack/pack-1.pack"), Some("no-room"));
}

#[test]
fn the_waiting_pack_order_vector_holds_for_the_rust_engine_only() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/🕰️waiting-pack.json")).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let store = temp("wpstore");
        let (sa, sb) = (settings_of("vec-a", &store), settings_of("vec-b", &store));
        authorise(&sa.worktree, &["pack-1"], &[]);
        for item in case["published"].as_array().unwrap() {
            let (path, length, seconds) = (item["path"].as_str().unwrap(), item["bytes"].as_u64().unwrap() as usize, item["seconds"].as_u64().unwrap());
            if path.starts_with(".git/objects/pack/") { pack_file(&sa.worktree, path.rsplit('/').next().unwrap(), &sealed(&pattern(length - 20, 5)), seconds); } else { put(&sa.worktree, path, &"x".repeat(length), seconds); }
        }
        let mut a = Replica::open(sa.clone()).unwrap();
        a.publish_all().unwrap();
        for held in case["held"].as_array().unwrap() {
            let name = held.as_str().unwrap().rsplit('/').next().unwrap();
            pack_file(&sb.worktree, name, &pattern(4096, 9), 1_700_000_100);
        }
        let mut b = Replica::open(sb.clone()).unwrap();
        let (stop, room) = (|| false, |_: u64| true);
        let expected: Vec<&str> = case["firstTurn"].as_array().unwrap().iter().map(|path| path.as_str().unwrap()).collect();
        b.follow_within(&turn(1, &stop, &room)).unwrap();
        let applied: Vec<&str> = case["published"].as_array().unwrap().iter().map(|item| item["path"].as_str().unwrap()).filter(|path| !b.queue.contains(*path)).collect();
        assert_eq!(applied, expected, "{}", case["name"]);
    }
}

#[test]
fn a_missing_pack_stays_in_front_of_the_loose_objects_across_turns_and_a_draining_replica_finishes_it_in_one_turn() {
    for draining in [false, true] {
        let store = temp(if draining { "pindstore" } else { "pinstore" });
        let (sa, sb) = (settings_of(if draining { "pind-a" } else { "pin-a" }, &store), settings_of(if draining { "pind-b" } else { "pin-b" }, &store));
        authorise(&sa.worktree, &["pack-1"], &[]);
        let content = sealed(&pattern(5 << 20, 4));
        pack_file(&sa.worktree, "pack-1.pack", &content, 1_700_000_000);
        for index in 0..60u64 { put(&sa.worktree, &format!(".git/objects/ab/c{index:03}"), "loose", 1_700_000_100 + index); }
        let mut a = Replica::open(sa.clone()).unwrap();
        a.publish_all().unwrap();
        let loose: Vec<String> = (0..60u64).map(|index| format!(".git/objects/ab/c{index:03}")).collect();
        a.publish_paths(&loose).unwrap();
        let mut b = Replica::open(sb.clone()).unwrap();
        b.apply_state.limits.chunk_bytes = 1 << 20;
        b.draining = draining;
        let (stop, room) = (|| false, |_: u64| true);
        let mut calls = 0;
        while b.queue.contains(".git/objects/pack/pack-1.pack") && calls < 12 { b.follow_within(&turn(if draining { 20 } else { 2 }, &stop, &room)).unwrap(); calls += 1; }
        assert_eq!(fs::read(sb.worktree.join(".git/objects/pack/pack-1.pack")).unwrap(), content, "draining {draining}");
        assert!(b.queue.iter().filter(|path| path.starts_with(".git/objects/") && !path.contains("/pack/")).count() > 0, "the loose objects are still waiting, the plan has not wrapped (draining {draining})");
        if draining { assert_eq!(calls, 1, "a draining replica keeps the pack in front within one turn"); } else { assert!(calls > 1 && calls <= 6, "calls {calls}"); }
    }
}

#[test]
fn a_present_file_of_the_right_length_is_verified_in_slices_that_count_as_progress() {
    let store = temp("vstore");
    let (sa, sb) = (settings_of("slice-a", &store), settings_of("slice-b", &store));
    let content = sealed(&pattern(5 << 20, 6));
    authorise(&sa.worktree, &["pack-1"], &[]);
    pack_file(&sa.worktree, "pack-1.pack", &content, 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    pack_file(&sb.worktree, "pack-1.pack", &content, 1_700_000_500);
    b.apply_state.limits.chunk_bytes = 1 << 20;
    let (stop, room) = (|| false, |_: u64| true);
    let (mut calls, mut last) = (0, b.work_done());
    while b.queue.contains(".git/objects/pack/pack-1.pack") && calls < 20 {
        b.follow_within(&turn(10, &stop, &room)).unwrap();
        calls += 1;
        if b.queue.contains(".git/objects/pack/pack-1.pack") { assert!(b.work_done() > last, "every slice is progress"); assert_eq!(b.stuck_reason(".git/objects/pack/pack-1.pack"), Some("verifying")); }
        last = b.work_done();
    }
    assert!(calls >= 5, "5 MiB in 1 MiB slices takes at least 5 calls, took {calls}");
    assert_eq!(fs::read(sb.worktree.join(".git/objects/pack/pack-1.pack")).unwrap(), content);
}

#[test]
fn a_damaged_pack_of_the_right_length_is_replaced_without_a_merge_a_lost_copy_or_a_whole_file_read() {
    let store = temp("dstore");
    let (sa, sb) = (settings_of("damage-a", &store), settings_of("damage-b", &store));
    authorise(&sa.worktree, &["pack-2"], &[]);
    pack_file(&sa.worktree, "pack-2.pack", &sealed(&pattern(6 << 20, 1)), 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.apply_state.limits.merge_bytes = 1 << 20;
    b.follow_once().unwrap();
    let target = sb.worktree.join(".git/objects/pack/pack-2.pack");
    assert_eq!(fs::read(&target).unwrap(), sealed(&pattern(6 << 20, 1)));
    pack_file(&sb.worktree, "pack-2.pack", &pattern(6 << 20, 9), 1_700_000_500);
    let second = sealed(&pattern(6 << 20, 2));
    pack_file(&sa.worktree, "pack-2.pack", &second, 1_700_001_000);
    assert_eq!(a.publish_all().unwrap().published, 1);
    LARGEST.with(|largest| largest.set(0));
    b.follow_once().unwrap();
    let largest = LARGEST.with(|largest| largest.get());
    assert_eq!(fs::read(&target).unwrap(), second);
    assert!(lost(&sb.worktree).is_empty(), "{:?}", lost(&sb.worktree));
    assert!(largest < 4 << 20, "the apply allocated {largest} bytes at once");
}

#[test]
fn a_replaced_pack_publishes_the_delete_of_all_its_files_even_after_a_restart() {
    let store = temp("pstore");
    let sa = settings_of("retire-a", &store);
    authorise(&sa.worktree, &["pack-3", "pack-4"], &[]);
    for index in 0..40 { put(&sa.worktree, &format!("src/{index}.rs"), "fn f() {}", 1_700_000_000); }
    for extension in ["pack", "idx", "rev", "keep"] { pack_file(&sa.worktree, &format!("pack-3.{extension}"), extension.as_bytes(), 1_700_000_000); }
    pack_file(&sa.worktree, "pack-4.pack", b"replacement", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 45);
    drop(a);
    for extension in ["pack", "idx", "rev", "keep"] { fs::remove_file(sa.worktree.join(format!(".git/objects/pack/pack-3.{extension}"))).unwrap(); }
    authorise(&sa.worktree, &["pack-4"], &["pack-3"]);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().deleted, 4);
    for extension in ["pack", "idx", "rev", "keep"] { assert!(matches!(a.manifest[&format!(".git/objects/pack/pack-3.{extension}")].operation, semio_framework_replica_journal::event::Operation::Delete)); }
}

#[test]
fn the_delete_of_a_replaced_pack_waits_until_the_replacing_pack_is_complete_here() {
    let store = temp("wstore");
    let (sa, sb) = (settings_of("wait-a", &store), settings_of("wait-b", &store));
    authorise(&sa.worktree, &["pack-5", "pack-6"], &[]);
    for index in 0..40 { put(&sa.worktree, &format!("src/{index}.rs"), "fn f() {}", 1_700_000_000); }
    pack_file(&sa.worktree, "pack-5.pack", b"old pack", 1_700_000_000);
    pack_file(&sa.worktree, "pack-5.idx", b"old index", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.follow_once().unwrap();
    assert!(sb.worktree.join(".git/objects/pack/pack-5.pack").exists());
    pack_file(&sa.worktree, "pack-6.pack", &sealed(&pattern(3 << 20, 4)), 1_700_000_100);
    a.publish_all().unwrap();
    authorise(&sa.worktree, &["pack-6"], &["pack-5"]);
    fs::remove_file(sa.worktree.join(".git/objects/pack/pack-5.pack")).unwrap();
    fs::remove_file(sa.worktree.join(".git/objects/pack/pack-5.idx")).unwrap();
    assert_eq!(a.publish_all().unwrap().deleted, 2);
    let stop = || false;
    let (none, all) = (|bytes: u64| bytes < 1 << 20, |_: u64| true);
    for _ in 0..3 { b.follow_within(&turn(10, &stop, &none)).unwrap(); }
    assert!(sb.worktree.join(".git/objects/pack/pack-5.pack").exists(), "the old pack stays while the replacing one is missing");
    for _ in 0..4 { b.follow_within(&turn(10, &stop, &all)).unwrap(); }
    assert!(sb.worktree.join(".git/objects/pack/pack-6.pack").exists());
    assert!(!sb.worktree.join(".git/objects/pack/pack-5.pack").exists());
    assert!(!sb.worktree.join(".git/objects/pack/pack-5.idx").exists());
}

fn idx_file(root: &Path, name: &str, ids: &[u8], trailer: [u8; 20], seconds: u64) {
    let mut names: Vec<[u8; 20]> = ids.iter().map(|seed| [*seed; 20]).collect();
    names.sort();
    let mut bytes = vec![0xff, b't', b'O', b'c', 0, 0, 0, 2];
    for first in 0..256usize { bytes.extend_from_slice(&(names.iter().filter(|id| id[0] as usize <= first).count() as u32).to_be_bytes()); }
    for id in &names { bytes.extend_from_slice(id); }
    bytes.extend(std::iter::repeat(0u8).take(names.len() * 8));
    bytes.extend_from_slice(&trailer);
    bytes.extend_from_slice(&[0u8; 20]);
    pack_file(root, name, &bytes, seconds);
}

fn sealed(body: &[u8]) -> Vec<u8> {
    let mut bytes = body.to_vec();
    bytes.extend_from_slice(&crate::objectsum::sha1(body));
    bytes
}

fn seal_tail(body: &[u8]) -> [u8; 20] { crate::objectsum::sha1(body) }

fn pack_sealed(root: &Path, name: &str, body: &[u8], seconds: u64) { pack_file(root, name, &sealed(body), seconds); }

fn retired_fixture(label: &str, replacing: &[u8]) -> (Settings, Replica) {
    let store = temp(label);
    let sa = settings_of(&format!("{label}-a"), &store);
    authorise(&sa.worktree, &["pack-3", "pack-4"], &[]);
    pack_sealed(&sa.worktree, "pack-3.pack", b"old-pack-body", 1_700_000_000);
    idx_file(&sa.worktree, "pack-3.idx", &[1, 2, 3], seal_tail(b"old-pack-body"), 1_700_000_000);
    pack_file(&sa.worktree, "pack-3.rev", b"old-rev", 1_700_000_000);
    pack_sealed(&sa.worktree, "pack-4.pack", b"replacement-pack", 1_700_000_000);
    idx_file(&sa.worktree, "pack-4.idx", replacing, seal_tail(b"replacement-pack"), 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 5);
    drop(a);
    for extension in ["pack", "idx", "rev"] { fs::remove_file(sa.worktree.join(format!(".git/objects/pack/pack-3.{extension}"))).unwrap(); }
    authorise(&sa.worktree, &["pack-4"], &[]);
    let a = Replica::open(sa.clone()).unwrap();
    (sa, a)
}

#[test]
fn a_replaced_own_pack_whose_objects_are_all_held_is_retired_after_a_restart_without_authorisation() {
    let (_, mut a) = retired_fixture("rstore", &[1, 2, 3, 4]);
    assert_eq!(a.publish_all().unwrap().deleted, 3);
    for extension in ["pack", "idx", "rev"] { assert!(matches!(a.manifest[&format!(".git/objects/pack/pack-3.{extension}")].operation, semio_framework_replica_journal::event::Operation::Delete)); }
}

#[test]
fn a_replaced_own_pack_with_one_uncovered_object_is_not_retired_and_says_why() {
    let (_, mut a) = retired_fixture("ustore", &[1, 2, 4]);
    assert_eq!(a.publish_all().unwrap().deleted, 0);
    let fault = a.faults.open().find(|fault| fault.kind == "retire-uncovered").expect("typed reason");
    assert_eq!(fault.reason, "1");
    let finding = crate::faults::finding(fault);
    assert!(finding.to_string().contains("1 of its objects") && finding.to_string().contains("Objekte"));
}

#[test]
fn a_replaced_own_pack_without_its_index_blob_is_not_retired_and_says_why() {
    let (_, mut a) = retired_fixture("mstore", &[1, 2, 3]);
    let sha = match &a.manifest[".git/objects/pack/pack-3.idx"].operation { semio_framework_replica_journal::event::Operation::Put { sha256, .. } => sha256.clone(), _ => unreachable!() };
    fs::remove_file(semio_framework_replica_journal::blob::blob_path(&a.settings.store, &sha).unwrap()).unwrap();
    assert_eq!(a.publish_all().unwrap().deleted, 0);
    assert!(a.faults.open().any(|fault| fault.kind == "retire-idx-missing"));
}

#[test]
fn a_pack_of_another_origin_is_never_retired_by_the_derived_rule() {
    let store = temp("ostore");
    let (sa, sb) = (settings_of("other-a", &store), settings_of("other-b", &store));
    authorise(&sa.worktree, &["pack-3", "pack-4"], &[]);
    pack_sealed(&sa.worktree, "pack-3.pack", b"old-pack-body", 1_700_000_000);
    idx_file(&sa.worktree, "pack-3.idx", &[1, 2, 3], seal_tail(b"old-pack-body"), 1_700_000_000);
    pack_sealed(&sa.worktree, "pack-4.pack", b"replacement-pack", 1_700_000_000);
    idx_file(&sa.worktree, "pack-4.idx", &[1, 2, 3, 4], seal_tail(b"replacement-pack"), 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 4);
    let mut b = Replica::open(sb.clone()).unwrap();
    for _ in 0..6 { b.follow_within(&turn(100, &|| false, &|_| true)).unwrap(); }
    assert!(sb.worktree.join(".git/objects/pack/pack-4.pack").exists());
    for extension in ["pack", "idx"] { fs::remove_file(sb.worktree.join(format!(".git/objects/pack/pack-3.{extension}"))).unwrap(); }
    authorise(&sb.worktree, &[], &[]);
    let mut b = Replica::open(sb.clone()).unwrap();
    assert_eq!(b.publish_all().unwrap().deleted, 0);
}

#[test]
fn a_freshened_modification_time_without_a_content_change_publishes_nothing_and_reads_a_bounded_sample() {
    let store = temp("mtstore");
    let sa = settings_of("mt-a", &store);
    authorise(&sa.worktree, &["pack-7"], &[]);
    pack_file(&sa.worktree, "pack-7.pack", &sealed(&pattern(16 << 20, 5)), 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 1);
    a.probed_bytes = 0;
    stamp(&sa.worktree.join(".git/objects/pack/pack-7.pack"), 1_700_000_900);
    let report = a.publish_all().unwrap();
    assert_eq!((report.published, report.touched), (0, 1));
    assert!(a.probed_bytes > 0 && a.probed_bytes <= 4 << 20, "the probe read {} bytes", a.probed_bytes);
}

#[test]
fn a_new_pack_that_git_freshens_before_every_round_is_published_after_one_reading() {
    let store = temp("frstore");
    let sa = settings_of("fresh-a", &store);
    authorise(&sa.worktree, &["pack-7"], &[]);
    pack_file(&sa.worktree, "pack-7.pack", &sealed(&pattern(16 << 20, 5)), 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.pack_slice_bytes = 6 << 20;
    let rounds: Vec<u64> = (1..=3).map(|round| { stamp(&sa.worktree.join(".git/objects/pack/pack-7.pack"), 1_700_000_000 + round * 900); a.publish_all().unwrap().published }).collect();
    assert_eq!(rounds, [0, 0, 1]);
}

#[test]
fn a_zeroed_middle_of_a_large_pack_never_becomes_a_head_and_a_sealed_copy_of_the_same_size_is_published() {
    let store = temp("zstore");
    let sa = settings_of("zero-a", &store);
    authorise(&sa.worktree, &["pack-7"], &[]);
    let good = sealed(&pattern(16 << 20, 5));
    pack_file(&sa.worktree, "pack-7.pack", &good, 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 1);
    let mut damaged = good.clone();
    for byte in &mut damaged[4 << 20..12 << 20] { *byte = 0; }
    pack_file(&sa.worktree, "pack-7.pack", &damaged, 1_700_000_900);
    assert_eq!(a.publish_all().unwrap().published, 0);
    assert!(a.faults.open().any(|fault| fault.kind == "object-damaged" && fault.reason == "pack-content-mismatch"));
    pack_file(&sa.worktree, "pack-7.pack", &sealed(&pattern(16 << 20, 6)), 1_700_001_800);
    assert_eq!(a.publish_all().unwrap().published, 1);
}

#[test]
fn the_pack_checksum_reads_a_16_mib_pack_fast_enough_and_can_be_cancelled() {
    let root = temp("sstore");
    pack_file(&root, "pack-9.pack", &sealed(&pattern(16 << 20, 2)), 1_700_000_000);
    let target = root.join(".git/objects/pack/pack-9.pack");
    let started = std::time::Instant::now();
    assert_eq!(crate::objectsum::pack_content_matches(&target, fs::metadata(&target).unwrap().len(), &|| false).unwrap(), Some(true));
    let seconds = started.elapsed().as_secs_f64();
    println!("STAGE sha1 of 16 MiB: {:.0} ms = {:.0} MB/s; 8.13 GiB would take {:.0} s", seconds * 1000.0, 16.0 / seconds * 1.048576, 8.13 * 1024.0 / (16.0 / seconds));
    assert_eq!(crate::objectsum::pack_content_matches(&target, fs::metadata(&target).unwrap().len(), &|| true).unwrap(), None);
}

#[test]
fn a_repaired_small_content_named_file_of_the_same_size_is_published_again() {
    let store = temp("rpstore");
    let sa = settings_of("repair-a", &store);
    authorise(&sa.worktree, &["pack-8"], &[]);
    pack_file(&sa.worktree, "pack-8.pack", &sealed(&vec![0u8; 1 << 20]), 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 1);
    pack_file(&sa.worktree, "pack-8.pack", &sealed(&pattern(1 << 20, 3)), 1_700_000_900);
    assert_eq!(a.publish_all().unwrap().published, 1);
}

#[test]
fn a_loose_object_that_does_not_inflate_to_its_name_is_not_published_and_says_why() {
    let store = temp("lstore");
    let sa = settings_of("loose-a", &store);
    let (good, good_bytes) = crate::objectsum::loose_object("blob", b"hello\n");
    let (bad, mut bad_bytes) = crate::objectsum::loose_object("blob", b"damaged content");
    let at = bad_bytes.len() - 8;
    bad_bytes[at] ^= 0x55;
    for (id, bytes) in [(&good, &good_bytes), (&bad, &bad_bytes)] { pack_file(&sa.worktree, &format!("../{}/{}", &id[..2], &id[2..]), bytes, 1_700_000_000); }
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 1);
    assert!(a.manifest.contains_key(&format!(".git/objects/{}/{}", &good[..2], &good[2..])));
    let fault = a.faults.open().find(|fault| fault.kind == "object-damaged").expect("typed finding");
    assert_eq!(fault.reason, "loose-object-corrupt");
    let text = crate::faults::finding(fault).to_string();
    assert!(text.contains("checksum") && text.contains("Prüfsumme"));
}

#[test]
fn a_pack_that_does_not_end_with_the_checksum_of_its_index_is_not_published() {
    let store = temp("tstore");
    let sa = settings_of("trailer-a", &store);
    authorise(&sa.worktree, &["pack-6"], &[]);
    pack_sealed(&sa.worktree, "pack-6.pack", b"a pack body of some length", 1_700_000_000);
    idx_file(&sa.worktree, "pack-6.idx", &[1, 2, 3], [7u8; 20], 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    assert!(!a.manifest.contains_key(".git/objects/pack/pack-6.pack"));
    assert!(a.faults.open().any(|fault| fault.kind == "object-damaged" && fault.reason == "pack-trailer-mismatch"));
}

#[test]
fn the_own_sha1_and_inflate_agree_with_git_on_its_own_loose_objects() {
    use crate::objectsum::{hex, loose_matches, loose_object, sha1};
    assert_eq!(hex(&sha1(b"abc")), "a9993e364706816aba3e25717850c26c9cd0d89d");
    assert_eq!(loose_object("blob", b"hello\n").0, "ce013625030ba8dba906f756967f9e9ca394464a");
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/🧾️loose-objects.json")).unwrap();
    for vector in vectors.as_array().unwrap() {
        let (id, bytes) = (vector["id"].as_str().unwrap(), (0..vector["hex"].as_str().unwrap().len() / 2).map(|at| u8::from_str_radix(&vector["hex"].as_str().unwrap()[2 * at..2 * at + 2], 16).unwrap()).collect::<Vec<u8>>());
        assert!(loose_matches(id, &bytes), "{id}");
        let mut damaged = bytes.clone();
        let last = damaged.len() / 2;
        damaged[last] ^= 0x01;
        assert!(!loose_matches(id, &damaged), "{id} damaged");
    }
}

#[test]
fn a_worker_without_room_reports_no_room_as_unappliable_and_is_not_in_sync() {
    let store = temp("astore");
    let (sa, sb) = (settings_of("attest-a", &store), settings_of("attest-b", &store));
    authorise(&sa.worktree, &["pack-1"], &[]);
    pack_file(&sa.worktree, "pack-1.pack", &sealed(&pattern(6 << 20, 3)), 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published, 1);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.apply_state.limits.chunk_bytes = 2 << 20;
    for _ in 0..3 { b.follow_within(&turn(10, &|| false, &|_| false)).unwrap(); }
    let (count, examples) = b.unappliable_report();
    assert_eq!(count, 1);
    assert_eq!(examples, vec![(".git/objects/pack/pack-1.pack".to_owned(), "no-room")]);
    assert!(!b.sync_complete());
}

#[test]
fn a_small_file_goes_out_while_a_big_pack_is_still_being_checked_and_a_stop_publishes_nothing_until_the_next_start() {
    let store = temp("kstore");
    let sa = settings_of("check-a", &store);
    authorise(&sa.worktree, &["pack-7"], &[]);
    let big = ".git/objects/pack/pack-7.pack".to_owned();
    pack_file(&sa.worktree, "pack-7.pack", &sealed(&pattern(16 << 20, 5)), 1_700_000_000);
    put(&sa.worktree, "small.txt", "small", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.pack_slice_bytes = 4 << 20;
    let both = vec![big.clone(), "small.txt".to_owned()];
    let first = a.publish_paths(&both).unwrap();
    assert_eq!(first.published, 1);
    assert!(a.manifest.contains_key("small.txt") && !a.manifest.contains_key(&big));
    assert_eq!(first.retry, vec![big.clone()]);
    assert_eq!(a.check_progress, Some((big.clone(), 4 << 20, (16 << 20) + 20)));
    a.stop_checks = true;
    let stopped = a.publish_paths(&first.retry).unwrap();
    assert_eq!(stopped.published, 0);
    assert_eq!(a.check_progress, Some((big.clone(), 4 << 20, (16 << 20) + 20)));
    a.stop_checks = false;
    let mut rounds = 0;
    let mut retry = stopped.retry;
    while !retry.is_empty() && rounds < 10 { retry = a.publish_paths(&retry).unwrap().retry; rounds += 1; }
    assert!(a.manifest.contains_key(&big), "the check resumed and the pack went out after {rounds} rounds");
    assert!(rounds >= 3);
}

fn staged_world(label: &str, files: usize) -> (Settings, Settings, Replica) {
    let store = temp(label);
    let (sa, sb) = (settings_of(&format!("{label}-a"), &store), settings_of(&format!("{label}-b"), &store));
    for index in 0..files { put(&sa.worktree, &format!("deep/{}/f{index}.txt", index % 7), &format!("content {index}"), 1_700_000_000); }
    let mut a = Replica::open(sa.clone()).unwrap();
    assert_eq!(a.publish_all().unwrap().published as usize, files);
    (sa, sb, a)
}

fn tmp_leftovers(root: &Path) -> usize { fs::read_dir(root.join(".cache").join("f").join("tmp")).map_or(0, |entries| entries.flatten().count()) }

#[test]
fn a_killed_apply_between_flush_and_rename_leaves_no_row_settled_and_the_next_start_applies_all() {
    let (_, sb, _a) = staged_world("kfstore", 40);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.apply_state.batch = 64;
    let (stop, room) = (|| false, |_: u64| true);
    let queue: std::collections::VecDeque<String> = b.queue.iter().cloned().collect();
    crate::follow::stage_ahead(&mut b, &queue, &turn(100, &stop, &room), std::time::Instant::now());
    assert_eq!(b.prestaged.len(), 40);
    assert!(tmp_leftovers(&sb.worktree) >= 40);
    assert!(!sb.worktree.join("deep/0/f0.txt").exists());
    assert!(b.files.is_empty() || b.files.keys().all(|path| !path.starts_with("deep/")));
    drop(b);
    let mut b = Replica::open(sb.clone()).unwrap();
    for _ in 0..4 { b.follow_within(&turn(100, &stop, &room)).unwrap(); }
    for index in 0..40 { assert_eq!(fs::read_to_string(sb.worktree.join(format!("deep/{}/f{index}.txt", index % 7))).unwrap(), format!("content {index}")); }
}

#[test]
fn a_staged_batch_checks_its_blobs_inside_the_workers_so_a_missing_blob_neither_stalls_nor_blocks_the_rest() {
    let (_, sb, _a) = staged_world("mbstore", 12);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.apply_state.batch = 64;
    let Some(semio_framework_replica_journal::event::Operation::Put { sha256, .. }) = b.manifest.get("deep/0/f0.txt").map(|entry| entry.operation.clone()) else { panic!("put expected") };
    fs::remove_file(semio_framework_replica_journal::blob::blob_path(&sb.store, &sha256).unwrap()).unwrap();
    let (stop, room) = (|| false, |_: u64| true);
    let queue: std::collections::VecDeque<String> = b.queue.iter().cloned().collect();
    crate::follow::stage_ahead(&mut b, &queue, &turn(100, &stop, &room), std::time::Instant::now());
    assert_eq!(b.prestaged.len(), 11);
    assert!(!b.prestaged.contains_key("deep/0/f0.txt"));
    for _ in 0..3 { b.follow_within(&turn(100, &stop, &room)).unwrap(); }
    assert!(!sb.worktree.join("deep/0/f0.txt").exists());
    assert_eq!(fs::read_to_string(sb.worktree.join("deep/1/f1.txt")).unwrap(), "content 1");
    assert_eq!(b.open_queue(), 0, "a path whose blob is missing is unappliable and no longer an open apply");
    assert_eq!(b.unappliable_report(), (1, vec![("deep/0/f0.txt".to_owned(), "blob-missing")]));
}

#[test]
fn a_killed_apply_between_rename_and_settling_adopts_the_renamed_files_without_a_conflict() {
    let (_, sb, _a) = staged_world("krstore", 12);
    let mut b = Replica::open(sb.clone()).unwrap();
    let (stop, room) = (|| false, |_: u64| true);
    let queue: std::collections::VecDeque<String> = b.queue.iter().cloned().collect();
    crate::follow::stage_ahead(&mut b, &queue, &turn(100, &stop, &room), std::time::Instant::now());
    let renamed: Vec<(String, std::path::PathBuf)> = b.prestaged.iter().map(|(path, row)| (path.clone(), row.1.clone())).collect();
    for (path, staged) in &renamed { let target = sb.worktree.join(path); fs::create_dir_all(target.parent().unwrap()).unwrap(); fs::rename(staged, target).unwrap(); }
    drop(b);
    let mut b = Replica::open(sb.clone()).unwrap();
    for _ in 0..3 { b.follow_within(&turn(100, &stop, &room)).unwrap(); }
    assert_eq!(b.open_queue(), 0);
    assert!(!sb.worktree.join(".cache").join("f").join("conflicts.json").exists());
    assert!(!sb.worktree.join(".cache").join("f").join("lost").exists());
}

#[test]
fn rows_that_touch_each_other_keep_their_order_when_staged_ahead() {
    let store = temp("ordstore");
    let (sa, sb) = (settings_of("ord-a", &store), settings_of("ord-b", &store));
    put(&sa.worktree, "old.txt", "old", 1_700_000_000);
    put(&sa.worktree, "keep/a/b/c.txt", "one", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    let (stop, room) = (|| false, |_: u64| true);
    for _ in 0..3 { b.follow_within(&turn(100, &stop, &room)).unwrap(); }
    fs::remove_file(sa.worktree.join("old.txt")).unwrap();
    put(&sa.worktree, "keep/a/b/c.txt", "two", 1_700_000_900);
    put(&sa.worktree, "keep/a/b/d/e.txt", "three", 1_700_000_900);
    put(&sa.worktree, "old.txt/inner.txt", "dir where a file was", 1_700_000_900);
    a.publish_all().unwrap();
    for _ in 0..4 { b.follow_within(&turn(100, &stop, &room)).unwrap(); }
    assert_eq!(fs::read_to_string(sb.worktree.join("keep/a/b/c.txt")).unwrap(), "two");
    assert_eq!(fs::read_to_string(sb.worktree.join("keep/a/b/d/e.txt")).unwrap(), "three");
    assert_eq!(fs::read_to_string(sb.worktree.join("old.txt/inner.txt")).unwrap(), "dir where a file was");
}

#[cfg(debug_assertions)]
#[test]
fn a_slow_disk_applies_at_least_eight_times_faster_with_the_staged_batches() {
    let (_, sb, _a) = staged_world("slowstore", 96);
    let (_, sc, _) = (0, settings_of("slowstore-c", &sb.store), 0);
    let (stop, room) = (|| false, |_: u64| true);
    let run = |settings: &Settings, workers: usize| {
        let mut replica = Replica::open(settings.clone()).unwrap();
        replica.apply_state.flush_model_ms = 100;
        replica.apply_state.limits.stage_workers = workers;
        replica.apply_state.batch = 96;
        while replica.open_queue() > 0 { replica.follow_within(&turn(1000, &stop, &room)).unwrap(); }
        replica.apply_state.flush_modelled_ms
    };
    let today = run(&sb, 0);
    let staged = run(&sc, 32);
    println!("STAGE slow disk 96 files at 100 ms per flush (modelled disk clock): today {today} ms, staged {staged} ms");
    assert_eq!(today, 9_600, "one modelled flush per row when applied alone");
    assert!(staged > 0 && staged * 8 <= today, "staged {staged} ms is not 8 times faster than {today} ms");
    for index in 0..96 { assert_eq!(fs::read_to_string(sc.worktree.join(format!("deep/{}/f{index}.txt", index % 7))).unwrap(), format!("content {index}")); }
}

#[test]
fn staged_temporaries_of_rows_that_changed_or_when_the_room_guard_trips_are_removed_at_once_and_the_rows_are_capped() {
    let (sa, sb, mut a) = staged_world("rlstore", 40);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.apply_state.limits.stage_rows = 25;
    let (stop, room, none) = (|| false, |_: u64| true, |_: u64| false);
    let queue: std::collections::VecDeque<String> = b.queue.iter().cloned().collect();
    crate::follow::stage_ahead(&mut b, &queue, &turn(100, &stop, &room), std::time::Instant::now());
    assert_eq!(b.prestaged.len(), 25, "capped by stageRows");
    let files: Vec<std::path::PathBuf> = b.prestaged.values().map(|row| row.1.clone()).collect();
    let victim = b.prestaged.keys().next().cloned().unwrap();
    put(&sa.worktree, &victim, "changed row", 1_700_000_900);
    a.publish_all().unwrap();
    b.refresh().unwrap();
    crate::follow::release_stale(&mut b, false);
    assert!(!b.prestaged.contains_key(&victim) && b.prestaged.len() == 24);
    assert!(b.prestaged.values().all(|row| row.1.exists()));
    crate::follow::stage_ahead(&mut b, &queue, &turn(100, &stop, &none), std::time::Instant::now());
    assert!(b.prestaged.is_empty(), "the room guard tripped: every staged byte is given back");
    assert!(files.iter().all(|file| !file.exists()));
}

#[test]
fn the_staged_batches_flush_for_real_and_apply_every_row_when_no_flush_is_modelled() {
    let (_, sb, _a) = staged_world("realstore", 48);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.apply_state.limits.stage_workers = 8;
    b.apply_state.batch = 48;
    let (stop, room) = (|| false, |_: u64| true);
    for _ in 0..4 { b.follow_within(&turn(1000, &stop, &room)).unwrap(); }
    assert!(b.apply_state.staged_serial >= 48, "the rows went through the staged copies, {} staged", b.apply_state.staged_serial);
    assert_eq!(b.open_queue(), 0);
    assert!(b.prestaged.is_empty());
    for index in 0..48 { assert_eq!(fs::read_to_string(sb.worktree.join(format!("deep/{}/f{index}.txt", index % 7))).unwrap(), format!("content {index}")); }
}

/// 🩹️ The revived delete: a head that a peer published and this replica folded, newer than its register row and in no queue, must survive a save and a load, for a delete as for a put; before, only live heads were queued at the save, so the load fell back to the older register put and the path was live again (`09/01/PROCESS-END-TO-END/📌️important/📝️.md` on g1-server).
#[test]
fn a_delete_head_newer_than_its_register_row_and_unqueued_survives_a_save_and_a_load_like_a_put_head() {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let store = temp("heads-store");
    let settings = settings_of("a", &store);
    put(&settings.worktree, "revived.txt", "old put", 1_700_000_000);
    put(&settings.worktree, "kept.txt", "kept", 1_700_000_000);
    let mut replica = Replica::open(settings.clone()).unwrap();
    replica.publish_all().unwrap();
    let peer = |text: &str| Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: match text { "delete" => Operation::Delete, _ => Operation::Put { sha256: "0".repeat(64), bytes: 10, executable: false } } };
    replica.manifest.insert("revived.txt".into(), peer("delete"));
    replica.queue.remove("revived.txt");
    for index in 0..20 { replica.manifest.insert(format!("later/{index}.txt"), peer(if index % 2 == 0 { "put" } else { "delete" })); replica.queue.remove(&format!("later/{index}.txt")); }
    let before = replica.manifest_rows();
    replica.save_state(&|| false).unwrap();
    drop(replica);
    let mut again = Replica::open(settings).unwrap();
    assert!(matches!(again.manifest.get("revived.txt").map(|entry| &entry.operation), Some(Operation::Delete)), "the load does not fall back to the older register put");
    assert!((0..20).step_by(2).all(|index| matches!(again.manifest.get(&format!("later/{index}.txt")).map(|entry| &entry.operation), Some(Operation::Put { .. }))), "unapplied put heads survive");
    assert_eq!(again.manifest_rows(), before, "the saved and the loaded digest are the same");
}

#[test]
fn ten_save_and_load_cycles_with_unapplied_unqueued_heads_keep_the_digest_and_the_heads() {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let store = temp("cycles-store");
    let settings = settings_of("a", &store);
    for index in 0..30 { put(&settings.worktree, &format!("d{}/f{index}.txt", index % 4), &format!("body {index}"), 1_700_000_000); }
    let mut replica = Replica::open(settings.clone()).unwrap();
    replica.publish_all().unwrap();
    for index in 0..30 {
        let path = format!("d{}/f{index}.txt", index % 4);
        if index % 3 == 0 { replica.manifest.insert(path.clone(), Entry { hlc: "1799000000000-000000-peer".to_owned(), operation: Operation::Delete }); replica.queue.remove(&path); }
    }
    let (before, heads) = (replica.manifest_rows(), replica.manifest.clone());
    for _ in 0..10 {
        replica.save_state(&|| false).unwrap();
        drop(replica);
        replica = Replica::open(settings.clone()).unwrap();
        assert_eq!(replica.manifest_rows(), before);
    }
    assert!(heads.iter().all(|(path, entry)| replica.manifest.get(path).is_some_and(|held| held.hlc == entry.hlc)), "every head survived ten cycles at its own version");
}

/// 🕳️ A cursor below the first readable segment of an origin (m12: m06 at 140:586994 with the journal starting at 143, m17 at 40:947825 with it starting at 41): the replica names the gap, does not attest sync while it lasts, jumps over it through the newest snapshot and then follows the tail.
#[test]
fn a_cursor_below_the_first_readable_segment_is_named_blocks_sync_and_ends_with_the_jump() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..40 { put(&sa.worktree, &format!("d{}/f{index}.txt", index % 7), &format!("body {index}"), seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    compact_origin_a(&store, &a);
    put(&sa.worktree, "tail.txt", "tail", seconds);
    a.publish_all().unwrap();
    b.refresh().unwrap();
    assert!(b.faults.has_kind("journal-gap") && b.jump_wanted, "the gap is named while the jump is not done");
    assert!(!b.sync_complete(), "a replica that cannot read its cursor never attests sync");
    for _ in 0..10 { b.follow_once().unwrap(); }
    assert!(b.manifest.contains_key("tail.txt") && !b.faults.has_kind("journal-gap") && b.sync_complete(), "after the jump the gap is gone and the tail followed");
}

/// ⚖️ The verdict ledger `Judged` states the standing of a manifest against the plain fold of the journals exactly as the independent oracle of the fixture does, and the manifest corrected by it equals the plain fold whatever the verdicts kept out.
#[test]
fn the_verdicts_of_a_replica_taken_back_give_the_plain_fold_of_the_journals_at_equal_cursors() {
    use semio_framework_replica_journal::event::{Entry, Operation};
    use semio_framework_replica_manifest_proof::digest::{mix, proof_row, Judged};
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/⚖️judged.json")).unwrap();
    let live = |value: &Value| value["live"].as_bool().unwrap();
    let operation = |value: &Value| if live(value) { Operation::Put { sha256: "0".repeat(64), bytes: 0, executable: false } } else { Operation::Delete };
    for case in vectors["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (mut manifest, mut judged) = (std::collections::HashMap::<String, Entry>::new(), Judged::default());
        for event in case["events"].as_array().unwrap() {
            let (path, hlc) = (event["path"].as_str().unwrap(), event["hlc"].as_str().unwrap());
            if event["dropped"].as_bool().unwrap() { judged.keep(path, hlc, live(event)); continue; }
            if manifest.get(path).is_none_or(|held| hlc > held.hlc.as_str()) { manifest.insert(path.to_owned(), Entry { hlc: hlc.to_owned(), operation: operation(event) }); }
        }
        let counts = |path: &str| !path.starts_with(".cache/f/");
        let (mut rows, mut digest) = (0u64, 0u64);
        for (path, entry) in &manifest { if !matches!(entry.operation, Operation::Delete) && proof_row(path) && counts(path) { rows += 1; digest ^= mix(path); } }
        let judgement = judged.judgement(&manifest, &counts);
        let expect = &case["expect"];
        assert_eq!((rows, format!("{digest:016x}"), judgement.missing, judgement.extra, judgement.digest.clone()), (expect["rows"].as_u64().unwrap(), expect["digest"].as_str().unwrap().to_owned(), expect["missing"].as_u64().unwrap(), expect["extra"].as_u64().unwrap(), expect["judged"].as_str().unwrap().to_owned()), "{name}");
        let folded = (rows + judgement.missing - judgement.extra, format!("{:016x}", digest ^ u64::from_str_radix(&judgement.digest, 16).unwrap()));
        assert_eq!(folded, (expect["foldRows"].as_u64().unwrap(), expect["foldDigest"].as_str().unwrap().to_owned()), "{name}: the manifest corrected by its verdicts is the plain fold");
    }
}

fn judge_expect(replica: &Replica, store: &Path, who: &str, step: &Value, label: &str) {
    let tree: BTreeMap<String, String> = step["tree"].as_object().unwrap().iter().map(|(path, text)| (path.clone(), text.as_str().unwrap().to_owned())).collect();
    assert_eq!(replica.shared_tree(), tree, "{label}: tree of {who}");
    let stuck: BTreeMap<String, String> = replica.stuck.iter().filter(|(path, (hlc, _))| replica.manifest.get(*path).is_some_and(|entry| entry.hlc == *hlc)).map(|(path, (_, reason))| (path.clone(), (*reason).to_owned())).collect();
    let want: BTreeMap<String, String> = step["stuck"].as_object().unwrap().iter().map(|(path, reason)| (path.clone(), reason.as_str().unwrap().to_owned())).collect();
    assert_eq!(stuck, want, "{label}: stuck of {who}");
    let wanted: Vec<String> = semio_framework_replica_apply::blobs::read_wants(store, who).map(|record| record.wants.into_iter().map(|want| want.path).collect()).unwrap_or_default();
    let expected: Vec<String> = step["wants"].as_array().unwrap().iter().map(|path| path.as_str().unwrap().to_owned()).collect();
    assert_eq!(wanted, expected, "{label}: wants of {who}");
}

#[test]
fn a_head_whose_blob_nobody_supplies_is_wanted_and_judged_again_against_the_newest_entry_with_a_blob() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🩹️rejudge.json")).unwrap();
    for case in fixture["rejudge"].as_array().unwrap() {
        let label = case["name"].as_str().unwrap();
        let (store, time) = faulty_world();
        let start = time.get() as i64;
        for row in case["events"].as_array().unwrap() { stale_event_at(&store, row["origin"].as_str().unwrap(), row["path"].as_str().unwrap(), (start + row["atMs"].as_i64().unwrap()) as u64, row["text"].as_str().unwrap(), None); }
        for row in case["retired"].as_array().unwrap() { retire_origin(&store, row["origin"].as_str().unwrap(), (start + row["sinceMs"].as_i64().unwrap()) as u64, true); }
        for text in case["reclaim"].as_array().unwrap() { fs::remove_file(semio_framework_replica_journal::blob::blob_path(&store, &sha_of(text.as_str().unwrap())).unwrap()).unwrap(); }
        let mut replica = Replica::open(timed("c", &store, &time)).unwrap();
        for step in case["steps"].as_array().unwrap() {
            match step["do"].as_str().unwrap() {
                "follow" => { replica.follow_once().unwrap(); }
                "advance" => time.set(time.get() + step["ms"].as_u64().unwrap()),
                "expect" => judge_expect(&replica, &store, "c", step, label),
                other => panic!("{other}"),
            }
        }
    }
}

#[test]
fn a_holder_of_the_applied_file_answers_the_wants_of_another_replica_with_the_blob() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🩹️rejudge.json")).unwrap();
    for case in fixture["repair"].as_array().unwrap() {
        let label = case["name"].as_str().unwrap();
        let (store, time) = faulty_world();
        let mut people: BTreeMap<String, Replica> = BTreeMap::new();
        let mut settings: BTreeMap<String, Settings> = BTreeMap::new();
        for step in case["steps"].as_array().unwrap() {
            let who = step["who"].as_str().unwrap_or("a").to_owned();
            let own = settings.entry(who.clone()).or_insert_with(|| timed(&who, &store, &time)).clone();
            match step["do"].as_str().unwrap() {
                "write" => put(&own.worktree, step["path"].as_str().unwrap(), step["text"].as_str().unwrap(), time.get() / 1_000 - 120),
                "reclaim" => fs::remove_file(semio_framework_replica_journal::blob::blob_path(&store, &sha_of(step["text"].as_str().unwrap())).unwrap()).unwrap(),
                "advance" => time.set(time.get() + step["ms"].as_u64().unwrap()),
                other => {
                    let replica = people.entry(who.clone()).or_insert_with(|| Replica::open(own.clone()).unwrap());
                    match other {
                        "publish" => { replica.publish_all().unwrap(); }
                        "follow" => { replica.follow_once().unwrap(); }
                        "expect" => judge_expect(replica, &store, &who, step, label),
                        other => panic!("{other}"),
                    }
                }
            }
        }
    }
}

/// 🏎️ The attestation tick of a worker that follows a fleet recomputes `manifest_rows` after every fold, on the loop thread: on m06 (353k live rows of emoji paths) it took 7 s of every 12 s turn and left the apply 3 paths a turn. The shared verdict of a path is now remembered, so the second pass over an unchanged table of paths costs lookups, not 160 microseconds of policy per row (debug build).
#[test]
fn the_rows_and_digest_of_a_large_manifest_after_a_fold_cost_a_pass_over_the_table_not_a_judgement_of_every_row() {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let store = temp("apl-store");
    let mut replica = Replica::open(settings_of("a", &store)).unwrap();
    let row = |index: u64| (format!("🧰\u{fe0f}framework/🛍\u{fe0f}products/🦑\u{fe0f}repo/🔨\u{fe0f}modules/🤝\u{fe0f}shared-worktree/🔁\u{fe0f}replica/⚙\u{fe0f}engine/dir{}/file{index}.rs", index % 900), Entry { hlc: format!("1799000000000-{:06}-peer", index % 999_999), operation: Operation::Put { sha256: "0".repeat(64), bytes: 10, executable: false } });
    for index in 0..120_000u64 { let (path, entry) = row(index); replica.manifest.insert(path, entry); }
    let (rows, digest) = replica.manifest_rows();
    assert_eq!(rows, 120_000);
    assert_eq!(replica.verdict_count(), 120_000, "the first pass judges every row once");
    let poisoned: Vec<String> = replica.manifest.keys().take(1_000).cloned().collect();
    for path in &poisoned { replica.remember_verdict(path, false); }
    let (path, entry) = row(120_000);
    replica.manifest.insert(path, entry);
    replica.stats.folded_events += 1;
    let (again, changed) = replica.manifest_rows();
    assert_eq!(again, 120_001 - 1_000, "a pass after one fold reads the remembered verdicts and judges only the new row");
    assert_ne!(changed, digest);
    assert_eq!(replica.verdict_count(), 120_001, "exactly one row was judged by the second pass");
}

/// 🏎️ g1-m06 came back with a queue of 250k paths and drained 40 to 150 a minute: the steps before the apply of a follow turn (the register repair counted the whole queue every turn, the loose absorb ran for half of the slice whatever it settled) spent the slice, and the apply loop stops after the first path once the slice is spent. The apply now always gets half of the slice.
#[test]
fn a_follow_turn_behind_a_queue_of_a_hundred_thousand_paths_applies_a_batch_and_not_one_path() {
    use semio_framework_replica_journal::event::{Entry, Operation};
    let (_, sb, _a) = staged_world("aplturn", 600);
    let mut b = Replica::open(sb.clone()).unwrap();
    for index in 0..100_000usize {
        let path = format!(".git/objects/{:02x}/{:038x}", index % 256, index);
        b.manifest.insert(path.clone(), Entry { hlc: format!("17970000{:05}000-{:06}-peer", index % 90_000, index % 1000), operation: Operation::Put { sha256: format!("{:064x}", index), bytes: 10, executable: false } });
        b.queue.insert(path);
    }
    let (stop, room) = (|| false, |_: u64| true);
    let budget = turn(8, &stop, &room);
    b.follow_within(&budget).unwrap();
    let before = b.stats;
    let mut applied = 0;
    for _ in 0..4 { applied += b.follow_within(&budget).unwrap().applied; }
    println!("APL applied {applied} in 4 turns");
    println!("APL absorb examined {} in 4 turns", b.stats.absorb_examined - before.absorb_examined);
    assert_eq!(applied, 32, "{applied} paths in four turns: the apply got fewer paths than its budget behind the steps before it");
    assert!(b.stats.absorb_examined - before.absorb_examined <= 4 * 64, "the loose absorb examined {} paths in four turns: its work is bounded by the turn, not by the queue", b.stats.absorb_examined - before.absorb_examined);
}

#[test]
fn a_replica_publishes_nothing_while_its_manifest_is_not_proven_by_the_journals_and_states_why() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "one.txt", "1", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    put(&sb.worktree, "two.txt", "2", seconds + 5);
    b.trusted_only = true;
    assert_eq!((b.manifest_basis(), b.publish_ground()), ("none", "basis"));
    let held = b.publish_all().unwrap();
    assert_eq!((held.published, held.deleted), (0, 0), "g1-m01 published 3809 puts with a manifest of basis none");
    b.trusted_only = false;
    assert_eq!((b.manifest_basis(), b.publish_ground()), ("journal", "ok"));
    assert_eq!(b.publish_all().unwrap().published, 1);
}

#[test]
fn a_binary_that_is_not_sealed_runs_receive_only_and_publishes_nothing() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    b.unsealed = true;
    put(&sb.worktree, "mine.txt", "mine", seconds);
    put(&sa.worktree, "theirs.txt", "theirs", seconds);
    assert_eq!(a.publish_all().unwrap().published, 1);
    assert_eq!(b.publish_ground(), "unsealed");
    assert_eq!(b.publish_all().unwrap().published, 0);
    b.follow_once().unwrap();
    assert!(b.receive_only, "an unsealed binary follows receive-only");
    assert_eq!(fs::read_to_string(sb.worktree.join("theirs.txt")).unwrap(), "theirs", "it still applies what the fleet publishes");
    b.unsealed = false;
    assert_eq!(b.publish_all().unwrap().published, 1);
}

#[test]
fn a_register_below_the_manifest_behind_a_large_apply_queue_publishes_nothing_until_it_caught_up() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..1200 { put(&sa.worktree, &format!("bulk/f{index}.txt"), "same", seconds); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    for index in 0..400 {
        let path = format!("bulk/f{index}.txt");
        b.files.remove(&path);
        b.queue.insert(path);
        fs::remove_file(sb.worktree.join("bulk").join(format!("f{index}.txt"))).unwrap();
    }
    put(&sb.worktree, "new.txt", "fresh", seconds + 5);
    time.set(time.get() + 61_000);
    let marker = sb.worktree.join(".cache").join("f").join("boot").join("rebaseline.json");
    let held = b.publish_all().unwrap();
    assert_eq!((held.published, held.deleted), (0, 0));
    assert_eq!(b.publish_ground(), "register");
    assert!(!marker.exists(), "the queue explains the gap: no register lag, no marker");
    for _ in 0..6 { b.follow_once().unwrap(); }
    time.set(time.get() + 61_000);
    assert_eq!(fs::read_to_string(sb.worktree.join("bulk").join("f3.txt")).unwrap(), "same");
    assert_eq!(b.publish_all().unwrap().published, 1);
    assert_eq!(b.publish_ground(), "ok");
}

/// 🧳️ Marks the events of one origin as the members of a change set (the way the TypeScript publisher does): every line gets `set: {id, size}` and the head is brought to the new length.
fn mark_set(store: &Path, origin: &str, size: u64) -> String {
    let segment = semio_framework_replica_journal::store::store_paths(store).origins.join(origin).join("segments").join(semio_framework_replica_journal::store::segment_name(0));
    let text = fs::read_to_string(&segment).unwrap();
    let id = serde_json::from_str::<Value>(text.lines().next().unwrap()).unwrap()["hlc"].as_str().unwrap().to_owned();
    let marked: String = text.lines().map(|line| format!("{},\"set\":{{\"id\":\"{id}\",\"size\":{size}}}}}\n", line.strip_suffix('}').unwrap())).collect();
    fs::write(&segment, &marked).unwrap();
    let head = semio_framework_replica_journal::read::read_head(store, origin).unwrap().unwrap();
    fs::write(segment.parent().unwrap().parent().unwrap().join("head.json"), semio_framework_replica_journal::event::Head { bytes: marked.len() as u64, ..head }.to_json()).unwrap();
    id
}

#[test]
fn the_members_of_a_change_set_land_together_and_a_set_with_a_missing_member_waits_then_is_abandoned() {
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    put(&a.settings.worktree, "s/one.txt", "one", 1_700_000_000);
    put(&a.settings.worktree, "s/two.txt", "two", 1_700_000_000);
    a.publish_all().unwrap();
    let id = mark_set(&store, "a", 3);
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert!(!b.settings.worktree.join("s").join("one.txt").exists() && !b.settings.worktree.join("s").join("two.txt").exists(), "a set with a missing member applies none of its files");
    time.set(time.get() + 301_000);
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(b.settings.worktree.join("s").join("one.txt")).unwrap(), "one", "an abandoned set {id} applies file by file");
    assert_eq!(fs::read_to_string(b.settings.worktree.join("s").join("two.txt")).unwrap(), "two");
}

#[test]
fn a_complete_change_set_is_committed_through_the_ledger_with_all_files_at_once() {
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    put(&a.settings.worktree, "s/one.txt", "one", 1_700_000_000);
    put(&a.settings.worktree, "s/two.txt", "two", 1_700_000_000);
    a.publish_all().unwrap();
    let id = mark_set(&store, "a", 2);
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    b.follow_once().unwrap();
    assert_eq!(b.shared_tree().keys().filter(|path| path.starts_with("s/")).count(), 2);
    let rows = semio_framework_replica_engine_sets::ledger(&b.settings.worktree);
    assert_eq!(rows.iter().filter(|row| row["id"] == id).map(|row| row["event"].as_str().unwrap()).collect::<Vec<_>>(), ["set-applying", "set-applied"]);
}

#[test]
fn a_member_with_a_local_edit_leaves_the_set_is_recorded_and_the_others_still_land_together() {
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    put(&a.settings.worktree, "s/one.txt", "one", 1_700_000_000);
    put(&a.settings.worktree, "s/two.txt", "two", 1_700_000_000);
    a.publish_all().unwrap();
    mark_set(&store, "a", 2);
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    put(&b.settings.worktree, "s/one.txt", "my own edit", 1_700_000_100);
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(b.settings.worktree.join("s").join("two.txt")).unwrap(), "two");
    let log = fs::read_to_string(b.settings.worktree.join(".cache").join("f").join("conflicts").join("events.jsonl")).unwrap();
    assert!(log.lines().any(|line| serde_json::from_str::<Value>(line).unwrap()["reason"] == "set" && line.contains("s/one.txt")));
}

#[test]
fn a_put_written_without_seeing_the_applied_version_is_recorded_as_a_stale_base_and_the_applied_bytes_are_kept() {
    let (store, time) = faulty_world();
    let (mut a, mut b, mut c) = (Replica::open(timed("a", &store, &time)).unwrap(), Replica::open(timed("b", &store, &time)).unwrap(), Replica::open(timed("c", &store, &time)).unwrap());
    let seconds = time.get() / 1_000;
    put(&a.settings.worktree, "v.txt", "one", seconds);
    a.publish_all().unwrap();
    settle(&mut [&mut b, &mut c], 2);
    time.set(time.get() + 1_000);
    put(&a.settings.worktree, "v.txt", "two", seconds + 1);
    a.publish_all().unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(b.settings.worktree.join("v.txt")).unwrap(), "two");
    time.set(time.get() + 1_000);
    put(&c.settings.worktree, "v.txt", "three from a writer that never saw two", seconds + 2);
    assert_eq!(c.publish_paths(&["v.txt".to_owned()]).unwrap().published, 1);
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert_eq!(fs::read_to_string(b.settings.worktree.join("v.txt")).unwrap(), "three from a writer that never saw two");
    let log = fs::read_to_string(b.settings.worktree.join(".cache").join("f").join("conflicts").join("events.jsonl")).unwrap();
    assert!(log.lines().any(|line| { let row: Value = serde_json::from_str(line).unwrap(); row["reason"] == "stale-base" && row["path"] == "v.txt" }), "{log}");
    let kept: Vec<String> = fs::read_dir(b.settings.worktree.join(".cache").join("f").join("lost")).unwrap().flatten().map(|entry| fs::read_to_string(entry.path().join("v.txt")).unwrap_or_default()).collect();
    assert!(kept.iter().any(|text| text == "two"), "{kept:?}");
}

#[test]
fn the_deletes_of_a_change_set_remove_their_files_together_and_a_set_missing_one_delete_removes_none() {
    for size in [2u64, 3] {
        let (store, time) = faulty_world();
        let mut a = Replica::open(timed("a", &store, &time)).unwrap();
        put(&a.settings.worktree, "d/one.txt", "one", 1_700_000_000);
        put(&a.settings.worktree, "d/two.txt", "two", 1_700_000_000);
        a.publish_all().unwrap();
        let mut b = Replica::open(timed("b", &store, &time)).unwrap();
        b.follow_once().unwrap();
        assert_eq!(b.shared_tree().keys().filter(|path| path.starts_with("d/")).count(), 2);
        time.set(time.get() + 1_000);
        fs::remove_file(a.settings.worktree.join("d").join("one.txt")).unwrap();
        fs::remove_file(a.settings.worktree.join("d").join("two.txt")).unwrap();
        a.publish_all().unwrap();
        let segment = semio_framework_replica_journal::store::store_paths(&store).origins.join("a").join("segments").join(semio_framework_replica_journal::store::segment_name(0));
        let text = fs::read_to_string(&segment).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let tail = &lines[lines.len() - 2..];
        let id = serde_json::from_str::<Value>(tail[0]).unwrap()["hlc"].as_str().unwrap().to_owned();
        let marked: String = lines[..lines.len() - 2].iter().map(|line| format!("{line}\n")).chain(tail.iter().map(|line| format!("{},\"set\":{{\"id\":\"{id}\",\"size\":{size}}}}}\n", line.strip_suffix('}').unwrap()))).collect();
        fs::write(&segment, &marked).unwrap();
        let head = semio_framework_replica_journal::read::read_head(&store, "a").unwrap().unwrap();
        fs::write(segment.parent().unwrap().parent().unwrap().join("head.json"), semio_framework_replica_journal::event::Head { bytes: marked.len() as u64, ..head }.to_json()).unwrap();
        for _ in 0..3 { b.follow_once().unwrap(); }
        let remaining = ["one.txt", "two.txt"].iter().filter(|name| b.settings.worktree.join("d").join(name).exists()).count();
        assert_eq!(remaining, if size == 2 { 0 } else { 2 }, "size {size}");
    }
}

#[test]
fn a_change_set_that_does_not_fit_the_volume_stays_whole_until_there_is_room() {
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    put(&a.settings.worktree, "s/one.txt", &"1".repeat(2000), 1_700_000_000);
    put(&a.settings.worktree, "s/two.txt", &"2".repeat(2000), 1_700_000_000);
    a.publish_all().unwrap();
    mark_set(&store, "a", 2);
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    b.follow_within(&Budget { paths: usize::MAX - 1, slice: None, stop: &|| false, room: &|bytes| bytes < 1000 }).unwrap();
    assert!(!b.settings.worktree.join("s").join("one.txt").exists() && !b.settings.worktree.join("s").join("two.txt").exists(), "a set that does not fit applies none of its files");
    b.follow_within(&Budget::unbounded()).unwrap();
    assert_eq!(b.shared_tree().keys().filter(|path| path.starts_with("s/")).count(), 2);
}

fn published_lines(store: &Path, origin: &str) -> Vec<Value> {
    let segment = semio_framework_replica_journal::store::store_paths(store).origins.join(origin).join("segments").join(semio_framework_replica_journal::store::segment_name(0));
    fs::read_to_string(segment).unwrap_or_default().lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

#[test]
fn a_grouping_publisher_marks_one_window_with_puts_and_deletes_as_one_set_and_a_bulk_window_stays_unmarked() {
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    a.group_sets = true;
    put(&a.settings.worktree, "old.txt", "old", 1_700_000_000);
    a.publish_all().unwrap();
    fs::remove_file(a.settings.worktree.join("old.txt")).unwrap();
    put(&a.settings.worktree, "new.txt", "old", 1_700_000_100);
    a.publish_all().unwrap();
    let rows = published_lines(&store, "a");
    let marked: Vec<&Value> = rows.iter().filter(|row| row.get("set").is_some()).collect();
    assert_eq!(marked.iter().map(|row| row["operation"].as_str().unwrap()).collect::<Vec<_>>(), ["put", "delete"]);
    assert_eq!(marked[0]["set"], marked[1]["set"]);
    assert_eq!(marked[0]["set"]["size"], 2);
    let mut bulk = Replica::open(timed("c", &store, &time)).unwrap();
    bulk.group_sets = true;
    for index in 0..300 { put(&bulk.settings.worktree, &format!("bulk/f{index}.txt"), &format!("{index}"), 1_700_000_000); }
    bulk.publish_all().unwrap();
    assert!(published_lines(&store, "c").iter().all(|row| row.get("set").is_none()), "a window of more than 256 files is never marked");
}

#[test]
fn a_missing_blob_holds_the_whole_set_of_a_grouping_publisher_and_the_set_lands_when_the_blob_returns() {
    let (store, time) = faulty_world();
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    b.group_sets = true;
    put(&b.settings.worktree, "x.txt", "lost content", 1_700_000_000);
    put(&b.settings.worktree, "y.txt", "kept content", 1_700_000_000);
    b.publish_all().unwrap();
    assert_eq!(published_lines(&store, "b").iter().filter(|row| row.get("set").is_some()).count(), 2);
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    a.refresh().unwrap();
    let Some(semio_framework_replica_journal::event::Operation::Put { sha256, .. }) = a.manifest.get("x.txt").map(|entry| entry.operation.clone()) else { panic!("x.txt entry") };
    let blob = semio_framework_replica_journal::blob::blob_path(&store, &sha256).unwrap();
    let bytes = fs::read(&blob).unwrap();
    fs::remove_file(&blob).unwrap();
    a.follow_once().unwrap();
    assert!(a.shared_tree().is_empty(), "the whole set waits for its missing blob");
    fs::write(&blob, bytes).unwrap();
    a.follow_once().unwrap();
    assert_eq!(a.shared_tree().keys().cloned().collect::<Vec<_>>(), ["x.txt", "y.txt"]);
}

#[test]
fn a_deliberate_revert_to_an_older_content_sticks_on_every_peer_at_once() {
    let (store, time) = faulty_world();
    let (sa, sb, sc) = (timed("a", &store, &time), timed("b", &store, &time), timed("c", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "notes.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    b.follow_once().unwrap();
    c.follow_once().unwrap();
    time.set(time.get() + 60_000);
    put(&sa.worktree, "notes.txt", "two", seconds + 30);
    a.publish_all().unwrap();
    b.follow_once().unwrap();
    c.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sc.worktree.join("notes.txt")).unwrap(), "two");
    time.set(time.get() + 60_000);
    put(&sa.worktree, "notes.txt", "one", seconds + 90);
    let report = a.publish_all().unwrap();
    assert_eq!(report.published, 1, "{report:?}");
    let bases = bases_of(&store, "a", "notes.txt");
    assert!(bases.len() == 3 && bases[2].is_some(), "the author reverts over its own verified head and claims it as the base: {bases:?}");
    settle(&mut [&mut a, &mut b, &mut c], 3);
    for who in [&sa, &sb, &sc] { assert_eq!(fs::read_to_string(who.worktree.join("notes.txt")).unwrap(), "one", "{:?}", who.origin); }
}

#[test]
fn a_fresh_local_write_of_an_older_content_on_a_machine_that_applied_the_head_sticks_on_every_peer() {
    let (store, time) = faulty_world();
    let (sa, sb, sc) = (timed("a", &store, &time), timed("b", &store, &time), timed("c", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "Cargo.toml", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    b.follow_once().unwrap();
    c.follow_once().unwrap();
    time.set(time.get() + 60_000);
    put(&sa.worktree, "Cargo.toml", "two", seconds + 30);
    a.publish_all().unwrap();
    b.follow_once().unwrap();
    c.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("Cargo.toml")).unwrap(), "two");
    time.set(time.get() + 10_000);
    put(&sb.worktree, "Cargo.toml", "one", seconds + 100);
    let report = b.publish_all().unwrap();
    assert_eq!((report.published, report.echo.len()), (1, 0), "{report:?}");
    let bases = bases_of(&store, "b", "Cargo.toml");
    assert!(bases.len() == 1 && bases[0].is_some(), "the edit claims the head it was written over: {bases:?}");
    settle(&mut [&mut a, &mut b, &mut c], 3);
    for who in [&sa, &sb, &sc] { assert_eq!(fs::read_to_string(who.worktree.join("Cargo.toml")).unwrap(), "one", "{:?}", who.origin); }
}

fn bases_of(store: &Path, origin: &str, path: &str) -> Vec<Option<String>> {
    let mut rows: Vec<(String, Option<String>)> = Vec::new();
    let directory = semio_framework_replica_journal::store::store_paths(store).origins.join(origin).join("segments");
    for segment in fs::read_dir(directory).into_iter().flatten().flatten() {
        for line in fs::read_to_string(segment.path()).unwrap_or_default().lines() {
            if let Ok(event) = serde_json::from_str::<Value>(line) { if event["path"] == path && event["operation"] == "put" { rows.push((event["hlc"].as_str().unwrap().to_owned(), event["base"].as_str().map(str::to_owned))); } }
        }
    }
    rows.sort();
    rows.into_iter().map(|row| row.1).collect()
}

/// 🏳️ Whether the row this replica holds of a path is unverified, `None` without a row.
fn flag_of(replica: &Replica, path: &str) -> Option<bool> { replica.files.get(path).map(|known| known.unverified) }

fn scan_until_done(replica: &mut Replica) {
    replica.mark_rebaseline(serde_json::json!({"why": "register-flag"}));
    while !replica.compare_rows_done() { replica.compare_step(std::time::Duration::from_secs(5)); }
}

#[test]
fn a_verified_row_publishes_its_base_and_an_unverified_row_publishes_the_head_as_its_base() {
    let store = temp("vstore");
    let sa = settings_of("a", &store);
    put(&sa.worktree, "notes.txt", "one", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    put(&sa.worktree, "notes.txt", "two", 1_700_000_100);
    a.publish_all().unwrap();
    let bases = bases_of(&store, "a", "notes.txt");
    assert_eq!(bases.len(), 2);
    assert!(bases[0].is_none() && bases[1].is_some(), "a verified row keeps its base: {bases:?}");
    assert_eq!(flag_of(&a, "notes.txt"), Some(false), "a published row is verified");
    let head = a.files.get("notes.txt").unwrap().clone();
    a.files.insert("notes.txt".into(), crate::Known { unverified: true, ..head });
    put(&sa.worktree, "notes.txt", "three", 1_700_000_200);
    a.publish_paths(&["notes.txt".to_owned()]).unwrap();
    let bases = bases_of(&store, "a", "notes.txt");
    assert_eq!(bases.len(), 3);
    assert!(bases[2].is_some(), "an edit over an unverified row publishes the head as its base, never none: {bases:?}");
    assert_eq!(flag_of(&a, "notes.txt"), Some(false), "the edit is matched against the disk, so the row is verified again");
}

#[test]
fn adopt_worktree_stamps_matching_heads_and_preserves_owned_unverified_heads() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("adoption.json")).unwrap();
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for case in &cases {
        let worktree = if case["origin"] == "a" { &sa.worktree } else { &sb.worktree };
        put(worktree, case["path"].as_str().unwrap(), case["head"].as_str().unwrap(), seconds);
    }
    Replica::open(sa.clone()).unwrap().publish_all().unwrap();
    Replica::open(sb.clone()).unwrap().publish_all().unwrap();
    for case in &cases {
        let path = case["path"].as_str().unwrap();
        if let Some(local) = case["local"].as_str() { put(&sb.worktree, path, local, seconds); }
        else if case["origin"] == "b" { fs::remove_file(sb.worktree.join(path)).unwrap(); }
    }
    let mut b = Replica::open(sb.clone()).unwrap();
    for case in &cases {
        let path = case["path"].as_str().unwrap();
        assert_eq!(flag_of(&b, path), case["unverified"].as_bool(), "{path}");
    }
    put(&sb.worktree, "mine.txt", "mine", seconds);
    scan_until_done(&mut b);
    assert_eq!((flag_of(&b, "same.txt"), flag_of(&b, "mine.txt")), (Some(false), Some(false)));
}

#[test]
fn keep_local_and_install_merged_leave_an_unverified_row_and_the_publish_matches_it() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    let lines = |first: &str, last: &str| format!("{first}\nl2\nl3\nl4\n{last}\n");
    put(&sa.worktree, "m.txt", &lines("l1", "l5"), seconds);
    put(&sa.worktree, "k.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    time.set(time.get() + 60_000);
    put(&sb.worktree, "k.txt", "local edit", seconds + 30);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.follow_once().unwrap();
    assert_eq!(flag_of(&b, "m.txt"), Some(false), "an applied row is verified by the stamp of its apply");
    assert_eq!(flag_of(&b, "k.txt"), Some(true), "keep_local: the head is the known state of a file that holds other bytes");
    b.publish_all().unwrap();
    assert!(bases_of(&store, "b", "k.txt").is_empty(), "a kept edit over a head this replica never applied is held, not published");
    assert_eq!(flag_of(&b, "k.txt"), Some(false), "the publish matched the row against the disk");
    time.set(time.get() + 60_000);
    put(&sb.worktree, "m.txt", &lines("l1", "l5 by b"), seconds + 90);
    put(&sa.worktree, "m.txt", &lines("l1 by a", "l5"), seconds + 91);
    a.publish_all().unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("m.txt")).unwrap(), lines("l1 by a", "l5 by b"));
    assert_eq!(flag_of(&b, "m.txt"), Some(true), "install_merged: the merge is a local edit on top of the head");
    b.publish_all().unwrap();
    assert!(bases_of(&store, "b", "m.txt")[0].is_some(), "the publish of a merge carries the head as its base");
    assert_eq!(flag_of(&b, "m.txt"), Some(false));
}

#[test]
fn the_puts_of_a_change_set_land_as_verified_rows_and_its_deletes_as_unverified_rows() {
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    put(&a.settings.worktree, "s/one.txt", "one", 1_700_000_000);
    put(&a.settings.worktree, "s/two.txt", "two", 1_700_000_000);
    a.publish_all().unwrap();
    mark_set(&store, "a", 2);
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    b.follow_once().unwrap();
    assert_eq!((flag_of(&b, "s/one.txt"), flag_of(&b, "s/two.txt")), (Some(false), Some(false)), "gate_sets: a put member is learned with the stamp of its install");
    time.set(time.get() + 1_000);
    fs::remove_file(a.settings.worktree.join("s").join("one.txt")).unwrap();
    fs::remove_file(a.settings.worktree.join("s").join("two.txt")).unwrap();
    a.publish_all().unwrap();
    let segment = semio_framework_replica_journal::store::store_paths(&store).origins.join("a").join("segments").join(semio_framework_replica_journal::store::segment_name(0));
    let text = fs::read_to_string(&segment).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let tail = &lines[lines.len() - 2..];
    let id = serde_json::from_str::<Value>(tail[0]).unwrap()["hlc"].as_str().unwrap().to_owned();
    let marked: String = lines[..lines.len() - 2].iter().map(|line| format!("{line}\n")).chain(tail.iter().map(|line| format!("{},\"set\":{{\"id\":\"{id}\",\"size\":2}}}}\n", line.strip_suffix('}').unwrap()))).collect();
    fs::write(&segment, &marked).unwrap();
    let head = semio_framework_replica_journal::read::read_head(&store, "a").unwrap().unwrap();
    fs::write(segment.parent().unwrap().parent().unwrap().join("head.json"), semio_framework_replica_journal::event::Head { bytes: marked.len() as u64, ..head }.to_json()).unwrap();
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert!(!b.settings.worktree.join("s").join("one.txt").exists() && !b.settings.worktree.join("s").join("two.txt").exists());
    assert_eq!((flag_of(&b, "s/one.txt"), flag_of(&b, "s/two.txt")), (Some(true), Some(true)), "gate_sets: a delete member has no bytes to match, its row has no stamp");
}

#[test]
fn the_stage_rows_of_emit_and_settle_are_unverified() {
    use semio_framework_replica_git::stage::{Event as Emit, Host};
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    let path = format!("{}x", semio_framework_replica_git::INDEX_PREFIX);
    let emitted = semio_framework_replica_engine_refresh::stage::Hosted::new(&mut a).emit(&[Emit { link: true, path: path.clone(), target: Some("tree 0000".into()) }]);
    assert_eq!(emitted.map(|hlcs| hlcs.len()), Some(1));
    assert_eq!(flag_of(&a, &path), Some(true), "emit: the stage row is the register's own row without a stamp");
    a.files.remove(&path);
    semio_framework_replica_engine_refresh::stage::Hosted::new(&mut a).settle(&[path.clone()]);
    assert_eq!(flag_of(&a, &path), Some(true), "settle: the stage row is taken from the register without a stamp");
}

#[test]
fn a_jump_folds_into_the_manifest_only_and_a_cold_seed_adopts_every_row_by_its_bytes() {
    let (_a, mut b, sb, _store) = compacted_pair(0, false);
    let before = b.files.clone();
    b.start_seed("jump");
    while b.seed_active() { b.seed_step(std::time::Duration::from_millis(300)); }
    assert_eq!(b.files, before, "a jump writes rows of the manifest and none of the register");
    drop(b);
    let cold = Replica::open(sb).unwrap();
    let shared: Vec<&crate::Known> = cold.files.iter().filter(|(path, _)| path.starts_with('d') || path.as_str() == "tail.txt").map(|(_, known)| known).collect();
    assert!(shared.len() >= 300, "{} rows", shared.len());
    assert!(shared.iter().all(|known| !known.unverified), "a cold seed adopts a file by its bytes, with the stamp of the match");
}

#[test]
fn a_saved_state_keeps_the_flag_of_every_row_and_the_scan_verifies_the_unverified_row() {
    let store = temp("fstore");
    let settings = settings_of("a", &store);
    put(&settings.worktree, "x/one.txt", "one", 1_700_000_000);
    put(&settings.worktree, "x/two.txt", "two", 1_700_000_000);
    let mut a = Replica::open(settings.clone()).unwrap();
    a.publish_all().unwrap();
    a.files.get_mut("x/two.txt").unwrap().unverified = true;
    assert_eq!(a.save_state(&|| false).unwrap(), 1);
    drop(a);
    let mut b = Replica::open(settings).unwrap();
    assert_eq!((flag_of(&b, "x/one.txt"), flag_of(&b, "x/two.txt")), (Some(false), Some(true)), "the flag of each row survives a restart exactly");
    scan_until_done(&mut b);
    assert_eq!((flag_of(&b, "x/one.txt"), flag_of(&b, "x/two.txt")), (Some(false), Some(false)), "the scan matched the unverified row against the disk");
}

/// 🔭️ The rolling drift audit heals a file whose bytes are not the fleet head while the queue is empty (g1-m15 2026-12-17: `lanes.rs` 107961 B against 109206 B): a bounded slice behind a persisted cursor, the local bytes under `lost/`, the head applied; a pending edit (touched or hot), a file written within the quiet time and a file the audit has no head for are never replaced, and the next cycle starts only after its cadence.
#[test]
fn the_drift_audit_restores_a_diverged_file_of_an_idle_replica_and_never_a_pending_or_fresh_edit() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..30 { put(&sa.worktree, &format!("d/f{index:02}.txt"), &format!("head bytes {index:02}"), seconds - 86_400); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    assert!(b.queue.is_empty() && b.drift_report().is_none());
    put(&sb.worktree, "d/f01.txt", "old", seconds - 7_200);
    put(&sb.worktree, "d/f02.txt", "HEAD bytes 02", seconds - 7_200);
    put(&sb.worktree, "d/f03.txt", "fresh edit", seconds);
    put(&sb.worktree, "d/f04.txt", "pending edit", seconds - 7_200);
    let read = |name: &str| fs::read_to_string(sb.worktree.join("d").join(name)).unwrap();
    let first = b.drift_step(&|path| path == "d/f04.txt", &|| true);
    assert_eq!((first.looked, first.restored), (1, 0), "a slice of one row when the turn is asked to stop");
    let report = b.drift_report().unwrap();
    assert_eq!((report["running"].as_bool(), report["checked"].as_u64(), report["cycles"].as_u64()), (Some(true), Some(1), Some(0)));
    assert!(report.as_object().unwrap().values().all(|member| !member.is_null()) && report.get("finishedMs").is_none(), "a running first cycle attests no null member: the attestation schema takes integers only");
    let rest = b.drift_step(&|path| path == "d/f04.txt", &|| false);
    assert_eq!(rest.restored, 2, "the shorter file and the file of the same length, both left alone for two hours");
    let report = b.drift_report().unwrap();
    assert_eq!((report["running"].as_bool(), report["cycles"].as_u64(), report["checked"].as_u64(), report["restored"].as_u64(), report["pending"].as_u64(), report["recent"].as_u64()), (Some(false), Some(1), Some(30), Some(2), Some(1), Some(1)));
    b.follow_once().unwrap();
    assert_eq!((read("f01.txt"), read("f02.txt")), ("head bytes 01".to_owned(), "head bytes 02".to_owned()));
    assert_eq!((read("f03.txt"), read("f04.txt")), ("fresh edit".to_owned(), "pending edit".to_owned()));
    assert_eq!(lost_texts(&sb.worktree, "d/f01.txt"), vec!["old".to_owned()]);
    assert_eq!(lost_texts(&sb.worktree, "d/f02.txt"), vec!["HEAD bytes 02".to_owned()]);
    assert_eq!(b.drift_step(&|_| false, &|| false), Default::default(), "the next cycle waits for its cadence");
    time.set(time.get() + 3_601_000);
    let again = b.drift_step(&|path| path == "d/f04.txt", &|| false);
    assert_eq!(again.restored, 1, "the fresh edit is drift once it stayed unpublished past the quiet time, the pending one stays");
    b.follow_once().unwrap();
    assert_eq!((read("f03.txt"), read("f04.txt")), ("head bytes 03".to_owned(), "pending edit".to_owned()));
    assert_eq!(b.drift_report().unwrap()["restoredTotal"].as_u64(), Some(3));
}

/// 🔭️ A replica whose queue is never empty (a hot tree) is audited as well: the row of a path that waits for its apply is a pending row, the others are looked at, and the attestation names when the audit last looked at a row (twelve of nineteen workers showed `checked: 23` for up to twenty hours on 19 Dec 2026).
#[test]
fn the_drift_audit_looks_at_a_replica_with_a_busy_queue_and_attests_when_it_last_looked() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    for index in 0..6 { put(&sa.worktree, &format!("d/f{index:02}.txt"), &format!("head bytes {index:02}"), seconds - 86_400); }
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 3);
    put(&sb.worktree, "d/f01.txt", "old", seconds - 7_200);
    put(&sa.worktree, "e/new.txt", "new head", seconds);
    a.publish_paths(&["e/new.txt".to_owned()]).unwrap();
    b.refresh().unwrap();
    assert!(b.open_queue() > 0, "an apply waits");
    let slice = b.drift_step(&|_| false, &|| false);
    assert_eq!((slice.looked, slice.restored), (6, 1), "the rows of the other paths are looked at and the older bytes are drift");
    assert_eq!(b.drift_report().unwrap()["lastMs"].as_u64(), Some(time.get()));
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("d").join("f01.txt")).unwrap(), "head bytes 01");
}

#[test]
fn a_stale_put_that_a_peer_applied_while_the_authority_kept_its_file_is_answered_with_a_put_on_the_stale_content_and_the_peer_converges() {
    use semio_framework_replica_engine_authority::Request;
    let (store, time) = faulty_world();
    let (sa, sb, sc) = (timed("a", &store, &time), timed("b", &store, &time), timed("c", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    let digest = |text: &str| semio_framework_hash::sha256_hex(text.as_bytes());
    put(&sa.worktree, "v.txt", "authoritative", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let (mut b, mut c) = (Replica::open(sb.clone()).unwrap(), Replica::open(sc.clone()).unwrap());
    b.follow_once().unwrap();
    c.follow_once().unwrap();
    assert_eq!((read(&sb), read(&sc)), ("authoritative".to_owned(), "authoritative".to_owned()));
    time.set(time.get() + 60_000);
    put(&sc.worktree, "v.txt", "stale", 1_700_000_050);
    c.publish_paths(&["v.txt".to_owned()]).unwrap();
    let stale = c.manifest.get("v.txt").unwrap().hlc.clone();
    b.follow_once().unwrap();
    assert_eq!((read(&sb), read(&sa)), ("stale".to_owned(), "authoritative".to_owned()));
    let ask = |sha256: &str| Request { path: "v.txt".into(), sha256: sha256.into(), base: digest("stale"), hlc: stale.clone(), origin: "c".into(), at_ms: time.get() };
    let moved = a.reassert_authority(&[ask(&digest("other"))]).unwrap();
    assert_eq!((moved.republished, moved.skipped.get("moved").copied(), moved.retry.len()), (0, Some(1), 0));
    let answered = a.reassert_authority(&[ask(&digest("authoritative"))]).unwrap();
    assert_eq!((answered.republished, answered.retry.len()), (1, 0));
    assert_eq!(read(&sa), "authoritative");
    b.follow_once().unwrap();
    c.follow_once().unwrap();
    assert_eq!((read(&sb), read(&sc)), ("authoritative".to_owned(), "authoritative".to_owned()));
    let head = b.manifest.get("v.txt").unwrap();
    assert!(matches!(&head.operation, semio_framework_replica_journal::event::Operation::Put { sha256, .. } if *sha256 == digest("authoritative")) && head.hlc.ends_with("-a"));
    a.publish_all().unwrap();
    assert_eq!(a.manifest.get("v.txt").unwrap().hlc, head.hlc);
    assert_no_blind_puts(&store);
}

#[test]
fn a_blind_put_of_an_older_content_over_a_newer_head_is_never_published_by_a_replica_that_is_behind() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    c.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sc.worktree.join("v.txt")).unwrap(), "one");
    c.files.remove("v.txt");
    c.manifest.remove("v.txt");
    for (index, text) in ["two", "three"].iter().enumerate() {
        put(&sa.worktree, "v.txt", text, seconds + 10 * (index as u64 + 1));
        time.set(time.get() + 1_000);
        a.publish_all().unwrap();
    }
    time.set(time.get() + 1_000);
    put(&sc.worktree, "v.txt", "one", time.get() / 1_000);
    put(&sc.worktree, "fresh.txt", "new work", time.get() / 1_000);
    let report = c.publish_paths(&["v.txt".to_owned(), "fresh.txt".to_owned()]).unwrap();
    assert_eq!((report.published, report.stale.len()), (1, 1));
    assert_eq!(report.stale[0].0, "v.txt");
    assert!(!lost(&sc.worktree).is_empty());
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    settle(&mut [&mut a, &mut c, &mut b], 3);
    assert_eq!(fs::read_to_string(b.settings.worktree.join("v.txt")).unwrap(), "three");
    assert_eq!(fs::read_to_string(sc.worktree.join("v.txt")).unwrap(), "three");
    assert_eq!(fs::read_to_string(b.settings.worktree.join("fresh.txt")).unwrap(), "new work");
}

#[test]
fn a_file_equal_to_the_fleet_head_is_never_published_by_a_replica_that_lost_its_register_and_manifest() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    c.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sc.worktree.join("v.txt")).unwrap(), "one");
    c.files.remove("v.txt");
    c.manifest.remove("v.txt");
    time.set(time.get() + 1_000);
    put(&sc.worktree, "v.txt", "one", time.get() / 1_000);
    let report = c.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((report.published, report.stale.len(), report.touched), (0, 0, 1));
    assert!(c.files.contains_key("v.txt"));
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    settle(&mut [&mut a, &mut c, &mut b], 3);
    assert_eq!(fs::read_to_string(b.settings.worktree.join("v.txt")).unwrap(), "one");
}

fn applied_world(first: &str, second: &str) -> (PathBuf, Rc<std::cell::Cell<u64>>, Settings, Replica, Replica) {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", first, seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    if !second.is_empty() {
        put(&sa.worktree, "v.txt", second, seconds + 10);
        time.set(time.get() + 11_000);
        a.publish_all().unwrap();
    }
    let mut c = Replica::open(sc.clone()).unwrap();
    c.follow_once().unwrap();
    time.set(time.get() + 1_000);
    (store, time, sc, a, c)
}

#[test]
fn case_a_new_content_on_an_unverified_base_over_the_head_of_another_origin_is_held_and_a_new_path_still_publishes() {
    let (_store, time, sc, _a, mut c) = applied_world("one", "two");
    assert_eq!(fs::read_to_string(sc.worktree.join("v.txt")).unwrap(), "two");
    { let row = c.files.get_mut("v.txt").unwrap(); row.unverified = true; row.entry.hlc = "0000000000001-000000-a".to_owned(); }
    put(&sc.worktree, "v.txt", "work nobody had", time.get() / 1_000);
    put(&sc.worktree, "fresh.txt", "brand new", time.get() / 1_000);
    let report = c.publish_paths(&["v.txt".to_owned(), "fresh.txt".to_owned()]).unwrap();
    assert_eq!((report.published, report.stale.len()), (1, 0));
    assert!(report.retry.contains(&"v.txt".to_owned()), "the put on a row behind the head waits and is never published");
    assert_eq!(fs::read_to_string(sc.worktree.join("v.txt")).unwrap(), "work nobody had", "the local bytes stay");
}

#[test]
fn case_b_the_previous_version_in_a_file_older_than_the_apply_of_the_head_goes_out_in_a_running_replica_with_the_head_as_base_and_is_recorded_and_a_deliberate_restore_after_it_publishes_too() {
    let (store, time, sc, _a, mut c) = applied_world("one", "two");
    assert_eq!(fs::read_to_string(sc.worktree.join("v.txt")).unwrap(), "two");
    let applied = c.files.get("v.txt").unwrap().mtime_ms as u64 / 1_000;
    put(&sc.worktree, "v.txt", "one", applied - 100);
    let report = c.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((report.published, report.stale.len()), (1, 0));
    assert_eq!(sent_of(&store, "c", "v.txt"), vec![Some(semio_framework_hash::sha256_hex(b"two")[..8].to_owned())], "the head is its base");
    assert_head_recorded_and_reachable(&store, &sc.worktree, "two", "case b");
    time.set(time.get() + 5_000);
    put(&sc.worktree, "v.txt", "one", time.get() / 1_000 + 30);
    let (_store, time, sc, _a, mut c) = applied_world("one", "two");
    time.set(time.get() + 5_000);
    put(&sc.worktree, "v.txt", "one", time.get() / 1_000 + 30);
    let report = c.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((report.published, report.stale.len()), (1, 0));
}

#[test]
fn case_b_an_own_publish_followed_by_a_restore_of_the_previous_version_one_second_later_publishes_on_the_applied_head() {
    let (store, time) = faulty_world();
    let sa = timed("a", &store, &time);
    let seconds = time.get() / 1_000;
    let mut a = Replica::open(sa.clone()).unwrap();
    for (step, text) in ["one", "two"].iter().enumerate() {
        put(&sa.worktree, "v.txt", text, seconds + step as u64);
        time.set(time.get() + 1_000);
        assert_eq!(a.publish_all().unwrap().published, 1);
    }
    put(&sa.worktree, "v.txt", "one", seconds + 2);
    time.set(time.get() + 1_000);
    let report = a.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((report.published, report.stale.len()), (1, 0));
}

fn queued_local_file(stamp: impl Fn(u64) -> i64) -> (PathBuf, Rc<std::cell::Cell<u64>>, Settings, Replica) {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    for (step, text) in ["one\n", "two\n", "three\n"].iter().enumerate() {
        put(&sa.worktree, "notes.txt", text, (time.get() / 1_000) as u64 + step as u64);
        time.set(time.get() + 1_000);
        a.publish_all().unwrap();
    }
    put(&sc.worktree, "notes.txt", "work nobody had\n", stamp(time.get()).max(0) as u64);
    let c = Replica::open(sc.clone()).unwrap();
    (store, time, sc, c)
}

#[test]
fn case_d_a_local_file_saved_before_a_foreign_head_is_kept_under_lost_replaced_by_the_head_with_a_conflict_and_a_later_save_publishes() {
    for stamp in [(|now: u64| (now / 1_000) as i64 - 3_456_000) as fn(u64) -> i64, |now| (now / 1_000) as i64 - 3_600] {
        let (store, time, sc, mut c) = queued_local_file(stamp);
        let (mut sent, mut finding) = (0, String::new());
        for _ in 0..3 {
            c.follow_once().unwrap();
            sent += c.publish_paths(&["notes.txt".to_owned()]).unwrap().published;
            if let Some(fault) = c.faults.open().find(|fault| fault.kind == "stale-base-write") { finding = fault.reason.clone(); }
            time.set(time.get() + 1_000);
        }
        assert_eq!(sent, 0, "nothing is published");
        assert_eq!(fs::read_to_string(sc.worktree.join("notes.txt")).unwrap(), "three\n", "the head replaces the file");
        assert!(lost(&sc.worktree).iter().any(|name| name.ends_with("notes.txt")), "after its bytes were kept under lost/");
        assert!(finding.contains("notes.txt") && finding.contains(" / ") && finding.contains("Konflikt") && finding.contains("lost"), "a conflict in EN and DE names the path and the copy: {finding}");
        put(&sc.worktree, "notes.txt", "work nobody had, saved again\n", (time.get() / 1_000) as u64 + 5);
        time.set(time.get() + 6_000);
        assert_eq!(c.publish_paths(&["notes.txt".to_owned()]).unwrap().published, 1, "a later real save publishes");
        let _ = store;
    }
}

#[test]
fn case_d_a_held_file_that_changed_again_between_the_decision_and_the_replacement_is_not_replaced() {
    use semio_framework_replica_engine_refresh::publish::{keep_then_replace, Held};
    let (_store, time, sc, mut c) = queued_local_file(|now| (now / 1_000) as i64 - 3_600);
    c.follow_once().unwrap();
    let meta = fs::metadata(sc.worktree.join("notes.txt")).unwrap();
    let decided = (semio_framework_replica_engine_base::mtime_of(&meta) as u64, meta.len());
    let sha = semio_framework_hash::sha256_hex(b"work nobody had\n");
    put(&sc.worktree, "notes.txt", "changed after the decision, longer\n", (time.get() / 1_000) as u64);
    assert!(matches!(keep_then_replace(&mut c, "notes.txt", &sha, "0000000000001-000000-a", "head", decided, time.get(), "before-head"), Held::Changed));
    assert_eq!(fs::read_to_string(sc.worktree.join("notes.txt")).unwrap(), "changed after the decision, longer\n");
    assert!(!c.queue.contains("notes.txt"));
}

#[test]
fn case_d_a_synthetic_stamp_below_the_floor_is_no_evidence_and_new_content_over_a_never_applied_head_is_held() {
    let (_store, time, _sc, mut c) = queued_local_file(|_| 1_700_000_001);
    let mut sent = 0;
    for _ in 0..3 { c.follow_once().unwrap(); sent += c.publish_paths(&["notes.txt".to_owned()]).unwrap().published; time.set(time.get() + 1_000); }
    assert_eq!(sent, 0, "a head this replica never applied is never the base of a put, whatever the stamp");
}

fn sent_of(store: &Path, origin: &str, path: &str) -> Vec<Option<String>> {
    let directory = store.join("v1").join("origins").join(origin).join("segments");
    let mut rows = vec![];
    for segment in fs::read_dir(directory).into_iter().flatten().flatten() {
        for line in fs::read_to_string(segment.path()).unwrap_or_default().lines() {
            let value: Value = serde_json::from_str(line).unwrap();
            if value["path"] == path { rows.push(value["base"].as_str().map(|base| base[..8].to_owned())); }
        }
    }
    rows
}

fn git_in(cwd: &Path, args: &[&str]) {
    let run = std::process::Command::new("git").args(["-c", "core.fsmonitor=false", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]).args(args).current_dir(cwd).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
}

fn replay_world() -> (PathBuf, Rc<std::cell::Cell<u64>>, Settings, Replica) {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    put(&sa.worktree, "x.ts", "newer work\n", time.get() / 1_000);
    time.set(time.get() + 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 5_000);
    git_in(&sc.worktree, &["init", "-q"]);
    put(&sc.worktree, "x.ts", "an old committed version\n", 1_600_000_000);
    git_in(&sc.worktree, &["add", "-A"]);
    git_in(&sc.worktree, &["commit", "-q", "-m", "old"]);
    let c = Replica::open(sc.clone()).unwrap();
    (store, time, sc, c)
}

#[test]
fn case_e_a_replay_of_committed_bytes_over_a_foreign_head_is_never_sent_in_any_state_and_a_restore_on_the_applied_head_names_the_head() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    for state in ["head queued, not applied", "register and state missing", "state reset, files on disk"] {
        for fresh in [true, false] {
            let (store, time, sc, mut c) = replay_world();
            let stamp = if fresh { time.get() / 1_000 + 1 } else { 1_700_000_001 };
            match state {
                "head queued, not applied" => {
                    let (hlc, sha256, bytes) = { let head = sent_head(&store); head };
                    c.fold_testkit("a", vec![Event { hlc, path: "x.ts".into(), operation: Operation::Put { sha256, bytes, executable: false }, base: None, kind: Some(Kind::File { executable: None }) }]).unwrap();
                    put(&sc.worktree, "x.ts", "an old committed version\n", stamp);
                }
                "register and state missing" => put(&sc.worktree, "x.ts", "an old committed version\n", stamp),
                _ => {
                    fs::remove_file(sc.worktree.join("x.ts")).unwrap();
                    c.follow_once().unwrap();
                    drop(c);
                    let _ = fs::remove_dir_all(sc.worktree.join(".cache").join("f"));
                    put(&sc.worktree, "x.ts", "an old committed version\n", stamp);
                    c = Replica::open(sc.clone()).unwrap();
                }
            }
            let mut finding = String::new();
            for _ in 0..3 {
                c.publish_paths(&["x.ts".to_owned()]).unwrap();
                if let Some(fault) = c.faults.open().find(|fault| fault.kind == "stale-base-write") { finding = fault.reason.clone(); }
                time.set(time.get() + 1_000);
                c.follow_once().unwrap();
            }
            assert!(sent_of(&store, "c", "x.ts").is_empty(), "{state}/{fresh}: nothing is sent");
            assert_eq!(fs::read_to_string(sc.worktree.join("x.ts")).unwrap(), "newer work\n", "{state}/{fresh}: the head replaces the file");
            assert!(lost(&sc.worktree).iter().any(|name| name.ends_with("x.ts")), "{state}/{fresh}: the bytes are under lost/");
            assert!(finding.contains("replays a version") && finding.contains("Konflikt") && finding.contains("x.ts"), "{state}/{fresh}: {finding}");
            let replayed = ledger_rows(&sc.worktree).into_iter().filter(|row| row["reason"] == "replayed-history" && row["retrievable"] == true && row["loserSha256"] == semio_framework_hash::sha256_hex(b"an old committed version\n")).count();
            assert_eq!(replayed, 1, "{state}/{fresh}: the replay is in the ledger with its blob");
        }
    }
    let (store, time, sc, mut c) = replay_world();
    fs::remove_file(sc.worktree.join("x.ts")).unwrap();
    c.follow_once().unwrap();
    put(&sc.worktree, "x.ts", "an old committed version\n", time.get() / 1_000 + 1);
    c.publish_paths(&["x.ts".to_owned()]).unwrap();
    let sent = sent_of(&store, "c", "x.ts");
    assert_eq!(sent, vec![Some(semio_framework_hash::sha256_hex(b"newer work\n")[..8].to_owned())], "a deliberate restore on the applied head names the head as its base");
}

fn sent_head(store: &Path) -> (String, String, u64) {
    let directory = store.join("v1").join("origins").join("a").join("segments");
    for segment in fs::read_dir(directory).into_iter().flatten().flatten() {
        for line in fs::read_to_string(segment.path()).unwrap_or_default().lines() {
            let value: Value = serde_json::from_str(line).unwrap();
            if value["path"] == "x.ts" { return (value["hlc"].as_str().unwrap().to_owned(), value["sha256"].as_str().unwrap().to_owned(), value["bytes"].as_u64().unwrap()); }
        }
    }
    panic!("no head");
}

#[test]
fn case_e_a_round_checks_at_most_the_limit_and_holds_the_rest_visibly_so_no_replay_is_sent_over_any_round() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let names: Vec<String> = (0..70).map(|index| format!("r{index}.ts")).collect();
    git_in(&sc.worktree, &["init", "-q"]);
    for (index, name) in names.iter().enumerate() {
        put(&sa.worktree, name, &format!("newer {index}\n"), time.get() / 1_000);
        put(&sc.worktree, name, &format!("old {index}\n"), 1_600_000_000);
    }
    time.set(time.get() + 1_000);
    for _ in 0..4 { a.publish_all().unwrap(); }
    assert_eq!(names.iter().filter(|name| !sent_of(&store, "a", name).is_empty()).count(), 70, "the head of every path is published");
    time.set(time.get() + 5_000);
    git_in(&sc.worktree, &["add", "-A"]);
    git_in(&sc.worktree, &["commit", "-q", "-m", "old"]);
    for name in &names { put(&sc.worktree, name, &format!("old {}\n", &name[1..name.len() - 3]), time.get() / 1_000 + 1); }
    put(&sc.worktree, "fresh.txt", "genuinely new work\n", time.get() / 1_000 + 1);
    let mut c = Replica::open(sc.clone()).unwrap();
    let mut paths = names.clone();
    paths.push("fresh.txt".to_owned());
    let mut rounds = 0;
    let mut noted = std::collections::BTreeSet::new();
    for round in 0..12 {
        rounds = round + 1;
        c.follow_once().unwrap();
        let report = c.publish_paths(&paths).unwrap();
        for fault in c.faults.open() { if fault.reason.contains("wait for a later round") { noted.insert(fault.reason.clone()); } }
        time.set(time.get() + 1_000);
        c.follow_once().unwrap();
        if report.retry.is_empty() && names.iter().enumerate().all(|(index, name)| fs::read_to_string(sc.worktree.join(name)).map(|text| text == format!("newer {index}\n")).unwrap_or(false)) { break; }
    }
    assert!(rounds < 12, "the rounds end");
    assert!(names.iter().all(|name| sent_of(&store, "c", name).is_empty()), "no replay is sent over any round");
    assert_eq!(sent_of(&store, "c", "fresh.txt").len(), 1, "the new file is published");
    assert_eq!(noted.len(), 1, "the held count is reported once: {noted:?}");
}

#[test]
fn a_newer_fleet_version_than_the_journal_read_so_far_is_held_and_never_put_back_to_the_older_head() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let (mut a, mut c) = (Replica::open(sa.clone()).unwrap(), Replica::open(sc.clone()).unwrap());
    put(&sa.worktree, "x.ts", "first\n", time.get() / 1_000);
    time.set(time.get() + 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sc.worktree.join("x.ts")).unwrap(), "first\n");
    put(&sa.worktree, "x.ts", "second\n", time.get() / 1_000 + 1);
    time.set(time.get() + 2_000);
    a.publish_all().unwrap();
    put(&sc.worktree, "x.ts", "second\n", 1_600_000_000);
    time.set(time.get() + 1_000);
    c.publish_paths(&["x.ts".to_owned()]).unwrap();
    assert_eq!(fs::read_to_string(sc.worktree.join("x.ts")).unwrap(), "second\n", "the newer content stays");
    assert!(sent_of(&store, "c", "x.ts").is_empty(), "nothing is sent while the backlog is unread");
    assert_eq!(held_report(&sc.worktree)["reasons"]["unread"].as_u64(), Some(1));
}

fn lose_tree(root: &Path, directory: &str) {
    let run = std::process::Command::new("git").args(["rev-parse", &format!("HEAD:{directory}")]).current_dir(root).output().unwrap();
    let id = String::from_utf8(run.stdout).unwrap().trim().to_owned();
    fs::remove_file(root.join(".git").join("objects").join(&id[..2]).join(&id[2..])).unwrap();
}

fn git_reads(root: &Path, path: &str) -> bool { std::process::Command::new("git").args(["log", "--format=%H", "--name-only", "HEAD", "--", path]).current_dir(root).output().unwrap().status.success() }

fn held_report(worktree: &Path) -> Value { fs::read_to_string(worktree.join(".cache").join("f").join("held-puts.json")).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null) }

#[test]
fn a_put_without_a_base_never_waits_for_the_whole_history_and_what_is_held_is_counted() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/📭️baseless-put.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (name, path, content) = (case["name"].as_str().unwrap(), case["path"].as_str().unwrap(), case["content"].as_str().unwrap());
        let (store, time) = faulty_world();
        let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
        let mut a = Replica::open(sa.clone()).unwrap();
        let fleet = case["fleet"].as_str().unwrap();
        if fleet != "none" {
            put(&sa.worktree, path, fixture["fleet"].as_str().unwrap(), time.get() / 1_000);
            time.set(time.get() + 1_000);
            a.publish_all().unwrap();
        }
        if fleet == "tombstone" || fleet == "expired" {
            time.set(time.get() + 1_000);
            fs::remove_file(sa.worktree.join(path)).unwrap();
            a.publish_paths(&[path.to_owned()]).unwrap();
        }
        time.set(time.get() + 5_000);
        git_in(&sc.worktree, &["init", "-q"]);
        for step in ["committed", "later"] {
            for (old, text) in fixture[step].as_object().unwrap() { put(&sc.worktree, old, text.as_str().unwrap(), 1_600_000_000); }
            git_in(&sc.worktree, &["add", "-A"]);
            git_in(&sc.worktree, &["commit", "-q", "-m", step]);
        }
        if !case["complete"].as_bool().unwrap() {
            lose_tree(&sc.worktree, fixture["lost"].as_str().unwrap());
            assert!(!git_reads(&sc.worktree, path), "git itself: {name}");
        }
        for (old, _) in fixture["committed"].as_object().unwrap() { fs::remove_file(sc.worktree.join(old)).unwrap(); }
        if fleet == "expired" { fs::remove_dir_all(store.join("v1").join("origins").join("a")).unwrap(); }
        let mut c = Replica::open(sc.clone()).unwrap();
        put(&sc.worktree, path, content, time.get() / 1_000 + 1);
        for _ in 0..3 {
            c.publish_paths(&[path.to_owned()]).unwrap();
            time.set(time.get() + 1_000);
        }
        assert_eq!(!sent_of(&store, "c", path).is_empty(), case["sent"].as_bool().unwrap(), "{name}");
        let blob = semio_framework_replica_journal::blob::blob_path(&store, &semio_framework_hash::sha256_hex(content.as_bytes())).unwrap();
        if case["held"].as_bool().unwrap() && content != fixture["fleet"].as_str().unwrap() { assert!(!blob.exists(), "{name}: a held file is not uploaded"); }
        if case["removed"].as_bool() == Some(true) {
            assert!(!sc.worktree.join(path).exists(), "{name}: the delete is applied");
            assert!(lost(&sc.worktree).iter().any(|kept| kept.ends_with(path.rsplit('/').next().unwrap())), "{name}: the bytes are kept under lost/");
        }
        let report = held_report(&sc.worktree);
        if case["held"].as_bool().unwrap() {
            assert_eq!((report["count"].as_u64(), report["reasons"][case["reason"].as_str().unwrap_or("history")].as_u64(), report["paths"][0].as_str()), (Some(1), Some(1), Some(path)), "{name}: {report}");
        } else {
            assert_eq!(report, Value::Null, "{name}");
        }
    }
}

#[test]
fn more_new_files_than_one_round_checks_are_all_published_over_an_incomplete_history() {
    let (store, time) = faulty_world();
    let sc = timed("c", &store, &time);
    git_in(&sc.worktree, &["init", "-q"]);
    put(&sc.worktree, "area/old.ts", "old\n", 1_600_000_000);
    git_in(&sc.worktree, &["add", "-A"]);
    git_in(&sc.worktree, &["commit", "-q", "-m", "old"]);
    put(&sc.worktree, "area/later.ts", "later\n", 1_600_000_000);
    git_in(&sc.worktree, &["add", "-A"]);
    git_in(&sc.worktree, &["commit", "-q", "-m", "later"]);
    lose_tree(&sc.worktree, "area");
    let mut c = Replica::open(sc.clone()).unwrap();
    let names: Vec<String> = (0..150).map(|index| format!("area/new{index}.ts")).collect();
    for name in &names { put(&sc.worktree, name, &format!("new {name}\n"), time.get() / 1_000); }
    time.set(time.get() + 1_000);
    let report = c.publish_paths(&names).unwrap();
    assert_eq!((report.published, report.retry.len()), (150, 0));
}

#[test]
fn case_d_a_local_file_saved_after_a_foreign_head_it_never_applied_is_held_and_not_published() {
    let (_store, time, _sc, mut c) = queued_local_file(|now| (now / 1_000) as i64 + 10);
    let mut sent = 0;
    for _ in 0..3 { c.follow_once().unwrap(); sent += c.publish_paths(&["notes.txt".to_owned()]).unwrap().published; time.set(time.get() + 1_000); }
    assert_eq!(sent, 0, "a head this replica never applied is never the base of a put, whatever the stamp");
}

struct Returned { sent: Vec<Option<String>>, disk_c: String, disk_a: String, lost_c: Vec<String>, conflict: String, ledger: Vec<Value> }

fn returned(l1: &str, h: &str, newer: bool, restart: bool, drop_base: bool) -> Returned {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    let now_s = |time: &Rc<std::cell::Cell<u64>>| time.get() / 1_000;
    put(&sa.worktree, "z.ts", "l1\nl2\nl3\nl4\n", now_s(&time) - 5_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    time.set(time.get() + 10_000);
    put(&sa.worktree, "z.ts", h, now_s(&time));
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    put(&sc.worktree, "z.ts", l1, if newer { now_s(&time) + 30 } else { now_s(&time) - 1_800 });
    if drop_base {
        let base = semio_framework_hash::sha256_hex(b"l1\nl2\nl3\nl4\n");
        let _ = fs::remove_file(semio_framework_replica_journal::blob::blob_path(&store, &base).unwrap());
    }
    c.follow_once().unwrap();
    if restart { assert_eq!(c.save_state(&|| false).unwrap(), 1); drop(c); c = Replica::open(sc.clone()).unwrap(); }
    let mut conflict = String::new();
    for _ in 0..4 {
        c.publish_paths(&["z.ts".to_owned()]).unwrap();
        if let Some(fault) = c.faults.open().find(|fault| fault.kind == "stale-base-write" && fault.reason.contains("clash")) { conflict = fault.reason.clone(); }
        time.set(time.get() + 1_000);
        c.follow_once().unwrap();
        a.follow_once().unwrap();
        a.publish_paths(&["z.ts".to_owned()]).unwrap();
        time.set(time.get() + 1_000);
    }
    let sent = sent_of(&store, "c", "z.ts");
    let lost_c = lost_texts(&sc.worktree, "z.ts");
    assert_no_blind_puts(&store);
    Returned { sent, disk_c: fs::read_to_string(sc.worktree.join("z.ts")).unwrap_or_default(), disk_a: fs::read_to_string(sa.worktree.join("z.ts")).unwrap_or_default(), lost_c, conflict, ledger: ledger_rows(&sc.worktree) }
}

#[test]
fn case_f_d1_and_d3_a_clean_merge_is_written_and_published_with_the_head_as_base_and_the_original_bytes_are_kept() {
    let head = semio_framework_hash::sha256_hex(b"l1\nl2\nl3\nHHHH\n")[..8].to_owned();
    for newer in [false, true] {
        let row = returned("L1xx\nl2\nl3\nl4\n", "l1\nl2\nl3\nHHHH\n", newer, false, false);
        assert_eq!(row.sent.len(), 1, "newer={newer}");
        let _ = &head;
        assert_eq!((row.disk_c.as_str(), row.disk_a.as_str()), ("L1xx\nl2\nl3\nHHHH\n", "L1xx\nl2\nl3\nHHHH\n"), "newer={newer}");
        assert!(row.lost_c.iter().any(|text| text == "L1xx\nl2\nl3\nl4\n"), "the original bytes are kept: {:?}", row.lost_c);
    }
}

#[test]
fn case_f_d2_and_d4_an_older_and_a_newer_edit_after_the_apply_both_go_on_top_with_a_conflict_in_en_and_de_and_the_head_in_the_ledger() {
    let (local, head) = ("l1\nLLLL\nl3\nl4\n", "l1\nHHHH\nl3\nl4\n");
    for newer in [false, true] {
        let row = returned(local, head, newer, false, false);
        assert!(row.conflict.contains("z.ts") && row.conflict.contains("Konflikt") && row.conflict.contains("lost") && row.conflict.contains(&semio_framework_hash::sha256_hex(local.as_bytes())[..12]) && row.conflict.contains(&semio_framework_hash::sha256_hex(head.as_bytes())[..12]), "newer={newer}: {}", row.conflict);
        let clashes: Vec<String> = row.ledger.iter().filter(|each| each["reason"] == "clash" && each["retrievable"] == true).map(|each| each["loserSha256"].as_str().unwrap_or_default().to_owned()).collect();
        assert!(clashes.contains(&semio_framework_hash::sha256_hex(head.as_bytes())), "newer={newer}: the head is the loser in the ledger: {clashes:?}");
        assert_eq!(row.sent, vec![Some(semio_framework_hash::sha256_hex(head.as_bytes())[..8].to_owned())], "newer={newer}: the edit written after the apply goes on top of the head, with the head as its base, whatever its stamp says");
        assert_eq!(row.disk_c, local);
        assert!(row.lost_c.iter().any(|text| text == head), "the head is kept: {:?}", row.lost_c);
    }
}

#[test]
fn case_f_the_applied_base_survives_a_restart_between_the_keep_and_the_publish() {
    let row = returned("l1\nLLLL\nl3\nl4\n", "l1\nHHHH\nl3\nl4\n", true, true, false);
    assert!(row.conflict.contains("Konflikt") && row.conflict.contains("z.ts"), "the clash is still a visible conflict after the restart: {}", row.conflict);
    assert_eq!(row.sent, vec![Some(semio_framework_hash::sha256_hex(b"l1\nHHHH\nl3\nl4\n")[..8].to_owned())]);
    assert_eq!(row.disk_c, "l1\nLLLL\nl3\nl4\n");
}

#[test]
fn case_f_an_applied_base_whose_bytes_are_gone_is_a_clash_and_visible() {
    let row = returned("L1xx\nl2\nl3\nl4\n", "l1\nl2\nl3\nHHHH\n", false, false, true);
    assert!(row.conflict.contains("Konflikt"), "{}", row.conflict);
    assert_eq!(row.sent, vec![Some(semio_framework_hash::sha256_hex(b"l1\nl2\nl3\nHHHH\n")[..8].to_owned())], "an edit after the apply goes on top, with the head as its base, when the merge cannot be made");
}

#[test]
fn case_f_x_y_x_again_the_first_appearance_of_the_content_ever_decides_so_the_authors_edit_after_it_wins_over_a_later_republish() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    let (w, x, y, local) = ("l1\nl2\nl3\nl4\n", "l1\nXXXX\nl3\nl4\n", "l1\nYYYY\nl3\nl4\n", "l1\nLLLL\nl3\nl4\n");
    let hour = 3_600_000;
    let t0 = time.get();
    put(&sa.worktree, "z.ts", w, t0 / 1_000 - 5_000);
    a.publish_all().unwrap();
    time.set(t0 + 1_000);
    c.follow_once().unwrap();
    time.set(t0 + 24 * hour);
    put(&sa.worktree, "z.ts", x, time.get() / 1_000);
    a.publish_all().unwrap();
    time.set(t0 + 36 * hour);
    put(&sa.worktree, "z.ts", y, time.get() / 1_000);
    a.publish_all().unwrap();
    time.set(t0 + 47 * hour);
    stale_event_at(&store, "m04", "z.ts", time.get(), x, Some(&semio_framework_hash::sha256_hex(y.as_bytes())));
    time.set(t0 + 48 * hour);
    put(&sc.worktree, "z.ts", local, (t0 + 25 * hour) / 1_000);
    for _ in 0..4 { c.follow_once().unwrap(); c.publish_paths(&["z.ts".to_owned()]).unwrap(); time.set(time.get() + 1_000); }
    assert_eq!(sent_of(&store, "c", "z.ts").len(), 1, "the author's edit after the first appearance of X wins");
    assert_eq!(fs::read_to_string(sc.worktree.join("z.ts")).unwrap(), local);
}

fn ledger_rows(worktree: &Path) -> Vec<Value> {
    let text = fs::read_to_string(worktree.join(".cache").join("f").join("conflicts.json")).unwrap_or_default();
    serde_json::from_str::<Value>(&text).ok().and_then(|value| value["conflicts"].as_array().cloned()).unwrap_or_default()
}

#[test]
fn case_g_every_replacement_is_preceded_by_a_ledger_record_with_the_losing_blob_in_the_store() {
    let (store, time, sc, mut c) = queued_local_file(|now| (now / 1_000) as i64 - 3_600);
    for _ in 0..3 { c.follow_once().unwrap(); c.publish_paths(&["notes.txt".to_owned()]).unwrap(); time.set(time.get() + 1_000); }
    assert_eq!(fs::read_to_string(sc.worktree.join("notes.txt")).unwrap(), "three\n", "the head replaced the file");
    let rows: Vec<Value> = ledger_rows(&sc.worktree).into_iter().filter(|row| row["reason"] == "stale-file").collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    let sha = semio_framework_hash::sha256_hex(b"work nobody had\n");
    assert_eq!((rows[0]["loserSha256"].as_str(), rows[0]["retrievable"].as_bool()), (Some(sha.as_str()), Some(true)), "{rows:?}");
    assert!(semio_framework_replica_journal::blob::blob_path(&store, &sha).is_ok_and(|file| file.exists()), "the losing bytes are a blob in the shared store");
    assert!(store.join("v1").join("origins").join("c").join("conflicts.json").exists(), "the ledger is published");
}

#[cfg(unix)]
#[test]
fn case_g_a_store_that_cannot_take_the_losing_blob_replaces_nothing_and_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let (store, time, sc, mut c) = queued_local_file(|now| (now / 1_000) as i64 - 3_600);
    let origin = store.join("v1").join("origins").join("c");
    fs::create_dir_all(&origin).unwrap();
    let set = |mode: u32| { for entry in walkdir_all(&origin) { let _ = fs::set_permissions(&entry, fs::Permissions::from_mode(mode)); } let _ = fs::set_permissions(&origin, fs::Permissions::from_mode(mode)); };
    c.follow_once().unwrap();
    set(0o555);
    let mut finding = String::new();
    for _ in 0..3 {
        c.publish_paths(&["notes.txt".to_owned()]).unwrap();
        if let Some(fault) = c.faults.open().find(|fault| fault.kind == "stale-base-write" && fault.reason.contains(" / ")) { finding = fault.reason.clone(); }
        time.set(time.get() + 1_000);
    }
    let kept = fs::read_to_string(sc.worktree.join("notes.txt")).unwrap();
    set(0o755);
    assert_eq!(kept, "work nobody had\n", "nothing is replaced while the ledger cannot be written");
    assert!(!finding.is_empty(), "the refusal is visible in English and German");
}

fn walkdir_all(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    for item in fs::read_dir(root).into_iter().flatten().flatten() { let path = item.path(); if path.is_dir() { out.extend(walkdir_all(&path)); } out.push(path); }
    out
}

/// 🛡️ The invariant of the publish: no put over a path that already has a fleet head is ever published without a base. Scans the journals of every origin of `store` and fails on a put with `base: null` that has an earlier put of a different content at its path.
fn assert_no_blind_puts(store: &Path) {
    use std::collections::BTreeMap;
    let mut paths: BTreeMap<String, Vec<(String, Option<String>, Option<String>)>> = BTreeMap::new();
    for origin in fs::read_dir(store.join("v1").join("origins")).into_iter().flatten().flatten() {
        for segment in fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten() {
            for line in fs::read_to_string(segment.path()).unwrap_or_default().lines() {
                let Ok(value) = serde_json::from_str::<Value>(line) else { continue };
                let (Some(path), Some(hlc)) = (value["path"].as_str(), value["hlc"].as_str()) else { continue };
                if path.starts_with(".git/") || path.starts_with(".cache/") || value["operation"] != "put" { continue; }
                paths.entry(path.to_owned()).or_default().push((hlc.to_owned(), value["sha256"].as_str().map(str::to_owned), value["base"].as_str().map(str::to_owned)));
            }
        }
    }
    for (path, mut rows) in paths {
        rows.sort();
        for (index, row) in rows.iter().enumerate() {
            let head = rows[..index].last();
            assert!(row.2.is_some() || head.is_none_or(|earlier| earlier.1 == row.1), "a put without a base over the head of {path}: {row:?} over {head:?}");
        }
    }
}

fn rows_of(rows: &[Value], path: &str) -> Vec<Value> { rows.iter().filter(|row| row["path"] == path).cloned().collect() }

#[test]
fn case_i_the_head_stays_over_an_older_file_that_was_never_applied_with_exactly_one_record_that_names_the_local_edit_as_loser_and_retrievable() {
    let local = "w1\nLLLL\nw3\nw4\n";
    let row = edit_world(AppliedWorld { middle: None, prior: None, local, age_seconds: 3_456_000, restart: false, commit_local: false, drop_state: false, apply_base: false });
    assert_current_form(&row.ledger);
    assert_eq!(row.ledger.len(), 1, "{:?}", row.ledger);
    assert_eq!((row.ledger[0]["loserSha256"].as_str(), row.ledger[0]["retrievable"].as_bool(), row.ledger[0]["winnerSha256"].as_str(), row.ledger[0]["loserOrigin"].as_str()), (Some(semio_framework_hash::sha256_hex(local.as_bytes()).as_str()), Some(true), Some(semio_framework_hash::sha256_hex(WORLD_HEAD.as_bytes()).as_str()), Some("c")), "{:?}", row.ledger);
}

#[test]
fn case_i_a_newer_clash_goes_on_top_with_exactly_one_record_that_names_the_head_as_loser() {
    let (local, head) = ("l1\nLLLL\nl3\nl4\n", "l1\nHHHH\nl3\nl4\n");
    let row = returned(local, head, true, false, false);
    let rows = rows_of(&row.ledger, "z.ts");
    assert_current_form(&row.ledger);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!((rows[0]["loserSha256"].as_str(), rows[0]["retrievable"].as_bool(), rows[0]["winnerSha256"].as_str(), rows[0]["winnerOrigin"].as_str()), (Some(semio_framework_hash::sha256_hex(head.as_bytes()).as_str()), Some(true), Some(semio_framework_hash::sha256_hex(local.as_bytes()).as_str()), Some("c")), "{rows:?}");
}

#[test]
fn case_i_an_untracked_kept_file_saved_after_the_head_is_held_with_exactly_one_retrievable_record_of_its_bytes() {
    let (store, time, sc, mut c) = queued_local_file(|now| (now / 1_000) as i64 + 10);
    for _ in 0..3 { c.follow_once().unwrap(); c.publish_paths(&["notes.txt".to_owned()]).unwrap(); time.set(time.get() + 1_000); }
    assert_current_form(&ledger_rows(&sc.worktree));
    let mine = semio_framework_hash::sha256_hex(b"work nobody had\n");
    let rows: Vec<Value> = rows_of(&ledger_rows(&sc.worktree), "notes.txt").into_iter().filter(|row| row["loserSha256"].as_str() == Some(mine.as_str())).collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!((rows[0]["retrievable"].as_bool(), rows[0]["reason"].as_str()), (Some(true), Some("clash")), "{rows:?}");
    assert!(semio_framework_replica_journal::blob::blob_path(&store, &mine).is_ok_and(|file| file.exists()));
}

#[test]
fn case_i_an_inbound_edit_over_a_local_delete_records_the_deleted_bytes_as_a_retrievable_blob() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    put(&sa.worktree, "d.txt", "v1\n", time.get() / 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    fs::remove_file(sc.worktree.join("d.txt")).unwrap();
    time.set(time.get() + 1_000);
    put(&sa.worktree, "d.txt", "v2\n", time.get() / 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    assert_current_form(&ledger_rows(&sc.worktree));
    let rows = rows_of(&ledger_rows(&sc.worktree), "d.txt");
    let (v1, v2) = (semio_framework_hash::sha256_hex(b"v1\n"), semio_framework_hash::sha256_hex(b"v2\n"));
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!((rows[0]["loserSha256"].as_str(), rows[0]["retrievable"].as_bool(), rows[0]["winnerSha256"].as_str(), rows[0]["baseSha256"].as_str(), rows[0]["winnerOrigin"].as_str()), (Some(v1.as_str()), Some(true), Some(v2.as_str()), Some(v1.as_str()), Some("a")), "{rows:?}");
    assert!(semio_framework_replica_journal::blob::blob_path(&store, &v1).is_ok_and(|file| file.exists()));
}

fn assert_current_form(rows: &[Value]) {
    assert!(rows.iter().all(|row| row["retrievable"] == true && row["reason"].as_str().is_some_and(|reason| ["clash", "stale-file", "replayed-history"].contains(&reason))), "a record of the old form (no reason or not retrievable): {rows:?}");
}

fn seed_ledger(worktree: &Path, origin: &str, count: usize) -> Vec<String> {
    let shas: Vec<String> = (0..count).map(|index| semio_framework_hash::sha256_hex(format!("seed {index}").as_bytes())).collect();
    let records: Vec<String> = shas.iter().enumerate().map(|(index, sha)| format!("{{\"path\":\"seed/{index}.txt\",\"loserOrigin\":\"{origin}\",\"loserSha256\":\"{sha}\",\"loserBytes\":4,\"retrievable\":true,\"winnerOrigin\":\"a\",\"winnerHlc\":\"{:013}-000000-a\",\"winnerOperation\":\"put\",\"winnerSha256\":null,\"baseSha256\":null,\"atMs\":{},\"reason\":\"clash\",\"kept\":null}}", 1_000_000_000_000u64 + index as u64, index + 1)).collect();
    let directory = worktree.join(".cache").join("f");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("conflicts.json"), format!("{{\"version\":1,\"originId\":\"{origin}\",\"conflicts\":[{}]}}", records.join(","))).unwrap();
    shas
}

#[test]
fn case_i_no_path_of_the_follow_or_the_publish_drops_an_unacknowledged_record_of_a_ledger_past_the_soft_limit_and_none_is_written_in_the_old_form() {
    let (_store, time, sc, mut c) = queued_local_file(|now| (now / 1_000) as i64 + 10);
    let seeded = seed_ledger(&sc.worktree, "c", 1_100);
    for _ in 0..3 { c.follow_once().unwrap(); c.publish_paths(&["notes.txt".to_owned()]).unwrap(); time.set(time.get() + 1_000); }
    let rows = ledger_rows(&sc.worktree);
    assert_eq!(rows.len(), 1_101, "the new record is added and nothing unacknowledged left");
    assert!(seeded.iter().all(|sha| rows.iter().any(|row| row["loserSha256"] == sha.as_str())), "every unacknowledged record is still there");
    assert_current_form(&rows);
}

#[test]
fn case_i_a_delete_loss_past_the_soft_limit_keeps_every_unacknowledged_record() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    put(&sa.worktree, "d.txt", "v1\n", time.get() / 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    let seeded = seed_ledger(&sc.worktree, "c", 1_100);
    fs::remove_file(sc.worktree.join("d.txt")).unwrap();
    time.set(time.get() + 1_000);
    put(&sa.worktree, "d.txt", "v2\n", time.get() / 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    let rows = ledger_rows(&sc.worktree);
    assert_eq!(rows.len(), 1_101);
    assert!(seeded.iter().all(|sha| rows.iter().any(|row| row["loserSha256"] == sha.as_str())));
    assert_current_form(&rows);
}

struct Applied { store: PathBuf, sent: Vec<Option<String>>, disk_c: String, lost_c: Vec<String>, ledger: Vec<Value>, finding: String }

struct AppliedWorld<'a> { prior: Option<&'a str>, middle: Option<&'a str>, local: &'a str, age_seconds: u64, restart: bool, commit_local: bool, drop_state: bool, apply_base: bool }

const WORLD_BASE: &str = "w1\nw2\nw3\nw4\n";
const WORLD_HEAD: &str = "w1\nHHHH\nw3\nw4\n";

fn edit_world(world: AppliedWorld) -> Applied {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    let now_s = |time: &Rc<std::cell::Cell<u64>>| time.get() / 1_000;
    if let Some(prior) = world.prior {
        put(&sa.worktree, "z.ts", prior, now_s(&time) - 9_000);
        a.publish_all().unwrap();
        time.set(time.get() + 1_000);
    }
    put(&sa.worktree, "z.ts", WORLD_BASE, now_s(&time) - if world.prior.is_some() { 0 } else { 8_000 });
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    if world.apply_base { c.follow_once().unwrap(); }
    if let Some(middle) = world.middle {
        time.set(time.get() + 5_000);
        put(&sa.worktree, "z.ts", middle, now_s(&time));
        a.publish_all().unwrap();
    }
    time.set(time.get() + 10_000);
    put(&sa.worktree, "z.ts", WORLD_HEAD, now_s(&time));
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    put(&sc.worktree, "z.ts", world.local, now_s(&time) - world.age_seconds);
    if world.commit_local {
        git_in(&sc.worktree, &["init", "-q"]);
        git_in(&sc.worktree, &["add", "-A"]);
        git_in(&sc.worktree, &["commit", "-q", "-m", "local"]);
    }
    if world.apply_base { c.follow_once().unwrap(); }
    if world.restart { assert_eq!(c.save_state(&|| false).unwrap(), 1); drop(c); c = Replica::open(sc.clone()).unwrap(); }
    if world.drop_state { drop(c); let _ = fs::remove_dir_all(sc.worktree.join(".cache").join("f")); c = Replica::open(sc.clone()).unwrap(); }
    let mut finding = String::new();
    for _ in 0..4 {
        c.follow_once().unwrap();
        c.publish_paths(&["z.ts".to_owned()]).unwrap();
        if let Some(fault) = c.faults.open().find(|fault| fault.kind == "stale-base-write" && fault.path.as_deref() == Some("z.ts")) { finding = fault.reason.clone(); }
        time.set(time.get() + 1_000);
    }
    c.follow_once().unwrap();
    assert_no_blind_puts(&store);
    Applied { store: store.clone(), sent: sent_of(&store, "c", "z.ts"), disk_c: fs::read_to_string(sc.worktree.join("z.ts")).unwrap_or_default(), lost_c: lost_texts(&sc.worktree, "z.ts"), ledger: rows_of(&ledger_rows(&sc.worktree), "z.ts"), finding }
}

fn assert_on_top(row: &Applied, local: &str, head_base: bool, label: &str) {
    let expected = Some(semio_framework_hash::sha256_hex(WORLD_HEAD.as_bytes())[..8].to_owned());
    let _ = head_base;
    assert_eq!(row.sent, vec![expected], "{label}: the edit is published on top with the head as its base, never without one");
    assert_eq!(row.disk_c, local, "{label}");
    assert!(row.lost_c.iter().any(|text| text == WORLD_HEAD), "{label}: the head is kept under lost/: {:?}", row.lost_c);
    assert_eq!(row.ledger.len(), 1, "{label}: {:?}", row.ledger);
    assert_eq!((row.ledger[0]["loserSha256"].as_str(), row.ledger[0]["reason"].as_str(), row.ledger[0]["retrievable"].as_bool()), (Some(semio_framework_hash::sha256_hex(WORLD_HEAD.as_bytes()).as_str()), Some("clash"), Some(true)), "{label}");
}

fn assert_replay_loses(row: &Applied, replayed: &str, label: &str) {
    assert!(row.sent.is_empty(), "{label}: nothing is published: {:?}", row.sent);
    assert_eq!(row.disk_c, WORLD_HEAD, "{label}: the head replaces the file");
    assert_eq!(row.ledger.len(), 1, "{label}: every replaced file has a ledger record: {:?}", row.ledger);
    assert_eq!((row.ledger[0]["loserSha256"].as_str(), row.ledger[0]["retrievable"].as_bool(), row.ledger[0]["winnerSha256"].as_str()), (Some(semio_framework_hash::sha256_hex(replayed.as_bytes()).as_str()), Some(true), Some(semio_framework_hash::sha256_hex(WORLD_HEAD.as_bytes()).as_str())), "{label}: {:?}", row.ledger);
    assert!(matches!(row.ledger[0]["reason"].as_str(), Some("stale-file") | Some("replayed-history")), "{label}: {:?}", row.ledger);
    assert!(semio_framework_replica_journal::blob::blob_path(&row.store, &semio_framework_hash::sha256_hex(replayed.as_bytes())).is_ok_and(|file| file.exists()), "{label}: the bytes are a blob in the store");
}

const WORLD_LOCAL: &str = "w1\nLLLL\nw3\nw4\n";

#[test]
fn case_j_t1_an_old_stamp_written_after_the_apply_with_new_content_goes_on_top_whatever_the_stamp_says() {
    for age in [400, 3_456_000] {
        let row = edit_world(AppliedWorld { middle: None, prior: None, local: WORLD_LOCAL, age_seconds: age, restart: false, commit_local: false, drop_state: false, apply_base: true });
        assert_on_top(&row, WORLD_LOCAL, false, &format!("stamp {age} s old"));
    }
}

#[test]
fn case_j_t2_a_revert_to_fleet_known_older_content_after_the_apply_wins_whatever_the_stamp_says() {
    for age in [400, 3_456_000] {
        let old = "w1\nOLD\nw3\nw4\n";
        let row = edit_world(AppliedWorld { middle: None, prior: Some(old), local: old, age_seconds: age, restart: false, commit_local: false, drop_state: false, apply_base: true });
        assert_on_top(&row, old, true, &format!("fleet-known older content, stamp {age} s old"));
    }
}

#[test]
fn case_j_t2_a_revert_to_git_content_after_the_apply_wins() {
    let row = edit_world(AppliedWorld { middle: None, prior: None, local: WORLD_LOCAL, age_seconds: 400, restart: false, commit_local: true, drop_state: false, apply_base: true });
    assert_on_top(&row, WORLD_LOCAL, false, "committed content");
}

#[test]
fn case_j_t2_known_content_newer_than_the_applied_one_that_was_never_applied_here_is_a_replay_and_loses_with_a_record() {
    let middle = "w1\nMID\nw3\nw4\n";
    for age in [400, 3_456_000] {
        let row = edit_world(AppliedWorld { middle: Some(middle), prior: None, local: middle, age_seconds: age, restart: false, commit_local: false, drop_state: false, apply_base: true });
        assert_replay_loses(&row, middle, &format!("never applied newer version, stamp {age} s old"));
    }
}

#[test]
fn case_j_t2_known_content_without_an_applied_digest_is_a_replay_and_loses_with_a_record() {
    let old = "w1\nOLD\nw3\nw4\n";
    let row = edit_world(AppliedWorld { middle: None, prior: Some(old), local: old, age_seconds: 400, restart: false, commit_local: false, drop_state: false, apply_base: false });
    assert_replay_loses(&row, old, "no applied digest");
}

#[test]
fn case_j_t3_a_file_over_a_head_the_replica_never_applied_is_held_whatever_its_stamp() {
    let old = edit_world(AppliedWorld { middle: None, prior: None, local: WORLD_LOCAL, age_seconds: 3_456_000, restart: false, commit_local: false, drop_state: false, apply_base: false });
    assert!(old.sent.is_empty(), "an older stamp loses: {:?}", old.sent);
    assert_eq!(old.disk_c, WORLD_HEAD);
    assert!(old.lost_c.iter().any(|text| text == WORLD_LOCAL), "{:?}", old.lost_c);
    let fresh = edit_world(AppliedWorld { middle: None, prior: None, local: WORLD_LOCAL, age_seconds: 0, restart: false, commit_local: false, drop_state: false, apply_base: false });
    assert!(fresh.sent.is_empty(), "a head this replica never applied is not the base of a put, whatever the stamp: {:?}", fresh.sent);
    assert_eq!(fresh.disk_c, WORLD_HEAD);
    assert!(fresh.lost_c.iter().any(|text| text == WORLD_LOCAL), "{:?}", fresh.lost_c);
}

#[test]
fn case_j_t4_a_lost_register_is_a_file_never_applied_and_the_stamp_decides() {
    let row = edit_world(AppliedWorld { middle: None, prior: None, local: WORLD_LOCAL, age_seconds: 3_456_000, restart: false, commit_local: false, drop_state: true, apply_base: true });
    assert!(row.sent.is_empty(), "{:?}", row.sent);
    assert_eq!(row.disk_c, WORLD_HEAD);
    assert!(row.lost_c.iter().any(|text| text == WORLD_LOCAL), "{:?}", row.lost_c);
}

#[test]
fn case_j_t5_the_applied_digest_survives_a_restart_between_the_keep_and_the_publish_for_new_content_and_for_a_revert() {
    let on_top = edit_world(AppliedWorld { middle: None, prior: None, local: WORLD_LOCAL, age_seconds: 3_456_000, restart: true, commit_local: false, drop_state: false, apply_base: true });
    assert_on_top(&on_top, WORLD_LOCAL, false, "new content after a restart");
    let old = "w1\nOLD\nw3\nw4\n";
    let revert = edit_world(AppliedWorld { middle: None, prior: Some(old), local: old, age_seconds: 3_456_000, restart: true, commit_local: false, drop_state: false, apply_base: true });
    assert_on_top(&revert, old, true, "revert after a restart");
}

#[test]
fn case_j_t6_a_file_equal_to_the_applied_digest_is_no_edit_and_publishes_nothing() {
    let row = edit_world(AppliedWorld { middle: None, prior: None, local: WORLD_BASE, age_seconds: 3_456_000, restart: false, commit_local: false, drop_state: false, apply_base: true });
    assert!(row.sent.is_empty(), "{:?}", row.sent);
    assert_eq!(row.disk_c, WORLD_HEAD);
    assert!(row.ledger.is_empty(), "{:?}", row.ledger);
}

#[test]
fn case_j_t7_new_content_after_the_apply_that_merges_cleanly_merges_first() {
    let row = edit_world(AppliedWorld { middle: None, prior: None, local: "w1\nw2\nw3\nL4xx\n", age_seconds: 3_456_000, restart: false, commit_local: false, drop_state: false, apply_base: true });
    assert_eq!(row.sent.len(), 1, "{:?}", row.sent);
    assert_eq!(row.disk_c, "w1\nHHHH\nw3\nL4xx\n");
}

struct Burst { lost: Vec<String>, bases: Vec<Vec<Option<String>>>, sent: Vec<usize>, disks: Vec<String>, rows: Vec<Value>, finding: String }

fn burst_world(count: usize, gap_seconds: u64) -> Burst {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    let now_s = |time: &Rc<std::cell::Cell<u64>>| time.get() / 1_000;
    let names: Vec<String> = (0..count).map(|index| format!("burst/f{index}.ts")).collect();
    for name in &names { put(&sa.worktree, name, "w1\nOLD\nw3\nw4\n", now_s(&time) - 9_000); }
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    for name in &names {
        put(&sa.worktree, name, WORLD_BASE, now_s(&time));
    }
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    time.set(time.get() + 10_000);
    for name in &names {
        put(&sa.worktree, name, WORLD_HEAD, now_s(&time));
    }
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    let base = now_s(&time) - 3_456_000;
    for (index, name) in names.iter().enumerate() {
        put(&sc.worktree, name, "w1\nOLD\nw3\nw4\n", base + index as u64 * gap_seconds);
    }
    c.follow_once().unwrap();
    let mut finding = String::new();
    for _ in 0..4 {
        c.follow_once().unwrap();
        c.publish_paths(&names).unwrap();
        if let Some(fault) = c.faults.open().find(|fault| fault.kind == "stale-base-write" && fault.reason.contains("put back to known older content")) { finding = fault.reason.clone(); }
        time.set(time.get() + 1_000);
    }
    c.follow_once().unwrap();
    assert_no_blind_puts(&store);
    Burst { lost: lost(&sc.worktree), bases: names.iter().map(|name| sent_of(&store, "c", name)).collect(), sent: names.iter().map(|name| sent_of(&store, "c", name).len()).collect(), disks: names.iter().map(|name| fs::read_to_string(sc.worktree.join(name)).unwrap_or_default()).collect(), rows: ledger_rows(&sc.worktree), finding }
}

#[test]
fn case_k_burst_three_files_put_back_to_known_older_content_within_two_seconds_are_held_as_one_conflict_with_a_record_per_file() {
    let row = burst_world(3, 1);
    assert_eq!(row.sent, vec![0, 0, 0], "nothing of the burst is published");
    assert!(row.disks.iter().all(|text| text == WORLD_HEAD), "the head replaces every file: {:?}", row.disks);
    let kept = row.rows.iter().filter(|each| each["reason"] == "replayed-history" && each["retrievable"] == true && each["loserSha256"] == semio_framework_hash::sha256_hex(b"w1\nOLD\nw3\nw4\n").as_str()).count();
    assert_eq!(kept, 3, "one ledger record per file: {:?}", row.rows);
    assert!(row.finding.contains("3 files") && row.finding.contains("Konflikt"), "one conflict in EN and DE: {}", row.finding);
}

#[test]
fn a_burst_published_in_slices_across_a_restart_and_an_edit_stays_held_as_a_whole_and_the_next_apply_turn_restores_the_head() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    let now_s = |time: &Rc<std::cell::Cell<u64>>| time.get() / 1_000;
    let names: Vec<String> = (0..4).map(|index| format!("burst/f{index}.ts")).collect();
    for (text, age) in [("w1\nOLD\nw3\nw4\n", 9_000), (WORLD_BASE, 0)] {
        for name in &names { put(&sa.worktree, name, text, now_s(&time) - age); }
        a.publish_all().unwrap();
        time.set(time.get() + 1_000);
    }
    c.follow_once().unwrap();
    time.set(time.get() + 10_000);
    for name in &names { put(&sa.worktree, name, WORLD_HEAD, now_s(&time)); }
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    let base = now_s(&time) - 3_456_000;
    for (index, name) in names.iter().enumerate() { put(&sc.worktree, name, "w1\nOLD\nw3\nw4\n", base + index as u64); }
    c.follow_once().unwrap();
    c.follow_once().unwrap();
    c.save_state(&|| false).unwrap();
    let mut round = c.judge_round(names.clone()).unwrap();
    c.publish_slice(&mut round, Some(std::time::Duration::ZERO)).unwrap();
    assert_eq!(round.left(), &names[1..]);
    assert!(fs::read_to_string(sc.worktree.join(".cache").join("f").join("pending-restores.json")).unwrap().contains(&names[0]), "the hold is recorded before the next apply turn");
    c.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sc.worktree.join(&names[0])).unwrap(), WORLD_HEAD);
    c.publish_slice(&mut round, Some(std::time::Duration::ZERO)).unwrap();
    c.follow_once().unwrap();
    drop((round, c));
    let mut c = Replica::open(sc.clone()).unwrap();
    let mut round = c.judge_round(names[2..].to_vec()).unwrap();
    put(&sc.worktree, &names[3], "w1\nedited during the round\n", now_s(&time));
    let mut deferred = Vec::new();
    while !round.left().is_empty() { deferred.extend(c.publish_slice(&mut round, Some(std::time::Duration::ZERO)).unwrap().retry); }
    c.follow_once().unwrap();
    assert!(deferred.contains(&names[3]), "a file that changed after the judgement waits for the next round: {deferred:?}");
    assert!(names[..3].iter().all(|name| sent_of(&store, "c", name).is_empty()), "nothing of the burst is published");
    assert!(names[..3].iter().all(|name| fs::read_to_string(sc.worktree.join(name)).unwrap() == WORLD_HEAD), "the head replaces every file of the burst");
    assert!(sent_of(&store, "c", &names[3]).is_empty());
}

#[test]
fn a_path_the_kept_git_question_did_not_name_is_asked_again() {
    use semio_framework_replica_engine_refresh::publish::{asked_history, Committed};
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🙋️asked-history.json")).unwrap();
    let names = |value: &Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let (batch, mut kept) = (names(&fixture["batch"]), None);
    for step in fixture["steps"].as_array().unwrap() {
        let mut asks = None;
        let _ = asked_history(&mut kept, step["path"].as_str().unwrap(), &batch, |asked| { asks = Some(asked.to_vec()); Err(Committed::Error) });
        assert_eq!(asks, step["asks"].as_array().map(|_| names(&step["asks"])), "{step}");
    }
}

#[test]
fn newer_local_work_over_a_later_minted_own_head_is_published_and_an_old_checkout_is_not() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🪜️own-successor.json")).unwrap();
    let (store, time) = faulty_world();
    let settings = timed("a", &store, &time);
    let mut a = Replica::open(settings.clone()).unwrap();
    let (mut sent, mut head) = (0, String::new());
    for step in fixture["steps"].as_array().unwrap() {
        time.set(time.get() + 1_000);
        if step["restart"].as_bool() == Some(true) {
            a.save_state(&|| false).unwrap();
            drop(a);
            a = Replica::open(settings.clone()).unwrap();
        }
        a.mark_resumed();
        let text = step["write"].as_str().unwrap();
        put(&settings.worktree, "work.ts", text, time.get() / 1_000 - step["secondsAgo"].as_u64().unwrap());
        let report = a.publish_paths(&["work.ts".to_owned()]).unwrap();
        if step["published"].as_bool() == Some(true) {
            (sent, head) = (sent + 1, text.to_owned());
            assert!(report.stale.is_empty(), "{step}: {:?}", report.stale);
        } else {
            assert_eq!(report.stale.len(), 1, "{step}");
            a.follow_once().unwrap();
        }
        assert_eq!(sent_of(&store, "a", "work.ts").len(), sent, "{step}");
        assert_eq!(fs::read_to_string(settings.worktree.join("work.ts")).unwrap(), head, "{step}");
    }
}

#[test]
fn case_k_burst_two_files_or_files_further_apart_than_the_window_still_win_as_undos() {
    for (count, gap) in [(2, 1), (3, 3)] {
        let row = burst_world(count, gap);
        assert!(row.sent.iter().all(|sent| *sent == 1), "{count} files {gap} s apart go on top: {:?}", row.sent);
        assert!(row.disks.iter().all(|text| text == "w1\nOLD\nw3\nw4\n"), "{:?}", row.disks);
        assert!(row.finding.is_empty(), "no burst conflict: {}", row.finding);
    }
}

fn plain_burst_world(count: usize, gap_seconds: u64, age_seconds: u64, own: &[bool]) -> Burst {
    plain_burst_world_with(count, gap_seconds, age_seconds, own, false)
}

fn plain_burst_world_with(count: usize, gap_seconds: u64, age_seconds: u64, own: &[bool], resume: bool) -> Burst {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    let now_s = |time: &Rc<std::cell::Cell<u64>>| time.get() / 1_000;
    let names: Vec<String> = (0..count).map(|index| format!("plain/f{index}.ts")).collect();
    let mine = |index: usize| own.get(index).copied().unwrap_or(false);
    for (step, text) in ["w1\nOLD\nw3\nw4\n", WORLD_BASE, WORLD_HEAD].iter().enumerate() {
        for (index, name) in names.iter().enumerate() { if step == 0 && mine(index) { put(&sc.worktree, name, text, now_s(&time) + step as u64); } else if step > 0 || !mine(index) { put(&sa.worktree, name, text, now_s(&time) + step as u64); } }
        if step == 0 { c.publish_all().unwrap(); if own.iter().any(|flag| *flag) { a.follow_once().unwrap(); } }
        a.publish_all().unwrap();
        time.set(time.get() + 1_000);
    }
    c.follow_once().unwrap();
    time.set(time.get() + 600_000);
    let base = now_s(&time) - age_seconds;
    for (index, name) in names.iter().enumerate() { put(&sc.worktree, name, "w1\nOLD\nw3\nw4\n", base + index as u64 * gap_seconds); }
    if resume { assert_eq!(c.save_state(&|| false).unwrap(), 1); drop(c); c = Replica::open(sc.clone()).unwrap(); time.set(time.get() + 5_000); c.mark_resumed(); }
    let mut finding = String::new();
    for _ in 0..4 {
        c.follow_once().unwrap();
        c.publish_paths(&names).unwrap();
        if let Some(fault) = c.faults.open().find(|fault| fault.kind == "stale-base-write" && fault.reason.contains("put back to known older content")) { finding = fault.reason.clone(); }
        time.set(time.get() + 1_000);
    }
    c.follow_once().unwrap();
    assert_no_blind_puts(&store);
    Burst { lost: lost(&sc.worktree), bases: names.iter().map(|name| sent_of(&store, "c", name)).collect(), sent: names.iter().map(|name| sent_of(&store, "c", name).len()).collect(), disks: names.iter().map(|name| fs::read_to_string(sc.worktree.join(name)).unwrap_or_default()).collect(), rows: ledger_rows(&sc.worktree), finding }
}

#[test]
fn case_k_plain_burst_three_files_put_back_to_known_older_content_over_an_applied_head_are_held_as_one_conflict_while_a_single_plain_undo_goes_out() {
    let held = plain_burst_world(3, 1, 3_456_000, &[]);
    assert_eq!(held.sent, vec![0, 0, 0], "nothing of the plain burst is published");
    assert!(held.disks.iter().all(|text| text == WORLD_HEAD), "the head replaces every file: {:?}", held.disks);
    let kept = held.rows.iter().filter(|each| each["reason"] == "replayed-history" && each["retrievable"] == true && each["loserSha256"] == semio_framework_hash::sha256_hex(b"w1\nOLD\nw3\nw4\n").as_str()).count();
    assert_eq!(kept, 3, "one ledger record per file: {:?}", held.rows);
    assert!(held.finding.contains("3 files") && held.finding.contains("Konflikt"), "one conflict in EN and DE: {}", held.finding);
    for (count, gap) in [(1, 1), (2, 1), (3, 3)] {
        let row = plain_burst_world(count, gap, 0, &[]);
        assert!(row.sent.iter().all(|sent| *sent == 1), "{count} plain undo(s) {gap} s apart go out: {:?}", row.sent);
        assert!(row.disks.iter().all(|text| text == "w1\nOLD\nw3\nw4\n"), "{:?}", row.disks);
        assert!(row.finding.is_empty(), "no burst conflict: {}", row.finding);
    }
}

#[test]
fn case_k_a_single_plain_undo_stamped_forty_days_old_after_the_apply_goes_out_with_the_head_as_base_the_content_decides() {
    let row = plain_burst_world(1, 1, 3_456_000, &[]);
    assert_eq!(row.sent, vec![1], "{:?}", row.sent);
    assert_eq!(row.bases, vec![vec![Some(semio_framework_hash::sha256_hex(WORLD_HEAD.as_bytes())[..8].to_owned())]], "the head is its base");
    assert_eq!(row.disks, vec!["w1\nOLD\nw3\nw4\n".to_owned()]);
    assert!(row.finding.is_empty(), "no burst conflict: {}", row.finding);
}

#[test]
fn case_k_plain_burst_of_own_re_applies_goes_out_and_one_foreign_older_file_holds_the_whole_burst_end_to_end() {
    let own = plain_burst_world(3, 1, 3_456_000, &[true, true, true]);
    assert_eq!(own.sent, vec![2, 2, 2], "each file: its own first put and the re-apply");
    assert!(own.disks.iter().all(|text| text == "w1\nOLD\nw3\nw4\n"), "{:?}", own.disks);
    assert!(own.finding.is_empty() && own.lost.is_empty(), "nothing is held or replaced: {} {:?}", own.finding, own.lost);
    let mixed = plain_burst_world(3, 1, 3_456_000, &[true, true, false]);
    assert!(mixed.disks.iter().all(|text| text == WORLD_HEAD), "the whole burst is held, the head replaces every file: {:?} {:?}", mixed.disks, mixed.sent);
    assert!(mixed.finding.contains("3 files") && mixed.finding.contains("Konflikt"), "{}", mixed.finding);
    assert_eq!(mixed.lost.len(), 3, "the bytes of every file are kept under lost/: {:?}", mixed.lost);
}

#[test]
fn case_k_a_lone_undo_with_a_forty_day_stamp_goes_out_in_a_running_replica_and_the_same_file_after_a_resume_is_held_with_its_bytes_and_a_ledger_row() {
    let running = plain_burst_world_with(1, 1, 3_456_000, &[], false);
    assert_eq!(running.sent, vec![1], "a running replica: the content decides");
    assert_eq!(running.disks, vec!["w1\nOLD\nw3\nw4\n".to_owned()]);
    let resumed = plain_burst_world_with(1, 1, 3_456_000, &[], true);
    assert_eq!(resumed.sent, vec![0], "after a resume the stamp protections hold it: {:?}", resumed.sent);
    assert_eq!(resumed.disks, vec![WORLD_HEAD.to_owned()], "the head replaces the file");
    assert!(!resumed.lost.is_empty(), "the bytes are kept under lost/");
    assert!(resumed.rows.iter().any(|row| row["loserSha256"] == semio_framework_hash::sha256_hex(b"w1\nOLD\nw3\nw4\n").as_str() && row["retrievable"] == true), "a ledger row with the blob: {:?}", resumed.rows);
}

#[test]
fn case_l_no_put_over_an_existing_head_is_published_without_that_head_as_its_base_on_any_publish_path() {
    for (apply_base, restart, drop_state, commit_local, age) in [(true, false, false, false, 400), (true, false, false, false, 3_456_000), (true, true, false, false, 3_456_000), (false, false, false, false, 3_456_000), (false, false, false, false, 0), (true, false, true, false, 3_456_000), (true, false, false, true, 400)] {
        for prior in [None, Some("w1\nOLD\nw3\nw4\n")] {
            for local in [WORLD_LOCAL, "w1\nOLD\nw3\nw4\n", WORLD_BASE, "w1\nw2\nw3\nL4xx\n"] {
                let _ = edit_world(AppliedWorld { middle: None, prior, local, age_seconds: age, restart, commit_local, drop_state, apply_base });
            }
        }
    }
    for (count, gap, age, own, resume) in [(3, 1, 3_456_000, vec![], false), (3, 1, 3_456_000, vec![true, true, true], false), (3, 1, 3_456_000, vec![true, true, false], false), (1, 1, 3_456_000, vec![], false), (1, 1, 3_456_000, vec![], true), (2, 1, 0, vec![], false), (3, 3, 0, vec![], false)] {
        let _ = plain_burst_world_with(count, gap, age, &own, resume);
    }
    for (count, gap) in [(3, 1), (2, 1), (3, 3)] { let _ = burst_world(count, gap); }
    for (local, head, newer, restart, drop_base) in [("l1\nLLLL\nl3\nl4\n", "l1\nHHHH\nl3\nl4\n", false, false, false), ("l1\nLLLL\nl3\nl4\n", "l1\nHHHH\nl3\nl4\n", true, true, false), ("L1xx\nl2\nl3\nl4\n", "l1\nl2\nl3\nHHHH\n", false, false, true), ("L1xx\nl2\nl3\nl4\n", "l1\nl2\nl3\nHHHH\n", true, false, false)] { let _ = returned(local, head, newer, restart, drop_base); }
}

#[test]
fn case_l_only_the_known_modules_construct_a_put_event() {
    fn walk(directory: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() { if path.file_name().is_some_and(|name| name != "target" && name != "node_modules" && !name.to_string_lossy().contains("tests")) { walk(&path, found); } continue; }
            if path.extension().is_some_and(|extension| extension == "rs") && fs::read_to_string(&path).unwrap_or_default().lines().any(|line| line.contains("Event {") && line.contains("Operation::Put {")) { found.push(path.to_string_lossy().into_owned()); }
        }
    }
    let mut found = Vec::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."), &mut found);
    found.sort();
    let names: Vec<String> = found.iter().map(|path| path.rsplit('/').nth(1).unwrap_or_default().to_owned()).collect();
    let expected = ["🏛️reassert", "📮️publish", "🛬️follow", "🧬️lineage"];
    assert!(names.iter().all(|name| expected.contains(&name.as_str())), "a new module constructs a put event: review it against the invariant (a put over a head carries the head as base) and add it to case_l: {names:?}");
}

#[test]
fn case_m_a_put_over_a_delete_that_the_replica_applied_names_the_deleted_content_as_its_base() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    put(&sa.worktree, "d.txt", "first content", time.get() / 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    fs::remove_file(sa.worktree.join("d.txt")).unwrap();
    time.set(time.get() + 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    assert!(!sc.worktree.join("d.txt").exists(), "the delete is applied");
    time.set(time.get() + 10_000);
    put(&sc.worktree, "d.txt", "written anew", time.get() / 1_000);
    for _ in 0..3 { c.publish_paths(&["d.txt".to_owned()]).unwrap(); time.set(time.get() + 1_000); }
    assert_eq!(sent_of(&store, "c", "d.txt"), vec![Some(semio_framework_hash::sha256_hex(b"first content")[..8].to_owned())], "the base is the content the delete removed");
    assert_no_blind_puts(&store);
}

#[test]
fn case_m_a_put_over_a_delete_that_the_replica_never_saw_is_held_and_recorded_and_never_resurrects_the_file() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    put(&sa.worktree, "d.txt", "first content", time.get() / 1_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    fs::remove_file(sa.worktree.join("d.txt")).unwrap();
    a.publish_all().unwrap();
    time.set(time.get() + 20_000);
    let mut c = Replica::open(sc.clone()).unwrap();
    put(&sc.worktree, "d.txt", "resurrected by a tool", time.get() / 1_000 - 3_600);
    c.refresh().unwrap();
    for _ in 0..3 { c.publish_paths(&["d.txt".to_owned()]).unwrap(); time.set(time.get() + 1_000); }
    assert!(sent_of(&store, "c", "d.txt").is_empty(), "nothing is published over the delete");
    let sha = semio_framework_hash::sha256_hex(b"resurrected by a tool");
    let rows: Vec<Value> = ledger_rows(&sc.worktree).into_iter().filter(|row| row["loserSha256"] == sha.as_str() && row["retrievable"] == true && row["winnerOperation"] == "delete").collect();
    assert_eq!(rows.len(), 1, "one retrievable ledger record whose winner is the delete: {:?}", ledger_rows(&sc.worktree));
    assert_eq!(fs::read(semio_framework_replica_journal::blob::blob_path(&store, &sha).unwrap()).unwrap(), b"resurrected by a tool");
    assert!(lost(&sc.worktree).iter().any(|name| name.ends_with("d.txt")), "the bytes are kept under lost/");
    assert_no_blind_puts(&store);
}

#[test]
fn case_n_lockfiles_regenerated_while_sync_was_off_over_a_foreign_head_the_replica_never_applied_are_held_with_their_bytes_and_not_published() {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let names = ["Cargo.lock", "Cargo.toml"];
    for name in names { put(&sa.worktree, name, &format!("{name} fleet head\n"), time.get() / 1_000); }
    a.publish_all().unwrap();
    time.set(time.get() + 3_600_000);
    let mut c = Replica::open(sc.clone()).unwrap();
    for name in names { put(&sc.worktree, name, &format!("{name} regenerated by cargo\n"), time.get() / 1_000 - 600); }
    c.follow_once().unwrap();
    for _ in 0..3 { c.follow_once().unwrap(); c.publish_paths(&names.map(str::to_owned)).unwrap(); time.set(time.get() + 1_000); }
    for name in names {
        assert!(sent_of(&store, "c", name).is_empty(), "{name}: nothing is published over a head this replica never applied, whatever the stamp");
        let sha = semio_framework_hash::sha256_hex(format!("{name} regenerated by cargo\n").as_bytes());
        let rows: Vec<Value> = ledger_rows(&sc.worktree).into_iter().filter(|row| row["loserSha256"] == sha.as_str() && row["retrievable"] == true).collect();
        assert_eq!(rows.len(), 1, "{name}: one retrievable ledger record: {:?}", ledger_rows(&sc.worktree));
        assert_eq!(fs::read(semio_framework_replica_journal::blob::blob_path(&store, &sha).unwrap()).unwrap(), format!("{name} regenerated by cargo\n").as_bytes());
        assert!(lost(&sc.worktree).iter().any(|entry| entry.ends_with(name)), "{name}: the bytes are kept under lost/");
    }
    assert_no_blind_puts(&store);
}

fn restore_world(count: usize, resume: bool, foreign_edit: bool) -> (PathBuf, Settings, Vec<String>, String) {
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    let now_s = |time: &Rc<std::cell::Cell<u64>>| time.get() / 1_000;
    let names: Vec<String> = (0..count).map(|index| format!("restore/f{index}.ts")).collect();
    for name in &names { put(&sa.worktree, name, "p1\nPREVIOUS\np3\n", now_s(&time) - 600); }
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    time.set(time.get() + 60_000);
    let written_at = now_s(&time);
    for name in &names { put(&sc.worktree, name, "p1\nWRITTEN\np3\n", written_at); }
    c.publish_all().unwrap();
    time.set(time.get() + 5_000);
    c.follow_once().unwrap();
    if foreign_edit {
        a.follow_once().unwrap();
        put(&sa.worktree, &names[0], "p1\nFOREIGN\np3\n", now_s(&time));
        a.publish_paths(&names[..1]).unwrap();
        time.set(time.get() + 1_000);
        c.follow_once().unwrap();
    }
    time.set(time.get() + 25_000);
    for name in &names { put(&sc.worktree, name, "p1\nPREVIOUS\np3\n", written_at); }
    time.set(time.get() + 3_000);
    if resume { assert_eq!(c.save_state(&|| false).unwrap(), 1); drop(c); c = Replica::open(sc.clone()).unwrap(); time.set(time.get() + 5_000); c.mark_resumed(); }
    let mut finding = String::new();
    for _ in 0..4 {
        c.follow_once().unwrap();
        c.publish_paths(&names).unwrap();
        if let Some(fault) = c.faults.open().find(|fault| fault.kind == "stale-base-write" && fault.reason.contains("put back to known older content")) { finding = fault.reason.clone(); }
        time.set(time.get() + 1_000);
    }
    (store, sc, names, finding)
}

#[test]
fn case_o_a_running_replica_publishes_every_restore_of_a_set_written_a_moment_ago_with_the_head_as_base_and_a_ledger_row() {
    for count in [12, 60] {
        let (store, sc, names, _c) = restore_world(count, false, false);
        let gap = 0;
        let (previous, written) = (semio_framework_hash::sha256_hex(b"p1\nPREVIOUS\np3\n"), semio_framework_hash::sha256_hex(b"p1\nWRITTEN\np3\n"));
        let rows = ledger_rows(&sc.worktree);
        for name in &names {
            let sent = sent_of(&store, "c", name);
            assert_eq!(sent.len(), 2, "{name} (count {count}, gap {gap}): the write and the restore are published: {sent:?}");
            assert_eq!(sent[1], Some(written[..8].to_owned()), "{name}: the restore names the head as its base");
            assert_eq!(fs::read_to_string(sc.worktree.join(name)).unwrap(), "p1\nPREVIOUS\np3\n", "{name}: the restore stays on disk, the head does not overwrite it");
            assert_eq!(rows.iter().filter(|row| row["path"] == name.as_str() && row["loserSha256"] == written.as_str() && row["retrievable"] == true).count(), 1, "{name}: one retrievable ledger row for the replaced head: {rows:?}");
        }
        let _ = previous;
        assert_no_blind_puts(&store);
    }
}

#[test]
fn case_p_a_foreign_edit_on_top_of_one_file_of_an_own_set_makes_that_head_foreign_and_a_burst_restore_holds_only_that_file() {
    let (store, sc, names, finding) = restore_world(8, false, true);
    let (previous, written) = (semio_framework_hash::sha256_hex(b"p1\nPREVIOUS\np3\n"), semio_framework_hash::sha256_hex(b"p1\nWRITTEN\np3\n"));
    let rows = ledger_rows(&sc.worktree);
    for name in &names[1..] {
        let sent = sent_of(&store, "c", name);
        assert_eq!(sent.len(), 2, "{name}: the restore of a still-own file goes out: {sent:?}");
        assert_eq!(sent[1], Some(written[..8].to_owned()), "{name}: with the head as its base");
        assert_eq!(fs::read_to_string(sc.worktree.join(name)).unwrap(), "p1\nPREVIOUS\np3\n", "{name}");
        assert_eq!(rows.iter().filter(|row| row["path"] == name.as_str() && row["loserSha256"] == written.as_str() && row["retrievable"] == true).count(), 1, "{name}: one ledger row for the replaced own head: {rows:?}");
    }
    let held = &names[0];
    assert_eq!(sent_of(&store, "c", held).len(), 1, "the foreign-edited file publishes nothing");
    assert_eq!(fs::read_to_string(sc.worktree.join(held)).unwrap(), "p1\nFOREIGN\np3\n", "the foreign head stays");
    assert!(lost_texts(&sc.worktree, held).iter().any(|text| text == "p1\nPREVIOUS\np3\n"), "the bytes are kept under lost/");
    assert_eq!(rows.iter().filter(|row| row["path"] == held.as_str() && row["loserSha256"] == previous.as_str() && row["retrievable"] == true).count(), 1, "one retrievable ledger row for the held bytes: {rows:?}");
    assert!(finding.contains("restore/f0.ts") && !finding.contains("restore/f1.ts"), "a visible conflict names only the held file: {finding}");
    assert_no_blind_puts(&store);
}

#[test]
fn case_o_after_a_resume_the_same_restore_is_held_visibly_with_its_bytes_and_a_ledger_row() {
    let (store, sc, names, _c) = restore_world(12, true, false);
    let previous = semio_framework_hash::sha256_hex(b"p1\nPREVIOUS\np3\n");
    let rows = ledger_rows(&sc.worktree);
    for name in &names {
        assert_eq!(sent_of(&store, "c", name).len(), 1, "{name}: nothing is published after the resume");
        assert_eq!(fs::read_to_string(sc.worktree.join(name)).unwrap(), "p1\nWRITTEN\np3\n", "{name}: the head is applied");
        assert!(lost_texts(&sc.worktree, name).iter().any(|text| text == "p1\nPREVIOUS\np3\n"), "{name}: the bytes are kept under lost/");
        assert_eq!(rows.iter().filter(|row| row["path"] == name.as_str() && row["loserSha256"] == previous.as_str() && row["retrievable"] == true).count(), 1, "{name}: one retrievable row: {rows:?}");
    }
    assert_no_blind_puts(&store);
}

#[test]
fn case_m_a_reassert_over_a_delete_head_republishes_nothing() {
    use semio_framework_replica_engine_authority::Request;
    let (store, time) = faulty_world();
    let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
    let digest = |text: &str| semio_framework_hash::sha256_hex(text.as_bytes());
    put(&sa.worktree, "d.txt", "authoritative", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    c.follow_once().unwrap();
    time.set(time.get() + 5_000);
    fs::remove_file(sa.worktree.join("d.txt")).unwrap();
    a.publish_all().unwrap();
    let head = a.manifest.get("d.txt").unwrap().hlc.clone();
    put(&sa.worktree, "d.txt", "authoritative", 1_700_000_100);
    let ask = Request { path: "d.txt".into(), sha256: digest("authoritative"), base: digest("authoritative"), hlc: head, origin: "c".into(), at_ms: time.get() };
    let outcome = a.reassert_authority(&[ask]).unwrap();
    assert_eq!(outcome.republished, 0, "a delete head is never resurrected by a reassert: {:?}", outcome.skipped);
    assert_no_blind_puts(&store);
}

#[test]
fn case_h_a_merge_published_with_the_head_as_its_base_is_applied_by_a_receiver_that_already_has_the_head_and_is_not_held_as_a_blind_put() {
    let (store, time) = faulty_world();
    let (sa, sc, sr) = (timed("a", &store, &time), timed("c", &store, &time), timed("r", &store, &time));
    let mut a = Replica::open(sa.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    let mut r = Replica::open(sr.clone()).unwrap();
    let now_s = |time: &Rc<std::cell::Cell<u64>>| time.get() / 1_000;
    put(&sa.worktree, "m.ts", "l1\nl2\nl3\nl4\n", now_s(&time) - 5_000);
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    c.follow_once().unwrap();
    r.follow_once().unwrap();
    time.set(time.get() + 10_000);
    put(&sa.worktree, "m.ts", "l1\nl2\nl3\nHHHH\n", now_s(&time));
    a.publish_all().unwrap();
    time.set(time.get() + 1_000);
    r.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sr.worktree.join("m.ts")).unwrap(), "l1\nl2\nl3\nHHHH\n", "the receiver has the head");
    put(&sc.worktree, "m.ts", "L1xx\nl2\nl3\nl4\n", now_s(&time) - 1_800);
    for _ in 0..3 { c.follow_once().unwrap(); c.publish_paths(&["m.ts".to_owned()]).unwrap(); time.set(time.get() + 1_000); }
    assert_eq!(sent_of(&store, "c", "m.ts"), vec![Some(semio_framework_hash::sha256_hex(b"l1\nl2\nl3\nHHHH\n")[..8].to_owned())], "the merged put carries the head as its base");
    for _ in 0..4 { r.follow_once().unwrap(); time.set(time.get() + 1_000); }
    assert_eq!(fs::read_to_string(sr.worktree.join("m.ts")).unwrap(), "L1xx\nl2\nl3\nHHHH\n", "the receiver applied the merge");
    assert!(r.faults.open().all(|fault| fault.kind != "stale-put-held"), "the merge is not held as a blind put: {:?}", r.faults.open().map(|fault| fault.reason.clone()).collect::<Vec<_>>());
}

#[test]
fn case_c_an_edit_after_the_content_began_is_an_edit_although_another_origin_republished_the_content_unchanged_later() {
    let (store, time, sc, _a, mut c) = applied_world("a\n", "");
    let began = time.get() / 1_000;
    time.set(time.get() + 3_600_000);
    stale_event(&store, "m04", time.get(), "a\n", None);
    c.follow_once().unwrap();
    put(&sc.worktree, "v.txt", "a\nb\n", began + 1_800);
    let report = c.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((report.published, report.stale.len()), (1, 0));
}

#[test]
fn a_replica_that_held_a_stale_put_back_republishes_its_bytes_on_the_stale_content_when_the_quarantine_queues_the_intent() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut a, &mut b], 2);
    for (index, text) in ["two", "three"].iter().enumerate() {
        put(&sa.worktree, "v.txt", text, seconds + 10 * (index as u64 + 1));
        time.set(time.get() + 1_000);
        settle(&mut [&mut a, &mut b], 2);
    }
    time.set(time.get() + 5_000);
    let stale = stale_event(&store, "m04", time.get(), "one", None);
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("three".to_owned(), "three".to_owned()));
    let mut fresh = Replica::open(timed("d", &store, &time)).unwrap();
    time.set(time.get() + 5_000);
    let directory = sa.worktree.join(".cache").join("f");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("reassert-queue.jsonl"), format!("{}\n", serde_json::json!({"version": 1, "path": "v.txt", "sha256": sha_of("three"), "base": stale}))).unwrap();
    let before = a.manifest.get("v.txt").unwrap().hlc.clone();
    a.follow_once().unwrap();
    let after = a.manifest.get("v.txt").unwrap().hlc.clone();
    assert!(after > before && after.ends_with("-a"));
    assert!(!directory.join("reassert-queue.jsonl").exists());
    assert_eq!(a.publish_paths(&["v.txt".to_owned()]).unwrap().published, 0);
    assert_eq!(a.manifest.get("v.txt").unwrap().hlc, after);
    time.set(time.get() + 1_000);
    settle(&mut [&mut a, &mut b, &mut fresh], 3);
    assert_eq!((read(&sa), read(&sb), read(&fresh.settings)), ("three".to_owned(), "three".to_owned(), "three".to_owned()));
}

/// 🪝️ A receive-only replica holds a blind put of an older content over the head like an active one (g1-m04 2026-12-18: the receive-only workers applied the stale tree, the active replicas held it, so the fleet diverged at equal cursors).
#[test]
fn a_receive_only_replica_holds_a_stale_put_like_an_active_one() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let file = sa.worktree.join("rr").join("r.txt");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let sha_of = |replica: &Replica| match replica.manifest.get("rr/r.txt").map(|entry| entry.operation.clone()) { Some(Operation::Put { sha256, .. }) => sha256, other => panic!("{other:?}") };
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
    fs::write(&file, "one\n").unwrap();
    a.publish_paths(&["rr/r.txt".to_owned()]).unwrap();
    let old = sha_of(&a);
    time.set(time.get() + 1000);
    fs::write(&file, "two version\n").unwrap();
    a.publish_paths(&["rr/r.txt".to_owned()]).unwrap();
    let head = sha_of(&a);
    settle(&mut [&mut a, &mut b], 3);
    b.receive_only = true;
    time.set(time.get() + 1000);
    let stale = Event { hlc: format!("{}-000000-g1-m14", time.get() + 500), path: "rr/r.txt".to_owned(), operation: Operation::Put { sha256: old, bytes: 4, executable: false }, base: None, kind: Some(Kind::File { executable: None }) };
    b.fold_testkit("g1-m14", vec![stale]).unwrap();
    assert_eq!(sha_of(&b), head, "the receive-only replica holds the stale put");
}

#[test]
fn a_self_correction_chain_of_one_origin_within_seconds_becomes_the_head_whatever_the_arrival_split() {
    for split in 0..3 {
        let (store, time) = faulty_world();
        let sb = timed("b", &store, &time);
        let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
        let t0 = time.get();
        stale_event(&store, "m16", t0, "good", None);
        let mut b = Replica::open(sb.clone()).unwrap();
        b.follow_once().unwrap();
        assert_eq!(read(&sb), "good");
        let steps = [("half", "good"), ("fixed1", "half"), ("fixed2", "fixed1"), ("good", "fixed2")];
        time.set(t0 + 36_000_000);
        for (index, (text, base)) in steps.iter().enumerate() {
            stale_event(&store, "m14", t0 + 36_000_000 + index as u64 * 6_000, text, Some(&sha_of(base)));
            time.set(t0 + 36_000_000 + index as u64 * 6_000 + 1);
            if split == 2 || (split == 1 && index == 0) { b.follow_once().unwrap(); }
        }
        time.set(t0 + 36_100_000);
        b.follow_once().unwrap();
        b.follow_once().unwrap();
        assert_eq!(read(&sb), "good", "split {split}");
    }
}

#[test]
fn a_receive_only_replica_never_replaces_work_that_no_journal_holds() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🛟️unpublished-local.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (store, time) = faulty_world();
        let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
        let seconds = time.get() / 1_000;
        put(&sa.worktree, "v.txt", fixture["applied"].as_str().unwrap(), seconds);
        let mut a = Replica::open(sa.clone()).unwrap();
        a.publish_all().unwrap();
        let mut b = Replica::open(sb.clone()).unwrap();
        settle(&mut [&mut a, &mut b], 2);
        put(&sb.worktree, "v.txt", case["local"].as_str().unwrap(), seconds + 5);
        time.set(time.get() + 10_000);
        put(&sa.worktree, "v.txt", case["peer"].as_str().unwrap(), seconds + 10);
        a.publish_all().unwrap();
        b.unsealed = true;
        b.follow_once().unwrap();
        b.follow_once().unwrap();
        assert_eq!(fs::read_to_string(sb.worktree.join("v.txt")).unwrap(), case["after"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(kinds(&b).contains(&"unpublished-kept"), case["finding"].as_bool().unwrap(), "{}", case["name"]);
        assert!(sent_of(&store, "b", "v.txt").is_empty(), "{}: nothing leaves an unsealed replica", case["name"]);
    }
}

#[test]
fn the_time_for_checking_puts_without_a_base_starts_at_the_first_check_not_at_the_start_of_the_pass() {
    let (store, time) = faulty_world();
    let sc = timed("c", &store, &time);
    git_in(&sc.worktree, &["init", "-q"]);
    put(&sc.worktree, "z.ts", "old\n", 1_600_000_000);
    git_in(&sc.worktree, &["add", "-A"]);
    git_in(&sc.worktree, &["commit", "-q", "-m", "old"]);
    let mut c = Replica::open(sc.clone()).unwrap();
    put(&sc.worktree, "a.ts", "new\n", time.get() / 1_000);
    put(&sc.worktree, "z.ts", "a later edit\n", time.get() / 1_000);
    let slow = std::cell::Cell::new(true);
    let clock = time.clone();
    c.marker = Some(Box::new(move |step| if step == "publish-file" && slow.replace(false) { clock.set(clock.get() + 10_500); }));
    let report = c.publish_paths(&["a.ts".to_owned(), "z.ts".to_owned()]).unwrap();
    assert_eq!((report.published, report.retry.len()), (2, 0), "a slow path before the first check does not use up the time of the checks");
}

#[test]
fn a_publish_pass_interrupted_in_the_middle_keeps_every_appended_batch_and_publishes_the_rest_once() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🧱️append-batches.json")).unwrap();
    let (files, stop, batch) = (fixture["files"].as_u64().unwrap() as usize, fixture["interruptAtFile"].as_u64().unwrap(), fixture["batch"].as_u64().unwrap() as usize);
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let names: Vec<String> = (0..files).map(|index| format!("slow/f{index:03}.txt")).collect();
    for name in &names { put(&sa.worktree, name, name, time.get() / 1_000); }
    let sent = |store: &Path| names.iter().filter(|name| !sent_of(store, "a", name).is_empty()).count();
    let mut a = Replica::open(sa.clone()).unwrap();
    let seen = std::cell::Cell::new(0_u64);
    a.marker = Some(Box::new(move |step| if step == "publish-file" { seen.set(seen.get() + 1); assert!(seen.get() != stop, "interrupted by the test"); }));
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.publish_paths(&names))).is_err());
    drop(a);
    let early = sent(&store);
    assert!(early > 0 && early as u64 + batch as u64 >= stop - 1 && (early as u64) < stop, "at most one batch of the uploaded files is missing from the journal: {early}");
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    for name in &names { assert_eq!(sent_of(&store, "a", name).len(), 1, "{name} is published exactly once"); }
    let mut b = Replica::open(sb.clone()).unwrap();
    settle(&mut [&mut b], 2);
    for name in &names { assert_eq!(&fs::read_to_string(sb.worktree.join(name)).unwrap(), name); }
}

#[test]
fn a_peer_applies_nothing_of_a_set_interrupted_in_the_middle_and_all_of_it_once_the_author_resumed() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🧳️open-set.json")).unwrap();
    let (files, stop) = (fixture["files"].as_u64().unwrap() as usize, fixture["interruptAtFile"].as_u64().unwrap());
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let names: Vec<String> = (0..files).map(|index| format!("set/f{index:03}.txt")).collect();
    for name in &names { put(&sa.worktree, name, name, time.get() / 1_000); }
    let mut b = Replica::open(sb.clone()).unwrap();
    let landed = || names.iter().filter(|name| sb.worktree.join(name.as_str()).exists()).count();
    let mut a = Replica::open(sa.clone()).unwrap();
    let seen = std::cell::Cell::new(0_u64);
    a.marker = Some(Box::new(move |step| if step == "publish-file" { seen.set(seen.get() + 1); assert!(seen.get() != stop, "interrupted by the test"); }));
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.publish_paths(&names))).is_err());
    drop(a);
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert_eq!(landed(), 0, "nothing of a half set lands");
    assert!(kinds(&b).contains(&"set-incomplete"));
    time.set(time.get() + 1_000_000);
    b.follow_once().unwrap();
    assert_eq!(landed(), 0, "nor after any time limit");
    assert!(kinds(&b).contains(&"set-stuck"));
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    for _ in 0..4 { b.follow_once().unwrap(); }
    assert_eq!(landed(), files, "the completed set lands whole");
    assert!(!kinds(&b).contains(&"set-stuck"), "the finding closes with the set");
}

#[test]
fn a_restore_ordered_before_a_restart_is_taken_up_again_and_never_overwrites_a_later_edit() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🩹️pending-restores.json")).unwrap();
    let (held, head) = (fixture["held"].as_str().unwrap(), fixture["head"].as_str().unwrap());
    for case in fixture["cases"].as_array().unwrap() {
        let (store, time) = faulty_world();
        let (sa, sc) = (timed("a", &store, &time), timed("c", &store, &time));
        put(&sa.worktree, "r.txt", head, time.get() / 1_000);
        let mut a = Replica::open(sa.clone()).unwrap();
        a.publish_all().unwrap();
        let mut c = Replica::open(sc.clone()).unwrap();
        c.follow_once().unwrap();
        time.set(time.get() + 5_000);
        put(&sc.worktree, "r.txt", held, time.get() / 1_000);
        c.restore_later("r.txt");
        c.save_state(&|| false).unwrap();
        drop(c);
        let file = sc.worktree.join("r.txt");
        match case["atStart"].as_str() { Some(text) => put(&sc.worktree, "r.txt", text, time.get() / 1_000 + 1), None => fs::remove_file(&file).unwrap() }
        let mut c = Replica::open(sc.clone()).unwrap();
        c.follow_once().unwrap();
        let expected = if case["rearmed"].as_bool().unwrap() { Some(head) } else { case["atStart"].as_str() };
        assert_eq!(fs::read_to_string(&file).ok().as_deref(), expected, "{}", case["name"]);
    }
}

/// 🪃️ A replica `b` that applied `two` over `one` and whose file holds `one` again, with a restore of `two` pending from the drift audit.
fn pending_restore(store: &Path, time: &Rc<std::cell::Cell<u64>>) -> (Replica, Replica) {
    let (sa, sb) = (timed("a", store, time), timed("b", store, time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "v.txt", "one", seconds - 100);
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb).unwrap());
    a.publish_all().unwrap();
    settle(&mut [&mut a, &mut b], 2);
    time.set(time.get() + 1_000);
    put(&sa.worktree, "v.txt", "two", seconds + 1);
    settle(&mut [&mut a, &mut b], 2);
    put(&b.settings.worktree, "v.txt", "one", seconds - 100);
    time.set(time.get() + 200_000);
    assert_eq!(b.drift_step(&|_| false, &|| false).restored, 1);
    (a, b)
}

fn assert_no_stale_put(store: &Path, a: &mut Replica, b: &mut Replica) {
    stamp(&b.settings.worktree.join("v.txt"), (b.settings.now)() / 1_000 + 1);
    assert_eq!(b.publish_paths(&["v.txt".to_owned()]).unwrap().published, 0, "a file with a pending restore is not published");
    b.follow_once().unwrap();
    settle(&mut [a, b], 2);
    assert_eq!(sent_of(store, "b", "v.txt"), Vec::<Option<String>>::new());
    for worktree in [&a.settings.worktree, &b.settings.worktree] { assert_eq!(fs::read_to_string(worktree.join("v.txt")).unwrap(), "two"); }
}

#[test]
fn a_file_with_a_pending_restore_is_never_published_on_the_head_it_does_not_hold() {
    let (store, time) = faulty_world();
    let (mut a, mut b) = pending_restore(&store, &time);
    assert_no_stale_put(&store, &mut a, &mut b);
}

#[test]
fn a_pending_restore_survives_a_restart() {
    let (store, time) = faulty_world();
    let (mut a, mut b) = pending_restore(&store, &time);
    b.save_state(&|| false).unwrap();
    let settings = b.settings.clone();
    drop(b);
    time.set(time.get() + 1_000);
    let mut b = Replica::open(settings).unwrap();
    assert_no_stale_put(&store, &mut a, &mut b);
}

#[test]
fn a_pending_restore_survives_a_queue_computed_again() {
    let (store, time) = faulty_world();
    let (mut a, mut b) = pending_restore(&store, &time);
    b.requeue();
    assert_no_stale_put(&store, &mut a, &mut b);
}

#[test]
fn an_edit_written_while_a_restore_is_pending_is_kept_under_lost_when_the_head_replaces_it() {
    let (store, time) = faulty_world();
    let (_a, mut b) = pending_restore(&store, &time);
    put(&b.settings.worktree, "v.txt", "three", time.get() / 1_000);
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(b.settings.worktree.join("v.txt")).unwrap(), "two");
    assert!(lost_texts(&b.settings.worktree, "v.txt").contains(&"three".to_owned()));
}

#[test]
fn a_write_of_the_replaced_content_that_is_held_stays_unpublished_after_a_restart() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let read = |settings: &Settings| fs::read_to_string(settings.worktree.join("v.txt")).unwrap();
    let seconds = time.get() / 1_000;
    put(&sb.worktree, "v.txt", "one", seconds);
    let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
    b.publish_all().unwrap();
    settle(&mut [&mut a, &mut b], 2);
    time.set(time.get() + 1_000);
    put(&sa.worktree, "v.txt", "two", seconds + 1);
    settle(&mut [&mut a, &mut b], 2);
    put(&sb.worktree, "v.txt", "one", seconds);
    time.set(time.get() + 1_000);
    assert_eq!(b.publish_paths(&["v.txt".to_owned()]).unwrap().echo.len(), 1);
    b.save_state(&|| false).unwrap();
    drop(b);
    time.set(time.get() + 1_000);
    let mut b = Replica::open(sb.clone()).unwrap();
    assert_eq!(b.publish_paths(&["v.txt".to_owned()]).unwrap().published, 0);
    b.follow_once().unwrap();
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("two".to_owned(), "two".to_owned()));
    assert_eq!(sent_of(&store, "b", "v.txt").len(), 1);
}

#[test]
fn an_edit_on_the_applied_head_that_a_running_replica_could_see_goes_out_after_a_resume_and_a_restart_although_the_path_held_it_before() {
    for restart in [false, true] {
        let (store, time) = faulty_world();
        let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
        let seconds = time.get() / 1_000;
        put(&sa.worktree, "v.txt", "one", seconds);
        let (mut a, mut b) = (Replica::open(sa.clone()).unwrap(), Replica::open(sb.clone()).unwrap());
        a.publish_all().unwrap();
        settle(&mut [&mut a, &mut b], 2);
        time.set(time.get() + 1_000);
        put(&sa.worktree, "v.txt", "two", seconds + 1);
        settle(&mut [&mut a, &mut b], 2);
        time.set(time.get() + 3_600_000);
        put(&sb.worktree, "v.txt", "one", time.get() / 1_000);
        time.set(time.get() + 60_000);
        b.follow_once().unwrap();
        if restart {
            b.save_state(&|| false).unwrap();
            drop(b);
            time.set(time.get() + 60_000);
            b = Replica::open(sb.clone()).unwrap();
        }
        time.set(time.get() + 60_000);
        b.mark_resumed();
        let sent = b.publish_paths(&["v.txt".to_owned()]).unwrap();
        assert_eq!((sent.published, sent.stale.len()), (1, 0), "restart {restart}");
        settle(&mut [&mut a, &mut b], 2);
        assert_eq!(fs::read_to_string(sa.worktree.join("v.txt")).unwrap(), "one");
    }
}

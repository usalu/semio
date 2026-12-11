//! 🧪️ Plays the language-agnostic scenarios of the engine against the Rust replica; the TypeScript daemon plays the same file (`🟦️.ts` beside it).
//! @see ./🧫️fixtures/🌐️scenarios.json

use crate::{follow::Budget, Replica, Settings};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, rc::Rc, time::{SystemTime, UNIX_EPOCH}};

struct Who { settings: Settings, replica: Option<Replica>, dirty: Vec<String> }

fn temp(label: &str) -> PathBuf {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("engine-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    fs::create_dir_all(&path).unwrap();
    path
}

fn lost(worktree: &Path) -> Vec<String> {
    fn walk(root: &Path, directory: &Path, out: &mut Vec<String>) {
        for item in fs::read_dir(directory).into_iter().flatten().flatten() {
            let path = item.path();
            if path.is_dir() { walk(root, &path, out); } else { out.push(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")); }
        }
    }
    let base = worktree.join(".cache").join("f").join("lost");
    let mut out = Vec::new();
    for hlc in fs::read_dir(&base).into_iter().flatten().flatten() { walk(&hlc.path(), &hlc.path(), &mut out); }
    out.sort();
    out
}

fn run(scenario: &Value) {
    let store = temp("store");
    let mut people: BTreeMap<String, Who> = BTreeMap::new();
    let name = scenario["name"].as_str().unwrap();
    for step in scenario["steps"].as_array().unwrap() {
        let who = step["who"].as_str().unwrap_or("a").to_owned();
        if step["do"] == "race" {
            for name in [who.as_str(), step["peer"].as_str().unwrap()] {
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
                    Some(paths) => for _ in 0..step["rounds"].as_u64().unwrap_or(1) { replica.follow_within(&Budget { paths: paths as usize, slice: None, stop: &|| false }).unwrap(); },
                    None => for _ in 0..3 { replica.follow_once().unwrap(); },
                }
            }
            "die" => entry.replica = None,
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
    let path = format!(".git/objects/ab/{}", "c".repeat(38));
    put(&settings.worktree, "seed.txt", "seed", 1_700_000_000);
    let mut replica = Replica::open(settings.clone()).unwrap();
    replica.publish_all().unwrap();
    put(&settings.worktree, &path, "object body", 1_700_000_001);
    assert_eq!(replica.publish_paths(&[path.clone()]).unwrap().published, 1);
    let held = replica.manifest.get(&path).unwrap().clone();
    replica.files.insert(path.clone(), crate::Known { entry: semio_framework_replica_journal::event::Entry { hlc: held.hlc.clone(), operation: semio_framework_replica_journal::event::Operation::Delete }, mtime_ms: 0.0, seen_ms: None });
    put(&settings.worktree, &path, "object body", 1_700_000_300);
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
    let began = std::time::Instant::now();
    while !sb.worktree.join("second.txt").exists() && began.elapsed() < std::time::Duration::from_secs(120) {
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
        fs::remove_dir_all(sa.worktree.join("d")).unwrap();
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

/// 🧓️ The older-copy guard plays the shared fixture like the TypeScript replica: a disk file older than the inbound entry is replaced, a fresh one is kept as a local edit and published.
#[test]
fn an_older_copy_on_disk_is_replaced_by_the_newest_entry_and_a_fresh_edit_is_kept_like_the_typescript_replica() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧓️older-copy.json")).unwrap();
    let path = fixture["path"].as_str().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let store = temp("older-store");
        let (sa, sb) = (settings_of("a", &store), settings_of("b", &store));
        put(&sa.worktree, path, fixture["base"].as_str().unwrap(), 1_700_000_000);
        let mut a = Replica::open(sa.clone()).unwrap();
        a.publish_all().unwrap();
        let mut b = Replica::open(sb.clone()).unwrap();
        b.refresh().unwrap();
        b.follow_once().unwrap();
        assert_eq!(fs::read_to_string(sb.worktree.join(path)).unwrap(), fixture["base"].as_str().unwrap());
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        put(&sb.worktree, path, case["disk"].as_str().unwrap(), now - case["diskAgeSeconds"].as_u64().unwrap());
        put(&sa.worktree, path, fixture["newest"].as_str().unwrap(), now);
        a.publish_paths(&[path.to_owned()]).unwrap();
        b.refresh().unwrap();
        b.follow_once().unwrap();
        b.publish_paths(&[path.to_owned()]).unwrap();
        a.refresh().unwrap();
        a.follow_once().unwrap();
        assert_eq!(fs::read_to_string(sb.worktree.join(path)).unwrap(), case["expect"]["receiver"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(fs::read_to_string(sa.worktree.join(path)).unwrap(), case["expect"]["sender"].as_str().unwrap(), "{}", case["name"]);
    }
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
    put(&sb.worktree, "v.txt", "committed", 1_700_000_020);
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
fn a_file_written_long_before_its_base_is_not_published_and_the_fleet_content_is_restored() {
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
    put(&sb.worktree, "v.txt", "ancient copy", now_seconds - 3_600);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.stale.len(), held.echo.len()), (0, 1, 0));
    assert!(kinds(&b).contains(&"stale-base-write"));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!((read(&sa), read(&sb)), ("applied".to_owned(), "applied".to_owned()));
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

fn stale_event(store: &Path, origin: &str, hlc_ms: u64, text: &str, base: Option<&str>) -> String {
    use semio_framework_replica_journal::{append::append_events, blob::{store_blob, StoreOptions}, event::{Event, Kind, Operation}};
    let source = temp("blob").join("content");
    fs::write(&source, text).unwrap();
    let never = || false;
    let stored = store_blob(store, origin, &source, StoreOptions::plain(&never)).unwrap();
    let event = Event { hlc: format!("{hlc_ms:013}-000000-{origin}"), path: "v.txt".to_owned(), operation: Operation::Put { sha256: stored.sha256.clone(), bytes: stored.bytes, executable: false }, base: base.map(str::to_owned), kind: Some(Kind::File { executable: None }) };
    append_events(store, origin, &[event], &mut |_| {}, &never).unwrap();
    stored.sha256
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
    put(&sb.worktree, "v.txt", "leftover", seconds - 3_600);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.stale.len()), (0, 1));
    b.jump_ms = Some(time.get() - 1_000_000);
    put(&sb.worktree, "v.txt", "after the jump", seconds + 100);
    assert_eq!(b.publish_paths(&["v.txt".to_owned()]).unwrap().published, 1);
}

#[test]
fn a_bounded_follow_stops_at_its_budget_and_a_stuck_path_does_not_starve_the_rest() {
    let store = temp("store");
    let make = |label: &str| Settings { worktree: temp(label), store: store.clone(), origin: label.into(), group: "g1".into(), key: None, modeless: false, now: Rc::new(|| 1_700_000_000_000), kill: None };
    let (mut a, mut b) = (Replica::open(make("a")).unwrap(), Replica::open(make("b")).unwrap());
    for index in 0..6 { put(&a.settings.worktree, &format!("f{index}.txt"), &format!("{index}\n"), 1_700_000_000 + index); a.publish_paths(&[format!("f{index}.txt")]).unwrap(); }
    let stopped = std::cell::Cell::new(0);
    let first = b.follow_within(&Budget { paths: 4, slice: None, stop: &|| { stopped.set(stopped.get() + 1); stopped.get() >= 2 } }).unwrap();
    assert_eq!((first.applied, first.more), (2, true), "stop ends the turn after two paths");
    let second = b.follow_within(&Budget { paths: 2, slice: None, stop: &|| false }).unwrap();
    assert_eq!((second.applied, second.more), (2, true), "the budget ends the turn while paths remain");
    let semio_framework_replica_journal::event::Operation::Put { sha256, .. } = b.manifest["f4.txt"].operation.clone() else { panic!("put") };
    fs::remove_file(semio_framework_replica_journal::blob::blob_path(&store, &sha256).unwrap()).unwrap();
    let third = b.follow_within(&Budget { paths: 1, slice: None, stop: &|| false }).unwrap();
    assert_eq!(third.applied, 0, "the path with the missing blob is passed over");
    let fourth = b.follow_within(&Budget { paths: 1, slice: None, stop: &|| false }).unwrap();
    assert_eq!(fourth.applied, 1, "the path behind the stuck one is not starved");
    assert!(b.queue.contains("f4.txt") && !b.queue.contains("f5.txt"));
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
    let done = b.follow_within(&Budget { paths: 10, slice: None, stop: &|| false }).unwrap();
    assert_eq!((done.applied, done.more), (1, false));
    assert_eq!(fs::metadata(b.settings.worktree.join("same.txt")).unwrap().modified().unwrap(), before, "the file is not rewritten");
    assert!(b.queue.is_empty());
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
fn a_blind_re_put_of_a_replaced_content_on_a_head_the_origin_never_held_is_held_but_the_authors_own_revert_applies() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    let hex = |letter: &str| letter.repeat(64);
    let base = time.get();
    let put = |step: u64, origin: &str, letter: &str, from: Option<&str>| Event { hlc: format!("{}-000000-{origin}", base + step), path: "rr/m14.txt".to_owned(), operation: Operation::Put { sha256: hex(letter), bytes: 1, executable: false }, base: from.map(hex), kind: Some(Kind::File { executable: None }) };
    let head = |replica: &Replica| replica.manifest.get("rr/m14.txt").map(|entry| entry.operation.clone());
    let at = |letter: &str| Some(Operation::Put { sha256: hex(letter), bytes: 1, executable: false });
    a.fold("g1-m08", vec![put(1, "g1-m08", "1", None)]).unwrap();
    a.fold("g1-m03", vec![put(2, "g1-m03", "2", Some("1"))]).unwrap();
    a.fold("g1-m14", vec![put(3, "g1-m14", "1", Some("2"))]).unwrap();
    assert_eq!(head(&a), at("2"));
    a.fold("g1-m03", vec![put(4, "g1-m03", "1", Some("2"))]).unwrap();
    assert_eq!(head(&a), at("1"));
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

#[test]
fn a_stale_copy_of_a_content_the_head_replaced_between_two_looks_is_held_although_the_ring_never_saw_it() {
    use semio_framework_replica_journal::event::{Event, Kind, Operation};
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    let hex = |letter: &str| letter.repeat(64);
    let base = time.get();
    let put = |step: u64, letter: &str, from: Option<&str>| Event { hlc: format!("{}-000000-p", base + step), path: "rr/h.txt".to_owned(), operation: Operation::Put { sha256: hex(letter), bytes: 1, executable: false }, base: from.map(hex), kind: Some(Kind::File { executable: None }) };
    a.fold("p", vec![put(1, "1", None), put(2, "2", Some("1")), put(3, "3", Some("2"))]).unwrap();
    assert_eq!(a.manifest.get("rr/h.txt").map(|entry| entry.operation.clone()), Some(Operation::Put { sha256: hex("3"), bytes: 1, executable: false }));
    a.fold("p", vec![put(4, "2", None)]).unwrap();
    assert_eq!(a.manifest.get("rr/h.txt").map(|entry| entry.operation.clone()), Some(Operation::Put { sha256: hex("3"), bytes: 1, executable: false }));
}

#[test]
fn a_held_stale_put_makes_the_holder_republish_the_head_on_top_of_it_once() {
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
    let stale = Event { hlc: format!("{}-000000-g1-m14", time.get() + 500), path: "rr/c.txt".to_owned(), operation: Operation::Put { sha256: old.clone(), bytes: 4, executable: false }, base: Some(head.clone()), kind: Some(Kind::File { executable: None }) };
    b.fold("g1-m14", vec![stale]).unwrap();
    assert_eq!(sha_of(&b), head);
    tick();
    assert_eq!(b.publish_paths(&[]).unwrap().published, 1);
    assert_eq!(sha_of(&b), head);
    assert!(b.manifest.get("rr/c.txt").unwrap().hlc > format!("{}-000000-g1-m14", time.get() - 500));
    tick();
    assert_eq!(b.publish_paths(&[]).unwrap().published, 0);
    settle(&mut [&mut a, &mut b], 3);
    assert_eq!(sha_of(&a), head);
}

#[test]
fn a_blind_re_put_of_the_previous_content_on_a_head_the_receiver_authored_is_held_but_the_marked_republish_applies() {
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
    let put = |step: u64, kind: Kind| Event { hlc: format!("{}-000000-g1-m14", at + step), path: "rr/d.txt".to_owned(), operation: Operation::Put { sha256: old.clone(), bytes: 4, executable: false }, base: Some(head.clone()), kind: Some(kind) };
    a.fold("g1-m14", vec![put(0, Kind::File { executable: None })]).unwrap();
    assert_eq!(sha_of(&a), head);
    a.fold("g1-m14", vec![put(1, Kind::Reassert)]).unwrap();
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
fn a_revert_intent_publishes_the_older_disk_content_once_where_the_stale_copy_guard_holds_it() {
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
    put(&sb.worktree, "v.txt", "ancient copy", now_seconds - 3_600);
    let held = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((held.published, held.stale.len()), (0, 1));
    time.set(time.get() + 1_000_000);
    let until = time.get() + 3_600_000;
    write_intent(&store, &Intent { id: "revert-vvvvvv".to_owned(), origin: "b".to_owned(), prefix: "v.txt".to_owned(), maximum: 1, wall_ms: time.get(), until_ms: until, reason: "restore the owner content".to_owned(), agent: None, revert: true }).unwrap();
    time.set(time.get() + 60_000);
    put(&sb.worktree, "v.txt", "ancient copy", now_seconds - 3_600);
    let sent = b.publish_paths(&["v.txt".to_owned()]).unwrap();
    assert_eq!((sent.published, sent.stale.len()), (1, 0));
    settle(&mut [&mut a, &mut b], 2);
    assert_eq!(fs::read_to_string(sa.worktree.join("v.txt")).unwrap(), "ancient copy");
}

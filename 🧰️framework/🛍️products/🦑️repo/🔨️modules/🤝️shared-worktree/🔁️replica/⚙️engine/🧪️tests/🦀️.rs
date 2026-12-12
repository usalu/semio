//! 🧪️ Plays the language-agnostic scenarios of the engine against the Rust replica; the TypeScript daemon plays the same file (`🟦️.ts` beside it).
//! @see ./🧫️fixtures/🌐️scenarios.json

use crate::{Replica, Settings};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, rc::Rc, time::{SystemTime, UNIX_EPOCH}};

struct Who { settings: Settings, replica: Option<Replica>, dirty: Vec<String> }

fn temp(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("engine-{label}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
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
                for (key, value) in step["expect"].as_object().unwrap() {
                    let got = match key.as_str() { "published" => report.published, "deleted" => report.deleted, "touched" => report.touched, other => panic!("{other}") };
                    assert_eq!(Some(got), value.as_u64(), "{name}: {key}");
                }
            }
            "follow" => { for _ in 0..3 { entry.replica.as_mut().unwrap().follow_once().unwrap(); } }
            "die" => entry.replica = None,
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
    for text in [include_str!("🧫️fixtures/🌐️scenarios.json"), include_str!("🧫️fixtures/🌪️traces.json")] {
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
    while !sb.worktree.join("second.txt").exists() && began.elapsed() < std::time::Duration::from_secs(20) {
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

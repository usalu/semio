//! 🧪 Proves the stale unit hash rule: the JSON vectors (hand-authored, agreed by the Python oracle of `🐍️.py`), the trees a reclaim leaves behind, the `gc` argument claim and the reclaim ladder.
//! @see ../🧬️schema/🔣️.json

use super::*;
use semio_framework_repo_cargo_lanes as lanes;
use semio_framework_repo_cargo_unit_hashes_policy::SCHEMA;
use serde_json::{json, Value};
use std::cell::Cell;
use std::io::Write;
use std::sync::{Mutex, MutexGuard};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

/// 🔐️ Serialises the tests that hold compiler-style file locks or spawn the Python oracle: a child forked while another test holds a lock keeps a duplicate of the lock's descriptor until it executes, so a release in the parent looked held to the next probe (the cause of one flaky reclaim run).
static SERIAL: Mutex<()> = Mutex::new(());
fn serial() -> MutexGuard<'static, ()> { SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) }

const HOUR: u64 = 3_600_000;

fn here() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn fixture(name: &str) -> Value { serde_json::from_slice(&std::fs::read(here().join("🧪️tests/🧫️fixtures").join(name)).expect("fixture")).expect("json") }
fn vectors() -> Vec<Value> { fixture("🔣️.json")["vectors"].as_array().expect("vectors").clone() }
fn plan_json(plan: &Plan) -> Value { json!({"keep": plan.keep.iter().map(|(path, why)| json!({"path": path, "why": why})).collect::<Vec<_>>(), "remove": plan.remove.iter().map(|(path, reason)| json!({"path": path, "reason": reason})).collect::<Vec<_>>()}) }
fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 }

#[test]
fn the_planner_answers_every_vector() {
    let _serial = serial();
    for row in vectors() {
        let input: Input = serde_json::from_value(row["input"].clone()).expect(row["name"].as_str().unwrap());
        assert_eq!(plan_json(&plan(&input)), row["expect"], "{}", row["name"]);
    }
}

#[test]
fn the_python_oracle_agrees_with_the_planner() {
    let _serial = serial();
    let inputs: Vec<Value> = vectors().iter().map(|row| row["input"].clone()).collect();
    let mut child = Command::new("python3").arg("-I").arg(here().join("🧪️tests/🐍️.py")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(Value::Array(inputs.clone()).to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let oracle: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    for ((row, oracle), input) in vectors().iter().zip(oracle).zip(inputs) {
        let input: Input = serde_json::from_value(input).unwrap();
        assert_eq!(plan_json(&plan(&input)), oracle, "{}", row["name"]);
    }
}

#[test]
fn the_schema_vectors_validate_their_own_shape() {
    let _serial = serial();
    for row in vectors() {
        assert!(row["expect"]["keep"].is_array() && row["expect"]["remove"].is_array() && row["input"]["units"].is_array(), "{}", row["name"]);
        assert!(SCHEMA["definitions"]["Why"]["enum"].as_array().unwrap().iter().all(|why| why.is_string()));
    }
}

#[test]
fn gc_arguments_are_claimed_as_the_schema_vectors_say() {
    let _serial = serial();
    for row in fixture("cli.json")["parse"].as_array().unwrap() {
        let args: Vec<String> = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
        let got = match parse(&args) { None => Value::Null, Some(Err(())) => json!("mixed"), Some(Ok(request)) => json!({"dryRun": request.dry_run, "only": request.only, "reclaimBytes": request.reclaim_bytes, "bytes": request.bytes, "store": request.store, "flow": request.flow.map(|flow| json!({"image": flow.image, "mount": flow.mount})), "sample": request.sample}) };
        assert_eq!(got, row["expect"], "{}", row["name"]);
    }
}

#[test]
fn the_ladder_runs_its_stages_in_order_until_the_gate_is_met() {
    let _serial = serial();
    for row in fixture("cli.json")["ladder"].as_array().unwrap() {
        let free = Cell::new(row["free"].as_u64().unwrap());
        let ran = std::cell::RefCell::new(Vec::new());
        let gains: Vec<(&'static str, u64)> = row["stages"].as_array().unwrap().iter().map(|stage| (match stage["id"].as_str().unwrap() { "unit-hashes" => "unit-hashes", "idle-lanes" => "idle-lanes", _ => "budget" }, stage["gain"].as_u64().unwrap())).collect();
        let mut runs: Vec<Box<dyn FnMut()>> = gains.iter().map(|(id, gain)| { let (free, ran, id, gain) = (&free, &ran, *id, *gain); Box::new(move || { ran.borrow_mut().push(id); free.set(free.get() + gain); }) as Box<dyn FnMut()> }).collect();
        let mut stages: Vec<(&'static str, &mut dyn FnMut())> = gains.iter().zip(runs.iter_mut()).map(|((id, _), run)| (*id, run.as_mut() as &mut dyn FnMut())).collect();
        let mut lines = Vec::new();
        let reads = Cell::new(0);
        let met = ladder(row["gate"].as_u64().unwrap(), &mut || { reads.set(reads.get() + 1); free.get() }, &mut stages, &mut |line| lines.push(line));
        assert_eq!(met, row["met"].as_bool().unwrap(), "{}", row["name"]);
        assert_eq!(json!(*ran.borrow()), row["ran"], "{}", row["name"]);
        let refused = row["refused"].as_bool().unwrap_or(false);
        if refused { assert_eq!(reads.get(), 0, "{}", row["name"]); }
        assert_eq!(lines.len(), ran.borrow().len() + usize::from(refused), "{}", row["name"]);
        assert!(lines.iter().all(|line| line.contains(" / ") && line.contains("[repo cargo]")), "{}", row["name"]);
    }
}

static SCRATCHES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-unit-hashes-{name}-{}-{}-{}", std::process::id(), now(), SCRATCHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&path).unwrap();
    path.canonicalize().unwrap()
}

fn age(path: &Path, ago_ms: u64) {
    let time = SystemTime::now() - Duration::from_millis(ago_ms);
    let file = std::fs::OpenOptions::new().read(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

fn make_unit(profile: &Path, krate: &str, hash: &str, ago_ms: u64, fingerprint: u64, deps: &[u64]) -> PathBuf {
    let unit = profile.join("build").join(krate).join(hash);
    std::fs::create_dir_all(unit.join("fingerprint")).unwrap();
    std::fs::create_dir_all(unit.join("out")).unwrap();
    std::fs::write(unit.join("out").join("artifact.rlib"), vec![7u8; 64 * 1024]).unwrap();
    std::fs::write(unit.join(".lock"), "").unwrap();
    let marker = unit.join("fingerprint");
    std::fs::write(marker.join(format!("dep-lib-{krate}")), "d").unwrap();
    std::fs::write(marker.join(format!("lib-{krate}")), format!("{fingerprint:016x}")).unwrap();
    let rows: Vec<Value> = deps.iter().map(|dep| json!([1, "x", false, dep])).collect();
    std::fs::write(marker.join(format!("lib-{krate}.json")), json!({"deps": rows}).to_string()).unwrap();
    std::fs::write(marker.join("invoked.timestamp"), "t").unwrap();
    for entry in std::fs::read_dir(&marker).unwrap().flatten() { age(&entry.path(), ago_ms); }
    unit
}

fn make_session(profile: &Path, name: &str, ago_ms: u64) -> (PathBuf, PathBuf) {
    let session = profile.join("incremental").join(name);
    std::fs::create_dir_all(session.join("s-1-dir")).unwrap();
    std::fs::write(session.join("s-1-dir").join("work.o"), vec![3u8; 8192]).unwrap();
    std::fs::write(session.join("s-1.lock"), "").unwrap();
    for entry in std::fs::read_dir(&session).unwrap().flatten() { age(&entry.path(), ago_ms); }
    age(&session, ago_ms);
    (session.clone(), session.join("s-1.lock"))
}

fn sibling_files(profile: &Path, krate: &str, hash: &str) -> (PathBuf, PathBuf) {
    std::fs::create_dir_all(profile.join("deps")).unwrap();
    std::fs::create_dir_all(profile.join(".fingerprint").join(format!("{krate}-{hash}"))).unwrap();
    let deps = profile.join("deps").join(format!("lib{krate}-{hash}.rlib"));
    std::fs::write(&deps, vec![1u8; 4096]).unwrap();
    (deps, profile.join(".fingerprint").join(format!("{krate}-{hash}")))
}

fn options<'a>(dry_run: bool, cancelled: &'a dyn Fn() -> bool, progress: &'a dyn Fn(usize, usize, &str)) -> Options<'a> { Options { dry_run, now_ms: now(), cancelled, progress } }

const OLD: &str = "1111111111111111";
const NEW: &str = "2222222222222222";
const LEASED: &str = "3333333333333333";

#[test]
fn a_reclaim_removes_the_superseded_hash_with_its_siblings_and_keeps_the_rest() {
    let _serial = serial();
    let store = scratch("tree");
    let u_root = store.join("u");
    let profile = u_root.join("l").join("p1abc").join("debug");
    let old = make_unit(&profile, "aa", OLD, 10 * HOUR, 1, &[]);
    let new = make_unit(&profile, "aa", NEW, 5 * HOUR, 2, &[]);
    let fresh = make_unit(&profile, "bb", OLD, 5 * HOUR, 3, &[]);
    let (deps_old, fingerprint_old) = sibling_files(&profile, "aa", OLD);
    let (deps_new, fingerprint_new) = sibling_files(&profile, "aa", NEW);
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let planned = reclaim(&u_root, &options(true, &never, &nothing));
    assert_eq!((planned.removed, planned.kept), (1, 2));
    assert!(planned.freed_bytes >= 64 * 1024 + 4096 && old.exists() && deps_old.exists());
    let done = reclaim(&u_root, &options(false, &never, &nothing));
    assert_eq!((done.removed, done.freed_bytes), (1, planned.freed_bytes));
    assert!(!old.exists() && !deps_old.exists() && !fingerprint_old.exists());
    assert!(new.exists() && fresh.exists() && deps_new.exists() && fingerprint_new.exists());
    assert_eq!(done.lanes.get("p1abc").map(|row| row.0), Some(1));
    let again = reclaim(&u_root, &options(false, &never, &nothing));
    assert_eq!((again.removed, again.freed_bytes), (0, 0));
    assert!(render(&done, "en").contains("removed 1 stale unit hash") && render(&done, "de").contains("1 veraltete Unit-Hash"));
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn the_latest_build_of_the_lane_keeps_what_it_wrote_and_a_dependency_stays() {
    let _serial = serial();
    let store = scratch("plan");
    let u_root = store.join("u");
    let lane = u_root.join("l").join("p2abc");
    let profile = lane.join("debug");
    let wrote = make_unit(&profile, "aa", OLD, 5 * HOUR, 1, &[]);
    let newest = make_unit(&profile, "aa", NEW, 3 * HOUR, 2, &[10]);
    let needed = make_unit(&profile, "dd", OLD, 20 * HOUR, 10, &[]);
    let other = make_unit(&profile, "dd", NEW, 4 * HOUR, 11, &[]);
    let gone = make_unit(&profile, "dd", LEASED, 30 * HOUR, 12, &[]);
    std::fs::write(lane.join("lane.builds"), json!({"version": 1, "startedMs": [now() - 6 * HOUR]}).to_string()).unwrap();
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let done = reclaim(&u_root, &options(false, &never, &nothing));
    assert_eq!(done.removed, 1);
    assert!(wrote.exists() && newest.exists() && needed.exists() && other.exists() && !gone.exists());
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn a_lane_in_use_a_locked_unit_and_a_compiler_profile_stay() {
    let _serial = serial();
    let store = scratch("held");
    let u_root = store.join("u");
    let busy = u_root.join("l").join("pbusy1").join("debug");
    let busy_old = make_unit(&busy, "aa", OLD, 10 * HOUR, 1, &[]);
    make_unit(&busy, "aa", NEW, 5 * HOUR, 2, &[]);
    let entered = lanes::enter_lane(&u_root, "pbusy1", None, None, None, None).unwrap();
    let quiet = u_root.join("l").join("pquiet").join("debug");
    let locked = make_unit(&quiet, "aa", OLD, 10 * HOUR, 1, &[]);
    make_unit(&quiet, "aa", NEW, 5 * HOUR, 2, &[]);
    let lock = File::options().read(true).write(true).open(locked.join(".lock")).unwrap();
    lock.lock().unwrap();
    let compiled = u_root.join("l").join("pcomp").join("debug");
    let compiled_old = make_unit(&compiled, "aa", OLD, 10 * HOUR, 1, &[]);
    make_unit(&compiled, "aa", NEW, 5 * HOUR, 2, &[]);
    std::fs::write(compiled.join(".cargo-build-lock"), "").unwrap();
    let build_lock = File::options().read(true).write(true).open(compiled.join(".cargo-build-lock")).unwrap();
    build_lock.lock_shared().unwrap();
    let (idle, _) = make_session(&busy, "aa-1", 2 * HOUR);
    let (fresh, _) = make_session(&busy, "bb-1", 10 * 60_000);
    let (compiling, compiling_lock) = make_session(&busy, "cc-1", 2 * HOUR);
    let session_lock = File::options().read(true).write(true).open(compiling_lock).unwrap();
    session_lock.lock().unwrap();
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let done = reclaim(&u_root, &options(false, &never, &nothing));
    assert_eq!((done.removed, done.sessions), (0, 1));
    assert!(!idle.exists() && fresh.exists() && compiling.exists());
    drop(session_lock);
    assert!(busy_old.exists() && locked.exists() && compiled_old.exists());
    assert_eq!(done.held, 1);
    assert!(done.held_names.iter().any(|name| name == "lane pbusy1") && done.held_names.iter().any(|name| name.starts_with("profile ")));
    drop(lock);
    drop(build_lock);
    entered.release();
    let after = reclaim(&u_root, &options(false, &never, &nothing));
    assert_eq!(after.removed, 3);
    assert!(!busy_old.exists() && !locked.exists() && !compiled_old.exists());
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn the_default_lane_orphans_and_cancellation_follow_the_rule() {
    let _serial = serial();
    let store = scratch("default");
    let u_root = store.join("u");
    let profile = u_root.join("l").join("d").join("b").join("debug");
    let old = make_unit(&profile, "aa", OLD, 10 * HOUR, 1, &[]);
    make_unit(&profile, "aa", NEW, 5 * HOUR, 2, &[]);
    let orphan = profile.join("build").join("aa").join("4444444444444444");
    std::fs::create_dir_all(orphan.join("out")).unwrap();
    std::fs::write(orphan.join("out").join("half"), "x").unwrap();
    age(&orphan.join("out"), 10 * HOUR);
    age(&orphan, 10 * HOUR);
    let (always, never, nothing) = (|| true, || false, |_: usize, _: usize, _: &str| {});
    let stopped = reclaim(&u_root, &options(false, &always, &nothing));
    assert!(stopped.cancelled && stopped.removed == 0 && old.exists());
    let seen = Cell::new(0);
    let counting = |_: usize, total: usize, _: &str| seen.set(total);
    let done = reclaim(&u_root, &options(false, &never, &counting));
    assert_eq!((done.removed, seen.get()), (2, 2));
    assert!(!old.exists() && !orphan.exists());
    assert!(render(&done, "both").contains(" / "));
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn every_lane_layout_is_discovered_for_hashes_and_incremental_sessions() {
    let _serial = serial();
    let store = scratch("layouts");
    let u_root = store.join("u");
    let lane = u_root.join("l").join("p2def");
    let profiles = fixture("layouts.json")["profiles"].as_array().unwrap().iter().map(|row| row.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let mut stale = Vec::new();
    let mut idle = Vec::new();
    for name in &profiles {
        let profile = lane.join(name);
        stale.push(make_unit(&profile, "aa", OLD, 10 * HOUR, 1, &[]));
        make_unit(&profile, "aa", NEW, 5 * HOUR, 2, &[]);
        idle.push(make_session(&profile, "aa-1", 2 * HOUR).0);
    }
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let done = reclaim(&u_root, &options(false, &never, &nothing));
    assert_eq!((done.removed, done.sessions), (profiles.len(), profiles.len()), "{profiles:?}");
    assert!(stale.iter().chain(idle.iter()).all(|path| !path.exists()));
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn the_budget_planner_answers_every_vector_and_the_python_oracle_agrees() {
    let _serial = serial();
    let rows = fixture("budget.json")["vectors"].as_array().unwrap().clone();
    let inputs: Vec<Value> = rows.iter().map(|row| row["input"].clone()).collect();
    let mut child = Command::new("python3").arg("-I").arg(here().join("🧪️tests/🐍️budget.py")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(Value::Array(inputs).to_string().as_bytes()).unwrap();
    let oracle: Vec<Value> = serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap();
    for (row, oracle) in rows.iter().zip(oracle) {
        let input: BudgetInput = serde_json::from_value(row["input"].clone()).unwrap();
        assert_eq!(json!(plan_budget(&input)), row["expect"], "{}", row["name"]);
        assert_eq!(oracle, row["expect"], "oracle {}", row["name"]);
    }
}

#[test]
fn a_budget_reclaim_frees_the_oldest_idle_units_and_spares_locked_young_and_busy_ones() {
    let _serial = serial();
    let store = scratch("budget");
    let u_root = store.join("u");
    let profile = u_root.join("l").join("pidle1").join("debug");
    let oldest = make_unit(&profile, "aa", OLD, 60 * HOUR, 1, &[]);
    let older = make_unit(&profile, "bb", OLD, 50 * HOUR, 2, &[]);
    let young = make_unit(&profile, "cc", OLD, 2 * HOUR, 3, &[]);
    let locked = make_unit(&profile, "dd", OLD, 70 * HOUR, 4, &[]);
    let lock = File::options().read(true).write(true).open(locked.join(".lock")).unwrap();
    lock.lock().unwrap();
    let busy = u_root.join("l").join("pbusy2").join("debug");
    let spared = make_unit(&busy, "aa", OLD, 80 * HOUR, 5, &[]);
    let entered = lanes::enter_lane(&u_root, "pbusy2", None, None, None, None).unwrap();
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    assert_eq!(reclaim_budget(&u_root, 0, &options(false, &never, &nothing)).removed, 0);
    let planned = reclaim_budget(&u_root, 1, &options(true, &never, &nothing));
    assert_eq!(planned.removed, 1);
    assert!(oldest.exists() && older.exists());
    let done = reclaim_budget(&u_root, 1, &options(false, &never, &nothing));
    assert_eq!((done.removed, done.freed_bytes > 0), (1, true), "{done:?}");
    assert!(!oldest.exists() && older.exists() && young.exists() && locked.exists() && spared.exists());
    let more = reclaim_budget(&u_root, u64::MAX, &options(false, &never, &nothing));
    assert_eq!(more.removed, 1);
    assert!(!older.exists() && young.exists() && locked.exists() && spared.exists());
    assert!(render_budget(&done, "en").contains("budget collection removed 1") && render_budget(&done, "de").contains("Budget-Sammlung hat 1"));
    drop(lock);
    drop(entered);
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn superseded_sessions_and_idle_lanes_answer_every_vector_and_the_python_oracle_agrees() {
    let _serial = serial();
    let data = fixture("idle.json");
    let (sessions, idle) = (data["sessions"].as_array().unwrap().clone(), data["lanes"].as_array().unwrap().clone());
    let inputs = json!({"sessions": sessions.iter().map(|row| row["input"].clone()).collect::<Vec<_>>(), "lanes": idle.iter().map(|row| row["input"].clone()).collect::<Vec<_>>()});
    let mut child = Command::new("python3").arg("-I").arg(here().join("🧪️tests/🐍️idle.py")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(inputs.to_string().as_bytes()).unwrap();
    let oracle: Value = serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap();
    for (index, row) in sessions.iter().enumerate() {
        let input: SessionInput = serde_json::from_value(row["input"].clone()).unwrap();
        assert_eq!(json!(plan_sessions(&input)), row["expect"], "{}", row["name"]);
        assert_eq!(oracle["sessions"][index], row["expect"], "oracle {}", row["name"]);
    }
    for (index, row) in idle.iter().enumerate() {
        let pool: Vec<lanes::PoolLane> = serde_json::from_value(row["input"]["lanes"].clone()).unwrap();
        assert_eq!(json!(plan_idle_lanes(&pool, row["input"]["nowMs"].as_u64().unwrap(), row["input"]["idleMs"].as_u64().unwrap())), row["expect"], "{}", row["name"]);
        assert_eq!(oracle["lanes"][index], row["expect"], "oracle {}", row["name"]);
    }
}

#[test]
fn superseded_sessions_go_with_their_locks_in_a_busy_lane_and_idle_lanes_go_whole() {
    let _serial = serial();
    let store = scratch("superseded");
    let u_root = store.join("u");
    let busy = u_root.join("l").join("pactive").join("debug");
    let entered = lanes::enter_lane(&u_root, "pactive", None, None, None, None).unwrap();
    std::fs::create_dir_all(busy.join("build")).unwrap();
    let crate_dir = busy.join("incremental").join("aa-hash1");
    let mk = |name: &str, ago_ms: u64| {
        let dir = crate_dir.join(format!("s-{name}-id-deadbeef"));
        std::fs::create_dir_all(dir.join("work")).unwrap();
        std::fs::write(dir.join("work").join("o"), vec![1u8; 8192]).unwrap();
        let lock = crate_dir.join(format!("s-{name}-id.lock"));
        std::fs::write(&lock, "").unwrap();
        age(&dir.join("work").join("o"), ago_ms);
        age(&dir.join("work"), ago_ms);
        age(&lock, ago_ms);
        age(&dir, ago_ms);
        (dir, lock)
    };
    let (old, old_lock) = mk("a", 3 * HOUR);
    let (middle, middle_lock) = mk("b", 20 * 60_000);
    let (fresh, fresh_lock) = mk("c", 2 * 60_000);
    let (compiling, compiling_lock) = mk("d", 4 * HOUR);
    let held = File::options().read(true).write(true).open(&compiling_lock).unwrap();
    held.lock().unwrap();
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let planned = reclaim(&u_root, &options(true, &never, &nothing));
    assert_eq!(planned.sessions, 2);
    assert!(old.exists() && old_lock.exists());
    let done = reclaim(&u_root, &options(false, &never, &nothing));
    assert_eq!(done.sessions, 2);
    assert!(!old.exists() && !old_lock.exists() && !middle.exists() && !middle_lock.exists());
    assert!(fresh.exists() && fresh_lock.exists() && compiling.exists() && compiling_lock.exists());
    drop(held);
    drop(entered);

    let gone = u_root.join("l").join("pidle30").join("debug");
    make_unit(&gone, "aa", OLD, 10 * HOUR, 1, &[]);
    age(&gone.join("build"), 2 * HOUR);
    age(&gone, 2 * HOUR);
    let lane_json = u_root.join("l").join("pidle30").join("lane.json");
    std::fs::write(&lane_json, format!("{{\"version\":1,\"id\":\"pidle30\",\"createdMs\":1,\"usedMs\":{}}}", now() - 2 * HOUR)).unwrap();
    age(&lane_json, 2 * HOUR);
    let fresh_lane = u_root.join("l").join("pfresh1").join("debug");
    make_unit(&fresh_lane, "aa", OLD, 10 * HOUR, 1, &[]);
    std::fs::write(u_root.join("l").join("pfresh1").join("lane.json"), format!("{{\"version\":1,\"id\":\"pfresh1\",\"createdMs\":1,\"usedMs\":{}}}", now())).unwrap();
    let held_lane = u_root.join("l").join("pcompil").join("debug");
    make_unit(&held_lane, "aa", OLD, 10 * HOUR, 1, &[]);
    std::fs::write(u_root.join("l").join("pcompil").join("lane.json"), format!("{{\"version\":1,\"id\":\"pcompil\",\"createdMs\":1,\"usedMs\":{}}}", now() - 2 * HOUR)).unwrap();
    age(&u_root.join("l").join("pcompil").join("lane.json"), 2 * HOUR);
    age(&held_lane.join("build"), 2 * HOUR);
    age(&held_lane, 2 * HOUR);
    std::fs::write(held_lane.join(".cargo-build-lock"), "").unwrap();
    let guard = File::options().read(true).write(true).open(held_lane.join(".cargo-build-lock")).unwrap();
    guard.lock_shared().unwrap();
    let mut free = || 0u64;
    let planned = reclaim_idle_lanes(&u_root, u64::MAX, &mut free, &options(true, &never, &nothing));
    assert_eq!(planned.lanes.keys().cloned().collect::<Vec<_>>(), vec!["pidle30".to_owned()]);
    assert!(gone.exists());
    let done = reclaim_idle_lanes(&u_root, u64::MAX, &mut free, &options(false, &never, &nothing));
    assert_eq!((done.lanes.len(), done.held), (1, 1));
    assert!(!u_root.join("l").join("pidle30").exists() && fresh_lane.exists() && held_lane.exists());
    assert!(render_lanes(&done, "en").contains("lane(s) idle for over 30 min") && render_lanes(&done, "de").contains("nach über 30 Min"));
    drop(guard);
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn a_lane_held_by_a_lease_a_marker_or_fresh_work_is_never_removed_whatever_its_mtime() {
    let store = scratch("lease");
    let u_root = store.join("u");
    let ancient = |id: &str| {
        let profile = u_root.join("l").join(id).join("debug");
        make_unit(&profile, "aa", OLD, 10 * HOUR, 1, &[]);
        let lane_json = u_root.join("l").join(id).join("lane.json");
        std::fs::write(&lane_json, format!("{{\"version\":1,\"id\":\"{id}\",\"createdMs\":1,\"usedMs\":1}}")).unwrap();
        for path in [lane_json, profile.join("build").join("aa"), profile.join("build"), profile.clone(), profile.join("build").join("aa").join(OLD).join(".lock")] { if path.exists() { age(&path, 48 * HOUR); } }
        profile
    };
    let leased = ancient("pleased");
    let marked = ancient("pmarked");
    let working = ancient("pworking");
    let free = ancient("pfree001");
    let entered = lanes::enter_lane(&u_root, "pmarked", None, None, None, None).unwrap();
    age(&u_root.join("l").join("pmarked").join("lane.json"), 48 * HOUR);
    let claim = lanes::try_claim(&u_root.join("k"), "lane-pleased", None).expect("the lane lease is free");
    std::fs::write(working.join("build").join("aa").join("fresh.o"), "x").unwrap();
    std::fs::write(working.join("build").join("new.rmeta"), "x").unwrap();
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let mut empty = || 0u64;
    let done = reclaim_idle_lanes(&u_root, u64::MAX, &mut empty, &options(false, &never, &nothing));
    assert!(leased.exists() && marked.exists() && working.exists(), "{done:?}");
    assert!(!free.exists() && done.lanes.keys().cloned().collect::<Vec<_>>() == vec!["pfree001".to_owned()], "{done:?}");
    claim.release();
    drop(entered);
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn the_temporaries_planner_answers_every_vector_and_the_python_oracle_agrees() {
    let _serial = serial();
    let rows = fixture("temporaries.json")["vectors"].as_array().unwrap().clone();
    let inputs: Vec<Value> = rows.iter().map(|row| row["input"].clone()).collect();
    let schema = here().join("🧬️schema/🔣️.json");
    let mut child = Command::new("python3").arg("-I").arg(here().join("🧪️tests/🐍️temporaries.py")).arg(schema).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(Value::Array(inputs).to_string().as_bytes()).unwrap();
    let oracle: Vec<Value> = serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap();
    assert_eq!(oracle.len(), rows.len());
    for (row, oracle) in rows.iter().zip(oracle) {
        let input: TemporaryInput = serde_json::from_value(row["input"].clone()).unwrap();
        assert_eq!(json!(plan_temporaries(&input)), row["remove"], "{}", row["name"]);
        assert_eq!(oracle, row["remove"], "oracle {}", row["name"]);
    }
}

#[test]
fn compiler_temporaries_go_by_age_holder_and_compiler_and_never_under_a_running_one() {
    let _serial = serial();
    let store = scratch("temporaries");
    let u_root = store.join("u");
    let put = |lane: &str, name: &str, ago_ms: u64| {
        let paths = lanes::lane_paths(&u_root, lane).unwrap();
        std::fs::create_dir_all(paths.temporaries.join("deep")).unwrap();
        let path = paths.temporaries.join("deep").join(name);
        std::fs::write(&path, vec![7u8; 4096]).unwrap();
        age(&path, ago_ms);
        path
    };
    let (stale, middle, fresh) = (put("pidle001", "stale.o", 3 * HOUR), put("pidle001", "middle.o", HOUR), put("pidle001", "fresh.o", 60_000));
    let entered = lanes::enter_lane(&u_root, "plive001", None, None, None, None).unwrap();
    let (live_old, live_new) = (put("plive001", "old.o", 20 * 60_000), put("plive001", "new.o", 60_000));
    let compiled = u_root.join("l").join("pcomp001").join("debug");
    std::fs::create_dir_all(compiled.join("build")).unwrap();
    std::fs::write(compiled.join(".cargo-build-lock"), "").unwrap();
    let build_lock = File::options().read(true).write(true).open(compiled.join(".cargo-build-lock")).unwrap();
    build_lock.lock_shared().unwrap();
    let busy = put("pcomp001", "busy.o", 60 * 60_000);
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let planned = reclaim_temporaries(&u_root, true, &|| false, &options(true, &never, &nothing));
    assert_eq!((planned.files, planned.live_lanes), (3, 2));
    assert!(stale.exists() && middle.exists() && live_old.exists());
    let relaxed = reclaim_temporaries(&u_root, false, &|| false, &options(false, &never, &nothing));
    assert_eq!(relaxed.files, 1);
    assert!(!stale.exists() && middle.exists() && live_old.exists() && busy.exists());
    let done = reclaim_temporaries(&u_root, true, &|| false, &options(false, &never, &nothing));
    assert_eq!((done.files, done.lanes.len()), (2, 2));
    assert!(!middle.exists() && !live_old.exists() && fresh.exists() && live_new.exists() && busy.exists());
    assert!(done.freed_bytes >= 8192);
    assert!(render_temporaries(&done, "both").contains(" / ") && render_temporaries(&done, "de").contains("Compiler-Temporärdatei"));
    drop(build_lock);
    entered.release();
    let after = reclaim_temporaries(&u_root, true, &|| false, &options(false, &never, &nothing));
    assert_eq!(after.files, 1);
    assert!(!busy.exists() && fresh.exists());
    let stop = || true;
    let cancelled = reclaim_temporaries(&u_root, true, &|| false, &options(false, &stop, &nothing));
    assert!(cancelled.cancelled || cancelled.files == 0);
    std::fs::remove_dir_all(&store).unwrap();
}

#[test]
fn one_collection_runs_temporaries_then_hashes_and_the_budget_only_for_a_needed_volume() {
    let _serial = serial();
    let store = scratch("collection");
    let u_root = store.join("u");
    let profile = u_root.join("l").join("pcoll001").join("debug");
    let old = make_unit(&profile, "aa", OLD, 10 * HOUR, 1, &[]);
    make_unit(&profile, "aa", NEW, 5 * HOUR, 2, &[]);
    let paths = lanes::lane_paths(&u_root, "pcoll001").unwrap();
    std::fs::create_dir_all(&paths.temporaries).unwrap();
    let garbage = paths.temporaries.join("old.o");
    std::fs::write(&garbage, b"x").unwrap();
    age(&garbage, 3 * HOUR);
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let planned = collect(&u_root, 1 << 40, 0, &options(true, &never, &nothing));
    assert!(planned.budget.is_some() && garbage.exists() && old.exists());
    assert_eq!((planned.temporaries.files, planned.hashes.removed), (1, 1));
    let done = collect(&u_root, 0, 0, &options(false, &never, &nothing));
    assert!(done.budget.is_none() && !garbage.exists() && !old.exists());
    assert!(render_collection(&done, "both").lines().count() >= 2);
    std::fs::remove_dir_all(&store).unwrap();
}

fn oracle(script: &str, inputs: Vec<Value>) -> Vec<Value> {
    let schema = here().join("🧬️schema/🔣️.json");
    let mut child = Command::new("python3").arg("-I").arg(here().join("🧪️tests").join(script)).arg(schema).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(Value::Array(inputs).to_string().as_bytes()).unwrap();
    serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap()
}

fn removals(plan: Vec<(String, u64)>) -> Value { json!(plan.into_iter().map(|(path, bytes)| json!({"path": path, "bytes": bytes})).collect::<Vec<_>>()) }

#[test]
fn the_run_and_target_planners_answer_every_vector_and_the_python_oracles_agree() {
    let _serial = serial();
    for (file, script) in [("runs.json", "🐍️runs.py"), ("targets.json", "🐍️targets.py")] {
        let rows = fixture(file)["vectors"].as_array().unwrap().clone();
        let answers = oracle(script, rows.iter().map(|row| row["input"].clone()).collect());
        assert_eq!(answers.len(), rows.len(), "{file}");
        for (row, answer) in rows.iter().zip(answers) {
            let got = if file == "runs.json" { removals(runs::plan(&serde_json::from_value(row["input"].clone()).unwrap())) } else { removals(targets::plan(&serde_json::from_value(row["input"].clone()).unwrap())) };
            assert_eq!(got, row["remove"], "{file} {}", row["name"]);
            assert_eq!(answer, row["remove"], "oracle {file} {}", row["name"]);
        }
    }
}

#[test]
fn superseded_runs_and_idle_targets_go_from_the_tree_and_held_or_young_ones_stay() {
    let _serial = serial();
    let store = scratch("runs-targets");
    let u_root = store.join("u");
    std::fs::create_dir_all(&u_root).unwrap();
    let run = |name: &str, component: Option<&str>, ago_ms: u64| {
        let path = store.join("components/runs").join(name);
        std::fs::create_dir_all(path.join("l")).unwrap();
        std::fs::write(path.join("l/log"), vec![1u8; 4096]).unwrap();
        if let Some(component) = component {
            std::fs::create_dir_all(path.join("w").join(component)).unwrap();
            std::fs::write(path.join("w").join(component).join(".semio-artifact.json"), "{}").unwrap();
        }
        for entry in [path.join("l/log"), path.join("l"), path.clone()] { age(&entry, ago_ms); }
        path
    };
    let (old, newer, young) = (run("wold", Some("norm"), 10 * HOUR), run("wnewer", Some("norm"), 5 * HOUR), run("wyoung", Some("norm"), 60_000));
    let target = |ticket: &str, ago_ms: u64| {
        let path = store.join(format!(".ticket-{ticket}")).join("t");
        std::fs::create_dir_all(path.join("debug/deps")).unwrap();
        std::fs::write(path.join("CACHEDIR.TAG"), "").unwrap();
        std::fs::write(path.join("debug/deps/x.rlib"), vec![2u8; 4096]).unwrap();
        for entry in [path.join("debug/deps/x.rlib"), path.join("debug/deps"), path.join("debug"), path.join("CACHEDIR.TAG"), path.clone()] { age(&entry, ago_ms); }
        path
    };
    let (stale, fresh, locked) = (target("a", 30 * HOUR), target("b", HOUR), target("c", 30 * HOUR));
    std::fs::write(locked.join("debug/.cargo-lock"), "").unwrap();
    age(&locked.join("debug/.cargo-lock"), 30 * HOUR);
    age(&locked.join("debug"), 30 * HOUR);
    let compiler = File::options().read(true).write(true).open(locked.join("debug/.cargo-lock")).unwrap();
    compiler.lock_shared().unwrap();
    let (never, nothing) = (|| false, |_: usize, _: usize, _: &str| {});
    let planned = runs::reclaim(&store, 1 << 30, &|| false, &options(true, &never, &nothing));
    assert_eq!(planned.removed, 1);
    assert!(old.exists() && newer.exists());
    let zero = runs::reclaim(&store, 0, &|| false, &options(false, &never, &nothing));
    assert_eq!(zero.removed, 0);
    let done = runs::reclaim(&store, 1 << 30, &|| false, &options(false, &never, &nothing));
    assert!(!old.exists() && newer.exists() && done.removed == 1 && young.exists() && done.freed_bytes >= 4096);
    assert!(runs::render(&done, "both").contains(" / ") && runs::render(&done, "de").contains("Komponentenläufe"));
    let dry = targets::reclaim(&store, 1 << 30, &|| false, &options(true, &never, &nothing));
    assert_eq!((dry.removed, dry.held), (1, 1));
    assert!(stale.exists());
    let gone = targets::reclaim(&store, 1 << 30, &|| false, &options(false, &never, &nothing));
    assert_eq!(gone.removed, 1);
    assert!(!stale.exists() && !stale.parent().unwrap().exists() && fresh.exists() && locked.exists());
    assert!(targets::render(&gone, "de").contains("Target-Verzeichnisse"));
    drop(compiler);
    assert_eq!(targets::reclaim(&store, 1 << 30, &|| false, &options(false, &never, &nothing)).removed, 1);
    assert!(!locked.exists() && fresh.exists());
    std::fs::remove_dir_all(&store).unwrap();
}

fn fill_vectors() -> Vec<Value> { fixture("fill.json")["vectors"].as_array().expect("fill vectors").clone() }
fn fill_sample(row: &Value) -> fill::Sample { serde_json::from_value(row.clone()).expect("sample") }

#[test]
fn the_fill_rates_answer_every_vector_the_python_oracle_agrees_and_random_series_match() {
    let vectors = fill_vectors();
    assert!(vectors.len() >= 8);
    let states: Vec<Value> = vectors.iter().map(|vector| json!({"nowMs": vector["nowMs"], "samples": vector["samples"]})).collect();
    for vector in &vectors {
        let samples: Vec<fill::Sample> = vector["samples"].as_array().unwrap().iter().map(fill_sample).collect();
        assert_eq!(serde_json::to_value(fill::rates(&samples, vector["nowMs"].as_u64().unwrap())).unwrap(), vector["rates"], "{}", vector["name"]);
    }
    assert_eq!(oracle("🐍️fill.py", states), vectors.iter().map(|vector| vector["rates"].clone()).collect::<Vec<_>>());
    let (mut seed, now) = (20261024u64, 1000u64 * 3_600_000);
    let mut next = |limit: u64| { seed = (seed * 1103515245 + 12345) % 2147483648; seed % limit };
    let states: Vec<Value> = (0..300).map(|_| {
        let rows = next(9);
        let samples: Vec<Value> = (0..rows).map(|_| {
            let mut sample = json!({"atMs": now - next(3600) * 60000 + next(3) * 7000, "freeBytes": next(48) * 1073741824 + next(1000), "volumeBytes": 51539607552u64});
            if next(2) == 1 { let mut profiles = json!({"prototype": next(20) * 1073741824, "wasm": next(10) * 1073741824}); if next(2) == 1 { profiles["debug"] = json!(next(3) * 1073741824); } sample["profiles"] = profiles; }
            sample
        }).collect();
        json!({"nowMs": now, "samples": samples})
    }).collect();
    let expected = oracle("🐍️fill.py", states.clone());
    for (state, want) in states.iter().zip(expected) {
        let samples: Vec<fill::Sample> = state["samples"].as_array().unwrap().iter().map(fill_sample).collect();
        assert_eq!(serde_json::to_value(fill::rates(&samples, now)).unwrap(), want, "{state}");
    }
}

#[test]
fn fill_samples_are_appended_a_big_file_keeps_its_newest_rows_broken_rows_are_skipped_and_the_report_speaks_both_languages() {
    let root = scratch("fill");
    assert!(fill::read(&root).is_empty());
    for index in 0..3u64 { fill::record(&root, &fill::Sample { at_ms: index * 1000, free_bytes: 10 - index, volume_bytes: 100, profiles: None }); }
    let file = root.join("fill.jsonl");
    std::fs::write(&file, std::fs::read_to_string(&file).unwrap() + "not json\n{\"atMs\":\"x\"}\n").unwrap();
    assert_eq!(fill::read(&root).iter().map(|row| row.at_ms).collect::<Vec<_>>(), vec![0, 1000, 2000]);
    let keep = policy()["fill"]["keepRows"].as_u64().unwrap();
    std::fs::write(&file, (0..keep + 500).map(|index| json!({"atMs": index, "freeBytes": 1, "volumeBytes": 2, "pad": "x".repeat(300)}).to_string()).collect::<Vec<_>>().join("\n") + "\n").unwrap();
    fill::record(&root, &fill::Sample { at_ms: 1_000_000_000, free_bytes: 1, volume_bytes: 2, profiles: None });
    let rows = fill::read(&root);
    assert!(rows.len() as u64 <= keep + 1 && rows.last().unwrap().at_ms == 1_000_000_000);
    let vector = &fill_vectors()[6];
    let samples: Vec<fill::Sample> = vector["samples"].as_array().unwrap().iter().map(fill_sample).collect();
    let rates = fill::rates(&samples, vector["nowMs"].as_u64().unwrap());
    let (english, german) = (fill::report(&rates, 8 << 30, "en"), fill::report(&rates, 8 << 30, "de"));
    assert!(english.contains("GiB/h") && german.contains("GiB/h") && english.contains("prototype"));
    assert!(fill::report(&fill::Rates::default(), 0, "en").contains("not enough") && fill::report(&fill::Rates::default(), 0, "de").contains("zu wenige"));
    assert_eq!(fill::report(&rates, 8 << 30, "both").matches(" / ").count() >= 1, true);
    std::fs::remove_dir_all(&root).unwrap();
}

const GIB: u64 = 1 << 30;
const RULE: reclaim::Rule = reclaim::Rule { soft_available_bytes: 12 * GIB, target_available_bytes: 20 * GIB };

struct Guard(std::rc::Rc<Cell<u32>>);
impl Drop for Guard { fn drop(&mut self) { self.0.set(self.0.get() + 1); } }

struct Stage {
    root: PathBuf,
    free: Cell<u64>,
    clock: Cell<u64>,
    collected: Cell<u32>,
    kicks: Cell<u32>,
    polls: Cell<u32>,
    demands: std::cell::RefCell<Vec<u64>>,
    lines: std::cell::RefCell<Vec<String>>,
    released: std::rc::Rc<Cell<u32>>,
}

impl Stage {
    fn new(name: &str, free: u64) -> Stage {
        let top = scratch(name);
        let root = top.join("m").join("u");
        std::fs::create_dir_all(reclaim::directory(&root)).unwrap();
        Stage { root, free: Cell::new(free), clock: Cell::new(1_000_000), collected: Cell::new(0), kicks: Cell::new(0), polls: Cell::new(0), demands: Default::default(), lines: Default::default(), released: Default::default() }
    }
    fn facts(&self) -> reclaim::Facts { reclaim::Facts { volume_bytes: 96 * GIB, free_bytes: self.free.get(), unmeasured: false } }
    fn guard(&self) -> Option<Box<dyn std::any::Any>> { Some(Box::new(Guard(self.released.clone()))) }
    fn text(&self) -> String { self.lines.borrow().join("\n") }
    fn done(self) { std::fs::remove_dir_all(self.root.parent().unwrap().parent().unwrap()).unwrap(); }
}

fn flow(stage: &Stage, language: &str, sleep: &dyn Fn(u64), claim: &dyn Fn(&Path) -> Option<Box<dyn std::any::Any>>, collect: &dyn Fn(u64, &dyn Fn(&str, usize, usize)) -> u64, kick: &dyn Fn(), cancelled: &dyn Fn() -> bool) -> Result<reclaim::Result, reclaim::Cancelled> {
    let ports = reclaim::Ports {
        measure: &|| stage.facts(),
        now: &|| stage.clock.get(),
        sleep,
        claim,
        holder: &|_| Some(lanes::HolderInfo { pid: 30496, at_ms: Some(1000), command: Some("script.ts cargo test --manifest-path x".to_owned()) }),
        collect,
        kick,
        cancelled,
        report: &|line| stage.lines.borrow_mut().push(line.to_owned()),
    };
    reclaim::request(&stage.root, &|_| RULE, language, &ports)
}

fn plain(stage: &Stage, language: &str, logical: u64, gained: u64) -> Result<reclaim::Result, reclaim::Cancelled> {
    flow(stage, language, &|_| {}, &|_| stage.guard(), &|demand, progress| { stage.demands.borrow_mut().push(demand); stage.collected.set(stage.collected.get() + 1); progress("units:remove", 1, 3); stage.free.set(stage.free.get() + gained); logical }, &|| stage.kicks.set(stage.kicks.get() + 1), &|| false)
}

#[test]
fn the_reclaim_rule_answers_every_vector_and_the_python_oracle_agrees() {
    let rows = fixture("reclaim.json")["vectors"].as_array().unwrap().clone();
    assert!(rows.len() >= 5);
    let mut child = Command::new("python3").arg("-I").arg("-c").arg("import json,sys\nout=[]\nfor row in json.load(sys.stdin):\n a=row['availableBytes'];r=row['rule']\n due=a<r['softAvailableBytes']\n out.append({'due':due,'demandBytes':max(0,r['targetAvailableBytes']-a) if due else 0})\nprint(json.dumps(out))").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(Value::Array(rows.clone()).to_string().as_bytes()).unwrap();
    let expected: Vec<Value> = serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap();
    for (at, row) in rows.iter().enumerate() {
        let rule = reclaim::Rule { soft_available_bytes: row["rule"]["softAvailableBytes"].as_u64().unwrap(), target_available_bytes: row["rule"]["targetAvailableBytes"].as_u64().unwrap() };
        let available = row["availableBytes"].as_u64().unwrap();
        assert_eq!((reclaim::due(available, &rule), reclaim::demand(available, &rule)), (row["due"].as_bool().unwrap(), row["demandBytes"].as_u64().unwrap()), "{}", row["name"]);
        assert_eq!(json!({"due": row["due"], "demandBytes": row["demandBytes"]}), expected[at], "{}", row["name"]);
    }
    assert_eq!(policy()["reclaim"]["claim"], "rust-image-reclaim");
    assert!(reclaim::has_room(6 * GIB, &RULE) && !reclaim::has_room(6 * GIB - 1, &RULE));
    assert!(reclaim::stamp_fresh(Some(100), 100 + 29_999, GIB, &RULE) && !reclaim::stamp_fresh(Some(100), 100 + 30_000, GIB, &RULE));
    assert!(reclaim::stamp_fresh(Some(100), 100 + 119_999, 8 * GIB, &RULE) && !reclaim::stamp_fresh(Some(100), 100 + 120_000, 8 * GIB, &RULE) && !reclaim::stamp_fresh(None, 5, GIB, &RULE));
}

#[test]
fn followers_cool_join_or_cancel_as_the_vectors_and_the_sqlite_oracle_say() {
    let rows = fixture("reclaim.json")["followers"].as_array().unwrap().clone();
    let mut child = Command::new("python3").arg("-I").arg("-c").arg("import json,sqlite3,sys\nrows=json.load(sys.stdin)\ndb=sqlite3.connect(':memory:')\nfor row in rows:\n cutoff=120000 if row.get('availableAfterWaitGiB', 1) >= 6 else 30000\n outcome,collections,releases=db.execute(\"select case when ? then 'joined' when ? then 'cancelled' when ? < ? then 'cooling' else 'nothing' end, case when not ? and not ? and ? >= ? then 1 else 0 end, case when ? then 0 else 1 end\",(row['restored'],row['cancelled'],row['stampAgeMilliseconds'],cutoff,row['restored'],row['cancelled'],row['stampAgeMilliseconds'],cutoff,row['restored'])).fetchone()\n print(json.dumps({'outcome':outcome,'collections':collections,'releases':releases}))").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(Value::Array(rows.clone()).to_string().as_bytes()).unwrap();
    let expected: Vec<Value> = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    for (at, row) in rows.iter().enumerate() {
        let stage = Stage::new("follower", GIB);
        let locks = reclaim::directory(&stage.root);
        let (taken, stopped) = (Cell::new(true), Cell::new(false));
        let (restored, cancelled) = (row["restored"].as_bool().unwrap(), row["cancelled"].as_bool().unwrap());
        let age = row["stampAgeMilliseconds"].as_u64().unwrap();
        let outcome = flow(&stage, "en",
            &|_| { std::fs::write(locks.join(policy()["reclaim"]["stampFile"].as_str().unwrap()), (stage.clock.get() - age).to_string()).unwrap(); stage.free.set(if restored { 30 * GIB } else { row["availableAfterWaitGiB"].as_u64().unwrap_or(1) * GIB }); taken.set(false); },
            &|_| if taken.get() { None } else { if cancelled { stopped.set(true); } stage.guard() },
            &|_, _| { stage.collected.set(stage.collected.get() + 1); 0 }, &|| {}, &|| stopped.get());
        let name = match outcome { Ok(done) => done.outcome.name(), Err(_) => "cancelled" };
        let actual = json!({"outcome": name, "collections": stage.collected.get(), "releases": stage.released.get()});
        let declared = json!({"outcome": row["outcome"], "collections": row["collections"], "releases": row["releases"]});
        assert_eq!(actual, declared, "{}", row["name"]);
        assert_eq!(expected[at], declared, "{}", row["name"]);
        stage.done();
    }
}

#[test]
fn below_the_soft_threshold_the_reclaim_runs_once_for_the_demand_in_both_languages_and_above_it_nothing_runs() {
    for language in ["en", "de"] {
        let stage = Stage::new("below", 2 * GIB);
        let result = plain(&stage, language, 1, 23 * GIB).unwrap();
        assert_eq!(result, reclaim::Result { outcome: reclaim::Outcome::Reclaimed, available_bytes: 25 * GIB, freed_bytes: 23 * GIB });
        assert_eq!(*stage.demands.borrow(), vec![18 * GIB]);
        let lines = stage.lines.borrow().clone();
        assert_eq!(lines[0], say("reclaimDue", language, &[("free", "2.0".into()), ("soft", "12.0".into()), ("target", "20.0".into())]));
        assert!(lines.contains(&say("reclaimDone", language, &[("freed", "23.0".into()), ("free", "25.0".into()), ("target", "20.0".into())])));
        assert!(lines.iter().any(|line| line.contains(&say("reclaimProgress", language, &[("stage", "units:remove".into()), ("done", "1".into()), ("total", "3".into())]))));
        assert_eq!(plain(&stage, language, 0, 0).unwrap().outcome, reclaim::Outcome::NotDue);
        assert_eq!(stage.collected.get(), 1);
        let other = Stage { root: stage.root.join("x"), ..Stage::new("outside", GIB) };
        assert_eq!(plain(&other, language, 0, 0).unwrap().outcome, reclaim::Outcome::NotDue);
        assert_eq!(other.collected.get(), 0);
        stage.done();
    }
}

#[test]
fn the_kick_follows_every_logical_removal_even_when_the_host_free_space_is_unchanged_and_never_a_zero_one() {
    for row in fixture("reclaim.json")["kicks"].as_array().unwrap() {
        let stage = Stage::new("kick", GIB);
        let result = plain(&stage, "en", row["logicalBytes"].as_u64().unwrap(), 0).unwrap();
        assert_eq!((result.outcome, stage.kicks.get() as u64), (reclaim::Outcome::Nothing, row["kicks"].as_u64().unwrap()), "{}", row["name"]);
        stage.done();
    }
    let stage = Stage::new("kick-order", 2 * GIB);
    let order = std::cell::RefCell::new(Vec::new());
    let result = flow(&stage, "en", &|_| {}, &|_| stage.guard(), &|_, _| { order.borrow_mut().push("collect"); 1 }, &|| { order.borrow_mut().push("kick"); stage.free.set(25 * GIB); }, &|| false).unwrap();
    assert_eq!((order.into_inner(), result.freed_bytes), (vec!["collect", "kick"], 23 * GIB));
    stage.done();
    let stage = Stage::new("kick-cancel", 2 * GIB);
    let stopped = Cell::new(false);
    let result = flow(&stage, "en", &|_| {}, &|_| stage.guard(), &|_, _| { stopped.set(true); 0 }, &|| stage.kicks.set(stage.kicks.get() + 1), &|| stopped.get());
    assert_eq!((result, stage.kicks.get(), stage.released.get()), (Err(reclaim::Cancelled), 0, 1));
    assert!(stage.text().contains(&say("reclaimCancelled", "en", &[])));
    stage.done();
}

#[test]
fn another_process_reclaim_is_joined_a_reclaim_that_freed_nothing_cools_and_the_claim_is_always_released() {
    let stage = Stage::new("join", GIB);
    let result = flow(&stage, "en", &|_| { stage.polls.set(stage.polls.get() + 1); if stage.polls.get() == 3 { stage.free.set(30 * GIB); } }, &|_| None, &|_, _| { stage.collected.set(1); 0 }, &|| {}, &|| false).unwrap();
    assert_eq!((result.outcome, stage.collected.get(), stage.polls.get()), (reclaim::Outcome::Joined, 0, 3));
    assert_eq!(stage.lines.borrow().iter().filter(|line| line.contains("already reclaiming")).count(), 1);
    stage.free.set(GIB);
    let taken = Cell::new(true);
    let later = flow(&stage, "en", &|_| taken.set(false), &|_| if taken.get() { None } else { stage.guard() }, &|_, _| { stage.collected.set(1); stage.free.set(30 * GIB); 1 }, &|| {}, &|| false).unwrap();
    assert_eq!((later.outcome, stage.collected.get(), stage.released.get()), (reclaim::Outcome::Reclaimed, 1, 1));
    stage.done();
    let stage = Stage::new("cool", GIB);
    let rounds = || plain(&stage, "en", 0, 0).unwrap().outcome;
    assert_eq!(rounds(), reclaim::Outcome::Nothing);
    assert!(stage.text().contains("nothing reclaimable"));
    assert_eq!(rounds(), reclaim::Outcome::Cooling);
    assert_eq!(stage.collected.get(), 1);
    stage.clock.set(stage.clock.get() + policy()["reclaim"]["stillDueCooldownMilliseconds"].as_u64().unwrap() + 1);
    assert_eq!(rounds(), reclaim::Outcome::Nothing);
    assert_eq!((stage.collected.get(), stage.released.get()), (2, 2));
    stage.done();
}

#[test]
fn a_waiter_is_bounded_it_names_the_holder_and_its_phase_and_proceeds_when_the_image_has_room_or_after_the_wait_limit() {
    let stage = Stage::new("waiter", GIB);
    let locks = reclaim::directory(&stage.root);
    std::fs::write(locks.join("rust-image-reclaim.phase"), json!({"pid": 30496, "phase": "units:scan", "atMs": 1000}).to_string()).unwrap();
    let start = stage.clock.get();
    let stuck = flow(&stage, "en", &|ms| stage.clock.set(stage.clock.get() + ms * 40), &|_| None, &|_, _| { stage.collected.set(1); 0 }, &|| {}, &|| false).unwrap();
    assert_eq!((stuck.outcome, stage.collected.get()), (reclaim::Outcome::Proceeded, 0));
    assert!(stage.clock.get() - start >= policy()["reclaim"]["joinMaximumMilliseconds"].as_u64().unwrap());
    let waiting = stage.lines.borrow().iter().find(|line| line.contains("already reclaiming")).cloned().unwrap();
    assert!(waiting.contains("pid 30496") && waiting.contains("phase units:scan") && waiting.contains("cargo test"));
    assert!(stage.text().contains("wait limit is reached"));
    stage.lines.borrow_mut().clear();
    stage.free.set(8 * GIB);
    let roomy = flow(&stage, "de", &|_| {}, &|_| None, &|_, _| 0, &|| {}, &|| false).unwrap();
    assert_eq!(roomy.outcome, reclaim::Outcome::Proceeded);
    assert!(stage.text().contains("PID 30496") && stage.text().contains("Phase units:scan") && stage.text().contains("das Image hat Platz"));
    stage.done();
}

#[test]
fn a_reclaim_that_leaves_the_image_due_is_not_started_again_within_the_cooldown_and_publishes_its_phase() {
    let stage = Stage::new("stamp", GIB);
    let locks = reclaim::directory(&stage.root);
    let phase = std::cell::RefCell::new(None);
    let first = flow(&stage, "en", &|_| {}, &|_| stage.guard(), &|_, progress| { stage.collected.set(stage.collected.get() + 1); progress("units:scan", 1, 2); *phase.borrow_mut() = reclaim::read_phase(&locks).map(|row| row.phase); 0 }, &|| {}, &|| false).unwrap();
    assert_eq!((first.outcome, phase.borrow().clone()), (reclaim::Outcome::Nothing, Some("units:scan".to_owned())));
    assert!(reclaim::read_stamp(&locks).is_some());
    stage.free.set(2 * GIB);
    assert_eq!(plain(&stage, "en", 0, 0).unwrap().outcome, reclaim::Outcome::Cooling);
    stage.clock.set(stage.clock.get() + 30_001);
    assert_eq!(plain(&stage, "en", 0, 0).unwrap().outcome, reclaim::Outcome::Nothing);
    assert_eq!(stage.released.get(), 2);
    stage.free.set(20 * GIB);
    stage.done();
}

#[test]
fn the_kick_ports_run_the_scripted_commands_of_the_corpus_and_settle() {
    for script in fixture("kick.json")["scripts"].as_array().unwrap() {
        let outputs: BTreeMap<String, Vec<String>> = serde_json::from_value(script["outputs"].clone()).unwrap();
        let log = std::cell::RefCell::new(Vec::new());
        let run = kick::scripted(&outputs, &log);
        let (image, mount) = (Path::new(script["image"].as_str().unwrap()), Path::new("/cache/r/m"));
        let progress = std::cell::RefCell::new(Vec::new());
        let hooks = kick::Hooks { cancelled: &|| false, progress: &|done, _| progress.borrow_mut().push(done), sleep: &|_| {} };
        let five = |_: &Path| 5u64;
        let outcome = if script["platform"] == "darwin" {
            let mut port = kick::Darwin::new(image, mount, &run, &run);
            port.allocated = Some(&five);
            kick::kick(&mut port, &hooks)
        } else { kick::kick(&mut kick::Linux { image: image.to_owned(), mount_point: mount.to_owned(), run: &run, allocated: Some(&five) }, &hooks) }.unwrap();
        assert!(outcome.settled, "{}", script["name"]);
        assert_eq!(*progress.borrow(), vec![0, 1, 2, 3]);
        let lines = log.borrow().clone();
        let scratch = lines.iter().find_map(|line| line.split(' ').find(|word| word.contains("semio-kick-")).map(str::to_owned));
        let seen: Vec<String> = lines.iter().map(|line| scratch.as_ref().map_or(line.clone(), |path| line.replace(path.as_str(), "<scratch>"))).collect();
        assert_eq!(json!(seen), script["expected"], "{}", script["name"]);
    }
}

#[test]
fn the_kick_settles_stops_at_its_bound_retains_both_failures_and_judges_the_canary() {
    const MIB: u64 = 1 << 20;
    struct Fake { sizes: Vec<u64>, reads: Cell<usize>, log: Vec<&'static str>, fail: bool, canary: Option<kick::Canary> }
    impl kick::Port for Fake {
        fn ensure(&mut self) -> std::result::Result<(), String> { self.log.push("ensure"); Ok(()) }
        fn kick(&mut self) -> std::result::Result<(), String> { self.log.push("kick"); if self.fail { Err("kick failed".into()) } else { Ok(()) } }
        fn allocated(&self) -> u64 { let at = self.reads.get(); self.reads.set(at + 1); self.sizes[at.min(self.sizes.len() - 1)] }
        fn dispose(&mut self) -> std::result::Result<(), String> { self.log.push("dispose"); if self.fail { Err("dispose failed".into()) } else { Ok(()) } }
        fn canary(&self) -> Option<kick::Canary> { self.canary }
    }
    let fake = |sizes: Vec<u64>, canary: Option<kick::Canary>| Fake { sizes, reads: Cell::new(0), log: Vec::new(), fail: false, canary };
    let hooks = kick::Hooks { cancelled: &|| false, progress: &|_, _| {}, sleep: &|_| {} };
    let mut port = fake(vec![900, 900, 500, 300, 300, 300, 300, 300], None);
    assert_eq!(kick::kick(&mut port, &hooks).unwrap(), kick::Outcome { before_bytes: 900, after_bytes: 300, settled: true, effective: true, canary_bytes: None, canary_returned_bytes: None });
    assert_eq!(port.log, vec!["ensure", "kick", "dispose"]);
    let slept = Cell::new(0u64);
    let counting = kick::Hooks { cancelled: &|| false, progress: &|_, _| {}, sleep: &|_| slept.set(slept.get() + 1) };
    let size = Cell::new(100_000u64);
    struct Shrinking<'a>(&'a Cell<u64>);
    impl kick::Port for Shrinking<'_> { fn ensure(&mut self) -> std::result::Result<(), String> { Ok(()) } fn kick(&mut self) -> std::result::Result<(), String> { Ok(()) } fn allocated(&self) -> u64 { self.0.set(self.0.get() - 1); self.0.get() } fn dispose(&mut self) -> std::result::Result<(), String> { Ok(()) } }
    assert!(!kick::kick(&mut Shrinking(&size), &counting).unwrap().settled);
    assert_eq!(slept.get(), policy()["kick"]["maximumSettleMilliseconds"].as_u64().unwrap() / policy()["kick"]["settlePollMilliseconds"].as_u64().unwrap());
    let polls = Cell::new(0);
    let stopping = kick::Hooks { cancelled: &|| { polls.set(polls.get() + 1); polls.get() > 3 }, progress: &|_, _| {}, sleep: &|_| {} };
    let mut cancelled = fake(vec![5, 4, 3, 2, 1, 0], None);
    assert_eq!(kick::kick(&mut cancelled, &stopping), Err(kick::Failure::Cancelled));
    assert_eq!(cancelled.log.last(), Some(&"dispose"));
    let mut failing = fake(vec![1], None);
    failing.fail = true;
    assert_eq!(kick::kick(&mut failing, &hooks), Err(kick::Failure::Failed(vec!["kick failed".into(), "dispose failed".into()])));
    assert_eq!(kick::returned_bytes(1000 * MIB, &[1000 * MIB - 128 * MIB]), 128 * MIB);
    assert_eq!(kick::returned_bytes(1000 * MIB, &[1030 * MIB, 1060 * MIB, 800 * MIB, 830 * MIB]), 260 * MIB);
    assert_eq!(kick::returned_bytes(1000 * MIB, &[1100 * MIB, 1200 * MIB]), 0);
    assert!(kick::canary_returned(256 * MIB, 128 * MIB) && !kick::canary_returned(256 * MIB, 127 * MIB));
    let canary = |after: u64| Some(kick::Canary { bytes: 256 * MIB, allocated_after_write: after });
    let busy = kick::kick(&mut fake([900, 930, 960, 700, 730, 760, 790, 820].map(|row| row * MIB).to_vec(), canary(900 * MIB)), &hooks).unwrap();
    assert_eq!((busy.effective, busy.canary_returned_bytes), (true, Some(260 * MIB)));
    let stuck = kick::kick(&mut fake(vec![900 * MIB; 5], canary(910 * MIB)), &hooks).unwrap();
    assert_eq!((stuck.effective, stuck.canary_returned_bytes), (false, Some(10 * MIB)));
    assert!(kick::kick(&mut fake(vec![900 * MIB; 5], canary(1156 * MIB)), &hooks).unwrap().effective);
    assert!(kick::kick(&mut fake([900, 800, 800, 800, 800].map(|row| row * MIB).to_vec(), None), &hooks).unwrap().effective);
    assert!(!kick::kick(&mut fake(vec![900 * MIB; 5], None), &hooks).unwrap().effective);
    assert!(kick::ineffective("en", "/i", "0 B", "256 MiB").contains("Image /i did not give back a 256 MiB test file after the in-place kick (0 B of 256 MiB returned)"));
    assert!(kick::ineffective("de", "/i", "0 B", "256 MiB").contains("Das Image /i gab nach dem direkten Anstoß eine 256-MiB-Testdatei nicht zurück (0 B von 256 MiB zurückgegeben)"));
    assert!(kick::supported("darwin") && kick::supported("linux") && !kick::supported("windows") && !kick::supported("freebsd"));
    assert_eq!(kick::backoff_until(5), 5 + 3_600_000);
}

#[test]
fn a_foreign_container_is_refused_a_missing_sibling_is_a_failure_and_the_disposal_unmounts_forced_when_it_must() {
    let info = |container: &str| format!("<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>APFSContainerReference</key><string>{container}</string></dict></plist>");
    let owner = |entry: &str| format!("<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>images</key><array><dict><key>image-path</key><string>/i</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/{entry}</string></dict></array></dict></array></dict></plist>");
    let empty = "<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>Containers</key><array><dict><key>Volumes</key><array/></dict></array></dict></plist>".to_owned();
    let listed = "<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>Containers</key><array><dict><key>Volumes</key><array><dict><key>DeviceIdentifier</key><string>disk7s2</string><key>Name</key><string>semio-trim</string></dict></array></dict></array></dict></plist>".to_owned();
    let log = std::cell::RefCell::new(Vec::<String>::new());
    let foreign = |program: &str, args: &[String]| -> std::result::Result<String, String> { log.borrow_mut().push(args.join(" ")); Ok(if program.ends_with("hdiutil") { owner("disk15") } else if args[0] == "info" { info("disk3") } else { String::new() }) };
    let mut port = kick::Darwin::new(Path::new("/i"), Path::new("/host"), &foreign, &foreign);
    assert!(kick::Port::ensure(&mut port).unwrap_err().contains("apfs-container-does-not-belong-to-the"));
    assert!(!log.borrow().iter().any(|line| line.contains("addVolume") || line.contains("mount")));
    let refuse = |program: &str, args: &[String]| -> std::result::Result<String, String> { Ok(if program.ends_with("hdiutil") { owner("disk7") } else if args[0] == "info" { info("disk7") } else if args[0] == "apfs" && args[1] == "list" { empty.clone() } else { String::new() }) };
    let mut missing = kick::Darwin::new(Path::new("/i"), Path::new("/m"), &refuse, &refuse);
    assert!(kick::Port::ensure(&mut missing).unwrap_err().contains("sibling-volume-required-in"));
    let cleaned = std::cell::RefCell::new(Vec::<String>::new());
    let unmounts = Cell::new(0);
    let run = |program: &str, args: &[String]| -> std::result::Result<String, String> { if args[0] == "unmount" { return Err("unmount failed".into()); } Ok(if program.ends_with("hdiutil") { owner("disk7") } else if args[0] == "info" { info("disk7") } else if args[0] == "apfs" { listed.clone() } else { String::new() }) };
    let cleanup = |_: &str, args: &[String]| -> std::result::Result<String, String> { cleaned.borrow_mut().push(args.join(" ")); if args[0] == "unmount" && args[1] != "force" { unmounts.set(unmounts.get() + 1); return Err("busy".into()); } Ok(String::new()) };
    let mut failing = kick::Darwin::new(Path::new("/i"), Path::new("/m"), &run, &cleanup);
    kick::Port::ensure(&mut failing).unwrap();
    assert!(kick::Port::kick(&mut failing).unwrap_err().contains("unmount failed"));
    kick::Port::dispose(&mut failing).unwrap();
    assert_eq!(*cleaned.borrow(), vec!["unmount disk7s2", "unmount force disk7s2", "apfs deleteVolume disk7s2"]);
}

#[test]
fn a_property_list_reads_dictionaries_arrays_strings_numbers_and_flags() {
    let value = kick::plist("<?xml version=\"1.0\"?><!DOCTYPE plist PUBLIC \"x\" \"y\"><plist version=\"1.0\"><dict><key>a&amp;b</key><string>x &lt; y</string><key>n</key><integer>42</integer><key>t</key><true/><key>f</key><false/><key>r</key><real>1.5</real><key>rows</key><array><dict><key>k</key><string>v</string></dict><array/></array><key>e</key><dict/></dict></plist>");
    assert_eq!(value, json!({"a&b": "x < y", "n": 42, "t": true, "f": false, "r": 1.5, "rows": [{"k": "v"}, []], "e": {}}));
    assert_eq!(kick::plist("not a plist"), Value::Null);
}

#[test]
fn the_shard_measure_folds_aggregates_and_derives_volume_facts_like_the_vectors_and_the_python_oracle() {
    let vectors = fixture("measure.json");
    let (folds, totals, facts) = (vectors["fold"].as_array().unwrap(), vectors["aggregate"].as_array().unwrap(), vectors["facts"].as_array().unwrap());
    let _serial = serial();
    let input = json!({"fold": folds.iter().map(|row| row["events"].clone()).collect::<Vec<_>>(), "aggregate": totals.iter().map(|row| row["rows"].clone()).collect::<Vec<_>>(), "facts": facts.iter().map(|row| json!({"aggregate": row["aggregate"], "budgetBytes": row["budgetBytes"]})).collect::<Vec<_>>()});
    let schema = here().join("🧬️schema/🔣️.json");
    let mut child = Command::new("python3").arg("-I").arg(here().join("🧪️tests/🐍️measure.py")).arg(schema).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
    let oracle: Value = serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap();
    for (index, row) in folds.iter().enumerate() {
        let events: Result<Vec<measure::Event>, _> = serde_json::from_value(row["events"].clone());
        let got = match events {
            Err(_) => json!({"error": "closed-image-shard-event-required"}),
            Ok(events) => match measure::fold(&events) { Ok(live) => json!({"live": live}), Err(refusal) => measure::refusal_value(&refusal) },
        };
        let expected = row.get("live").map(|live| json!({"live": live})).unwrap_or_else(|| json!({"error": row["error"]}));
        assert_eq!(got, expected, "{}", row["name"]);
        assert_eq!(oracle["fold"][index], expected, "oracle {}", row["name"]);
    }
    for (index, row) in totals.iter().enumerate() {
        let measures: Vec<measure::Measure> = serde_json::from_value(row["rows"].clone()).unwrap();
        assert_eq!(serde_json::to_value(measure::aggregate(&measures)).unwrap(), row["total"], "{}", row["name"]);
        assert_eq!(oracle["aggregate"][index], row["total"], "oracle {}", row["name"]);
    }
    for (index, row) in facts.iter().enumerate() {
        let aggregate = measure::Aggregate { shards: 0, capacity_bytes: row["aggregate"]["capacityBytes"].as_u64().unwrap(), used_bytes: row["aggregate"]["usedBytes"].as_u64().unwrap(), allocated_bytes: 0, slack_bytes: 0, free_bytes: row["aggregate"]["freeBytes"].as_u64().unwrap(), host_free_bytes: 0, rows: vec![] };
        assert_eq!(serde_json::to_value(measure::volume_facts(&aggregate, row["budgetBytes"].as_u64().unwrap())).unwrap(), row["volume"]);
        assert_eq!(oracle["facts"][index], row["volume"]);
    }
}

#[test]
fn the_ledger_reader_ignores_a_torn_last_line_and_finds_the_partition_of_a_path() {
    let _serial = serial();
    let base = std::env::temp_dir().join(format!("measure-ledger-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("m/u/l")).unwrap();
    assert_eq!(measure::read_ledger(&base), Some(vec![]));
    assert_ne!(measure::partition_of(&base.join("m/u/l")), Some(base.clone()));
    let born = r#"{"type":"born","id":"abc","key":"k","root":0,"path":"u/l/k","capacityBytes":1073741824,"atMs":1}"#;
    std::fs::write(base.join("shards.jsonl"), format!("{born}\n{{\"type\":\"retired\",\"id\":\"ab")).unwrap();
    assert_eq!(measure::read_ledger(&base).map(|events| events.len()), Some(1));
    assert_eq!(measure::partition_of(&base.join("m/u/l")), Some(base.clone()));
    std::fs::write(base.join("shards.jsonl"), "not json\n").unwrap();
    assert_eq!(measure::read_ledger(&base), None);
    std::fs::remove_dir_all(&base).unwrap();
}

fn run_oracle(script: &str, input: Value) -> Value {
    let mut child = Command::new("python3").arg("-I").arg(here().join("🧪️tests").join(script)).arg(here().join("🧬️schema/🔣️.json")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
    serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap()
}

#[test]
fn the_host_facts_read_df_and_diskutil_like_the_plistlib_oracle_and_survive_a_wedged_diskutil() {
    let _serial = serial();
    let vectors = fixture("host.json");
    let answers = run_oracle("🐍️host.py", json!({"df": vectors["df"], "info": vectors["info"], "measure": vectors["measure"]}));
    for (index, text) in vectors["df"].as_array().unwrap().iter().enumerate() {
        let got = host::parse_df(text.as_str().unwrap()).map(|df| json!({"capacityBytes": df.capacity_bytes, "availableBytes": df.available_bytes}));
        assert_eq!(got.unwrap_or(Value::Null), answers["df"][index], "df {index}");
    }
    for (index, row) in vectors["info"].as_array().unwrap().iter().enumerate() {
        let info = kick::plist(row["plist"].as_str().unwrap());
        let got = json!({"used": host::used_bytes(&info, row["mount"].as_str().unwrap(), row["realMount"].as_str().unwrap(), row["capacityBytes"].as_u64().unwrap()), "containerFree": host::container_free_bytes(&info)});
        assert_eq!(got, answers["info"][index], "{}", row["name"]);
    }
    for (index, row) in vectors["measure"].as_array().unwrap().iter().enumerate() {
        let (df, info) = (row["df"].as_str().map(str::to_owned), row["info"].as_str().map(str::to_owned));
        let run = move |program: &str, _: &[String]| -> Result<String, String> { (if program.ends_with("df") { df.clone() } else { info.clone() }).ok_or_else(|| format!("{program}: timed out")) };
        let got = host::measure(&run, row["mount"].as_str().unwrap(), row["mount"].as_str().unwrap(), row["darwin"].as_bool().unwrap()).map(|facts| json!({"capacityBytes": facts.capacity_bytes, "availableBytes": facts.available_bytes, "usedBytes": facts.used_bytes, "containerFreeBytes": facts.container_free_bytes}));
        assert_eq!(got.unwrap_or(Value::Null), answers["measure"][index], "{}", row["name"]);
    }
}

#[test]
fn a_bounded_runner_kills_a_command_that_does_not_end_inside_its_deadline() {
    let _serial = serial();
    let never = || false;
    let started = std::time::Instant::now();
    let run = kick::bounded_runner(150, &never);
    let answer = run("/bin/sleep", &["30".to_owned()]);
    assert!(answer.unwrap_err().contains("timed out") && started.elapsed() < Duration::from_secs(5));
    assert_eq!(kick::bounded_runner(5000, &never)("/bin/echo", &["ok".to_owned()]).unwrap().trim(), "ok");
    let cancelled = || true;
    assert!(kick::bounded_runner(5000, &cancelled)("/bin/sleep", &["30".to_owned()]).unwrap_err().contains("cancelled"));
}

#[test]
fn the_partition_measure_lays_out_the_images_and_sums_them_with_one_host_volume_counted_once() {
    use std::os::unix::fs::MetadataExt;
    let _serial = serial();
    let base = scratch("partition").join("m-root");
    let (home_mount, shard_mount) = (base.join("m"), base.join("m/u/l/k"));
    std::fs::create_dir_all(&shard_mount).unwrap();
    std::fs::create_dir_all(base.join("s/abc")).unwrap();
    std::fs::write(base.join("fixed.dmg"), vec![1u8; 8192]).unwrap();
    std::fs::write(base.join("s/abc/fixed.dmg"), vec![2u8; 4096]).unwrap();
    let born = r#"{"type":"born","id":"abc","key":"k","root":0,"path":"u/l/k","capacityBytes":1073741824,"atMs":1}"#;
    std::fs::write(base.join("shards.jsonl"), format!("{born}\n")).unwrap();
    let live = measure::fold(&measure::read_ledger(&base).unwrap()).unwrap();
    let layouts = measure::layouts(&base, &live);
    assert_eq!((layouts[0].id.as_str(), layouts[0].image.clone(), layouts[0].mount_point.clone()), ("home", base.join("fixed.dmg"), home_mount.clone()));
    assert_eq!((layouts[1].id.as_str(), layouts[1].image.clone(), layouts[1].mount_point.clone()), ("abc", base.join("s/abc/fixed.dmg"), shard_mount.clone()));
    let df = |blocks: u64, available: u64| format!("Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/x {blocks} 0 {available} 1% /x\n");
    let (home, shard, host) = (df(1_048_576, 524_288), df(1_048_576, 262_144), df(10_485_760, 2_097_152));
    let run = |_: &str, args: &[String]| -> Result<String, String> {
        let path = args.last().unwrap();
        Ok(if path.ends_with("m/u/l/k") || path.ends_with("m/u/l/k/") { shard.clone() } else if path.ends_with("/m") { home.clone() } else { host.clone() })
    };
    let aggregate = measure::partition(&run, &shard_mount, false).expect("sharded partition");
    let (home_backing, shard_backing) = (std::fs::symlink_metadata(base.join("fixed.dmg")).unwrap(), std::fs::symlink_metadata(base.join("s/abc/fixed.dmg")).unwrap());
    assert_eq!(home_backing.dev(), shard_backing.dev());
    assert_eq!((aggregate.shards, aggregate.capacity_bytes, aggregate.used_bytes), (2, 2 * 1_048_576 * 1024, (1_048_576 - 524_288 + 1_048_576 - 262_144) * 1024));
    assert_eq!(aggregate.allocated_bytes, (home_backing.blocks() + shard_backing.blocks()) * 512);
    assert_eq!((aggregate.host_free_bytes, aggregate.free_bytes), (2_097_152 * 1024, (524_288 + 262_144) * 1024));
    let refusing = |_: &str, _: &[String]| -> Result<String, String> { Err("timed out".to_owned()) };
    assert!(measure::partition(&refusing, &shard_mount, false).is_none());
    std::fs::remove_dir_all(base.parent().unwrap()).unwrap();
}

#[test]
fn the_headroom_admission_answers_every_vector_and_the_python_oracle_agrees() {
    let _serial = serial();
    let vectors = fixture("headroom.json");
    let groups = [("estimates", "estimate"), ("outstanding", "outstanding"), ("decisions", "decision"), ("floors", "floor"), ("quantiles", "quantile"), ("priors", "prior"), ("writable", "writable"), ("samples", "sample")];
    let mut cases = Vec::new();
    for (group, kind) in groups { for row in vectors[group].as_array().unwrap() { cases.push(json!({"kind": kind, "input": if group == "floors" { row["volumeBytes"].clone() } else if matches!(group, "quantiles" | "priors") { row.clone() } else { row["input"].clone() }})); } }
    let answers = run_oracle("🐍️headroom.py", Value::Array(cases));
    let mut at = 0;
    for (group, _) in groups {
        for row in vectors[group].as_array().unwrap() {
            let input = &row["input"];
            let got: Value = match group {
                "estimates" => serde_json::to_value(headroom::estimate(&serde_json::from_value(input["history"].clone()).unwrap(), &serde_json::from_value::<Vec<String>>(input["classes"].clone()).unwrap(), &serde_json::from_value(input["prior"].clone()).unwrap(), input["volumeBytes"].as_u64().unwrap())).unwrap(),
                "outstanding" => json!(headroom::outstanding(&serde_json::from_value(input["row"].clone()).unwrap(), input["nowMs"].as_u64().unwrap())),
                "decisions" => serde_json::to_value(headroom::decide(&serde_json::from_value(input.clone()).unwrap())).unwrap(),
                "floors" => json!(headroom::floor_bytes(row["volumeBytes"].as_u64().unwrap())),
                "quantiles" => json!(headroom::quantile(&serde_json::from_value::<Vec<u64>>(row["values"].clone()).unwrap(), row["basisPoints"].as_u64().unwrap())),
                "priors" => serde_json::to_value(headroom::prior(&serde_json::from_value::<Vec<String>>(row["classes"].clone()).unwrap(), row["temperature"].as_str().unwrap())).unwrap(),
                "writable" => json!(headroom::writable_bytes(input["imageFreeBytes"].as_u64().unwrap(), input["imageUsedBytes"].as_u64().unwrap(), input["hostFreeBytes"].as_u64().unwrap(), input["hostAllocatedBytes"].as_u64())),
                _ => json!(headroom::sample_bytes(input["laneGrownBytes"].as_u64().unwrap(), input["usedBeforeBytes"].as_u64(), input["usedAfterBytes"].as_u64(), input["exclusive"].as_bool().unwrap(), input["wallMs"].as_u64().unwrap())),
            };
            assert_eq!(got, row["expected"], "{group} {}", row["name"]);
            assert_eq!(answers[at], row["expected"], "oracle {group} {}", row["name"]);
            at += 1;
        }
    }
}

#[test]
fn recorded_samples_keep_the_newest_per_class_and_drop_the_least_recent_classes() {
    let mut history = headroom::History::default();
    let names = vec!["a#cold".to_owned()];
    for at in 0..40 { history = headroom::record(&history, &names, &headroom::Sample { bytes: at, wall_ms: 1, at_ms: at }); }
    assert_eq!((history.classes["a#cold"].len(), history.classes["a#cold"][0].bytes), (32, 8));
    for class in 0..300u64 { history = headroom::record(&history, &[format!("c{class:03}")], &headroom::Sample { bytes: 1, wall_ms: 1, at_ms: 100 + class }); }
    assert_eq!(history.classes.len(), 256);
    assert!(history.classes.contains_key("c299") && !history.classes.contains_key("a#cold") && !history.classes.contains_key("c000"));
}

#[test]
fn the_relief_rules_answer_every_vector_and_the_python_oracle_agrees() {
    let _serial = serial();
    let vectors = fixture("relief.json");
    let output = Command::new("python3").arg("-I").arg(here().join("🧪️tests/🐍️relief.py")).arg("answers").arg(here().join("🧪️tests/🧫️fixtures/relief.json")).output().expect("python3");
    let oracle: Value = serde_json::from_slice(&output.stdout).unwrap();
    for (index, row) in vectors["clamp"].as_array().unwrap().iter().enumerate() {
        let got = serde_json::to_value(relief::clamp(&serde_json::from_value(row.clone()).unwrap())).unwrap();
        let expected = json!({"capacityBytes": row["capacityBytes"], "usedBytes": row["usedBytes"], "availableBytes": row["availableBytes"], "innerFreeBytes": row["innerFreeBytes"], "phantomBytes": row["phantomBytes"], "clamped": row["clamped"], "starved": row["starved"]});
        assert_eq!((&got, &oracle["clamp"][index]), (&expected, &expected), "clamp {index}");
    }
    for (index, row) in vectors["rightSize"].as_array().unwrap().iter().enumerate() {
        let (retire, target) = relief::right_size(row["capacityBytes"].as_u64().unwrap(), row["sizedBytes"].as_u64().unwrap(), row["clamped"].as_bool().unwrap());
        assert_eq!((json!(retire), &oracle["rightSize"][index]["retire"]), (row["retire"].clone(), &row["retire"]), "rightSize {index}");
        assert_eq!(target, row["capacityBytes"].as_u64().unwrap().min(row["sizedBytes"].as_u64().unwrap()));
    }
    for (index, row) in vectors["shrink"].as_array().unwrap().iter().enumerate() {
        let (shrink, target) = relief::shrink(row["capacityBytes"].as_u64().unwrap(), row["usedBytes"].as_u64().unwrap(), row["sizedBytes"].as_u64().unwrap(), row["clamped"].as_bool().unwrap());
        assert_eq!((json!(shrink), json!(target)), (row["shrink"].clone(), row["targetBytes"].clone()), "shrink {index}");
        assert_eq!((&oracle["shrink"][index]["shrink"], &oracle["shrink"][index]["targetBytes"]), (&row["shrink"], &row["targetBytes"]));
    }
    for (index, row) in vectors["pressure"].as_array().unwrap().iter().enumerate() {
        let images: Vec<(String, relief::Image)> = row["images"].as_array().unwrap().iter().map(|image| (image["id"].as_str().unwrap().to_owned(), serde_json::from_value(image.clone()).unwrap())).collect();
        let got = relief::pressure(row["hostFreeBytes"].as_u64().unwrap(), &images);
        assert_eq!((json!(got.level), json!(got.demand_bytes), json!(got.starved)), (row["level"].clone(), row["demandBytes"].clone(), row["starved"].clone()), "pressure {index}");
        assert_eq!(oracle["pressure"][index]["level"], row["level"]);
    }
    for (index, row) in vectors["backoff"].as_array().unwrap().iter().enumerate() {
        assert_eq!(json!(relief::backoff_milliseconds(row["attempt"].as_u64().unwrap())), row["milliseconds"], "backoff {index}");
        assert_eq!(oracle["backoff"][index]["milliseconds"], row["milliseconds"]);
    }
}

#[test]
fn the_ballast_is_created_whole_kept_and_given_back() {
    let _serial = serial();
    let root = scratch("ballast");
    let size = 33_554_432u64;
    assert_eq!(relief::ensure_ballast(&root, None), relief::Ballast::Skipped);
    assert_eq!(relief::ensure_ballast(&root, Some(3 * size)), relief::Ballast::Skipped);
    assert!(!relief::release_ballast(&root));
    assert_eq!(relief::ensure_ballast(&root, Some(4 * size)), relief::Ballast::Created);
    assert_eq!(std::fs::metadata(relief::ballast_path(&root)).unwrap().len(), size);
    assert_eq!(relief::ensure_ballast(&root, Some(0)), relief::Ballast::Present);
    assert!(relief::release_ballast(&root) && !relief::ballast_path(&root).exists());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir_all(&root).unwrap();
}

fn ledger_ports<'a>(free: u64, reclaimed: &std::sync::Arc<Mutex<Vec<u64>>>, cancelled: &'a dyn Fn() -> bool, said: &'a mut dyn FnMut(String)) -> ledger::Ports<'a> {
    static NO_SOFT: fn() = || ();
    let log = reclaimed.clone();
    ledger::Ports {
        measure: std::sync::Arc::new(move || Some(measure::Facts { volume_bytes: 100 * 1024 * 1024 * 1024, free_bytes: free })),
        reclaim: std::sync::Arc::new(move |bytes| { log.lock().unwrap().push(bytes); true }),
        soft: &NO_SOFT, cancelled, report: said,
    }
}

#[test]
fn the_ledger_admits_records_a_running_row_learns_from_the_release_and_drops_dead_rows() {
    let _serial = serial();
    let root = scratch("ledger");
    let classes = vec!["cargo build".to_owned()];
    let log = std::sync::Arc::new(Mutex::new(Vec::new()));
    let never = || false;
    let mut said = |_: String| ();
    let mut ports = ledger_ports(90 * 1024 * 1024 * 1024, &log, &never, &mut said);
    let lease = ledger::admit(&ledger::Admission { root: &root, classes: &classes, temperature: "warm", label: "test", language: "en", minimum_bytes: None, id: Some("one".to_owned()) }, &mut ports).expect("admitted");
    let rows = ledger::read_rows(&ledger::directory(&root));
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].id.as_str(), rows[0].state.as_str()), ("one", "running"));
    assert!(lease.image_write_uncontended());
    std::fs::write(ledger::directory(&root).join("dead.json"), r#"{"version":1,"pid":4194000,"startMs":1,"id":"dead","state":"running","reservedBytes":1,"rampMilliseconds":1,"arrivedMs":1,"admittedMs":1,"label":"x"}"#).unwrap();
    assert_eq!(ledger::read_rows(&ledger::directory(&root)).len(), 1);
    stamp(&ledger::directory(&root).join("dead.json"), 30_000);
    assert_eq!(ledger::read_rows(&ledger::directory(&root)).len(), 1);
    assert!(!ledger::directory(&root).join("dead.json").exists());
    lease.release(Some(2_000_000_000), None);
    assert!(ledger::read_rows(&ledger::directory(&root)).is_empty());
    let history = ledger::read_history(&ledger::directory(&root));
    assert_eq!(history.classes["cargo_build#warm"].len(), 1);
    assert_eq!(history.classes["cargo_build#warm"][0].bytes, 2_000_000_000);
    assert!(log.lock().unwrap().is_empty());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_full_image_reclaims_the_shortfall_then_runs_alone_and_a_cancelled_wait_leaves_no_row() {
    let _serial = serial();
    let root = scratch("ledger-full");
    let classes = vec!["cargo build".to_owned()];
    let log = std::sync::Arc::new(Mutex::new(Vec::new()));
    let never = || false;
    let lines = std::sync::Mutex::new(Vec::new());
    let mut said = |line: String| lines.lock().unwrap().push(line);
    let mut ports = ledger_ports(1024, &log, &never, &mut said);
    let lease = ledger::admit(&ledger::Admission { root: &root, classes: &classes, temperature: "cold", label: "test", language: "en", minimum_bytes: None, id: None }, &mut ports).expect("admitted alone");
    assert_eq!(log.lock().unwrap().len(), 1);
    assert!(log.lock().unwrap()[0] > 0);
    assert!(lines.lock().unwrap().iter().any(|line| line.contains("running it anyway")));
    lease.release(None, None);
    let other = std::fs::write(ledger::directory(&root).join("other.json"), format!(r#"{{"version":1,"pid":{pid},"startMs":{start},"id":"other","state":"running","reservedBytes":99999999999,"rampMilliseconds":600000,"arrivedMs":1,"admittedMs":{now},"label":"x"}}"#, pid = std::process::id(), start = semio_framework_process_identity::process_start(u64::from(std::process::id())).unwrap(), now = semio_framework_repo_cargo_lanes::now_ms()));
    other.unwrap();
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let cancelled = || cancel.load(std::sync::atomic::Ordering::SeqCst);
    let mut quiet = |_: String| cancel.store(true, std::sync::atomic::Ordering::SeqCst);
    let mut ports = ledger_ports(1024, &log, &cancelled, &mut quiet);
    let refused = ledger::admit(&ledger::Admission { root: &root, classes: &classes, temperature: "cold", label: "test", language: "en", minimum_bytes: None, id: Some("later".to_owned()) }, &mut ports);
    assert_eq!(refused.err(), Some(ledger::Refused::Cancelled));
    assert!(!ledger::directory(&root).join("later.json").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_watch_rules_answer_every_vector_and_the_python_oracle_agrees_on_seeded_states() {
    let _serial = serial();
    let vectors = fixture("watch.json");
    let mut inputs: Vec<Value> = vectors["pressure"].as_array().unwrap().iter().map(|row| row["input"].clone()).collect();
    let mut state = 20261022u32;
    let mut random = move || { state = state.wrapping_mul(1664525).wrapping_add(1013904223); state as f64 / 4294967296.0 };
    let gib = 1u64 << 30;
    for _ in 0..400 {
        let volume = 1000 + (random() * (60 * gib) as f64) as u64;
        let free = (random() * volume as f64 * if random() < 0.5 { 0.3 } else { 1.0 }) as u64;
        let launch = if random() < 0.2 { Value::Null } else { json!(2_000_000_000u64 - (random() * 1_500_000.0) as u64) };
        inputs.push(json!({"volumeBytes": volume, "freeBytes": free, "emergencyBytes": (random() * 8.0 * gib as f64) as u64, "nowMs": 2_000_000_000u64, "lastLaunchMs": launch}));
    }
    let hosts: Vec<u64> = vectors["hostNeed"].as_array().unwrap().iter().map(|row| row["hostFreeBytes"].as_u64().unwrap()).collect();
    let oracle = run_oracle("🐍️watch.py", json!({"inputs": inputs, "hosts": hosts, "relief": vectors["relief"], "plans": vectors["plan"]}));
    for (index, input) in inputs.iter().enumerate() {
        let (volume, free) = (input["volumeBytes"].as_u64().unwrap(), input["freeBytes"].as_u64().unwrap());
        let got = json!({"need": watch::need_bytes(volume, free), "decision": watch::pressure(volume, free, input["emergencyBytes"].as_u64().unwrap(), input["nowMs"].as_u64().unwrap(), input["lastLaunchMs"].as_u64())});
        assert_eq!(got, oracle["pressure"][index], "pressure {index}");
        if let Some(row) = vectors["pressure"].get(index) { assert_eq!(got["decision"], row["decision"], "{}", row["name"]); }
    }
    for (index, row) in vectors["hostNeed"].as_array().unwrap().iter().enumerate() {
        assert_eq!(json!(watch::host_need_bytes(Some(row["hostFreeBytes"].as_u64().unwrap()))), row["expect"], "{}", row["name"]);
        assert_eq!(oracle["hosts"][index], row["expect"]);
    }
    assert_eq!(watch::host_need_bytes(None), 0);
    for (index, row) in vectors["relief"].as_array().unwrap().iter().enumerate() {
        let lanes: Vec<watch::Lane> = serde_json::from_value(row["lanes"].clone()).unwrap();
        let (mut ids, mut sum) = (Vec::new(), 0);
        for lane in watch::relief_order(&lanes, row["allowOwn"].as_bool().unwrap()) { if sum >= row["needBytes"].as_u64().unwrap() { break; } ids.push(lane.id.clone()); sum += lane.bytes; }
        assert_eq!(json!(ids), row["expect"], "{}", row["name"]);
        assert_eq!(oracle["relief"][index], row["expect"]);
    }
    for (index, row) in vectors["plan"].as_array().unwrap().iter().enumerate() {
        let got = watch::plan(&serde_json::from_value(row["input"].clone()).unwrap());
        assert_eq!(json!(got), row["expect"], "{}", row["name"]);
        assert_eq!(oracle["plans"][index], row["expect"]["removeLanes"]);
    }
}

fn watch_run(free: impl Fn(u64) -> u64, collect: &mut dyn FnMut(u64) -> watch::Collected, host: Option<u64>) -> (watch::Watch, u64) {
    let clock = Cell::new(1_000_000_000u64);
    let volume = 40u64 << 30;
    let root = scratch("watch");
    let sense = || watch::Sense { volume_bytes: volume, free_bytes: free(clock.get()), image_need_bytes: 0 };
    let hosted = || host;
    let now = || clock.get();
    let mut sample = |_: u64, _: watch::Sense, _: bool| ();
    let mut shrink = || ();
    let mut pause = |milliseconds: u64| { clock.set(clock.get() + milliseconds); true };
    let superseded = || false;
    let outcome = watch::watch(&root, &mut watch::Ports { sense: &sense, host: &hosted, collect, sample: &mut sample, shrink: &mut shrink, now: &now, pause: &mut pause, superseded: &superseded });
    std::fs::remove_dir_all(&root).ok();
    (outcome, clock.get())
}

#[test]
fn the_watch_ends_quiet_stalled_or_expired_and_collects_only_below_the_floor() {
    let _serial = serial();
    let gib = 1u64 << 30;
    let mut calls = 0;
    let (quiet, _) = watch_run(|_| 30 * gib, &mut |_| { calls += 1; watch::Collected { running: false, removed: 0 } }, None);
    assert_eq!((quiet, calls), (watch::Watch::Done { reason: "quiet", rounds: 601, collections: 0, freed_bytes: 0 }, 0));
    let mut calls = 0;
    let (stalled, _) = watch_run(|_| gib, &mut |_| { calls += 1; watch::Collected { running: false, removed: 0 } }, None);
    assert!(matches!(stalled, watch::Watch::Done { reason: "stalled", collections: 10, .. }), "{stalled:?}");
    assert_eq!(calls, 10);
    let (progress, _) = watch_run(|at| if calls_gain(at) { 30 * gib } else { gib }, &mut |_| watch::Collected { running: false, removed: 1 }, None);
    assert!(matches!(progress, watch::Watch::Done { reason: "expired" | "quiet", .. }), "{progress:?}");
    let mut calls = 0;
    let (expired, _) = watch_run(|_| 8 * gib, &mut |_| { calls += 1; watch::Collected { running: false, removed: 1 } }, None);
    assert!(matches!(expired, watch::Watch::Done { reason: "expired", .. }), "{expired:?}");
    let mut calls = 0;
    let (hosted, _) = watch_run(|_| 30 * gib, &mut |_| { calls += 1; watch::Collected { running: false, removed: 0 } }, Some(5 * gib));
    assert!(matches!(hosted, watch::Watch::Done { reason: "stalled", .. }), "{hosted:?}");
    assert!(calls >= 10);
}

fn calls_gain(at: u64) -> bool { at > 1_000_000_000 + 12_000 }

#[test]
fn a_lease_is_served_over_json_lines_admits_answers_uncontended_and_records_the_release() {
    let _serial = serial();
    let root = scratch("lease");
    let schema = &SCHEMA["definitions"];
    let lines = std::sync::Mutex::new(std::collections::VecDeque::from(vec![
        json!({"type": "admit", "classes": ["cargo build"], "temperature": "cold", "label": "t", "capacityBytes": 32u64 << 30}).to_string(),
        json!({"type": "uncontended"}).to_string(),
        json!({"type": "release", "grownBytes": 123456789u64, "temperature": null}).to_string(),
    ]));
    let events = std::sync::Mutex::new(Vec::<Value>::new());
    let never = || false;
    let code = lease::serve(&root, "en", &never, &mut || lines.lock().unwrap().pop_front(), &|event| events.lock().unwrap().push(event));
    assert_eq!(code, 0);
    let events = events.into_inner().unwrap();
    let kinds: Vec<&str> = events.iter().map(|event| event["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["admitted", "uncontended", "released"]);
    assert_eq!(events[1]["value"], json!(true));
    assert!(events[0]["reservedBytes"].as_u64().unwrap() > 0);
    for event in &events { assert!(schema["LeaseEvent"]["oneOf"].as_array().unwrap().iter().any(|branch| branch["properties"]["type"]["const"] == event["type"])); }
    let history = ledger::read_history(&ledger::directory(&root));
    assert_eq!(history.classes["cargo_build#cold"][0].bytes, 123456789);
    assert!(ledger::read_rows(&ledger::directory(&root)).is_empty());
    let refused = std::sync::Mutex::new(Vec::<Value>::new());
    let mut bad = Some("{}".to_owned());
    assert_eq!(lease::serve(&root, "en", &never, &mut || bad.take(), &|event| refused.lock().unwrap().push(event)), 2);
    assert_eq!(refused.lock().unwrap()[0]["reason"], json!("cargo.native-lease-invalid-request"));
    let texts: Value = serde_json::from_str(include_str!("../../../../../⚡️caching/📖️texts/🔣️.json")).unwrap();
    for refusal in [ledger::Refused::Cancelled, ledger::Refused::Unmeasured, ledger::Refused::Full] { assert!(texts["messages"][refusal.message()]["en"].is_string() && texts["messages"][refusal.message()]["de"].is_string(), "{}", refusal.message()); }
    for key in ["cargo.native-lease-invalid-request", "cargo.native-lease-unavailable"] { assert!(texts["messages"][key]["de"].is_string()); }
    let stopped = std::sync::Mutex::new(Vec::<Value>::new());
    let mut ask = Some(json!({"type": "admit", "classes": ["cargo build"], "temperature": "cold", "label": "t", "capacityBytes": 32u64 << 30}).to_string());
    let always = || true;
    assert_eq!(lease::serve(&root, "en", &always, &mut || ask.take(), &|event| stopped.lock().unwrap().push(event)), 130);
    assert_eq!(stopped.lock().unwrap().last().unwrap(), &json!({"type": "refused", "reason": "cargo.native-lease-cancelled"}));
    std::fs::remove_dir_all(&root).unwrap();
}

fn stamp(path: &Path, age_ms: u64) {
    std::fs::OpenOptions::new().write(true).open(path).unwrap().set_modified(SystemTime::now() - Duration::from_millis(age_ms)).unwrap();
}

#[test]
fn the_admission_memos_are_retired_by_age_then_by_the_byte_bound_like_the_python_oracle() {
    let _serial = serial();
    let root = scratch("admissions");
    let shard = root.join("a").join("00");
    std::fs::create_dir_all(&shard).unwrap();
    let day = 86_400_000u64;
    let rows: Vec<(&str, u64, u64)> = vec![("old.json", 100, 8 * day), ("fresh-a.json", 4096, 1000), ("fresh-b.json", 4096, 2000), ("fresh-c.json", 4096, 3000), ("dead.tmp", 10, 2 * 3_600_000), ("live.tmp", 10, 1000)];
    for (name, bytes, age) in &rows { std::fs::write(shard.join(name), vec![b'x'; *bytes as usize]).unwrap(); stamp(&shard.join(name), *age); }
    let now = lanes::now_ms();
    let maximum = 4096 + 4096 + 512;
    let files: Vec<Value> = rows.iter().map(|(name, _, age)| { let meta = std::fs::metadata(shard.join(name)).unwrap(); use std::os::unix::fs::MetadataExt; json!({"name": name, "bytes": meta.len().max(meta.blocks() * 512), "mtimeMs": now - age}) }).collect();
    let oracle = run_oracle("🐍️apply.py", json!({"nowMs": now, "retentionMs": 7 * day, "temporaryMs": 3_600_000, "maximumBytes": maximum, "files": files}));
    let kept = apply::prune_admissions(&root, now, 7 * day, 3_600_000, maximum, &|| false);
    let mut gone: Vec<String> = rows.iter().filter(|(name, _, _)| !shard.join(name).exists()).map(|(name, _, _)| (*name).to_owned()).collect();
    let mut expected: Vec<String> = oracle.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect();
    gone.sort();
    expected.sort();
    assert_eq!(gone, expected);
    assert_eq!(kept.removed as usize, gone.len());
    assert!(kept.kept_bytes <= maximum);
    assert!(apply::prune_admissions(&scratch("none"), now, day, day, 0, &|| false) == apply::Retention::default());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_plan_removes_idle_lanes_and_incremental_sets_under_their_claims_and_never_a_held_or_live_lane() {
    let _serial = serial();
    let root = scratch("apply");
    let now = lanes::now_ms();
    let make = |id: &str, hold: Option<u64>| {
        let paths = lanes::lane_paths(&root, id).unwrap();
        std::fs::create_dir_all(paths.build.join("debug").join("incremental").join("session")).unwrap();
        std::fs::write(paths.build.join("debug").join("incremental").join("session").join("data"), vec![0u8; 3000]).unwrap();
        std::fs::write(paths.build.join("debug").join("libx.rlib"), vec![0u8; 5000]).unwrap();
        let record = lanes::LaneRecord { version: 1, id: id.to_owned(), created_ms: now - 1000, used_ms: Some(now - 100_000), hold_until_ms: hold, ..Default::default() };
        lanes::write_atomic(&paths.metadata, &serde_json::to_string(&record).unwrap()).unwrap();
        paths
    };
    let gone = make("pgone", None);
    let thinned = make("pthin", None);
    let held = make("pheld", Some(now + 3_600_000));
    let listed = apply::list_lanes(&root, now);
    assert_eq!(listed.iter().map(|lane| lane.id.as_str()).collect::<Vec<_>>(), ["pgone", "pheld", "pthin"]);
    let thin = listed.iter().find(|lane| lane.id == "pthin").unwrap();
    assert_eq!((thin.bytes >= 8000, thin.incremental_bytes >= 3000, thin.live, thin.held), (true, true, false, false));
    assert!(listed.iter().find(|lane| lane.id == "pheld").unwrap().held);
    let plan = watch::Plan { remove_lanes: vec!["pgone".to_owned(), "pheld".to_owned()], remove_incremental: vec!["pthin".to_owned()] };
    let done = apply::apply(&root, &plan, now, &|| false, &|_, _| ());
    assert_eq!(done, apply::Applied { lanes: 1, incremental: 1 });
    assert!(!gone.base.exists() && held.base.exists());
    assert!(thinned.base.exists() && !thinned.build.join("debug").join("incremental").exists() && thinned.build.join("debug").join("libx.rlib").exists());
    let log = std::fs::read_to_string(root.join("y").join("evictions.jsonl")).unwrap();
    let row: Value = serde_json::from_str(log.lines().next().unwrap()).unwrap();
    assert_eq!((row["lanes"].as_u64(), row["incremental"].as_u64()), (Some(1), Some(1)));
    assert_eq!(apply::apply(&root, &watch::Plan { remove_lanes: vec!["pthin".to_owned()], remove_incremental: vec![] }, now, &|| true, &|_, _| ()), apply::Applied::default());
    std::fs::remove_dir_all(&root).unwrap();
}

fn sweep_scene(name: &str) -> (PathBuf, u64, lanes::LanePaths, lanes::LanePaths, PathBuf, PathBuf) {
    let root = scratch(name);
    let now = lanes::now_ms();
    let day = 86_400_000;
    let make = |id: &str, used: u64| {
        let paths = lanes::lane_paths(&root, id).unwrap();
        std::fs::create_dir_all(&paths.build).unwrap();
        std::fs::write(paths.build.join("libx.rlib"), vec![0u8; 4000]).unwrap();
        let record = lanes::LaneRecord { version: 1, id: id.to_owned(), created_ms: now - 3 * day, used_ms: Some(used), ..Default::default() };
        lanes::write_atomic(&paths.metadata, &serde_json::to_string(&record).unwrap()).unwrap();
        paths
    };
    let (old, young) = (make("pidle", now - 2 * day), make("pyoung", now - 1000));
    let memos = root.join("a").join("00");
    std::fs::create_dir_all(&memos).unwrap();
    let (stale, fresh) = (memos.join("old.json"), memos.join("new.json"));
    std::fs::write(&stale, b"{}").unwrap();
    std::fs::write(&fresh, b"{}").unwrap();
    std::fs::OpenOptions::new().write(true).open(&stale).unwrap().set_modified(SystemTime::now() - Duration::from_millis(8 * day)).unwrap();
    (root, now, old, young, stale, fresh)
}

#[test]
fn a_sweep_under_pressure_plans_the_idle_lanes_without_removing_then_removes_them_and_the_old_admission_memos() {
    let _serial = serial();
    let (root, now, old, young, stale, fresh) = sweep_scene("sweep-full");
    let full = Some((measure::Facts { volume_bytes: 1 << 36, free_bytes: 1 << 30 }, None));
    let planned = apply::sweep_measured(&root, 1 << 36, full, 0, now, true, &|| false, &|_, _| ());
    assert_eq!((planned.plan.remove_lanes.clone(), planned.lanes), (vec!["pidle".to_owned(), "pyoung".to_owned()], 2), "a nearly full volume removes every idle lane, the idle one first");
    assert!(old.base.exists() && young.base.exists() && stale.exists(), "a dry run removes nothing");
    let done = apply::sweep_measured(&root, 1 << 36, full, 0, now, false, &|| false, &|_, _| ());
    assert_eq!((done.applied.lanes, done.admissions.removed), (2, 1));
    assert!(!old.base.exists() && !young.base.exists() && !stale.exists() && fresh.exists());
    assert!(render_sweep(&done, false, "en").contains("2 lane"));
    assert!(render_sweep(&planned, true, "de").contains("würde"));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_sweep_on_a_roomy_volume_keeps_the_retained_lanes_and_still_retires_the_old_admission_memos() {
    let _serial = serial();
    let (root, now, old, young, stale, fresh) = sweep_scene("sweep-roomy");
    let roomy = Some((measure::Facts { volume_bytes: 1 << 36, free_bytes: 1 << 35 }, None));
    let planned = apply::sweep_measured(&root, 1 << 36, roomy, 0, now, true, &|| false, &|_, _| ());
    assert_eq!((planned.plan.remove_lanes.clone(), planned.lanes), (Vec::<String>::new(), 2), "without pressure the lanes inside their retention stay");
    let done = apply::sweep_measured(&root, 1 << 36, roomy, 0, now, false, &|| false, &|_, _| ());
    assert_eq!((done.applied.lanes, done.admissions.removed), (0, 1));
    assert!(old.base.exists() && young.base.exists() && !stale.exists() && fresh.exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn serving_a_watch_ends_cancelled_and_says_so_in_both_languages_and_a_second_watcher_finds_the_claim_taken() {
    let root = scratch("serve-watch");
    let lines = std::sync::Mutex::new(Vec::<String>::new());
    let report = |line: &str| lines.lock().unwrap().push(line.to_owned());
    let held = lanes::try_claim(&root.join(policy()["headroom"]["locksDirectory"].as_str().unwrap()), "watch", None).expect("claim");
    assert_eq!(watch::serve(&root, 0, "en", &|| false, &report), watch::Watch::Running);
    held.release();
    let outcome = watch::serve(&root, 0, "de", &|| true, &report);
    assert!(matches!(outcome, watch::Watch::Done { reason: "cancelled", .. }), "{outcome:?}");
    let said = lines.lock().unwrap().clone();
    assert_eq!(said[0], say("watchRunning", "en", &[("area", area().to_owned())]));
    assert!(said[1].starts_with("[repo cache] cargo-unit-hashes: Überwachung beendet (cancelled)"), "{said:?}");
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn pruning_the_entry_index_agrees_with_the_python_oracle_and_removes_lost_dead_and_empty_things() {
    let vectors = fixture("prune.json");
    let oracle = run_oracle("🐍️prune.py", vectors.clone());
    let cas = scratch("prune-cas");
    for (row, expect) in vectors["cases"].as_array().unwrap().iter().zip(oracle.as_array().unwrap()) {
        for digest in row["present"].as_array().unwrap() { let store = semio_framework_repo_cas_reclaim::Store::new(&cas); let path = store.object_path(digest.as_str().unwrap()); std::fs::create_dir_all(path.parent().unwrap()).unwrap(); std::fs::write(path, b"x").unwrap(); }
        let store = semio_framework_repo_cas_reclaim::Store::new(&cas);
        let got = prune::references(&row["entry"]).is_none_or(|digests| prune::lost(&store, &digests));
        assert_eq!(json!(got), *expect, "{}", row["name"]);
        std::fs::remove_dir_all(&cas).ok();
    }
    let root = scratch("prune-root");
    let store = semio_framework_repo_cas_reclaim::Store::new(&cas);
    let kept = "a".repeat(64);
    let object = store.object_path(&kept); std::fs::create_dir_all(object.parent().unwrap()).unwrap(); std::fs::write(object, b"x").unwrap();
    let directory = root.join("e").join("ab").join("key1"); std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("1.json"), json!({"outputs": [{"sha256": kept}]}).to_string()).unwrap();
    std::fs::write(directory.join("2.json"), json!({"outputs": [{"sha256": "b".repeat(64)}]}).to_string()).unwrap();
    std::fs::write(directory.join("3.json"), "not json").unwrap();
    let emptied = root.join("r").join("cd").join("key2"); std::fs::create_dir_all(&emptied).unwrap();
    std::fs::write(emptied.join("0.tmp"), "x").unwrap();
    let later = lanes::now_ms() + 2 * 3_600_000;
    let pruned = prune::entries(&root, &store, later);
    assert_eq!(pruned, prune::Pruned { entries: 2, temporary: 1 });
    assert!(directory.join("1.json").exists() && !directory.join("2.json").exists() && !directory.join("3.json").exists());
    assert!(!emptied.exists(), "an emptied entry directory goes");
    std::fs::remove_dir_all(&root).ok();
    std::fs::remove_dir_all(&cas).ok();
}

#[test]
fn the_bound_of_live_entries_agrees_with_the_python_oracle() {
    let vectors = fixture("retire.json");
    let oracle = run_oracle("🐍️retire.py", vectors.clone());
    for (case, expect) in vectors["cases"].as_array().unwrap().iter().zip(oracle.as_array().unwrap()) {
        let live: Vec<(String, u64)> = case["live"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1].as_u64().unwrap())).collect();
        let (aged, surplus) = retire::bounded(&live, case["now"].as_u64().unwrap(), case["maxKeys"].as_u64().unwrap() as usize, case["maxAge"].as_u64().unwrap());
        assert_eq!(json!({"aged": aged, "surplus": surplus}), *expect, "{case}");
    }
}

#[test]
fn session_pins_answer_every_shared_vector_the_python_oracle_agrees_and_the_policy_equals_the_vectors() {
    let vectors = fixture("pins.json");
    for (name, key) in [("pinKeyCharacters", "pinKeyCharacters"), ("pinMaximumFileBytes", "pinMaximumFileBytes"), ("pinTtlMilliseconds", "pinTtlMilliseconds")] {
        assert_eq!(vectors["policy"][name].as_u64(), Some(number_of("retire", key)), "{name}");
    }
    let oracle = run_oracle("🐍️pins.py", vectors.clone());
    for (index, case) in vectors["cases"].as_array().unwrap().iter().enumerate() {
        let now = case["now"].as_u64().unwrap();
        let files: Vec<retire::PinFile> = case["files"].as_array().unwrap().iter().map(|file| {
            let body = file["body"].as_str().unwrap().to_owned();
            retire::PinFile { name: file["name"].as_str().unwrap().to_owned(), modified_ms: now - file["ageMs"].as_u64().unwrap(), size: body.len() as u64 + file["padBytes"].as_u64().unwrap_or(0), body }
        }).collect();
        let keys: Vec<String> = retire::pinned_keys(&files, now).into_iter().collect();
        assert_eq!(json!(keys), case["expected"], "{}", case["name"]);
        assert_eq!(oracle[index], case["expected"], "oracle {}", case["name"]);
    }
}

fn number_of(group: &str, name: &str) -> u64 { policy()[group][name].as_u64().expect("policy number") }

#[test]
fn a_retirement_pass_never_removes_an_entry_a_live_session_pinned() {
    let (root, workspace, cas) = (scratch("pins-root"), scratch("pins-tree"), scratch("pins-cas"));
    std::fs::create_dir_all(workspace.join("src")).unwrap();
    std::fs::write(workspace.join("src/gone.rs"), "fn gone() {}").unwrap();
    let store = semio_framework_repo_cas_reclaim::Store::new(&cas);
    let now = lanes::now_ms();
    let stale = |key: &str, object: char| {
        let directory = root.join("e").join(&key[..2]).join(key);
        std::fs::create_dir_all(&directory).unwrap();
        let digest = object.to_string().repeat(64);
        let path = store.object_path(&digest); std::fs::create_dir_all(path.parent().unwrap()).unwrap(); std::fs::write(&path, b"x").unwrap();
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 86_400)).unwrap();
        let entry = json!({"createdMs": now - 10_000_000, "outputs": [{"sha256": digest}], "retention": {"version": 2, "kind": "rust-unit", "toolchain": "t", "sources": [{"path": "src/gone.rs", "sha256": "0".repeat(64)}], "externs": []}});
        std::fs::write(directory.join("000000000000001-aaaaaa.json"), entry.to_string()).unwrap();
        directory
    };
    let (held, free) = (stale(&"a".repeat(64), 'a'), stale(&"b".repeat(64), 'b'));
    std::fs::create_dir_all(root.join("i")).unwrap();
    std::fs::write(root.join("i/session.jsonl"), format!("{}\n", "a".repeat(64))).unwrap();
    let skipped = Cell::new(0u64);
    let note = |count: u64| skipped.set(skipped.get() + count);
    let options = |mode: &'static str| retire::Options { cut_base: None, workspace: &workspace, store: &store, now_ms: now, mode, cancelled: &|| false, skipped: &note };
    let planned = retire::retire(&root, &options("dry-run"));
    assert_eq!((planned.would_remove, planned.pinned), (1, 1), "{planned:?}");
    let done = retire::retire(&root, &options("enforce"));
    assert_eq!((done.removed_keys, done.pinned), (1, 1), "{done:?}");
    assert!(held.exists() && !free.exists(), "the pinned entry stays, the unpinned stale one goes");
    assert!(store.object_path(&"a".repeat(64)).exists() && !store.object_path(&"b".repeat(64)).exists(), "the objects of a pinned entry stay with it, the reclaim takes only the objects of removed entries");
    for path in [&root, &workspace, &cas] { std::fs::remove_dir_all(path).ok(); }
}

#[test]
fn a_retirement_pass_removes_the_stale_entry_only_in_enforce_mode_and_keeps_live_and_undeclared_ones() {
    let (root, workspace, cas) = (scratch("retire-root"), scratch("retire-tree"), scratch("retire-cas"));
    std::fs::create_dir_all(workspace.join("src")).unwrap();
    std::fs::write(workspace.join("src/a.rs"), "fn a() {}").unwrap();
    let sha = semio_framework_repo_remote_cache_staleness::Tree::open(&workspace, None).digest("src/a.rs").expect("digest");
    let store = semio_framework_repo_cas_reclaim::Store::new(&cas);
    let now = lanes::now_ms();
    let write = |name: &str, source: Option<&str>, object: char| {
        let directory = root.join("e").join("ab").join(name);
        std::fs::create_dir_all(&directory).unwrap();
        let digest = object.to_string().repeat(64);
        let path = store.object_path(&digest); std::fs::create_dir_all(path.parent().unwrap()).unwrap(); std::fs::write(path, b"x").unwrap();
        let mut entry = json!({"createdMs": now - 10_000_000, "outputs": [{"sha256": digest}]});
        if let Some(source) = source { entry["retention"] = json!({"version": 2, "kind": "rust-unit", "toolchain": "t", "sources": [{"path": "src/a.rs", "sha256": source}], "externs": []}); }
        std::fs::write(directory.join("000000000000001-aaaaaa.json"), entry.to_string()).unwrap();
        directory
    };
    let (live, stale, plain) = (write("live", Some(&sha), 'a'), write("stale", Some(&"0".repeat(64)), 'b'), write("plain", None, 'c'));
    let skipped = Cell::new(0u64);
    let note = |count: u64| skipped.set(skipped.get() + count);
    let options = |mode: &'static str| retire::Options { cut_base: None, workspace: &workspace, store: &store, now_ms: now, mode, cancelled: &|| false, skipped: &note };
    let planned = retire::retire(&root, &options("dry-run"));
    assert_eq!((planned.scanned, planned.would_remove, planned.removed_keys, planned.stale.get("edited").copied()), (3, 1, 0, Some(1)), "{planned:?}");
    assert!(stale.exists());
    let done = retire::retire(&root, &options("enforce"));
    assert_eq!((done.removed_keys, done.removed.clone()), (1, vec!["e/ab/stale".to_owned()]), "{done:?}");
    assert!(live.exists() && plain.exists() && !stale.exists());
    assert!(retire::line(&done, "en", "now").contains("retired 1 of 3 entries (1 stale"));
    assert_eq!(retire::retire(&root, &options("off")).scanned, 0);
    for path in [&root, &workspace, &cas] { std::fs::remove_dir_all(path).ok(); }
}

/// 🧱️ Builds the lanes of a corpus case: `live` lanes are held by this process, `restart` lanes carry a hold, every lane has its age and `bytes` of content.
fn corpus_lanes(root: &Path, now: u64, lanes: &[Value], hour: u64, bytes: usize) -> Vec<lanes::Entered> {
    let mut held = Vec::new();
    for lane in lanes {
        let (id, kind, age) = (lane["id"].as_str().unwrap(), lane["kind"].as_str().unwrap(), lane["ageHours"].as_u64().unwrap());
        let entered = lanes::enter_lane(root, id, None, Some(&["a".to_owned()]), None, None).unwrap();
        std::fs::write(entered.paths.base.join("blob"), vec![0u8; bytes]).unwrap();
        let mut record = lanes::read_lane(root, id).unwrap();
        record.used_ms = Some(now - age * hour);
        record.hold_until_ms = (kind == "restart").then_some(now + hour);
        lanes::write_atomic(&entered.paths.metadata, &serde_json::to_string(&record).unwrap()).unwrap();
        if kind == "live" { held.push(entered); } else { entered.release(); }
    }
    held
}

fn removed_ids(root: &Path, now: u64, free: u64, host: Option<u64>, demand: u64) -> Vec<String> {
    let mut ids = apply::sweep_measured(root, 1 << 44, Some((measure::Facts { volume_bytes: 10_000_000_000_000, free_bytes: free }, host)), demand, now, true, &|| false, &|_, _| ()).plan.remove_lanes;
    ids.sort();
    ids
}

#[test]
fn an_image_need_removes_idle_lanes_oldest_first_for_the_larger_of_need_and_demand_and_keeps_live_and_held_lanes() {
    let _serial = serial();
    let corpus = fixture("image-need.json");
    let (hour, bytes) = (corpus["hour"].as_u64().unwrap(), corpus["laneBytes"].as_u64().unwrap() as usize);
    for row in corpus["cases"].as_array().unwrap() {
        let root = scratch("image-need");
        let now = lanes::now_ms();
        let held = corpus_lanes(&root, now, row["lanes"].as_array().unwrap(), hour, bytes);
        let demand = row["imageNeedBytes"].as_u64().unwrap().max(row["demandBytes"].as_u64().unwrap());
        let mut expected: Vec<String> = row["expect"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        expected.sort();
        assert_eq!(removed_ids(&root, now, 10_000_000_000_000, None, demand), expected, "{}", row["name"]);
        for lane in held { lane.release(); }
        std::fs::remove_dir_all(&root).unwrap();
    }
}

#[test]
fn a_host_volume_under_its_mark_removes_recent_idle_lanes_and_above_it_keeps_them_while_a_hold_always_stays() {
    let _serial = serial();
    let corpus = fixture("host-relief.json");
    let rows = corpus["hostNeed"].as_array().unwrap();
    for (row, expected) in [(&rows[0], vec!["pa", "pb", "pc"]), (&rows[5], vec![])] {
        let root = scratch("host-flight");
        let (now, hour) = (lanes::now_ms(), 3_600_000);
        let scene: Vec<Value> = [("pa", "idle", 10), ("pb", "idle", 8), ("pc", "idle", 6), ("pd", "restart", 9)].iter().map(|(id, kind, age)| json!({"id": id, "kind": kind, "ageHours": age})).collect();
        let held = corpus_lanes(&root, now, &scene, hour, 100);
        let host = row["hostFreeBytes"].as_u64().unwrap();
        assert_eq!(removed_ids(&root, now, 10_000_000_000_000, Some(host), 0), expected, "host free {host}");
        for lane in held { lane.release(); }
        std::fs::remove_dir_all(&root).unwrap();
    }
}

#[test]
fn lease_command_is_disjoint_from_collection() {
    assert!(lease::asked(&["cache".into(), "cargo-unit-hashes-lease".into()]));
    assert!(!lease::asked(&["cache".into(), "gc".into(), "--lease".into()]));
    for row in fixture("lease-route.json")["cases"].as_array().unwrap() {
        let args: Vec<String> = row["args"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let actual = match parse(&args) { None => "unclaimed", Some(Err(())) => "refuse", Some(Ok(request)) if request.lease => "lease", Some(Ok(_)) => "collect" };
        assert_eq!(actual, row["route"].as_str().unwrap(), "{row}");
    }
}


/// 🧪 A lane profile above its incremental budget loses its oldest sessions first, never a held or a young one, and the Python oracle agrees with the planner on every vector.
#[test]
fn the_session_cap_frees_the_oldest_first_and_the_python_oracle_agrees() {
    let _serial = serial();
    let gib = 1u64 << 30;
    let row = |name: &str, age_min: u64, bytes: u64, held: bool| json!({"name": name, "usedMs": 1_000_000_000u64 - age_min * 60_000, "bytes": bytes, "held": held});
    let cases = vec![
        (json!([row("a", 30, 3 * gib, false), row("b", 20, 3 * gib, false), row("c", 15, 3 * gib, false)]), vec!["a", "b"]),
        (json!([row("a", 30, 3 * gib, true), row("b", 20, 3 * gib, false), row("c", 2, 3 * gib, false)]), vec!["b"]),
        (json!([row("a", 30, gib, false), row("b", 20, gib, false)]), vec![]),
        (json!([row("a", 2, 5 * gib, false)]), vec![]),
    ];
    let script = "import json,sys\nout=[]\nfor rows in json.load(sys.stdin):\n    total=sum(r['bytes'] for r in rows);gone=[]\n    for r in sorted(rows,key=lambda r:(r['usedMs'],r['name'])):\n        if total<=4<<30:break\n        if r['held'] or 1000000000-r['usedMs']<600000:continue\n        total-=r['bytes'];gone.append(r['name'])\n    out.append(gone)\nprint(json.dumps(out))";
    let mut child = Command::new("python3").args(["-I", "-c", script]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(json!(cases.iter().map(|case| case.0.clone()).collect::<Vec<_>>()).to_string().as_bytes()).unwrap();
    let oracle: Value = serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap();
    for (index, (rows, expect)) in cases.iter().enumerate() {
        let rows: Vec<CapRow> = serde_json::from_value(rows.clone()).unwrap();
        let plan = plan_session_cap(&rows, 1_000_000_000, number("supersededSessionIdleMilliseconds"), number("incrementalProfileBudgetBytes"));
        assert_eq!(&plan, expect, "case {index}");
        assert_eq!(json!(plan), oracle[index], "oracle case {index}");
    }
}

/// ✂️ The shared vectors of the TypeScript cut retention (`cut-retention.json`, minus the key budget scenario that the TypeScript test sets per call; the scenario whose entry claims a late creation is checked on the cut alone, because the Rust pass keeps a freshly stored entry for its grace) decide the Rust retire pass alike: only a valid, unexpired and well-sized cut retains its dependency graph.
#[test]
fn only_valid_unexpired_source_cuts_retain_their_dependency_graph_like_the_typescript_pass() {
    let cases: Value = serde_json::from_str(include_str!("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🧪️tests/cut-retention.json")).unwrap();
    let sha = |text: &str| semio_framework_hash::sha256_hex(text.as_bytes());
    for case in cases.as_array().unwrap().iter().filter(|case| case["maximumKeys"].as_u64() != Some(0)) {
        let (workspace, base, cache, cas) = (scratch("cut-tree"), scratch("cut-base"), scratch("cut-cache"), scratch("cut-cas"));
        let store = semio_framework_repo_cas_reclaim::Store::new(&cas);
        let (ledger, age) = ("cut ledger", case["age"].as_u64().unwrap());
        let digest = sha(ledger);
        let root = base.join(&digest[..12]);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(workspace.join("source"), "changed").unwrap();
        std::fs::write(root.join("source"), "cut").unwrap();
        std::fs::write(root.join(".snapshot.rows"), ledger).unwrap();
        let receipt = if case["oversized"].as_bool() == Some(true) { "x".repeat(65537) } else { json!({"version": 1, "origin": workspace.to_string_lossy(), "digest": if case["valid"].as_bool().unwrap() { digest.clone() } else { sha("other") }, "files": 1, "links": 0, "bytes": 3}).to_string() };
        std::fs::write(root.join(".snapshot.json"), receipt).unwrap();
        let created = if case["claimed"].as_bool() == Some(true) { 1 + age } else { 1 };
        for name in ["root", "dependency", "unrelated"] {
            let key = sha(name);
            let directory = cache.join("e").join(&key[..2]).join(&key);
            std::fs::create_dir_all(&directory).unwrap();
            let is_root = name == "root";
            let mut entry = json!({"key": key, "createdMs": created, "retention": {"version": 2, "kind": "rust-unit", "self": key, "toolchain": sha("tool"), "sources": if is_root { json!([{"path": "source", "sha256": sha("cut")}]) } else { json!([]) }, "externs": [], "units": if is_root { json!([sha("dependency")]) } else { json!([]) }}, "outputs": []});
            if is_root { entry["cut"] = json!({"root": root.to_string_lossy(), "digest": digest, "publishedMs": 1}); }
            std::fs::write(directory.join("entry.json"), entry.to_string()).unwrap();
        }
        if case["claimed"].as_bool() == Some(true) {
            let cut = retire::cut::Cut { root: root.clone(), digest: digest.clone(), published_ms: 1 };
            assert!(!retire::cut::valid(&base, &workspace.to_string_lossy(), &cut, 1 + age), "{}", case["name"]);
            for path in [&workspace, &base, &cache, &cas] { std::fs::remove_dir_all(path).ok(); }
            continue;
        }
        let note = |_: u64| ();
        retire::retire(&cache, &retire::Options { cut_base: Some(&base), workspace: &workspace, store: &store, now_ms: 1 + age, mode: "enforce", cancelled: &|| false, skipped: &note });
        let mut remaining: Vec<&str> = ["root", "dependency", "unrelated"].into_iter().filter(|name| { let key = sha(name); cache.join("e").join(&key[..2]).join(&key).exists() }).collect();
        remaining.sort();
        assert_eq!(remaining, case["remaining"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>(), "{}", case["name"]);
        for path in [&workspace, &base, &cache, &cas] { std::fs::remove_dir_all(path).ok(); }
    }
}


#[test]
fn a_fresh_recorded_size_is_reused_without_walking_the_lane_and_a_stale_one_is_measured_again() {
    let _serial = serial();
    let root = scratch("fresh-size");
    let now = lanes::now_ms();
    let fresh = policy()["apply"]["measureFreshMilliseconds"].as_u64().unwrap();
    let paths = lanes::lane_paths(&root, "pfresh").unwrap();
    std::fs::create_dir_all(paths.build.join("debug")).unwrap();
    std::fs::write(paths.build.join("debug").join("libx.rlib"), vec![0u8; 5000]).unwrap();
    let record = lanes::LaneRecord { version: 1, id: "pfresh".to_owned(), created_ms: now - 1000, used_ms: Some(now - 100_000), ..Default::default() };
    lanes::write_atomic(&paths.metadata, &serde_json::to_string(&record).unwrap()).unwrap();
    let first = apply::list_lanes(&root, now).remove(0).bytes;
    assert!(first >= 5000);
    std::fs::write(paths.build.join("debug").join("liby.rlib"), vec![0u8; 100_000]).unwrap();
    assert_eq!(apply::list_lanes(&root, now + fresh - 1).remove(0).bytes, first);
    assert!(apply::list_lanes(&root, now + fresh + 1).remove(0).bytes >= first + 100_000);
    std::fs::remove_dir_all(&root).unwrap();
}

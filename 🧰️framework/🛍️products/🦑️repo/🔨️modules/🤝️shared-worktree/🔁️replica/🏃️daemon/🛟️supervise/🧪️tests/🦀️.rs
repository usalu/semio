//! 🧪️ The supervision over scratch machines: a new executable is checked and restarted for, a refused one never, the running code is sealed and published, and the entry directory keeps its state and its boot program.

use super::*;
use std::{sync::Mutex, time::UNIX_EPOCH};

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-supervise-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn fast() -> Config {
    let mut rule = Rule::standard();
    (rule.stable, rule.jitter_span, rule.minimum_uptime, rule.busy_cap) = (30, 0, 0, 100);
    Config { entry: None, restart: true, rule, timing: Timing { heartbeat: 10, self_check: 2000, retry: 60_000, seal_after: u64::MAX, publish_after: u64::MAX, share_after: u64::MAX, share_every: u64::MAX, code_stale: 0, entry_first: u64::MAX, entry_every: u64::MAX, health: 100, code_keep: 4, native_after: u64::MAX, native_every: u64::MAX }, runtime: None, exe: None }
}

fn program(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap(); }
}

const STEP_MILLISECONDS: u64 = 5;

/// 🧭️ Ticks `supervision` for at most `milliseconds / 5` steps and stops once `stop` holds: the bound is a count of steps, so a loaded host is given the time it needs; `clock` tells each tick the time of its step.
fn drive_with(supervision: &mut Supervision, milliseconds: u64, busy: bool, stop: impl Fn(&Supervision) -> bool, clock: impl Fn(u64) -> u64) -> (Vec<Value>, u64) {
    let mut notices = Vec::new();
    let mut step = 0u64;
    while step < milliseconds / STEP_MILLISECONDS && !stop(supervision) {
        supervision.tick(clock(step), true, Retirement::None, busy, &mut |line| notices.push(line));
        step += 1;
        thread::sleep(Duration::from_millis(STEP_MILLISECONDS));
    }
    (notices, step * STEP_MILLISECONDS)
}

fn drive(supervision: &mut Supervision, milliseconds: u64, busy: bool, stop: impl Fn(&Supervision) -> bool) -> Vec<Value> { drive_with(supervision, milliseconds, busy, stop, |_| now()).0 }

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 }

fn digest_probe(shared: Arc<Mutex<String>>) -> Probe { Arc::new(move || shared.lock().unwrap().clone()) }

#[cfg(unix)]
#[test]
fn new_code_that_passes_its_self_check_restarts_the_daemon_and_the_state_file_says_so() {
    let root = scratch("restart");
    let (exe, entry) = (root.join("repo"), root.join("entry"));
    program(&exe, "echo '{\"ok\":true}'");
    let running = "a".repeat(64);
    let shared = Arc::new(Mutex::new(running.clone()));
    let mut supervision = Supervision::open(Config { exe: Some(exe.clone()), entry: Some(entry.clone()), ..fast() }, &root, &root.join("store"), "g1-m01", "g1", &running, digest_probe(shared.clone()), now());
    assert_eq!(entry::read_state(&entry).unwrap()["phase"], "running");
    drive(&mut supervision, 200, false, |_| false);
    assert!(!supervision.restarting());
    *shared.lock().unwrap() = "b".repeat(64);
    program(&exe, "echo '{\"ok\":true}' # changed");
    let notices = drive(&mut supervision, 10_000, false, Supervision::restarting);
    assert!(supervision.restarting(), "{notices:?}");
    assert!(notices.iter().any(|line| line["en"].as_str().is_some_and(|text| text.starts_with("New code bbbbbbbbbbbb is being checked"))));
    supervision.close(now());
    let state = entry::read_state(&entry).unwrap();
    assert_eq!((state["phase"].as_str(), state["attempts"][0]["outcome"].as_str()), (Some("starting"), Some("graceful reload")));
}

#[cfg(unix)]
#[test]
fn new_code_that_fails_its_self_check_is_refused_and_never_restarted() {
    let root = scratch("refuse");
    let exe = root.join("repo");
    program(&exe, "echo '{\"ok\":true}'");
    let running = "a".repeat(64);
    let shared = Arc::new(Mutex::new(running.clone()));
    let mut supervision = Supervision::open(Config { exe: Some(exe.clone()), ..fast() }, &root, &root.join("store"), "g1-m01", "g1", &running, digest_probe(shared.clone()), now());
    *shared.lock().unwrap() = "c".repeat(64);
    program(&exe, "exit 3");
    let notices = drive(&mut supervision, 1500, false, Supervision::restarting);
    assert!(!supervision.restarting());
    assert!(notices.iter().any(|line| line["event"] == "error" && line["en"].as_str().is_some_and(|text| text.contains("was refused: self-check failed"))), "{notices:?}");
}

#[cfg(unix)]
#[test]
fn a_busy_daemon_waits_for_the_cap_and_the_switch_off_keeps_the_running_code() {
    let root = scratch("busy");
    let exe = root.join("repo");
    program(&exe, "echo '{\"ok\":true}'");
    let running = "a".repeat(64);
    let shared = Arc::new(Mutex::new(running.clone()));
    let mut supervision = Supervision::open(Config { exe: Some(exe.clone()), ..fast() }, &root, &root.join("store"), "g1-m01", "g1", &running, digest_probe(shared.clone()), now());
    *shared.lock().unwrap() = "d".repeat(64);
    program(&exe, "echo '{\"ok\":true}' # d");
    let begin = now();
    let (_, passed) = drive_with(&mut supervision, 10_000, true, Supervision::restarting, |step| begin + step * STEP_MILLISECONDS);
    assert!(supervision.restarting() && passed >= 100, "a busy supervision restarts only after {passed} ms of its own clock");
    let mut off = Supervision::open(Config { exe: Some(exe), restart: false, ..fast() }, &root, &root.join("store"), "g1-m01", "g1", &running, digest_probe(shared), now());
    drive(&mut off, 500, false, Supervision::restarting);
    assert!(!off.restarting());
}

#[test]
fn the_running_code_is_sealed_then_published_and_pruned_in_the_store() {
    let (root, store) = (scratch("seal"), scratch("seal-store"));
    let entry = scratch("seal-entry");
    let exe = semio_framework_replica_native::binary(&entry);
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    fs::write(&exe, "binary").unwrap();
    let running = "e".repeat(64);
    let config = Config { exe: Some(exe), entry: Some(entry), restart: false, timing: Timing { seal_after: 0, publish_after: 0, ..fast().timing }, ..fast() };
    let mut supervision = Supervision::open(config, &root, &store, "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), now());
    let notices = drive(&mut supervision, 10_000, false, |_| code::list_store(&store).len() == 1);
    assert_eq!(code::list(&root).iter().map(|snapshot| snapshot.digest.clone()).collect::<Vec<_>>(), [running.clone()], "{notices:?}");
    drive(&mut supervision, 500, false, |_| false);
    assert_eq!(History::read(&root).runs.iter().map(|(digest, _)| digest.clone()).collect::<Vec<_>>(), [running.clone()]);
    assert!(notices.iter().any(|line| line["en"].as_str().is_some_and(|text| text.contains("is sealed as a fallback"))));
    assert_eq!(code::verify(&code::store_directory(&store).join(&running)), None);
    assert!(semio_framework_replica_native::offered(&store, &running).is_some());
}

fn module(root: &Path, source: &str) {
    let directory = module_directory(root).join("🔁️replica");
    fs::create_dir_all(directory.join("🥾️entry")).unwrap();
    fs::write(directory.join("🟦️.ts"), format!("{source}\nexport const boot = () => import(\"./🥾️entry/🟨️.mjs\");\n")).unwrap();
    fs::write(directory.join("🥾️entry").join("🟨️.mjs"), "export const boot = 1;").unwrap();
    for name in seal_companions() {
        let file = name.split('/').fold(module_directory(root), |base, part| base.join(part));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "# companion\n").unwrap();
    }
}

#[test]
fn the_code_of_the_worktree_is_shared_as_a_snapshot_of_the_store_only_when_none_is_young_and_the_copy_is_intact() {
    let (root, store) = (scratch("share"), scratch("share-store"));
    assert_eq!(share_code(&root, &store, "g1-m01", &"0".repeat(64), 4, 1000, now()), Ok(None), "a worktree without the module shares nothing");
    module(&root, "export const x = 1;");
    let first = share_code(&root, &store, "g1-m01", &"0".repeat(64), 4, 1000, now()).unwrap().expect("published");
    assert_eq!(first, source::code_digest(&module_directory(&root)).unwrap());
    assert_eq!(code::verify(&code::store_directory(&store).join(&first)), None);
    let seal: Value = serde_json::from_str(&fs::read_to_string(code::store_directory(&store).join(&first).join("sealed.json")).unwrap()).unwrap();
    let paths: Vec<&str> = seal["files"].as_array().unwrap().iter().filter_map(|file| file["path"].as_str()).collect();
    assert!(paths.contains(&format!("{MODULE}/🔁️replica/🟦️.ts").as_str()) && paths.contains(&format!("{MODULE}/🔁️replica/🥾️entry/🟨️.mjs").as_str()), "{paths:?}");
    for name in seal_companions() { assert!(paths.contains(&format!("{MODULE}/{name}").as_str()), "{name} is sealed: {paths:?}"); }
    assert_eq!(seal["moduleRoot"], MODULE);
    module(&root, "export const x = 2;");
    assert_eq!(share_code(&root, &store, "g1-m01", &"0".repeat(64), 4, 3_600_000, now()), Ok(None), "a young snapshot of the store keeps the tree from publishing again");
    let second = share_code(&root, &store, "g1-m01", &"0".repeat(64), 4, 0, now()).unwrap().expect("published");
    assert_ne!(first, second);
    assert_eq!(share_code(&root, &store, "g1-m01", &"0".repeat(64), 4, 0, now()), Ok(None), "a digest the store holds is not published twice");
    assert_eq!(code::list_store(&store).len(), 2);
}

#[test]
fn a_healthy_installed_daemon_shares_the_code_of_its_worktree_on_its_own_timer() {
    let (root, store, entry) = (scratch("share-tick"), scratch("share-tick-store"), scratch("share-tick-entry"));
    module(&root, "export const x = 1;");
    let exe = semio_framework_replica_native::binary(&entry);
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    fs::write(&exe, "binary").unwrap();
    let running = "c".repeat(64);
    let config = Config { exe: Some(exe), entry: Some(entry), restart: false, timing: Timing { share_after: 0, share_every: 60_000, code_stale: 0, ..fast().timing }, ..fast() };
    let mut supervision = Supervision::open(config, &root, &store, "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), now());
    let mut notices = drive(&mut supervision, 10_000, false, |_| code::list_store(&store).len() == 1);
    assert_eq!(code::list_store(&store).len(), 1, "{notices:?}");
    notices.extend(drive(&mut supervision, 300, false, |_| false));
    assert!(notices.iter().any(|line| line["en"].as_str().is_some_and(|text| text.contains("is shared as a snapshot"))), "{notices:?}");
}

#[cfg(unix)]
#[test]
fn a_healthy_installed_daemon_stages_the_newest_published_binary_of_its_target_on_its_own_timer() {
    let (root, store, entry) = (scratch("native-upgrade"), scratch("native-upgrade-store"), scratch("native-upgrade-entry"));
    module(&root, "export const x = 1;");
    let exe = semio_framework_replica_native::binary(&entry);
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    program(&exe, "# installed");
    let published = root.join("published");
    program(&published, "if [ \"$1 $2\" = \"replica self-check\" ]; then echo '{\"ok\":true,\"digest\":null}'; exit 0; fi\n# published");
    let target = semio_framework_replica_native::target();
    semio_framework_replica_native::publish(&store, &target, &published, None, None, "g1-m02", now() + 5000).unwrap();
    semio_framework_replica_native::promote(&store, &target, None, "flight-test", now() + 6000).unwrap();
    let running = "e".repeat(64);
    let config = Config { exe: Some(exe.clone()), entry: Some(entry.clone()), restart: false, timing: Timing { native_after: 0, native_every: 60_000, ..fast().timing }, ..fast() };
    let mut supervision = Supervision::open(config, &root, &store, "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), now());
    let (begin, hold) = (now(), 1_800_000 + 600_000 + 60_000);
    let (mut notices, _) = drive_with(&mut supervision, 20_000, false, |_| fs::read_to_string(&exe).is_ok_and(|text| text.contains("# published")), |step| begin + hold + step * STEP_MILLISECONDS);
    notices.extend(drive_with(&mut supervision, 300, false, |_| false, |step| begin + hold + 20_000 + step * STEP_MILLISECONDS).0);
    assert!(fs::read_to_string(&exe).unwrap().contains("# published"), "{notices:?}");
    assert!(notices.iter().any(|line| line["en"].as_str().is_some_and(|text| text.contains("is staged"))), "{notices:?}");
    assert_eq!(semio_framework_replica_native::installed_digest(&entry), Some(semio_framework_hash::sha256_hex(&fs::read(&published).unwrap())));
}

#[test]
fn a_binary_that_is_not_the_installed_one_is_never_sealed() {
    let (root, store) = (scratch("seal-hand"), scratch("seal-hand-store"));
    let exe = root.join("repo");
    fs::write(&exe, "binary").unwrap();
    let running = "d".repeat(64);
    let config = Config { exe: Some(exe), restart: false, timing: Timing { seal_after: 0, publish_after: 0, ..fast().timing }, ..fast() };
    let mut supervision = Supervision::open(config, &root, &store, "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), now());
    drive(&mut supervision, 1500, false, |_| false);
    assert!(code::list(&root).is_empty() && code::list_store(&store).is_empty());
}

#[cfg(unix)]
#[test]
fn the_boot_program_of_the_entry_directory_is_maintained_and_a_refusal_is_said() {
    let (root, entry) = (scratch("entry"), scratch("entry-dir"));
    let source = MODULE.split('/').fold(root.clone(), |base, part| base.join(part)).join("🔁️replica").join("🥾️entry");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("boot.mjs"), "echo '{\"action\":\"installed\",\"version\":9}'\n").unwrap();
    let config = Config { entry: Some(entry.clone()), restart: false, runtime: Some(PathBuf::from("/bin/sh")), timing: Timing { entry_first: 0, ..fast().timing }, exe: Some(root.join("repo")), ..fast() };
    let running = "f".repeat(64);
    let mut supervision = Supervision::open(config, &root, &root.join("store"), "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), now());
    let notices = drive(&mut supervision, 10_000, false, |_| false.then_some(()).is_some());
    assert!(notices.iter().any(|line| line["en"] == "Boot program 9 installed."), "{notices:?}");
}

#[cfg(unix)]
fn sidecar_machine(name: &str) -> PathBuf {
    let root = scratch(name);
    let topology = MODULE.split('/').fold(root.clone(), |base, part| base.join(part)).join("🗺️topology");
    fs::create_dir_all(&topology).unwrap();
    let sidecars = json!({"enabled": true, "startAfterSeconds": 0, "graceSeconds": 1, "restart": {"initialMilliseconds": 60, "maximumMilliseconds": 240, "stableMilliseconds": 60000}, "children": [{"name": "worker", "script": "child.sh", "arguments": [], "roles": ["member", "server"], "requires": "none", "enabled": true, "root": "worktree", "onRetired": "stop", "outlives": false}]});
    fs::write(topology.join("🔣️.json"), json!({"sidecars": sidecars}).to_string()).unwrap();
    program(&root.join("child.sh"), "exec sleep 30");
    root
}

#[cfg(unix)]
fn health_of(root: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(root.join("store/v1/origins/g1-m01/sidecars.json")).ok()?).ok() }

#[cfg(unix)]
#[test]
fn the_sidecars_wait_for_the_attester_or_the_boot_grace_and_the_daemon_publishes_their_health_record() {
    let root = sidecar_machine("gate");
    let config = Config { runtime: Some(PathBuf::from("/bin/sh")), ..fast() };
    let running = "a".repeat(64);
    let mut waiting = Supervision::open(config.clone(), &root, &root.join("store"), "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), now());
    drive(&mut waiting, 400, false, |_| false);
    let record = health_of(&root).expect("the record is published at once");
    semio_framework_replica_sidecars::check_health(&record).unwrap();
    assert_eq!((record["ticks"].clone(), record["tickMs"].clone(), record["gate"]["attesterReady"].clone(), record["roles"][0]["state"].clone()), (json!(0), Value::Null, json!(false), json!("off")), "{record}");
    waiting.attester_ready();
    drive(&mut waiting, 10_000, false, |supervision| supervision.sidecar_rows().iter().any(|row| row["state"] == "running"));
    let fresh = health_of(&root).unwrap();
    let after = (0..200).find_map(|_| { thread::sleep(Duration::from_millis(50)); let now = now(); waiting.tick(now, true, Retirement::None, false, &mut |_| {}); health_of(&root).filter(|row| row["ticks"].as_u64().unwrap_or(0) > 0) });
    waiting.close(now());
    let _ = fresh;
    let published = after.expect("a later record shows the supervisor loop ticking");
    assert_eq!((published["gate"]["attesterReady"].clone(), published["roles"][0]["name"].clone()), (json!(true), json!("worker")), "{published}");
}

#[cfg(unix)]
#[test]
fn a_hung_attester_boot_never_leaves_the_sidecars_unsupervised_after_the_boot_grace() {
    let root = sidecar_machine("grace");
    let config = Config { runtime: Some(PathBuf::from("/bin/sh")), ..fast() };
    let running = "b".repeat(64);
    let opened = now() - 200_000;
    let mut supervision = Supervision::open(config, &root, &root.join("store"), "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), opened);
    drive(&mut supervision, 10_000, false, |supervision| supervision.sidecar_rows().iter().any(|row| row["state"] == "running"));
    assert!(supervision.sidecar_rows().iter().any(|row| row["state"] == "running"), "the grace opened the gate without the attester");
    supervision.close(now());
}

#[test]
fn the_started_code_is_never_pruned_before_it_is_published_and_a_lost_seal_is_sealed_again_with_a_pause() {
    let root = scratch("lost-seal");
    for (index, seed) in ["a", "b", "c"].iter().enumerate() {
        let digest = seed.repeat(64);
        code::seal(&root, "m", &digest, &[("bin".to_owned(), { let file = root.join(format!("exe-{seed}")); fs::write(&file, seed).unwrap(); file })], 100 + index as u64).unwrap();
    }
    let removed = code::prune_keeping(&root, 1, &["a".repeat(64).as_str()]);
    assert_eq!(removed, ["b".repeat(64)], "the oldest digest is protected, only the middle one goes");
    assert!(code::list(&root).iter().any(|snapshot| snapshot.digest == "a".repeat(64)));

    let (store, entry) = (scratch("lost-seal-store"), scratch("lost-seal-entry"));
    let exe = semio_framework_replica_native::binary(&entry);
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    fs::write(&exe, "binary").unwrap();
    let running = "e".repeat(64);
    let config = Config { exe: Some(exe), entry: Some(entry), restart: false, timing: Timing { seal_after: 0, publish_after: 1500, retry: 400, ..fast().timing }, ..fast() };
    let mut supervision = Supervision::open(config, &root, &store, "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), now());
    drive(&mut supervision, 5_000, false, |_| code::list(&root).iter().any(|snapshot| snapshot.digest == running));
    fs::remove_dir_all(code_snapshot_directory(&root, &running)).unwrap();
    let notices = drive(&mut supervision, 15_000, false, |_| code::list_store(&store).len() == 1);
    assert_eq!(code::verify(&code::store_directory(&store).join(&running)), None, "{notices:?}");
    let failures = notices.iter().filter(|line| line["en"].as_str().is_some_and(|text| text.contains("no closed seal"))).count();
    assert!(failures <= 2, "a lost seal fails at most twice, with a pause, not every turn: {failures}");
}

#[test]
fn the_native_publication_pins_the_event_version_like_the_typescript_one_and_a_pinned_snapshot_is_never_pruned() {
    let (root, store) = (scratch("pin"), scratch("pin-store"));
    let (old, new) = ("1".repeat(64), "2".repeat(64));
    for (seed, at) in [(&old, 10u64), (&new, 20u64)] {
        let file = root.join(format!("exe-{}", &seed[..1]));
        fs::write(&file, seed).unwrap();
        code::seal(&root, "m", seed, &[("bin".to_owned(), file)], at).unwrap();
    }
    assert_eq!(code::publish(&root, &store, &old, "g1-m01"), Ok(true));
    assert_eq!(code::event_pins(&store), [("1".to_owned(), old.clone())]);
    fs::write(store.join("v1/bootstrap/event-pins.json"), format!("{{\"version\":1,\"pins\":{{\"0\":\"{}\",\"1\":\"{old}\"}}}}", "9".repeat(64))).unwrap();
    assert_eq!(code::publish(&root, &store, &new, "g1-m01"), Ok(true));
    let mut pins = code::event_pins(&store);
    pins.sort();
    assert_eq!(pins, [("0".to_owned(), "9".repeat(64)), ("1".to_owned(), new.clone())], "the other versions stay, this version moves to the new digest");
    code::pin_event_version(&store, &old, 1).unwrap();
    let removed = code::prune_store(&store, 1, &[], now());
    assert_eq!(removed, Vec::<String>::new(), "the pinned old snapshot stays although only one is kept");
    assert!(code::list_store(&store).iter().any(|snapshot| snapshot.digest == old));
}

#[cfg(unix)]
#[test]
fn a_daemon_opened_on_an_unreadable_topology_gains_its_sidecars_once_the_topology_is_readable() {
    let root = sidecar_machine("late-topology");
    let topology = MODULE.split('/').fold(root.clone(), |base, part| base.join(part)).join("🗺️topology").join("🔣️.json");
    let text = fs::read_to_string(&topology).unwrap();
    fs::write(&topology, "{").unwrap();
    let running = "a".repeat(64);
    let start = now();
    let mut supervision = Supervision::open(Config { runtime: Some(PathBuf::from("/bin/sh")), ..fast() }, &root, &root.join("store"), "g1-m01", "g1", &running, digest_probe(Arc::new(Mutex::new(running.clone()))), start);
    assert!(supervision.sidecar_rows().is_empty());
    fs::write(&topology, text).unwrap();
    supervision.tick(start + SIDECARS_RETRY_MILLISECONDS - 1, true, Retirement::None, false, &mut |_| {});
    assert!(supervision.sidecar_rows().is_empty(), "no read before the retry interval");
    supervision.tick(start + SIDECARS_RETRY_MILLISECONDS, true, Retirement::None, false, &mut |_| {});
    assert_eq!(supervision.sidecar_rows().iter().map(|row| row["name"].clone()).collect::<Vec<_>>(), vec![json!("worker")]);
    supervision.close(now());
}

#[test]
fn a_tree_whose_sidecar_roles_lack_a_file_is_not_shared_and_a_whole_one_seals_the_closure_of_every_role() {
    let (root, store) = (scratch("roles"), scratch("roles-store"));
    module(&root, "export const x = 1;");
    let roles = seal_roles();
    let directory = roles.directory().split('/').fold(root.clone(), |base, part| base.join(part));
    let put = |path: &Path, text: &str| { fs::create_dir_all(path.parent().unwrap()).unwrap(); fs::write(path, text).unwrap(); };
    put(&directory.join("🟦️.ts"), "import \"./🚦️ready/🟦️.ts\";\n");
    for entry in roles.entries().iter().skip(1) { put(&entry.split('/').fold(root.clone(), |base, part| base.join(part)), "export const role = 1;\n"); }
    let ready = directory.join("🚦️ready").join("🟦️.ts");
    put(&ready, "import data from \"./🔣️.json\" with {type:\"json\"};\nexport const f = () => [data, new URL(\"../🧪️fixture/🧫️x.json\", import.meta.url)];\n");
    let refused = share_code(&root, &store, "g1-m01", &"0".repeat(64), 4, 0, now()).unwrap_err();
    assert!(refused.starts_with("incomplete-tree:") && refused.ends_with("🚦️ready/🔣️.json"), "{refused}");
    put(&directory.join("🚦️ready").join("🔣️.json"), "{}");
    let refused = share_code(&root, &store, "g1-m01", &"0".repeat(64), 4, 0, now()).unwrap_err();
    assert!(refused.contains(" reads ") && refused.ends_with("🧪️fixture/🧫️x.json"), "{refused}");
    assert!(code::list(&root).is_empty() && code::list_store(&store).is_empty());
    put(&directory.join("🧪️fixture").join("🧫️x.json"), "{}");
    let published = share_code(&root, &store, "g1-m01", &"0".repeat(64), 4, 0, now()).unwrap().expect("published");
    let seal: Value = serde_json::from_str(&fs::read_to_string(code::store_directory(&store).join(&published).join("sealed.json")).unwrap()).unwrap();
    let paths: Vec<&str> = seal["files"].as_array().unwrap().iter().filter_map(|file| file["path"].as_str()).collect();
    for name in ["🟦️.ts", "🚦️ready/🔣️.json", "🧪️fixture/🧫️x.json", "🚦️ready/🟦️.ts"] { assert!(paths.contains(&format!("{}/{name}", roles.directory()).as_str()), "{name}: {paths:?}"); }
}

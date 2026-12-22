//! 🧪️ Scenario tests of the native probes and repairs against temporary checkouts; the TypeScript tests of the same scenarios are the oracle.
//! @see ../🟦️.ts

use super::*;
use semio_framework_repo_doctor::POLICY;
use crate::repo_cli::doctor::{self, execute};
use semio_framework_repo_doctor::arguments::Arguments;
use std::{process::{Child, Command}, sync::Mutex, time::{Duration, SystemTime}};

static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> { SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) }

fn fresh(name: &str) -> PathBuf {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!("dr-{}-{}-{name}", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(&path).unwrap()
}

fn context(root: &Path) -> Arc<Ctx> { Arc::new(Ctx { root: root.to_path_buf(), cancelled: Arc::new(|| false), progress: Arc::new(|_| {}) }) }

fn dead() -> u64 { let mut child = Command::new("true").spawn().unwrap(); let pid = child.id() as u64; child.wait().unwrap(); pid }

fn sleeper() -> Child { Command::new("sleep").arg("60").spawn().unwrap() }

fn age(path: &Path, seconds: u64) { fs::File::open(path).unwrap().set_modified(SystemTime::now() - Duration::from_secs(seconds)).unwrap(); }

fn write(path: &Path, text: &str, seconds: u64) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    if seconds > 0 { age(path, seconds); }
}

fn partition_of(root: &Path, id: &str) -> PathBuf { partition_directory(root, BUDGET.g("partitions").g(id).g("directory").s()) }

fn sections(outcome: Outcome) -> Vec<(&'static str, Json)> { match outcome { Outcome::Sections(rows) => rows, Outcome::Unavailable(reason) => panic!("unavailable: {reason}") } }

fn section(rows: &[(&'static str, Json)], key: &str) -> Json { rows.iter().find(|row| row.0 == key).map(|row| row.1.clone()).unwrap_or_else(|| panic!("missing section {key}")) }

fn input() -> Input { Input { known: Vec::new(), deadline_ms: ports::now() + 60000, requested: None } }

fn base36(value: u64, width: usize) -> String {
    let mut digits = Vec::new();
    let mut rest = value;
    while rest > 0 { digits.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(rest % 36) as usize]); rest /= 36; }
    if digits.is_empty() { digits.push(b'0'); }
    digits.reverse();
    format!("{}{}", "0".repeat(width.saturating_sub(digits.len())), String::from_utf8(digits).unwrap())
}

fn entry_json(pid: u64, directory: &str, holds: &str, waits: &str, now: u64) -> String {
    format!("{{\"version\":1,\"pid\":{pid},\"startedAtMs\":{},\"updatedAtMs\":{now},\"command\":\"/w/script.ts repo cargo test\",\"directory\":{},\"standing\":{{\"version\":1,\"priority\":\"agent\",\"implementation\":{{\"digest\":\"0123456789abcdef\",\"loadedAtMs\":{},\"components\":{{}}}},\"progressAtMs\":{now}}},\"holds\":[{holds}],\"waits\":[{waits}]}}", 1000 + pid, Json::str(directory).compact(), 1000 + pid)
}

#[test]
fn leases_probe_reads_holders_waiters_and_dead_rows_and_the_repair_keeps_everything_alive() {
    let _guard = serial();
    let (root, registry) = (fresh("root"), fresh("registry"));
    std::env::set_var("SEMIO_LEASE_REGISTRY_DIRECTORY", &registry);
    let directory = machine_state::path(&root, [".cache", "b", "l", "m", "data"], &env);
    fs::create_dir_all(&directory).unwrap();
    let directory_text = directory.to_string_lossy().into_owned();
    let (holder, mut waiter_child, gone_pid) = (std::process::id() as u64, sleeper(), dead());
    let waiter = waiter_child.id() as u64;
    let (resource, now) = ("cargo:registry:/w/home", ports::now());
    let folder = lease_status::snapshot::folder(&registry, &directory_text);
    write(&folder.join("directory.json"), &format!("{{\"version\":1,\"directory\":{}}}", Json::str(&directory_text).compact()), 0);
    write(&folder.join(format!("{holder}-{}.json", 1000 + holder)), &entry_json(holder, &directory_text, &format!("{{\"resource\":\"{resource}\",\"mode\":\"exclusive\",\"sinceMs\":{},\"task\":0}}", now - 100000), "", now), 0);
    write(&folder.join(format!("{waiter}-{}.json", 1000 + waiter)), &entry_json(waiter, &directory_text, "", &format!("{{\"resource\":\"{resource}\",\"mode\":\"exclusive\",\"sinceMs\":{},\"task\":0,\"queued\":false}}", now - 70000), now), 0);
    write(&folder.join(format!("{gone_pid}-{}.json", 1000 + gone_pid)), &entry_json(gone_pid, &directory_text, "", "", now), 0);
    let vanished = fresh("vanished-parent").join("vanished");
    let vanished_text = vanished.to_string_lossy().into_owned();
    let vanished_folder = lease_status::snapshot::folder(&registry, &vanished_text);
    write(&vanished_folder.join("directory.json"), &format!("{{\"version\":1,\"directory\":{}}}", Json::str(&vanished_text).compact()), 0);
    write(&vanished_folder.join(format!("{gone_pid}-1.json")), &entry_json(gone_pid, &vanished_text, "", "", now), 0);
    let _ = fs::remove_dir_all(vanished.parent().unwrap());
    let inside = root.join("somewhere").join("missing");
    let inside_text = inside.to_string_lossy().into_owned();
    let inside_folder = lease_status::snapshot::folder(&registry, &inside_text);
    write(&inside_folder.join("directory.json"), &format!("{{\"version\":1,\"directory\":{}}}", Json::str(&inside_text).compact()), 0);
    let queue = directory.join(format!("{}.queue", semio_framework_hash::sha256_hex(resource.as_bytes())));
    write(&queue.join(format!("{}-{}-abcdef", base36(now - 60000, 10), base36(gone_pid, 7))), &format!("{{\"version\":1,\"mode\":\"exclusive\",\"pid\":{gone_pid},\"sharedCohort\":false}}"), 0);
    let ctx = context(&root);
    let facts = section(&sections(leases_probe(&ctx, &input()).unwrap()), "leases");
    let held: Vec<_> = facts.g("holders").as_array().iter().filter(|row| row.g("resource").s() == resource).map(|row| (row.g("pid").n() as u64, row.g("mode").s().to_owned(), row.g("owner").s().to_owned())).collect();
    assert_eq!(held, vec![(holder, "exclusive".to_owned(), "cargo".to_owned())]);
    let row = facts.g("waiters").as_array().iter().find(|row| row.g("pid").n() as u64 == waiter).expect("waiter row").clone();
    assert_eq!((row.g("resource").s(), row.g("mode").s(), row.g("class").s(), row.g("owner").s()), (resource, "exclusive", "cargo-coordination", "cargo"));
    let mut blockers: Vec<u64> = row.g("blockers").as_array().iter().map(|pid| pid.n() as u64).collect();
    blockers.sort_unstable();
    let mut expected = vec![holder, gone_pid];
    expected.sort_unstable();
    assert_eq!(blockers, expected);
    assert_eq!(facts.g("deadHolders").as_array().iter().map(|pid| pid.n() as u64).collect::<Vec<_>>(), vec![gone_pid]);
    assert!(row.g("waitedSeconds").n() >= 69.0);
    let registry_facts = facts.g("registry");
    assert_eq!((registry_facts.g("folders").n(), registry_facts.g("orphanFolders").n(), registry_facts.g("liveEntries").n(), registry_facts.g("deadEntries").n(), facts.g("deadTickets").n()), (3.0, 1.0, 2.0, 2.0, 1.0));
    let repair = repairs().into_iter().find(|row| row.id == "leases-registry").unwrap();
    assert_eq!((repair.run)(&ctx, true).unwrap().removed, 3);
    assert!(vanished_folder.exists() && folder.join(format!("{gone_pid}-{}.json", 1000 + gone_pid)).exists());
    assert_eq!((repair.run)(&ctx, false).unwrap().removed, 3);
    assert!(!vanished_folder.exists() && !folder.join(format!("{gone_pid}-{}.json", 1000 + gone_pid)).exists());
    assert!(folder.join(format!("{holder}-{}.json", 1000 + holder)).exists() && folder.join(format!("{waiter}-{}.json", 1000 + waiter)).exists() && inside_folder.exists());
    let again = (repair.run)(&ctx, false).unwrap();
    assert_eq!((again.removed, again.status), (0, Some("nothing")));
    assert!(matches!(leases_probe(&context(&fresh("other-root")), &input()).unwrap(), Outcome::Unavailable(_)));
    let _ = waiter_child.kill();
    let _ = waiter_child.wait();
}

fn make_publication(base: &Path, scope: &str, name: &str, seconds: u64) -> PathBuf {
    let target = base.join(scope).join("inference").join(name);
    write(&target.join("a").join("b.bin"), &"y".repeat(5000), seconds);
    age(&target, seconds);
    target
}

#[test]
fn caches_probe_finds_and_removes_only_quiet_publications_of_missing_processes() {
    let _guard = serial();
    let root = fresh("root");
    let base = partition_of(&root, "graph").join("m").join("inference").join("selections");
    let (gone, gone_fresh, alive, outside) = (dead(), dead(), std::process::id() as u64, fresh("outside"));
    let target = make_publication(&base, "s1", &format!("p-{gone}"), 300);
    let fresh_target = make_publication(&base, "s1", &format!("p-{gone_fresh}"), 5);
    let alive_target = make_publication(&base, "s2", &format!("p-{alive}"), 300);
    let other_prefix = make_publication(&base, "s2", &format!("q-{gone}"), 300);
    write(&outside.join("keep.txt"), "keep", 0);
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, base.join("s1").join("inference").join(format!("p-{}", dead()))).unwrap();
    let (escaped, escaped_pid) = (fresh("escaped"), dead());
    write(&escaped.join(format!("p-{escaped_pid}")).join("f.bin"), &"e".repeat(3000), 300);
    age(&escaped.join(format!("p-{escaped_pid}")), 300);
    fs::create_dir_all(base.join("s4")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&escaped, base.join("s4").join("inference")).unwrap();
    let ctx = context(&root);
    assert_eq!(dead_publications(&ctx).iter().map(|row| row.pid).collect::<Vec<_>>(), vec![gone]);
    let facts = section(&sections(caches_probe(&ctx, &input()).unwrap()), "caches");
    assert_eq!((facts.g("deadPublications").n(), facts.g("deadPublicationPartial").as_bool()), (1.0, Some(false)));
    assert!(facts.g("deadPublicationBytes").n() >= 5000.0);
    let repair = repairs().into_iter().find(|row| row.id == "caches-dead-publications").unwrap();
    assert_eq!((repair.run)(&ctx, true).unwrap().removed, 1);
    assert!(target.exists());
    let done = (repair.run)(&ctx, false).unwrap();
    assert!(done.removed == 1 && done.bytes >= 5000);
    assert!(!target.exists());
    for kept in [&fresh_target, &alive_target, &other_prefix, &outside.join("keep.txt"), &escaped] { assert!(kept.exists(), "{}", kept.display()); }
    assert_eq!(fs::read_dir(&escaped).unwrap().count(), 1);
    let again = (repair.run)(&ctx, false).unwrap();
    assert_eq!((again.removed, again.status), (0, Some("nothing")));
    make_publication(&base, "s3", &format!("p-{}", dead()), 300);
    let stopped = Arc::new(Ctx { root: root.clone(), cancelled: Arc::new(|| true), progress: Arc::new(|_| {}) });
    assert!((repair.run)(&stopped, false).is_err());
}

#[test]
fn capacity_probe_reads_grants_waiters_and_the_host_sample_of_the_gate_directory() {
    let _guard = serial();
    let (gate, root) = (fresh("gate"), fresh("root"));
    let real = std::env::current_dir().ok().and_then(|here| here.ancestors().find(|path| path.join("🧰️framework").is_dir()).map(Path::to_path_buf)).expect("checkout root");
    for relative in ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json", "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json"] {
        let target = root.join(relative);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(real.join(relative), target).unwrap();
    }
    std::env::set_var("SEMIO_HOST_CAPACITY_DIRECTORY", &gate);
    std::env::remove_var("SEMIO_HOST_CAPACITY");
    let now = ports::now();
    let (grant_id, waiter_id) = ("grant-abcdefgh", "waiter-abcdefgh");
    fs::create_dir_all(gate.join("grants")).unwrap();
    fs::create_dir_all(gate.join("queue")).unwrap();
    write(&gate.join("sample.json"), &format!("{{\"host\":{{\"version\":1,\"atMs\":{now},\"platform\":\"darwin\",\"cores\":8,\"totalMegabytes\":16384,\"availableMegabytes\":9000,\"pressure\":\"warn\",\"swapUsedMegabytes\":5000,\"swapOutMegabytesPerSecond\":0,\"load\":3,\"openFiles\":100,\"openFilesMaximum\":1000,\"attachedImages\":0}},\"swappedOutMegabytes\":0}}"), 0);
    let schema = Json::parse(include_str!("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json")).unwrap();
    write(&gate.join("grants").join(format!("{grant_id}.format")), &Json::obj().with("format", schema.g("definitions").g("Protocol").g("const").g("grantFormat").clone()).compact(), 0);
    let start = session_store::usage::process_start(std::process::id() as u64).expect("own start time");
    let boot = (now as f64 - uptime_seconds() * 1000.0) / 1000.0;
    write(&gate.join("grants").join(format!("{grant_id}.json")), &format!("{{\"id\":\"{grant_id}\",\"operation\":\"run\",\"jobs\":2,\"cpu\":2,\"reservedMegabytes\":4096,\"admittedAtMs\":{},\"observedMegabytes\":512,\"pid\":{},\"startMs\":{start},\"bootAtMs\":{}}}", now - 120000, std::process::id(), (boot.round() as u64) * 1000), 0);
    let arrived = now - 45000;
    write(&gate.join("queue").join(format!("{arrived:015}-{waiter_id}.json")), &format!("{{\"request\":{{\"id\":\"{waiter_id}\",\"operation\":\"cargo\",\"priority\":\"batch\",\"minimumJobs\":1,\"preferredJobs\":2,\"fixedMegabytes\":3000,\"perJobMegabytes\":500,\"cpuPerJob\":1}},\"arrivedAtMs\":{arrived},\"pid\":{},\"startMs\":{start}}}", std::process::id()), 0);
    let ctx = context(&root);
    let rows = sections(capacity_probe(&ctx, &input()).unwrap());
    let (host, capacity) = (section(&rows, "host"), section(&rows, "capacity"));
    assert_eq!((host.g("cores").n(), host.g("availableMegabytes").n(), host.g("pressure").s(), host.g("swapUsedMegabytes").n(), host.g("governor").s()), (8.0, 9000.0, "warn", 5000.0, "on"));
    assert!(host.g("floorMegabytes").n() > 0.0);
    let grants = capacity.g("grants").as_array();
    assert_eq!(grants.len(), 1);
    assert_eq!((grants[0].g("operation").s(), grants[0].g("pid").n() as u32, grants[0].g("jobs").n(), grants[0].g("reservedMegabytes").n(), 0.0, grants[0].g("heldSeconds").n() as u64 / 5), (("run"), std::process::id(), 2.0, 4096.0, 0.0, 24));
    let waiters = capacity.g("waiters").as_array();
    assert_eq!(waiters.len(), 1);
    assert_eq!((waiters[0].g("operation").s(), waiters[0].g("needMegabytes").n(), waiters[0].g("waitedSeconds").n() as u64 / 5), ("cargo", 3500.0, 9));
    std::env::set_var("SEMIO_HOST_CAPACITY", "off");
    let off = section(&sections(capacity_probe(&ctx, &input()).unwrap()), "host");
    std::env::remove_var("SEMIO_HOST_CAPACITY");
    assert_eq!(off.g("governor").s(), "off");
}

fn uptime_seconds() -> f64 {
    let out = Command::new("sysctl").args(["-n", "kern.boottime"]).output().ok().and_then(|row| String::from_utf8(row.stdout).ok()).unwrap_or_default();
    let boot = out.split("sec = ").nth(1).and_then(|rest| rest.split(',').next()).and_then(|digits| digits.trim().parse::<f64>().ok()).unwrap_or(0.0);
    ports::now() as f64 / 1000.0 - boot
}

fn ids(report: &Json) -> Vec<String> { report.g("findings").as_array().iter().map(|row| row.g("id").s().to_owned()).collect() }

fn summary(report: &Json) -> Vec<(String, bool, String)> { report.g("repairs").as_array().iter().map(|row| (row.g("id").s().to_owned(), row.g("dryRun").as_bool().unwrap_or(false), row.g("status").s().to_owned())).collect() }

#[test]
fn fix_end_to_end_dry_run_changes_nothing_real_run_repairs_and_reads_again() {
    let _guard = serial();
    let (root, registry) = (fresh("root"), fresh("registry"));
    std::env::set_var("SEMIO_LEASE_REGISTRY_DIRECTORY", &registry);
    let base = partition_of(&root, "graph").join("m").join("inference").join("selections");
    let gone = dead();
    let target = make_publication(&base, "s1", &format!("p-{gone}"), 300);
    let directory = machine_state::path(&root, [".cache", "b", "l", "m", "data"], &env);
    fs::create_dir_all(&directory).unwrap();
    let directory_text = directory.to_string_lossy().into_owned();
    let folder = lease_status::snapshot::folder(&registry, &directory_text);
    write(&folder.join("directory.json"), &format!("{{\"version\":1,\"directory\":{}}}", Json::str(&directory_text).compact()), 0);
    write(&folder.join(format!("{gone}-1.json")), &entry_json(gone, &directory_text, "", "", ports::now()), 0);
    let only = Some(vec!["caches".to_owned(), "leases".to_owned()]);
    let ctx = context(&root);
    let run = |fix: bool, dry_run: bool| execute(&ctx, &Arguments { fix, dry_run, only: only.clone(), ..Arguments::default() }, "en").ok().expect("not cancelled").1;
    let before = ids(&run(false, false));
    assert!(before.iter().any(|id| id == "caches.dead-publication") && before.iter().any(|id| id == "leases.registry-stale"), "{before:?}");
    let dry = run(true, true);
    assert_eq!(summary(&dry), vec![("leases-registry".to_owned(), true, "done".to_owned()), ("caches-dead-publications".to_owned(), true, "done".to_owned())]);
    assert!(target.exists());
    let real = run(true, false);
    assert_eq!(summary(&real), vec![("leases-registry".to_owned(), false, "done".to_owned()), ("caches-dead-publications".to_owned(), false, "done".to_owned())]);
    assert!(!target.exists());
    let after = ids(&real);
    assert!(!after.iter().any(|id| id == "caches.dead-publication" || id == "leases.registry-stale"), "{after:?}");
    assert!(run(true, false).g("repairs").as_array().is_empty());
    let _ = doctor::try_run;
}

#[test]
fn every_declared_repair_has_an_implementation_in_its_area_and_every_implementation_is_declared() {
    let mut declared: Vec<(String, String)> = POLICY.g("repairs").as_array().iter().map(|row| (row.g("id").s().to_owned(), row.g("area").s().to_owned())).collect();
    let mut implemented: Vec<(String, String)> = repairs().iter().map(|row| (row.id.to_owned(), row.area.to_owned())).collect();
    declared.sort();
    implemented.sort();
    assert_eq!(implemented, declared);
}

#[test]
fn retention_records_are_read_only_with_the_exact_closed_key_sets_of_the_remote_cache_schema() {
    let kept = r#"{"windowSeconds":86400,"puts":10,"putBytes":1,"present":9,"presentShare":0.9,"drops":{},"medianAgeMilliseconds":null,"minimumAgeSeconds":1,"bytesPerHour":1,"targetHours":1,"needBytes":1,"boundBytes":null,"fundedHours":null,"fundedBelowMinimum":false}"#;
    let good = Json::parse(&format!(r#"{{"version":1,"atMs":5,"retained":{kept}}}"#)).unwrap();
    assert!(retention_shape(&good));
    let extra = Json::parse(&format!(r#"{{"version":1,"atMs":5,"retained":{}}}"#, kept.replacen('{', r#"{"extra":1,"#, 1))).unwrap();
    assert!(!retention_shape(&extra));
    let missing = Json::parse(&format!(r#"{{"version":1,"atMs":5,"retained":{}}}"#, kept.replacen(r#""puts":10,"#, "", 1))).unwrap();
    assert!(!retention_shape(&missing));
    assert!(!retention_shape(&Json::parse(&format!(r#"{{"version":2,"atMs":5,"retained":{kept}}}"#)).unwrap()));
    assert!(!retention_shape(&Json::parse(&format!(r#"{{"version":1,"atMs":5,"retained":{kept},"more":1}}"#)).unwrap()));
}

#[test]
fn the_grouped_fleet_server_reads_its_retention_record_from_the_fleet_cache_area_of_the_ledger() {
    let _guard = serial();
    let root = fresh("retention-grouped");
    let home = fleet_area_home(&context(&root), "fleet-cache-index");
    if ports::platform() == "darwin" { assert!(home.is_none(), "an unattached partition has no home"); return; }
    let home = home.expect("the nested area has a home");
    assert!(home.ends_with("m/fleet/cache-server"));
    let now = ports::now();
    let kept = r#"{"windowSeconds":86400,"puts":40,"putBytes":1,"present":30,"presentShare":0.75,"drops":{},"medianAgeMilliseconds":null,"minimumAgeSeconds":7200,"bytesPerHour":1,"targetHours":1,"needBytes":1,"boundBytes":null,"fundedHours":1.5,"fundedBelowMinimum":true}"#;
    write(&home.join(".retention").join("status.json"), &format!(r#"{{"version":1,"atMs":{now},"retained":{kept}}}"#), 0);
    write(&machine_state::path(&root, [".cache", "f", "machine.json"], &env), r#"{"group":"g","originId":"g-server","storeRoot":"/store"}"#, 0);
    let facts = remote_retention(&context(&root)).expect("grouped record");
    assert_eq!(facts.g("puts").n(), 40.0);
    assert_eq!(facts.g("retainedPercent").n(), 75.0);
    assert_eq!(facts.g("minimumHours").n(), 2.0);
}

#[cfg(unix)]
#[test]
fn a_plain_runtime_on_the_path_that_is_not_the_pin_is_reported_and_the_pinned_one_is_not() {
    let _guard = serial();
    let root = fresh("path-shadow");
    let fake = |directory: &str, version: &str| -> PathBuf {
        let path = root.join(directory).join("bun");
        write(&path, &format!("#!/bin/sh\necho {version}\n"), 0);
        fs::set_permissions(&path, <fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o755)).unwrap();
        path
    };
    let (pinned, old, same) = (fake("pinned", "1.4.2"), fake("old", "1.3.14"), fake("same", "1.4.2"));
    let tool = |path: &Path| tools::DoctorTool { id: "bun".into(), pin_state: "pinned".into(), pin_version: Some("1.4.2".into()), command: Some((path.to_string_lossy().into_owned(), Vec::new(), Vec::new())), probe: Some((vec!["--version".into()], r"(\d+\.\d+\.\d+)".into())) };
    let saved = std::env::var_os("PATH");
    let rows = |directory: &str| { std::env::set_var("PATH", root.join(directory)); path_shadows(&root, &[tool(&pinned)], &|| false, u64::MAX) };
    let shadowed = rows("old");
    assert_eq!(shadowed.len(), 1);
    assert_eq!((shadowed[0].g("tool").s(), shadowed[0].g("version").s(), shadowed[0].g("pinned").s()), ("bun", "1.3.14", "1.4.2"));
    assert_eq!(shadowed[0].g("path").s(), old.to_string_lossy());
    assert!(rows("same").is_empty(), "a bun that answers the pin is no shadow");
    assert!(rows("pinned").is_empty(), "the pinned executable itself is no shadow");
    assert!(rows("nowhere").is_empty(), "no bun on the PATH is no shadow");
    match saved { Some(value) => std::env::set_var("PATH", value), None => std::env::remove_var("PATH") }
    let _ = same;
}

#[test]
fn the_volume_of_a_path_follows_the_shared_vectors() {
    let vectors = Json::parse(include_str!("../🧫️fixtures/volumes.json")).expect("authored vectors");
    for row in vectors.as_array() {
        assert_eq!(ports::volume_of_mounts(row.g("platform").s(), row.g("text").s(), row.g("path").s()).as_deref(), row.g("volume").as_str(), "{}", row.g("name").s());
    }
}

#[test]
fn graph_probe_names_the_unpublished_images_a_graph_read_needs() {
    let _guard = serial();
    let root = fresh("root");
    let missing = |root: &Path| section(&sections(graph_probe(&context(root), &input()).unwrap()), "graph").g("missingImages").as_array().iter().map(|row| row.s().to_owned()).collect::<Vec<_>>();
    let essential: Vec<&str> = BUDGET.g("partitions").entries().iter().filter(|(_, row)| row.g("essential").as_bool() == Some(true)).map(|(id, _)| id.as_str()).collect();
    let mut expected: Vec<String> = BUDGET.g("partitions").entries().iter().map(|(id, _)| id.as_str()).filter(|id| *id == "graph" || essential.contains(id)).map(str::to_owned).collect();
    assert!(expected.contains(&"rust".to_owned()) && expected.contains(&"graph".to_owned()));
    assert_eq!(missing(&root), expected);
    write(&partition_of(&root, "rust").join("image.json"), "{}", 0);
    expected.retain(|id| id != "rust");
    assert_eq!(missing(&root), expected);
    for id in &expected { write(&partition_of(&root, id).join("image.json"), "{}", 0); }
    assert!(matches!(graph_probe(&context(&root), &input()), Ok(Outcome::Unavailable(_))));
}

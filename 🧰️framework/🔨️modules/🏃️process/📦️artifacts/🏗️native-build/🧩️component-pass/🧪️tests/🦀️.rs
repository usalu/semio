use crate::cargo_pass::{CargoLauncher, CargoPass, GeneratedSources, Exit, Host, Limits, RepoCargoLauncher};
use crate::messages::*;
use crate::storage::*;
use crate::warden::*;
use crate::{Json, Refusal, Stop, Text};
use semio_plugin_build_driver_stages::plan::component_pass::ComponentPass;
use semio_plugin_build_driver_stages::plan::pass_plan::{Package, Pass};
use semio_plugin_describe_emitter::contract::same_value;
use std::cell::RefCell;
use std::collections::BTreeSet;

const VECTORS: &str = include_str!("🧫️fixtures/🔣️rust-pass.json");

fn vectors() -> Json { Json::parse(VECTORS).expect("vectors") }
fn field<'a>(value: &'a Json, key: &str) -> &'a Json { value.get(key).unwrap_or_else(|| panic!("missing {key} in {}", value.compact())) }
fn rows<'a>(value: &'a Json, key: &str) -> &'a [Json] { let found = field(value, key).as_array(); assert!(!found.is_empty(), "no rows for {key}"); found }
fn num(value: &Json, key: &str) -> f64 { field(value, key).as_f64().unwrap_or_else(|| panic!("number {key} in {}", value.compact())) }
fn flag(value: &Json, key: &str) -> bool { field(value, key).as_bool().unwrap_or(false) }
fn text(value: &Json, key: &str) -> String { field(value, key).as_str().unwrap_or_default().to_owned() }
fn strings(value: &Json) -> Vec<String> { value.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect() }
fn option_str(value: &Json, key: &str) -> Option<String> { value.get(key).and_then(Json::as_str).map(str::to_owned) }
fn same(want: &Json, got: &Json, note: &str) { assert!(same_value(want, got), "{note}\nwant {}\ngot  {}", want.compact(), got.compact()); }
fn list<T>(items: &[T], row: impl Fn(&T) -> Json) -> Json { Json::arr(items.iter().map(row)) }

fn pass_of(value: &Json) -> Pass {
    Pass { id: text(value, "id"), manifest: text(value, "manifest"), target: text(value, "target"), profile: text(value, "profile"), packages: field(value, "packages").as_array().iter().map(|row| Package { name: text(row, "name"), manifest: text(row, "manifest") }).collect() }
}

#[test]
fn the_pass_arguments_follow_the_typescript() {
    for row in rows(&vectors(), "passArgs") {
        let pass = pass_of(field(row, "pass"));
        assert_eq!(pass_args(&pass), strings(field(row, "args")));
        assert_eq!(unit_graph_args(&pass), strings(field(row, "unitGraph")));
    }
}

#[test]
fn a_component_artifact_is_the_cdylib_wasm_of_a_planned_package() {
    let pass = Pass { id: "release-00".into(), manifest: "/w/Cargo.toml".into(), target: "wasm32-wasip2".into(), profile: "release".into(), packages: vec![Package { name: "a-component".into(), manifest: "/w/a/Cargo.toml".into() }, Package { name: "b-component".into(), manifest: "/w/b/Cargo.toml".into() }] };
    for row in rows(&vectors(), "artifactCases") {
        let got = component_artifact(field(row, "message"), &pass, &text(row, "targetDirectory")).map_or(Json::Null, |(package, wasm)| Json::obj().with("package", Json::obj().with("name", Json::str(&package.name)).with("manifest", Json::str(&package.manifest))).with("wasm", Json::str(wasm)));
        same(field(field(row, "result"), "ok"), &got, &row.compact());
    }
}

#[test]
fn reused_units_and_job_budgets_follow_the_typescript() {
    let fx = vectors();
    for row in rows(&fx, "reusedUnits") { assert_eq!(reused_units(field(row, "messages").as_array()) as f64, num(row, "result")); }
    for row in rows(&fx, "jobBudget") {
        let cap = num(row, "cap") as u64;
        assert_eq!(job_worker_budget(&text(row, "protocol"), num(row, "tokens") as u64, &|maximum| maximum.min(cap)) as f64, num(row, "result"), "{}", row.compact());
    }
}

fn cancel_record(value: &Json) -> CancelRecord { CancelRecord { pid: num(value, "pid") as u64, ancestors: field(value, "ancestors").as_array().iter().filter_map(Json::as_f64).map(|id| id as u64).collect(), at_ms: num(value, "atMs") as i64 } }
fn cancel_json(record: &CancelRecord) -> Json { Json::obj().with("pid", Json::int(record.pid)).with("ancestors", Json::arr(record.ancestors.iter().map(|id| Json::int(*id)))).with("atMs", Json::int(record.at_ms)) }
fn start_record(value: &Json) -> StartRecord { StartRecord { pid: num(value, "pid") as u64, start: text(value, "start"), at_ms: num(value, "atMs") as i64 } }
fn start_json(record: &StartRecord) -> Json { Json::obj().with("pid", Json::int(record.pid)).with("start", Json::str(&record.start)).with("atMs", Json::int(record.at_ms)) }
fn child(value: &Json) -> Option<Child> { value.get("child").filter(|row| !row.is_null()).map(|row| Child { pid: num(row, "pid") as u64, start: text(row, "start") }) }

#[test]
fn only_the_cancellations_of_this_attempt_are_selected() {
    let fx = vectors();
    for row in rows(&fx, "cargoCancels") {
        let records: Vec<CancelRecord> = field(row, "records").as_array().iter().map(cancel_record).collect();
        let got = cargo_warden_cancels(num(row, "pid") as u64, num(row, "startedMs") as i64, num(row, "status") as i64, flag(row, "aborted"), &records);
        same(field(row, "result"), &list(&got, cancel_json), &row.compact());
    }
    for row in rows(&fx, "planningCancels") {
        let records: Vec<StartRecord> = field(row, "records").as_array().iter().map(start_record).collect();
        let got = cargo_planning_warden_cancels(child(row).as_ref(), num(row, "startedMs") as i64, option_str(row, "signal").as_deref(), flag(row, "aborted"), &records);
        same(field(row, "result"), &list(&got, start_json), &row.compact());
    }
    for row in rows(&fx, "passCancels") {
        let record = row.get("record").filter(|value| !value.is_null()).map(start_record);
        let got = component_pass_warden_cancel(child(row).as_ref(), num(row, "startedMs") as i64, num(row, "endedMs") as i64, option_str(row, "signal").as_deref(), flag(row, "aborted"), flag(row, "eligible"), record.as_ref());
        assert_eq!(got, flag(row, "result"), "{}", row.compact());
    }
}

#[test]
fn failed_passes_and_stages_are_entered_again_only_while_nothing_was_published() {
    let fx = vectors();
    for row in rows(&fx, "replayStages") {
        let stages: Vec<StageRow> = field(row, "stages").as_array().iter().map(|stage| StageRow { component: text(stage, "component"), stage: text(stage, "stage"), ok: flag(stage, "ok") }).collect();
        assert_eq!(component_pass_replay_stages(&text(row, "pass"), &stages), flag(row, "result"), "{}", row.compact());
    }
    for row in rows(&fx, "publishReplay") {
        let stages: Vec<(String, bool)> = field(row, "stages").as_array().iter().map(|stage| (text(stage, "stage"), flag(stage, "ok"))).collect();
        assert_eq!(component_stage_replay(&stages), flag(row, "result"), "{}", row.compact());
    }
    for row in rows(&fx, "killedCases") { assert_eq!(stage_killed_by_signal(&strings(field(row, "messages"))), flag(row, "result"), "{}", row.compact()); }
}

fn mounts(value: &Json) -> Vec<Mount> { field(value, "mounts").as_array().iter().map(|row| Mount { device: text(row, "device"), available: num(row, "available") }).collect() }

#[test]
fn the_storage_gate_charges_each_running_pass_what_it_still_has_to_write() {
    let fx = vectors();
    for row in rows(&fx, "storageCharges") { assert_eq!(storage_charge_bytes(&Run { predicted_bytes: num(row, "predictedBytes"), written_bytes: num(row, "writtenBytes") }), num(row, "result")); }
    for row in rows(&fx, "storageGates") {
        let facts = field(row, "facts");
        let running: Vec<Run> = field(facts, "running").as_array().iter().map(|run| Run { predicted_bytes: num(run, "predictedBytes"), written_bytes: num(run, "writtenBytes") }).collect();
        same(field(row, "result"), &storage_gate(num(facts, "headroomBytes"), num(facts, "reserveBytes"), num(facts, "predictedBytes"), &running).json(), &row.compact());
    }
}

#[test]
fn the_image_grows_only_while_idle_and_never_into_the_host_reserve() {
    for row in rows(&vectors(), "growDecisions") {
        let facts = field(row, "facts");
        let got = storage_grow_decision(&GrowFacts { need_bytes: num(facts, "needBytes"), running: num(facts, "running") as u64, image_bytes: num(facts, "imageBytes"), host_free_bytes: facts.get("hostFreeBytes").and_then(Json::as_f64), host_reserve_bytes: num(facts, "hostReserveBytes"), align_bytes: num(facts, "alignBytes"), initial_bytes: num(facts, "initialBytes") });
        same(field(row, "result"), &got.json(), &row.compact());
    }
}

#[test]
fn mount_headroom_and_lane_shortfalls_follow_the_typescript() {
    let fx = vectors();
    for row in rows(&fx, "headrooms") {
        let found = mounts(row);
        assert_eq!(mount_headroom(&text(row, "rootDevice"), num(row, "rootBytes"), num(row, "hostBytes"), &found), num(row, "mountHeadroom"));
        assert_eq!(scoped_mount_headroom(&text(row, "rootDevice"), num(row, "rootBytes"), num(row, "hostBytes"), &found), num(row, "scopedMountHeadroom"));
    }
    for row in rows(&fx, "shortfalls") {
        let facts = field(row, "facts");
        let found = mounts(facts);
        let lane = Lane { lane_device: &text(facts, "laneDevice"), home_device: &text(facts, "homeDevice"), host_bytes: num(facts, "hostBytes"), needed_bytes: num(facts, "neededBytes"), started: facts.get("started").and_then(Json::as_f64).unwrap_or(0.0) as u64, serial: facts.get("serial").and_then(Json::as_bool).unwrap_or(true), mounts: &found };
        let got = if text(row, "kind") == "lane" { lane_storage_shortfall_device(&lane) } else { runtime_lane_shortfall_device(&lane, flag(facts, "stageActive"), flag(facts, "effectsStarted")) };
        same(field(row, "result"), &got.map_or(Json::Null, Json::str), &row.compact());
    }
    for row in rows(&fx, "floors") {
        let calls = RefCell::new(0);
        let got = storage_floor(num(row, "available"), num(row, "reserve"), &|| { *calls.borrow_mut() += 1; num(row, "confirmed") });
        assert_eq!(*calls.borrow() as f64, num(row, "confirmedCalls"));
        assert_eq!(got.is_some(), !field(row, "short").is_null(), "{}", row.compact());
        if let (Some(confirmed), Some(short)) = (got, row.get("short").filter(|value| !value.is_null())) { assert_eq!(confirmed, num(short, "available")); }
    }
}

#[test]
fn the_growth_ledger_credits_and_batch_additions_follow_the_typescript() {
    let fx = vectors();
    for row in rows(&fx, "learned") {
        let computed = field(row, "computed");
        let found: Option<Vec<f64>> = row.get("rows").filter(|value| !value.is_null()).map(|value| value.as_array().iter().filter_map(Json::as_f64).collect());
        let got = learned_batch_bytes(&Batch { bytes: num(computed, "bytes"), measured: flag(computed, "measured") }, found.as_deref());
        let want = field(row, "result");
        assert_eq!((got.bytes, got.measured), (num(want, "bytes"), flag(want, "measured")), "{}", row.compact());
    }
    for row in rows(&fx, "additions") {
        let mut present: BTreeSet<String> = strings(field(row, "present")).into_iter().collect();
        let added = batch_additions(&strings(field(row, "identities")).into_iter().collect(), &mut present);
        assert_eq!(added.into_iter().collect::<Vec<_>>(), strings(field(row, "added")));
        assert_eq!(present.into_iter().collect::<Vec<_>>(), strings(field(row, "after")));
    }
    for row in rows(&fx, "credits") {
        let input: Vec<(String, f64)> = field(row, "rows").as_array().iter().map(|item| (text(item, "lane"), num(item, "bytes"))).collect();
        let got = credit_present_bytes(&input, &|lane| field(row, "present").get(lane).and_then(Json::as_f64).unwrap_or(0.0));
        let want: Vec<(f64, f64)> = field(row, "result").as_array().iter().map(|item| (num(item, "bytes"), num(item, "credit"))).collect();
        assert_eq!(got, want, "{}", row.compact());
    }
}

#[test]
fn cargo_identities_directories_and_reclaimable_files_follow_the_typescript() {
    let fx = vectors();
    for row in rows(&fx, "identity") { assert_eq!(announced_run_identity(&text(row, "packageId"), &text(row, "outDir"), &text(row, "target")), text(row, "result")); }
    for row in rows(&fx, "directories") { same(field(field(row, "result"), "ok"), &package_directory(&text(row, "id")).map_or(Json::Null, Json::str), &row.compact()); }
    for row in rows(&fx, "reclaim") {
        let messages = field(row, "messages").as_array();
        for (message, identity) in messages.iter().zip(field(row, "identities").as_array()) { assert_eq!(announced_unit_identity(message, &text(row, "target")), identity.as_str().unwrap_or_default()); }
        let live: BTreeSet<String> = strings(field(row, "live")).into_iter().collect();
        assert_eq!(reclaimable_pass_files(messages, &text(row, "target"), &live), strings(field(row, "result")), "{}", row.compact());
    }
}

struct Script { attempts: RefCell<Vec<(Vec<String>, Exit)>>, calls: RefCell<Vec<Vec<String>>>, cancel_during: bool }

impl CargoLauncher for Script {
    fn launch(&self, arguments: &[String], _: &str, line: &mut dyn FnMut(&str), cancelled: &dyn Fn() -> bool) -> Result<Exit, Stop> {
        self.calls.borrow_mut().push(arguments.to_vec());
        let (lines, exit) = self.attempts.borrow_mut().remove(0);
        for row in lines { line(&row); if self.cancel_during && cancelled() { return Err(Stop::Cancelled); } }
        Ok(exit)
    }
}

struct Machine { headroom: f64, cancels: Vec<CancelRecord>, running: Vec<Run> }

impl Host for Machine {
    fn now_ms(&self) -> i64 { 1000 }
    fn cancels(&self) -> Vec<CancelRecord> { self.cancels.clone() }
    fn headroom_bytes(&self) -> f64 { self.headroom }
    fn running(&self) -> Vec<Run> { self.running.clone() }
}

fn small_pass() -> Pass { Pass { id: "release-00".into(), manifest: "/w/Cargo.toml".into(), target: "wasm32-wasip2".into(), profile: "release".into(), packages: vec![Package { name: "a-component".into(), manifest: "/w/a/Cargo.toml".into() }] } }
fn limits(attempts: u32) -> Limits { Limits { reserve_bytes: 10.0, predicted_bytes: 50.0, attempts, target_directory: "/w/target".into(), build_directory: "/w/build".into(), workspace_root: "/w".into() } }
fn artifact_line() -> String { r#"{"reason":"compiler-artifact","package_id":"p","manifest_path":"/w/a/Cargo.toml","target":{"kind":["cdylib"]},"filenames":["/w/target/wasm32-wasip2/release/a_component.wasm"]}"#.to_owned() }
fn ok_exit() -> Exit { Exit { status: 0, signal: None, pid: 7, diagnostics: String::new() } }
fn killed() -> Exit { Exit { status: -1, signal: Some("SIGKILL".into()), pid: 7, diagnostics: String::new() } }
fn script(attempts: Vec<(Vec<String>, Exit)>) -> Script { Script { attempts: RefCell::new(attempts), calls: RefCell::new(Vec::new()), cancel_during: false } }
fn machine() -> Machine { Machine { headroom: 1000.0, cancels: Vec::new(), running: Vec::new() } }

#[test]
fn a_pass_reports_the_component_every_package_produced() {
    let launcher = script(vec![(vec!["not json".into(), r#"{"reason":"build-script-executed"}"#.into(), artifact_line()], ok_exit())]);
    let progress = RefCell::new(Vec::<Text>::new());
    let pass = CargoPass { launcher: &launcher, host: &machine(), limits: limits(2), sources: None };
    let built = pass.run(&small_pass(), &|text| progress.borrow_mut().push(text.clone()), &|| false).expect("built");
    assert_eq!((built[0].package.as_str(), built[0].component.as_str()), ("a-component", "/w/target/wasm32-wasip2/release/a_component.wasm"));
    let call = launcher.calls.borrow()[0].clone();
    let base = pass_args(&small_pass());
    assert_eq!(call[..base.len()], base[..]);
    assert!(call.iter().any(|row| row == "profile.release.lto=\"off\"") && call.ends_with(&["--config".to_owned(), "build.build-dir=\"/w/build\"".to_owned()]));
    assert!(progress.borrow().iter().all(|text| !text.en.is_empty() && !text.de.is_empty()) && progress.borrow().len() >= 2);
}

#[test]
fn a_pass_without_the_component_of_a_package_is_refused() {
    let launcher = script(vec![(vec![], ok_exit())]);
    let got = CargoPass { launcher: &launcher, host: &machine(), limits: limits(1), sources: None }.run(&small_pass(), &|_| {}, &|| false);
    assert!(matches!(got, Err(Stop::Refused(Refusal { wire, .. })) if wire.contains("produced no component for a-component")));
}

#[test]
fn an_attempt_the_warden_cancelled_is_entered_again_and_a_plain_failure_is_not() {
    let cancelled_by_warden = Machine { cancels: vec![CancelRecord { pid: 7, ancestors: vec![], at_ms: 1500 }], ..machine() };
    let launcher = script(vec![(vec![], killed()), (vec![artifact_line()], ok_exit())]);
    let progress = RefCell::new(0);
    let got = CargoPass { launcher: &launcher, host: &cancelled_by_warden, limits: limits(2), sources: None }.run(&small_pass(), &|_| *progress.borrow_mut() += 1, &|| false);
    assert!(got.is_ok());
    assert_eq!(launcher.calls.borrow().len(), 2);
    let exhausted = script(vec![(vec![], killed()), (vec![], killed())]);
    let got = CargoPass { launcher: &exhausted, host: &cancelled_by_warden, limits: limits(2), sources: None }.run(&small_pass(), &|_| {}, &|| false);
    assert!(matches!(&got, Err(Stop::Refused(refusal)) if refusal.wire.contains("after the host warden cancelled it") && refusal.text.de.contains("Host-Warden")));
    let plain = script(vec![(vec![], Exit { status: 101, signal: None, pid: 7, diagnostics: "error[E0000]".into() })]);
    let got = CargoPass { launcher: &plain, host: &machine(), limits: limits(3), sources: None }.run(&small_pass(), &|_| {}, &|| false);
    assert!(matches!(&got, Err(Stop::Refused(refusal)) if refusal.wire.contains("status 101") && refusal.wire.contains("error[E0000]")));
    assert_eq!(plain.calls.borrow().len(), 1);
}

#[test]
fn a_pass_stops_when_storage_is_short_or_the_caller_cancels() {
    let launcher = script(vec![]);
    let tight = Machine { headroom: 100.0, running: vec![Run { predicted_bytes: 100.0, written_bytes: 0.0 }], ..machine() };
    let got = CargoPass { launcher: &launcher, host: &tight, limits: limits(1), sources: None }.run(&small_pass(), &|_| {}, &|| false);
    assert!(matches!(&got, Err(Stop::Refused(refusal)) if refusal.wire.starts_with("Native build storage refused") && refusal.text.de.starts_with("Native-Build-Speicher abgelehnt")));
    assert!(launcher.calls.borrow().is_empty());
    assert_eq!(CargoPass { launcher: &launcher, host: &machine(), limits: limits(1), sources: None }.run(&small_pass(), &|_| {}, &|| true), Err(Stop::Cancelled));
}

#[test]
fn the_repo_cargo_launcher_streams_lines_reports_the_exit_and_obeys_cancellation() {
    let shell = if cfg!(windows) { None } else { Some(RepoCargoLauncher { program: "sh".into(), prefix: vec!["-c".into(), "printf 'one\\ntwo\\n'; echo oops >&2; exit 3".into(), "sh".into()], environment: Vec::new() }) };
    let Some(launcher) = shell else { return };
    let lines = RefCell::new(Vec::new());
    let exit = launcher.launch(&[], ".", &mut |row| lines.borrow_mut().push(row.to_owned()), &|| false).expect("exit");
    assert_eq!((exit.status, lines.borrow().clone(), exit.diagnostics.as_str()), (3, vec!["one".to_owned(), "two".to_owned()], "oops"));
    let slow = RepoCargoLauncher { program: "sh".into(), prefix: vec!["-c".into(), "sleep 30".into(), "sh".into()], environment: Vec::new() };
    assert_eq!(slow.launch(&[], ".", &mut |_| {}, &|| true), Err(Stop::Cancelled));
    let missing = RepoCargoLauncher::session("/nonexistent/repo-binary", "shared", "prototype");
    assert!(matches!(missing.launch(&[], ".", &mut |_| {}, &|| false), Err(Stop::Refused(_))));
}

#[test]
#[ignore = "builds a real plugin through the repo cargo session; run with -- --ignored"]
fn one_real_plugin_builds_through_the_rust_pass_and_its_component_is_digested() {
    use semio_plugin_build_driver_stages::plan::pass_plan::{component_pass_plan, discover, DiskTree, LeanPolicy, PlanInput};
    use semio_plugin_describe_emitter::contract::Mode;
    let root = std::fs::canonicalize(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../../..")).expect("repository root").to_string_lossy().into_owned();
    let found = discover(&DiskTree, &root, None, &|| false).expect("discovery");
    let id = std::env::var("SEMIO_E2E_PLUGIN").unwrap_or_else(|_| "dag".to_owned());
    let plan = component_pass_plan(&PlanInput { root: &root, plugin_ids: Some(&[id.clone()]), mode: Mode::Prototype, workspaces: &found, groups: None, inventory_complete: true }, LeanPolicy::shipped()).expect("plan");
    assert_eq!(plan.passes.len(), 1);
    let program = std::env::var("SEMIO_REPO_BIN").unwrap_or_else(|_| format!("{}/.local/bin/repo", std::env::var("HOME").expect("HOME")));
    struct Owned(std::path::PathBuf);
    impl Drop for Owned { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    let owned = Owned(std::env::temp_dir().join(format!("semio-rust-pass-e2e-{}", std::process::id())));
    let base = owned.0.to_string_lossy().into_owned();
    let (target, build) = (String::new(), String::new());
    let launcher = RepoCargoLauncher::session(&program, "shared", "prototype");
    let sources = GeneratedSources { workspace_root: root.clone(), runtime: program.clone(), records: Some(format!("{base}/records")), environment: Vec::new() };
    struct Disk;
    impl Host for Disk {
        fn now_ms(&self) -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64) }
        fn cancels(&self) -> Vec<CancelRecord> { Vec::new() }
        fn headroom_bytes(&self) -> f64 { 1.0e12 }
        fn running(&self) -> Vec<Run> { Vec::new() }
    }
    let pass = CargoPass { launcher: &launcher, host: &Disk, limits: Limits { reserve_bytes: 0.0, predicted_bytes: 0.0, attempts: 2, target_directory: target, build_directory: build, workspace_root: root.clone() }, sources: Some(&sources) };
    let built = pass.run(&plan.passes[0], &|text| eprintln!("{}", text.en), &|| false).expect("built");
    assert_eq!(built.len(), 1);
    let digest = semio_framework_hash::sha256_hex(&std::fs::read(&built[0].component).expect("component bytes"));
    eprintln!("E2E {id} {} sha256 {digest}", built[0].component);
    if let Ok(out) = std::env::var("SEMIO_E2E_OUT") { std::fs::write(out, format!("{}\n{digest}\n", built[0].component)).expect("digest file"); }
}

const TEMPFAIL_VECTORS: &str = include_str!("../../🧪️tests/component-tempfail.json");

#[test]
fn a_component_build_is_tempfail_only_by_the_shared_vectors() {
    let vectors = Json::parse(TEMPFAIL_VECTORS).expect("vectors");
    for row in rows(&vectors, "cases") {
        let others = TempfailOthers { cancelled: flag(row, "cancelled"), driver_failed: flag(row, "driverFailed"), stage_failed: flag(row, "stageFailed"), job_failed: flag(row, "jobFailed") };
        let failed: Vec<bool> = field(row, "failed").as_array().iter().map(|item| item.as_bool().unwrap_or(false)).collect();
        assert_eq!(component_pass_tempfail_only(&failed, &others), flag(row, "tempfailOnly"), "{}", row.compact());
    }
}

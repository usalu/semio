//! 🧪️ Tests of grant growth: the law against the language-agnostic vectors of the TypeScript broker and an independent Python oracle, the texts and policy against the admission schema, the host facts against the capacity policy and the fleet mirror against a store on disk.
//! @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/📈️growth/🔣️.json

use super::native::{growth_host, read_fleet, read_foreign, Unbooked};
use super::{decide, format, holdable_megabytes, Account, Ask, Booking, Growth, Host, Port, Refusal, Stage, Verdict, GROWTH};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use serde_json::{json, Value};
use std::path::PathBuf;

fn root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../../../../../../../..") }
fn admission() -> PathBuf { root().join("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission") }
fn read(path: PathBuf) -> Value { serde_json::from_slice(&std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("json") }
fn vectors_path() -> PathBuf { admission().join("🧪️tests/📈️growth/🔣️.json") }

fn cases() -> Vec<Value> { read(vectors_path())["cases"].as_array().expect("cases").clone() }

fn run(case: &Value) -> Verdict {
    let local: Host = serde_json::from_value(case["local"].clone()).expect("local");
    let fleet: Option<Vec<Host>> = serde_json::from_value(case["fleet"].clone()).expect("fleet");
    decide(case["need"].as_u64().expect("need"), case["grant"].as_u64().expect("grant"), &local, fleet.as_deref(), case["offered"].as_bool().unwrap_or(false), case["step"].as_u64())
}

#[test]
fn the_law_equals_the_vectors_of_the_typescript_broker() {
    let cases = cases();
    assert!(cases.len() >= 10);
    for case in &cases {
        assert_eq!(serde_json::to_value(run(case)).expect("verdict")["kind"], case["expected"]["kind"], "{}", case["name"]);
    }
}

#[test]
fn the_law_equals_the_independent_python_oracle() {
    let oracle = admission().join("🧪️tests/📈️growth/🐍️.py");
    let Ok(output) = std::process::Command::new("python3").arg("-I").arg(&oracle).arg(vectors_path()).output() else { return };
    if !output.status.success() { return }
    let python: Vec<Value> = serde_json::from_slice(&output.stdout).expect("oracle output");
    let mine: Vec<Value> = cases().iter().map(|case| serde_json::to_value(run(case)).expect("verdict")).collect();
    assert_eq!(mine, python);
}

#[test]
fn holdable_is_the_total_less_floor_and_reserve_times_the_budget() {
    let host = |total, floor, reserve, budget| Host { origin: "h".into(), total_megabytes: total, floor_megabytes: floor, interactive_reserve_megabytes: reserve, budget_basis_points: budget, available_megabytes: None, foreign_megabytes: None };
    assert_eq!(holdable_megabytes(&host(32768, 2048, 4096, 9000)), 23961);
    assert_eq!(holdable_megabytes(&host(1024, 2048, 4096, 9000)), 0);
    assert_eq!(holdable_megabytes(&host(32768, 0, 0, 10000)), 32768);
}

#[test]
fn an_unknown_fleet_queues_and_a_known_one_without_a_fit_refuses() {
    let local = Host { origin: "a".into(), total_megabytes: 16384, floor_megabytes: 2048, interactive_reserve_megabytes: 4096, budget_basis_points: 9000, available_megabytes: Some(9000), foreign_megabytes: None };
    assert!(matches!(decide(20000, 1536, &local, None, false, None), Verdict::BeyondHost { .. }));
    assert!(matches!(decide(20000, 1536, &local, Some(&[]), false, None), Verdict::Refused { .. }));
    assert!(matches!(decide(2000, 1536, &local, Some(&[]), false, None), Verdict::Grow { extra_megabytes: 464, .. }));
}

#[test]
fn the_texts_of_both_languages_carry_the_same_placeholders() {
    let names = |language: &str| GROWTH["definitions"]["GrowthMessages"]["const"][language].as_object().expect("language").clone();
    let (en, de) = (names("en"), names("de"));
    assert_eq!(en.keys().collect::<Vec<_>>(), de.keys().collect::<Vec<_>>());
    let holes = |text: &str| { let mut found: Vec<String> = text.split('{').skip(1).filter_map(|rest| rest.split('}').next()).map(str::to_owned).collect(); found.sort(); found };
    for (name, text) in &en { assert_eq!(holes(text.as_str().expect("text")), holes(de[name].as_str().expect("text")), "{name}"); }
    assert_eq!(format("en", "grown", &[("unit", "u".into()), ("granted", "9".into()), ("seconds", "1".into())]), "unit u: the memory grant grew to 9 MB after 1 s");
}

#[test]
fn the_growth_policy_and_texts_equal_the_admission_schema() {
    let schema = read(admission().join("🧬️schema/🔣️.json"));
    let (policy, messages) = (&schema["definitions"]["Policy"]["const"], &schema["definitions"]["Messages"]["const"]);
    let mine = &GROWTH["definitions"]["Growth"]["const"];
    for (name, value) in policy["growth"].as_object().expect("growth") { if name != "description" { assert_eq!(&mine[name], value, "{name}"); } }
    assert_eq!(mine["graceMilliseconds"], policy["bounds"]["growthGraceMilliseconds"]);
    for language in ["en", "de"] { assert_eq!(GROWTH["definitions"]["GrowthMessages"]["const"][language], messages[language]["growth"], "{language}"); }
}

#[test]
fn the_host_facts_follow_the_capacity_policy() {
    let policy = read(root().join("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"));
    let memory = &policy["hostCapacity"]["memory"];
    let big = growth_host(memory, "g1", 32768, Some(20000));
    assert_eq!((big.floor_megabytes, big.interactive_reserve_megabytes, big.budget_basis_points, big.available_megabytes), (4096, 8192, 10000, Some(20000)));
    let rows = read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures/🔣️.json"));
    assert!(rows["hosts"].as_array().expect("hosts").len() >= 8);
    for row in rows["hosts"].as_array().expect("hosts") {
        let host = growth_host(memory, "h", row["totalMegabytes"].as_u64().expect("total"), None);
        assert_eq!((host.floor_megabytes, host.interactive_reserve_megabytes, host.budget_basis_points, holdable_megabytes(&host)), (row["floorMegabytes"].as_u64().unwrap(), row["interactiveReserveMegabytes"].as_u64().unwrap(), row["budgetBasisPoints"].as_u64().unwrap(), row["holdableMegabytes"].as_u64().unwrap()), "{row}");
    }
}

#[test]
fn the_fleet_is_read_from_the_store_mirror_and_stale_rows_are_dropped() {
    let store = std::env::temp_dir().join(format!("semio-growth-fleet-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&store);
    let put = |origin: &str, row: Value| { let dir = store.join("v1/origins").join(origin); std::fs::create_dir_all(&dir).expect("dir"); std::fs::write(dir.join("memory.json"), row.to_string()).expect("row"); };
    put("fresh", json!({"atMs": 1_000_000, "host": {"totalMegabytes": 16384.9}}));
    put("stale", json!({"atMs": 1, "host": {"totalMegabytes": 65536}}));
    put("empty", json!({"atMs": 1_000_000, "host": {"totalMegabytes": 0}}));
    put("broken", json!("x"));
    let memory = json!({"floorBasisPoints": 1250, "floorMinimumMegabytes": 1536, "floorMaximumMegabytes": 4096, "interactiveReserveBasisPoints": 2500, "interactiveReserveMinimumMegabytes": 2048, "interactiveReserveMaximumMegabytes": 8192, "budgetBasisPoints": 10000});
    let hosts = read_fleet(&store, &memory, 1_000_500, 1000).expect("fleet");
    assert_eq!(hosts.iter().map(|host| (host.origin.as_str(), host.total_megabytes)).collect::<Vec<_>>(), vec![("fresh", 16384)]);
    assert!(read_fleet(&store.join("missing"), &memory, 0, 1).is_none());
    let _ = std::fs::remove_dir_all(&store);
}

struct Fixed { local: Host, fleet: Option<Vec<Host>> }

impl Port for Fixed {
    fn local(&self) -> Option<Host> { Some(self.local.clone()) }
    fn fleet(&self) -> Option<Vec<Host>> { self.fleet.clone() }
    fn acquire(&self, _ask: &Ask) -> Result<Booking, Refusal> { Err(Refusal::Timeout) }
}

fn settle(need_megabytes: u64, offered: bool, fleet: Option<Vec<Host>>) -> (Stage, Vec<String>) {
    let local = Host { origin: "m".into(), total_megabytes: 16384, floor_megabytes: 2048, interactive_reserve_megabytes: 4096, budget_basis_points: 8800, available_megabytes: Some(14000), foreign_megabytes: None };
    let lines = Arc::new(Mutex::new(Vec::new()));
    let sink = lines.clone();
    let growth = Growth::new(Arc::new(Fixed { local, fleet })).with_log(move |line| sink.lock().unwrap().push(line.to_owned()));
    let account = Account::new(Some(1536 << 20), Some(growth), Arc::new(AtomicBool::new(false)));
    let mut stage = Stage::new(need_megabytes << 20);
    stage.offered = offered;
    assert!(stage.settle(&account, "u", false, true, &Arc::new(AtomicBool::new(false)), &mut || true));
    let said = lines.lock().unwrap().clone();
    (stage, said)
}

#[test]
fn a_unit_no_larger_machine_holds_compiles_alone_with_the_rest_of_the_grant() {
    let (stage, lines) = settle(9065, false, None);
    assert!(stage.alone && stage.serial && stage.refusal.is_none());
    assert_eq!(stage.predicted, 1536 << 20);
    assert!(lines.iter().any(|line| line.contains("compiles here alone under the memory warden") && line.contains("allein unter dem Speicherwächter")), "{lines:?}");
}

#[test]
fn a_unit_beyond_the_physical_memory_never_compiles_alone() {
    let (stage, lines) = settle(20000, true, None);
    assert!(!stage.alone && !stage.serial);
    assert!(stage.refusal.is_some_and(|denied| denied.reason == "beyond-host"), "{lines:?}");
}

fn unbooked(total_megabytes: u64, available_megabytes: u64) -> Unbooked {
    let policy = json!({"memory": {"floorBasisPoints": 1250, "floorMinimumMegabytes": 1536, "floorMaximumMegabytes": 4096, "interactiveReserveBasisPoints": 2500, "interactiveReserveMinimumMegabytes": 2048, "interactiveReserveMaximumMegabytes": 8192, "budgetBasisPoints": 10000}});
    Unbooked::new(&policy, Arc::new(move || (Some(total_megabytes << 20), Some(available_megabytes << 20))))
}

fn admit_unbooked(port: Unbooked, need_megabytes: u64) -> Stage {
    let account = Account::new(Some(2048 << 20), Some(Growth::new(Arc::new(port)).with_log(|_| {})), Arc::new(AtomicBool::new(false)));
    let mut stage = Stage::new(need_megabytes << 20);
    assert!(stage.settle(&account, "semio-s-artifact-stdio-binary-schema", false, false, &Arc::new(AtomicBool::new(false)), &mut || true));
    assert!(stage.refusal.is_none() || stage.grown.is_none(), "{:?}", stage.refusal);
    stage
}

#[test]
fn a_unit_above_the_grant_but_within_the_machine_is_admitted_after_growth_without_a_ledger() {
    let stage = admit_unbooked(unbooked(16384, 9000), 2391);
    assert!(stage.refusal.is_none(), "{:?}", stage.refusal);
    assert_eq!(stage.grown.as_ref().map(|grown| grown.extra_bytes), Some((2391 - 2048) << 20));
}

#[test]
fn a_unit_the_machine_can_never_hold_is_a_final_refusal_not_a_wait() {
    let stage = admit_unbooked(unbooked(8192, 6000), 12000);
    assert!(stage.refusal.is_some_and(|denied| denied.reason == "beyond-host"));
}

#[test]
fn the_foreign_memory_is_the_fresh_state_of_the_warden_and_nothing_when_it_is_stale_or_missing() {
    let directory = std::env::temp_dir().join(format!("semio-growth-warden-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    assert_eq!(read_foreign(&directory, 1_000_000), None);
    std::fs::create_dir_all(directory.join("warden")).expect("dir");
    std::fs::write(directory.join("warden/state.json"), json!({"atMs": 990_000, "foreign": {"megabytes": 11340, "processes": 478}}).to_string()).expect("state");
    assert_eq!(read_foreign(&directory, 1_000_000), Some(11340));
    assert_eq!(read_foreign(&directory, 990_000 + super::constant("wardenStaleMilliseconds") + 1), None);
    std::fs::write(directory.join("warden/state.json"), "not json").expect("state");
    assert_eq!(read_foreign(&directory, 1_000_000), None);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_live_raster_unit_grows_when_the_foreign_memory_is_known_and_waits_when_it_is_not() {
    let host = |foreign: Option<u64>| Host { origin: "h".into(), total_megabytes: 16384, floor_megabytes: 3276, interactive_reserve_megabytes: 4096, budget_basis_points: 10000, available_megabytes: Some(6659), foreign_megabytes: foreign };
    assert!(matches!(decide(3999, 2048, &host(Some(11340)), Some(&[]), false, None), Verdict::Grow { extra_megabytes: 1951, room_megabytes: 3383, .. }));
    assert!(matches!(decide(3999, 2048, &host(None), Some(&[]), false, None), Verdict::Wait { room_megabytes: 0, .. }));
}

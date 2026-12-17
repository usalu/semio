//! 🧪 Proves the lane pool laws against the vectors of the unit cache pool model and the real lane directories, volumes and sizes of the platform.
//! @see ../../🧬️schema/🔣️.json

use crate as lanes;
use crate::{Acquire, Choice, PoolBounds, PoolLane, Request};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::PathBuf;

static POOL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🏊️pool-model/🔣️.json"));
static POOL_ADMISSION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🔣️.json"));
static FLAVOUR: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🌡️flavour-need/🔣️.json"));
static RESTART: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/⏳️restart-hold/🔣️.json"));
static ROOM: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| std::fs::read_to_string(native().join("🛤️lanes/🧪️tests/🧫️fixtures/🧱️room.json")).expect("room vectors"));
static COUNTED: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪦️lane-units/🧪️tests/🧫️fixtures/🔣️.json"));
static REAPING: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🧟️lane-reaping/🔣️.json"));
static RETENTION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🛡️product-retention/🔣️.json"));

fn native() -> std::path::PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
fn disk(relative: &str) -> String { std::fs::read_to_string(native().join(relative)).expect("fixture file") }
fn json(text: &str) -> Value { serde_json::from_str(text).expect("fixture") }
fn list<T: serde::de::DeserializeOwned>(value: &Value) -> Vec<T> { serde_json::from_value(value.clone()).expect("fixture list") }
fn scratch(name: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let path = std::env::temp_dir().join(format!("semio-lp-{name}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn request_of(row: &Value) -> Request {
    let source = if row["request"].is_null() { row } else { &row["request"] };
    Request { workspace: source["workspace"].as_str().map(str::to_owned), crate_key: source["crateKey"].as_str().unwrap_or("").to_owned(), owner: source["owner"].as_str().map(str::to_owned), flavour: source["flavour"].as_str().map(str::to_owned), share: source["share"].as_bool().unwrap_or(false) }
}

fn choice_of(choice: &Choice) -> Value {
    match choice {
        Choice::Warm(id) | Choice::Kin(id) | Choice::Lru(id) => serde_json::json!({"kind": choice.kind(), "id": id}),
        Choice::Busy(Some(id)) => serde_json::json!({"kind": "busy", "twin": id}),
        _ => serde_json::json!({"kind": choice.kind()}),
    }
}

fn lanes_of(value: &Value) -> Vec<PoolLane> { list(value) }

#[test]
fn the_pool_laws_equal_the_typescript_vectors() {
    for row in json(&POOL)["acquire"].as_array().unwrap() {
        let bounds: PoolBounds = serde_json::from_value(row["bounds"].clone()).unwrap();
        let unavailable: BTreeSet<String> = row["unavailable"].as_array().map(|list| list.iter().filter_map(|id| id.as_str().map(str::to_owned)).collect()).unwrap_or_default();
        let chosen = lanes::plan_acquire(&lanes_of(&row["lanes"]), &request_of(row), &bounds, &unavailable);
        assert_eq!(choice_of(&chosen)["kind"], row["expect"]["kind"], "{}", row["id"]);
        if let Some(id) = row["expect"].get("id") { assert_eq!(&choice_of(&chosen)["id"], id, "{}", row["id"]); }
    }
    for row in json(&POOL)["trim"].as_array().unwrap() {
        let bounds: PoolBounds = serde_json::from_value(row["bounds"].clone()).unwrap();
        let requested: Vec<String> = row.get("requested").map(list).unwrap_or_default();
        let victims = lanes::plan_trim(&lanes_of(&row["lanes"]), &bounds, &requested, row["pressure"].as_bool().unwrap_or(false));
        assert_eq!(serde_json::json!(victims), row["expect"], "{}", row["id"]);
    }
    for row in json(&POOL_ADMISSION)["acquire"].as_array().unwrap() {
        let bounds: PoolBounds = serde_json::from_value(row["bounds"].clone()).unwrap();
        let chosen = lanes::plan_acquire(&lanes_of(&row["lanes"]), &request_of(row), &bounds, &BTreeSet::new());
        assert_eq!(choice_of(&chosen)["kind"], row["expect"]["kind"], "{}", row["id"]);
        if row["expect"]["kind"] == "kin" { assert_eq!(choice_of(&chosen)["id"], row["expect"]["id"], "{}", row["id"]); }
    }
    for row in json(&POOL_ADMISSION)["duplicates"].as_array().unwrap() {
        let requested: Vec<String> = row.get("requested").map(list).unwrap_or_default();
        assert_eq!(serde_json::json!(lanes::plan_duplicates(&lanes_of(&row["lanes"]), &requested)), row["expect"], "{}", row["id"]);
    }
    for row in json(&POOL_ADMISSION)["trim"].as_array().unwrap() {
        let bounds: PoolBounds = serde_json::from_value(row["bounds"].clone()).unwrap();
        let requested: Vec<String> = row.get("requested").map(list).unwrap_or_default();
        assert_eq!(serde_json::json!(lanes::plan_trim(&lanes_of(&row["lanes"]), &bounds, &requested, row["pressure"].as_bool().unwrap_or(false))), row["expect"], "{}", row["id"]);
    }
    for row in json(&FLAVOUR)["need"].as_array().unwrap() {
        assert_eq!(lanes::pool_need_bytes(&lanes_of(&row["lanes"])), row["expect"].as_u64().unwrap(), "{}", row["id"]);
    }
    for row in json(&FLAVOUR)["trim"].as_array().unwrap() {
        let bounds: PoolBounds = serde_json::from_value(row["bounds"].clone()).unwrap();
        let requested: Vec<String> = row.get("requested").map(list).unwrap_or_default();
        assert_eq!(serde_json::json!(lanes::plan_trim(&lanes_of(&row["lanes"]), &bounds, &requested, row["pressure"].as_bool().unwrap_or(false))), row["expect"], "{}", row["id"]);
    }
}

#[test]
fn retention_and_recency_equal_the_typescript_vectors() {
    for row in json(&RESTART)["retained"].as_array().unwrap().iter().chain(json(&RETENTION)["retained"].as_array().unwrap()) {
        let retained = lanes::lane_retained(row["id"].as_str().unwrap(), row["lastUsedMs"].as_u64().unwrap(), row["nowMs"].as_u64().unwrap(), row["holdUntilMs"].as_u64());
        assert_eq!(retained, row["expect"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn the_keys_of_lanes_are_stable_digests() {
    let names = |list: &[&str]| list.iter().map(|name| name.to_string()).collect::<Vec<_>>();
    assert_eq!(lanes::crate_key(&[]), "*");
    assert_eq!(lanes::crate_key(&names(&["b", "a", "a"])), lanes::crate_key(&names(&["a", "b"])));
    assert_eq!(lanes::crate_key(&names(&["a"])).len(), 12);
    assert_eq!(lanes::target_namespace(1, ".", "t").len(), "t-".len() + 8);
    assert_eq!(lanes::workspace_key(std::path::Path::new("/a/./b")), lanes::workspace_key(std::path::Path::new("/a/b")));
}

fn shared<'a>(crates: &'a [String]) -> Acquire<'a> { Acquire { share: true, ..acquire(crates) } }

#[test]
fn a_request_without_incremental_state_continues_in_the_lane_of_another_crate_set() {
    let root = scratch("kin");
    let (one, two, three) = (vec!["a".to_owned()], vec!["b".to_owned()], vec!["c".to_owned()]);
    let first = lanes::acquire_pooled_lane(&root, &acquire(&one), &|| false, &mut |_| {}).unwrap().unwrap();
    let id = first.paths.id.clone();
    first.release();
    let apart = lanes::acquire_pooled_lane(&root, &acquire(&two), &|| false, &mut |_| {}).unwrap().unwrap();
    assert_eq!(apart.choice.as_str(), "new");
    assert_ne!(apart.paths.id, id);
    let apart_id = apart.paths.id.clone();
    apart.release();
    let kin = lanes::acquire_pooled_lane(&root, &shared(&three), &|| false, &mut |_| {}).unwrap().unwrap();
    assert_eq!(kin.choice.as_str(), "kin");
    assert!(kin.paths.id == id || kin.paths.id == apart_id);
    assert_eq!(lanes::read_lane(&root, &kin.paths.id).unwrap().crates, Some(three.clone()));
    let four = vec!["d".to_owned()];
    let beside = lanes::acquire_pooled_lane(&root, &shared(&four), &|| false, &mut |_| {}).unwrap().unwrap();
    assert_ne!(beside.paths.id, kin.paths.id);
    assert_eq!(beside.choice.as_str(), "kin");
    beside.release();
    kin.release();
}

fn acquire<'a>(crates: &'a [String]) -> Acquire<'a> {
    Acquire { share: false, workspace: None, crates, quota_bytes: 1 << 40, capacity_bytes: 1 << 42, ledger: None, owner: None, flavour: None, fresh: false, host: &|| None }
}

#[test]
fn one_lane_belongs_to_one_process_and_warm_lanes_return() {
    let root = scratch("lanes");
    let crates = vec!["a".to_owned()];
    let first = lanes::acquire_pooled_lane(&root, &acquire(&crates), &|| false, &mut |_| {}).unwrap().unwrap();
    let second = lanes::acquire_pooled_lane(&root, &acquire(&crates), &|| false, &mut |_| {}).unwrap().unwrap();
    assert_ne!(first.paths.id, second.paths.id);
    assert_eq!((first.choice.as_str(), second.choice.as_str()), ("new", "new"));
    let id = second.paths.id.clone();
    second.release();
    let third = lanes::acquire_pooled_lane(&root, &acquire(&crates), &|| false, &mut |_| {}).unwrap().unwrap();
    assert_eq!((third.paths.id.as_str(), third.choice.as_str()), (id.as_str(), "warm"));
    assert_eq!(lanes::read_lane(&root, &id).unwrap().crates, Some(crates.clone()));
    third.release();
    first.release();
    assert!(lanes::remove_lane(&root, &id));
    assert!(!lanes::lane_paths(&root, &id).unwrap().base.exists());
}

#[test]
fn a_cancelled_wait_takes_no_lane() {
    let root = scratch("cancel");
    assert!(lanes::acquire_pooled_lane(&root, &acquire(&[]), &|| true, &mut |_| {}).unwrap().is_none());
}

#[test]
fn the_volume_and_lane_sizes_are_measured_for_real() {
    let directory = scratch("size");
    let (total, free) = lanes::volume_bytes(&directory).expect("the platform reports the volume");
    assert!(total > 0 && free <= total);
    #[cfg(unix)]
    {
        let text = std::process::Command::new("df").args(["-Pk"]).arg(&directory).output().unwrap();
        let columns: Vec<String> = String::from_utf8_lossy(&text.stdout).lines().last().unwrap().split_whitespace().map(str::to_owned).collect();
        let reported: u64 = columns[1].parse::<u64>().unwrap() * 1024;
        assert!(reported.abs_diff(total) <= reported / 50, "df says {reported}, FFI says {total}");
    }
    let root = directory.join("u");
    let crates = vec!["m".to_owned()];
    let lane = lanes::acquire_pooled_lane(&root, &acquire(&crates), &|| false, &mut |_| {}).unwrap().unwrap();
    std::fs::write(lane.paths.target.join("a.bin"), vec![0u8; 1000]).unwrap();
    std::fs::create_dir_all(lane.paths.target.join("debug").join("incremental")).unwrap();
    std::fs::write(lane.paths.target.join("debug").join("incremental").join("s.bin"), vec![0u8; 300]).unwrap();
    let id = lane.paths.id.clone();
    let recorded = lanes::record_lane_size(&root, &id).unwrap();
    assert!(recorded >= 1000 && lanes::lane_bytes(&root, &id) == Some(recorded));
    let (all, incremental) = lanes::measure_directory(&lane.paths.base);
    assert!(all - incremental >= recorded);
    assert_eq!(incremental, 300);
    lane.release();
    assert_eq!(lanes::flavour_of_mode("prototype").as_deref(), Some("prototype"));
    assert_eq!(lanes::flavour_of_mode("Bad Mode"), None);
}

#[test]
fn the_embedded_unit_cache_subset_equals_the_full_schema() {
    let native = json(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧬️schema/🔣️.json")).expect("lanes schema"));
    let unit = json(&disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json"));
    let covered = |subset: &Value, full: &Value| subset.as_object().unwrap().iter().all(|(key, value)| full.get(key).is_some_and(|other| match (value, other) { (Value::Object(_), Value::Object(_)) => value.as_object().unwrap().iter().all(|(inner, part)| other.get(inner) == Some(part)), _ => value == other }));
    assert!(covered(&native["definitions"]["UnitCache"]["const"], &unit["definitions"]["Policy"]["const"]));
}

#[test]
fn a_lane_follows_the_incremental_mode_of_the_policy_for_every_subcommand_like_the_typescript_twin() {
    let vectors = json(&disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🌱️incremental-mode/🧪️tests/🔣️.json"));
    for row in vectors["rows"].as_array().unwrap() {
        let (variable, value) = lanes::incremental_environment(row["subcommand"].as_str());
        assert_eq!((variable, value), (row["variable"].as_str().unwrap(), row["value"].as_str().unwrap()), "{}", row["name"]);
    }
}

fn room_of(row: &Value) -> Value {
    let lanes = lanes::bounded_pool(&lanes_of(&row["lanes"]));
    let bounds: PoolBounds = serde_json::from_value(row["bounds"].clone()).unwrap();
    let need = &row["need"];
    let requested: Vec<String> = list(&need["requested"]);
    let volume = need["volume"].as_array().map(|pair| (pair[0].as_u64().unwrap(), pair[1].as_u64().unwrap()));
    let room = lanes::plan_room(&lanes, &bounds, &lanes::Need { capacity_bytes: need["capacityBytes"].as_u64().unwrap(), requested: &requested, flavour: need["flavour"].as_str(), wanted_bytes: need["wantedBytes"].as_u64().unwrap(), placing: need["placing"].as_bool().unwrap(), volume, floor_bytes: need["floorBytes"].as_u64().unwrap_or(0), host_free_bytes: need["hostFreeBytes"].as_u64() });
    serde_json::json!({
        "victims": room.victims,
        "shortage": room.shortage.map(|row| serde_json::json!({"wantedBytes": row.wanted_bytes, "keptBytes": row.kept_bytes, "capacityBytes": row.capacity_bytes, "freeBytes": row.free_bytes, "reclaimableBytes": row.reclaimable_bytes, "growthBytes": row.growth_bytes})),
        "waiting": room.waiting.map(|row| serde_json::json!({"wantedBytes": row.wanted_bytes, "keptBytes": row.kept_bytes, "capacityBytes": row.capacity_bytes, "freeBytes": row.free_bytes, "reclaimableBytes": row.reclaimable_bytes, "growthBytes": row.growth_bytes})),        "cannotHold": room.cannot_hold.map(|(need, high)| serde_json::json!({"needBytes": need, "highBytes": high})),
    })
}

#[test]
fn a_lane_that_fits_alone_waits_for_running_lanes_and_one_that_never_fits_is_refused_like_the_typescript_twin() {
    let vectors = json(&ROOM);
    let rows = vectors["verdict"].as_array().unwrap();
    assert!(rows.len() >= 7);
    for row in rows {
        let free = row["freeBytes"].as_u64();
        let verdict = lanes::room_verdict(row["wantedBytes"].as_u64().unwrap(), row["keptBytes"].as_u64().unwrap(), row["reclaimableBytes"].as_u64().unwrap(), row["capacityBytes"].as_u64().unwrap(), free, 0);
        let name = match verdict { lanes::Verdict::Place => "place", lanes::Verdict::Wait => "wait", lanes::Verdict::Refuse => "refuse" };
        assert_eq!(name, row["expect"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn the_room_the_pool_makes_equals_the_typescript_vectors() {
    let vectors = json(&ROOM);
    assert!(vectors["room"].as_array().unwrap().len() >= 15);
    for row in vectors["room"].as_array().unwrap() { assert_eq!(room_of(row), row["expect"], "{}", row["name"]); }
    for row in vectors["expected"].as_array().unwrap() { assert_eq!(lanes::lane_expected_bytes(&lanes_of(&row["lanes"]), row["flavour"].as_str(), row["crateKey"].as_str()), row["expect"].as_u64().unwrap(), "{}", row["name"]); }
}

#[test]
fn the_counted_builds_equal_the_typescript_vectors_and_an_interruption_survives_the_next_build() {
    for row in json(&COUNTED)["counted"].as_array().unwrap() {
        let numbers = |name: &str| -> Vec<u64> { list(&row[name]) };
        assert_eq!(serde_json::json!(lanes::counted_builds(&numbers("startedMs"), &numbers("interruptedMs"))), row["expected"], "{}", row["name"]);
    }
    let root = scratch("builds");
    let crates = vec!["a".to_owned()];
    let first = lanes::acquire_pooled_lane(&root, &acquire(&crates), &|| false, &mut |_| {}).unwrap().unwrap();
    let id = first.paths.id.clone();
    let started = lanes::read_builds(&root, &id);
    assert_eq!(started.len(), 1);
    lanes::record_lane_interruption(&root, &id, started[0]);
    lanes::record_lane_interruption(&root, &id, started[0] + 1);
    assert!(lanes::read_builds(&root, &id).is_empty());
    first.release();
    std::thread::sleep(std::time::Duration::from_millis(3));
    let second = lanes::acquire_pooled_lane(&root, &acquire(&crates), &|| false, &mut |_| {}).unwrap().unwrap();
    assert_eq!(second.paths.id, id);
    let counted = lanes::read_builds(&root, &id);
    assert_eq!(counted.len(), 1);
    assert_ne!(counted[0], started[0]);
    let text = std::fs::read_to_string(lanes::lane_paths(&root, &id).unwrap().builds).unwrap();
    assert_eq!(json(&text)["interruptedMs"], serde_json::json!([started[0]]));
    second.release();
}

#[test]
fn a_twin_lane_is_waited_for_as_long_as_it_lives() {
    let twin = |claimed: bool| PoolLane { id: "t".into(), claimed, last_used_ms: 1, crate_key: "k".into(), owner: Some("s|a".into()), ..PoolLane::default() };
    let asked = Request { crate_key: "k".into(), owner: Some("s|a".into()), ..Request::default() };
    let bounds = lanes::pool_bounds(1 << 40);
    assert_eq!(lanes::plan_acquire(&[twin(true)], &asked, &bounds, &BTreeSet::new()), Choice::Busy(Some("t".into())));
    assert_eq!(lanes::plan_acquire(&[twin(false)], &asked, &bounds, &BTreeSet::new()), Choice::Warm("t".into()));
    assert!(lanes::pool_quota_bytes(1 << 30, None) > 0);
    let policy = &json(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧬️schema/🔣️.json")).unwrap())["definitions"]["UnitCache"]["const"]["pool"];
    assert!(policy.get("twinWaitMilliseconds").is_none());
}

#[test]
fn every_pool_message_has_both_languages_with_the_same_placeholders_and_the_shared_one_equals_the_typescript_text() {
    let native = json(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧬️schema/🔣️.json")).unwrap());
    let messages = native["definitions"]["Messages"]["const"].as_object().unwrap();
    let holes = |text: &str| { let mut found: Vec<String> = text.split('{').skip(1).filter_map(|rest| rest.split('}').next()).map(str::to_owned).collect(); found.sort(); found };
    for (name, row) in messages { assert_eq!(holes(row["en"].as_str().unwrap()), holes(row["de"].as_str().unwrap()), "{name}"); }
    let unit = json(&disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json"));
    assert_eq!(messages["poolCannotHold"], unit["definitions"]["Messages"]["const"]["poolCannotHold"]);
    let (english, german) = lanes::bilingual(&native["definitions"]["Messages"]["const"], "poolRefused", &[("wantedMib", "7".into())]);
    assert!(english.contains("about 7 MiB") && german.contains("etwa 7 MiB"));
}

fn grow(lane: &lanes::PooledLane, bytes: usize) { std::fs::write(lane.paths.target.join("grown.bin"), vec![1u8; bytes]).unwrap(); }
fn exists(root: &std::path::Path, id: &str) -> bool { lanes::lane_paths(root, id).unwrap().base.exists() }
fn take(root: &std::path::Path, name: &str, capacity: u64, ledger: &std::path::Path, said: &mut Vec<String>) -> std::io::Result<Option<lanes::PooledLane>> {
    let crates = vec![name.to_owned()];
    let request = Acquire { share: false, workspace: None, crates: &crates, quota_bytes: lanes::pool_quota_bytes(capacity, None), capacity_bytes: capacity, ledger: Some(ledger.to_owned()), owner: None, flavour: None, fresh: false, host: &|| None };
    lanes::acquire_pooled_lane(root, &request, &|| false, &mut |fact| if let lanes::Report::Pool { text } = fact { said.push(text.to_owned()) })
}

#[test]
fn placement_retries_use_the_current_host_disk_sample() {
    let corpus = json(include_str!("../🧫️fixtures/host-placement-refresh.json"));
    let number = |name| corpus[name].as_u64().unwrap();
    let capacity = number("capacityBytes");
    let floor = number("floorBytes");
    for row in corpus["cases"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let base = scratch(id);
        let (root, ledger) = (base.join("u"), base.join("timing").join("cargo-phases.jsonl"));
        let mut said = Vec::new();
        let first = take(&root, "a", capacity, &ledger, &mut said).unwrap().unwrap();
        grow(&first, number("heldBytes") as usize);
        first.release();
        let held = take(&root, "a", capacity, &ledger, &mut said).unwrap().unwrap();
        let crates = vec!["b".to_owned()];
        let reads = std::cell::Cell::new(0);
        let samples: Vec<u64> = list(&row["freeBytes"]);
        let observer = || {
            let at = reads.get();
            let free_bytes = samples[at];
            reads.set(at + 1);
            let verdict = lanes::room_verdict(number("wantedBytes"), number("heldBytes"), 0, capacity, Some(free_bytes), floor);
            assert_eq!(format!("{verdict:?}").to_lowercase(), row["verdicts"][at].as_str().unwrap(), "{id}");
            Some(lanes::HostDisk { free_bytes, floor_bytes: floor })
        };
        let request = Acquire { capacity_bytes: capacity, quota_bytes: lanes::pool_quota_bytes(capacity, None), host: &observer, ..acquire(&crates) };
        let outcome = row["outcome"].as_str().unwrap();
        let mut take_next = || lanes::acquire_pooled_lane(&root, &request,
            &|| outcome == "cancelled" && reads.get() == samples.len(),
            &mut |fact| if let lanes::Report::Pool { text } = fact { said.push(text.to_owned()); });
        let result = take_next();
        match outcome {
            "placed" => result.unwrap().unwrap().release(),
            "refused" => assert_eq!(result.err().unwrap().kind(), std::io::ErrorKind::StorageFull, "{id}"),
            "retried" => {
                assert_eq!(result.err().unwrap().kind(), std::io::ErrorKind::StorageFull, "{id}");
                take_next().unwrap().unwrap().release();
            }
            "cancelled" => assert!(result.unwrap().is_none(), "{id}"),
            _ => panic!("unexpected fixture outcome: {outcome}"),
        }
        assert_eq!(reads.get(), samples.len(), "{id}");
        assert!(exists(&root, &held.paths.id), "{id}");
        assert_eq!(lanes::lane_ids(&root).len(), if matches!(outcome, "placed" | "retried") { 2 } else { 1 }, "{id}");
        held.release();
        std::fs::remove_dir_all(base).unwrap();
    }
}

fn ledger_points(ledger: &std::path::Path) -> Vec<(String, String, String)> {
    std::fs::read_to_string(ledger).unwrap_or_default().lines().map(|line| { let row = json(line); (row["command"].as_str().unwrap().to_owned(), row["phase"].as_str().unwrap().to_owned(), row["point"].as_str().unwrap().to_owned()) }).collect()
}

#[test]
#[ignore = "driven by the_capacity_environment_bounds_the_pool with SEMIO_CARGO_LANE_CAPACITY_BYTES set"]
fn child_the_pool_makes_room_before_a_lane_is_placed_and_after_it_ran() {
    let base = scratch("room");
    let (root, ledger) = (base.join("u"), base.join("timing").join("cargo-phases.jsonl"));
    let capacity = lanes::capacity_of(&root);
    assert_eq!(capacity, 1_000_000);
    let mut said = Vec::new();
    let pause = || std::thread::sleep(std::time::Duration::from_millis(5));
    let first = take(&root, "a", capacity, &ledger, &mut said).unwrap().unwrap();
    grow(&first, 100_000);
    let first_id = first.paths.id.clone();
    first.release();
    pause();
    let second = take(&root, "b", capacity, &ledger, &mut said).unwrap().unwrap();
    grow(&second, 100_000);
    let second_id = second.paths.id.clone();
    second.release();
    pause();
    assert!(said.is_empty() && lanes::lane_bytes(&root, &first_id).unwrap() >= 100_000);
    let third = take(&root, "c", capacity, &ledger, &mut said).unwrap().unwrap();
    assert!(!exists(&root, &first_id) && exists(&root, &second_id), "the least recently used idle lane makes room before the new lane is placed");
    assert!(said.len() == 1 && said[0].contains(" / ") && said[0].contains("removed 1 idle lane"), "{said:?}");
    let third_id = third.paths.id.clone();
    third.release();
    pause();
    let fourth = take(&root, "d", capacity, &ledger, &mut said).unwrap().unwrap();
    grow(&fourth, 200_000);
    let fourth_id = fourth.paths.id.clone();
    fourth.release();
    assert!(!exists(&root, &second_id) && exists(&root, &third_id) && exists(&root, &fourth_id), "the lane that grew while it ran stays and the oldest idle lane goes on release");
    pause();
    let held = take(&root, "d", capacity, &ledger, &mut said).unwrap().unwrap();
    assert_eq!((held.paths.id.as_str(), held.choice.as_str()), (fourth_id.as_str(), "warm"));
    let fifth = take(&root, "e", capacity, &ledger, &mut said).unwrap().unwrap();
    assert!(exists(&root, &fourth_id) && !exists(&root, &third_id), "a live lane is never removed");
    fifth.release();
    held.release();
    let points = ledger_points(&ledger);
    assert!(points.len() >= 3 && points.iter().all(|row| row == &("cargo:lane-pool".to_owned(), "store".to_owned(), "end".to_owned())), "{points:?}");
}

#[test]
#[ignore = "driven by the_capacity_environment_bounds_the_pool with SEMIO_CARGO_LANE_CAPACITY_BYTES set"]
fn child_a_lane_that_fits_alone_waits_for_the_running_lane_and_one_that_never_fits_is_refused() {
    let base = scratch("refuse");
    let (root, ledger) = (base.join("u"), base.join("timing").join("cargo-phases.jsonl"));
    let capacity = lanes::capacity_of(&root);
    assert_eq!(capacity, 150_000);
    let mut said = Vec::new();
    let first = take(&root, "a", capacity, &ledger, &mut said).unwrap().unwrap();
    grow(&first, 100_000);
    let id = first.paths.id.clone();
    first.release();
    let held = take(&root, "a", capacity, &ledger, &mut said).unwrap().unwrap();
    let refused = take(&root, "b", 50_000, &ledger, &mut said).err().expect("a lane larger than the image is refused for good");
    let text = refused.to_string();
    assert!(refused.kind() == std::io::ErrorKind::StorageFull && text.contains(" / ") && text.contains("cannot hold a new lane") && text.contains("kann keine neue Lane halten"), "{text}");
    assert!(exists(&root, &id) && lanes::lane_ids(&root).len() == 1, "nothing was removed and no lane was placed for the refused lane");
    let polls = std::cell::Cell::new(0u32);
    let crates = vec!["b".to_owned()];
    let request = Acquire { share: false, workspace: None, crates: &crates, quota_bytes: lanes::pool_quota_bytes(capacity, None), capacity_bytes: capacity, ledger: Some(ledger.clone()), owner: None, flavour: None, fresh: false, host: &|| None };
    let mut told = Vec::new();
    let waited = lanes::acquire_pooled_lane(&root, &request, &|| { polls.set(polls.get() + 1); polls.get() > 3 }, &mut |fact| if let lanes::Report::Pool { text } = fact { told.push(text.to_owned()) });
    assert!(waited.unwrap().is_none(), "a lane that fits alone waits for the running lane and holds nothing while it waits");
    assert_eq!(told.len(), 1, "the wait is said once: {told:?}");
    assert!(told[0].contains(" / ") && told[0].contains("waits for room") && told[0].contains("wartet auf Platz"), "{}", told[0]);
    assert!(exists(&root, &id) && lanes::lane_ids(&root).len() == 1, "nothing was removed and no lane was placed");
    held.release();
    let ok = take(&root, "b", 10_000_000, &ledger, &mut said).unwrap();
    assert!(ok.is_some(), "the same pool holds the lane when the capacity allows it");
}

fn child(name: &str, capacity: &str) {
    let output = std::process::Command::new(std::env::current_exe().unwrap()).env(lanes::protocol("capacityEnvironment").as_str().unwrap(), capacity).args(["--ignored", "--exact", &format!("pool_tests::{name}"), "--test-threads=1"]).output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{}", String::from_utf8_lossy(&output.stdout));
}

#[test]
fn the_capacity_environment_bounds_the_pool() {
    child("child_the_pool_makes_room_before_a_lane_is_placed_and_after_it_ran", "1000000");
    child("child_a_lane_that_fits_alone_waits_for_the_running_lane_and_one_that_never_fits_is_refused", "150000");
}

fn orphan_grace() -> u64 {
    let native: Value = json(&std::fs::read_to_string(native().join("🛤️lanes/🧬️schema/🔣️.json")).unwrap());
    native["definitions"]["UnitCache"]["const"]["pool"]["orphanGraceMilliseconds"].as_u64().unwrap()
}

fn ids(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect() }

#[test]
fn the_reaping_laws_equal_the_typescript_vectors() {
    let corpus = json(&REAPING);
    let grace = corpus["graceMilliseconds"].as_u64().unwrap();
    assert_eq!(grace, orphan_grace());
    for row in corpus["orphans"].as_array().unwrap() {
        let probes: Vec<lanes::OrphanProbe> = row["lanes"].as_array().unwrap().iter().map(|lane| lanes::OrphanProbe { id: lane["id"].as_str().unwrap().to_owned(), recorded: lane["recorded"].as_bool().unwrap(), claimed: lane["claimed"].as_bool().unwrap(), last_used_ms: lane["lastUsedMs"].as_u64().unwrap() }).collect();
        assert_eq!(lanes::plan_orphan_lanes(&probes, row["nowMs"].as_u64().unwrap(), grace), ids(&row["expect"]), "{}", row["id"]);
    }
    for row in corpus["cap"].as_array().unwrap() {
        assert_eq!(lanes::plan_workspace_cap(&lanes_of(&row["lanes"]), row["maximum"].as_u64().unwrap() as usize, &ids(&row["requested"])), ids(&row["expect"]), "{}", row["id"]);
    }
    for row in corpus["space"].as_array().unwrap() {
        assert_eq!(lanes::plan_space_eviction(&lanes_of(&row["lanes"]), &ids(&row["requested"])), ids(&row["expect"]), "{}", row["id"]);
    }
}

#[test]
fn an_orphaned_lane_is_reaped_and_a_recorded_or_young_lane_never() {
    let root = scratch("reap");
    let grace = orphan_grace();
    let now = lanes::now_ms();
    let paths = lanes::lane_paths(&root, "porphan1").unwrap();
    std::fs::create_dir_all(&paths.base).unwrap();
    std::fs::write(paths.base.join("stale.bin"), b"x").unwrap();
    let entered = lanes::enter_lane(&root, "precord1", None, None, None, None).unwrap();
    entered.release();
    let shed = lanes::reap_orphan_lanes(&root, now + 2 * grace);
    assert_eq!(shed.lanes, vec!["porphan1".to_owned()]);
    assert!(lanes::lane_paths(&root, "precord1").unwrap().base.exists());
    assert!(lanes::reap_orphan_lanes(&root, now + 2 * grace).lanes.is_empty());
    let young = lanes::lane_paths(&root, "pfresh01").unwrap();
    std::fs::create_dir_all(&young.base).unwrap();
    assert!(lanes::reap_orphan_lanes(&root, lanes::now_ms()).lanes.is_empty());
    assert!(young.base.exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_short_host_evicts_idle_lanes_oldest_first_and_never_the_lane_a_process_holds() {
    let root = scratch("evict");
    for id in ["pc000001", "pc000002", "pc000003"] {
        lanes::enter_lane(&root, id, None, Some(&[id.to_owned()]), None, None).unwrap().release();
    }
    let held = lanes::enter_lane(&root, "pc000000", None, Some(&["pc000000".to_owned()]), None, None).unwrap();
    let free = std::cell::Cell::new(1u64 << 30);
    let shed = lanes::evict_idle_for_space(&root, lanes::now_ms(), &[], 8 << 30, &mut || { let now = free.get(); free.set(now + (4 << 30)); now });
    assert_eq!(shed.lanes.len(), 2);
    assert!(lanes::lane_paths(&root, "pc000000").unwrap().base.exists());
    held.release();
    let _ = std::fs::remove_dir_all(&root);
}

static HOLDER_IDLE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🫀️holder-idle/🔣️.json"));

#[test]
fn holder_lease_agrees_with_the_unit_cache_corpus_and_frees_an_idle_alive_holder() {
    let corpus = json(&HOLDER_IDLE);
    for row in corpus["leaseVectors"].as_array().unwrap() {
        let leased = lanes::holder_leased(row["activityAgeMs"].as_u64().unwrap(), row["activeDescendants"].as_u64().unwrap(), row["idleMilliseconds"].as_u64().unwrap());
        assert_eq!(leased, row["leased"].as_bool().unwrap(), "{}", row["name"]);
    }
    for row in corpus["tableVectors"].as_array().unwrap() {
        let rows = lanes::parse_process_table(row["table"].as_str().unwrap());
        assert_eq!(lanes::active_descendants(&rows, row["root"].as_u64().unwrap()), row["activeDescendants"].as_u64().unwrap(), "{}", row["name"]);
    }
    let root = scratch("holder-idle");
    let held = lanes::enter_lane(&root, "pc000001", None, None, None, None).expect("enter");
    let paths = lanes::lane_paths(&root, "pc000001").unwrap();
    let own = u64::from(std::process::id());
    let later = lanes::now_ms() + 2 * 7_200_000;
    assert!(lanes::lane_live_with(&paths, lanes::now_ms(), || vec![(own, 1, "S".to_owned())]));
    assert!(!lanes::lane_live_with(&paths, later, || vec![(own, 1, "S".to_owned())]));
    assert!(lanes::lane_live_with(&paths, later, || vec![(own, 1, "S".to_owned()), (own + 1, own, "R".to_owned())]));
    assert!(lanes::lane_live_with(&paths, later, Vec::new));
    held.release();
    let _ = std::fs::remove_dir_all(&root);
}

fn host_room_vectors() -> Value { json(&disk("🛤️lanes/🧪️tests/🧫️fixtures/💽️host-room.json")) }

#[test]
fn the_room_of_the_pool_is_the_free_disk_above_the_recovery_floor_and_running_lanes_owe_only_what_they_have_not_written_like_the_oracle() {
    let vectors = host_room_vectors();
    assert!(vectors["room"].as_array().unwrap().len() >= 10);
    for row in vectors["room"].as_array().unwrap() {
        let mut row = row.clone();
        row["bounds"] = vectors["bounds"].clone();
        assert_eq!(room_of(&row), row["expect"], "{}", row["name"]);
    }
    for row in vectors["owed"].as_array().unwrap() { assert_eq!(lanes::owed_bytes(row["expected"].as_u64().unwrap(), row["recorded"].as_u64(), row["written"].as_u64()), row["expect"].as_u64().unwrap(), "{}", row["name"]); }
    for row in vectors["host"].as_array().unwrap() {
        let found = lanes::host_disk_of(&row["publication"], row["now"].as_u64().unwrap()).map(|host| serde_json::json!({"freeBytes": host.free_bytes, "floorBytes": host.floor_bytes}));
        assert_eq!(found.unwrap_or(Value::Null), row["expect"], "{}", row["name"]);
    }
}

#[test]
fn the_wait_names_the_exact_numbers_in_both_languages_and_a_dead_holder_owes_nothing() {
    let lanes_row = |id: &str, claimed: bool| PoolLane { id: id.into(), claimed, flavour: Some("f".into()), bytes: claimed.then_some(1 << 30), written_bytes: Some(1 << 30), ..PoolLane::default() };
    let pool: Vec<PoolLane> = vec![lanes_row("a", true), lanes_row("b", false)];
    let bounds = lanes::pool_bounds(1 << 50);
    let need = lanes::Need { capacity_bytes: 80 << 30, requested: &[], flavour: Some("f"), wanted_bytes: 3 << 30, placing: true, volume: None, floor_bytes: 10 << 30, host_free_bytes: Some(14 << 30) };
    let room = lanes::plan_room(&pool, &bounds, &need);
    let waiting = room.waiting.expect("2 GiB owed by the live holder only, the idle lane owes nothing");
    assert_eq!((waiting.growth_bytes, waiting.written_bytes, waiting.running, waiting.floor_bytes), (2 << 30, 1 << 30, 1, 10 << 30));
    let values = [("wantedMib", "3072".to_owned()), ("freeMib", "14336".to_owned()), ("floorMib", "10240".to_owned()), ("roomMib", "4096".to_owned()), ("runningCount", "1".to_owned()), ("writtenMib", "1024".to_owned()), ("growthMib", "2048".to_owned())];
    let (english, german) = lanes::bilingual(&crate::NATIVE["definitions"]["Messages"]["const"], "poolWaiting", &values);
    assert!(english.contains("14336 MiB are free on the disk, 10240 MiB of them stay free") && english.contains("the room is 4096 MiB") && english.contains("1 running lanes of the flavour hold 1024 MiB already") && english.contains("2048 MiB more"), "{english}");
    assert!(german.contains("14336 MiB sind auf der Platte frei, davon bleiben 10240 MiB") && german.contains("der Platz beträgt also 4096 MiB") && german.contains("1 laufende Lanes der Variante halten schon 1024 MiB") && german.contains("noch 2048 MiB schreiben"), "{german}");
}
#[test]
fn placement_retains_the_published_floor_and_uses_conservative_free_space() {
    let floor = std::cell::Cell::new(None);
    assert_eq!(super::host_disk_for_placement(&floor, None, || Some(90)), None);
    let published = super::HostDisk { free_bytes: 100, floor_bytes: 20 };
    assert_eq!(super::host_disk_for_placement(&floor, Some(published), || Some(80)), Some(super::HostDisk { free_bytes: 80, floor_bytes: 20 }));
    assert_eq!(super::host_disk_for_placement(&floor, Some(published), || Some(120)), Some(published));
    assert_eq!(super::host_disk_for_placement(&floor, None, || Some(70)), Some(super::HostDisk { free_bytes: 70, floor_bytes: 20 }));
    assert_eq!(super::host_disk_for_placement(&floor, None, || None), Some(super::HostDisk { free_bytes: 0, floor_bytes: 20 }));
}

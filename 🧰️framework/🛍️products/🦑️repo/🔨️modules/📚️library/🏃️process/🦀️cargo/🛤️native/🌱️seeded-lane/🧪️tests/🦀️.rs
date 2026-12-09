//! 🧪 Proves the native seeded lane against the vectors the TypeScript module dumps (`lanes-seed-oracle.ts` of the ticket: fingerprints, the closure record wire, local records, observed slots, the prefetch against a deterministic fake fleet, the end-of-run publication, the run report and the lines), against the `sha2` crate and against real files and threads.
//! @see ../../🧬️schema/seed.json

use super::*;
use std::sync::atomic::AtomicU64;

fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
fn library() -> PathBuf { native().join("../../..") }
fn unit_cache() -> PathBuf { library().join("⚡️caching/🦀️cargo/🗃️unit-cache") }
fn read(path: PathBuf) -> Value { serde_json::from_slice(&std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("json") }
fn vectors() -> Value { read(native().join("🌱️seeded-lane/🧪️tests/🧫️fixtures/🔣️.json")) }
fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-seed-{name}-{}-{}", std::process::id(), semio_framework_repo_cargo_lanes::nonce()));
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn unhex(text: &str) -> Vec<u8> { (0..text.len() / 2).map(|at| u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).unwrap()).collect() }
fn hex(bytes: &[u8]) -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() }
fn strings(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect() }
fn graph_of(row: &Value) -> Graph { serde_json::from_value(row["graph"].clone()).unwrap() }

#[test]
fn every_definition_equals_what_the_typescript_modules_state() {
    let fleet = read(unit_cache().join("🛰️fleet/🧬️schema/🔣️.json"));
    assert_eq!(definition("Seed"), &fleet["definitions"]["Policy"]["const"]["seed"]);
    assert_eq!(definition("Limits"), &fleet["definitions"]["Policy"]["const"]["limits"]);
    let unit = read(unit_cache().join("🧬️schema/🔣️.json"));
    assert_eq!(definition("Layout")["events"], unit["definitions"]["Policy"]["const"]["layout"]["events"]);
    for kind in definition("Messages").as_object().unwrap().keys() { assert_eq!(definition("Messages")[kind], unit["definitions"]["Messages"]["const"][kind], "{kind}"); }
    let manifest = std::fs::read_to_string(unit_cache().join("🛰️fleet/📋️manifest/🟦️.ts")).unwrap();
    assert!(manifest.contains(&format!("NAMESPACE=\"{}\"", definition("Manifest")["namespace"].as_str().unwrap())));
    let messages = read(library().join("🏗️build/🌐️remote-execution/📡️wire/📋️messages/🔣️.json"))["messages"].clone();
    for (message, qualified) in [("ActionResult", "build.bazel.remote.execution.v2.ActionResult"), ("OutputFile", "build.bazel.remote.execution.v2.OutputFile"), ("Digest", "build.bazel.remote.execution.v2.Digest")] {
        for (field, number) in definition("Wire")[message].as_object().unwrap() {
            let declared = messages[qualified].as_array().unwrap().iter().find(|row| row["name"] == *field).unwrap_or_else(|| panic!("{message}.{field}"));
            assert_eq!(declared["number"], *number, "{message}.{field}");
        }
    }
    let source = std::fs::read_to_string(unit_cache().join("🛰️fleet/🌱️seed/🟦️.ts")).unwrap();
    assert!(source.contains(definition("Wire")["inputsName"].as_str().unwrap()) && source.contains(definition("Wire")["stageName"].as_str().unwrap()));
}

#[test]
fn the_fingerprint_and_the_closure_id_equal_the_typescript_module_and_the_sha2_crate() {
    use sha2::{Digest as _, Sha256};
    for row in vectors()["graphs"].as_array().unwrap() {
        let graph = graph_of(row);
        let print = fingerprint(&graph);
        assert_eq!(print, row["fingerprint"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!(closure_id(&print), row["closureId"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!(closure_id(&print), format!("{:x}", Sha256::digest(format!("semio.cargo.unit-cache.seed-closure/v1\0{print}"))));
    }
    let fixed = read(unit_cache().join("🛰️fleet/🌱️seed/🧪️tests/🔣️.json"));
    let graph: Graph = serde_json::from_value(json!({"workspaceRoot": fixed["workspaceRoot"], "units": fixed["units"]})).unwrap();
    let rows: Vec<String> = {
        let mut rows = vec![
            "[\"workspace\",\"crates/a/Cargo.toml\",\"a\",\"0.1.0\",\"a\",\"library\",\"check\",\"\",[\"y\",\"z\"],\"11\",\"c0\"]".to_owned(),
            "[\"registry\",\"registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0\",\"serde\",\"1.0.0\",\"serde\",\"library\",\"check\",\"aarch64-apple-darwin\",[],\"22\",\"c0\"]".to_owned(),
        ];
        rows.sort();
        rows
    };
    let independent = format!("{:x}", Sha256::digest(serde_json::to_string(&json!(["semio-seed-fingerprint-v1", rows])).unwrap()));
    assert_eq!(fingerprint(&graph), independent);
}

#[test]
fn the_declaration_and_the_record_wire_equal_the_typescript_declaration_and_bytes() {
    let vectors = vectors();
    for row in vectors["declarations"].as_array().unwrap() {
        let ours: Value = serde_json::from_str(&declaration(row["toolchain"].as_str().unwrap())).unwrap();
        assert_eq!(ours, row["declaration"], "{}", row["toolchain"]);
    }
    let closure = vectors["graphs"][0]["closureId"].as_str().unwrap();
    for row in vectors["wires"].as_array().unwrap() {
        let slots = strings(&row["slots"]);
        let made = record_wire(closure, &slots, &declaration(row["toolchain"].as_str().unwrap()));
        assert_eq!(String::from_utf8(made.blob.clone()).unwrap(), row["blobText"].as_str().unwrap(), "{row}");
        assert_eq!((made.hash.as_str(), made.key.as_str(), hex(&made.result).as_str()), (row["hash"].as_str().unwrap(), row["key"].as_str().unwrap(), row["resultHex"].as_str().unwrap()));
        assert_eq!(parse_record(&made.result).map(|found| json!(found)).unwrap_or(Value::Null), row["parsed"], "{row}");
    }
}

#[test]
fn a_record_is_parsed_only_when_it_is_of_the_closed_shape() {
    for row in vectors()["parses"].as_array().unwrap() {
        assert_eq!(parse_record(&unhex(row["hex"].as_str().unwrap())).map(|found| json!(found)).unwrap_or(Value::Null), row["slots"], "{}", row["name"]);
    }
}

#[test]
fn an_action_result_is_decoded_exactly_as_the_typescript_wire_does() {
    for row in vectors()["decodes"].as_array().unwrap() {
        let outcome = decode_action_result(&unhex(row["hex"].as_str().unwrap()));
        if row["error"].as_bool() == Some(true) { assert!(outcome.is_err(), "{}", row["name"]); continue; }
        let result = outcome.unwrap_or_else(|error| panic!("{}: {error}", row["name"]));
        let files: Vec<Value> = result.files.iter().map(|file| json!({"path": file.path, "hash": file.digest.hash, "size": file.digest.size, "executable": file.executable})).collect();
        assert_eq!(json!(files), row["files"], "{}", row["name"]);
        let stream = |digest: &Option<Digest>| digest.as_ref().map_or(Value::Null, |found| json!({"hash": found.hash, "size": found.size}));
        assert_eq!((stream(&result.stdout), stream(&result.stderr)), (row["stdout"].clone(), row["stderr"].clone()), "{}", row["name"]);
    }
}

#[test]
fn the_manifest_address_of_a_slot_equals_the_typescript_address() {
    for row in vectors()["manifestIds"].as_array().unwrap() { assert_eq!(manifest_id(row["slot"].as_str().unwrap()), row["id"].as_str().unwrap()); }
}

#[test]
fn the_local_record_is_written_and_read_exactly_as_the_typescript_module_does() {
    let root = scratch("local");
    for row in vectors()["locals"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let name = row["name"].as_str().unwrap();
        if let Some(raw) = row["raw"].as_str() {
            std::fs::create_dir_all(local_record_path(&root, id).parent().unwrap()).unwrap();
            std::fs::write(local_record_path(&root, id), raw).unwrap();
        } else {
            let slots = strings(&row["slots"]);
            assert_eq!(write_local_record(&root, id, &slots), row["written"].as_bool().unwrap(), "{name}");
            assert_eq!(std::fs::read_to_string(local_record_path(&root, id)).ok(), row["text"].as_str().map(str::to_owned), "{name}");
        }
        assert_eq!(json!(read_local_record(&root, id)), row["read"], "{name}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_observed_slots_are_distinct_in_order_and_a_lane_without_a_root_records_nothing() {
    let row = &vectors()["observed"];
    let lane = scratch("observed");
    for slot in strings(&row["slots"]) { record_slot(Some(&lane), &slot); }
    record_slot(None, &strings(&row["slots"])[0]);
    assert_eq!(std::fs::read_to_string(seed_directory(&lane).join("slots")).unwrap(), row["text"].as_str().unwrap());
    assert_eq!(json!(observed_slots(&lane)), row["observed"]);
    assert_eq!(json!(observed_slots(&scratch("none"))), row["missing"]);
    clear_seed(&lane);
    assert!(observed_slots(&lane).is_empty());
    let _ = std::fs::remove_dir_all(&lane);
}

struct Fake { world: Value, getblob: Mutex<Vec<String>>, getresult: Mutex<Vec<String>>, storeblob: Mutex<Vec<Value>>, storeresult: Mutex<Vec<Value>>, seen: Mutex<HashSet<String>> }

impl Fake {
    fn new(world: &Value) -> Fake { Fake { world: world.clone(), getblob: Default::default(), getresult: Default::default(), storeblob: Default::default(), storeresult: Default::default(), seen: Default::default() } }
    fn calls(&self) -> Value {
        let sorted = |log: &Mutex<Vec<String>>| { let mut rows = log.lock().unwrap().clone(); rows.sort(); json!(rows) };
        json!({"getBlob": sorted(&self.getblob), "getResult": sorted(&self.getresult)})
    }
}

impl Fleet for Fake {
    fn usable(&self) -> bool { self.world["usable"].as_bool().unwrap() }
    fn upload(&self) -> bool { self.world["upload"].as_bool().unwrap() }
    fn state(&self) -> String { self.world["state"].as_str().unwrap().to_owned() }
    fn slot_keys(&self, slot: &str) -> Option<Vec<SlotKey>> {
        if !self.world["slotKeysSupported"].as_bool().unwrap() { return None; }
        Some(self.world["slotKeys"][slot].as_array().map_or_else(Vec::new, |rows| rows.iter().map(|row| SlotKey { key: row["key"].as_str().unwrap().to_owned(), stored_at_ms: row["storedAtMs"].as_u64().unwrap() }).collect()))
    }
    fn get_result(&self, key: &str) -> Answer {
        self.getresult.lock().unwrap().push(key.to_owned());
        match self.world["results"][key].as_str() { None | Some("miss") => Answer::Miss, Some("fault") => Answer::Fault("down".into()), Some(bytes) => Answer::Hit(unhex(bytes)) }
    }
    fn get_blob(&self, hash: &str, _: u64) -> Option<Vec<u8>> { self.getblob.lock().unwrap().push(hash.to_owned()); self.world["blobs"][hash].as_str().map(unhex) }
    fn store_blob(&self, hash: &str, bytes: &[u8]) -> bool { self.storeblob.lock().unwrap().push(json!({"hash": hash, "bytes": hex(bytes)})); self.world["storeBlob"].as_bool().unwrap() }
    fn store_result(&self, key: &str, bytes: &[u8], slot: &str) -> bool { self.storeresult.lock().unwrap().push(json!({"key": key, "slot": slot, "bytes": hex(bytes)})); self.world["storeResult"].as_bool().unwrap() }
    fn obtain_manifest(&self, id: &str) -> bool {
        if !self.usable() { return false; }
        let served = self.world["manifestIds"].as_array().unwrap().iter().any(|row| row == id);
        if !self.seen.lock().unwrap().insert(id.to_owned()) { return false; }
        self.getresult.lock().unwrap().push(id.to_owned());
        served
    }
}

struct Memory(BTreeMap<String, Vec<u8>>);

impl Cas for Memory {
    fn has(&self, hash: &str) -> bool { self.0.contains_key(hash) }
    fn read(&self, hash: &str) -> Option<Vec<u8>> { self.0.get(hash).cloned() }
}

fn listing(directory: &Path) -> Value {
    let rows: serde_json::Map<String, Value> = std::fs::read_dir(directory).map(|entries| entries.filter_map(Result::ok).map(|entry| (entry.file_name().to_string_lossy().into_owned(), json!(sha256_hex(&std::fs::read(entry.path()).unwrap())))).collect()).unwrap_or_default();
    Value::Object(rows)
}

#[test]
fn a_lane_is_seeded_against_the_fake_fleet_exactly_as_the_typescript_module_seeds_it() {
    const NOW: u64 = 1_800_000_000_000;
    for row in vectors()["seedRuns"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (cache_root, lane_root) = (scratch("cache"), scratch("lane"));
        let closure = row["closureId"].as_str().unwrap();
        if !row["local"].is_null() { assert!(write_local_record(&cache_root, closure, &strings(&row["local"])), "{name}"); }
        let fake = Fake::new(&row["world"]);
        let memory = Memory(row["preload"].as_array().unwrap().iter().map(|bytes| { let bytes = unhex(bytes.as_str().unwrap()); (sha256_hex(&bytes), bytes) }).collect());
        let fleet: Option<&dyn Fleet> = if row["world"].is_null() { None } else { Some(&fake) };
        let ticks = AtomicU64::new(0);
        let late = row["clock"] == "late";
        let now = move || if late { if ticks.fetch_add(1, Ordering::SeqCst) == 0 { NOW } else { NOW + 1_000_000_000 } } else { NOW };
        let cancel = row["cancel"].as_bool().unwrap();
        let cancelled = move || cancel;
        let run = || seed_lane(&SeedInput { fleet, cache_root: &cache_root, lane_root: &lane_root, closure_id: closure, cancelled: &cancelled, prefetch: row["prefetch"].as_bool().unwrap_or(true), progress: None, cas: &memory, now: &now });
        let first = run();
        assert_eq!(first.stats.to_json(), row["first"]["stats"], "{name}");
        assert_eq!(json!(first.record), row["first"]["record"], "{name}");
        let files = |directory: &str| listing(&seed_directory(&lane_root).join(directory));
        assert_eq!(json!({"ac": files("ac"), "cas": files("cas")}), row["firstFiles"], "{name}");
        assert_eq!(fake.calls(), row["firstCalls"], "{name}");
        if row["twice"].as_bool().unwrap() {
            let second = run();
            assert_eq!(second.stats.to_json(), row["second"]["stats"], "{name} second");
            assert_eq!(json!({"ac": files("ac"), "cas": files("cas")}), row["secondFiles"], "{name} second");
            assert_eq!(fake.calls(), row["secondCalls"], "{name} second");
        }
        let _ = (std::fs::remove_dir_all(&cache_root), std::fs::remove_dir_all(&lane_root));
    }
}

#[test]
fn the_end_of_a_run_grows_the_closure_record_exactly_as_the_typescript_module_does() {
    for row in vectors()["finishes"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (cache_root, lane_root) = (scratch("fin-cache"), scratch("fin-lane"));
        let closure = vectors()["graphs"][0]["closureId"].as_str().unwrap().to_owned();
        for slot in strings(&row["observed"]) { record_slot(Some(&lane_root), &slot); }
        let fake = Fake::new(&row["world"]);
        let fleet: Option<&dyn Fleet> = if row["world"].is_null() { None } else { Some(&fake) };
        let record = strings(&row["record"]);
        let done = finish_seed(&FinishInput { fleet, cache_root: &cache_root, lane_root: &lane_root, closure_id: &closure, record: &record, toolchain: row["toolchain"].as_str().unwrap(), succeeded: row["succeeded"].as_bool().unwrap() });
        assert_eq!(json!({"published": done.published, "slots": done.slots, "added": done.added, "local": done.local}), row["result"], "{name}");
        assert_eq!(std::fs::read_to_string(local_record_path(&cache_root, &closure)).ok(), row["local"].as_str().map(str::to_owned), "{name}");
        assert_eq!(json!({"storeBlob": *fake.storeblob.lock().unwrap(), "storeResult": *fake.storeresult.lock().unwrap()}), row["calls"], "{name}");
        let _ = (std::fs::remove_dir_all(&cache_root), std::fs::remove_dir_all(&lane_root));
    }
}

#[test]
fn the_run_report_tallies_the_events_exactly_as_the_typescript_module_does() {
    let vectors = vectors();
    let (cache_root, lane_root) = (scratch("report-cache"), scratch("report-lane"));
    let reports = vectors["reports"].as_array().unwrap();
    let events = cache_root.join("x");
    std::fs::create_dir_all(&events).unwrap();
    std::fs::write(events.join("lane1.jsonl"), reports[0]["events"]["lane"].as_str().unwrap()).unwrap();
    std::fs::write(events.join("offload.jsonl"), reports[0]["events"]["offload"].as_str().unwrap()).unwrap();
    std::fs::create_dir_all(seed_directory(&lane_root)).unwrap();
    std::fs::write(seed_directory(&lane_root).join("used.log"), reports[0]["events"]["used"].as_str().unwrap()).unwrap();
    for row in reports.iter().filter(|row| row["empty"].is_null()) { assert_eq!(run_report(&cache_root, "lane1", &lane_root, row["sinceMs"].as_u64().unwrap()).to_json(), row["report"], "{}", row["sinceMs"]); }
    let empty = scratch("report-empty");
    assert_eq!(run_report(&empty, "lane1", &empty, 0).to_json(), reports.last().unwrap()["report"]);
    let _ = (std::fs::remove_dir_all(&cache_root), std::fs::remove_dir_all(&lane_root), std::fs::remove_dir_all(&empty));
}

#[test]
fn every_line_of_a_seeded_lane_equals_the_typescript_line() {
    for row in vectors()["texts"].as_array().unwrap() {
        let values: Vec<(&str, String)> = row["parameters"].as_object().unwrap().iter().map(|(name, value)| (name.as_str(), value.as_str().map_or_else(|| value.to_string(), str::to_owned))).collect();
        assert_eq!(message(row["kind"].as_str().unwrap(), &values, "en"), row["en"].as_str().unwrap());
        assert_eq!(message(row["kind"].as_str().unwrap(), &values, "de"), row["de"].as_str().unwrap());
    }
}

#[test]
fn the_seeded_fleet_answers_from_the_seed_verifies_every_digest_and_notes_what_it_used() {
    let vectors = vectors();
    let run = vectors["seedRuns"].as_array().unwrap().iter().find(|row| row["name"].as_str().unwrap().starts_with("a cold lane prefetches")).unwrap();
    let (cache_root, lane_root) = (scratch("seeded-cache"), scratch("seeded-lane"));
    let fake = Fake::new(&run["world"]);
    let memory = Memory(BTreeMap::new());
    let seeded = seed_lane(&SeedInput { fleet: Some(&fake), cache_root: &cache_root, lane_root: &lane_root, closure_id: run["closureId"].as_str().unwrap(), cancelled: &|| false, prefetch: true, progress: None, cas: &memory, now: &|| 1_800_000_000_000 });
    assert_eq!(seeded.stats.fetched, 3);
    let client = SeededFleet { inner: &fake, lane_root: &lane_root, cas: &memory };
    let key = std::fs::read_dir(seed_directory(&lane_root).join("ac")).unwrap().next().unwrap().unwrap().file_name().to_string_lossy().into_owned();
    let before = fake.getresult.lock().unwrap().len();
    assert!(matches!(client.get_result(&key), Answer::Hit(_)));
    assert_eq!(fake.getresult.lock().unwrap().len(), before);
    let (hash, bytes) = { let entry = std::fs::read_dir(seed_directory(&lane_root).join("cas")).unwrap().next().unwrap().unwrap(); (entry.file_name().to_string_lossy().into_owned(), std::fs::read(entry.path()).unwrap()) };
    assert_eq!(client.get_blob(&hash, bytes.len() as u64 + 1), fake.get_blob(&hash, 0), "a blob of the wrong size is not trusted");
    assert_eq!(client.get_blob(&hash, bytes.len() as u64), Some(bytes.clone()));
    assert!(!seed_directory(&lane_root).join("cas").join(&hash).exists(), "a served seed blob is removed");
    let local = Memory([(hash.clone(), bytes.clone())].into());
    let local_client = SeededFleet { inner: &fake, lane_root: &lane_root, cas: &local };
    assert_eq!(local_client.get_blob(&hash, bytes.len() as u64), Some(bytes));
    assert!(matches!(client.get_result(&sha256_hex(b"unknown")), Answer::Miss));
    let used = std::fs::read_to_string(seed_directory(&lane_root).join("used.log")).unwrap_or_default();
    assert!(used.contains(&format!("ac {key}")) && used.contains(&format!("cas {hash}")) && used.contains(&format!("local {hash}")), "{used}");
    let _ = (std::fs::remove_dir_all(&cache_root), std::fs::remove_dir_all(&lane_root));
}

#[test]
fn a_seeded_lane_runs_the_body_between_the_prefetch_and_the_publication_and_says_what_it_did() {
    let vectors = vectors();
    let graph = graph_of(&vectors["graphs"][0]);
    let closure = closure_id(&fingerprint(&graph));
    let run = vectors["seedRuns"].as_array().unwrap().iter().find(|row| row["name"].as_str().unwrap().starts_with("a cold lane prefetches")).unwrap();
    let mut world = run["world"].clone();
    let slots: Vec<String> = (0..3).map(|index| { let unit = sha256_hex(format!("slot-{index}").as_bytes()); unit }).collect();
    let wrapped = record_wire(&closure, &slots, &declaration("tool"));
    world["slotKeys"][&closure] = json!([{"key": wrapped.key, "storedAtMs": 1_800_000_000_000u64 - 5}]);
    world["results"][&wrapped.key] = json!(hex(&wrapped.result));
    let (cache_root, lane_root) = (scratch("with-cache"), scratch("with-lane"));
    let fake = Fake::new(&world);
    let memory = Memory(BTreeMap::new());
    let lines = Mutex::new(Vec::new());
    let report = |line: &str| lines.lock().unwrap().push(line.to_owned());
    let input = LaneInput { cache_root: &cache_root, lane_root: &lane_root, lane: "lane1", graph: &graph, fleet: Some(&fake), cas: &memory, language: "en", report: &report, cancelled: &|| false, cold: true, now: &|| 1_800_000_000_000 };
    let observed = sha256_hex(b"observed-slot");
    let outcome = with_seeded_lane(&input, || { assert!(seed_directory(&lane_root).join("ac").is_dir(), "the seed exists while Cargo runs"); record_slot(Some(&lane_root), &observed); 0 }, |code| *code == 0);
    assert_eq!(outcome, 0);
    let lines = lines.lock().unwrap().clone();
    assert!(lines[0].contains("lane seeded before compiling") && lines[0].contains("of 3 units prefetched"), "{lines:?}");
    assert!(lines[1].contains("fleet closure record published") && lines[1].contains("(1 new)"), "{lines:?}");
    assert!(!seed_directory(&lane_root).exists(), "the seed is removed");
    assert_eq!(fake.storeresult.lock().unwrap().len(), 1);
    let failed = Mutex::new(Vec::new());
    let quiet = |line: &str| failed.lock().unwrap().push(line.to_owned());
    let german = LaneInput { report: &quiet, language: "de", fleet: None, cold: false, ..input };
    assert_eq!(with_seeded_lane(&german, || 7, |code| *code == 0), 7);
    let german_lines = failed.lock().unwrap().clone();
    assert!(german_lines.iter().any(|line| line.contains("Lokaler Hüllenbericht") || line.contains("Hüllenbericht")), "{german_lines:?}");
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| with_seeded_lane(&german, || -> i32 { panic!("cargo crashed") }, |_| true)));
    assert!(panicked.is_err() && !seed_directory(&lane_root).exists(), "a crashing body still cleans the seed and keeps its panic");
    let _ = (std::fs::remove_dir_all(&cache_root), std::fs::remove_dir_all(&lane_root));
}

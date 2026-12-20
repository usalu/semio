//! 🧪️ The directory grow against the decision table of the TypeScript twin and its Python model, driven on real anchors and receipts with every effect failed in turn.

use semio_framework_io_ordered_json::Json;
use semio_framework_native_directory_grow::*;
use semio_framework_native_image_grow::{Control, ImageLease, Leased, Row};
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, Mutex}};

const MIB: u64 = 1048576;
const OLD: u64 = 64 * MIB;
const NEW: u64 = 96 * MIB;

fn fresh(name: &str) -> PathBuf {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!("dg-{}-{}-{name}", std::process::id(), COUNT.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::canonicalize(&path).unwrap()
}

fn born(name: &str, capacity: u64) -> PathBuf {
    let directory = fresh(name).join("d");
    std::fs::create_dir_all(directory.join("v")).unwrap();
    std::fs::create_dir_all(directory.join("m").join("content")).unwrap();
    std::fs::write(directory.join("m").join("content").join("blob.bin"), "cache bytes").unwrap();
    let underlying = SystemFiles.identity(&directory.join("v")).unwrap();
    let anchor = Anchor { filesystem_bytes: capacity - MIB, maximum_physical_bytes: capacity, underlying: underlying.clone(), case_fold: false };
    std::fs::write(directory.join("fixed.dir"), anchor_bytes(&anchor).unwrap()).unwrap();
    let (dev, ino, size) = SystemFiles.stat(&directory.join("fixed.dir")).unwrap().unwrap();
    let mounted = Json::obj().with("dev", Json::str(underlying.dev.as_str())).with("ino", Json::str(underlying.ino.as_str())).with("mode", Json::from(underlying.mode));
    let receipt = Json::obj().with("version", Json::Int(1)).with("mountDirectory", mounted).with("platform", Json::str("linux")).with("dev", Json::from(dev)).with("ino", Json::from(ino)).with("size", Json::from(size)).with("filesystemBytes", Json::from(capacity - MIB)).with("maximumPhysicalBytes", Json::from(capacity));
    std::fs::write(directory.join("image.json"), format!("{}\n", receipt.compact())).unwrap();
    directory
}

#[derive(Debug, PartialEq)]
struct State { capacity: u64, consistent: bool, strays: Vec<String>, content: String }

fn described(directory: &Path) -> State {
    let anchor = read_anchor_file(&SystemFiles, directory).unwrap();
    let receipt = Json::parse(&std::fs::read_to_string(directory.join("image.json")).unwrap()).unwrap();
    let (dev, ino, size) = SystemFiles.stat(&directory.join("fixed.dir")).unwrap().unwrap();
    let value = |key: &str| receipt.get(key).and_then(Json::as_f64).unwrap();
    let mut strays: Vec<String> = std::fs::read_dir(directory).unwrap().flatten().map(|row| row.file_name().to_string_lossy().into_owned()).filter(|name| name.ends_with(".next")).collect();
    strays.sort();
    State { capacity: anchor.maximum_physical_bytes, consistent: value("dev") == dev as f64 && value("ino") == ino as f64 && value("size") == size as f64 && value("filesystemBytes") == anchor.filesystem_bytes as f64 && value("maximumPhysicalBytes") == anchor.maximum_physical_bytes as f64 && anchor.filesystem_bytes == anchor.maximum_physical_bytes - MIB, strays, content: std::fs::read_to_string(directory.join("m").join("content").join("blob.bin")).unwrap() }
}

struct Dying<'a> { real: &'a SystemFiles, crash_at: Option<usize>, count: AtomicUsize, dead: AtomicBool, log: Mutex<Vec<String>> }

impl<'a> Dying<'a> {
    fn new(crash_at: Option<usize>) -> Self { Dying { real: &SystemFiles, crash_at, count: AtomicUsize::new(0), dead: AtomicBool::new(false), log: Mutex::new(Vec::new()) } }
    fn effect(&self, label: String) -> Result<(), String> {
        if self.dead.load(Ordering::SeqCst) { return Err("dead".into()); }
        let at = self.count.fetch_add(1, Ordering::SeqCst) + 1;
        if self.crash_at == Some(at) { self.dead.store(true, Ordering::SeqCst); return Err("the process died".into()); }
        self.log.lock().unwrap().push(label);
        Ok(())
    }
}

fn leaf(path: &Path) -> String { path.file_name().unwrap().to_string_lossy().into_owned() }

impl Files for Dying<'_> {
    fn create(&self, path: &Path, bytes: &[u8]) -> Result<(), String> { self.effect(format!("create {}", leaf(path)))?; self.real.create(path, bytes) }
    fn stat(&self, path: &Path) -> Result<Option<(u64, u64, u64)>, String> { self.effect(format!("stat {}", leaf(path)))?; self.real.stat(path) }
    fn read(&self, path: &Path) -> Result<Option<Vec<u8>>, String> { self.effect(format!("read {}", leaf(path)))?; self.real.read(path) }
    fn rename(&self, from: &Path, to: &Path) -> Result<(), String> { self.effect(format!("rename {}", leaf(from)))?; self.real.rename(from, to) }
    fn remove(&self, path: &Path) -> Result<(), String> { self.effect(format!("remove {}", leaf(path)))?; self.real.remove(path) }
    fn flush(&self, directory: &Path) -> Result<(), String> { self.effect("flush".into())?; self.real.flush(directory) }
    fn identity(&self, directory: &Path) -> Result<Identity, String> { self.real.identity(directory) }
}

struct Busy(bool);

impl ImageLease for Busy { fn try_exclusive(&self, _: &str, _: &Path) -> Result<Leased, String> { Ok(if self.0 { Leased::Busy } else { Leased::Unneeded }) } }

struct Host<'a> { files: &'a dyn Files, lease: Busy, free: Option<u64> }

impl World for Host<'_> {
    fn host_free_bytes(&self, _: &Path) -> Option<u64> { self.free }
    fn used_bytes(&self, _: &Path, _: u64, _: &Control<'_>) -> Result<u64, String> { Ok(24_000_000_000) }
    fn files(&self) -> &dyn Files { self.files }
    fn lease(&self) -> &dyn ImageLease { &self.lease }
}

fn control<'a>(cancelled: &'a (dyn Fn() -> bool + Sync), steps: &'a (dyn Fn(&str) + Sync)) -> Control<'a> { Control { cancelled, progress: steps } }

fn part(directory: &Path, need: u64) -> Partition { Partition { id: "dependencies".into(), directory: directory.to_path_buf(), capacity_bytes: 64 * 1073741824, host_share_percent: 2, need_bytes: need } }

fn plain(files: &dyn Files, free: Option<u64>) -> Host<'_> { Host { files, lease: Busy(false), free } }

#[test]
fn the_growth_decision_agrees_with_its_table_and_the_python_model() {
    let corpus = Json::parse(include_str!("../../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🧪️tests/💾️small-image/🔣️.json")).unwrap();
    for case in corpus.get("cases").unwrap().as_array() {
        let facts = case.get("facts").unwrap();
        let number = |key: &str| facts.get(key).and_then(Json::as_f64);
        let decision = decide(&Facts { capacity_bytes: number("capacityBytes").unwrap(), need_bytes: number("needBytes").unwrap(), declared_bytes: number("declaredBytes").unwrap(), host_share_percent: number("hostSharePercent").unwrap(), host_free_bytes: number("hostFreeBytes"), used_bytes: number("usedBytes").unwrap() });
        let expected = case.get("expected").unwrap();
        let (kind, reason, target) = match decision { Decision::None => ("none", None, None), Decision::Grow(target) => ("grow", None, Some(target)), Decision::Small(reason) => ("small", Some(reason), None) };
        let label = case.get("name").unwrap().as_str().unwrap();
        assert_eq!(expected.get("kind").unwrap().as_str(), Some(kind), "{label}");
        assert_eq!(expected.get("reason").and_then(Json::as_str), reason, "{label}");
        assert_eq!(expected.get("targetBytes").and_then(Json::as_f64), target, "{label}");
    }
}

#[test]
fn anchors_are_canonical_and_closed() {
    let anchor = Anchor { filesystem_bytes: OLD - MIB, maximum_physical_bytes: OLD, underlying: Identity { dev: "1".into(), ino: "2".into(), mode: 16877 }, case_fold: true };
    let bytes = anchor_bytes(&anchor).unwrap();
    assert_eq!(read_anchor(&bytes).unwrap(), anchor);
    assert!(read_anchor(&bytes[..bytes.len() - 1]).is_err());
    assert!(read_anchor(String::from_utf8(bytes).unwrap().replace("version\":1", "version\": 1").as_bytes()).is_err());
    assert!(anchor_bytes(&Anchor { filesystem_bytes: 5, ..anchor }).is_err());
}

#[test]
fn a_partition_below_its_need_grows_with_content_in_place_and_reports_progress_and_flushes() {
    let directory = born("grow", 24 * 1073741824);
    let need = 40 * 1073741824;
    let log = Mutex::new(Vec::new());
    let steps = |line: &str| log.lock().unwrap().push(line.to_owned());
    let files = Dying::new(None);
    let rows = grow_directories(&[part(&directory, need)], false, &plain(&files, Some(100_000_000_000)), &control(&|| false, &steps)).unwrap();
    assert_eq!(rows, vec![Row::Grown { id: "dependencies".into(), added_bytes: need - 24 * 1073741824 }]);
    assert_eq!(described(&directory), State { capacity: need, consistent: true, strays: vec![], content: "cache bytes".into() });
    assert_eq!(*log.lock().unwrap(), (0..=4).map(|step| format!("storage-grow:dependencies:{step}/4")).collect::<Vec<_>>());
    assert_eq!(files.log.lock().unwrap().iter().filter(|line| *line == "flush").count(), 2);
    let again = grow_directories(&[part(&directory, need)], false, &plain(&SystemFiles, Some(100_000_000_000)), &control(&|| false, &|_| {})).unwrap();
    assert!(again.is_empty());
}

#[test]
fn a_dry_run_changes_nothing_and_a_held_image_says_so_in_both_languages() {
    let directory = born("dry", 24 * 1073741824);
    let need = 40 * 1073741824;
    let before = described(&directory);
    let quiet = control(&|| false, &|_| {});
    let dry = grow_directories(&[part(&directory, need)], true, &plain(&SystemFiles, Some(100_000_000_000)), &quiet).unwrap();
    assert_eq!(dry, vec![Row::Grown { id: "dependencies".into(), added_bytes: 0 }]);
    let host = Host { files: &SystemFiles, lease: Busy(true), free: Some(100_000_000_000) };
    let rows = grow_directories(&[part(&directory, need)], false, &host, &quiet).unwrap();
    let Row::Skipped { kind, note, .. } = &rows[0] else { panic!("skipped row expected") };
    let (english, german) = note.split_once(" / ").unwrap();
    assert_eq!(*kind, "held");
    assert!(english.contains("in use") && german.contains("wird benutzt"));
    assert_eq!(described(&directory), before);
}

#[test]
fn a_host_without_room_names_the_image_small_in_both_languages_and_changes_nothing() {
    let directory = born("small", 24 * 1073741824);
    let need = 40 * 1073741824;
    let before = described(&directory);
    for dry in [false, true] {
        let rows = grow_directories(&[part(&directory, need)], dry, &plain(&SystemFiles, Some(3_000_000_000)), &control(&|| false, &|_| {})).unwrap();
        let Row::Skipped { kind, values, note, .. } = &rows[0] else { panic!("skipped row expected") };
        assert_eq!(*kind, "small");
        assert_eq!(values.compact(), format!(r#"{{"image":"dependencies","from":24576,"needed":{},"free":{}}}"#, need.div_ceil(MIB), 3_000_000_000u64 / MIB));
        let (english, german) = note.split_once(" / ").unwrap();
        assert!(english.contains("grows by itself") && german.contains("wächst zwischen den Stufen von selbst") && !note.contains('{'));
    }
    assert_eq!(described(&directory), before);
}

#[test]
fn partitions_that_hold_their_need_lack_an_anchor_or_are_absent_name_nothing() {
    let large = born("large", 64 * 1073741824);
    let bare = fresh("bare").join("d");
    std::fs::create_dir_all(&bare).unwrap();
    let absent = fresh("absent").join("missing");
    let rows = grow_directories(&[part(&large, 40 * 1073741824), part(&bare, 40 * 1073741824), part(&absent, 40 * 1073741824)], false, &plain(&SystemFiles, Some(100_000_000_000)), &control(&|| false, &|_| {})).unwrap();
    assert!(rows.is_empty());
}

#[test]
fn a_pass_cancelled_before_the_commit_leaves_the_old_capacity_and_one_cancelled_after_it_settles_the_receipt() {
    let need = 40 * 1073741824;
    let early = AtomicBool::new(false);
    let directory = born("early", 24 * 1073741824);
    let before = described(&directory);
    let result = grow_directories(&[part(&directory, need)], false, &plain(&SystemFiles, Some(100_000_000_000)), &control(&|| early.load(Ordering::SeqCst), &|line| if line.ends_with("1/4") { early.store(true, Ordering::SeqCst) }));
    assert_eq!(result, Err("cancelled".into()));
    assert_eq!(described(&directory), before);
    let late = AtomicBool::new(false);
    let directory = born("late", 24 * 1073741824);
    let second = born("late-second", 24 * 1073741824);
    let result = grow_directories(&[part(&directory, need), part(&second, need)], false, &plain(&SystemFiles, Some(100_000_000_000)), &control(&|| late.load(Ordering::SeqCst), &|line| if line.ends_with("2/4") { late.store(true, Ordering::SeqCst) }));
    assert_eq!(result, Err("cancelled".into()));
    assert_eq!(described(&directory), State { capacity: need, consistent: true, strays: vec![], content: "cache bytes".into() });
}

#[test]
fn a_growth_that_a_crash_interrupted_is_finished_or_undone_by_the_next_pass_and_said_in_both_languages() {
    let need = 40 * 1073741824;
    let quiet = control(&|| false, &|_| {});
    let directory = born("crash", 24 * 1073741824);
    let count = { let probe = Dying::new(None); let dir = born("count", 24 * 1073741824); grow_directories(&[part(&dir, need)], false, &plain(&probe, Some(100_000_000_000)), &quiet).unwrap(); let position = probe.log.lock().unwrap().iter().position(|line| line == "create image.json.next").unwrap(); position + 1 };
    let dying = Dying::new(Some(count));
    let rows = grow_directories(&[part(&directory, need)], false, &plain(&dying, Some(100_000_000_000)), &quiet).unwrap();
    assert!(matches!(&rows[0], Row::Failed { id, .. } if id == "dependencies"));
    let state = described(&directory);
    assert!(state.capacity == need && !state.consistent);
    let rows = grow_directories(&[part(&directory, need)], false, &plain(&SystemFiles, Some(100_000_000_000)), &quiet).unwrap();
    let Row::Skipped { kind, note, .. } = &rows[0] else { panic!("skipped row expected") };
    let (english, german) = note.split_once(" / ").unwrap();
    assert!(*kind == "recovered" && english.contains("finished") && german.contains("abgeschlossen") && english.contains(&(need / MIB).to_string()));
    assert_eq!(described(&directory), State { capacity: need, consistent: true, strays: vec![], content: "cache bytes".into() });
    let other = born("stray", 64 * 1073741824);
    std::fs::write(other.join("fixed.dir.next"), "half").unwrap();
    let rows = grow_directories(&[part(&other, need)], false, &plain(&SystemFiles, Some(100_000_000_000)), &quiet).unwrap();
    let Row::Skipped { note, .. } = &rows[0] else { panic!("skipped row expected") };
    let (english, german) = note.split_once(" / ").unwrap();
    assert!(english.contains("undone") && german.contains("zurückgenommen"));
    assert!(described(&other).strays.is_empty());
}

#[test]
fn every_effect_failed_in_turn_leaves_the_old_or_the_new_valid_state_and_recovery_is_exact_and_idempotent() {
    let quiet = control(&|| false, &|_| {});
    let probe = Dying::new(None);
    let first = born("log", OLD);
    grow_directory(&probe, &first, NEW, &quiet, "x").unwrap();
    let log = probe.log.lock().unwrap().clone();
    let at = |line: &str| log.iter().position(|row| row == line).unwrap() + 1;
    let (staged_anchor, commit, staged_receipt, receipt) = (at("create fixed.dir.next"), at("rename fixed.dir.next"), at("create image.json.next"), at("rename image.json.next"));
    assert!(staged_anchor < commit && commit < staged_receipt && staged_receipt < receipt && receipt < log.len());
    for crash in 1..=log.len() {
        let directory = born("turn", OLD);
        let label = format!("crash before effect {crash} of {} ({})", log.len(), log[crash - 1]);
        assert!(grow_directory(&Dying::new(Some(crash)), &directory, NEW, &quiet, "x").is_err(), "{label}");
        let state = described(&directory);
        if crash <= commit { assert_eq!((state.capacity, state.consistent), (OLD, true), "{label}"); } else { assert_eq!(state.capacity, NEW, "{label}"); }
        if crash > commit && crash <= receipt { assert!(!state.consistent, "{label}"); }
        if crash > receipt { assert!(state.consistent, "{label}"); }
        if crash > staged_anchor && crash <= commit { assert_eq!(state.strays, ["fixed.dir.next"], "{label}"); }
        if crash > staged_receipt && crash <= receipt { assert_eq!(state.strays, ["image.json.next"], "{label}"); }
        assert_eq!(state.content, "cache bytes", "{label}");
        let expected = if crash > commit && crash <= receipt { Recovery::Completed } else if !state.strays.is_empty() { Recovery::RolledBack } else { Recovery::Clean };
        assert_eq!(recover(&SystemFiles, &directory), Ok(expected), "{label}");
        assert_eq!(described(&directory), State { capacity: if crash <= commit { OLD } else { NEW }, consistent: true, strays: vec![], content: "cache bytes".into() }, "{label}");
        let sealed = (std::fs::read(directory.join("fixed.dir")).unwrap(), std::fs::read(directory.join("image.json")).unwrap());
        assert_eq!(recover(&SystemFiles, &directory), Ok(Recovery::Clean), "{label}");
        assert_eq!(sealed, (std::fs::read(directory.join("fixed.dir")).unwrap(), std::fs::read(directory.join("image.json")).unwrap()), "{label}");
        assert_eq!(pending(&SystemFiles, &directory), Ok(false), "{label}");
    }
}

#[test]
fn a_pair_that_disagrees_otherwise_is_refused_untouched() {
    let directory = born("damaged", OLD);
    std::fs::write(directory.join("image.json"), "{\"version\":1}\n").unwrap();
    let before = std::fs::read(directory.join("fixed.dir")).unwrap();
    let error = grow_directory(&SystemFiles, &directory, NEW, &control(&|| false, &|_| {}), "x").unwrap_err();
    assert!(error.contains("disagree") && error.contains("widersprechen"));
    assert_eq!(before, std::fs::read(directory.join("fixed.dir")).unwrap());
    let target = born("target", OLD);
    assert!(grow_directory(&SystemFiles, &target, OLD, &control(&|| false, &|_| {}), "x").unwrap_err().contains("unit-aligned"));
}

#[test]
fn usage_counts_allocated_blocks_once_per_hard_link_and_stops_when_cancelled() {
    let root = std::env::temp_dir().join(format!("dg-usage-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("a")).unwrap();
    std::fs::write(root.join("a").join("one"), vec![7u8; 10000]).unwrap();
    std::fs::hard_link(root.join("a").join("one"), root.join("two")).unwrap();
    let live = Control { cancelled: &|| false, progress: &|_| {} };
    let single = measure_usage(&root, 1 << 20, &live).unwrap();
    std::fs::write(root.join("three"), vec![7u8; 10000]).unwrap();
    assert!(measure_usage(&root, 1 << 20, &live).unwrap() > single);
    assert!(single >= 10000);
    assert_eq!(measure_usage(&root, 1 << 20, &Control { cancelled: &|| true, progress: &|_| {} }), Err("cancelled".into()));
    assert!(measure_usage(&root, 1, &live).is_ok());
    let _ = std::fs::remove_dir_all(&root);
}

fn delta(text: Option<&str>, base: u64) -> u64 {
    let Some(text) = text else { return base };
    let (sign, rest) = text.split_at(1);
    let amount = match rest.split_once("MiB*") { Some((_, times)) => MIB * times.parse::<u64>().unwrap(), None if rest == "MiB" => MIB, None => rest.parse::<u64>().unwrap() };
    if sign == "+" { base + amount } else { base - amount }
}

fn reconcile_directory(row: &Json) -> PathBuf {
    let directory = born("reconcile", OLD);
    let field = |key: &str| row.get(key);
    let mut anchor = read_anchor_file(&SystemFiles, &directory).unwrap();
    let live = anchor.underlying.clone();
    if field("liveIno").is_some() {
        anchor.underlying.ino = (live.ino.parse::<u64>().unwrap() + 1).to_string();
        std::fs::remove_file(directory.join("fixed.dir")).unwrap();
        std::fs::write(directory.join("fixed.dir"), anchor_bytes(&anchor).unwrap()).unwrap();
    }
    let (dev, ino, size) = SystemFiles.stat(&directory.join("fixed.dir")).unwrap().unwrap();
    let patch = field("receipt");
    let change = |key: &str, base: u64| delta(patch.and_then(|row| row.get(key)).and_then(Json::as_str), base);
    let mounted = if field("mountAsNumbers").is_some() { Json::obj().with("dev", Json::from(live.dev.parse::<u64>().unwrap())).with("ino", Json::from(live.ino.parse::<u64>().unwrap())).with("mode", Json::from(live.mode)) }
        else if field("mountIno").is_some() { Json::obj().with("dev", Json::str(live.dev.as_str())).with("ino", Json::str((live.ino.parse::<u64>().unwrap() + 1).to_string().as_str())).with("mode", Json::from(live.mode)) }
        else { Json::obj().with("dev", Json::str(live.dev.as_str())).with("ino", Json::str(live.ino.as_str())).with("mode", Json::from(live.mode)) };
    let receipt = Json::obj().with("version", Json::Int(1)).with("mountDirectory", mounted).with("platform", Json::str("linux")).with("dev", Json::from(change("dev", dev))).with("ino", Json::from(change("ino", ino))).with("size", Json::from(change("size", size))).with("filesystemBytes", Json::from(change("filesystemBytes", OLD - MIB))).with("maximumPhysicalBytes", Json::from(change("maximumPhysicalBytes", OLD)));
    std::fs::write(directory.join("image.json"), format!("{}\n", receipt.compact())).unwrap();
    directory
}

#[test]
fn reconciliation_plays_the_shared_vectors_and_equals_the_python_oracle() {
    let text = include_str!("reconcile.json");
    let fixture = Json::parse(text).unwrap();
    let run = std::process::Command::new("python3").args(["-I", concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/reconcile.py")]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().and_then(|mut child| { use std::io::Write; child.stdin.take().unwrap().write_all(text.as_bytes())?; child.wait_with_output() }).unwrap();
    assert!(run.status.success());
    let oracle = Json::parse(&String::from_utf8(run.stdout).unwrap()).unwrap();
    for row in fixture.get("cases").unwrap().as_array() {
        let id = row.get("id").and_then(Json::as_str).unwrap();
        let expected = row.get("expected").unwrap();
        assert_eq!(oracle.get(id).unwrap().compact(), expected.compact(), "{id}");
        let directory = reconcile_directory(row);
        let seen = Mutex::new(Vec::<String>::new());
        let record = |line: &str| seen.lock().unwrap().push(line.to_owned());
        let live = Control { cancelled: &|| false, progress: &record };
        let outcome = expected.get("outcome").and_then(Json::as_str).unwrap();
        let result = grow_directory(&SystemFiles, &directory, NEW, &live, "dependencies");
        if outcome == "foreign" {
            let message = result.unwrap_err();
            assert!(message.contains("describe different partitions") && message.contains("beschreiben verschiedene Partitionen") && message.contains("\"ino\""), "{id}: {message}");
            assert!(!seen.lock().unwrap().iter().any(|line| line.starts_with("storage-reconciled")), "{id}");
            continue;
        }
        assert_eq!(result.unwrap(), (OLD, NEW), "{id}");
        assert_eq!(described(&directory), State { capacity: NEW, consistent: true, strays: vec![], content: "cache bytes".into() }, "{id}");
        let audits: Vec<String> = seen.lock().unwrap().iter().filter(|line| line.starts_with("storage-reconciled")).cloned().collect();
        let fields: Vec<&str> = expected.get("fields").unwrap().as_array().iter().map(|field| field.as_str().unwrap()).collect();
        if outcome == "reconciled" { assert_eq!(audits, vec![format!("storage-reconciled:dependencies:{}", fields.join(","))], "{id}"); } else { assert!(audits.is_empty(), "{id}"); }
    }
}

#[test]
fn a_pass_reconciles_a_drifted_receipt_before_growing_and_says_so_in_both_languages() {
    let directory = born("pass-drift", 24 * 1073741824);
    let stale = std::fs::read_to_string(directory.join("image.json")).unwrap().replace("\"size\":", "\"size\":1");
    std::fs::write(directory.join("image.json"), stale).unwrap();
    let need = 40 * 1073741824;
    let rows = grow_directories(&[part(&directory, need)], false, &plain(&SystemFiles, Some(100_000_000_000)), &control(&|| false, &|_| {})).unwrap();
    assert_eq!(rows.len(), 2);
    match &rows[0] { Row::Skipped { kind, note, .. } => { assert_eq!(*kind, "reconciled"); assert!(note.contains("same partition") && note.contains("dieselbe Partition") && note.contains("size")); } other => panic!("{other:?}") }
    assert_eq!(rows[1], Row::Grown { id: "dependencies".into(), added_bytes: need - 24 * 1073741824 });
    assert_eq!(described(&directory), State { capacity: need, consistent: true, strays: vec![], content: "cache bytes".into() });
}

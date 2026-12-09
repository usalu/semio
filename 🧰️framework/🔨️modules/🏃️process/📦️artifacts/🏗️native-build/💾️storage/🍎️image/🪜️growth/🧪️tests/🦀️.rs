//! 🧪️ The shard growth plan against the independent python oracle of the TypeScript twin and the pass against a fake world on a real ledger.

use semio_framework_io_ordered_json::Json;
use semio_framework_native_image_grow::{Control, ImageLease, Leased, Row};
use semio_framework_native_image_shard_growth::*;
use std::{path::{Path, PathBuf}, sync::Mutex};

const GIB: i64 = 1 << 30;

fn corpus() -> Json { Json::parse(include_str!("🔣️.json")).expect("corpus") }

fn number(value: &Json, key: &str) -> Option<i64> { value.get(key).and_then(Json::as_f64).map(|value| value as i64) }

#[test]
fn the_growth_plan_equals_the_python_oracle_on_every_case() {
    let (corpus, answers) = (corpus(), Json::parse(include_str!("📄️answers.json")).expect("answers"));
    let rule = corpus.get("rule").unwrap();
    let (cases, expected) = (corpus.get("growth").unwrap().as_array(), answers.get("growth").unwrap().as_array());
    assert_eq!(cases.len(), expected.len());
    assert!(cases.len() > 300);
    for (case, want) in cases.iter().zip(expected) {
        let facts = case.get("facts").unwrap();
        let got = plan(case.get("platform").unwrap().as_str().unwrap(), rule, &Facts { capacity_bytes: number(facts, "capacityBytes").unwrap(), used_bytes: number(facts, "usedBytes").unwrap(), measured_bytes: number(facts, "measuredBytes"), host_free_bytes: number(facts, "hostFreeBytes").unwrap(), host_keep_bytes: number(facts, "hostKeepBytes"), budget_room_bytes: number(facts, "budgetRoomBytes"), held: facts.get("held").and_then(Json::as_bool).unwrap_or(false) });
        let name = case.get("name").unwrap().as_str().unwrap();
        assert_eq!((got.action, got.mode, got.reason), (want.get("action").unwrap().as_str().unwrap(), want.get("mode").unwrap().as_str().unwrap(), want.get("reason").unwrap().as_str().unwrap()), "{name}");
        assert_eq!((got.target_bytes, got.delta_bytes), (number(want, "targetBytes").unwrap(), number(want, "deltaBytes").unwrap()), "{name}");
    }
}

fn directory(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("shard-growth-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn ledger(directory: &Path, lines: &[&str]) { std::fs::write(directory.join("shards.jsonl"), lines.iter().map(|line| format!("{line}\n")).collect::<String>()).unwrap(); }

fn born(id: &str, capacity: i64) -> String { format!(r#"{{"type":"born","id":"{id}","key":"{id}","root":0,"path":"u/l/{id}","capacityBytes":{capacity},"atMs":1}}"#) }

struct Fake { used: i64, free: i64, busy: Vec<String>, holders: usize, resized: Mutex<Vec<(String, i64)>>, fail: Option<&'static str>, locked: Mutex<Vec<String>> }

impl Fake { fn new(used: i64, free: i64) -> Self { Fake { used, free, busy: Vec::new(), holders: 0, resized: Mutex::new(Vec::new()), fail: None, locked: Mutex::new(Vec::new()) } } }

impl ImageLease for Fake {
    fn try_exclusive(&self, id: &str, _: &Path) -> Result<Leased, String> { self.locked.lock().unwrap().push(id.to_owned()); Ok(if self.busy.iter().any(|row| row == id) { Leased::Busy } else { Leased::Unneeded }) }
}

impl World for Fake {
    fn measure(&self, _: &Layout) -> Option<Measure> { Some(Measure { used_bytes: self.used, host_free_bytes: self.free }) }
    fn holders(&self, _: &Layout) -> usize { self.holders }
    fn resize(&self, layout: &Layout, capacity: i64, _: &Layout, _: &Control) -> Result<(), String> { self.resized.lock().unwrap().push((layout.id.clone(), capacity)); self.fail.map_or(Ok(()), |error| Err(error.to_owned())) }
    fn now(&self) -> u64 { 42 }
}

fn rule() -> Json { corpus().get("rule").unwrap().clone() }

fn run(world: &Fake, directory: &Path, platform: &str) -> Result<Vec<Row>, String> { grow_shards(directory, &rule(), platform, world, &Control { cancelled: &|| false, progress: &|_| {} }) }

#[test]
fn a_pressed_shard_grows_and_the_growth_is_logged_after_it_happened() {
    let dir = directory("grown");
    ledger(&dir, &[&born("a1", 4 * GIB)]);
    let world = Fake::new(4 * GIB, 400 * GIB);
    let rows = run(&world, &dir, "darwin").unwrap();
    assert_eq!(rows, vec![Row::Grown { id: "r/a1".into(), added_bytes: 4 * GIB as u64 }]);
    assert_eq!(*world.resized.lock().unwrap(), vec![("a1".to_owned(), 8 * GIB)]);
    assert_eq!(fold(&read_ledger(&dir).unwrap()).unwrap()["a1"].capacity_bytes, 8 * GIB);
    assert_eq!(*world.locked.lock().unwrap(), vec!["r".to_owned(), "a1".to_owned()]);
}

#[test]
fn a_quiet_or_other_platform_pass_changes_nothing() {
    let dir = directory("quiet");
    ledger(&dir, &[&born("a1", 4 * GIB)]);
    let world = Fake::new(GIB, 400 * GIB);
    assert_eq!(run(&world, &dir, "darwin").unwrap(), vec![]);
    assert_eq!(run(&Fake::new(4 * GIB, 400 * GIB), &dir, "linux").unwrap(), vec![]);
    assert!(world.resized.lock().unwrap().is_empty());
    assert_eq!(run(&world, &directory("empty"), "darwin").unwrap(), vec![]);
}

#[test]
fn the_busy_home_lease_a_busy_shard_lease_and_holders_all_mean_held() {
    let dir = directory("held");
    ledger(&dir, &[&born("a1", 4 * GIB)]);
    let mut world = Fake::new(4 * GIB, 400 * GIB);
    world.busy = vec!["r".into()];
    let rows = run(&world, &dir, "darwin").unwrap();
    assert_eq!(rows.len(), 1);
    assert!(matches!(&rows[0], Row::Skipped { id, kind: "held", note, .. } if id == "r" && note.starts_with("Image r is in use and grows to 0 MiB") && note.contains(" / Image r wird benutzt und wächst")));
    world.busy = vec!["a1".into()];
    assert!(matches!(&run(&world, &dir, "darwin").unwrap()[0], Row::Skipped { id, kind: "held", .. } if id == "r/a1"));
    world.busy.clear();
    world.holders = 2;
    assert!(matches!(&run(&world, &dir, "darwin").unwrap()[0], Row::Skipped { kind: "held", .. }));
    assert!(world.resized.lock().unwrap().is_empty());
}

#[test]
fn a_host_that_cannot_keep_its_free_bytes_is_unfit_with_both_numbers() {
    let dir = directory("unfit");
    ledger(&dir, &[&born("a1", 4 * GIB)]);
    let rows = run(&Fake::new(4 * GIB, 3 * GIB), &dir, "darwin").unwrap();
    let Row::Skipped { kind, values, note, .. } = &rows[0] else { panic!("skipped row required") };
    assert_eq!((*kind, values.get("free").and_then(Json::as_f64), values.get("keep").and_then(Json::as_f64)), ("unfit", Some(3072.0), Some(3072.0)));
    assert_eq!(note, "Image r/a1 cannot grow: the host has 3072 MiB free and must keep 3072 MiB. / Image r/a1 kann nicht wachsen: der Host hat 3072 MiB frei und muss 3072 MiB behalten.");
}

#[test]
fn failures_are_rows_a_busy_detach_waits_and_cancellation_ends_the_pass() {
    let dir = directory("failed");
    ledger(&dir, &[&born("a1", 4 * GIB), &born("b2", 4 * GIB)]);
    let mut world = Fake::new(4 * GIB, 400 * GIB);
    world.fail = Some("hdiutil exited with 22\nsecond line");
    let rows = run(&world, &dir, "darwin").unwrap();
    assert_eq!(rows.iter().map(|row| row.json().get("note").and_then(Json::as_str).unwrap_or("").to_owned()).collect::<Vec<_>>(), ["r/a1: hdiutil exited with 22", "r/b2: hdiutil exited with 22"]);
    world.fail = Some("/usr/bin/hdiutil exited with 16");
    assert!(rows_all_held(&run(&world, &dir, "darwin").unwrap()));
    let cancelled = grow_shards(&dir, &rule(), "darwin", &world, &Control { cancelled: &|| true, progress: &|_| {} });
    assert_eq!(cancelled, Err("cancelled".into()));
}

fn rows_all_held(rows: &[Row]) -> bool { rows.len() == 2 && rows.iter().all(|row| matches!(row, Row::Skipped { kind: "held", .. })) }

#[test]
fn the_ledger_ignores_a_torn_line_refuses_damage_and_folds_growth_and_retirement() {
    let dir = directory("ledger");
    std::fs::write(dir.join("shards.jsonl"), format!("{}\n{{\"type\":\"gro", born("a1", 2 * GIB))).unwrap();
    assert_eq!(read_ledger(&dir).unwrap().len(), 1);
    ledger(&dir, &[&born("a1", 2 * GIB), r#"{"type":"grown","id":"a1","capacityBytes":3221225472,"atMs":2}"#, r#"{"type":"grown","id":"a1","capacityBytes":2147483648,"atMs":3}"#, &born("b2", 2 * GIB), r#"{"type":"retired","id":"b2","atMs":4}"#]);
    let live = fold(&read_ledger(&dir).unwrap()).unwrap();
    assert_eq!((live.len(), live["a1"].capacity_bytes), (1, 3 * GIB));
    assert!(fold(&[Json::parse(r#"{"type":"grown","id":"zz","capacityBytes":2147483648,"atMs":1}"#).unwrap()]).is_err());
    assert!(fold(&[Json::parse(r#"{"type":"grown","id":"a1","capacityBytes":2147483648,"atMs":1,"extra":1}"#).unwrap()]).is_err());
    append_grown(&dir, "a1", 4 * GIB, 9).unwrap();
    assert!(std::fs::read_to_string(dir.join("shards.jsonl")).unwrap().ends_with("{\"type\":\"grown\",\"id\":\"a1\",\"capacityBytes\":4294967296,\"atMs\":9}\n"));
}

#[test]
fn holders_busy_statuses_and_layouts_follow_the_authored_protocol() {
    assert_eq!(parse_holders("p12\ncclang\np5\ncrustc\np12\ncignored\n"), vec![(5, "rustc".to_owned()), (12, "clang".to_owned())]);
    assert!(detach_busy("/usr/bin/hdiutil exited with 16") && detach_busy("umount: target is busy") && !detach_busy("hdiutil exited with 160") && !detach_busy("hdiutil exited with 22"));
    let record = Record { id: "a1".into(), key: "a1".into(), root: 0, path: "u/l/a1".into(), capacity_bytes: GIB };
    let layout = shard_layout(Path::new("/c/r"), &record);
    assert_eq!((layout.image.to_str().unwrap(), layout.mount_point.to_str().unwrap()), ("/c/r/s/a1/fixed.dmg", "/c/r/m/u/l/a1"));
    assert_eq!(home_layout(Path::new("/c/r")).mount_point, Path::new("/c/r/m"));
}

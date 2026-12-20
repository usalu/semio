//! 🧪️ The compaction of a whole store against stores written with the journal client: the plan of the retirement, the blob reclaim and its race with a publish, the lock, the record, the litter and the compaction as a whole. Ports of `./🟦️.ts`.

use super::*;
use semio_framework_replica_journal::{append::append_events, blob::blob_path, event::Event, snapshot::read_newest_snapshot};
use semio_framework_replica_operations::snapshot;
use std::{collections::HashMap, sync::atomic::{AtomicU64, Ordering}, time::Duration};

const DAY: f64 = 86_400_000.0;
const HOUR: f64 = 3_600_000.0;

fn scratch(label: &str) -> PathBuf {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("compaction-{label}-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn never() -> bool { false }
fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 }
fn clock() -> f64 { now() as f64 }
fn settings() -> Settings { Settings { automatic: true, snapshot_events: 1000, safety_hours: 24, stale_hours: 12, catch_up_events: 1000 } }
fn hlc(ms: u64, counter: u64, origin: &str) -> String { format!("{ms:013}-{counter:06}-{origin}") }
fn link(origin: &str, ms: u64, counter: u64, path: &str) -> Event { Event { hlc: hlc(ms, counter, origin), path: path.to_owned(), operation: Operation::Link { target: "../keep.txt".to_owned() }, base: None, kind: None } }
fn put(origin: &str, ms: u64, counter: u64, path: &str, sha: &str) -> Event { Event { hlc: hlc(ms, counter, origin), path: path.to_owned(), operation: Operation::Put { sha256: sha.to_owned(), bytes: 3, executable: false }, base: None, kind: None } }
fn append(store: &Path, origin: &str, events: &[Event]) { append_events(store, origin, events, &mut |_| {}, &never).unwrap(); }
fn bulk(store: &Path, origin: &str, count: u64, prefix: &str) { let events: Vec<Event> = (0..count).map(|index| link(origin, 1_700_000_000_000 + index, index, &format!("{prefix}/{index}"))).collect(); append(store, origin, &events); }
fn age(file: &Path, by: f64) { let time = UNIX_EPOCH + Duration::from_millis((clock() - by) as u64); fs::OpenOptions::new().write(true).open(file).unwrap().set_times(fs::FileTimes::new().set_modified(time)).unwrap(); }
fn blob(store: &Path, sha: &str, old: bool) -> PathBuf { let file = blob_path(store, sha).unwrap(); fs::create_dir_all(file.parent().unwrap()).unwrap(); fs::write(&file, "abc").unwrap(); if old { age(&file, 3.0 * DAY); } file }
fn attest(store: &Path, origin: &str, wall: f64, cursors: Value, sync: bool) { let file = store_paths(store).origins.join(origin).join("attest.json"); fs::create_dir_all(file.parent().unwrap()).unwrap(); fs::write(file, json!({"wallMs": wall as u64, "sync": sync, "cursors": cursors}).to_string()).unwrap(); }
fn snapshot_ref(store: &Path) -> SnapshotRef { snapshot(store, "a", &now, &never, &mut |_, _| {}).unwrap(); list_snapshots(store).remove(0) }

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const D: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

#[test]
fn the_cursors_of_a_snapshot_are_read_from_its_tail_and_agree_with_the_streamed_reading() {
    let store = scratch("cursors");
    bulk(&store, "x", 5000, "bulk");
    let made = snapshot_ref(&store);
    assert_eq!(made.cursors["x"].segment, 1);
    let spread = store.join("spread.json");
    fs::write(&spread, format!("{{\"cursors\": {{\"x\": {{\"segment\": 1, \"bytes\": {}}}}}, \"version\": 1, \"hlc\": \"{}\", \"manifest\": {{}}}}", made.cursors["x"].bytes, made.hlc)).unwrap();
    assert_eq!(read_snapshot_cursors(&spread).unwrap(), made.cursors);
    assert_eq!(read_snapshot_cursors(&made.file).unwrap(), made.cursors);
    fs::write(&spread, "{\"cursors\": {\"X\": {\"segment\": 1, \"bytes\": 2}}}").unwrap();
    assert!(read_snapshot_cursors(&spread).is_none());
    assert_eq!(scan_snapshot(&made.file, &made.hlc, &never, &mut |_| {}).unwrap(), 5000);
    assert!(scan_snapshot(&made.file, "1700000000000-000001-x", &never, &mut |_| {}).is_err());
}

#[test]
fn a_live_holder_that_is_far_behind_is_ignored_as_behind_and_a_closer_one_still_holds_the_journal_back() {
    let store = scratch("behind");
    bulk(&store, "x", 9000, "bulk");
    let made = snapshot_ref(&store);
    let at = clock() + 2.0 * DAY;
    attest(&store, "y", at, json!({"x": {"segment": 0, "bytes": 0}}), true);
    let plan = |behind: Option<u64>| plan_retirement(&store, &made, at, DAY, 12.0 * HOUR, behind, &never).unwrap();
    assert!(plan(None).origins["x"].segments.is_empty());
    assert!(plan(Some(1000)).origins["x"].segments.is_empty());
    let file = store_paths(&store).origins.join("y").join("attest.json");
    let mut record: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    record["capabilities"] = json!(["snapshot-resume"]);
    fs::write(&file, record.to_string()).unwrap();
    assert!(plan(Some(1000)).origins["x"].segments.is_empty());
    record["capabilities"] = json!(["snapshot-resume", "journal-gap-jump"]);
    fs::write(&file, record.to_string()).unwrap();
    let far = plan(Some(1000));
    assert_eq!(far.ignored["y"], Blocker::Behind);
    assert_eq!(far.origins["x"].segments, vec![0, 1]);
    assert!(plan(Some(1_000_000)).origins["x"].segments.is_empty());
}

#[test]
fn the_retirement_plan_removes_only_covered_old_segments_below_every_holder_as_a_prefix() {
    let store = scratch("plan");
    bulk(&store, "x", 9000, "bulk");
    bulk(&store, "y", 10, "other");
    let made = snapshot_ref(&store);
    assert_eq!(made.cursors["x"].segment, 2);
    let at = clock() + 2.0 * DAY;
    let plan = |cursors: &BTreeMap<String, Cursor>, now: f64, stale_hours: f64| plan_retirement(&store, &SnapshotRef { cursors: cursors.clone(), ..made.clone() }, now, DAY, stale_hours * HOUR, None, &never).unwrap();
    assert_eq!(plan(&made.cursors, at, 12.0).origins["x"].segments, vec![0, 1]);
    assert!(plan(&made.cursors, at, 12.0).origins["y"].segments.is_empty());
    assert_eq!(plan(&made.cursors, clock(), 12.0).segments, 0);
    let behind = BTreeMap::from([("x".to_owned(), Cursor { segment: 1, bytes: 0 })]);
    assert_eq!(plan(&behind, at, 12.0).origins["x"].segments, vec![0]);
    assert_eq!(plan(&BTreeMap::new(), at, 12.0).segments, 0);
    let ignored = plan(&made.cursors, at, 12.0).ignored;
    assert_eq!((ignored["x"], ignored["y"]), (Blocker::Unattested, Blocker::Unattested));
    attest(&store, "x", at, json!({"x": {"segment": 2, "bytes": 0}}), true);
    attest(&store, "y", at, json!({"x": {"segment": 1, "bytes": 5}}), true);
    let held = plan(&made.cursors, at, 12.0);
    assert_eq!((held.origins["x"].segments.clone(), held.origins["x"].holder.clone(), held.origins["x"].limit), (vec![0], Some("y".to_owned()), 1));
    attest(&store, "y", at, json!({"x": {"segment": 1, "bytes": 5}}), false);
    let off = plan(&made.cursors, at, 12.0);
    assert_eq!((off.ignored["y"], off.origins["x"].segments.clone()), (Blocker::Off, vec![0, 1]));
    attest(&store, "y", at - 13.0 * HOUR, json!({"x": {"segment": 0, "bytes": 0}}), true);
    let stale = plan(&made.cursors, at, 12.0);
    assert_eq!((stale.ignored["y"], stale.origins["x"].segments.clone()), (Blocker::Stale, vec![0, 1]));
    assert!(plan(&made.cursors, at, 24.0).origins["x"].segments.is_empty());
    attest(&store, "y", at, json!({"x": {"segment": 0, "bytes": 0}}), true);
    fs::write(store_paths(&store).origins.join("y").join("retired.json"), json!({"version": 1, "originId": "y", "by": "x", "hlc": hlc(1_700_000_000_000, 0, "x"), "wallMs": 1, "reason": "t", "retired": true}).to_string()).unwrap();
    let retired = plan(&made.cursors, at, 12.0);
    assert!(retired.ignored.get("y").is_none());
    assert!(retired.origins["x"].segments.is_empty() && retired.origins["x"].holder.as_deref() == Some("y"));
    attest(&store, "y", at - 13.0 * HOUR, json!({"x": {"segment": 0, "bytes": 0}}), true);
    let gone = plan(&made.cursors, at, 12.0);
    assert_eq!((gone.ignored["y"], gone.origins["x"].segments.clone()), (Blocker::Stale, vec![0, 1]));
    fs::write(store_paths(&store).origins.join("y").join("attest.json"), "{ torn").unwrap();
    fs::remove_file(store_paths(&store).origins.join("y").join("retired.json")).unwrap();
    assert!(plan(&made.cursors, clock(), 12.0).ignored.get("y").is_none(), "a torn attestation holds back with no cursors until it is stale");
    let folder = store_paths(&store).origins.join("x").join("segments");
    age(&folder.join(segment_name(0)), 3.0 * DAY);
    attest(&store, "y", at, json!({"x": {"segment": 2, "bytes": 0}}), true);
    let young = plan_retirement(&store, &made, clock() + HOUR, DAY, 12.0 * HOUR, None, &never).unwrap();
    assert_eq!(young.origins["x"].segments, vec![0]);
}

#[test]
fn retiring_removes_a_prefix_oldest_first_and_refuses_without_the_snapshot_that_justifies_it() {
    let store = scratch("retire");
    bulk(&store, "x", 9000, "bulk");
    let made = snapshot_ref(&store);
    let plan = plan_retirement(&store, &made, clock() + 2.0 * DAY, DAY, 12.0 * HOUR, None, &never).unwrap();
    assert_eq!(plan.segments, 2);
    let mut steps = Vec::new();
    let gone_snapshot = RetirementPlan { snapshot: store.join("missing.json"), ..plan.clone() };
    assert!(retire_segments(&store, &gone_snapshot, &never, &mut |_, _| {}).is_err());
    let (segments, bytes) = retire_segments(&store, &plan, &never, &mut |done, total| steps.push((done, total))).unwrap();
    assert_eq!((segments, steps), (2, vec![(1, 2), (2, 2)]));
    assert!(bytes > 0);
    let listed: Vec<String> = names(&store_paths(&store).origins.join("x").join("segments"));
    assert_eq!(listed, vec![segment_name(2)]);
}

#[test]
fn a_blob_goes_when_neither_the_snapshot_nor_a_later_event_names_it_and_it_is_old_enough() {
    let store = scratch("blobs");
    append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
    let made = snapshot_ref(&store);
    append(&store, "a", &[put("a", 1_700_000_000_001, 1, "late.txt", C)]);
    for (sha, old) in [(A, true), (B, true), (C, true), (D, false)] { blob(&store, sha, old); }
    let measure = reclaim_blobs(&store, &made, ReclaimOptions::new(clock(), DAY, false, &never)).unwrap();
    assert_eq!((measure.blobs, measure.pending), (1, 1));
    assert!(blob_path(&store, B).unwrap().exists());
    let done = reclaim_blobs(&store, &made, ReclaimOptions::new(clock(), DAY, true, &never)).unwrap();
    assert_eq!((done.blobs, done.pending, done.aborted), (1, 1, false));
    assert!(!blob_path(&store, B).unwrap().exists());
    for sha in [A, C, D] { assert!(blob_path(&store, sha).unwrap().exists()); }
    assert!(names(&trash_of(&store)).is_empty());
}

#[test]
fn a_publish_that_races_with_a_reclaim_never_ends_with_an_event_whose_blob_is_gone() {
    let store = scratch("race");
    append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
    let made = snapshot_ref(&store);
    blob(&store, B, true);
    let held_seen = std::cell::RefCell::new(Vec::new());
    let publisher = store.clone();
    let mut between = |held: &[String]| { held_seen.borrow_mut().extend(held.iter().cloned()); append(&publisher, "a", &[put("a", 1_700_000_000_001, 1, "raced.txt", B)]); };
    let mut options = ReclaimOptions::new(clock(), DAY, true, &never);
    options.between = Some(&mut between);
    let result = reclaim_blobs(&store, &made, options).unwrap();
    assert_eq!(*held_seen.borrow(), vec![B.to_owned()]);
    assert_eq!((result.blobs, result.restored), (0, 1));
    assert!(blob_path(&store, B).unwrap().exists());
    let touched = blob(&store, D, true);
    let trash = trash_of(&store);
    let mut between = |_: &[String]| { for name in names(&trash).into_iter().filter(|name| name.ends_with(D)) { age(&trash.join(name), 0.0); } };
    let mut options = ReclaimOptions::new(clock(), DAY, true, &never);
    options.between = Some(&mut between);
    let again = reclaim_blobs(&store, &made, options).unwrap();
    assert_eq!((again.blobs, again.restored), (0, 1));
    assert!(touched.exists());
}

#[test]
fn a_trash_left_by_a_dead_reclaim_is_put_back_and_a_vanished_segment_stops_the_reclaim() {
    let store = scratch("trash");
    append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
    let made = snapshot_ref(&store);
    fs::create_dir_all(trash_of(&store)).unwrap();
    fs::write(trash_of(&store).join(format!("dead-{B}")), "abc").unwrap();
    assert_eq!(recover_trash(&store).unwrap(), 1);
    assert!(blob_path(&store, B).unwrap().exists());
    bulk(&store, "x", 5000, "bulk");
    let made = snapshot_ref(&store);
    let mut cursors = made.cursors.clone();
    cursors.insert("x".to_owned(), Cursor { segment: 0, bytes: 0 });
    fs::remove_file(store_paths(&store).origins.join("x").join("segments").join(segment_name(0))).unwrap();
    blob(&store, C, true);
    let result = reclaim_blobs(&store, &SnapshotRef { cursors, ..made.clone() }, ReclaimOptions::new(clock(), DAY, true, &never)).unwrap();
    assert!(blob_path(&store, C).unwrap().exists());
    assert!(result.aborted);
    assert_eq!(result.blobs, 0);
}

#[test]
fn damaged_conflict_ledgers_stop_blob_reclaim() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🛡️conflict-ledgers.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let store = scratch("damaged-conflicts");
        append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
        let made = snapshot_ref(&store);
        let kept = blob(&store, B, true);
        fs::write(store_paths(&store).origins.join("a").join("conflicts.json"), row["ledger"].as_str().unwrap()).unwrap();
        assert!(reclaim_blobs(&store, &made, ReclaimOptions::new(clock(), DAY, true, &never)).is_err());
        assert!(kept.exists());
    }
}

#[test]
fn an_unreadable_conflict_ledger_stops_blob_reclaim() {
    let store = scratch("unreadable-conflict");
    append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
    let made = snapshot_ref(&store);
    let kept = blob(&store, B, true);
    fs::create_dir(store_paths(&store).origins.join("a").join("conflicts.json")).unwrap();
    assert!(reclaim_blobs(&store, &made, ReclaimOptions::new(clock(), DAY, true, &never)).is_err());
    assert!(kept.exists());
}

#[test]
fn a_conflict_recorded_during_reclaim_restores_its_staged_blob() {
    let store = scratch("new-conflict");
    append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
    let made = snapshot_ref(&store);
    let kept = blob(&store, B, true);
    let ledger = store_paths(&store).origins.join("a").join("conflicts.json");
    fs::write(&ledger, json!({"version": 1, "originId": "a", "conflicts": []}).to_string()).unwrap();
    let mut record = |_: &[String]| fs::write(&ledger, json!({"version": 1, "originId": "a", "conflicts": [{"retrievable": true, "loserSha256": B}]}).to_string()).unwrap();
    let mut options = ReclaimOptions::new(clock(), DAY, true, &never);
    options.between = Some(&mut record);
    let result = reclaim_blobs(&store, &made, options).unwrap();
    assert!(kept.exists());
    assert_eq!(result.restored, 1);
}

#[test]
fn a_ledger_damaged_during_reclaim_restores_staged_blobs() {
    let store = scratch("damaged-during-reclaim");
    append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
    let made = snapshot_ref(&store);
    let kept = blob(&store, B, true);
    let ledger = store_paths(&store).origins.join("a").join("conflicts.json");
    fs::write(&ledger, json!({"version": 1, "originId": "a", "conflicts": []}).to_string()).unwrap();
    let mut damage = |_: &[String]| fs::write(&ledger, "{damaged").unwrap();
    let mut options = ReclaimOptions::new(clock(), DAY, true, &never);
    options.between = Some(&mut damage);
    assert!(reclaim_blobs(&store, &made, options).is_err());
    assert!(kept.exists());
    assert!(names(&trash_of(&store)).is_empty());
}

#[test]
fn cancelling_the_ledger_recheck_restores_staged_blobs() {
    let store = scratch("cancel-ledger");
    append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
    let made = snapshot_ref(&store);
    let kept = blob(&store, B, true);
    let cancelled = std::cell::Cell::new(false);
    let stop = || cancelled.get();
    let mut cancel = |_: &[String]| cancelled.set(true);
    let mut options = ReclaimOptions::new(clock(), DAY, true, &stop);
    options.between = Some(&mut cancel);
    assert!(reclaim_blobs(&store, &made, options).is_err());
    assert!(kept.exists());
    assert!(names(&trash_of(&store)).is_empty());
}

#[test]
fn a_retrievable_conflict_record_keeps_its_blob() {
    let store = scratch("conflicts");
    append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", A)]);
    let made = snapshot_ref(&store);
    blob(&store, B, true);
    blob(&store, C, true);
    fs::write(store_paths(&store).origins.join("a").join("conflicts.json"), json!({"version": 1.0, "originId": "a", "conflicts": [{"loserSha256": B, "retrievable": true}, {"loserSha256": C, "retrievable": false}]}).to_string()).unwrap();
    let done = reclaim_blobs(&store, &made, ReclaimOptions::new(clock(), DAY, true, &never)).unwrap();
    assert_eq!(done.blobs, 1);
    assert!(blob_path(&store, B).unwrap().exists() && !blob_path(&store, C).unwrap().exists());
}

#[test]
fn two_machines_compacting_at_once_are_safe_and_a_lock_nobody_refreshed_is_taken_over() {
    let store = scratch("lock");
    let inner = with_lock(&store, "a", &now, || with_lock(&store, "b", &now, || 1).unwrap()).unwrap().unwrap();
    assert_eq!(inner, None);
    assert!(!lock_of(&store).exists());
    fs::create_dir_all(lock_of(&store)).unwrap();
    assert!(with_lock(&store, "a", &now, || 1).unwrap().is_none());
    let stale = UNIX_EPOCH + Duration::from_millis((clock() - 3.0 * HOUR) as u64);
    fs::File::open(lock_of(&store)).unwrap().set_times(fs::FileTimes::new().set_modified(stale)).unwrap();
    assert_eq!(with_lock(&store, "a", &now, || 7).unwrap(), Some(7));
    assert!(!lock_of(&store).exists());
}

#[test]
fn the_record_is_written_closed_read_back_and_shown_by_the_store_report() {
    let store = scratch("record");
    let record = json!({"version": 1, "wallMs": 5, "originId": "a", "snapshot": {"hlc": hlc(1_700_000_000_000, 1, "a"), "origin": "a", "entries": 3}, "segments": {"removed": 2, "bytes": 9}, "blobs": {"removed": 1, "bytes": 3, "pending": 4, "pendingBytes": 12}, "snapshots": 1});
    write_record(&store, &record).unwrap();
    assert_eq!(read_record(&store), Some(record.clone()));
    assert!(write_record(&store, &json!({"version": 1})).is_err());
    fs::write(record_of(&store), "{}").unwrap();
    assert_eq!(read_record(&store), None);
    write_record(&store, &record).unwrap();
    bulk(&store, "x", 5000, "bulk");
    snapshot_ref(&store);
    let report = store_report(&store, &settings(), clock() + 2.0 * DAY, true, &never).unwrap();
    assert_eq!((report["journal"]["origins"].clone(), report["journal"]["segments"].clone()), (json!(1), json!(2)));
    assert_eq!(report["snapshot"]["origin"], "a");
    assert_eq!(report["reclaimable"]["blobs"]["count"], 0);
    assert_eq!((report["last"]["blobs"].clone(), report["last"]["pending"].clone()), (json!(1), json!(4)));
}

#[test]
fn the_number_of_events_behind_a_cursor_is_estimated_from_the_heads_without_reading_the_journal() {
    let store = scratch("behind");
    bulk(&store, "x", 9000, "bulk");
    let heads = BTreeMap::from([("x".to_owned(), read_head(&store, "x").unwrap())]);
    assert_eq!(estimate_events_behind(&BTreeMap::new(), &heads, None), 2 * 4096 + heads["x"].as_ref().unwrap().events);
    assert_eq!(estimate_events_behind(&BTreeMap::new(), &heads, Some("x")), 0);
    let head = heads["x"].as_ref().unwrap();
    let at_head = BTreeMap::from([("x".to_owned(), Cursor { segment: head.segment, bytes: head.bytes })]);
    assert_eq!(estimate_events_behind(&at_head, &heads, None), 0);
    assert!(snapshot_saves(&BTreeMap::new(), &at_head, &heads, "me", 1000));
    assert!(!snapshot_saves(&at_head, &at_head, &heads, "me", 1));
    assert!(cursor_ahead(&Cursor { segment: 1, bytes: 0 }, None) && !cursor_ahead(&Cursor { segment: 1, bytes: 0 }, Some(&Cursor { segment: 1, bytes: 0 })));
}

#[test]
fn macos_sidecars_are_swept_when_old_enough_and_nothing_else_is_touched() {
    let store = scratch("litter");
    let paths = store_paths(&store);
    fs::create_dir_all(paths.blobs.join("aa")).unwrap();
    fs::create_dir_all(paths.origins.join("a").join("segments")).unwrap();
    fs::create_dir_all(paths.root.join("fleet").join("code")).unwrap();
    for file in [paths.blobs.join("aa").join("._x"), paths.origins.join("a").join("segments").join(".DS_Store"), paths.root.join("fleet").join("code").join("._kept-lone"), paths.root.join("fleet").join("code").join("._pair"), paths.root.join("fleet").join("code").join("pair"), paths.blobs.join("aa").join("real")] { fs::write(&file, "x").unwrap(); age(&file, 2.0 * DAY); }
    let (files, _) = reclaim_litter(&store, DAY, clock() + 3.0 * DAY, &never).unwrap();
    assert_eq!(files, 3);
    assert!(paths.root.join("fleet").join("code").join("._kept-lone").exists() && paths.blobs.join("aa").join("real").exists() && paths.root.join("fleet").join("code").join("pair").exists());
    let again = reclaim_litter(&store, DAY, clock() + 3.0 * DAY, &never).unwrap();
    assert_eq!(again.0, 0);
}

#[test]
fn a_fleet_compaction_plans_without_writing_applies_on_request_and_records_what_it_did() {
    let store = scratch("fleet");
    assert_eq!(fleet_compact(&store, "a", &settings(), Mode::Plan, true, &now, &never, &mut |_| {}).unwrap().skipped, Some(Skipped::NoSnapshot));
    assert_eq!(fleet_compact(&store, "a", &settings(), Mode::Apply, true, &now, &never, &mut |_| {}).unwrap().skipped, Some(Skipped::Empty));
    bulk(&store, "x", 9000, "bulk");
    append(&store, "a", &[put("a", 1_700_000_100_000, 1, "x.txt", A)]);
    blob(&store, A, true);
    blob(&store, B, true);
    age(&blob(&store, C, false), -3.0 * DAY);
    let later = || now() + 2 * 86_400_000;
    let planned = fleet_compact(&store, "a", &settings(), Mode::Apply, true, &later, &never, &mut |_| {}).unwrap();
    assert_eq!((planned.skipped, planned.entries, planned.segments, planned.blobs), (None, 9001, 2, 1));
    assert_eq!(planned.snapshots, 0);
    assert!(read_record(&store).is_some_and(|record| record["blobs"]["removed"] == 1 && record["segments"]["removed"] == 2));
    assert!(!blob_path(&store, B).unwrap().exists() && blob_path(&store, A).unwrap().exists());
    let events = std::cell::RefCell::new(Vec::new());
    let again = fleet_compact(&store, "a", &settings(), Mode::Plan, true, &later, &never, &mut |event| events.borrow_mut().push(format!("{event:?}"))).unwrap();
    assert_eq!((again.segments, again.blobs, again.mode), (0, 0, Mode::Plan));
    assert!(again.to_json()["mode"] == "plan" && again.to_json()["snapshot"].is_string());
    let blocked = with_lock(&store, "b", &now, || fleet_compact(&store, "a", &settings(), Mode::Apply, true, &now, &never, &mut |_| {}).unwrap().skipped).unwrap();
    assert_eq!(blocked, Some(Some(Skipped::Locked)));
    let read = read_newest_snapshot(&store, None, &HashMap::<String, Entry>::new, &never).unwrap().unwrap();
    assert_eq!(read.manifest.len(), 9001);
}

#[test]
fn a_cancelled_compaction_stops_with_cancelled_and_leaves_the_lock_free() {
    let store = scratch("cancel");
    bulk(&store, "x", 100, "bulk");
    let result = fleet_compact(&store, "a", &settings(), Mode::Apply, true, &now, &|| true, &mut |_| {});
    assert!(matches!(result, Err(Error::Cancelled)));
    assert!(!lock_of(&store).exists());
}

#[test]
fn a_blob_that_a_fresh_attestation_still_names_as_queued_survives_the_reclaim() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🧺️attested-blobs.json")).unwrap();
    let referenced = fixture["referenced"].as_str().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let store = scratch("attested");
        append(&store, "a", &[put("a", 1_700_000_000_000, 1, "x.txt", referenced)]);
        let made = snapshot_ref(&store);
        blob(&store, referenced, true);
        for sha in fixture["blobs"].as_array().unwrap() { blob(&store, sha.as_str().unwrap(), true); }
        for row in case["attestations"].as_array().unwrap() {
            let origin = row["origin"].as_str().unwrap();
            let mut record = json!({"originId": row["originId"], "wallMs": (clock() - row["ageMs"].as_f64().unwrap()) as u64, "queue": {"incoming": 1}});
            if !row["queueBlobs"].is_null() { record["queue"]["blobs"] = row["queueBlobs"].clone(); }
            let file = store_paths(&store).origins.join(origin).join("attest.json");
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, record.to_string()).unwrap();
        }
        let mut options = ReclaimOptions::new(clock(), DAY, true, &never);
        options.stale_ms = Some(fixture["staleMs"].as_f64().unwrap());
        reclaim_blobs(&store, &made, options).unwrap();
        for sha in case["kept"].as_array().unwrap() { assert!(blob_path(&store, sha.as_str().unwrap()).unwrap().exists(), "{}: kept {sha}", case["name"]); }
        for sha in case["removed"].as_array().unwrap() { assert!(!blob_path(&store, sha.as_str().unwrap()).unwrap().exists(), "{}: removed {sha}", case["name"]); }
        assert!(blob_path(&store, referenced).unwrap().exists());
    }
}

#[test]
fn the_lag_snapshot_rules_get_the_verdicts_of_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../🧲️lag-snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["verdict"].as_array().unwrap() {
        let (behind, rate, saves) = (case["behindEvents"].as_u64().unwrap(), case["ratePerMinute"].as_f64(), case["newestSavesEvents"].as_i64());
        assert_eq!(lag_snapshot::verdict(behind, rate, saves), case["expected"].as_str().unwrap(), "{}", case["name"]);
        match (lag_snapshot::minutes(behind, rate), case["expectedMinutes"].as_f64()) { (None, None) => {}, (Some(left), Some(right)) => assert!((left - right).abs() < 1e-9, "{}", case["name"]), other => panic!("{}: {other:?}", case["name"]) }
    }
    for case in fixture["rate"].as_array().unwrap() {
        let samples: Vec<(u64, u64)> = case["samples"].as_array().unwrap().iter().map(|row| (row["atMs"].as_u64().unwrap(), row["behind"].as_u64().unwrap())).collect();
        match (lag_snapshot::rate(&samples, case["nowMs"].as_u64().unwrap()), case["expected"].as_f64()) { (None, None) => {}, (Some(left), Some(right)) => assert!((left - right).abs() < 1e-9, "{}", case["name"]), other => panic!("{}: {other:?}", case["name"]) }
    }
    for case in fixture["rank"].as_array().unwrap() { assert!((lag_snapshot::rank(case["number"].as_u64().unwrap(), case["origin"].as_str().unwrap(), case["failures"].as_u64().unwrap()) - case["expected"].as_f64().unwrap()).abs() < 1e-12, "{}", case["name"]); }
    for case in fixture["jump"].as_array().unwrap() {
        let got = lag_snapshot::joiner_jump(case["automatic"].as_bool().unwrap(), case["nowMs"].as_u64().unwrap(), case["triedMs"].as_u64(), case["behindEvents"].as_u64().unwrap(), case["savesEvents"].as_i64(), case["catchUpEvents"].as_u64().unwrap());
        assert_eq!(got, case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
    for case in fixture["decision"].as_array().unwrap() { assert_eq!(lag_snapshot::decide(&case["input"]), (case["expected"].as_str().unwrap(), case["expectedWaitMs"].as_u64().unwrap(), case["expectedNumber"].as_u64()), "{}", case["name"]); }
}

#[test]
fn a_replica_far_behind_jumps_to_the_newest_snapshot_that_saves_it_the_bound_and_looks_again_only_after_the_retry() {
    let store = scratch("far-jump");
    bulk(&store, "x", 9000, "bulk");
    let made = snapshot_ref(&store);
    let (empty, at_snapshot) = (BTreeMap::new(), made.cursors.clone());
    let wall = now();
    assert_eq!(joiner_jump_of(&store, "w", &empty, None, wall, &settings()), (true, true));
    let (checked, jump) = joiner_jump_of(&store, "w", &at_snapshot, None, wall, &settings());
    assert!(checked);
    assert!(!jump);
    assert_eq!(joiner_jump_of(&store, "w", &empty, checked.then_some(wall), wall + 1000, &settings()), (false, false));
    assert_eq!(joiner_jump_of(&store, "w", &empty, Some(wall - 1000), wall, &settings()), (false, false));
    assert_eq!(joiner_jump_of(&store, "w", &empty, Some(wall - 31_000), wall, &settings()), (true, true));
    assert_eq!(joiner_jump_of(&store, "w", &empty, None, wall, &Settings { automatic: false, ..settings() }), (false, false));
    assert_eq!(joiner_jump_of(&store, "x", &empty, None, wall, &settings()), (true, false));
    assert_eq!(joiner_jump_of(&store, "w", &empty, None, wall, &Settings { catch_up_events: 1_000_000, ..settings() }), (true, false));
    fs::remove_file(&made.file).unwrap();
    assert_eq!(joiner_jump_of(&store, "w", &empty, None, wall, &settings()), (true, false));
}

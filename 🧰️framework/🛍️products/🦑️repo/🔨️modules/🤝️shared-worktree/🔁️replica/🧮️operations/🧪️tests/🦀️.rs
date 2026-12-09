//! 🧪️ Folding, snapshotting and compacting a store written with the journal client: the fold equals the events, a snapshot is written once, compaction removes only own old segments and unreferenced old blobs and never touches another origin.

use super::*;
use semio_framework_replica_journal::{append::append_events, event::Event};
use std::{sync::atomic::{AtomicU64, Ordering}, time::{SystemTime, UNIX_EPOCH}};

fn scratch(label: &str) -> PathBuf {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("operations-{label}-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn put(hlc: &str, path: &str, sha: &str) -> Event { Event { hlc: hlc.to_owned(), path: path.to_owned(), operation: Operation::Put { sha256: sha.to_owned(), bytes: 3, executable: false }, base: None, kind: None } }

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 }

fn never() -> bool { false }

fn write(store: &Path, origin: &str, events: &[Event]) { append_events(store, origin, events, &mut |_| {}, &never).unwrap(); }

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

#[test]
fn the_fold_keeps_the_greater_hlc_per_path_across_origins_and_reports_progress() {
    let store = scratch("fold");
    write(&store, "a", &[put("1700000000000-000001-a", "x.txt", A), put("1700000000001-000001-a", "y.txt", A)]);
    write(&store, "b", &[put("1700000000002-000001-b", "x.txt", B)]);
    let mut steps = Vec::new();
    let folded = fold_store(&store, &now, &never, &mut |done, total| steps.push((done, total))).unwrap();
    assert!(!folded.incomplete);
    assert_eq!(folded.manifest.len(), 2);
    assert_eq!(folded.manifest["x.txt"].hlc, "1700000000002-000001-b");
    assert_eq!(folded.hlc, "1700000000002-000001-b");
    assert_eq!(steps, vec![(1, 2), (2, 2)]);
    assert_eq!(folded.cursors.len(), 2);
}

#[test]
fn an_event_more_than_a_minute_ahead_of_the_clock_stops_the_fold_of_its_origin_in_front_of_it() {
    let store = scratch("skew");
    write(&store, "a", &[put("1700000000000-000001-a", "x.txt", A), put("1700000900000-000001-a", "late.txt", B)]);
    let folded = fold_store(&store, &|| 1_700_000_100_000, &never, &mut |_, _| {}).unwrap();
    assert!(folded.manifest.contains_key("x.txt"));
    assert!(!folded.manifest.contains_key("late.txt"));
}

#[test]
fn a_snapshot_is_written_once_for_the_same_fold_and_an_empty_store_has_none() {
    let store = scratch("snapshot");
    assert_eq!(snapshot(&store, "a", &now, &never, &mut |_, _| {}).unwrap(), None);
    write(&store, "a", &[put("1700000000000-000001-a", "x.txt", A)]);
    let first = snapshot(&store, "a", &now, &never, &mut |_, _| {}).unwrap().unwrap();
    assert!(first.created && first.entries == 1 && first.file.is_file());
    let again = snapshot(&store, "a", &now, &never, &mut |_, _| {}).unwrap().unwrap();
    assert!(!again.created && again.file == first.file);
    let read = read_newest_snapshot(&store, None, &HashMap::<String, Entry>::new, &never).unwrap().unwrap();
    assert_eq!(read.hlc, first.hlc);
    assert_eq!(read.manifest.len(), 1);
}

#[test]
fn compaction_collects_only_old_unreferenced_blobs_and_never_the_referenced_or_young_ones() {
    let store = scratch("compact");
    write(&store, "a", &[put("1700000000000-000001-a", "x.txt", A)]);
    let paths = store_paths(&store);
    for sha in [A, B, C] { let file = blob_path(&store, sha).unwrap(); fs::create_dir_all(file.parent().unwrap()).unwrap(); fs::write(file, "abc").unwrap(); }
    let young = blob_path(&store, C).unwrap();
    let old = std::fs::FileTimes::new().set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000));
    for sha in [A, B] { fs::OpenOptions::new().write(true).open(blob_path(&store, sha).unwrap()).unwrap().set_times(old).unwrap(); }
    let kept = compact(&store, "a", 7, false, &now, &never, &mut |_, _| {}).unwrap();
    assert_eq!((kept.blobs, kept.segments), (0, 0));
    assert!(blob_path(&store, B).unwrap().exists());
    let done = compact(&store, "a", 7, true, &now, &never, &mut |_, _| {}).unwrap();
    assert_eq!(done.blobs, 1);
    assert!(blob_path(&store, A).unwrap().exists());
    assert!(!blob_path(&store, B).unwrap().exists());
    assert!(young.exists());
    assert!(paths.snapshots.join("a").is_dir());
}

//! 🧪️ Loads the checkpoint of the committed state fixture (written by the TypeScript codec) into the Rust tables and compares the digest, the projections, the origins and the memo with the oracle; rewrites it and reads it again; replays logs; checks the path book, the incremental digest against a from-scratch fold, the case folds and the queue on deterministic random operations.

use crate::{folds::Queue, load::{apply, checkpoint_of, load_checkpoint, replay_log, store_entry, Memo, Tables}, path::{Book, PAGE_BYTES}, table::{Op, Table}, terms::{bucket_of, buckets_hex, digest_hex, empty_buckets, fold_bucket, fold_term, manifest_term}};
use semio_framework_io_base64::base64_standard_decode;
use semio_framework_replica_state::{checkpoint, wal::{self, Entry, Family, Operation, Record}};
use serde_json::Value;
use std::{fs, path::PathBuf};

fn fixture() -> Value { serde_json::from_str(include_str!("../../💾️state/🧪️tests/🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!("replica-book-{name}-{}-{}", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn hex(text: &str) -> [u8; 32] { let mut out = [0u8; 32]; for (index, pair) in text.as_bytes().chunks(2).enumerate() { out[index] = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap(); } out }

fn entry_of(row: &Value, local: bool) -> Entry {
    let operation = match row["operation"].as_str().unwrap() {
        "put" => Operation::Put { sha256: hex(row["sha256"].as_str().unwrap()), bytes: row["bytes"].as_f64().unwrap(), executable: row["executable"].as_bool().unwrap() },
        "link" => Operation::Link { target: row["target"].as_str().unwrap().to_owned() },
        _ => Operation::Delete,
    };
    Entry { hlc: row["hlc"].as_str().unwrap().to_owned(), operation, mtime_ms: local.then(|| row["mtimeMs"].as_f64().unwrap_or(0.0)), seen_ms: row["seenMs"].as_f64().filter(|_| local), unverified: local && row["unverified"].as_bool().unwrap_or(false) }
}

fn loaded() -> (Tables, Memo, PathBuf) {
    let root = scratch("fixture");
    let data = base64_standard_decode(fixture()["checkpoints"][0]["base64"].as_str().unwrap()).unwrap();
    fs::write(root.join("state.ckp"), data).unwrap();
    let (mut tables, mut memo) = (Tables::default(), Memo::new());
    assert_eq!(load_checkpoint(&root.join("state.ckp"), &mut tables, &mut memo).unwrap().unwrap().generation, 1);
    (tables, memo, root)
}

#[test]
fn the_checkpoint_of_the_oracle_loads_into_the_same_tables_and_the_same_digest() {
    let (tables, memo, root) = loaded();
    let decoded = &fixture()["checkpoints"][0]["decoded"];
    assert_eq!(tables.files.manifest_hex(), decoded["manifest"]["digest"].as_str().unwrap());
    assert_eq!(tables.files.shared, decoded["manifest"]["shared"].as_i64().unwrap());
    assert_eq!(tables.book.origins, ["a1", "b2", "c-3"]);
    assert_eq!(tables.files.size as u64, decoded["header"]["files"].as_u64().unwrap());
    assert_eq!(tables.queue.size as u64 + tables.queue.flags.iter().filter(|flag| **flag == 2).count() as u64, decoded["header"]["queue"].as_u64().unwrap());
    for row in decoded["files"].as_array().unwrap() { assert_eq!(tables.files.get(&tables.book, row["path"].as_str().unwrap()), Some(entry_of(row, true)), "{}", row["path"]); }
    for row in decoded["queue"].as_array().unwrap() {
        let id = tables.book.find(row["path"].as_str().unwrap()).unwrap();
        assert!(tables.queue.held_id(id));
        assert_eq!(tables.manifest.entry_at(&tables.book, id), entry_of(row, false), "{}", row["path"]);
    }
    assert_eq!(memo.get("view").map(|bytes| semio_framework_io_base64::base64_standard_encode(bytes)), decoded["memo"]["view"].as_str().map(str::to_owned));
    let (mut digest, mut buckets) = ([0u8; 32], empty_buckets());
    for id in tables.files.ids() {
        let operation = tables.files.operation_at(id).unwrap();
        let (name, value) = match operation { Op::Put => ("put", tables.files.sha_at(id)), Op::Link => ("link", tables.files.targets[&id].clone()), Op::Delete => ("delete", String::new()) };
        if let Some(term) = manifest_term(&tables.book.name(id), name, &value) { fold_term(&mut digest, &term); fold_bucket(&mut buckets, bucket_of(&tables.book.name(id)), &term); }
    }
    assert_eq!((digest_hex(&digest), buckets_hex(&buckets)), (tables.files.manifest_hex(), tables.files.buckets_hex()));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rewriting_the_loaded_state_reproduces_every_part_of_the_oracle_checkpoint() {
    let (tables, memo, root) = loaded();
    let rewritten = root.join("again.ckp");
    checkpoint::write_checkpoint(&rewritten, &root.join("again.tmp"), &checkpoint_of(&tables, &memo, 1), None, &|| false).unwrap();
    let read = |file: PathBuf| checkpoint::read_checkpoint(&file, &|_| true).unwrap().unwrap().1.into_iter().collect::<std::collections::BTreeMap<_, _>>();
    let (before, after) = (read(root.join("state.ckp")), read(rewritten));
    assert_eq!(before.keys().collect::<Vec<_>>(), after.keys().collect::<Vec<_>>());
    for (name, bytes) in &before { assert_eq!(bytes, &after[name], "{name}"); }
    let (mut second, mut second_memo) = (Tables::default(), Memo::new());
    load_checkpoint(&root.join("again.ckp"), &mut second, &mut second_memo).unwrap();
    assert_eq!((second.files.manifest_hex(), second.files.shared, second_memo), (tables.files.manifest_hex(), tables.files.shared, memo));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_damaged_part_row_count_is_corruption() {
    let (tables, memo, root) = loaded();
    let mut broken = checkpoint_of(&tables, &memo, 1);
    broken.parts.iter_mut().find(|part| part.name == "files.flags").unwrap().bytes = vec![vec![1, 1]];
    checkpoint::write_checkpoint(&root.join("broken.ckp"), &root.join("broken.tmp"), &broken, None, &|| false).unwrap();
    assert!(load_checkpoint(&root.join("broken.ckp"), &mut Tables::default(), &mut Memo::new()).is_err());
    let _ = fs::remove_dir_all(root);
}

fn put(hlc: &str, seed: u8) -> Entry { Entry { hlc: hlc.to_owned(), operation: Operation::Put { sha256: [seed; 32], bytes: f64::from(seed), executable: seed % 2 == 0 }, mtime_ms: Some(5.5), seen_ms: Some(9000.0), unverified: false } }

#[test]
fn the_log_replays_onto_the_checkpoint_and_a_newer_or_older_log_is_judged() {
    let (mut tables, mut memo, root) = loaded();
    let before = tables.files.size;
    let records = vec![
        Record::Path { family: Family::Files, path: "added/new.txt".into(), entry: Some(put("1700000002000-000000-a1", 3)) },
        Record::Path { family: Family::Files, path: "dir0/sub1/file-26.txt".into(), entry: None },
        Record::Path { family: Family::Queue, path: "queued/dir1/sub1/file-1.txt".into(), entry: None },
        Record::Memo { name: "view".into(), value: None },
        Record::Memo { name: "next".into(), value: Some(vec![1, 2, 3]) },
    ];
    wal::append(&root.join("state.wal"), 1, true, &wal::payloads(&records, 1 << 20), None).unwrap();
    let replayed = replay_log(&root.join("state.wal"), 1, &mut tables, &mut memo).unwrap();
    assert!(replayed.good > 0 && replayed.size >= replayed.good);
    assert_eq!((tables.files.size, memo.keys().cloned().collect::<Vec<_>>()), (before, vec!["next".to_owned()]));
    assert!(tables.files.get(&tables.book, "added/new.txt").is_some() && tables.files.get(&tables.book, "dir0/sub1/file-26.txt").is_none());
    assert_eq!(tables.folds.find(&tables.book, "ADDED/NEW.txt").as_deref(), Some("added/new.txt"));
    let (mut stale, mut stale_memo) = (Tables::default(), Memo::new());
    assert_eq!(replay_log(&root.join("state.wal"), 2, &mut stale, &mut stale_memo).unwrap().good, 0);
    assert!(replay_log(&root.join("state.wal"), 0, &mut Tables::default(), &mut Memo::new()).is_err());
    assert_eq!(replay_log(&root.join("missing.wal"), 1, &mut Tables::default(), &mut Memo::new()).unwrap().size, 0);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_book_interns_finds_compacts_and_answers_directory_queries() {
    let mut book = Book::new();
    let names = ["a/b/c.txt", "a/b", "top.txt", ".cache/f/index/x", ".cache/f/index-base", ".git/objects/pack/pack-1.idx", "ünï/é.txt"];
    let ids: Vec<u32> = names.iter().map(|name| book.intern(name).unwrap()).collect();
    assert_eq!(ids, (0..7).collect::<Vec<_>>());
    assert_eq!((book.intern("top.txt").unwrap(), book.find("a/b"), book.find("nope"), book.stage_ids(), book.pack_index_ids()), (2, Some(1), None, &[3u32, 4][..], &[5u32][..]));
    let prefixes = Book::prefixes(["a", ""]);
    assert!(book.below(0, &prefixes, false) && book.below(0, &Book::prefixes(["a/b"]), false) && !book.below(1, &Book::prefixes(["a/b"]), false));
    assert!(book.below(2, &prefixes, true) && !book.below(0, &Book::prefixes(["a"]), true) && book.below(0, &Book::prefixes(["a/b"]), true));
    let mut keep = vec![1u8; 7];
    keep[1] = 0; keep[3] = 0;
    let map = book.compact(&keep);
    assert_eq!(map, [0, -1, 1, -1, 2, 3, 4]);
    assert_eq!((book.count, book.name(1), book.find("a/b"), book.find("ünï/é.txt"), book.pages.len()), (5, "top.txt".to_owned(), None, Some(4), 1));
    assert_eq!(book.stage_ids(), [2]);
    assert_eq!(book.origin("x").unwrap(), 0);
    assert_eq!((book.origin_of("1700000000000-000000-x").unwrap(), book.origin_of("1700000000000-000001-y").unwrap()), (0, 1));
    assert!(book.intern(&"x".repeat(PAGE_BYTES)).is_err());
}

struct Lcg(u64);
impl Lcg { fn next(&mut self, limit: u64) -> u64 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (self.0 >> 33) % limit } }

#[test]
fn the_incremental_digest_equals_the_fold_from_scratch_after_random_writes_clears_and_adoptions() {
    let (mut random, mut book, mut table, mut folds) = (Lcg(7), Book::new(), Table::new(true), crate::folds::Folds::default());
    let mut tables = Tables::default();
    let paths: Vec<String> = (0..40).map(|index| format!("d{}/e{}/f{index}.txt", index % 4, index % 3)).chain([".cache/f/index/a".to_owned(), ".cache/f/index-base".to_owned()]).collect();
    for step in 0..600u64 {
        let path = &paths[random.next(paths.len() as u64) as usize];
        match random.next(4) {
            0 => { table.delete(&book, path); }
            1 => table.set(&mut book, path, &Entry { hlc: format!("{:013}-{:06}-o{}", 1000 + step, step % 7, random.next(3)), operation: Operation::Link { target: format!("t{step}") }, mtime_ms: Some(1.0), seen_ms: None, unverified: false }).unwrap(),
            2 => table.set(&mut book, path, &Entry { hlc: format!("{:013}-000000-o1", 1000 + step), operation: Operation::Delete, mtime_ms: Some(1.0), seen_ms: None, unverified: false }).unwrap(),
            _ => table.set(&mut book, path, &put(&format!("{:013}-000001-o2", 1000 + step), (step % 250) as u8)).unwrap(),
        }
        if step % 50 == 0 { let id = book.find(path).unwrap_or(0); let _ = folds.find(&book, path); if table.live(id) { folds.add(&book, id); } }
    }
    let (mut digest, mut buckets, mut shared) = ([0u8; 32], empty_buckets(), 0);
    for id in table.ids() {
        let (name, value) = match table.operation_at(id).unwrap() { Op::Put => ("put", table.sha_at(id)), Op::Link => ("link", table.targets[&id].clone()), Op::Delete => ("delete", String::new()) };
        if let Some(term) = manifest_term(&book.name(id), name, &value) { fold_term(&mut digest, &term); fold_bucket(&mut buckets, bucket_of(&book.name(id)), &term); shared += 1; }
    }
    assert_eq!((table.manifest_hex(), table.buckets_hex(), table.shared), (digest_hex(&digest), buckets_hex(&buckets), shared));
    let columns = table.columns(table.flags.len());
    let fold = table.fold;
    let mut adopted = Table::new(true);
    adopted.adopt(&book, columns, table.targets.clone(), fold, table.shared);
    assert_eq!((adopted.buckets_hex(), adopted.size), (table.buckets_hex(), table.size));
    for id in table.ids() { assert_eq!(adopted.entry_at(&book, id), table.entry_at(&book, id)); }
    let below = table.folded_below(&book, "d0");
    assert_eq!(below as usize, table.ids().into_iter().filter(|id| table.counted(*id) && book.name(*id).starts_with("d0/")).count());
    table.clear();
    assert_eq!((table.manifest_hex(), table.size, table.shared), ("0".repeat(64), 0, 0));
    store_entry(&mut tables, Family::Files, "Dir/A.txt", Some(&put("1700000000001-000000-o1", 1))).unwrap();
    store_entry(&mut tables, Family::Files, "dir/b.txt", Some(&put("1700000000002-000000-o1", 2))).unwrap();
    assert_eq!((tables.folds.below("dir"), tables.folds.inside("dir"), tables.folds.find(&tables.book, "DIR/a.TXT").as_deref()), (1, 1, Some("Dir/A.txt")));
    apply(&mut tables, &mut Memo::new(), &Record::Path { family: Family::Files, path: "Dir/A.txt".into(), entry: None }).unwrap();
    assert_eq!(tables.folds.find(&tables.book, "dir/a.txt"), None);
}

#[test]
fn the_queue_keeps_pending_and_parked_ids_apart() {
    let mut queue = Queue::default();
    assert!(queue.add_id(5) && !queue.add_id(5) && queue.add_id(2));
    queue.park_id(2);
    assert_eq!((queue.size, queue.held_snapshot(), queue.snapshot(), queue.has_id(2), queue.held_id(2)), (1, vec![2, 5], vec![5], false, true));
    assert!(queue.remove_id(5) && !queue.remove_id(99));
    queue.remap(&[-1, -1, 0], 1);
    assert_eq!(queue.held_snapshot(), [0]);
}

#[path = "🔁️replay/🦀️.rs"]
mod previous_replay;

#[test]
fn a_local_row_carries_the_verified_bit_and_a_row_without_it_reads_unverified() {
    let (mut book, mut table, mut shared) = (Book::new(), Table::new(true), Table::new(false));
    table.set(&mut book, "v.txt", &put("1700000000001-000001-o1", 1)).unwrap();
    table.set(&mut book, "u.txt", &Entry { unverified: true, ..put("1700000000002-000001-o1", 2) }).unwrap();
    shared.set(&mut book, "s.txt", &put("1700000000003-000001-o1", 3)).unwrap();
    let bit = |table: &Table, book: &Book, path: &str| table.flags[book.find(path).unwrap() as usize] & 32;
    assert_eq!((bit(&table, &book, "v.txt"), bit(&table, &book, "u.txt")), (32, 0));
    assert_eq!([table.get(&book, "v.txt"), table.get(&book, "u.txt"), shared.get(&book, "s.txt")].map(|entry| entry.unwrap().unverified), [false, true, false]);
    let id = book.find("v.txt").unwrap() as usize;
    table.flags[id] &= !32;
    assert!(table.get(&book, "v.txt").unwrap().unverified, "a row of an older checkpoint has no verified bit");
}

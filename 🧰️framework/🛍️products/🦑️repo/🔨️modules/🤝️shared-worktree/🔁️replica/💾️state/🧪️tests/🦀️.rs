//! 🧪️ Runs the language-agnostic fixture `🧫️fixtures/🔣️.json` (checkpoint and logs written by the TypeScript codec and read by the Python oracle) and the corruption, crash and round-trip cases.

use super::{checkpoint::{self, Checkpoint, Part}, wal::{self, Entry, Family, Operation, Record, Verdict}, Error};
use semio_framework_io_base64::{base64_standard_decode, base64_standard_encode};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-state-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn hex(bytes: &[u8]) -> String { semio_framework_hash::hex_lower(bytes) }

fn as_json(record: &Record) -> Value {
    match record {
        Record::Memo { name, value } => json!({"kind": "memo", "name": name, "value": value.as_ref().map(base64_standard_encode)}),
        Record::Path { family, path, entry } => {
            let kind = if *family == Family::Files { "files" } else { "queue" };
            let Some(entry) = entry else { return json!({"kind": kind, "path": path, "entry": null}); };
            let mut object = serde_json::Map::new();
            object.insert("hlc".into(), entry.hlc.clone().into());
            match &entry.operation {
                Operation::Put { sha256, bytes, executable } => { object.insert("operation".into(), "put".into()); object.insert("sha256".into(), hex(sha256).into()); object.insert("bytes".into(), json!(*bytes as u64)); object.insert("executable".into(), (*executable).into()); }
                Operation::Delete => { object.insert("operation".into(), "delete".into()); }
                Operation::Link { target } => { object.insert("operation".into(), "link".into()); object.insert("target".into(), target.clone().into()); }
            }
            if let Some(mtime) = entry.mtime_ms { object.insert("mtimeMs".into(), number(mtime)); }
            if let Some(seen) = entry.seen_ms { object.insert("seenMs".into(), number(seen)); }
            if entry.unverified { object.insert("unverified".into(), true.into()); }
            json!({"kind": kind, "path": path, "entry": Value::Object(object)})
        }
    }
}

fn number(value: f64) -> Value { if value.fract() == 0.0 { json!(value as u64) } else { json!(value) } }

fn sorted(mut rows: Vec<Value>) -> Vec<String> { let mut texts: Vec<String> = rows.drain(..).map(|row| row.to_string()).collect(); texts.sort(); texts }

#[test]
fn the_logs_of_the_fixture_get_the_verdict_generation_and_records_of_the_oracle() {
    for item in fixture()["logs"].as_array().unwrap() {
        let data = base64_standard_decode(item["base64"].as_str().unwrap()).unwrap();
        let scanned = wal::scan(&data);
        let verdict = match scanned.verdict { Verdict::Empty => "empty", Verdict::Clean => "clean", Verdict::Torn => "torn", Verdict::Corrupt => "corrupt" };
        assert_eq!((verdict, scanned.good as u64, scanned.generation.map(u64::from)), (item["verdict"].as_str().unwrap(), item["good"].as_u64().unwrap(), item["generation"].as_u64()), "{}", item["name"]);
        let records: Vec<Value> = scanned.payloads.iter().flat_map(|payload| wal::decode(payload).unwrap()).map(|record| as_json(&record)).collect();
        assert_eq!(sorted(records), sorted(item["records"].as_array().unwrap().clone()), "{}", item["name"]);
    }
}

#[test]
fn the_checkpoint_of_the_fixture_is_verified_and_rewritten_byte_for_byte() {
    let item = &fixture()["checkpoints"][0];
    let bytes = base64_standard_decode(item["base64"].as_str().unwrap()).unwrap();
    let directory = scratch("fixture");
    let file = directory.join("state.ckp");
    fs::write(&file, &bytes).unwrap();
    let (header, parts) = checkpoint::read_checkpoint(&file, &|_| true).unwrap().unwrap();
    let want = &item["decoded"]["header"];
    assert_eq!((u64::from(header.generation), u64::from(header.paths), u64::from(header.files), u64::from(header.queue), u64::from(header.parts), header.payload_bytes, header.sha256.as_str()), (want["generation"].as_u64().unwrap(), want["paths"].as_u64().unwrap(), want["files"].as_u64().unwrap(), want["queue"].as_u64().unwrap(), want["parts"].as_u64().unwrap(), want["payloadBytes"].as_u64().unwrap(), want["sha256"].as_str().unwrap()));
    for (row, (name, bytes)) in item["decoded"]["parts"].as_array().unwrap().iter().zip(&parts) { assert_eq!((row["name"].as_str().unwrap(), row["length"].as_u64().unwrap()), (name.as_str(), bytes.len() as u64)); }
    let again = Checkpoint { generation: header.generation, paths: header.paths, files: header.files, queue: header.queue, parts: parts.into_iter().map(|(name, bytes)| Part { name, bytes: vec![bytes] }).collect() };
    let rewritten = directory.join("again.ckp");
    checkpoint::write_checkpoint(&rewritten, &directory.join("tmp"), &again, None, &|| false).unwrap();
    assert_eq!(fs::read(&rewritten).unwrap(), bytes);
}

fn small() -> Checkpoint { Checkpoint { generation: 1, paths: 3, files: 2, queue: 1, parts: vec![Part { name: "meta".into(), bytes: vec![(0..32).map(|index| index + 1).collect()] }, Part { name: "book.pages".into(), bytes: vec![(0..300).map(|index| (index * 3 % 256) as u8).collect(), vec![9, 9, 9]] }, Part { name: "memo:x".into(), bytes: vec![] }] } }

#[test]
fn a_checkpoint_is_closed_any_truncation_and_any_flipped_byte_is_detected() {
    let directory = scratch("corrupt");
    let file = directory.join("state.ckp");
    let total = checkpoint::write_checkpoint(&file, &directory.join("tmp"), &small(), None, &|| false).unwrap();
    let good = fs::read(&file).unwrap();
    assert_eq!(total, good.len() as u64);
    assert!(checkpoint::read_checkpoint(&file, &|name| name == "meta").unwrap().is_some());
    for length in 0..good.len() { fs::write(&file, &good[..length]).unwrap(); assert!(matches!(checkpoint::read_checkpoint(&file, &|_| true), Err(Error::Corrupt(_))), "truncated to {length}"); }
    for position in 0..good.len() { let mut flipped = good.clone(); flipped[position] ^= 0x5a; fs::write(&file, &flipped).unwrap(); assert!(matches!(checkpoint::read_checkpoint(&file, &|_| true), Err(Error::Corrupt(_))), "flipped {position}"); }
}

#[test]
fn a_promoted_checkpoint_keeps_the_previous_good_one_and_a_corrupt_newest_is_told_by_its_checksum() {
    let directory = scratch("keep");
    let (file, previous, temporary) = (directory.join("state.ckp"), directory.join("state.ckp.prev"), directory.join("tmp"));
    checkpoint::write_checkpoint_kept(&file, &temporary, &small(), None, &|| false, Some(&previous)).unwrap();
    assert!(!previous.exists());
    let mut next = small();
    next.generation = 2;
    checkpoint::write_checkpoint_kept(&file, &temporary, &next, None, &|| false, Some(&previous)).unwrap();
    assert_eq!(checkpoint::read_checkpoint(&previous, &|_| false).unwrap().unwrap().0.generation, 1);
    assert_eq!(checkpoint::read_checkpoint(&file, &|_| false).unwrap().unwrap().0.generation, 2);
    assert!(!temporary.exists());
    let mut bytes = fs::read(&file).unwrap();
    let last = bytes.len() - 3;
    bytes[last] ^= 0xff;
    fs::write(&file, &bytes).unwrap();
    assert!(matches!(checkpoint::read_checkpoint(&file, &|_| false), Err(Error::Corrupt(_))));
    assert_eq!(checkpoint::read_checkpoint(&previous, &|_| false).unwrap().unwrap().0.generation, 1);
}

#[test]
fn a_write_killed_at_any_byte_leaves_the_old_checkpoint_intact_and_a_partial_temporary() {
    let directory = scratch("killed");
    let file = directory.join("state.ckp");
    checkpoint::write_checkpoint(&file, &directory.join("tmp"), &small(), None, &|| false).unwrap();
    let before = fs::read(&file).unwrap();
    let mut next = small();
    next.generation = 2;
    for kill in [0, 1, 50, 96, 200, 400] {
        assert!(matches!(checkpoint::write_checkpoint(&file, &directory.join("tmp"), &next, Some(kill), &|| false), Err(Error::Killed)));
        assert_eq!(fs::read(&file).unwrap(), before, "kill at {kill}");
        assert!(directory.join("tmp").exists());
    }
    assert!(matches!(checkpoint::write_checkpoint(&file, &directory.join("tmp"), &next, None, &|| true), Err(Error::Cancelled)));
    assert!(!directory.join("tmp").exists());
}

#[test]
fn a_log_appended_in_frames_round_trips_and_a_kill_inside_a_frame_is_torn_not_corrupt() {
    let directory = scratch("wal");
    let file = directory.join("state.wal");
    let sha = [7u8; 32];
    let entry = |operation: Operation| Entry { hlc: "1700000000001-000001-b2".into(), operation, mtime_ms: Some(1.25), seen_ms: None, unverified: false };
    let records = vec![
        Record::Path { family: Family::Files, path: "p/1".into(), entry: Some(entry(Operation::Put { sha256: sha, bytes: 12.0, executable: true })) },
        Record::Path { family: Family::Queue, path: "q/ü".into(), entry: Some(entry(Operation::Link { target: "t✓".into() })) },
        Record::Path { family: Family::Files, path: "p/2".into(), entry: Some(entry(Operation::Delete)) },
        Record::Path { family: Family::Files, path: "p/3".into(), entry: None },
        Record::Memo { name: "m".into(), value: Some(vec![0, 1, 255]) },
        Record::Memo { name: "m".into(), value: None },
    ];
    let appended = wal::append(&file, 4, true, &wal::payloads(&records, 1), None).unwrap();
    let (data, scanned) = wal::read(&file).unwrap().unwrap();
    assert_eq!((data.len() as u64, appended, scanned.verdict, scanned.generation, scanned.payloads.len()), (appended, appended, Verdict::Clean, Some(4), 6));
    let decoded: Vec<Record> = scanned.payloads.iter().flat_map(|payload| wal::decode(payload).unwrap()).collect();
    assert_eq!(decoded, records);
    for kill in 1..appended { let torn = directory.join("torn.wal"); let _ = fs::remove_file(&torn); let _ = wal::append(&torn, 4, true, &wal::payloads(&records, 1), Some(kill)); let verdict = wal::scan(&fs::read(&torn).unwrap()).verdict; assert!(matches!(verdict, Verdict::Clean | Verdict::Torn), "kill {kill}: {verdict:?}"); }
    assert!(matches!(wal::decode(&[9, 0, 0]), Err(Error::Corrupt(_))));
}

#[test]
fn a_log_row_of_an_older_writer_without_the_verified_bit_reads_unverified_and_the_bit_is_what_verifies_it() {
    let record = |unverified: bool| Record::Path { family: Family::Files, path: "p/old.txt".into(), entry: Some(Entry { hlc: "1700000000001-000001-b2".into(), operation: Operation::Put { sha256: [7u8; 32], bytes: 21.0, executable: false }, mtime_ms: Some(1.25), seen_ms: Some(2.5), unverified }) };
    let bytes = |unverified: bool| { let mut out = Vec::new(); wal::encode(&mut out, &record(unverified)); out };
    let flags = "p/old.txt".len() + 4;
    let (verified, unverified) = (bytes(false), bytes(true));
    assert_eq!((verified[flags] & 8, unverified[flags] & 8), (8, 0));
    let mut older = verified.clone();
    older[flags] &= !8;
    assert_eq!(older, unverified, "a row of an older writer is the row without the bit");
    for (payload, want) in [(&verified, false), (&unverified, true), (&older, true)] {
        let records = wal::decode(payload).unwrap();
        assert!(matches!(&records[..], [Record::Path { entry: Some(found), .. }] if found.unverified == want), "{records:?}");
    }
}

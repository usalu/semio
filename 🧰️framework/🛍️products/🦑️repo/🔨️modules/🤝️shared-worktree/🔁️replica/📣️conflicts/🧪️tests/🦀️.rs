//! 📣️ Tests of the Rust conflict ledger: the shared vectors and wire fixture against the independent Python oracle, the durable writer on scratch stores, the limits, crash and torn-ledger recovery.
//! @see ./🐍️.py

use super::*;
use semio_framework_hash::sha256_hex;
use std::{process::Command, time::{SystemTime, UNIX_EPOCH}};

fn scratch(label: &str) -> PathBuf {
    let path = option_env!("CARGO_TARGET_TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from).join(format!("conflicts-{label}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir_all(&path).unwrap();
    path
}

fn home(label: &str) -> Home { Home { directory: scratch(&format!("{label}-local")), store: scratch(&format!("{label}-store")), origin: "b".into(), now: Rc::new(|| 1_700_000_000_000) } }

fn clock(home: &Home, at: u64) -> Home { Home { now: Rc::new(move || at), ..home.clone() } }

fn oracle(arguments: &[&str]) -> Option<Value> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🐍️.py");
    let output = Command::new("python3").arg("-I").arg(file).args(arguments).output().ok()?;
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).ok()
}

fn fixture(name: &str) -> (PathBuf, Value) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures").join(name);
    let value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    (file, value)
}

fn input<'a>(path: &'a str, lose: &'a str, hlc: &'a str) -> Input<'a> {
    Input { path, loser_origin: "b", loser_sha256: Box::leak(sha256_hex(lose.as_bytes()).into_boxed_str()), loser_bytes: lose.len() as u64, winner_origin: "a", winner_hlc: hlc, winner_operation: WinnerOperation::Put, winner_sha256: None, base_sha256: None, reason: Reason::Clash, losing: Losing::Bytes(lose.as_bytes()) }
}

const HLC1: &str = "0000000000001-000000-a";
const HLC2: &str = "0000000000002-000000-a";

#[test]
fn the_append_vectors_match_the_fixture_and_the_independent_oracle() {
    let (file, fixture) = fixture("🔣️.json");
    let ours: Vec<Value> = fixture["vectors"].as_array().unwrap().iter().map(|vector| {
        let appends: Vec<Record> = vector["appends"].as_array().unwrap().iter().map(|value| Record::parse(value, false).expect("closed record")).collect();
        let (soft, hard, acked) = (vector["soft"].as_u64().unwrap() as usize, vector["hard"].as_u64().unwrap() as usize, vector["ackedMs"].as_i64().unwrap());
        let (mut held, mut kept, mut refused): (Vec<Record>, Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new(), Vec::new());
        for (index, record) in appends.iter().enumerate() {
            match append(&held, record.clone(), acked, soft, hard) {
                Appended::Duplicate => {}
                Appended::Full { .. } => refused.push(index),
                Appended::Added(next) => { kept.push(index); held = next; kept.retain(|at| held.iter().any(|row| row.key() == appends[*at].key())); }
            }
        }
        serde_json::json!({"kept": kept, "refused": refused})
    }).collect();
    let expected: Vec<Value> = fixture["vectors"].as_array().unwrap().iter().map(|vector| serde_json::json!({"kept": vector["kept"], "refused": vector["refused"]})).collect();
    assert_eq!(ours, expected);
    if let Some(theirs) = oracle(&["vectors", file.to_str().unwrap()]) { assert_eq!(theirs, Value::Array(ours)); }
}

#[test]
fn the_ledger_text_is_the_canonical_text_of_the_independent_oracle_and_reads_back() {
    let (file, wire) = fixture("📝️wire.json");
    let cases = wire["cases"].as_array().unwrap();
    for kind in ["public", "local"] {
        let canon = oracle(&["ledger", file.to_str().unwrap(), kind]);
        for (index, case) in cases.iter().enumerate() {
            let records: Vec<Record> = case["records"].as_array().unwrap().iter().map(|value| Record::parse(value, true).expect("closed record")).collect();
            let acked = case["ackedMs"].as_i64().unwrap_or(-1);
            let ours = ledger_json(case["originId"].as_str().unwrap(), &records, kind == "local", acked, case["pressure"]["unacknowledged"].as_u64().map(|count| count as usize));
            if let Some(canon) = &canon { assert_eq!(canon[index].as_str().unwrap(), ours, "{kind} {}", case["name"]); }
            let again: Vec<Record> = read_ledger(&ours, case["originId"].as_str().unwrap(), kind == "local").expect("the ledger reads back");
            assert_eq!(again.iter().map(|record| record.json(kind == "local")).collect::<Vec<_>>(), records.iter().map(|record| record.json(kind == "local")).collect::<Vec<_>>());
        }
    }
}

#[test]
fn the_limits_are_the_ones_of_the_schema() { assert_eq!(schema_limits(), (SOFT_LIMIT, HARD_LIMIT)); }

#[test]
fn a_lost_edit_is_stored_by_hash_recorded_locally_published_and_retrievable_and_repeating_it_changes_nothing() {
    let home = home("record");
    let first = record_conflict(&home, &input("c.txt", "A wins", HLC1)).unwrap();
    assert_eq!(first, Recorded { duplicate: false, unacknowledged: 1, over_soft_limit: false, recovered: false });
    let sha = sha256_hex("A wins".as_bytes());
    assert_eq!(fs::read_to_string(blob_path(&home.store, &sha).unwrap()).unwrap(), "A wins");
    let local = read_local(&home).unwrap();
    assert_eq!((local.len(), local[0].retrievable, local[0].reason.as_deref(), local[0].kept.clone()), (1, true, Some("clash"), None));
    assert_eq!(read_store(&home.store, "b"), local.iter().map(|record| Record { kept: None, ..record.clone() }).collect::<Vec<_>>());
    assert!(conflict_hashes(&home.store).contains(&sha));
    let before = (fs::read_to_string(local_file(&home)).unwrap(), fs::read_to_string(store_paths(&home.store).origins.join("b").join("conflicts.json")).unwrap());
    let again = record_conflict(&clock(&home, 1_800_000_000_000), &input("c.txt", "A wins", HLC1)).unwrap();
    assert!(again.duplicate);
    assert_eq!(before, (fs::read_to_string(local_file(&home)).unwrap(), fs::read_to_string(store_paths(&home.store).origins.join("b").join("conflicts.json")).unwrap()));
    let out = scratch("out").join("lost.txt");
    assert_eq!(retrieve(&home.store, &sha, &out).unwrap(), Retrieved::Ok);
    assert_eq!(fs::read_to_string(&out).unwrap(), "A wins");
    assert_eq!(retrieve(&home.store, &sha256_hex(b"nothing"), &scratch("out").join("x")).unwrap(), Retrieved::Missing);
    if let Some(theirs) = oracle(&["sha256", out.to_str().unwrap()]) { assert_eq!(theirs, Value::String(sha)); }
}

#[test]
fn bytes_that_are_not_the_named_content_record_nothing_and_store_nothing() {
    let home = home("mismatch");
    let mut wrong = input("c.txt", "A wins", HLC1);
    wrong.losing = Losing::Bytes(b"other bytes");
    assert!(matches!(record_conflict(&home, &wrong), Err(Error::Mismatch { .. })));
    assert!(!local_file(&home).exists() && !store_paths(&home.store).origins.join("b").join("conflicts.json").exists());
    assert!(!blob_path(&home.store, &sha256_hex(b"A wins")).unwrap().exists());
}

#[test]
fn a_loss_from_a_file_is_stored_and_a_file_that_hashes_differently_is_refused() {
    let home = home("file");
    let file = home.directory.join("kept.txt");
    fs::write(&file, "from a file").unwrap();
    let mut by_file = input("f.txt", "from a file", HLC1);
    by_file.losing = Losing::File(&file);
    record_conflict(&home, &by_file).unwrap();
    assert!(blob_path(&home.store, &sha256_hex(b"from a file")).unwrap().exists());
    fs::write(&file, "changed").unwrap();
    let mut wrong = input("g.txt", "from another file", HLC2);
    wrong.losing = Losing::File(&file);
    assert!(matches!(record_conflict(&home, &wrong), Err(Error::Mismatch { .. })));
    assert_eq!(read_local(&home).unwrap().len(), 1);
}

#[test]
fn a_store_that_cannot_be_written_means_an_error_and_no_record_and_the_same_call_completes_once_it_can() {
    let home = home("store-down");
    let obstacle = store_paths(&home.store).origins.join("b");
    fs::create_dir_all(obstacle.parent().unwrap()).unwrap();
    fs::write(&obstacle, "not a directory").unwrap();
    assert!(matches!(record_conflict(&home, &input("c.txt", "A wins", HLC1)), Err(Error::Store(_))));
    assert_eq!(read_local(&home).unwrap().len(), 1, "the local record is durable once the blob is stored, the retry publishes it");
    fs::remove_file(&obstacle).unwrap();
    let done = record_conflict(&home, &input("c.txt", "A wins", HLC1)).unwrap();
    assert!(done.duplicate);
    assert_eq!(read_store(&home.store, "b").len(), 1);
    assert_eq!(read_local(&home).unwrap().len(), 1);
}

#[test]
fn a_blob_stored_before_a_crash_without_a_record_is_taken_over_by_the_retry() {
    let home = home("crash");
    let sha = sha256_hex(b"A wins");
    let source = home.directory.join("pending.lost");
    fs::create_dir_all(&home.directory).unwrap();
    fs::write(&source, "A wins").unwrap();
    store_blob(&home.store, "b", &source, StoreOptions::plain(&|| false)).unwrap();
    assert!(blob_path(&home.store, &sha).unwrap().exists() && read_local(&home).unwrap().is_empty());
    let done = record_conflict(&home, &input("c.txt", "A wins", HLC1)).unwrap();
    assert!(!done.duplicate);
    assert_eq!(read_local(&home).unwrap().len(), 1);
}

#[test]
fn a_torn_local_ledger_is_moved_aside_and_rebuilt_from_the_published_copy_and_no_record_is_lost() {
    let home = home("torn");
    record_conflict(&clock(&home, 10), &input("c.txt", "one", HLC1)).unwrap();
    record_conflict(&clock(&home, 20), &input("d.txt", "two", HLC2)).unwrap();
    fs::write(local_file(&home), "{\"version\":1,\"originId\":\"b\",\"conflicts\":[{\"path\":\"c.t").unwrap();
    assert!(read_local(&home).is_err());
    let done = record_conflict(&clock(&home, 30), &input("e.txt", "three", HLC2)).unwrap();
    assert!(done.recovered && !done.duplicate);
    let kept: Vec<String> = read_local(&home).unwrap().into_iter().map(|record| record.path).collect();
    assert_eq!(kept, ["c.txt", "d.txt", "e.txt"]);
    let aside: Vec<_> = fs::read_dir(&home.directory).unwrap().filter_map(Result::ok).filter(|entry| entry.file_name().to_string_lossy().contains("torn-")).collect();
    assert_eq!(aside.len(), 1);
    assert!(fs::read_to_string(aside[0].path()).unwrap().ends_with("\"path\":\"c.t"));
    assert_eq!(read_store(&home.store, "b").len(), 3);
}

#[test]
fn a_missing_local_ledger_is_rebuilt_from_the_published_copy() {
    let home = home("lost-local");
    record_conflict(&clock(&home, 10), &input("c.txt", "one", HLC1)).unwrap();
    fs::remove_file(local_file(&home)).unwrap();
    record_conflict(&clock(&home, 20), &input("d.txt", "two", HLC2)).unwrap();
    assert_eq!(read_local(&home).unwrap().len(), 2);
}

fn preload(home: &Home, count: usize, at: impl Fn(usize) -> u64) {
    let records: Vec<Record> = (0..count).map(|index| Record { path: format!("p{index}.txt"), loser_origin: "b".into(), loser_sha256: sha256_hex(format!("old{index}").as_bytes()), loser_bytes: 4, retrievable: false, winner_origin: "a".into(), winner_hlc: format!("{:013}-000000-a", index + 1), winner_operation: "put".into(), winner_sha256: None, base_sha256: None, at_ms: at(index), reason: None, kept: None }).collect();
    fs::create_dir_all(&home.directory).unwrap();
    fs::write(local_file(home), ledger_json("b", &records, true, -1, None)).unwrap();
}

#[test]
fn unacknowledged_records_are_never_dropped_the_ledger_grows_and_says_so_and_the_hard_limit_refuses() {
    let home = home("limits");
    preload(&home, SOFT_LIMIT, |index| 1_000 + index as u64);
    let grown = record_conflict(&clock(&home, 5_000_000), &input("new.txt", "n", HLC1)).unwrap();
    assert_eq!((grown.unacknowledged, grown.over_soft_limit), (SOFT_LIMIT + 1, true));
    assert_eq!(read_local(&home).unwrap().len(), SOFT_LIMIT + 1);
    let published = fs::read_to_string(store_paths(&home.store).origins.join("b").join("conflicts.json")).unwrap();
    assert!(published.contains(&format!("\"pressure\":{{\"unacknowledged\":{},\"soft\":1000,\"hard\":5000,\"full\":false}}", SOFT_LIMIT + 1)));
    preload(&home, HARD_LIMIT, |index| 1_000 + index as u64);
    let refused = record_conflict(&clock(&home, 5_000_001), &input("late.txt", "late", HLC2));
    assert!(matches!(refused, Err(Error::Full { unacknowledged: HARD_LIMIT, limit: HARD_LIMIT, .. })));
    assert!(refused.unwrap_err().message(Language::De).contains("5000"));
    assert!(!blob_path(&home.store, &sha256_hex(b"late")).unwrap().exists(), "a refused loss stores nothing");
    assert_eq!(read_local(&home).unwrap().len(), HARD_LIMIT);
    assert!(fs::read_to_string(store_paths(&home.store).origins.join("b").join("conflicts.json")).unwrap().contains("\"full\":true"));
}

#[test]
fn an_acknowledgement_is_published_and_acknowledged_records_leave_first_past_the_soft_limit() {
    let home = home("ack");
    preload(&home, SOFT_LIMIT, |index| 1_000 + index as u64);
    assert_eq!(acknowledge(&clock(&home, 2_000_000)).unwrap(), SOFT_LIMIT);
    assert!(fs::read_to_string(store_paths(&home.store).origins.join("b").join("conflicts.json")).unwrap().contains("\"ackedMs\":2000000"));
    let done = record_conflict(&clock(&home, 3_000_000), &input("new.txt", "n", HLC1)).unwrap();
    assert_eq!((done.unacknowledged, done.over_soft_limit), (1, false));
    let paths: Vec<String> = read_local(&home).unwrap().into_iter().map(|record| record.path).collect();
    assert_eq!((paths.len(), paths.first().map(String::as_str), paths.last().map(String::as_str)), (SOFT_LIMIT, Some("p1.txt"), Some("new.txt")));
}

#[test]
fn the_reclaim_keeps_the_blob_of_a_published_record_and_a_foreign_or_damaged_ledger_keeps_nothing() {
    let home = home("keep");
    record_conflict(&home, &input("c.txt", "A wins", HLC1)).unwrap();
    let sha = sha256_hex(b"A wins");
    let ledger = store_paths(&home.store).origins.join("b").join("conflicts.json");
    if let Some(keep) = oracle(&["keep", ledger.to_str().unwrap()]) { assert_eq!(keep, serde_json::json!([sha])); }
    assert_eq!(conflict_hashes(&home.store), HashSet::from([sha.clone()]));
    let good = fs::read_to_string(&ledger).unwrap();
    fs::write(&ledger, good.replace("\"originId\":\"b\"", "\"originId\":\"a\"")).unwrap();
    assert!(conflict_hashes(&home.store).is_empty());
    fs::write(&ledger, "{not json").unwrap();
    assert!(conflict_hashes(&home.store).is_empty());
}

#[test]
fn an_acknowledgement_survives_a_restart_and_leftovers_of_a_crash_in_the_state_directory_do_not_matter() {
    let first = home("restart");
    record_conflict(&clock(&first, 10), &input("c.txt", "one", HLC1)).unwrap();
    assert_eq!(acknowledge(&clock(&first, 20)).unwrap(), 1);
    for leftover in ["conflicts.json.1.0.tmp", "conflicts-ack.json.2.0.tmp", "conflicts.9.0.lost"] { fs::write(first.directory.join(leftover), "half written").unwrap(); }
    let restarted = Home { now: Rc::new(|| 30), ..first.clone() };
    assert_eq!(read_ack(&restarted).unwrap(), 20);
    assert_eq!(read_local(&restarted).unwrap().len(), 1);
    let done = record_conflict(&restarted, &input("d.txt", "two", HLC2)).unwrap();
    assert_eq!((done.duplicate, done.unacknowledged), (false, 1));
    let published = fs::read_to_string(store_paths(&first.store).origins.join("b").join("conflicts.json")).unwrap();
    assert!(published.contains("\"ackedMs\":20"));
    assert_eq!(read_store(&first.store, "b").len(), 2);
}

#[test]
fn a_ledger_of_another_origin_or_with_a_foreign_record_is_never_overwritten_in_place() {
    let home = home("foreign");
    record_conflict(&clock(&home, 10), &input("c.txt", "one", HLC1)).unwrap();
    let mut text = fs::read_to_string(local_file(&home)).unwrap();
    text = text.replace("\"loserOrigin\":\"b\"", "\"loserOrigin\":\"B\"");
    fs::write(local_file(&home), &text).unwrap();
    let done = record_conflict(&clock(&home, 20), &input("d.txt", "two", HLC2)).unwrap();
    assert!(done.recovered);
    let aside: Vec<_> = fs::read_dir(&home.directory).unwrap().filter_map(Result::ok).filter(|entry| entry.file_name().to_string_lossy().contains("torn-")).collect();
    assert_eq!(aside.len(), 1);
    assert_eq!(fs::read_to_string(aside[0].path()).unwrap(), text, "the unreadable ledger is kept byte for byte");
    assert_eq!(read_local(&home).unwrap().len(), 2);
}

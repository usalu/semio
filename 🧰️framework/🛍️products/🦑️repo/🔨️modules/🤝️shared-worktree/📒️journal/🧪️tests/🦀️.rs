//! 🧪️ Runs the language-agnostic fixtures of the journal (`🧫️fixtures`): the pure vectors that the TypeScript tests run too, and the golden store written by the TypeScript client that this client must reproduce byte for byte.

use super::{append::{append_events, Repair}, event::{Cursor, Entry, Event, Head}, fold::fold_events, hlc::{self, Clock}, read, store};
use serde_json::Value;
use std::{collections::HashMap, fs, path::{Path, PathBuf}};

fn vectors() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-journal-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn clock(value: &Value) -> Clock { Clock { ms: value["ms"].as_u64().unwrap(), counter: value["counter"].as_u64().unwrap() } }

fn clock_json(clock: Clock) -> Value { serde_json::json!({"ms": clock.ms, "counter": clock.counter}) }

fn never() -> bool { false }

#[test]
fn the_clock_vectors_hold() {
    let vectors = vectors();
    for row in vectors["tick"].as_array().unwrap() { assert_eq!(hlc::tick(clock(&row["last"]), row["wallMs"].as_u64().unwrap()).ok().map(clock_json).unwrap_or(Value::Null), row["expect"], "tick {}", row["id"]); }
    for row in vectors["merge"].as_array().unwrap() { assert_eq!(hlc::merge(clock(&row["last"]), row["received"].as_str().unwrap(), row["wallMs"].as_u64().unwrap()).ok().map(clock_json).unwrap_or(Value::Null), row["expect"], "merge {}", row["id"]); }
    for row in vectors["format"].as_array().unwrap() {
        assert_eq!(hlc::format_hlc(clock(&row["clock"]), row["originId"].as_str().unwrap()).unwrap(), row["hlc"].as_str().unwrap());
        assert_eq!(hlc::parse_hlc(row["hlc"].as_str().unwrap()).unwrap(), hlc::Hlc { ms: row["clock"]["ms"].as_u64().unwrap(), counter: row["clock"]["counter"].as_u64().unwrap(), origin: row["originId"].as_str().unwrap().to_owned() });
    }
    for row in vectors["parse"].as_array().unwrap() { assert_eq!(hlc::parse_hlc(row["hlc"].as_str().unwrap()).ok().map(|parsed| serde_json::json!({"ms": parsed.ms, "counter": parsed.counter, "originId": parsed.origin})).unwrap_or(Value::Null), row["expect"], "parse {}", row["id"]); }
    for row in vectors["wins"].as_array().unwrap() { assert_eq!(hlc::wins(row["candidate"].as_str().unwrap(), row["current"].as_str()), row["expect"].as_bool().unwrap(), "wins {}", row["id"]); }
    for origin in vectors["origins"]["valid"].as_array().unwrap() { assert!(hlc::is_origin(origin.as_str().unwrap())); }
    for origin in vectors["origins"]["invalid"].as_array().unwrap() { assert!(!hlc::is_origin(origin.as_str().unwrap()), "{origin}"); }
}

#[test]
fn the_event_vectors_hold_and_a_valid_event_round_trips_through_its_line() {
    let vectors = vectors();
    for row in vectors["valid"].as_array().unwrap() {
        let event = Event::from_value(&row["value"]).unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
        assert_eq!(serde_json::from_str::<Value>(&event.to_line()).unwrap(), row["value"], "{}", row["id"]);
    }
    for row in vectors["invalid"].as_array().unwrap() { assert!(Event::from_value(&row["value"]).is_err(), "event {} must be refused", row["id"]); }
}

#[test]
fn the_fold_vectors_hold_in_any_arrival_order() {
    for row in vectors()["fold"].as_array().unwrap() {
        let events: Vec<Event> = row["events"].as_array().unwrap().iter().map(|value| Event::from_value(value).unwrap()).collect();
        let initial: HashMap<String, Entry> = row["initial"].as_object().unwrap().iter().map(|(path, value)| (path.clone(), Entry::from_value(value).unwrap())).collect();
        let (mut forward, mut backward) = (initial.clone(), initial);
        let won = fold_events(&mut forward, &events);
        let reversed: Vec<Event> = events.iter().rev().cloned().collect();
        fold_events(&mut backward, &reversed);
        let manifest: HashMap<String, Entry> = row["manifest"].as_object().unwrap().iter().map(|(path, value)| (path.clone(), Entry::from_value(value).unwrap())).collect();
        assert_eq!(forward, manifest, "fold {}", row["id"]);
        assert_eq!(backward, manifest, "reverse fold {}", row["id"]);
        assert_eq!(won, row["winners"].as_array().unwrap().iter().map(|index| index.as_u64().unwrap() as usize).collect::<Vec<_>>(), "winners {}", row["id"]);
    }
}

fn tree(root: &Path, directory: &Path, into: &mut std::collections::BTreeMap<String, String>) {
    for entry in fs::read_dir(directory).unwrap().filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() { tree(root, &path, into); } else { into.insert(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), fs::read_to_string(&path).unwrap()); }
    }
}

#[test]
fn the_golden_store_of_the_typescript_client_is_reproduced_byte_for_byte() {
    let golden: Value = serde_json::from_str(include_str!("🧫️fixtures/golden-store.json")).unwrap();
    let root = scratch("golden");
    let origin = golden["origin"].as_str().unwrap();
    for batch in golden["batches"].as_array().unwrap() {
        let events: Vec<Event> = batch.as_array().unwrap().iter().map(|value| Event::from_value(value).unwrap()).collect();
        append_events(&root, origin, &events, &mut |_| {}, &never).unwrap();
    }
    let mut files = std::collections::BTreeMap::new();
    tree(&root, &root, &mut files);
    let expected: std::collections::BTreeMap<String, String> = golden["files"].as_object().unwrap().iter().map(|(path, text)| (path.clone(), text.as_str().unwrap().to_owned())).collect();
    assert_eq!(files, expected);
    let flat = read::read_flat_heads(&root).unwrap();
    assert_eq!(flat[origin], read::read_head(&root, origin).unwrap().unwrap());
    let all = read::read_event_spans(&root, origin, None, None, None, None, &never).unwrap();
    assert_eq!(all.events.len(), 4);
    assert_eq!(all.cursor, Cursor { segment: 0, bytes: read::read_head(&root, origin).unwrap().unwrap().bytes });
}

fn put(origin: &str, ms: u64, counter: u64, path: &str) -> Event { Event { hlc: hlc::format_hlc(Clock { ms, counter }, origin).unwrap(), path: path.into(), operation: super::event::Operation::Put { sha256: "a".repeat(64), bytes: 1, executable: false }, base: None, kind: None } }

#[test]
fn a_torn_tail_beyond_the_head_is_never_read_and_a_segment_shorter_than_its_head_is_sealed() {
    let root = scratch("torn");
    let first = append_events(&root, "alpha", &[put("alpha", 1_788_000_000_000, 0, "a"), put("alpha", 1_788_000_000_000, 1, "b")], &mut |_| {}, &never).unwrap();
    let segment = store::store_paths(&root).origins.join("alpha").join("segments").join(store::segment_name(0));
    let mut data = fs::read(&segment).unwrap();
    data.extend_from_slice(b"{\"version\":1,\"hl");
    fs::write(&segment, &data).unwrap();
    let seen = read::read_event_spans(&root, "alpha", None, None, None, None, &never).unwrap();
    assert_eq!((seen.events.len(), seen.cursor.bytes), (2, first.bytes));
    let second = append_events(&root, "alpha", &[put("alpha", 1_788_000_000_000, 2, "c")], &mut |_| {}, &never).unwrap();
    assert_eq!((second.segment, second.events), (0, 3));
    assert_eq!(read::read_event_spans(&root, "alpha", None, None, None, None, &never).unwrap().events.len(), 3);
    fs::write(&segment, &data[..40]).unwrap();
    let mut repairs: Vec<Repair> = Vec::new();
    let third = append_events(&root, "alpha", &[put("alpha", 1_788_000_000_000, 3, "d")], &mut |repair| repairs.push(repair), &never).unwrap();
    assert_eq!(repairs, vec![Repair { segment: 0, bytes: 0, found: 0 }]);
    assert_eq!((third.segment, third.events), (1, 1));
}

#[test]
fn a_full_segment_rotates_and_a_bounded_read_resumes_from_its_cursor() {
    let root = scratch("rotate");
    let limit = super::segment_events();
    let events: Vec<Event> = (0..limit + 5).map(|index| put("alpha", 1_788_000_000_000, index, &format!("f{index}"))).collect();
    let head = append_events(&root, "alpha", &events, &mut |_| {}, &never).unwrap();
    assert_eq!((head.segment, head.events), (1, 5));
    let (mut cursor, mut total, mut turns) = (None, 0, 0);
    loop {
        let read = read::read_event_spans(&root, "alpha", cursor, None, Some(head.clone()), Some(1000), &never).unwrap();
        if read.events.is_empty() { break; }
        total += read.events.len();
        cursor = Some(read.cursor);
        turns += 1;
    }
    assert_eq!((total as u64, turns), (limit + 5, 5));
    assert_eq!(cursor, Some(Cursor { segment: 1, bytes: head.bytes }));
}

#[test]
fn an_event_of_another_origin_a_corrupt_line_and_a_cancelled_read_are_refused() {
    let root = scratch("refuse");
    assert!(append_events(&root, "alpha", &[put("beta", 1_788_000_000_000, 0, "a")], &mut |_| {}, &never).is_err());
    append_events(&root, "alpha", &[put("alpha", 1_788_000_000_000, 0, "a")], &mut |_| {}, &never).unwrap();
    let head = read::read_head(&root, "alpha").unwrap().unwrap();
    assert!(matches!(read::read_event_spans(&root, "alpha", None, None, None, None, &|| true), Err(super::Error::Cancelled)));
    let segment = store::store_paths(&root).origins.join("alpha").join("segments").join(store::segment_name(0));
    fs::write(&segment, "{\"version\":2,\"x\":1}\n").unwrap();
    let error = read::read_event_spans(&root, "alpha", None, None, Some(Head { bytes: 20, ..head }), None, &never).unwrap_err();
    assert!(matches!(error, super::Error::Corrupt { newer: true, .. }));
    assert!(error.message(super::Language::De).contains("Ereignisversion"));
}

#[test]
fn a_head_that_points_into_the_middle_of_a_line_seals_the_segment_at_its_last_newline() {
    let root = scratch("mid-line");
    let first = append_events(&root, "alpha", &[put("alpha", 1_788_000_000_000, 0, "a")], &mut |_| {}, &never).unwrap();
    let segment = store::store_paths(&root).origins.join("alpha").join("segments").join(store::segment_name(first.segment));
    let mut data = fs::read(&segment).unwrap();
    let complete = data.len() as u64;
    data.extend_from_slice(b"{\"ve");
    fs::write(&segment, &data).unwrap();
    let head = store::store_paths(&root).origins.join("alpha").join("head.json");
    fs::write(&head, Head { segment: first.segment, bytes: data.len() as u64, events: 1, hlc: first.hlc.clone() }.to_json()).unwrap();
    let mut repairs = Vec::new();
    let next = append_events(&root, "alpha", &[put("alpha", 1_788_000_000_001, 0, "b")], &mut |repair| repairs.push(repair), &never).unwrap();
    assert_eq!(repairs, vec![Repair { segment: first.segment, bytes: complete, found: 1 }]);
    assert_eq!(next.segment, first.segment + 1);
    assert_eq!(fs::read(&segment).unwrap().len() as u64, complete);
}

#[test]
fn a_kept_corrupt_line_is_skipped_and_the_event_glued_behind_its_torn_head_is_still_read() {
    let root = scratch("kept");
    let first = append_events(&root, "alpha", &[put("alpha", 1_788_000_000_000, 0, "a")], &mut |_| {}, &never).unwrap();
    let segment = store::store_paths(&root).origins.join("alpha").join("segments").join(store::segment_name(first.segment));
    let mut data = fs::read(&segment).unwrap();
    let glued = String::from_utf8(data.clone()).unwrap().lines().next().unwrap().replace("\"path\":\"a\"", "\"path\":\"b\"");
    let bad = format!("{{\"ve{glued}\n");
    let start = data.len() as u64;
    data.extend_from_slice(bad.as_bytes());
    fs::write(&segment, &data).unwrap();
    let head = Head { segment: first.segment, bytes: data.len() as u64, events: 3, hlc: first.hlc.clone() };
    assert!(matches!(read::read_event_spans(&root, "alpha", None, None, Some(head.clone()), None, &never), Err(super::Error::Corrupt { .. })));
    assert_eq!(read::salvage_corrupt_line(bad.trim_end()).len(), 1);
    read::keep_corrupt_line(bad.trim_end().as_bytes());
    let all = read::read_event_spans(&root, "alpha", None, None, Some(head.clone()), None, &never).unwrap();
    assert_eq!(all.events.len(), 2);
    assert_eq!(all.ends.last().unwrap().bytes, data.len() as u64);
    let limited = read::read_event_spans(&root, "alpha", None, None, Some(head), Some(2), &never).unwrap();
    assert_eq!((limited.events.len(), limited.cursor.bytes), (2, data.len() as u64));
    assert_eq!(all.ends[0].bytes, start);
}

#[test]
fn a_put_with_a_valid_change_set_mark_is_read_as_the_same_event_and_a_malformed_mark_is_refused() {
    let plain = serde_json::json!({"version": 1, "hlc": hlc::format_hlc(Clock { ms: 1_700_000_000_000, counter: 0 }, "a").unwrap(), "path": "src/a.ts", "operation": "put", "sha256": "a".repeat(64), "bytes": 3, "executable": false, "base": null});
    let id = plain["hlc"].clone();
    let mut marked = plain.clone();
    marked["set"] = serde_json::json!({"id": id, "size": 2});
    assert_eq!(Event::from_value(&marked).unwrap(), Event::from_value(&plain).unwrap());
    for bad in [serde_json::json!({"id": id, "size": 1}), serde_json::json!({"id": id, "size": 257}), serde_json::json!({"id": "x", "size": 2}), serde_json::json!({"id": id, "size": 2, "extra": 1}), serde_json::json!(7)] {
        let mut broken = plain.clone();
        broken["set"] = bad;
        assert!(Event::from_value(&broken).is_err());
    }
}

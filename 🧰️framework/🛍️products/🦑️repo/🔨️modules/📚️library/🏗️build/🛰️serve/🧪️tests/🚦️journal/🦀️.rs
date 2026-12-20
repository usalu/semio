//! ⚖️ The native serve journal reducer over the language-neutral supervisor scenarios.

use super::{fold, read_journal, scan, Event, Facts, POLICY};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    id: String,
    now: u64,
    heartbeat_at_ms: Option<u64>,
    supervisor_alive: bool,
    events: Vec<Event>,
    expect: Value,
}

#[test]
fn journal_projection_matches_the_existing_supervisor_scenarios() {
    let document: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let cases: Vec<Scenario> = serde_json::from_value(document["scenarios"].clone()).unwrap();
    for case in cases {
        let facts = Facts {
            now_ms: case.now,
            heartbeat_at_ms: case.heartbeat_at_ms,
            supervisor_alive: case.supervisor_alive,
        };
        let record = fold(&case.events, facts, POLICY["staleHeartbeatMilliseconds"].as_u64().unwrap()).expect("fixture starts a serve");
        let observed = json!(&record);
        let accessors = json!({
            "name": record.name(), "phase": record.phase(), "url": record.url(),
            "firstFailure": record.first_failure(), "failure": record.failure(),
            "exitCode": record.exit_code(), "logFile": record.log_file(), "logBytes": record.log_bytes(),
        });
        for (field, value) in accessors.as_object().unwrap() {
            assert_eq!(observed[field], *value, "{} / accessor {field}", case.id);
        }
        for (field, expected) in case.expect.as_object().unwrap() {
            assert_eq!(observed[field], *expected, "{} / {field}", case.id);
        }
    }
}

#[test]
fn a_journal_without_a_start_has_no_record() {
    let event: Event = serde_json::from_str(r#"{"kind":"output","atMs":10}"#).unwrap();
    let facts = Facts { now_ms: 20, heartbeat_at_ms: None, supervisor_alive: true };
    assert!(fold(&[event], facts, 8_000).is_none());
}

#[test]
fn bounded_reader_replays_the_physical_journal_without_discarding_its_prelude() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/journal-read.json")).unwrap();
    let wire = fixture["journal"].as_array().unwrap().iter().map(|event| {
        event.as_str().map_or_else(|| event.to_string(), str::to_owned)
    }).collect::<Vec<_>>().join("\n");
    let record = read_journal(wire.as_bytes()).unwrap().observe(
        fixture["nowMs"].as_u64().unwrap(),
        || fixture["heartbeatAtMs"].as_u64(),
        |pid| Some(pid) == fixture["supervisorPid"].as_u64(),
    ).unwrap();
    let actual = json!(record);
    for (field, expected) in fixture["expect"].as_object().unwrap() {
        if field != "logBytes" { assert_eq!(actual[field], *expected, "{field}"); }
    }
    assert!(scan(wire.as_bytes(), wire.len() as u64).is_ok());
    assert!(matches!(scan(wire.as_bytes(), wire.len() as u64 - 1), Err(error) if error.kind() == std::io::ErrorKind::InvalidData));
    let failure = format!("{wire}\n{}", fixture["terminalProof"]["failed"]);
    let failed = read_journal(failure.as_bytes()).unwrap();
    assert!(matches!(failed.phase(), super::Phase::Failed));
    assert!(!failed.exited());
    let settlement = format!("{failure}\n{}", fixture["terminalProof"]["reaped"]);
    let settled = read_journal(settlement.as_bytes()).unwrap();
    assert!(matches!(settled.phase(), super::Phase::Failed));
    assert!(settled.exited());
}

#[test]
fn held_serve_reads_stay_with_the_original_generation() {
    use semio_framework_filesystem_workspace::ObservedDirectory;
    use std::{fs, io::Read, path::PathBuf};
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/logs.json")).unwrap();
    let fixture = &fixture["authority"];
    let name = fixture["name"].as_str().unwrap();
    let root = Scratch(std::env::temp_dir().canonicalize().unwrap().join(format!(
        "serve-log-authority-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    )));
    let generation = root.0.join(name);
    let hint = root.0.join("other.log");
    let file_name = POLICY["logFile"].as_str().unwrap();
    let journal_name = POLICY["journalFile"].as_str().unwrap();
    fs::create_dir_all(&generation).unwrap();
    fs::write(&hint, fixture["hint"].as_str().unwrap()).unwrap();
    let started = json!({"kind":"started","atMs":1000,"supervisorPid":42,"name":name,"logFile":hint});
    fs::write(generation.join(journal_name), started.to_string()).unwrap();
    fs::write(generation.join(file_name), fixture["original"].as_str().unwrap()).unwrap();
    let record = super::read(&generation, 1000, |_| true).unwrap();
    assert_eq!(record.log_bytes(), Some(fixture["original"].as_str().unwrap().len() as u64));
    assert_eq!(record.log_file(), generation.join(file_name).to_str());

    let held = ObservedDirectory::open(&generation).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&hint, generation.join("separate-link")).unwrap();
        assert!(held.open_file("separate-link").is_err());
    }
    let mut log = held.open_file(file_name).unwrap().unwrap();
    fs::rename(&generation, root.0.join("retained")).unwrap();
    fs::create_dir(&generation).unwrap();
    fs::write(generation.join(file_name), fixture["replacement"].as_str().unwrap()).unwrap();
    let mut first = String::new();
    log.read_to_string(&mut first).unwrap();
    assert_eq!(first, fixture["original"].as_str().unwrap());
    let original = super::read_held(&held, &generation, 1000, |_| true).unwrap();
    assert_eq!(original.name(), name);
    assert_eq!(original.log_bytes(), Some(fixture["original"].as_str().unwrap().len() as u64));
    assert!(original.log_file().is_none());
    fs::create_dir(generation.join(journal_name)).unwrap();
    assert!(super::read(&generation, 1000, |_| true).is_none());
}

#[test]
fn live_watch_consumes_each_finished_row_once() {
    use semio_framework_filesystem_workspace::ObservedDirectory;
    use std::{fs, io::{self, Write}, path::PathBuf};
    use super::{EventReader, Watch};

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/journal-watch.json")).unwrap();
    let scratch = Scratch(std::env::temp_dir().canonicalize().unwrap().join(format!(
        "serve-watch-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    )));
    fs::create_dir(&scratch.0).unwrap();
    let path = scratch.0.join(POLICY["journalFile"].as_str().unwrap());
    let mut watch = Watch::new(ObservedDirectory::open(&scratch.0).unwrap());
    assert!(watch.observe(24, |_| true, &|| false).unwrap().is_none());
    let mut bytes = fs::OpenOptions::new().create_new(true).append(true).open(&path).unwrap();
    let mut counter = EventReader::default();
    let mut seen = 0;
    for step in fixture.as_array().unwrap() {
        let added = step["append"].as_str().unwrap();
        bytes.write_all(added.as_bytes()).unwrap();
        let mut events = Vec::new();
        counter.consume(added.as_bytes(), 4096, true, &|| false, |wire| {
            if let Ok(value) = serde_json::from_slice::<Value>(wire) { events.push(value["kind"].clone()); }
        }).unwrap();
        seen += added.len() as u64;
        assert_eq!(counter.bytes, seen);
        assert_eq!(json!(events), step["newEvents"]);
        let phase = watch.observe(24, |_| true, &|| false).unwrap().map(|record| record.phase());
        assert_eq!(json!(phase), step["phase"]);
    }
    drop(bytes);
    fs::OpenOptions::new().write(true).truncate(true).open(path).unwrap();
    assert!(matches!(watch.observe(24, |_| true, &|| false), Err(error) if error.kind() == io::ErrorKind::InvalidData));
}

#[test]
fn journal_cancellation_keeps_unfinished_input_for_the_next_read() {
    use std::{cell::Cell, io::{BufReader, ErrorKind}};
    use super::EventReader;

    let mut source = BufReader::with_capacity(2, &b"first row\nsecond row\n"[..]);
    let mut reader = EventReader::default();
    let polls = Cell::new(0);
    let cancel = || { polls.set(polls.get() + 1); polls.get() > 3 };
    let stopped = reader.consume(&mut source, 128, true, &cancel, |_| panic!("incomplete row delivered"));
    assert!(matches!(stopped, Err(error) if error.kind() == ErrorKind::Interrupted));
    assert_eq!(reader.bytes, 6);
    let mut rows = Vec::new();
    reader.consume(source, 128, true, &|| false, |row| rows.push(row.to_vec())).unwrap();
    assert_eq!(rows, [b"first row\n".to_vec(), b"second row\n".to_vec()]);
}

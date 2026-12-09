use super::*;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};

static VECTORS: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("🔣️vectors.json")).expect("vectors"));

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn event(row: &Value) -> Event {
    let table = row["table"].as_u64().unwrap_or(0) as u8;
    let key = unhex(row["keyHex"].as_str().unwrap_or(""));
    let value = unhex(row["valueHex"].as_str().unwrap_or(""));
    let flags = row["flags"].as_u64().unwrap_or(0) as u8;
    let aux = row["aux"].as_u64().unwrap_or(0);
    match row["op"].as_str().unwrap() {
        "set" => Event::set(table, &key, &value).with(flags, aux),
        "add" => Event::add(table, &key, &value).with(flags, aux),
        "cut" => Event::cut(table, &key, aux),
        "mark" => Event::mark(table, &key, flags, aux),
        "remove" => Event::remove(table, &key),
        other => panic!("{other}"),
    }
}

fn scratch(name: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let directory = base.join(format!("event-log-{}-{}-{name}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

fn ask_store(store: &LogStore, query: &Value) -> Value {
    let table = query["table"].as_u64().unwrap() as u8;
    let key = unhex(query["keyHex"].as_str().unwrap_or(""));
    let prefix = unhex(query["prefixHex"].as_str().unwrap_or(""));
    store
        .view(&Control::NONE, |view| {
            Ok(match query["kind"].as_str().unwrap() {
                "entry" => view.entry(table, &key).map_or(Value::Null, |entry| json!({"flags": entry.flags, "aux": entry.aux, "len": entry.len})),
                kind @ ("read" | "readHex") => {
                    let bytes = view.read(table, &key, query["offset"].as_u64().unwrap(), query["length"].as_u64().unwrap())?;
                    if kind == "read" { json!(String::from_utf8(bytes).unwrap()) } else { json!(hex(&bytes)) }
                }
                "scan" => Value::Array(view.scan(table, &prefix).map(|(key, entry)| json!({"keyHex": hex(key), "len": entry.len})).collect()),
                "latest" => view.latest(table, &prefix).map_or(Value::Null, |(key, _)| json!({"keyHex": hex(&key)})),
                other => panic!("{other}"),
            })
        })
        .unwrap()
}

fn oracle() -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch("CREATE TABLE r (t INTEGER NOT NULL, k BLOB NOT NULL, flags INTEGER NOT NULL, aux INTEGER NOT NULL, v BLOB NOT NULL, PRIMARY KEY (t, k))").unwrap();
    connection
}

fn commit_oracle(connection: &Connection, rows: &[Value]) {
    for row in rows {
        let event = event(row);
        let (t, k) = (i64::from(event.table), event.key.clone());
        match event.op {
            Op::Set => drop(connection.execute("INSERT OR REPLACE INTO r VALUES (?1, ?2, ?3, ?4, ?5)", params![t, k, event.flags, event.aux as i64, event.value]).unwrap()),
            Op::Add => drop(connection
                .execute("INSERT INTO r VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT (t, k) DO UPDATE SET v = CAST(r.v || excluded.v AS BLOB)", params![t, k, event.flags, event.aux as i64, event.value])
                .unwrap()),
            Op::Cut => drop(connection.execute("UPDATE r SET v = CAST(substr(v, 1, ?3) AS BLOB) WHERE t = ?1 AND k = ?2", params![t, k, event.aux as i64]).unwrap()),
            Op::Mark => drop(connection.execute("UPDATE r SET flags = ?3, aux = ?4 WHERE t = ?1 AND k = ?2", params![t, k, event.flags, event.aux as i64]).unwrap()),
            Op::Remove => drop(connection.execute("DELETE FROM r WHERE t = ?1 AND k = ?2", params![t, k]).unwrap()),
            Op::Seal => unreachable!(),
        }
    }
}

fn ask_oracle(connection: &Connection, query: &Value) -> Value {
    let table = query["table"].as_i64().unwrap();
    let key = unhex(query["keyHex"].as_str().unwrap_or(""));
    let prefix = unhex(query["prefixHex"].as_str().unwrap_or(""));
    match query["kind"].as_str().unwrap() {
        "entry" => connection
            .query_row("SELECT flags, aux, length(v) FROM r WHERE t = ?1 AND k = ?2", params![table, key], |row| Ok(json!({"flags": row.get::<_, i64>(0)?, "aux": row.get::<_, i64>(1)?, "len": row.get::<_, i64>(2)?})))
            .map_or(Value::Null, |value| value),
        kind @ ("read" | "readHex") => {
            let bytes: Vec<u8> = connection
                .query_row("SELECT CAST(substr(v, ?3 + 1, ?4) AS BLOB) FROM r WHERE t = ?1 AND k = ?2", params![table, key, query["offset"].as_i64().unwrap(), query["length"].as_i64().unwrap()], |row| row.get(0))
                .unwrap();
            if kind == "read" { json!(String::from_utf8(bytes).unwrap()) } else { json!(hex(&bytes)) }
        }
        kind @ ("scan" | "latest") => {
            let order = if kind == "scan" { "ASC" } else { "DESC LIMIT 1" };
            let mut statement = connection.prepare(&format!("SELECT k, length(v) FROM r WHERE t = ?1 AND substr(k, 1, length(?2)) = ?2 ORDER BY k {order}")).unwrap();
            let rows: Vec<(Vec<u8>, i64)> = statement.query_map(params![table, prefix], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
            if kind == "scan" { Value::Array(rows.iter().map(|(key, len)| json!({"keyHex": hex(key), "len": len})).collect()) } else { rows.first().map_or(Value::Null, |(key, _)| json!({"keyHex": hex(key)})) }
        }
        other => panic!("{other}"),
    }
}

#[test]
fn checksum_and_frames_follow_the_language_agnostic_vectors() {
    let layout = serde_json::from_str::<Value>(include_str!("../🧬️schema/🔣️.json")).unwrap();
    let check = &layout["definitions"]["Layout"]["const"]["checksum"]["check"];
    assert_eq!(u64::from(crc32(check["input"].as_str().unwrap().as_bytes())), check["value"].as_u64().unwrap());
    for row in VECTORS["crc"].as_array().unwrap() {
        assert_eq!(u64::from(crc32(row["input"].as_str().unwrap().as_bytes())), row["crc32"].as_u64().unwrap());
    }
    for row in VECTORS["frames"].as_array().unwrap() {
        let events: Vec<Event> = row["events"].as_array().unwrap().iter().map(event).collect();
        assert_eq!(hex(&encode(&events).unwrap().0), row["frameHex"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in VECTORS["headers"].as_array().unwrap() {
        let bytes = header(row["generation"].as_u64().unwrap());
        assert_eq!(hex(&bytes), row["headerHex"].as_str().unwrap());
        assert_eq!(parse_header(&bytes).unwrap(), row["generation"].as_u64().unwrap());
    }
}

#[test]
fn every_scenario_gives_the_vector_and_the_sqlite_oracle_answer_on_file_and_memory_stores() {
    for scenario in VECTORS["scenarios"].as_array().unwrap() {
        let directory = scratch("scenario");
        let stores = [LogStore::open(&directory.join("a.log"), Options::default(), &Control::NONE).unwrap(), LogStore::open_memory()];
        let connection = oracle();
        for step in scenario["steps"].as_array().unwrap() {
            if let Some(rows) = step["commit"].as_array() {
                for store in &stores {
                    store.commit::<(), LogError>(&Control::NONE, |_| Ok((rows.iter().map(event).collect(), ()))).unwrap();
                }
                commit_oracle(&connection, rows);
            } else {
                let expected = &step["expect"];
                assert_eq!(&ask_oracle(&connection, &step["query"]), expected, "oracle {} {}", scenario["name"], step["query"]);
                for store in &stores {
                    assert_eq!(&ask_store(store, &step["query"]), expected, "store {} {}", scenario["name"], step["query"]);
                }
            }
        }
        let reopened = LogStore::open(&directory.join("a.log"), Options::default(), &Control::NONE).unwrap();
        for step in scenario["steps"].as_array().unwrap().iter().filter(|step| step["query"].is_object()) {
            let state_at_end = scenario["steps"].as_array().unwrap().last().unwrap() == step;
            if state_at_end {
                assert_eq!(&ask_store(&reopened, &step["query"]), &step["expect"], "reopened {}", scenario["name"]);
            }
        }
        std::fs::remove_dir_all(directory).unwrap();
    }
}

fn put(store: &LogStore, key: &str, value: &str) {
    store.commit::<(), LogError>(&Control::NONE, |_| Ok((vec![Event::set(1, key.as_bytes(), value.as_bytes())], ()))).unwrap();
}

fn get(store: &LogStore, key: &str) -> Option<String> {
    store.view(&Control::NONE, |view| Ok(view.read_all(1, key.as_bytes())?.map(|bytes| String::from_utf8(bytes).unwrap()))).unwrap()
}

#[test]
fn a_torn_tail_at_every_byte_recovers_the_committed_prefix() {
    let directory = scratch("torn");
    let path = directory.join("t.log");
    let store = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
    put(&store, "a", "one");
    let committed = std::fs::metadata(&path).unwrap().len();
    put(&store, "b", "two");
    let full = std::fs::read(&path).unwrap();
    drop(store);
    for cut in committed..full.len() as u64 {
        std::fs::write(&path, &full[..cut as usize]).unwrap();
        let store = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
        assert_eq!((get(&store, "a").as_deref(), get(&store, "b")), (Some("one"), None), "cut at {cut}");
        put(&store, "c", "three");
        assert_eq!(get(&store, "c").as_deref(), Some("three"));
        drop(store);
        let store = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
        assert_eq!(get(&store, "c").as_deref(), Some("three"), "cut at {cut}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn damage_inside_the_log_and_foreign_files_are_refused() {
    let directory = scratch("damage");
    let path = directory.join("d.log");
    let store = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
    put(&store, "a", "one");
    put(&store, "b", "two");
    drop(store);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[LAYOUT.header_bytes + 12] ^= 0xff;
    std::fs::write(&path, &bytes).unwrap();
    assert!(matches!(LogStore::open(&path, Options::default(), &Control::NONE), Err(LogError::Corrupt(_))));
    let foreign = directory.join("sqlite.db");
    Connection::open(&foreign).unwrap().execute_batch("CREATE TABLE t (x)").unwrap();
    assert!(matches!(LogStore::open(&foreign, Options::default(), &Control::NONE), Err(LogError::Foreign)));
    assert!(LogError::Foreign.message(Language::De).contains("Ereignisprotokoll"));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn processes_sharing_one_log_see_each_others_commits_and_compaction() {
    let directory = scratch("shared");
    let path = directory.join("s.log");
    let first = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
    let second = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
    put(&first, "a", "1");
    assert_eq!(get(&second, "a").as_deref(), Some("1"));
    put(&second, "b", "2");
    put(&second, "a", "3");
    assert_eq!(get(&first, "b").as_deref(), Some("2"));
    for round in 0..300 {
        put(&first, "churn", &format!("{round:0>2000}"));
    }
    let before = std::fs::metadata(&path).unwrap().len();
    let reported = std::cell::Cell::new(0_u32);
    first.compact(&Control { cancelled: &|| false, progress: &|progress| if progress.phase == Phase::Compact { reported.set(reported.get() + 1) } }).unwrap();
    assert!(std::fs::metadata(&path).unwrap().len() < before / 10);
    assert_eq!(get(&second, "a").as_deref(), Some("3"));
    put(&second, "after", "x");
    assert_eq!(get(&first, "after").as_deref(), Some("x"));
    assert_eq!(get(&second, "churn").unwrap().len(), 2000);
    drop((first, second));
    let third = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
    assert_eq!((get(&third, "b").as_deref(), get(&third, "after").as_deref()), (Some("2"), Some("x")));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn an_abandoned_compaction_is_repaired_by_the_next_writer() {
    let directory = scratch("abandoned");
    let path = directory.join("x.log");
    let store = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
    put(&store, "a", "1");
    let (frame, _) = encode(&[Event::seal(2)]).unwrap();
    let end = std::fs::metadata(&path).unwrap().len();
    let mut file = OpenOptions::new().write(true).open(&path).unwrap();
    std::io::Write::write_all(&mut std::io::Seek::seek(&mut file, std::io::SeekFrom::Start(end)).map(|_| &mut file).unwrap(), &frame).unwrap();
    drop(file);
    assert_eq!(get(&store, "a").as_deref(), Some("1"));
    put(&store, "b", "2");
    drop(store);
    let store = LogStore::open(&path, Options::default(), &Control::NONE).unwrap();
    assert_eq!((get(&store, "a").as_deref(), get(&store, "b").as_deref()), (Some("1"), Some("2")));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn concurrent_writers_keep_every_decision_serial_and_cancellation_stops_long_operations() {
    let directory = scratch("threads");
    let path = directory.join("c.log");
    let stores: Vec<LogStore> = (0..4).map(|_| LogStore::open(&path, Options { sync: false }, &Control::NONE).unwrap()).collect();
    std::thread::scope(|scope| {
        for store in &stores {
            scope.spawn(move || {
                for _ in 0..50 {
                    store
                        .commit::<(), LogError>(&Control::NONE, |view| {
                            let next = view.entry(9, b"n").map_or(0, |entry| entry.aux) + 1;
                            Ok((vec![Event::set(9, b"n", &[]).with(0, next), Event::set(8, &next.to_be_bytes(), &[])], ()))
                        })
                        .unwrap();
                }
            });
        }
    });
    let total = stores[0].view(&Control::NONE, |view| Ok((view.entry(9, b"n").unwrap().aux, view.scan(8, &[]).count()))).unwrap();
    assert_eq!(total, (200, 200));
    let cancelled = Control { cancelled: &|| true, progress: &|_| {} };
    assert_eq!(stores[0].compact(&cancelled), Err(LogError::Cancelled));
    assert!(matches!(LogStore::open(&directory.join("never.log"), Options::default(), &cancelled), Err(LogError::Cancelled)));
    std::fs::remove_dir_all(directory).unwrap();
}

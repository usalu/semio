use super::{database_path, Peer};
use crate::lease_file::{self, Value};
use crate::{LeaseTransactionError, LeaseWriteTransaction, RangeLock, POLICY, SCHEMA};
use rusqlite::Connection;
use std::{fs, path::PathBuf};

fn home(name: &str) -> PathBuf {
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = fs::canonicalize(scratch).unwrap().join(format!("{name}-{}", std::process::id()));
    fs::create_dir_all(&home).unwrap();
    home
}

fn table_sql() -> &'static str {
    SCHEMA["definitions"]["RetirementPolicy"]["properties"]["tableSql"]["const"].as_str().unwrap()
}

fn resource_of(row: &serde_json::Value) -> String {
    row["resource"].as_str().map(str::to_string).unwrap_or_else(|| "r".repeat(row["length"].as_u64().unwrap() as usize))
}

fn build(resource: &str) -> Vec<u8> {
    lease_file::image(resource, POLICY.application as u32, table_sql()).unwrap()
}

fn published(directory: &std::path::Path, bytes: &[u8]) -> (PathBuf, RangeLock) {
    let path = directory.join("probe.sqlite");
    fs::write(&path, bytes).unwrap();
    let lock = RangeLock::acquire(&path, false);
    (path, lock.unwrap_or_else(|error| panic!("{error:?}")))
}

#[test]
fn written_images_are_valid_sqlite_and_read_back_identically() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("lease-file.json")).unwrap();
    let directory = home("lease-image");
    for row in corpus["resources"].as_array().unwrap() {
        let resource = resource_of(row);
        let image = build(&resource);
        assert_eq!(image.len(), 8192, "{row}");
        let (path, lock) = published(&directory, &image);
        let header = lease_file::header(&lock).unwrap();
        assert_eq!((header.application as i64, header.rollback, header.pages), (POLICY.application, true, 2));
        assert_eq!(lease_file::identity(&lock, &header).unwrap(), (1, resource.clone()));
        let schema = lease_file::schema(&lock, &header).unwrap();
        assert_eq!((schema.len(), schema[0].sql.as_str()), (1, table_sql()));
        drop(lock);
        let oracle = Connection::open(&path).unwrap();
        let check: String = oracle.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
        let application: i64 = oracle.query_row("PRAGMA application_id", [], |r| r.get(0)).unwrap();
        let identity: (i64, i64, String) = oracle.query_row("SELECT id, version, resource FROM semio_resource_lease", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
        assert_eq!((check.as_str(), application, identity), ("ok", POLICY.application, (1, 1, resource)), "{row}");
        drop(oracle);
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn oracle_written_databases_parse_identically() {
    let directory = home("lease-oracle");
    let path = directory.join("oracle.sqlite");
    let db = Connection::open(&path).unwrap();
    db.execute_batch(&format!("PRAGMA application_id={}; {}; CREATE TABLE other(a, b)", POLICY.application, table_sql())).unwrap();
    db.execute("INSERT INTO semio_resource_lease VALUES(1,1,?1)", ["oracle:\u{e4}\u{65e5}"]).unwrap();
    let long = "z".repeat(6000);
    db.execute("INSERT INTO other VALUES(-300, ?1)", [&long]).unwrap();
    db.execute("INSERT INTO other VALUES(NULL, x'00ff')", []).unwrap();
    drop(db);
    let lock = RangeLock::acquire(&path, false).unwrap();
    let header = lease_file::header(&lock).unwrap();
    assert_eq!(lease_file::identity(&lock, &header).unwrap(), (1, "oracle:\u{e4}\u{65e5}".to_string()));
    let rows = lease_file::table(&lock, &header, "other").unwrap();
    assert_eq!(rows.iter().map(|(_, row)| row.clone()).collect::<Vec<_>>(), vec![
        vec![Value::Int(-300), Value::Text(long.into_bytes())],
        vec![Value::Null, Value::Blob(vec![0, 255])],
    ]);
    drop(lock);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn patched_images_follow_the_vectors() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("lease-file.json")).unwrap();
    let directory = home("lease-patch");
    for row in corpus["patches"].as_array().unwrap() {
        let mut image = build("fixture");
        if let Some(offset) = row["offset"].as_u64() {
            let patch: Vec<u8> = (0..row["hex"].as_str().unwrap().len() / 2).map(|i| u8::from_str_radix(&row["hex"].as_str().unwrap()[2 * i..2 * i + 2], 16).unwrap()).collect();
            image[offset as usize..offset as usize + patch.len()].copy_from_slice(&patch);
        }
        if let Some(length) = row["truncate"].as_u64() { image.truncate(length as usize); }
        let path = directory.join("patched.sqlite");
        fs::write(&path, &image).unwrap();
        let lock = RangeLock::acquire(&path, false).unwrap();
        let verdict = match lease_file::header(&lock) {
            Err(LeaseTransactionError::Invalid) => "invalid".to_string(),
            Err(LeaseTransactionError::Unavailable) => "unavailable".to_string(),
            Err(LeaseTransactionError::Busy) => "busy".to_string(),
            Err(other) => panic!("{other:?}"),
            Ok(header) if !header.rollback => "not-rollback".to_string(),
            Ok(header) if header.application as i64 != POLICY.application => "foreign".to_string(),
            Ok(header) => match lease_file::identity(&lock, &header) { Err(LeaseTransactionError::Invalid) => "invalid".to_string(), other => format!("{other:?}") },
        };
        assert_eq!(verdict, row["expect"].as_str().unwrap(), "{row}");
        drop(lock);
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn lock_contention_matches_the_vectors_in_process_and_against_real_sqlite() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("byte-range.json")).unwrap();
    let directory = home("lease-contention");
    let path = directory.join("matrix.sqlite");
    fs::write(&path, build("matrix")).unwrap();
    let mode = |name: &str| name == "exclusive";
    for row in rows.as_array().unwrap() {
        let (holder, attempt, result) = (row["holder"].as_str().unwrap(), row["attempt"].as_str().unwrap(), row["result"].as_str().unwrap());
        let held = RangeLock::acquire(&path, mode(holder)).unwrap();
        let ours = match RangeLock::acquire(&path, mode(attempt)) { Ok(_) => "held", Err(LeaseTransactionError::Busy) => "busy", Err(other) => panic!("{other:?}") };
        assert_eq!(ours, result, "{row}");
        assert_eq!(Peer::spawn(&path, attempt, false).1, result, "{row}");
        drop(held);
        let (peer, state) = Peer::spawn(&path, holder, true);
        assert_eq!(state, "held");
        let theirs = match RangeLock::acquire(&path, mode(attempt)) { Ok(_) => "held", Err(LeaseTransactionError::Busy) => "busy", Err(other) => panic!("{other:?}") };
        assert_eq!(theirs, result, "{row}");
        drop(peer);
    }
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_released_exclusive_lock_admits_the_next_holder_and_the_writer_initializes_once() {
    let directory = home("lease-writer");
    let admission = database_path(&directory, &POLICY.admission).unwrap();
    fs::write(&admission, lease_file::image(&POLICY.admission, POLICY.application as u32, table_sql()).unwrap()).unwrap();
    let writer = LeaseWriteTransaction::try_acquire(&directory, "ordinary", &|| false).unwrap();
    assert!(writer.original());
    let path = database_path(&directory, "ordinary").unwrap();
    assert_eq!(Peer::spawn(&path, "shared", false).1, "busy");
    assert!(matches!(LeaseWriteTransaction::try_acquire(&directory, "ordinary", &|| false), Err(LeaseTransactionError::Busy)));
    drop(writer);
    let again = LeaseWriteTransaction::try_acquire(&directory, "ordinary", &|| false).unwrap();
    drop(again);
    assert_eq!(fs::metadata(&path).unwrap().len(), 8192);
    assert_eq!(Peer::spawn(&path, "exclusive", false).1, "held");
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn the_lease_write_side_excludes_and_is_excluded_by_real_sqlite_holders_and_survives_stale_takeover() {
    let directory = home("lease-interop");
    let resource = "interop:fixture";
    let path = database_path(&directory, resource).unwrap();
    let cancelled = || false;
    let held = crate::Lease::try_acquire(&directory, resource, true, &cancelled).unwrap();
    assert!(held.exclusive() && held.resource() == resource);
    held.renew().unwrap();
    assert_eq!(Peer::spawn(&path, "shared", false).1, "busy");
    assert_eq!(Peer::spawn(&path, "exclusive", false).1, "busy");
    assert_eq!(Peer::spawn_rust(&directory, resource, false).1, "busy");
    assert!(matches!(crate::Lease::try_acquire(&directory, resource, false, &cancelled), Err(LeaseTransactionError::Busy)));
    held.release();
    let shared = crate::Lease::try_acquire(&directory, resource, false, &cancelled).unwrap();
    assert!(!shared.exclusive());
    assert_eq!(Peer::spawn(&path, "shared", false).1, "held");
    assert_eq!(Peer::spawn(&path, "exclusive", false).1, "busy");
    assert!(matches!(crate::Lease::try_acquire(&directory, resource, true, &cancelled), Err(LeaseTransactionError::Busy)));
    shared.release();
    let (sqlite_shared, state) = Peer::spawn(&path, "shared", true);
    assert_eq!(state, "held");
    assert!(crate::Lease::try_acquire(&directory, resource, false, &cancelled).is_ok());
    assert!(matches!(crate::Lease::try_acquire(&directory, resource, true, &cancelled), Err(LeaseTransactionError::Busy)));
    drop(sqlite_shared);
    let (sqlite_exclusive, state) = Peer::spawn(&path, "exclusive", true);
    assert_eq!(state, "held");
    assert!(matches!(crate::Lease::try_acquire(&directory, resource, false, &cancelled), Err(LeaseTransactionError::Busy)));
    assert!(matches!(crate::Lease::try_acquire(&directory, resource, true, &cancelled), Err(LeaseTransactionError::Busy)));
    sqlite_exclusive.kill();
    crate::Lease::try_acquire(&directory, resource, true, &cancelled).unwrap().release();
    let (rust_holder, state) = Peer::spawn_rust(&directory, resource, true);
    assert_eq!(state, "held");
    assert_eq!(Peer::spawn(&path, "exclusive", false).1, "busy");
    rust_holder.kill();
    assert_eq!(Peer::spawn(&path, "exclusive", false).1, "held");
    assert!(matches!(crate::Lease::try_acquire(&directory, resource, true, &|| true), Err(LeaseTransactionError::Cancelled)));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn the_lease_write_side_creates_the_admission_and_resource_files_the_sqlite_oracle_accepts() {
    let directory = home("lease-oracle-files");
    crate::Lease::try_acquire(&directory, "oracle:created", false, &|| false).unwrap().release();
    for resource in [POLICY.admission.as_str(), "oracle:created"] {
        let oracle = Connection::open(database_path(&directory, resource).unwrap()).unwrap();
        let check: String = oracle.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
        let application: i64 = oracle.query_row("PRAGMA application_id", [], |r| r.get(0)).unwrap();
        let identity: (i64, i64, String) = oracle.query_row("SELECT id, version, resource FROM semio_resource_lease", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
        assert_eq!((check.as_str(), application, identity), ("ok", POLICY.application, (1, 1, resource.to_string())));
    }
    fs::remove_dir_all(directory).unwrap();
}

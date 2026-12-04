use super::{database_path, LeaseReadTransaction, LeaseTransactionError};
use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;

#[test]
fn existing_database_readers_follow_the_lease_contract() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = fs::canonicalize(scratch).unwrap().join(format!("lease-txn-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    for row in corpus.as_array().unwrap() {
        let case = row["case"].as_str().unwrap();
        let directory = home.join(case);
        fs::create_dir(&directory).unwrap();
        let admission = "resource-directory-admission:v1";
        let resource = if case == "reserved-admission" { admission.to_string() } else { format!("fixture:{case}") };
        let gate = if case == "missing-admission" { None } else {
            let db = Connection::open(database_path(&directory, admission).unwrap()).unwrap();
            db.execute_batch("PRAGMA application_id=1397574739; CREATE TABLE semio_resource_lease(id INTEGER PRIMARY KEY, version INTEGER,resource TEXT)").unwrap();
            db.execute("INSERT INTO semio_resource_lease VALUES(1,1,?1)", [admission]).unwrap();
            if case == "busy-admission" { db.execute_batch("BEGIN EXCLUSIVE").unwrap(); }
            Some(db)
        };
        let path = database_path(&directory, &resource).unwrap();
        let writer = if case != "missing" && case != "reserved-admission" {
            let db = Connection::open(&path).unwrap();
            db.execute_batch("PRAGMA application_id=1397574739; CREATE TABLE semio_resource_lease(id INTEGER PRIMARY KEY, version INTEGER,resource TEXT)").unwrap();
            db.execute("INSERT INTO semio_resource_lease VALUES(1,?1,?2)", (if case=="wrong-version" {2} else {1}, if case=="wrong-resource" {"another"} else {&resource})).unwrap();
            match case {
                "foreign-id" => db.execute_batch("PRAGMA application_id=42").unwrap(),
                "peer-reader" => db.execute_batch("BEGIN; SELECT * FROM semio_resource_lease").unwrap(),
                "writer" => db.execute_batch("BEGIN EXCLUSIVE").unwrap(),
                "wal" => db.execute_batch("PRAGMA journal_mode=WAL").unwrap(),
                "hardlink" => fs::hard_link(&path,home.join("second-name")).unwrap(),
                _ => (),
            }
            Some(db)
        } else { None };
        let acquired = LeaseReadTransaction::try_existing(&directory, &resource, &|| case=="cancelled");
        let actual = match acquired {
            Ok(held) => {
                let other = LeaseReadTransaction::try_existing(&directory, &resource, &|| false).unwrap();
                drop(other);
                let writer = Connection::open(&path).unwrap();
                writer.busy_timeout(std::time::Duration::ZERO).unwrap();
                assert!(writer.execute_batch("BEGIN EXCLUSIVE").is_err());
                drop(held);
                "held"
            }
            Err(LeaseTransactionError::Busy) => "busy",
            Err(LeaseTransactionError::Invalid) => "invalid",
            Err(LeaseTransactionError::Unavailable) => "unavailable",
            Err(LeaseTransactionError::Cancelled) => "cancelled",
        };
        assert_eq!(actual,row["result"].as_str().unwrap(),"{case}");
        drop(writer);
        drop(gate);
    }
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn ticket_codes_follow_the_original_compact_corpus() {
    use crate::QueueTicket;
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/📜️compact.json")).unwrap();
    let owner = corpus["owner"].as_str().unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let ticket = QueueTicket::new(row["arrivedAtMs"].as_u64().unwrap(), row["pid"].as_u64().unwrap(), owner).unwrap();
        let name = row["expected"].as_str().unwrap();
        assert_eq!(ticket.name(), name);
        assert_eq!(QueueTicket::parse(name).unwrap(), ticket);
    }
    for row in corpus["rejected"].as_array().unwrap() {
        let ticket = row["arrivedAtMs"].as_u64().zip(row["pid"].as_u64()).and_then(|(at,pid)| QueueTicket::new(at,pid,owner).ok());
        assert!(ticket.is_none(), "{row}");
    }
    for name in corpus["rejectedTickets"].as_array().unwrap() {
        assert!(QueueTicket::parse(name.as_str().unwrap()).is_err());
    }
    let ticket = QueueTicket::new(0, 1, "a-b_C.Z").unwrap();
    assert_eq!(QueueTicket::parse(ticket.name()).unwrap(), ticket);
}

#[test]
fn the_queue_and_claim_names_use_full_resource_digests() {
    let row: serde_json::Value = serde_json::from_str(include_str!("claim.json")).unwrap();
    let directory = std::env::temp_dir();
    let name = row["ticket"].as_str().unwrap();
    let ticket = crate::QueueTicket::parse(name).unwrap();
    let claim = ticket.claim(&directory, row["resource"].as_str().unwrap()).unwrap();
    assert_eq!(claim.ticket_path, directory.join(row["queue"].as_str().unwrap()).join(name));
    assert_eq!(claim.resource, row["claim"].as_str().unwrap());
    assert_eq!(claim.database, directory.join("claims").join(row["database"].as_str().unwrap()));
}

#[path = "queued.rs"]
mod queued;

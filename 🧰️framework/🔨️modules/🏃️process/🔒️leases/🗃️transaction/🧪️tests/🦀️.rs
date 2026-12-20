use super::{database_path, LeaseReadTransaction, LeaseTransactionError};
use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;

pub(crate) struct Peer(Option<(std::process::Child, std::io::BufReader<std::process::ChildStdout>)>);

impl Peer {
    pub(crate) fn spawn(path: &std::path::Path, mode: &str, stay: bool) -> (Self, String) {
        use std::io::BufRead;
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::sqlite_oracle_peer", "--nocapture", "--test-threads=1"])
            .env("SEMIO_LEASE_ORACLE_PEER", format!("{}|{mode}|{stay}", path.display()))
            .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
        let mut reader = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut verdict = None;
        let mut line = String::new();
        while verdict.is_none() && reader.read_line(&mut line).unwrap() > 0 {
            verdict = line.find("verdict:").map(|at| line[at + 8..].trim().to_string());
            line.clear();
        }
        let verdict = verdict.expect("oracle peer verdict");
        if stay && verdict == "held" { return (Self(Some((child, reader))), verdict); }
        std::io::copy(&mut reader, &mut std::io::sink()).unwrap();
        child.wait().unwrap();
        (Self(None), verdict)
    }
}

#[test]
fn sqlite_oracle_peer() {
    use std::io::{BufRead, Write};
    let Ok(spec) = std::env::var("SEMIO_LEASE_ORACLE_PEER") else { return };
    let [path, mode, stay] = spec.split('|').collect::<Vec<_>>()[..] else { panic!("oracle peer spec") };
    let flags = if mode == "exclusive" { rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE } else { rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY };
    let connection = Connection::open_with_flags(path, flags).unwrap();
    connection.busy_timeout(std::time::Duration::ZERO).unwrap();
    let outcome = connection.execute_batch(if mode == "exclusive" { "BEGIN EXCLUSIVE" } else { "BEGIN" })
        .and_then(|()| connection.query_row("SELECT count(*) FROM sqlite_schema", [], |row| row.get::<_, i64>(0)).map(|_| ()));
    let verdict = match outcome {
        Ok(()) => "held",
        Err(error) if matches!(error.sqlite_error_code(), Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked)) => "busy",
        Err(error) => panic!("{error}"),
    };
    writeln!(std::io::stdout(), "verdict:{verdict}").and_then(|()| std::io::stdout().flush()).unwrap();
    if stay == "true" && verdict == "held" { std::io::stdin().lock().read_line(&mut String::new()).unwrap(); }
}

impl Peer {
    pub(crate) fn kill(mut self) {
        if let Some((mut child, _)) = self.0.take() { child.kill().unwrap(); let _ = child.wait(); }
    }

    pub(crate) fn spawn_rust(directory: &std::path::Path, resource: &str, exclusive: bool) -> (Self, String) {
        use std::io::BufRead;
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::rust_lease_peer", "--nocapture", "--test-threads=1"])
            .env("SEMIO_LEASE_RUST_PEER", format!("{}|{resource}|{exclusive}", directory.display()))
            .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
        let mut reader = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut verdict = None;
        let mut line = String::new();
        while verdict.is_none() && reader.read_line(&mut line).unwrap() > 0 {
            verdict = line.find("verdict:").map(|at| line[at + 8..].trim().to_string());
            line.clear();
        }
        (Self(Some((child, reader))), verdict.expect("rust peer verdict"))
    }
}

#[test]
fn rust_lease_peer() {
    use std::io::{BufRead, Write};
    let Ok(spec) = std::env::var("SEMIO_LEASE_RUST_PEER") else { return };
    let [directory, resource, exclusive] = spec.split('|').collect::<Vec<_>>()[..] else { panic!("rust peer spec") };
    let held = crate::Lease::try_acquire(std::path::Path::new(directory), resource, exclusive == "true", &|| false);
    writeln!(std::io::stdout(), "verdict:{}", if held.is_ok() { "held" } else { "busy" }).and_then(|()| std::io::stdout().flush()).unwrap();
    if held.is_ok() { std::io::stdin().lock().read_line(&mut String::new()).unwrap(); }
}

impl Drop for Peer {
    fn drop(&mut self) {
        if let Some((mut child, mut reader)) = self.0.take() {
            drop(child.stdin.take());
            let _ = std::io::copy(&mut reader, &mut std::io::sink());
            let _ = child.wait();
        }
    }
}

fn seed_database(path: &std::path::Path, resource: &str, version: i64, name: &str, application: i64, journal: Option<&str>) {
    let db = Connection::open(path).unwrap();
    db.execute_batch(&format!("PRAGMA application_id={application}; CREATE TABLE semio_resource_lease(id INTEGER PRIMARY KEY, version INTEGER,resource TEXT)")).unwrap();
    db.execute("INSERT INTO semio_resource_lease VALUES(1,?1,?2)", (version, name)).unwrap();
    if let Some(mode) = journal { db.execute_batch(&format!("PRAGMA journal_mode={mode}")).unwrap(); }
    let _ = resource;
}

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
        let admission_path = database_path(&directory, admission).unwrap();
        let path = database_path(&directory, &resource).unwrap();
        if case != "missing-admission" { seed_database(&admission_path, admission, 1, admission, 1397574739, None); }
        if case != "missing" && case != "reserved-admission" {
            let version = if case == "wrong-version" { 2 } else { 1 };
            let name = if case == "wrong-resource" { "another" } else { resource.as_str() };
            let application = if case == "foreign-id" { 42 } else { 1397574739 };
            seed_database(&path, &resource, version, name, application, (case == "wal").then_some("WAL"));
            if case == "hardlink" { fs::hard_link(&path, home.join("second-name")).unwrap(); }
        }
        let peer = match case {
            "peer-reader" => Some(Peer::spawn(&path, "shared", true)),
            "writer" => Some(Peer::spawn(&path, "exclusive", true)),
            "busy-admission" => Some(Peer::spawn(&admission_path, "exclusive", true)),
            _ => None,
        };
        let acquired = LeaseReadTransaction::try_existing(&directory, &resource, &|| case == "cancelled");
        let actual = match acquired {
            Ok(held) => {
                let other = LeaseReadTransaction::try_existing(&directory, &resource, &|| false).unwrap();
                drop(other);
                assert_eq!(Peer::spawn(&path, "exclusive", false).1, "busy", "{case}");
                assert_eq!(Peer::spawn(&path, "shared", false).1, "held", "{case}");
                drop(held);
                if peer.is_none() { assert_eq!(Peer::spawn(&path, "exclusive", false).1, "held", "{case}"); }
                "held"
            }
            Err(LeaseTransactionError::Busy) => "busy",
            Err(LeaseTransactionError::Invalid) => "invalid",
            Err(LeaseTransactionError::Unavailable) => "unavailable",
            Err(LeaseTransactionError::Cancelled) => "cancelled",
        };
        assert_eq!(actual,row["result"].as_str().unwrap(),"{case}");
        drop(peer);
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

#[path = "locks.rs"]
mod locks;

#[path = "contention.rs"]
mod contention;

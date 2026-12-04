//! 📣️ Publishes one live shared queue ticket while holding the canonical claim and catalog.

use super::{database_error, database_path, named_identity, LeaseReadTransaction, LeaseTransactionError as Refusal, QueueTicket, POLICY, SCHEMA};
use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[path = "🚦️turn/🦀️.rs"]
mod turn;
pub use turn::QueuedRead;

static CONTINUATION: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!(
    "../../♻️retirement/🧭️continuation/🧬️schema/🔣️.json")).expect("retirement continuation schema"));

fn check(cancelled: &dyn Fn() -> bool) -> Result<(), Refusal> {
    if cancelled() { Err(Refusal::Cancelled) } else { Ok(()) }
}

fn physical_directory(path: &Path) -> Result<(), Refusal> {
    let facts = path.symlink_metadata().map_err(|_| Refusal::Unavailable)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if facts.file_attributes() & 0x400 != 0 { return Err(Refusal::Invalid); }
    }
    if facts.is_dir() { Ok(()) } else { Err(Refusal::Invalid) }
}

struct PublishedFile {
    path: PathBuf,
    identity: (u64, u64),
}

impl PublishedFile {
    fn create(path: &Path) -> Result<(Self, File), Refusal> {
        let mut options = OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
        let file = options.open(path).map_err(|err| if err.kind() == std::io::ErrorKind::AlreadyExists { Refusal::Busy } else { Refusal::Unavailable })?;
        Ok((Self::from_created(path, &file)?, file))
    }

    fn from_created(path: &Path, file: &File) -> Result<Self, Refusal> {
        let facts = semio_framework_filesystem_workspace::EntryFacts::from_handle(file, "queue publication").map_err(|_| Refusal::Unavailable)?;
        let identity = facts.physical_identity();
        if facts.directory || facts.link_count() != 1 || named_identity(path)? != identity { return Err(Refusal::Invalid); }
        Ok(Self { path: path.into(), identity })
    }

    fn remove(self) -> Result<(), Refusal> {
        if named_identity(&self.path)? != self.identity { return Err(Refusal::Invalid); }
        fs::remove_file(self.path).map_err(|_| Refusal::Unavailable)
    }
}

fn bounded_catalog(connection: &Connection) -> Result<(), Refusal> {
    let definitions = &SCHEMA["definitions"];
    let catalog = &definitions["ClaimRetentionPolicy"]["properties"];
    let rule = &CONTINUATION["definitions"]["Policy"]["const"];
    let pages = catalog["maximumDatabaseBytes"]["const"].as_u64().unwrap() / 4096;
    let pragma = |query: &str| connection.query_row(query, [], |row| row.get::<_, u32>(0)).map_err(database_error);
    if pragma("PRAGMA page_size")? != 4096 || u64::from(pragma(&format!("PRAGMA max_page_count={pages}"))?) != pages ||
        u64::from(pragma("PRAGMA page_count")?) > pages || pragma("SELECT count(*) FROM sqlite_schema")? != 2 {
        return Err(Refusal::Invalid);
    }
    let sql = |table: &str| connection.query_row("SELECT sql FROM sqlite_schema WHERE name=?1", [table], |row| row.get::<_, String>(0)).map_err(database_error);
    if sql("semio_resource_lease")? != definitions["RetirementPolicy"]["properties"]["tableSql"]["const"].as_str().unwrap() ||
        sql("semio_resource_retirement")? != rule["tableSql"].as_str().unwrap() || pragma("SELECT count(*) FROM semio_resource_lease")? != 1 ||
        u64::from(pragma("SELECT count(*) FROM semio_resource_retirement")?) != rule["rows"].as_u64().unwrap() {
        return Err(Refusal::Invalid);
    }
    for id in [1, 2] {
        let name: String = connection.query_row("SELECT after_name FROM semio_resource_retirement WHERE id=?1", [id], |r| r.get(0)).map_err(database_error)?;
        if !name.is_empty() && !name.strip_suffix(".sqlite").is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))) {
            return Err(Refusal::Invalid);
        }
    }
    Ok(())
}

fn initialize_claim(path: &Path, resource: &str) -> Result<(), Refusal> {
    let mut db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(database_error)?;
    db.busy_timeout(Duration::ZERO).map_err(database_error)?;
    let policy = &SCHEMA["definitions"];
    let pages = policy["ClaimCustodyPolicy"]["properties"]["maximumDatabaseBytes"]["const"].as_u64().unwrap() / 4096;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA page_size=4096").map_err(database_error)?;
    let cap: u32 = db.query_row(&format!("PRAGMA max_page_count={pages}"), [], |r| r.get(0)).map_err(database_error)?;
    if u64::from(cap) != pages { return Err(Refusal::Invalid); }
    let tx = db.transaction_with_behavior(TransactionBehavior::Exclusive).map_err(database_error)?;
    tx.execute_batch(policy["RetirementPolicy"]["properties"]["tableSql"]["const"].as_str().unwrap()).map_err(database_error)?;
    tx.pragma_update(None, "application_id", POLICY.application).map_err(database_error)?;
    tx.execute("INSERT INTO semio_resource_lease VALUES(1,1,?1)", [resource]).map_err(database_error)?;
    tx.commit().map_err(database_error)
}

/// 🎟️ The published queue ticket and its live SQLite claim, without a grant to read the resource.
pub struct QueueRegistration {
    directory: PathBuf,
    resource: String,
    payload: Vec<u8>,
    data: Option<LeaseReadTransaction>,
    ticket: QueueTicket,
    entry: Option<PublishedFile>,
    claim: Option<LeaseReadTransaction>,
    file: Option<PublishedFile>,
}

impl QueueRegistration {
    /// 📥️ Registers a shared-cohort reader in an existing materialized resource namespace.
    pub fn try_publish_reader(directory: &Path, resource: &str, owner: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, Refusal> {
        check(cancelled)?;
        let at = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| Refusal::Invalid)?.as_millis().try_into().map_err(|_| Refusal::Invalid)?;
        let ticket = QueueTicket::new(at, u64::from(std::process::id()), owner)?;
        let paths = ticket.claim(directory, resource)?;
        let retention = SCHEMA["definitions"]["ClaimRetentionPolicy"]["properties"]["resource"]["const"].as_str().unwrap();
        if resource == POLICY.admission || resource == retention { return Err(Refusal::Invalid); }
        let _admission = LeaseReadTransaction::open(directory, &POLICY.admission, cancelled)?;
        let catalog = LeaseReadTransaction::open(directory, retention, cancelled)?;
        bounded_catalog(&catalog.connection)?;
        named_identity(&database_path(directory, resource)?)?;
        physical_directory(&paths.directory)?;
        let claims_gate = LeaseReadTransaction::open(&paths.directory, &POLICY.admission, cancelled)?;
        let (file, empty) = PublishedFile::create(&paths.database)?;
        drop(empty);
        let payload = serde_json::json!({"version":1,"pid":ticket.pid(),"mode":"shared","sharedCohort":true}).to_string().into_bytes();
        let mut registration = Self { directory: directory.into(), resource: resource.into(), payload, data: None, ticket, entry: None, claim: None, file: Some(file) };
        initialize_claim(&paths.database, &paths.resource)?;
        registration.claim = Some(LeaseReadTransaction::open(&paths.directory, &paths.resource, cancelled)?);
        drop(claims_gate);
        let queue = paths.ticket_path.parent().ok_or(Refusal::Invalid)?;
        match fs::create_dir(queue) {
            Ok(()) => (),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(_) => return Err(Refusal::Unavailable),
        }
        physical_directory(queue)?;
        check(cancelled)?;
        let (entry, mut output) = PublishedFile::create(&paths.ticket_path)?;
        registration.entry = Some(entry);
        output.write_all(&registration.payload).map_err(|_| Refusal::Unavailable)?;
        drop(output);
        check(cancelled)?;
        Ok(registration)
    }

    /// 🏷️ Returns the canonical arrival which the original queue can observe.
    pub fn ticket(&self) -> &QueueTicket { &self.ticket }

    fn release(&mut self) -> Result<(), Refusal> {
        drop(self.data.take());
        let entry = self.entry.take().map(PublishedFile::remove).transpose();
        drop(self.claim.take());
        let database = self.file.take().map(PublishedFile::remove).transpose();
        entry.and(database).map(|_| ())
    }

    /// 📤️ Withdraws the ticket, closes its transaction and removes its original claim file.
    pub fn close(mut self) -> Result<(), Refusal> { self.release() }
}

impl Drop for QueueRegistration {
    fn drop(&mut self) { let _ = self.release(); }
}

#[cfg(test)]
#[path = "../🧪️tests/publication.rs"]
mod tests;

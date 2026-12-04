//! 🔒️ Holds the SQLite read transaction of an already admitted resource lease.

use rusqlite::{Connection, ErrorCode, OpenFlags};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

#[path = "⚖️fairness/🦀️.rs"]
mod fairness;

#[path = "🎫️ticket/🦀️.rs"]
mod ticket;
pub use ticket::{QueueClaim, QueueTicket};

#[path = "📣️registration/🦀️.rs"]
mod registration;
pub use registration::{QueuedRead, QueueRegistration};

mod writer;
pub use writer::LeaseWriteTransaction;

static SCHEMA: LazyLock<serde_json::Value> = LazyLock::new(||
    serde_json::from_str(include_str!("../🧬️schema/📜️ticket.json")).expect("resource lease schema"));

struct Policy { application: i64, maximum_path: usize, admission: String, admission_bytes: u64 }

static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    let definitions = &SCHEMA["definitions"];
    let retirement = &definitions["RetirementPolicy"]["properties"];
    Policy {
        admission: retirement["admissionResource"]["const"].as_str().expect("directory admission resource").into(),
        admission_bytes: retirement["maximumDatabaseBytes"]["const"].as_u64().expect("directory admission bound"),
        application: definitions["RetirementPolicy"]["properties"]["applicationId"]["const"].as_i64().expect("lease application"),
        maximum_path: definitions["Protocol"]["const"]["maximumAbsolutePathUtf16"].as_u64().expect("lease path limit") as usize,
    }
});

/// 🚦️ Reports a refused or interrupted physical transaction to the admission owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeaseTransactionError { Busy, Invalid, Unavailable, Cancelled }

/// 📜️ Checks the persisted file header of a rollback-mode lease database while its writer is live.
pub fn is_original_lease_header(bytes: &[u8;100]) -> bool {
    bytes[..16] == *b"SQLite format 3\0" && bytes[18..20] == [1,1]
        && i64::from(u32::from_be_bytes(bytes[68..72].try_into().expect("SQLite application id"))) == POLICY.application
}

/// 🗃️ Identifies an existing resource database in the supplied materialized lease directory.
pub fn database_path(directory: &Path, resource: &str) -> Result<PathBuf, LeaseTransactionError> {
    if !directory.is_absolute() || directory.components().any(|part| matches!(part, Component::ParentDir)) ||
        resource.is_empty() || resource.contains('\0') || resource.encode_utf16().count() > 4096 {
        return Err(LeaseTransactionError::Invalid);
    }
    let path = directory.join(format!("{}.sqlite", semio_framework_hash::sha256_hex(resource.as_bytes())));
    let text = path.to_str().ok_or(LeaseTransactionError::Invalid)?;
    if text.encode_utf16().count() + "-journal".len() > POLICY.maximum_path { return Err(LeaseTransactionError::Invalid); }
    Ok(path)
}

#[cfg(unix)]
fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
    use std::os::unix::fs::MetadataExt;
    let metadata = path.symlink_metadata().map_err(|_| LeaseTransactionError::Unavailable)?;
    if !metadata.is_file() || metadata.nlink() != 1 { return Err(LeaseTransactionError::Invalid); }
    Ok((metadata.dev(), metadata.ino()))
}

#[cfg(windows)]
fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
    use semio_framework_filesystem_workspace::Workspace;
    let parent = path.parent().ok_or(LeaseTransactionError::Invalid)?;
    let name = path.file_name().and_then(|name| name.to_str()).ok_or(LeaseTransactionError::Invalid)?;
    let directory = Workspace::new(parent).map_err(|_| LeaseTransactionError::Unavailable)?;
    let file = directory.entry_facts(name, &|| false).map_err(|_| LeaseTransactionError::Invalid)?.ok_or(LeaseTransactionError::Unavailable)?;
    if file.directory || file.link_count() != 1 { return Err(LeaseTransactionError::Invalid); }
    Ok(file.physical_identity())
}

fn database_error(error: rusqlite::Error) -> LeaseTransactionError {
    match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => LeaseTransactionError::Busy,
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => LeaseTransactionError::Invalid,
        _ => LeaseTransactionError::Unavailable,
    }
}

/// 🔐️ Keeps an existing database’s read transaction alive until its last use under caller-owned admission.
pub struct LeaseReadTransaction {
    connection: Connection,
    identity: (u64, u64),
}

impl LeaseReadTransaction {
    /// 📖️ Holds shared directory admission until the resource transaction has verified its original identity.
    pub fn try_existing(directory: &Path, resource: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, LeaseTransactionError> {
        if cancelled() { return Err(LeaseTransactionError::Cancelled); }
        if resource == POLICY.admission { return Err(LeaseTransactionError::Invalid); }
        let admission = Self::open(directory, &POLICY.admission, cancelled)?;
        let held = Self::open(directory, resource, cancelled)?;
        drop(admission);
        Ok(held)
    }

    fn open(directory: &Path, resource: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, LeaseTransactionError> {
        if cancelled() { return Err(LeaseTransactionError::Cancelled); }
        let path = database_path(directory, resource)?;
        let identity = named_identity(&path)?;
        let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY |
            OpenFlags::SQLITE_OPEN_NO_MUTEX | OpenFlags::SQLITE_OPEN_NOFOLLOW).map_err(database_error)?;
        connection.busy_timeout(Duration::ZERO).map_err(database_error)?;
        connection.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; BEGIN").map_err(database_error)?;
        let mode: String = connection.query_row("PRAGMA journal_mode", [], |row| row.get(0)).map_err(database_error)?;
        let application: i64 = connection.query_row("PRAGMA application_id", [], |row| row.get(0)).map_err(database_error)?;
        if mode != "delete" || application != POLICY.application { return Err(LeaseTransactionError::Invalid); }
        if resource == POLICY.admission {
            let page: u32 = connection.query_row("PRAGMA page_size", [], |row| row.get(0)).map_err(database_error)?;
            let count: u32 = connection.query_row("PRAGMA page_count", [], |row| row.get(0)).map_err(database_error)?;
            if page != 4096 || u64::from(count) > POLICY.admission_bytes / u64::from(page) { return Err(LeaseTransactionError::Invalid); }
        }
        let (version, name): (i64, String) = connection.query_row(
            "SELECT version, resource FROM semio_resource_lease WHERE id=1", [], |row| Ok((row.get(0)?, row.get(1)?))
        ).map_err(database_error)?;
        if version != 1 || name != resource || named_identity(&path)? != identity { return Err(LeaseTransactionError::Invalid); }
        if cancelled() { return Err(LeaseTransactionError::Cancelled); }
        Ok(Self { connection, identity })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

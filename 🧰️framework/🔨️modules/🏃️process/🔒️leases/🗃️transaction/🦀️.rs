//! 🔒️ Holds the SQLite-compatible shared lock of an already admitted resource lease.

use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

#[path = "🔐️byte-range-lock/🦀️.rs"]
mod byte_range_lock;
use byte_range_lock::RangeLock;

#[path = "📄️lease-file/🦀️.rs"]
mod lease_file;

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

#[path = "🔑️lease/🦀️.rs"]
mod lease;
pub use lease::Lease;

#[path = "../📦️namespace/🚧️fence/🦀️.rs"]
mod namespace_fence;
pub use namespace_fence::{NamespaceFenceError, namespace_data_path, require_namespace_open};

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

/// 🔐️ Keeps an existing database’s shared lock alive until its last use under caller-owned admission.
pub struct LeaseReadTransaction {
    lock: RangeLock,
    identity: (u64, u64),
    path: PathBuf,
}

impl LeaseReadTransaction {
    /// 🧷️ Checks that the shared lock still covers the initial named resource.
    pub(crate) fn original(&self) -> bool { self.lock.len().is_ok() && named_identity(&self.path)==Ok(self.identity) }

    /// 🕰️ Stamps the idle clock through the held descriptor.
    pub(crate) fn touch(&self, resolution_ms:u64) { self.lock.touch(&self.path, resolution_ms); }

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
        let lock = RangeLock::acquire(&path, false)?;
        let header = lease_file::header(&lock)?;
        if !header.rollback || i64::from(header.application) != POLICY.application { return Err(LeaseTransactionError::Invalid); }
        if resource == POLICY.admission && (header.page_size != 4096 || header.pages > POLICY.admission_bytes / 4096) { return Err(LeaseTransactionError::Invalid); }
        let (version, name) = lease_file::identity(&lock, &header)?;
        if version != 1 || name != resource || named_identity(&path)? != identity { return Err(LeaseTransactionError::Invalid); }
        if cancelled() { return Err(LeaseTransactionError::Cancelled); }
        Ok(Self { lock, identity, path })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

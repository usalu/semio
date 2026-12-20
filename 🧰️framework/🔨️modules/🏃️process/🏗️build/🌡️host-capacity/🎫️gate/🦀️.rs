//! 🎫 Physical transactions for the shared host capacity ledger.

use std::{fs::{self, File, OpenOptions}, io::{self, Write}, path::{Component, Path, PathBuf},
          sync::{atomic::{AtomicU64, Ordering}, LazyLock}};

use semio_framework_physical_lock as physical;
#[path = "../../../../📁️filesystem/🛡️durability/🔀️rename/📌️publication/🦀️.rs"]
mod publication;

#[path = "../../../🧬️record-schema/🦀️.rs"]
mod record_schema;

#[path = "🪞️accounting.rs"]
pub mod accounting;

static HOST_SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🗜️runtime/🔣️.json")).expect("capacity contract"));

struct Layout {
    lock: String, owner: String, exclusive_lock: String, exclusive_protocol: String, grants: String, queue: String, growth_worker:String, need_worker:String, phase_worker:String,
    attach_worker: String, verify_attachment_worker: String,
    format_suffix: String, format: Vec<u8>, limit: usize,
    owner_grace: std::time::Duration,
}

static LAYOUT: LazyLock<Layout> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("🧬️schema/ledger.json")).expect("ledger contract");
    let layout = &schema["const"];
    let protocol = &HOST_SCHEMA["definitions"]["Protocol"]["const"];
    let name = |key: &str| layout[key].as_str().expect("ledger path").to_owned();
    Layout {
        lock: name("writerDirectory"), owner: name("writerOwnerFile"), exclusive_lock: name("lockFile"), exclusive_protocol: name("protocolFile"),
        grants: name("grantsDirectory"), queue: name("queueDirectory"), growth_worker:name("holdGrowthWorker"), need_worker:name("declareNeedWorker"), phase_worker:name("markPhaseWorker"),
        attach_worker: name("attachProcessWorker"), verify_attachment_worker: name("verifyAttachmentWorker"),
        format_suffix: protocol["formatSuffix"].as_str().unwrap().to_owned(),
        format: serde_json::to_vec(&serde_json::json!({"format": protocol["grantFormat"]})).unwrap(),
        limit: protocol["maximumFileBytes"].as_u64().unwrap() as usize,
        owner_grace: std::time::Duration::from_millis(layout["writerOwnerGraceMilliseconds"].as_u64().expect("writer grace")),
    }
});
static SERIAL: AtomicU64 = AtomicU64::new(0);

fn invalid() -> io::Error { if std::env::var_os("SEMIO_DEBUG_INVALID").is_some() { eprintln!("INVALID {}", std::backtrace::Backtrace::force_capture()); } io::ErrorKind::InvalidData.into() }

/// 🗣️ A custody refusal that names its cause in English and German.
fn refusal(english: &str, german: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, format!("{english} / {german}")) }

fn bounded(path: &Path) -> io::Result<()> {
    if path.to_str().is_some_and(|text| text.encode_utf16().count() <= 256) { Ok(()) }
    else { Err(io::ErrorKind::InvalidInput.into()) }
}

fn require_directory(path: &Path) -> io::Result<()> {
    let metadata = path.symlink_metadata()?;
    if !metadata.is_dir() { return Err(invalid()); }
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 { return Err(invalid()); }
    }
    Ok(())
}

fn parent_path(root: &Path) -> io::Result<&Path> {
    bounded(root)?;
    if !root.is_absolute() || root.components().any(|part| matches!(part, Component::ParentDir)) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    root.parent().ok_or_else(|| io::ErrorKind::InvalidInput.into())
}

fn parent_of(root: &Path) -> io::Result<&Path> {
    let parent = parent_path(root)?;
    for directory in parent.ancestors() { require_directory(directory)?; }
    Ok(parent)
}

fn inspect(root: &Path) -> io::Result<()> {
    require_directory(root)?;
    for name in [&LAYOUT.exclusive_lock, &LAYOUT.exclusive_protocol] {
        match root.join(name).symlink_metadata() {
            Ok(_) => return Err(invalid()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    require_directory(&root.join(&LAYOUT.grants))?;
    require_directory(&root.join(&LAYOUT.queue))?;
    match require_directory(&root.join(&LAYOUT.lock)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        observed => observed,
    }
}

fn temporary(parent: &Path) -> PathBuf {
    parent.join(format!(".ledger-{}-{}", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)))
}

fn private_directory(path: &Path) -> io::Result<()> {
    bounded(path)?;
    let mut options = fs::DirBuilder::new();
    #[cfg(unix)] {
        use std::os::unix::fs::DirBuilderExt;
        options.mode(0o700);
    }
    options.create(path)
}

fn new_file(path: &Path) -> io::Result<File> {
    bounded(path)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

#[path = "🔒️writer/🦀️.rs"]
mod writer;

/// 🎟️ Holds the shared directory writer token for one short ledger transaction.
pub struct LedgerTransaction { root: PathBuf, lock: writer::Writer }

impl LedgerTransaction {
    /// 📣 Returns the private command for publishing a grant's memory requirement.
    pub fn growth_worker()->&'static str{&LAYOUT.growth_worker}
    pub fn need_worker()->&'static str{&LAYOUT.need_worker}

    /// 🚏 Returns the private command for publishing a grant phase.
    pub fn phase_worker()->&'static str{&LAYOUT.phase_worker}

    /// 📎 Returns the private grant attachment worker option.
    pub fn attach_worker() -> &'static str { &LAYOUT.attach_worker }

    /// 🔍 Returns the private grant attachment verification worker option.
    pub fn verify_attachment_worker() -> &'static str { &LAYOUT.verify_attachment_worker }

    /// 🧭 Recognizes the shared host ledger without taking its writer lock or creating data.
    pub fn recognizes(root: &Path) -> io::Result<bool> {
        match parent_of(root).and_then(|_| inspect(root)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            observed => observed.map(|()| true),
        }
    }

    /// 🌱 Atomically publishes a complete ledger, accepting an existing recognized store.
    pub fn initialize(root: &Path) -> io::Result<()> {
        let parent = parent_path(root)?;
        let directories: Vec<_> = parent.ancestors().collect();
        for directory in directories.into_iter().rev() {
            match require_directory(directory) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    match private_directory(directory) {
                        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => require_directory(directory)?,
                        result => result?,
                    }
                }
                result => result?,
            }
        }
        match root.symlink_metadata() {
            Ok(_) => return inspect(root),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let stage = loop {
            let path = temporary(parent);
            match private_directory(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        };
        let result = (|| {
            private_directory(&stage.join(&LAYOUT.grants))?;
            private_directory(&stage.join(&LAYOUT.queue))?;
            publication::publish(&stage, root, false)
        })();
        if let Err(error) = result {
            fs::remove_dir_all(&stage)?;
            if error.kind() == io::ErrorKind::AlreadyExists {
                return inspect(root);
            }
            return Err(error);
        }
        Ok(())
    }

    /// 🔐 Returns an exclusive transaction or signals contention without blocking.
    pub fn try_acquire(root: &Path) -> io::Result<Option<Self>> {
        parent_of(root)?;
        inspect(root)?;
        let Some(lock) = writer::Writer::try_acquire(root)? else { return Ok(None) };
        Ok(Some(Self { root: root.to_owned(), lock }))
    }

    /// 📝 Publishes an admitted grant and its format marker under the held lock.
    pub fn write_grant(&mut self, id: &str, bytes: &[u8]) -> io::Result<()> {
        self.write_grant_record(id, bytes, false)
    }

    fn write_grant_record(&mut self, id: &str, bytes: &[u8], monitored: bool) -> io::Result<()> {
        let grant = parse_record(bytes)?;
        if grant_id(&grant)? != id || grant["revision"] != 1 || grant.get("attachments").is_some()
            || !monitored && grant.get("processAttachmentMode").is_some()
        {
            return Err(invalid());
        }
        match self.read_grant_isolated(id)? {
            rows::GrantRead::Current(current, _) => return if current == grant { Ok(()) } else { Err(io::ErrorKind::AlreadyExists.into()) },
            rows::GrantRead::Foreign => return Err(io::ErrorKind::AlreadyExists.into()),
            rows::GrantRead::Absent => {}
        }
        if self.conflicts_with_attached_root(id, &grant)? {
            return Err(io::Error::new(io::ErrorKind::WouldBlock, "An attached process tree overlaps the requested grant holder"));
        }
        self.lock.verify()?;
        let directory = self.root.join(&LAYOUT.grants);
        require_directory(&directory)?;
        self.replace(&directory, &format!("{id}{}", LAYOUT.format_suffix), &LAYOUT.format)?;
        self.replace(&directory, &format!("{id}.json"), bytes)
    }

    fn replace(&self, directory: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
        let target = directory.join(name);
        bounded(&target)?;
        let (stage, mut file) = loop {
            let stage = temporary(directory);
            match new_file(&stage) {
                Ok(file) => break (stage, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        };
        let result = file.write_all(bytes);
        drop(file);
        let result = result.and_then(|()| self.lock.verify())
            .and_then(|()| publication::publish(&stage, &target, true));
        if result.is_err() { fs::remove_file(stage)?; }
        result
    }
}

#[path = "🌱️growth-worker/🦀️.rs"]
pub mod growth_protocol;

#[path = "⚓️anchor/🦀️.rs"]
mod anchor;
pub use anchor::BootAnchor;

#[path = "📋️rows/🦀️.rs"]
mod rows;
use rows::{grant_id, parse_record};
pub use rows::{GrantIdentity,PhaseMark};

#[path = "📎️attachments/🦀️.rs"]
mod attachments;
pub use attachments::GrantProcessAttachment;

#[path = "🧗️ladder/🦀️.rs"]
pub mod grant_ladder;

#[path = "📂️roster/🦀️.rs"]
mod roster;
pub use roster::Roster;
pub use serde_json::Value;

#[path = "🫳️holder-lend/🦀️.rs"]
mod holder_lend;
#[path = "📜️receipt/🦀️.rs"]
mod receipt;
pub use receipt::{FootprintSample,may_serve,IdleRelease,RebuildPort,AttachmentMeter,borrowable_parent,fixed_rebuild_scope,observe_ancestor,CommandScope,ParentBooking,ParentBookingObserver,ScopeError,ScopedOutcome,AdmissionReceipt, BorrowedAdmission, BorrowError, BorrowPurpose, ExecuteError, Finished, HolderSample, MonitorPolicy, Minimum, Stop};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

//! 📤️ The durable hub outbox: the local mutations of one hub document that the hub has not acknowledged yet, kept on this device so a restarted actor resends them.
//!
//! 🧭️ A view over [`semio_framework_event_log`], which owns the frames, checksums, syncing, torn-tail repair, process lock and compaction. One [`HubOutbox::hold`] or [`HubOutbox::release`] is one frame, so it applies entirely or not at all.
//! The record layout and the bounds are in [`🧬️schema`](🧬️schema/🔣️.json). Native only.

use semio_framework_event_log::{Commit, Event, LogStore, Options, View};
pub use semio_framework_event_log::{Control, Language, LogError, Phase, Progress};
use semio_framework_hash::sha256_hex;
use semio_os_spr::{decode_envelopes, encode_envelopes, MutationEnvelope};
use std::collections::HashSet;
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

const SCOPE_TABLE: u8 = 0;
const PENDING_TABLE: u8 = 1;
const SCOPE_KEY: &[u8] = b"scope";
const LOG_MAGIC: &[u8] = b"SEMIOLOG";
const LOG_HEADER_BYTES: u64 = 32;
const FILE_NAME_DIGITS: usize = 32;
const FILE_EXTENSION: &str = ".outbox";

/// 🎯️ The hub document whose mutations one outbox file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutboxScope {
    pub space_id: String,
    pub document_id: String,
}

impl OutboxScope {
    fn bytes(&self) -> Vec<u8> {
        [self.space_id.as_bytes(), &[0], self.document_id.as_bytes()].concat()
    }

    /// 📛️ The file name of this scope: short and safe on every file system, whatever the ids contain.
    pub fn file_name(&self) -> String {
        format!("{}{FILE_EXTENSION}", &sha256_hex(&self.bytes())[..FILE_NAME_DIGITS])
    }
}

/// 📏️ How much an outbox holds at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutboxLimits {
    pub operations: u64,
    pub bytes: u64,
}

impl Default for OutboxLimits {
    fn default() -> Self {
        Self { operations: 10_000, bytes: 32 * 1024 * 1024 }
    }
}

/// 📊️ How much an outbox holds now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutboxUsage {
    pub operations: u64,
    pub bytes: u64,
}

/// 🚨️ Why the outbox did not do what was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutboxError {
    Log(LogError),
    Full(OutboxUsage),
    Unreadable { mutation_id: String },
    ForeignScope,
}

impl OutboxError {
    /// 💬️ The message in the requested language.
    pub fn message(&self, language: Language) -> String {
        let (en, de) = match self {
            Self::Log(error) => return error.message(language),
            Self::Full(usage) => (
                format!("{} changes already wait for the server; further changes are lost if the app closes before the server is reached", usage.operations),
                format!("{} Änderungen warten bereits auf den Server; weitere Änderungen gehen verloren, wenn die App vor dem Erreichen des Servers geschlossen wird", usage.operations),
            ),
            Self::Unreadable { mutation_id } => (
                format!("the change {mutation_id} is too large to be kept for resending"),
                format!("Die Änderung {mutation_id} ist zu groß, um zum erneuten Senden aufbewahrt zu werden"),
            ),
            Self::ForeignScope => ("the outbox file belongs to another document".to_string(), "Die Postausgangsdatei gehört zu einem anderen Dokument".to_string()),
        };
        match language {
            Language::En => en,
            Language::De => de,
        }
    }
}

impl From<LogError> for OutboxError {
    fn from(error: LogError) -> Self {
        Self::Log(error)
    }
}

impl From<Commit<OutboxError>> for OutboxError {
    fn from(error: Commit<OutboxError>) -> Self {
        match error {
            Commit::Rejected(error) => error,
            Commit::Log(error) => Self::Log(error),
        }
    }
}

/// 🎟️ The right to resend what earlier sessions left behind; held until dropped, released by the system when a process dies.
#[derive(Debug)]
pub struct ReplayClaim {
    _lock: File,
}

struct Row {
    sequence: u64,
    id: Vec<u8>,
    bytes: u64,
}

fn rows(view: &View<'_>) -> Vec<Row> {
    let mut rows: Vec<Row> = view.scan(PENDING_TABLE, &[]).map(|(id, entry)| Row { sequence: entry.aux, id: id.to_vec(), bytes: entry.len }).collect();
    rows.sort_by_key(|row| row.sequence);
    rows
}

fn usage_of(rows: &[Row]) -> OutboxUsage {
    OutboxUsage { operations: rows.len() as u64, bytes: rows.iter().map(|row| row.bytes).sum() }
}

fn sidecar(path: &Path, extension: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(extension);
    PathBuf::from(name)
}

fn lock_file(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)
}

/// 🩹️ Empties a log whose creation a crash cut inside the header, under the log's own lock: it never held a record.
fn repair_unborn(path: &Path) -> Result<(), LogError> {
    let unborn = |length: u64| length > 0 && length < LOG_HEADER_BYTES;
    if !std::fs::metadata(path).is_ok_and(|metadata| unborn(metadata.len())) {
        return Ok(());
    }
    let lock = lock_file(&sidecar(path, ".lock"))?;
    lock.lock()?;
    let bytes = std::fs::read(path)?;
    if unborn(bytes.len() as u64) && bytes.iter().zip(LOG_MAGIC).all(|(found, expected)| found == expected) {
        OpenOptions::new().write(true).open(path)?.set_len(0)?;
    }
    Ok(())
}

/// 📤️ One open outbox. Every process and window that has the same document open may hold one on the same file.
pub struct HubOutbox {
    log: LogStore,
    path: PathBuf,
    limits: OutboxLimits,
}

impl HubOutbox {
    /// 📂️ Opens or creates the outbox of `scope` in `directory`, a directory of this device that no other device shares.
    pub fn open(directory: &Path, scope: &OutboxScope, limits: OutboxLimits, control: &Control<'_>) -> Result<Self, OutboxError> {
        let path = directory.join(scope.file_name());
        repair_unborn(&path)?;
        let log = LogStore::open(&path, Options { sync: true }, control)?;
        let outbox = Self { log, path, limits };
        let expected = scope.bytes();
        outbox.log.commit(control, |view| match view.read_all(SCOPE_TABLE, SCOPE_KEY).map_err(OutboxError::Log)? {
            None => Ok((vec![Event::set(SCOPE_TABLE, SCOPE_KEY, &expected)], ())),
            Some(found) if found == expected => Ok((Vec::new(), ())),
            Some(_) => Err(OutboxError::ForeignScope),
        })?;
        Ok(outbox)
    }

    /// 🧳️ Moves a damaged outbox file out of the way, keeping its bytes, and answers where they are now.
    pub fn set_aside(directory: &Path, scope: &OutboxScope) -> Result<PathBuf, OutboxError> {
        let path = directory.join(scope.file_name());
        let lock = lock_file(&sidecar(&path, ".lock")).map_err(LogError::from)?;
        lock.lock().map_err(LogError::from)?;
        let aside = (1_u32..).map(|number| sidecar(&path, &format!(".corrupt-{number}"))).find(|candidate| !candidate.exists()).ok_or(LogError::Limit("damaged outbox files"))?;
        std::fs::rename(&path, &aside).map_err(LogError::from)?;
        Ok(aside)
    }

    /// 📍️ The file behind this outbox.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 📥️ Makes `group` durable before it is sent: all of it or, on any error, none of it. Mutations already held stay as they are. Answers how many were added.
    pub fn hold(&self, group: &[MutationEnvelope], control: &Control<'_>) -> Result<usize, OutboxError> {
        let records = group
            .iter()
            .map(|envelope| {
                let bytes = encode_envelopes(std::slice::from_ref(envelope));
                match decode_envelopes(&bytes) {
                    Ok(_) => Ok((envelope.mutation_id.0.as_bytes(), bytes)),
                    Err(_) => Err(OutboxError::Unreadable { mutation_id: envelope.mutation_id.0.clone() }),
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let limits = self.limits;
        Ok(self.log.commit(control, |view| {
            let rows = rows(view);
            let held = usage_of(&rows);
            let mut ids: HashSet<&[u8]> = rows.iter().map(|row| row.id.as_slice()).collect();
            let mut sequence = rows.last().map_or(0, |row| row.sequence + 1);
            let mut after = held;
            let mut events = Vec::new();
            for (id, bytes) in &records {
                if !ids.insert(*id) {
                    continue;
                }
                after.operations += 1;
                after.bytes += bytes.len() as u64;
                events.push(Event::set(PENDING_TABLE, id, bytes).with(0, sequence));
                sequence += 1;
            }
            if !events.is_empty() && (after.operations > limits.operations || after.bytes > limits.bytes) {
                return Err(OutboxError::Full(held));
            }
            let added = events.len();
            Ok((events, added))
        })?)
    }

    /// ✅️ Forgets mutations the hub acknowledged, settled or refused, in one frame. Unknown ids are ignored. Answers how many were removed.
    pub fn release<'a>(&self, mutation_ids: impl IntoIterator<Item = &'a str>, control: &Control<'_>) -> Result<usize, OutboxError> {
        let mut seen = HashSet::new();
        let ids: Vec<&str> = mutation_ids.into_iter().filter(|id| seen.insert(*id)).collect();
        let removed = self.log.commit(control, |view| {
            let events: Vec<Event> = ids.iter().filter(|id| view.entry(PENDING_TABLE, id.as_bytes()).is_some()).map(|id| Event::remove(PENDING_TABLE, id.as_bytes())).collect();
            let removed = events.len();
            Ok::<_, OutboxError>((events, removed))
        })?;
        self.compact_if_needed(control);
        Ok(removed)
    }

    /// 🗑️ "Close and discard": forgets everything at once and answers the forgotten ids in order, for the caller to retract locally.
    pub fn discard(&self, control: &Control<'_>) -> Result<Vec<String>, OutboxError> {
        let ids = self.log.commit(control, |view| {
            let rows = rows(view);
            let events = rows.iter().map(|row| Event::remove(PENDING_TABLE, &row.id)).collect();
            Ok::<_, OutboxError>((events, rows.into_iter().map(|row| String::from_utf8_lossy(&row.id).into_owned()).collect::<Vec<_>>()))
        })?;
        self.compact_if_needed(control);
        Ok(ids)
    }

    /// 📚️ Everything not yet acknowledged, in the order it was first held.
    pub fn pending(&self, control: &Control<'_>) -> Result<Vec<MutationEnvelope>, OutboxError> {
        let records = self.log.view(control, |view| rows(view).iter().map(|row| view.read(PENDING_TABLE, &row.id, 0, row.bytes)).collect::<Result<Vec<_>, _>>())?;
        records
            .iter()
            .map(|bytes| match decode_envelopes(bytes).ok().as_deref() {
                Some([envelope]) => Ok(envelope.clone()),
                _ => Err(OutboxError::Log(LogError::Corrupt("outbox record".into()))),
            })
            .collect()
    }

    /// 🔢️ How much is waiting, for the sync status.
    pub fn usage(&self, control: &Control<'_>) -> Result<OutboxUsage, OutboxError> {
        Ok(self.log.view(control, |view| Ok(usage_of(&rows(view))))?)
    }

    /// 🙋️ Claims the resending of the backlog; `None` while another window or process holds the claim.
    pub fn claim_replay(&self) -> Result<Option<ReplayClaim>, OutboxError> {
        let lock = lock_file(&sidecar(&self.path, ".sender")).map_err(LogError::from)?;
        match lock.try_lock() {
            Ok(()) => Ok(Some(ReplayClaim { _lock: lock })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(LogError::from(error).into()),
        }
    }

    fn compact_if_needed(&self, control: &Control<'_>) {
        if self.log.needs_compaction() {
            let _ = self.log.compact(control);
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

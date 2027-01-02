//! 📂️ The folder a native Store sync actor persists into: its append-only event log, text mirror and archives.
#[cfg(not(target_arch = "wasm32"))]
#[path = "📦️staged-custody/🦀️.rs"]
mod staged_custody;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_custody::{CatalogClaim, CatalogClaimView, CatalogStoredReference, CatalogRosterDemand, CatalogRosterSearch, CatalogRosterStep, CatalogRootProbe, CatalogRootPresent, CatalogSecuredTree, CatalogTreeBounds, PersistenceAdmission, CatalogSourceAdmission, CatalogSourceCustody, secure_folder_references, secure_folder_references_with_sources, folder_watch_path_for};
#[cfg(not(target_arch = "wasm32"))]
pub use semio_os_store_sync::CatalogSourceScope;

#[cfg(not(target_arch = "wasm32"))]
#[path = "📁️endpoint.rs"]
mod endpoint;
#[cfg(not(target_arch = "wasm32"))]
pub use endpoint::FolderEndpoint;

use semio_os_store_text_io::ArtifactPackFiles;
use semio_os_store_text_io::text_format::ArtifactTextFiles;
#[cfg(test)]
use semio_os_store_sync::fixtures::*;
use semio_os_store_sync::is_repository_root;
use semio_os_store_sync::now_ms;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_store_sync::folder_record::{extend_folder_checksum, readback as archive_readback, BLOB_DELETE_EVENT, BLOB_PUT_EVENT, DOCUMENT_APPEND_EVENT, DOCUMENT_ARCHIVE_PUT_EVENT, DOCUMENT_PUT_EVENT, MAX_FOLDER_EVENT_BYTES};
#[cfg(not(target_arch = "wasm32"))]
pub use semio_os_store_sync::folder_record::FOLDER_EVENT_MAGIC;
#[cfg(not(target_arch = "wasm32"))]
#[path = "📖️archive-source.rs"]
mod archive_source;
#[cfg(not(target_arch = "wasm32"))]
pub use archive_source::{NativeFolderArchiveSource, NativeFolderArchiveSeal, NativeFolderPairSource, NativeFolderPairSeal, NativeFolderSprPeek, FolderPairScanMeter, FOLDER_ARCHIVE_PAGE_BYTES};
#[cfg(not(target_arch = "wasm32"))]
#[path = "🧹️compaction.rs"]
mod compaction;
#[cfg(not(target_arch = "wasm32"))]
pub use compaction::FOLDER_EVENT_COMPACTION_FLOOR_BYTES;

//#region 🔖️Fixtures
/// 📜️ Owned append-only folder event log. Documents are written as indivisible See [design notes](README.md).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct FolderEventLogStorage {
    folder: std::path::PathBuf,
    writer: std::sync::Arc<std::sync::Mutex<()>>,
}
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
struct FolderEvent {
    kind: u8,
    updated_at_ms: u64,
    key: String,
    metadata: String,
    primary: Vec<u8>,
    secondary: Vec<u8>,
}
#[cfg(not(target_arch = "wasm32"))]
struct FolderEventReader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}
#[cfg(not(target_arch = "wasm32"))]
impl<'a> FolderEventReader<'a> {
    pub fn take(&mut self, len: usize) -> Result<&'a [u8], semio_os_vcs::VcsError> {
        let end = self.cursor.checked_add(len).ok_or_else(|| semio_os_vcs::VcsError::Backbone("folder event length overflow".into()))?;
        let value = self.bytes.get(self.cursor..end).ok_or_else(|| semio_os_vcs::VcsError::Backbone("truncated folder event".into()))?;
        self.cursor = end;
        Ok(value)
    }

    fn u8(&mut self) -> Result<u8, semio_os_vcs::VcsError> {
        Ok(self.take(1)?[0])
    }

    pub fn u32(&mut self) -> Result<u32, semio_os_vcs::VcsError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    pub fn u64(&mut self) -> Result<u64, semio_os_vcs::VcsError> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    pub fn text(&mut self) -> Result<String, semio_os_vcs::VcsError> {
        let len = self.u32()? as usize;
        String::from_utf8(self.take(len)?.to_vec()).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))
    }

    fn data(&mut self) -> Result<Vec<u8>, semio_os_vcs::VcsError> {
        let len = usize::try_from(self.u64()?).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        Ok(self.take(len)?.to_vec())
    }
}
/// 🔒️ The one in-process writer lock of a folder, shared by every storage over it.
#[cfg(not(target_arch = "wasm32"))]
fn folder_writer(folder: &std::path::Path) -> std::sync::Arc<std::sync::Mutex<()>> {
    static WRITERS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<std::path::PathBuf, std::sync::Weak<std::sync::Mutex<()>>>>> = std::sync::OnceLock::new();
    let canonical_key = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    let mut writers = WRITERS.get_or_init(Default::default).lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    writers.get(&canonical_key).and_then(std::sync::Weak::upgrade).unwrap_or_else(|| {
        let writer = std::sync::Arc::new(std::sync::Mutex::new(()));
        writers.insert(canonical_key, std::sync::Arc::downgrade(&writer));
        writer
    })
}
/// 💾️ Replaces `target` atomically: the bytes go to a uniquely named staged file beside it, are flushed to disk and renamed over the target, then the directory entry is flushed; a crash leaves the old or the new file, never a torn one, and concurrent writers never share a staged name.
#[cfg(not(target_arch = "wasm32"))]
fn atomic_replace(target: &std::path::Path, bytes: &[u8]) -> Result<(), semio_os_vcs::VcsError> {
    use std::io::Write;
    static STAGED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let backbone = |error: std::io::Error| semio_os_vcs::VcsError::Backbone(error.to_string());
    let name = target.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let staged = target.with_file_name(format!(".{name}.{}.{}.stage", std::process::id(), STAGED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let published = (|| {
        let mut file = std::fs::File::create(&staged)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&staged, target)
    })();
    if let Err(error) = published {
        let _ = std::fs::remove_file(&staged);
        return Err(backbone(error));
    }
    match target.parent() {
        Some(parent) => FolderEventLogStorage::sync_directory(parent),
        None => Ok(()),
    }
}
#[cfg(not(target_arch = "wasm32"))]
impl FolderEventLogStorage {
    pub fn new(folder: std::path::PathBuf) -> Self {
        let writer = folder_writer(&folder);
        Self { folder, writer }
    }
    pub fn event_path(&self) -> std::path::PathBuf {
        self.folder.join(".semio").join("events.semio")
    }
    fn checksum(bytes: &[u8]) -> u64 {
        extend_folder_checksum(0xcbf29ce484222325, bytes)
    }

    fn encode_event(event: &FolderEvent) -> Result<Vec<u8>, semio_os_vcs::VcsError> {
        let mut bytes = Vec::new();
        bytes.push(event.kind);
        bytes.extend_from_slice(&event.updated_at_ms.to_le_bytes());
        Self::encode_text(&mut bytes, &event.key)?;
        Self::encode_text(&mut bytes, &event.metadata)?;
        Self::encode_data(&mut bytes, &event.primary)?;
        Self::encode_data(&mut bytes, &event.secondary)?;
        Ok(bytes)
    }

    fn encode_text(output: &mut Vec<u8>, value: &str) -> Result<(), semio_os_vcs::VcsError> {
        let len = u32::try_from(value.len()).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        output.extend_from_slice(&len.to_le_bytes());
        output.extend_from_slice(value.as_bytes());
        Ok(())
    }

    fn encode_data(output: &mut Vec<u8>, value: &[u8]) -> Result<(), semio_os_vcs::VcsError> {
        let len = u64::try_from(value.len()).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        output.extend_from_slice(&len.to_le_bytes());
        output.extend_from_slice(value);
        Ok(())
    }

    fn decode_event(bytes: &[u8]) -> Result<FolderEvent, semio_os_vcs::VcsError> {
        let mut reader = FolderEventReader { bytes, cursor: 0 };
        let event = FolderEvent { kind: reader.u8()?, updated_at_ms: reader.u64()?, key: reader.text()?, metadata: reader.text()?, primary: reader.data()?, secondary: reader.data()? };
        if !matches!(event.kind, DOCUMENT_PUT_EVENT | BLOB_PUT_EVENT | BLOB_DELETE_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT | DOCUMENT_APPEND_EVENT) {
            return Err(semio_os_vcs::VcsError::Backbone(format!("unknown folder event kind {}", event.kind)));
        }
        if reader.cursor != bytes.len() {
            return Err(semio_os_vcs::VcsError::Backbone("folder event has trailing bytes".into()));
        }
        Ok(event)
    }
    /// 🚫 The repository root is not a document space. Paired build authority and a package workspace declaration identify this folder as the repository workspace, and writing `.semio/events.semio` there recreates a tracked event log.
    fn refuse_repository_root(&self) -> Result<(), semio_os_vcs::VcsError> {
        if is_repository_root(&self.folder).map_err(semio_os_vcs::VcsError::Backbone)? {
            return Err(semio_os_vcs::VcsError::Backbone(format!("refusing to write {} at the repository root", self.event_path().display())));
        }
        Ok(())
    }
    pub fn append(&self, event: &FolderEvent) -> Result<(), semio_os_vcs::VcsError> {
        self.append_checked(event, None, None).map(|_| ())
    }
    /// 🧵️ The logical records of a raw log: each appended tail is joined onto the history log of the full record it follows, so no reader sees an append record.
    fn resolved(events: Vec<FolderEvent>) -> Result<Vec<FolderEvent>, semio_os_vcs::VcsError> {
        let mut records: Vec<(FolderEvent, Vec<u8>)> = Vec::with_capacity(events.len());
        for event in events {
            if event.kind != DOCUMENT_APPEND_EVENT {
                records.push((event, Vec::new()));
                continue;
            }
            let (base, tail) = records.iter_mut().rev().find(|(base, _)| matches!(base.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT) && base.key == event.key).ok_or_else(|| semio_os_vcs::VcsError::Backbone(format!("folder log appends to {}, which it does not hold", event.key)))?;
            base.updated_at_ms = event.updated_at_ms;
            tail.extend_from_slice(&event.primary);
        }
        records.into_iter().map(|(mut record, tail)| {
            if tail.is_empty() { return Ok(record) }
            if record.kind == DOCUMENT_PUT_EVENT {
                record.secondary.extend_from_slice(&tail);
                return Ok(record);
            }
            let mut carrier = Self::carrier(&record.primary)?;
            carrier.parent_spr.extend_from_slice(&tail);
            record.primary = semio_os_spr::encode_document_archive_bytes(&carrier).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
            Ok(record)
        }).collect()
    }
    fn carrier(bytes: &[u8]) -> Result<semio_os_spr::DocumentArchivePack, semio_os_vcs::VcsError> {
        semio_framework_async::block_on(semio_os_spr::decode_document_archive_bytes(bytes)).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))
    }
    /// 🧮️ Whether two history logs hold the same history, whatever their bytes: an appended log and a freshly printed one differ only in layout.
    fn same_history(stored: &[u8], expected: &[u8]) -> bool {
        stored == expected || semio_framework_async::block_on(semio_os_spr::history_tail(stored, expected)).is_ok_and(|tail| tail.is_some_and(|tail| tail.is_empty()))
    }
    fn holds(prior: &FolderEvent, pack: &[u8], spr: &[u8], archive: Option<&[u8]>) -> Result<bool, semio_os_vcs::VcsError> {
        let (stored_pack, stored_spr) = Self::event_pair(prior)?;
        if stored_pack != pack || !Self::same_history(&stored_spr, spr) { return Ok(false) }
        match archive {
            None => Ok(prior.kind == DOCUMENT_PUT_EVENT),
            Some(expected) if prior.kind == DOCUMENT_ARCHIVE_PUT_EVENT => Ok(prior.primary == expected || Self::carrier(&prior.primary)?.members == Self::carrier(expected)?.members),
            Some(_) => Ok(false),
        }
    }
    /// ➕️ The append record that turns `prior` into `next`: only when the schema, the pack and every member stay and the history only grew. `None` asks for a full record.
    fn appended(prior: &FolderEvent, next: &FolderEvent) -> Result<Option<FolderEvent>, semio_os_vcs::VcsError> {
        if prior.kind != next.kind || prior.metadata != next.metadata { return Ok(None) }
        if prior.kind == DOCUMENT_ARCHIVE_PUT_EVENT && Self::carrier(&prior.primary)?.members != Self::carrier(&next.primary)?.members { return Ok(None) }
        let ((stored_pack, stored_spr), (pack, spr)) = (Self::event_pair(prior)?, Self::event_pair(next)?);
        if stored_pack != pack { return Ok(None) }
        let Ok(Some(tail)) = semio_framework_async::block_on(semio_os_spr::history_tail(&stored_spr, &spr)) else { return Ok(None) };
        Ok(Some(FolderEvent { kind: DOCUMENT_APPEND_EVENT, updated_at_ms: next.updated_at_ms, key: next.key.clone(), metadata: next.metadata.clone(), primary: tail, secondary: Vec::new() }))
    }
    /// 🗜️ Writes the newest document as one full record when appended records follow its last one, for the readers that lend one record's bytes.
    pub fn fold(&self, document_id: &str) -> Result<(), semio_os_vcs::VcsError> {
        let _guard = self.writer.lock().map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        let last_is_append = |raw: &[FolderEvent]| raw.iter().rev().find(|event| event.key == document_id && !matches!(event.kind, BLOB_PUT_EVENT | BLOB_DELETE_EVENT)).is_some_and(|event| event.kind == DOCUMENT_APPEND_EVENT);
        if !last_is_append(&self.raw_events_unlocked()?) { return Ok(()) }
        let mut file = compaction::lock_current(&self.event_path()).map_err(|error| semio_os_vcs::VcsError::Backbone(format!("folder event writer busy: {error}")))?;
        let raw = Self::events_from(&mut file)?;
        if !last_is_append(&raw) { return Ok(()) }
        match Self::resolved(raw)?.into_iter().rev().find(|event| event.key == document_id && matches!(event.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT)) {
            Some(event) => self.commit_record(file, &event, false, std::fs::File::sync_data),
            None => Ok(()),
        }
    }
    fn append_checked(&self, event: &FolderEvent, expected: Option<Option<(&[u8], &[u8])>>, archive: Option<&[u8]>) -> Result<Option<FolderEvent>, semio_os_vcs::VcsError> {
        self.append_checked_with_sync(event, expected, archive, false, std::fs::File::sync_data)
    }
    fn append_checked_with_sync(&self, event: &FolderEvent, expected: Option<Option<(&[u8], &[u8])>>, archive: Option<&[u8]>, append_only: bool, sync: impl Fn(&std::fs::File) -> std::io::Result<()>) -> Result<Option<FolderEvent>, semio_os_vcs::VcsError> {
        self.append_checked_authorized(event, expected, archive, append_only, sync, || true)
    }

    fn append_checked_authorized(&self, event: &FolderEvent, expected: Option<Option<(&[u8], &[u8])>>, archive: Option<&[u8]>, append_only: bool, sync: impl Fn(&std::fs::File) -> std::io::Result<()>, authorize: impl FnOnce() -> bool) -> Result<Option<FolderEvent>, semio_os_vcs::VcsError> {
        self.refuse_repository_root()?;
        let mut event = event.clone();
        let _guard = self.writer.lock().map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        let semio_dir = self.folder.join(".semio");
        let created = !semio_dir.exists();
        std::fs::create_dir_all(&semio_dir).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        let mut file = compaction::lock_current(&self.event_path()).map_err(|error| semio_os_vcs::VcsError::Backbone(format!("folder event writer busy: {error}")))?;
        let current = if expected.is_some() || append_only { Self::resolved(Self::events_from(&mut file)?)?.into_iter().rev().find(|prior| matches!(prior.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT) && prior.key == event.key) } else { None };
        if let Some(expected) = expected {
            let matches = match (current.as_ref(), expected) {
                (None, None) => true,
                (Some(prior), Some((pack, spr))) if prior.metadata == event.metadata => Self::holds(prior, pack, spr, archive)?,
                _ => false,
            };
            if !matches { return Ok(None); }
            if let Some(prior) = current.as_ref().filter(|prior| prior.kind == DOCUMENT_ARCHIVE_PUT_EVENT) {
                let mut carrier = Self::carrier(&prior.primary)?;
                carrier.parent_pack = event.primary; carrier.parent_spr = event.secondary;
                event.primary = semio_os_spr::encode_document_archive_bytes(&carrier).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
                event.secondary = Vec::new(); event.kind = DOCUMENT_ARCHIVE_PUT_EVENT;
            }
        }
        let appended = match current.as_ref().filter(|_| append_only) { Some(prior) => Self::appended(prior, &event)?, None => None };
        if !authorize() { return Ok(None); }
        let Some((prior, record)) = current.zip(appended) else {
            self.commit_record(file, &event, created, sync)?;
            return Ok(Some(event));
        };
        let empty = record.primary.is_empty();
        if !empty { self.commit_record(file, &record, created, sync)?; }
        else { drop(file); }
        let next = Self::event_pair(&event)?.1;
        if matches!(semio_framework_async::block_on(semio_os_spr::history_head(&next)), Ok(semio_os_spr::HistoryHead::Current { .. })) {
            let (storage, document) = (self.clone(), event.key.clone());
            std::thread::spawn(move || storage.append_history_head(&document, &next));
        }
        Ok(Self::resolved(if empty { vec![prior] } else { vec![prior, record] })?.pop())
    }
    /// 🧱️ One record as the log holds it: magic, length, checksum, payload.
    fn frame(payload: &[u8]) -> Vec<u8> {
        let mut record = Vec::with_capacity(payload.len() + 24);
        record.extend_from_slice(FOLDER_EVENT_MAGIC);
        record.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        record.extend_from_slice(&Self::checksum(payload).to_le_bytes());
        record.extend_from_slice(payload);
        record
    }
    /// 📇️ Appends the head `next` is sealed with onto the stored history, when the stored log holds `next`'s whole history and its own head covers
    /// less. A save never waits for it: it follows an acknowledged append, and a lost or refused one only makes the next open replay more.
    pub fn append_history_head(&self, document_id: &str, next: &[u8]) -> Result<bool, semio_os_vcs::VcsError> {
        let backbone = |error: String| semio_os_vcs::VcsError::Backbone(error);
        let _guard = self.writer.lock().map_err(|error| backbone(error.to_string()))?;
        let mut file = compaction::lock_current(&self.event_path()).map_err(|error| backbone(format!("folder event writer busy: {error}")))?;
        let current = Self::resolved(Self::events_from(&mut file)?)?.into_iter().rev().find(|event| matches!(event.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT) && event.key == document_id);
        let Some(current) = current else { return Ok(false) };
        let (_, stored) = Self::event_pair(&current)?;
        if !semio_framework_async::block_on(semio_os_spr::history_tail(next, &stored)).is_ok_and(|extension| extension.is_some()) { return Ok(false) }
        let Some(tail) = semio_framework_async::block_on(semio_os_spr::history_head_tail(&stored, next)).map_err(|error| backbone(error.to_string()))? else { return Ok(false) };
        self.commit_record(file, &FolderEvent { kind: DOCUMENT_APPEND_EVENT, updated_at_ms: current.updated_at_ms, key: current.key, metadata: current.metadata, primary: tail, secondary: Vec::new() }, false, std::fs::File::sync_data)?;
        Ok(true)
    }
    /// 📇️ Appends the head `state` of the first `edits` edits and `transitions` transitions, read from the guest after a save, while the stored log
    /// is still due one.
    pub fn append_history_head_state(&self, document_id: &str, state: &[u8], edits: u64, transitions: u64) -> Result<bool, semio_os_vcs::VcsError> {
        let backbone = |error: String| semio_os_vcs::VcsError::Backbone(error);
        let _guard = self.writer.lock().map_err(|error| backbone(error.to_string()))?;
        let mut file = compaction::lock_current(&self.event_path()).map_err(|error| backbone(format!("folder event writer busy: {error}")))?;
        let current = Self::resolved(Self::events_from(&mut file)?)?.into_iter().rev().find(|event| matches!(event.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT) && event.key == document_id);
        let Some(current) = current else { return Ok(false) };
        let (_, stored) = Self::event_pair(&current)?;
        if semio_framework_async::block_on(semio_os_spr::history_head_due(&stored)).map_err(|error| backbone(error.to_string()))?.is_none() { return Ok(false) }
        let Some(tail) = semio_framework_async::block_on(semio_os_spr::history_head_record(&stored, state, edits, transitions)).map_err(|error| backbone(error.to_string()))? else { return Ok(false) };
        self.commit_record(file, &FolderEvent { kind: DOCUMENT_APPEND_EVENT, updated_at_ms: current.updated_at_ms, key: current.key, metadata: current.metadata, primary: tail, secondary: Vec::new() }, false, std::fs::File::sync_data)?;
        Ok(true)
    }
    /// 🖊️ Appends one record to the locked log after cutting a torn tail, makes it durable and compacts; a failed write leaves the log as it was.
    fn commit_record(&self, mut file: std::fs::File, event: &FolderEvent, created: bool, sync: impl Fn(&std::fs::File) -> std::io::Result<()>) -> Result<(), semio_os_vcs::VcsError> {
        use std::io::{Seek, Write};
        let semio_dir = self.folder.join(".semio");
        let payload = Self::encode_event(event)?;
        if payload.len() as u64 > MAX_FOLDER_EVENT_BYTES { return Err(semio_os_vcs::VcsError::Backbone("folder event exceeds the 16 GiB record boundary".into())); }
        let (valid, torn) = Self::scan_tail(&mut file)?;
        if torn > 0 {
            file.set_len(valid).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        }
        file.seek(std::io::SeekFrom::Start(valid)).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        let record = Self::frame(&payload);
        let written = (|| {
            file.write_all(&record).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
            sync(&file).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
            if created { Self::sync_directory(&semio_dir)?; Self::sync_directory(&self.folder)?; }
            Ok::<_, semio_os_vcs::VcsError>(())
        })();
        if let Err(error) = written {
            if let Err(rollback) = file.set_len(valid).and_then(|()| sync(&file)) { return Err(semio_os_vcs::VcsError::Backbone(format!("folder durability uncertain: {error}; rollback failed: {rollback}"))); }
            return Err(error);
        }
        let _ = compaction::compact(file, &self.event_path());
        Ok(())
    }
    #[cfg(unix)]
    pub(crate) fn sync_directory(path: &std::path::Path) -> Result<(), semio_os_vcs::VcsError> {
        std::fs::File::open(path).and_then(|directory| directory.sync_all()).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))
    }
    #[cfg(not(unix))]
    fn sync_directory(_path: &std::path::Path) -> Result<(), semio_os_vcs::VcsError> {
        Ok(())
    }
    /// 🩹️ Walks the record headers without reading payloads and returns `(valid_len, torn_bytes)`: the byte length of the complete records and the length of an incomplete or unverifiable final record. Only the last record's checksum is verified; corruption inside the log is an error.
    fn scan_tail(file: &mut std::fs::File) -> Result<(u64, u64), semio_os_vcs::VcsError> {
        use std::io::{Read, Seek, SeekFrom};
        let backbone = |error: std::io::Error| semio_os_vcs::VcsError::Backbone(error.to_string());
        let total = file.metadata().map_err(backbone)?.len();
        let mut cursor = 0u64;
        let mut last: Option<(u64, u64, u64)> = None;
        while cursor < total {
            let remaining = total - cursor;
            file.seek(SeekFrom::Start(cursor)).map_err(backbone)?;
            let mut header = [0u8; 24];
            let available = usize::try_from(remaining.min(24)).unwrap_or(24);
            file.read_exact(&mut header[..available]).map_err(backbone)?;
            if available >= 8 && &header[..8] != FOLDER_EVENT_MAGIC {
                return Err(semio_os_vcs::VcsError::Backbone("invalid folder event magic".into()));
            }
            if available < 24 {
                return Ok((cursor, remaining));
            }
            let len = u64::from_le_bytes(header[8..16].try_into().unwrap());
            if len > MAX_FOLDER_EVENT_BYTES {
                return Err(semio_os_vcs::VcsError::Backbone(format!("folder event length {len} exceeds the record boundary")));
            }
            if remaining - 24 < len {
                return Ok((cursor, remaining));
            }
            last = Some((cursor, len, u64::from_le_bytes(header[16..24].try_into().unwrap())));
            cursor += 24 + len;
        }
        if let Some((start, len, expected)) = last {
            file.seek(SeekFrom::Start(start + 24)).map_err(backbone)?;
            let mut payload = vec![0u8; usize::try_from(len).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?];
            file.read_exact(&mut payload).map_err(backbone)?;
            if Self::checksum(&payload) != expected {
                return Ok((start, total - start));
            }
        }
        Ok((cursor, 0))
    }
    /// 🩹️ The byte length of an incomplete or unverifiable final record that the next append truncates; `0` for an intact log.
    pub fn torn_tail_bytes(&self) -> Result<u64, semio_os_vcs::VcsError> {
        let _guard = self.writer.lock().map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        match std::fs::File::open(self.event_path()) {
            Ok(mut file) => Self::scan_tail(&mut file).map(|(_, torn)| torn),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
            Err(error) => Err(semio_os_vcs::VcsError::Backbone(error.to_string())),
        }
    }
    pub fn events(&self) -> Result<Vec<FolderEvent>, semio_os_vcs::VcsError> {
        let _guard = self.writer.lock().map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        self.events_unlocked()
    }
    fn events_unlocked(&self) -> Result<Vec<FolderEvent>, semio_os_vcs::VcsError> {
        Self::resolved(self.raw_events_unlocked()?)
    }
    fn raw_events_unlocked(&self) -> Result<Vec<FolderEvent>, semio_os_vcs::VcsError> {
        let mut file = match std::fs::File::open(self.event_path()) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(semio_os_vcs::VcsError::Backbone(error.to_string())),
        };
        file.try_lock_shared().map_err(|error| semio_os_vcs::VcsError::Backbone(format!("folder event reader busy: {error}")))?;
        Self::events_from(&mut file)
    }
    fn events_from(file: &mut std::fs::File) -> Result<Vec<FolderEvent>, semio_os_vcs::VcsError> {
        use std::io::{Read, Seek};
        file.rewind().map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        let mut events = Vec::new();
        loop {
            let mut magic = [0; 8];
            match file.read_exact(&mut magic) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(error) => return Err(semio_os_vcs::VcsError::Backbone(error.to_string())),
            }
            if &magic != FOLDER_EVENT_MAGIC {
                return Err(semio_os_vcs::VcsError::Backbone("invalid folder event magic".into()));
            }
            let mut header = [0; 16];
            match file.read_exact(&mut header) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(error) => return Err(semio_os_vcs::VcsError::Backbone(error.to_string())),
            }
            let len = u64::from_le_bytes(header[..8].try_into().unwrap());
            if len > MAX_FOLDER_EVENT_BYTES {
                return Err(semio_os_vcs::VcsError::Backbone(format!("folder event length {len} exceeds the record boundary")));
            }
            let expected_checksum = u64::from_le_bytes(header[8..].try_into().unwrap());
            let mut payload = vec![0; usize::try_from(len).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?];
            match file.read_exact(&mut payload) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(error) => return Err(semio_os_vcs::VcsError::Backbone(error.to_string())),
            }
            if Self::checksum(&payload) != expected_checksum {
                let mut probe = [0u8; 1];
                if file.read(&mut probe).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))? == 0 {
                    break;
                }
                return Err(semio_os_vcs::VcsError::Backbone("folder event checksum mismatch".into()));
            }
            events.push(Self::decode_event(&payload)?);
        }
        Ok(events)
    }
    /// 📖️ Projects the latest stored document snapshot to its `(pack, spr)` pair.
    pub async fn read(&self, document_id: &str) -> Result<Option<(Vec<u8>, Vec<u8>)>, semio_os_vcs::VcsError> {
        Ok(self.read_snapshot(document_id).await?.map(|(pack, spr, _)| (pack, spr)))
    }

    pub async fn read_snapshot(&self, document_id: &str) -> Result<Option<(Vec<u8>, Vec<u8>, Option<Vec<u8>>)>, semio_os_vcs::VcsError> {
        self.latest_document_event(document_id)?.map(|event| {
            let (pack, spr) = Self::event_pair(&event)?;
            Ok((pack, spr, (event.kind == DOCUMENT_ARCHIVE_PUT_EVENT).then_some(event.primary)))
        }).transpose()
    }
    fn latest_document_event(&self, document_id: &str) -> Result<Option<FolderEvent>, semio_os_vcs::VcsError> {
        Ok(self.events()?.into_iter().rev().find(|event| matches!(event.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT) && event.key == document_id))
    }
    fn event_pair(event: &FolderEvent) -> Result<(Vec<u8>, Vec<u8>), semio_os_vcs::VcsError> {
        if event.kind == DOCUMENT_PUT_EVENT { return Ok((event.primary.clone(), event.secondary.clone())); }
        let archive = semio_framework_async::block_on(semio_os_spr::decode_document_archive_bytes(&event.primary)).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        Ok((archive.parent_pack, archive.parent_spr))
    }

    /// ✍️ Appends an indivisible document snapshot event.
    pub async fn write(&self, document_id: &str, schema: &str, pack: &[u8], spr: &[u8]) -> Result<(), semio_os_vcs::VcsError> {
        self.append(&FolderEvent { kind: DOCUMENT_PUT_EVENT, updated_at_ms: now_ms().await, key: document_id.into(), metadata: schema.into(), primary: pack.into(), secondary: spr.into() })
    }
    /// 🔒️ Appends the owner pair only while its exact persisted baseline remains current.
    pub async fn write_if_current(&self, document_id: &str, schema: &str, expected: Option<(&[u8], &[u8])>, pack: &[u8], spr: &[u8]) -> Result<bool, semio_os_vcs::VcsError> {
        self.append_checked(&FolderEvent { kind: DOCUMENT_PUT_EVENT, updated_at_ms: now_ms().await, key: document_id.into(), metadata: schema.into(), primary: pack.into(), secondary: spr.into() }, Some(expected), None).map(|event| event.is_some())
    }
    /// 🗃️ Returns the exact recursive archive held by the current document event.
    pub async fn read_archive(&self, document_id: &str) -> Result<Option<Vec<u8>>, semio_os_vcs::VcsError> {
        Ok(self.latest_document_event(document_id)?.filter(|event| event.kind == DOCUMENT_ARCHIVE_PUT_EVENT).map(|event| event.primary))
    }

    /// 🔍 Verifies the current durable archive in bounded reads under the folder's shared lock.
    pub fn archive_matches(
        &self, document_id: &str, expected: &[u8], cancelled: impl Fn() -> bool,
    ) -> Result<bool, semio_os_vcs::VcsError> {
        self.fold(document_id)?;
        let _guard = self.writer.lock().map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        let mut file = match std::fs::File::open(self.event_path()) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(semio_os_vcs::VcsError::Backbone(error.to_string())),
        };
        file.try_lock_shared().map_err(|error| semio_os_vcs::VcsError::Backbone(format!("folder event reader busy: {error}")))?;
        let length = file.metadata().map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?.len();
        archive_readback::archive_matches(&mut file, length, document_id, expected, cancelled)
            .map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))
    }

    /// 🪪️ Updates an exact pair/archive baseline while retaining every recursive member.
    pub async fn write_snapshot_if_current(&self, document_id: &str, schema: &str, expected: (&[u8], &[u8]), archive: Option<&[u8]>, pack: &[u8], spr: &[u8]) -> Result<Option<Option<Vec<u8>>>, semio_os_vcs::VcsError> {
        Self::refuse_dropped_history(expected.1, spr).await?;
        self.append_checked_with_sync(&FolderEvent { kind: DOCUMENT_PUT_EVENT, updated_at_ms: now_ms().await, key: document_id.into(), metadata: schema.into(), primary: pack.into(), secondary: spr.into() }, Some(Some(expected)), archive, true, std::fs::File::sync_data).map(|event| event.map(|event| (event.kind == DOCUMENT_ARCHIVE_PUT_EVENT).then_some(event.primary)))
    }
    /// 🧷️ A conditional save never drops history: every edit and transition of the stored log stays in the saved one. Bytes that hold no history log constrain nothing.
    async fn refuse_dropped_history(stored: &[u8], next: &[u8]) -> Result<(), semio_os_vcs::VcsError> {
        if stored == next { return Ok(()) }
        let Ok(held) = semio_os_store_sync::spr_op_ids(stored).await else { return Ok(()) };
        if held.is_empty() { return Ok(()) }
        let saved = semio_os_store_sync::spr_op_ids(next).await.unwrap_or_default();
        let dropped = held.difference(&saved).count();
        if dropped == 0 { return Ok(()) }
        Err(semio_os_vcs::VcsError::Backbone(format!("document.history-shortened: the save would drop {dropped} of {} stored history entries, nothing was written / Das Speichern würde {dropped} von {} gespeicherten Verlaufseinträgen verwerfen, es wurde nichts geschrieben", held.len(), held.len())))
    }
    /// 🗃️ Appends one indivisible recursive-document archive event.
    pub async fn write_archive(&self, document_id: &str, schema: &str, archive: &[u8]) -> Result<(), semio_os_vcs::VcsError> {
        self.append_archive(document_id, schema, archive, false).await.map(|_| ())
    }
    /// ➕️ Saves `archive` as an appended record when only its parent history grew, and as a full record otherwise; answers the archive the log
    /// now reads, which is what a later read is compared with.
    pub async fn append_archive_history(&self, document_id: &str, schema: &str, archive: &[u8]) -> Result<Vec<u8>, semio_os_vcs::VcsError> {
        let next = semio_os_spr::decode_document_archive_bytes(archive).await.map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?.parent_spr;
        let stored = self.append_checked_with_sync(&FolderEvent { kind: DOCUMENT_ARCHIVE_PUT_EVENT, updated_at_ms: now_ms().await, key: document_id.into(), metadata: schema.into(), primary: archive.into(), secondary: Vec::new() }, None, None, true, std::fs::File::sync_data)?.map_or_else(|| archive.into(), |stored| stored.primary);
        if !matches!(semio_os_spr::history_head(&next).await, Ok(semio_os_spr::HistoryHead::Current { .. })) { return Ok(stored) }
        self.append_history_head(document_id, &next)?;
        Ok(self.read_archive(document_id).await?.unwrap_or(stored))
    }
    /// 🆕️ Appends the first archive only if the document has no persisted snapshot.
    pub async fn create_archive_if_absent(&self, document_id: &str, schema: &str, archive: &[u8]) -> Result<bool, semio_os_vcs::VcsError> {
        self.append_archive(document_id, schema, archive, true).await
    }
    /// 🛑️ Appends a missing archive only when the caller still authorizes publication under the writer lock.
    ///
    /// `None` records a refused publication. `Some(false)` means the document already existed.
    pub async fn create_archive_if_absent_when(&self, document_id: &str, schema: &str, archive: &[u8], authorize: impl FnOnce() -> bool) -> Result<Option<bool>, semio_os_vcs::VcsError> {
        let event = Self::prepare_archive_event(document_id, schema, archive).await?;
        let mut allowed = true;
        let appended = self.append_checked_authorized(&event, Some(None), None, false, std::fs::File::sync_data, || {
            allowed = authorize();
            allowed
        })?;
        Ok(allowed.then_some(appended.is_some()))
    }

    async fn append_archive(&self, document_id: &str, schema: &str, archive: &[u8], require_absent: bool) -> Result<bool, semio_os_vcs::VcsError> {
        let event = Self::prepare_archive_event(document_id, schema, archive).await?;
        self.append_checked(&event, require_absent.then_some(None), None).map(|event| event.is_some())
    }

    async fn prepare_archive_event(document_id: &str, schema: &str, archive: &[u8]) -> Result<FolderEvent, semio_os_vcs::VcsError> {
        semio_os_spr::decode_document_archive_bytes(archive).await.map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        Ok(FolderEvent { kind: DOCUMENT_ARCHIVE_PUT_EVENT, updated_at_ms: now_ms().await, key: document_id.into(), metadata: schema.into(), primary: archive.into(), secondary: Vec::new() })
    }
    /// 📇️ Lists latest document events in newest-write-first order.
    pub async fn document_ids(&self) -> Result<Vec<String>, semio_os_vcs::VcsError> {
        let mut latest = std::collections::HashMap::<String, u64>::new();
        for event in self.events()? {
            if matches!(event.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT) {
                latest.insert(event.key, event.updated_at_ms);
            }
        }
        let mut ids = latest.into_iter().collect::<Vec<_>>();
        ids.sort_by(|(left_id, left_time), (right_id, right_time)| right_time.cmp(left_time).then_with(|| left_id.cmp(right_id)));
        Ok(ids.into_iter().map(|(id, _)| id).collect())
    }
}
/// 🗃️ Textual persistence for one folder of documents: `<id>.<ext>` holds the DSL text (initial See [design notes](README.md).
#[cfg(not(target_arch = "wasm32"))]
pub struct FolderTextStorage {
    folder: std::path::PathBuf,
    writer: std::sync::Arc<std::sync::Mutex<()>>,
}
#[cfg(not(target_arch = "wasm32"))]
impl FolderTextStorage {
    pub async fn new(folder: std::path::PathBuf) -> Self {
        let writer = folder_writer(&folder);
        Self { folder, writer }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, ()>, semio_os_vcs::VcsError> {
        self.writer.lock().map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))
    }

    async fn dsl_path(&self, document_id: &str, envelope_id: &str) -> std::path::PathBuf {
        self.folder.join(semio_os_semio::semio_filename(document_id, envelope_id, semio_os_semio::Component::Dsl))
    }

    async fn ops_path(&self, document_id: &str, envelope_id: &str) -> std::path::PathBuf {
        self.folder.join(semio_os_semio::semio_filename(document_id, envelope_id, semio_os_semio::Component::Op))
    }
    /// 🏷️ Path of the authoritative binary pack file.
    pub async fn pack_path(&self, document_id: &str, envelope_id: &str) -> std::path::PathBuf {
        self.folder.join(semio_os_semio::semio_filename(document_id, envelope_id, semio_os_semio::Component::Pack))
    }
    /// 🏷️ Path of the authoritative binary op-log file.
    pub async fn spr_path(&self, document_id: &str, envelope_id: &str) -> std::path::PathBuf {
        self.folder.join(semio_os_semio::semio_filename(document_id, envelope_id, semio_os_semio::Component::Spr))
    }
    /// 🗃️ Path of the authoritative recursive-document archive.
    pub async fn archive_path(&self, document_id: &str, envelope_id: &str) -> std::path::PathBuf {
        self.folder.join(format!("{document_id}.{envelope_id}.archive.semio"))
    }
    /// 🗃️ Reads one exact recursive-document archive, or `None` when none was persisted.
    pub async fn read_archive(&self, document_id: &str, envelope_id: &str) -> Result<Option<Vec<u8>>, semio_os_vcs::VcsError> {
        let bytes = match std::fs::read(self.archive_path(document_id, envelope_id).await) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(semio_os_vcs::VcsError::Backbone(error.to_string())),
        };
        Ok(Some(bytes))
    }
    /// 🗃️ Publishes derived root mirrors before atomically replacing archive authority.
    pub async fn write_archive(&self, document_id: &str, envelope_id: &str, archive: &[u8], files: &ArtifactPackFiles, dsl_mirror: &str) -> Result<(), semio_os_vcs::VcsError> {
        semio_os_spr::decode_document_archive_bytes(archive).await.map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        let paths = self.pack_targets(document_id, envelope_id).await;
        let archive_path = self.archive_path(document_id, envelope_id).await;
        let _guard = self.lock()?;
        std::fs::create_dir_all(&self.folder).map_err(|error| semio_os_vcs::VcsError::Backbone(error.to_string()))?;
        Self::write_pack_files(&paths, files, dsl_mirror)?;
        atomic_replace(&archive_path, archive)
    }
    /// 📖️ Reads both files for `document_id`, or `None` if the DSL file does not exist yet.
    pub async fn read(&self, document_id: &str, envelope_id: &str) -> Result<Option<ArtifactTextFiles>, semio_os_vcs::VcsError> {
        let dsl = match std::fs::read_to_string(self.dsl_path(document_id, envelope_id).await) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(semio_os_vcs::VcsError::Backbone(err.to_string())),
        };
        let ops = match std::fs::read_to_string(self.ops_path(document_id, envelope_id).await) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(err) => return Err(semio_os_vcs::VcsError::Backbone(err.to_string())),
        };
        Ok(Some(ArtifactTextFiles { dsl, ops }))
    }
    /// ✍️ Overwrites both files wholesale — the structural-command cold path (undo/redo/
    /// checkpoint/alternative).
    pub async fn write(&self, document_id: &str, envelope_id: &str, files: &ArtifactTextFiles) -> Result<(), semio_os_vcs::VcsError> {
        let (dsl, ops) = (self.dsl_path(document_id, envelope_id).await, self.ops_path(document_id, envelope_id).await);
        let _guard = self.lock()?;
        std::fs::create_dir_all(&self.folder).map_err(|e| semio_os_vcs::VcsError::Backbone(e.to_string()))?;
        atomic_replace(&dsl, files.dsl.as_bytes())?;
        atomic_replace(&ops, files.ops.as_bytes())
    }

    /// 📖️ pack+spr-first read: reads the AUTHORITATIVE pair for `document_id`, or `None` if
    /// the `.pack` file itself doesn't exist (unlike `read`, the DSL mirror's existence alone
    /// doesn't count — pack+spr are authoritative per the disk-layout LAW, the DSL file is
    /// import-only). A present `.pack` with a missing `.spr` is a hard error — no legacy: they are
    /// always written together (see `write_pack`), so a missing `.spr` means corruption or a
    /// manual edit, never a valid state to silently recover from.
    pub async fn read_pack(&self, document_id: &str, envelope_id: &str) -> Result<Option<ArtifactPackFiles>, semio_os_vcs::VcsError> {
        let pack = match std::fs::read(self.pack_path(document_id, envelope_id).await) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(semio_os_vcs::VcsError::Backbone(err.to_string())),
        };
        let spr = std::fs::read(self.spr_path(document_id, envelope_id).await).map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                semio_os_vcs::VcsError::Backbone(format!("{document_id} pack.semio exists but spr.semio is missing for envelope {envelope_id}"))
            } else {
                semio_os_vcs::VcsError::Backbone(err.to_string())
            }
        })?;
        let ops = match std::fs::read_to_string(self.ops_path(document_id, envelope_id).await) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(err) => return Err(semio_os_vcs::VcsError::Backbone(err.to_string())),
        };
        Ok(Some(ArtifactPackFiles { pack, spr, ops }))
    }

    /// ✍️ Overwrites all four files: the AUTHORITATIVE `.pack` + `.spr` pair, the shared
    /// `.ops` text mirror, and the always-written DSL mirror `dsl_mirror` (`print_dsl` on the
    /// initial snapshot) — the pack-aware sibling of `write`.
    pub async fn write_pack(&self, document_id: &str, envelope_id: &str, files: &ArtifactPackFiles, dsl_mirror: &str) -> Result<(), semio_os_vcs::VcsError> {
        let paths = self.pack_targets(document_id, envelope_id).await;
        let _guard = self.lock()?;
        std::fs::create_dir_all(&self.folder).map_err(|e| semio_os_vcs::VcsError::Backbone(e.to_string()))?;
        Self::write_pack_files(&paths, files, dsl_mirror)
    }

    async fn pack_targets(&self, document_id: &str, envelope_id: &str) -> [std::path::PathBuf; 4] {
        [self.pack_path(document_id, envelope_id).await, self.spr_path(document_id, envelope_id).await, self.ops_path(document_id, envelope_id).await, self.dsl_path(document_id, envelope_id).await]
    }

    fn write_pack_files(paths: &[std::path::PathBuf; 4], files: &ArtifactPackFiles, dsl_mirror: &str) -> Result<(), semio_os_vcs::VcsError> {
        atomic_replace(&paths[0], &files.pack)?;
        atomic_replace(&paths[1], &files.spr)?;
        atomic_replace(&paths[2], files.ops.as_bytes())?;
        atomic_replace(&paths[3], dsl_mirror.as_bytes())
    }
    /// ➕️ Appends already-printed op-log lines (one complete {@link print_edit_lines} unit:
    /// edit + inverse + metadata) to the `.ops` file without rewriting it — O(new edit).
    pub async fn append_ops(&self, document_id: &str, envelope_id: &str, lines: &str) -> Result<(), semio_os_vcs::VcsError> {
        use std::io::{Read, Seek, SeekFrom, Write};
        let backbone = |error: std::io::Error| semio_os_vcs::VcsError::Backbone(error.to_string());
        let ops = self.ops_path(document_id, envelope_id).await;
        let _guard = self.lock()?;
        std::fs::create_dir_all(&self.folder).map_err(backbone)?;
        let mut file = std::fs::OpenOptions::new().create(true).read(true).write(true).open(ops).map_err(backbone)?;
        let mut existing = Vec::new();
        file.read_to_end(&mut existing).map_err(backbone)?;
        let complete = existing.iter().rposition(|byte| *byte == b'\n').map_or(0, |index| index + 1);
        if complete < existing.len() {
            file.set_len(complete as u64).map_err(backbone)?;
        }
        file.seek(SeekFrom::Start(complete as u64)).map_err(backbone)?;
        file.write_all(lines.as_bytes()).map_err(backbone)?;
        file.sync_data().map_err(backbone)
    }
    /// 📇️ Lists every stored document id (by DSL `.semio` file stem) for a given envelope id.
    pub async fn document_ids(&self, envelope_id: &str) -> Result<Vec<String>, semio_os_vcs::VcsError> {
        let suffix = format!(".{envelope_id}.dsl.semio");
        let entries = match std::fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(semio_os_vcs::VcsError::Backbone(err.to_string())),
        };
        let mut ids = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| semio_os_vcs::VcsError::Backbone(e.to_string()))?;
            if let Some(name) = entry.file_name().to_str() {
                if let Some(id) = name.strip_suffix(&suffix) {
                    ids.push(id.to_string());
                }
            }
        }
        Ok(ids)
    }
}

/// 🗄️ Content-addressed blob events in [`FolderEventLogStorage`].
#[cfg(not(target_arch = "wasm32"))]
impl semio_os_store_space_member::lifted_store::BlobStore for FolderEventLogStorage {
    async fn put(&self, bytes: &[u8], media_type: &str) -> Result<semio_os_store_blob_identity::BlobRef, semio_os_vcs::VcsError> {
        let hash = semio_framework_hash::hash_bytes(bytes);
        self.append(&FolderEvent { kind: BLOB_PUT_EVENT, updated_at_ms: now_ms().await, key: hash.clone(), metadata: media_type.into(), primary: bytes.into(), secondary: Vec::new() })?;
        Ok(semio_os_store_blob_identity::BlobRef { hash, size: bytes.len() as u64, media_type: media_type.into() })
    }

    async fn get(&self, hash: &str) -> Result<Option<Vec<u8>>, semio_os_vcs::VcsError> {
        for event in self.events()?.into_iter().rev() {
            if event.key == hash {
                return match event.kind {
                    BLOB_PUT_EVENT => Ok(Some(event.primary)),
                    BLOB_DELETE_EVENT => Ok(None),
                    _ => continue,
                };
            }
        }
        Ok(None)
    }

    async fn has(&self, hash: &str) -> Result<bool, semio_os_vcs::VcsError> {
        Ok(self.get(hash).await?.is_some())
    }

    async fn delete(&self, hash: &str) -> Result<(), semio_os_vcs::VcsError> {
        self.append(&FolderEvent { kind: BLOB_DELETE_EVENT, updated_at_ms: now_ms().await, key: hash.into(), metadata: String::new(), primary: Vec::new(), secondary: Vec::new() })
    }
}
//#endregion 🔖️Fixtures
#[cfg(test)]
#[path = "../../🧪️tests/💾️durability/🦀️.rs"]
mod folder_durability_tests;

//! 🧹️ One current file per folder event log: rewritten once superseded records outweigh the live ones.
use super::{BLOB_DELETE_EVENT, BLOB_PUT_EVENT, DOCUMENT_APPEND_EVENT, DOCUMENT_ARCHIVE_PUT_EVENT, DOCUMENT_PUT_EVENT, FOLDER_EVENT_MAGIC, FolderEventLogStorage};
use std::collections::HashMap;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// 🪙️ Superseded bytes a log always may hold, so small documents are not rewritten on every save.
pub const FOLDER_EVENT_COMPACTION_FLOOR_BYTES: u64 = 1_048_576;
const RECORD_HEADER_BYTES: u64 = 24;
const EVENT_KEY_OFFSET: u64 = 13;
const COPY_BYTES: u64 = 64 * 1024;

/// 🔐️ Opens and locks the file that is the log NOW: a writer that opened it before a compaction replaced it would otherwise append to an
/// unlinked file. A second handle that can still be locked names another file than the one held, so the lock is taken again.
pub(super) fn lock_current(path: &Path) -> Result<File, TryLockError> {
    loop {
        let file = OpenOptions::new().create(true).read(true).write(true).open(path).map_err(TryLockError::Error)?;
        file.try_lock()?;
        let current = OpenOptions::new().read(true).write(true).open(path).map_err(TryLockError::Error)?;
        match current.try_lock() {
            Ok(()) => continue,
            Err(TryLockError::WouldBlock) => return Ok(file),
            Err(error) => return Err(error),
        }
    }
}

/// 🧮️ The records of an intact log that a read still needs, `(start, length)` in file order: the newest snapshot of each document and the
/// records appended to it, and the newest put of each blob that was not deleted afterwards. One group per document or blob.
fn live_records(file: &mut File, total: u64) -> io::Result<Vec<Vec<(u64, u64, u8)>>> {
    let mut latest = HashMap::<(bool, Vec<u8>), Vec<(u64, u64, u8)>>::new();
    let mut cursor = 0;
    while cursor < total {
        let mut header = [0u8; (RECORD_HEADER_BYTES + EVENT_KEY_OFFSET) as usize];
        file.seek(SeekFrom::Start(cursor))?;
        file.read_exact(&mut header)?;
        if &header[..8] != FOLDER_EVENT_MAGIC {
            return Err(io::Error::new(ErrorKind::InvalidData, "invalid folder event magic"));
        }
        let length = u64::from_le_bytes(header[8..16].try_into().expect("eight header bytes"));
        let kind = header[RECORD_HEADER_BYTES as usize];
        let key_length = u64::from(u32::from_le_bytes(header[33..37].try_into().expect("four key length bytes")));
        let blob = match kind {
            DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT | DOCUMENT_APPEND_EVENT => false,
            BLOB_PUT_EVENT | BLOB_DELETE_EVENT => true,
            _ => return Err(io::Error::new(ErrorKind::InvalidData, "unknown folder event kind")),
        };
        let record = RECORD_HEADER_BYTES.checked_add(length).filter(|record| *record <= total - cursor).ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "folder event exceeds the log"))?;
        if key_length > length.saturating_sub(EVENT_KEY_OFFSET) {
            return Err(io::Error::new(ErrorKind::InvalidData, "folder event key exceeds the record"));
        }
        let mut key = vec![0; usize::try_from(key_length).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?];
        file.read_exact(&mut key)?;
        let records = latest.entry((blob, key)).or_default();
        if kind != DOCUMENT_APPEND_EVENT { records.clear(); }
        records.push((cursor, record, kind));
        cursor += record;
    }
    let mut live: Vec<Vec<(u64, u64, u8)>> = latest.into_values().filter(|records| records.last().is_some_and(|(_, _, kind)| *kind != BLOB_DELETE_EVENT)).collect();
    live.sort_unstable();
    Ok(live)
}

/// 📇️ The document group as one full record whose history holds only its current head, when its heads outweigh its edits; `None` keeps the
/// records as they are. The rewrite counts only with exactly the same history.
fn compacted_record(file: &mut File, records: &[(u64, u64, u8)]) -> io::Result<Option<Vec<u8>>> {
    let invalid = |error: String| io::Error::new(ErrorKind::InvalidData, error);
    let mut events = Vec::with_capacity(records.len());
    for &(start, length, _) in records {
        let mut payload = vec![0; usize::try_from(length - RECORD_HEADER_BYTES).map_err(|error| invalid(error.to_string()))?];
        file.seek(SeekFrom::Start(start + RECORD_HEADER_BYTES))?;
        file.read_exact(&mut payload)?;
        events.push(FolderEventLogStorage::decode_event(&payload).map_err(|error| invalid(error.to_string()))?);
    }
    let Some(mut event) = FolderEventLogStorage::resolved(events).map_err(|error| invalid(error.to_string()))?.pop() else { return Ok(None) };
    let (_, spr) = FolderEventLogStorage::event_pair(&event).map_err(|error| invalid(error.to_string()))?;
    let Ok(Some(compacted)) = semio_framework_async::block_on(semio_os_spr::compacted_history(&spr)) else { return Ok(None) };
    if !FolderEventLogStorage::same_history(&spr, &compacted) { return Ok(None) }
    if event.kind == DOCUMENT_PUT_EVENT {
        event.secondary = compacted;
    } else {
        let mut carrier = FolderEventLogStorage::carrier(&event.primary).map_err(|error| invalid(error.to_string()))?;
        carrier.parent_spr = compacted;
        event.primary = semio_os_spr::encode_document_archive_bytes(&carrier).map_err(|error| invalid(error.to_string()))?;
    }
    let payload = FolderEventLogStorage::encode_event(&event).map_err(|error| invalid(error.to_string()))?;
    Ok(Some(FolderEventLogStorage::frame(&payload)))
}

/// 🧷️ The first document whose newest record no longer holds every edit and transition of an earlier one. A history verb or a load keeps them all, so compacting such a log would delete the only copy.
fn shortened_document(file: &mut File) -> io::Result<Option<String>> {
    let history = |event: &_| -> io::Result<Option<std::collections::HashSet<String>>> {
        let (_, spr) = FolderEventLogStorage::event_pair(event).map_err(|error| io::Error::new(ErrorKind::InvalidData, error.to_string()))?;
        Ok(semio_framework_async::block_on(semio_os_store_sync::spr_op_ids(&spr)).ok())
    };
    let mut newest = HashMap::<String, std::collections::HashSet<String>>::new();
    let records = FolderEventLogStorage::events_from(file).and_then(FolderEventLogStorage::resolved).map_err(|error| io::Error::new(ErrorKind::InvalidData, error.to_string()))?;
    for event in records.iter().rev() {
        if !matches!(event.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT) { continue }
        match newest.get(&event.key) {
            None => { newest.insert(event.key.clone(), history(event)?.unwrap_or_default()); }
            Some(kept) => if history(event)?.is_some_and(|held| !held.is_subset(kept)) { return Ok(Some(event.key.clone())) },
        }
    }
    Ok(None)
}

/// 🧹️ Rewrites the locked log at `path` to its live records when the superseded ones outweigh both them and the floor; the rewrite is staged
/// beside the log, synced and renamed over it, so a crash leaves the old or the new log. Answers whether it rewrote.
pub(super) fn compact(mut file: File, path: &Path) -> io::Result<bool> {
    let total = file.metadata()?.len();
    let live = live_records(&mut file, total)?;
    let kept: u64 = live.iter().flatten().map(|(_, length, _)| *length).sum();
    if total.saturating_sub(kept) <= kept.max(FOLDER_EVENT_COMPACTION_FLOOR_BYTES) {
        return Ok(false);
    }
    if let Some(document) = shortened_document(&mut file)? {
        eprintln!("[semio-store] compaction refused: the newest record of {document} lacks history an earlier record holds, so {} keeps both / Verdichtung verweigert: der neueste Eintrag von {document} enthält Verlauf eines früheren nicht, beide bleiben erhalten", path.display());
        return Ok(false);
    }
    let staged = path.with_file_name(format!(".events.{}.stage", std::process::id()));
    let published = (|| -> io::Result<()> {
        let mut output = File::create(&staged)?;
        let mut chunk = vec![0; COPY_BYTES as usize];
        for records in live {
            if records.first().is_some_and(|(_, _, kind)| matches!(*kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT)) {
                if let Some(record) = compacted_record(&mut file, &records)? {
                    output.write_all(&record)?;
                    continue;
                }
            }
            for (start, length, _) in records {
                file.seek(SeekFrom::Start(start))?;
                let mut remaining = length;
                while remaining > 0 {
                    let take = remaining.min(COPY_BYTES) as usize;
                    file.read_exact(&mut chunk[..take])?;
                    output.write_all(&chunk[..take])?;
                    remaining -= take as u64;
                }
            }
        }
        output.sync_all()?;
        drop(output);
        if file.metadata()?.len() != total {
            return Err(io::Error::new(ErrorKind::WouldBlock, "the folder log grew while it was compacted"));
        }
        #[cfg(windows)]
        drop(file);
        std::fs::rename(&staged, path)
    })();
    if let Err(error) = published {
        let _ = std::fs::remove_file(&staged);
        return Err(error);
    }
    if let Some(parent) = path.parent() {
        FolderEventLogStorage::sync_directory(parent).map_err(|error| io::Error::other(error.to_string()))?;
    }
    Ok(true)
}

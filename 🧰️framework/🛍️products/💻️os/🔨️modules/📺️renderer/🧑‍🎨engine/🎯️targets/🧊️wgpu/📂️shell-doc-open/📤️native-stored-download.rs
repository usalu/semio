//! 📤 Assembles a trusted stored-file plan into a caller-owned transactional sink.

use semio_framework_blob_port::scoped_byte_read::{ByteReadScope, ScopedByteRead};
use semio_framework_replication_mutation::{ByteReference, BYTE_CHUNK_BYTES};
use std::collections::BTreeSet;

/// 📄 One already parsed plan entry, before a host chooses where to publish it.
pub enum StoredDownloadContent<'a> {
    Text(&'a str),
    Bytes(&'a [u8]),
    Reference(ByteReference),
}

/// 🗂 One relative archive path and its content.
pub struct StoredDownloadEntry<'a> {
    pub path: &'a str,
    pub content: StoredDownloadContent<'a>,
}

/// 📦 A caller-owned staging sink. Only the caller may publish or discard it after this function returns.
pub trait StoredDownloadSink {
    fn begin(&mut self, path: &str, bytes: u64) -> Result<(), String>;
    fn write(&mut self, bytes: &[u8]) -> Result<(), String>;
    fn end(&mut self) -> Result<(), String>;
}

/// 🛬 Validates a complete plan before lending any verified bytes to its staging sink.
pub fn assemble_stored_download(
    entries: &[StoredDownloadEntry<'_>], scope: ByteReadScope, current: &dyn Fn() -> Option<ByteReadScope>,
    roots: &[ByteReference], maximum_bytes: u64, maximum_frontier: usize, cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(u64, u64), sink: &mut dyn StoredDownloadSink,
) -> Result<(), String> {
    if entries.is_empty() || entries.len() > 1024 { return Err("download.entry-count".into()); }
    let mut names = BTreeSet::new();
    let mut readers = Vec::with_capacity(entries.len());
    let mut total = 0u64;
    for entry in entries {
        if cancelled() { return Err("download.cancelled".into()); }
        if current() != Some(scope) { return Err("download.stale".into()); }
        if entry.path.is_empty() || entry.path.len() > 256 || entry.path.starts_with('/') || entry.path.contains('\\') || entry.path.contains(':')
            || entry.path.chars().any(char::is_control) || entry.path.split('/').any(|part| part.is_empty() || part == "." || part == "..")
            || !names.insert(entry.path) { return Err("download.path".into()); }
        let (size, reader) = match &entry.content {
            StoredDownloadContent::Text(text) => (text.len() as u64, None),
            StoredDownloadContent::Bytes(bytes) => (bytes.len() as u64, None),
            StoredDownloadContent::Reference(reference) => (reference.byte_size, Some(ScopedByteRead::new(scope, current(), roots, *reference, maximum_bytes, maximum_frontier).map_err(|error| format!("download.scope: {error:?}"))?)),
        };
        total = total.checked_add(size).filter(|size| *size <= maximum_bytes).ok_or("download.extent")?;
        readers.push(reader);
    }
    let mut completed = 0u64;
    for (entry, reader) in entries.iter().zip(readers.iter_mut()) {
        if cancelled() { return Err("download.cancelled".into()); }
        if current() != Some(scope) { return Err("download.stale".into()); }
        let size = match &entry.content { StoredDownloadContent::Text(text) => text.len() as u64, StoredDownloadContent::Bytes(bytes) => bytes.len() as u64, StoredDownloadContent::Reference(reference) => reference.byte_size };
        sink.begin(entry.path, size)?;
        match (&entry.content, reader) {
            (StoredDownloadContent::Text(text), _) => for chunk in text.as_bytes().chunks(BYTE_CHUNK_BYTES) {
                if cancelled() { return Err("download.cancelled".into()); }
                if current() != Some(scope) { return Err("download.stale".into()); }
                sink.write(chunk)?;
                completed += chunk.len() as u64;
                progress(completed.min(total.saturating_sub(1)), total);
            },
            (StoredDownloadContent::Bytes(bytes), _) => for chunk in bytes.chunks(BYTE_CHUNK_BYTES) {
                if cancelled() { return Err("download.cancelled".into()); }
                if current() != Some(scope) { return Err("download.stale".into()); }
                sink.write(chunk)?;
                completed += chunk.len() as u64;
                progress(completed.min(total.saturating_sub(1)), total);
            },
            (StoredDownloadContent::Reference(_), Some(reader)) => while let Some(link) = reader.next(current()).map_err(|error| format!("download.scope: {error:?}"))? {
                if cancelled() { return Err("download.cancelled".into()); }
                let bytes = semio_framework_blob_folder::guest_read_bounded(&link.hash).map_err(|error| error.to_string())?;
                if let Some(chunk) = reader.accept(current(), link, &bytes).map_err(|error| format!("download.blob: {error:?}"))? {
                    if cancelled() { return Err("download.cancelled".into()); }
                    if current() != Some(scope) { return Err("download.stale".into()); }
                    sink.write(chunk)?;
                    completed += chunk.len() as u64;
                    progress(completed.min(total.saturating_sub(1)), total);
                }
            },
            _ => return Err("download.invariant".into()),
        }
        if cancelled() { return Err("download.cancelled".into()); }
        if current() != Some(scope) { return Err("download.stale".into()); }
        sink.end()?;
        if cancelled() { return Err("download.cancelled".into()); }
        if current() != Some(scope) { return Err("download.stale".into()); }
    }
    progress(total, total);
    Ok(())
}

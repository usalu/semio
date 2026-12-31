//! 📦 Stages a bounded stored ZIP without publishing a partial download.

use super::native_current_byte_receipt::CurrentByteIdentity;
use super::native_stored_download::{assemble_stored_download, StoredDownloadContent, StoredDownloadEntry, StoredDownloadSink};
use semio_framework_blob_port::scoped_byte_read::ByteReadScope;
use semio_framework_deflate::zip_archive::{bundle::BundleBudget, stream::StoredZipStream};
use semio_framework_replication_mutation::{address_text, ByteReference};
use std::{fs::{File, OpenOptions}, io::Write, path::{Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}};

static NEXT: AtomicU64 = AtomicU64::new(1);

/// 🗃 A private completed staging file; dropping it closes and removes the file.
pub struct StagedStoredZip { path: PathBuf, file: Option<File>, size: u64 }

impl StagedStoredZip {
    /// 📍 The private staging path, available only while this owner lives.
    pub fn path(&self) -> &Path { &self.path }
    /// 📏 Exact bytes successfully written and synced.
    pub fn size(&self) -> u64 { self.size }
}

impl Drop for StagedStoredZip {
    fn drop(&mut self) { self.file.take(); let _ = std::fs::remove_file(&self.path); }
}

pub(super) struct GlbFrame { expected: u64, position: u64, header: [u8; 20], header_len: usize, chunk: [u8; 8], chunk_len: usize, skip: u64, first: bool }

impl GlbFrame {
    pub(super) fn new(expected: u64) -> Result<Self, String> {
        if expected < 24 || expected > u32::MAX as u64 { return Err("retained-zip.invalid-glb".into()); }
        Ok(Self { expected, position: 0, header: [0; 20], header_len: 0, chunk: [0; 8], chunk_len: 0, skip: 0, first: true })
    }
    pub(super) fn feed(&mut self, mut bytes: &[u8]) -> Result<(), String> {
        let word = |bytes: &[u8]| u32::from_le_bytes(bytes.try_into().expect("fixed word"));
        while !bytes.is_empty() {
            if self.position >= self.expected { return Err("retained-zip.invalid-glb".into()); }
            if self.header_len < 20 {
                let take = bytes.len().min(20 - self.header_len);
                self.header[self.header_len..self.header_len + take].copy_from_slice(&bytes[..take]);
                self.header_len += take; self.position += take as u64; bytes = &bytes[take..];
                if self.header_len == 20 {
                    let size = u64::from(word(&self.header[12..16]));
                    if &self.header[..4] != b"glTF" || word(&self.header[4..8]) != 2 || u64::from(word(&self.header[8..12])) != self.expected
                        || word(&self.header[16..20]) != 0x4e4f534a || size == 0 || size % 4 != 0 || size > self.expected - 20 { return Err("retained-zip.invalid-glb".into()); }
                    self.skip = size;
                }
            } else if self.skip != 0 {
                let take = bytes.len().min(self.skip as usize);
                self.skip -= take as u64; self.position += take as u64; bytes = &bytes[take..];
            } else {
                let take = bytes.len().min(8 - self.chunk_len);
                if take as u64 > self.expected - self.position { return Err("retained-zip.invalid-glb".into()); }
                self.chunk[self.chunk_len..self.chunk_len + take].copy_from_slice(&bytes[..take]);
                self.chunk_len += take; self.position += take as u64; bytes = &bytes[take..];
                if self.chunk_len == 8 {
                    let size = u64::from(word(&self.chunk[..4])); let kind = word(&self.chunk[4..]);
                    if size % 4 != 0 || size > self.expected - self.position || kind == 0x4e4f534a || (kind == 0x004e4942 && !self.first) { return Err("retained-zip.invalid-glb".into()); }
                    self.skip = size; self.first = false; self.chunk_len = 0;
                }
            }
        }
        Ok(())
    }
    pub(super) fn finish(&self) -> Result<(), String> {
        if self.position != self.expected || self.header_len != 20 || self.skip != 0 || self.chunk_len != 0 { Err("retained-zip.invalid-glb".into()) } else { Ok(()) }
    }
}

struct ZipSink<'a> { zip: StoredZipStream, file: &'a mut File, size: u64, maximum: u64, progress: &'a mut dyn FnMut(u64, u64), glb: Option<GlbFrame> }

impl ZipSink<'_> {
    fn append(&mut self, bytes: &[u8]) -> Result<(), String> {
        let next = self.size.checked_add(bytes.len() as u64).filter(|size| *size <= self.maximum).ok_or("download.archive-extent")?;
        self.file.write_all(bytes).map_err(|error| error.to_string())?;
        self.size = next;
        (self.progress)(next.min(self.maximum - 1), self.maximum);
        Ok(())
    }
}

impl StoredDownloadSink for ZipSink<'_> {
    fn begin(&mut self, path: &str, size: u64) -> Result<(), String> {
        self.glb = if path.to_ascii_lowercase().ends_with(".glb") { Some(GlbFrame::new(size)?) } else { None };
        let bytes = self.zip.begin_entry(path).map_err(|error| format!("download.zip: {error:?}"))?;
        self.append(&bytes)
    }
    fn write(&mut self, bytes: &[u8]) -> Result<(), String> {
        if let Some(glb) = self.glb.as_mut() { glb.feed(bytes)?; }
        let bytes = self.zip.write_chunk(bytes).map_err(|error| format!("download.zip: {error:?}"))?;
        self.append(&bytes)
    }
    fn end(&mut self) -> Result<(), String> {
        if let Some(glb) = self.glb.take() { glb.finish()?; }
        let bytes = self.zip.end_entry().map_err(|error| format!("download.zip: {error:?}"))?;
        self.append(&bytes)
    }
}

/// 🧱 Creates an isolated ZIP file and retains custody until the caller explicitly handles it.
pub fn stage_stored_zip(
    directory: &Path, entries: &[StoredDownloadEntry<'_>], scope: ByteReadScope, current: &dyn Fn() -> Option<ByteReadScope>,
    roots: &[ByteReference], maximum_content: u64, maximum_archive: u64, maximum_frontier: usize,
    cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> Result<StagedStoredZip, String> {
    if cancelled() { return Err("download.cancelled".into()); }
    if current() != Some(scope) { return Err("download.stale".into()); }
    let mut budget = BundleBudget::default();
    let maximum = usize::try_from(maximum_archive).unwrap_or(usize::MAX);
    for entry in entries {
        let size = match &entry.content {
            StoredDownloadContent::Text(text) => text.len(),
            StoredDownloadContent::Bytes(bytes) => bytes.len(),
            StoredDownloadContent::Reference(reference) => usize::try_from(reference.byte_size).map_err(|_| "download.archive-extent")?,
        };
        budget.admit(entry.path.len(), size, maximum).map_err(|_| "download.archive-extent")?;
    }
    let archive_size = budget.archive_bytes() as u64;
    let mut created = None;
    for _ in 0..128 {
        let name = format!(".semio-download-{}-{}.tmp", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let path = directory.join(name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
        match options.open(&path) {
            Ok(file) => { created = Some(StagedStoredZip { path, file: Some(file), size: 0 }); break; }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    let mut staged = created.ok_or("download.staging-unavailable")?;
    progress(0, archive_size);
    let size = {
        let mut sink = ZipSink { zip: StoredZipStream::default(), file: staged.file.as_mut().expect("staging file"), size: 0, maximum: archive_size, progress: &mut *progress, glb: None };
        assemble_stored_download(entries, scope, current, roots, maximum_content, maximum_frontier, cancelled, &mut |_, _| {}, &mut sink)?;
        loop {
            if cancelled() { return Err("download.cancelled".into()); }
            if current() != Some(scope) { return Err("download.stale".into()); }
            let Some(bytes) = sink.zip.finish_one().map_err(|error| format!("download.zip: {error:?}"))? else { break };
            sink.append(&bytes)?;
        }
        if sink.size != archive_size { return Err("download.archive-extent".into()); }
        sink.file.sync_all().map_err(|error| error.to_string())?;
        sink.size
    };
    if cancelled() { return Err("download.cancelled".into()); }
    if current() != Some(scope) { return Err("download.stale".into()); }
    staged.size = size;
    progress(size, size);
    Ok(staged)
}

/// 🔐 Stages only actor-authorized current roots and rechecks the actor before returning custody.
/// The caller owns the correlated actor query and must bind it to the exact mounted instance.
pub async fn stage_current_stored_zip<F, Fut>(
    directory: &Path, entries: &[StoredDownloadEntry<'_>], scope: ByteReadScope, current: &dyn Fn() -> Option<ByteReadScope>,
    maximum_content: u64, maximum_archive: u64, maximum_frontier: usize, cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(u64, u64), mut query: F,
) -> Result<StagedStoredZip, String>
where F: FnMut(String) -> Fut, Fut: std::future::Future<Output = Result<Vec<u8>, String>> {
    if entries.is_empty() || entries.len() > 1024 { return Err("download.entry-count".into()); }
    if cancelled() { return Err("download.cancelled".into()); }
    if current() != Some(scope) { return Err("download.stale".into()); }
    let identity = query("identity".into()).await?;
    if cancelled() { return Err("download.cancelled".into()); }
    if current() != Some(scope) { return Err("download.stale".into()); }
    let identity = CurrentByteIdentity::capture(&identity, scope.revision).map_err(str::to_string)?;
    let mut roots = Vec::new();
    for entry in entries {
        if let StoredDownloadContent::Reference(reference) = &entry.content {
            let url = format!("semio-blob:{}:{}b", address_text(&reference.root), reference.byte_size);
            let receipt = query(url.clone()).await?;
            if cancelled() { return Err("download.cancelled".into()); }
            if current() != Some(scope) { return Err("download.stale".into()); }
            roots.push(identity.authorize(&url, &receipt).map_err(str::to_string)?);
        }
    }
    let staged = stage_stored_zip(directory, entries, scope, current, &roots, maximum_content, maximum_archive, maximum_frontier, cancelled, &mut |done, size| {
        if done < size { progress(done, size); }
    })?;
    let final_receipt = query("identity".into()).await?;
    if cancelled() { return Err("download.cancelled".into()); }
    if current() != Some(scope) { return Err("download.stale".into()); }
    identity.revalidate(&final_receipt).map_err(str::to_string)?;
    progress(staged.size(), staged.size());
    Ok(staged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_glb_framing_across_single_byte_turns() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"glTF");
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&24u32.to_le_bytes());
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&0x4e4f534au32.to_le_bytes());
        bytes.extend_from_slice(b"{}  ");
        let mut frame = GlbFrame::new(bytes.len() as u64).unwrap();
        for byte in &bytes { frame.feed(std::slice::from_ref(byte)).unwrap(); }
        frame.finish().unwrap();
        bytes[8] = 25;
        let mut invalid = GlbFrame::new(bytes.len() as u64).unwrap();
        assert!(invalid.feed(&bytes).is_err());
        let mut truncated = GlbFrame::new(24).unwrap();
        truncated.feed(&bytes[..12]).unwrap();
        assert!(truncated.finish().is_err());
    }
}

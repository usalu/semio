//! 📖 Selects the durable folder record and lends its exact bytes through bounded reads.
use super::{FolderEventLogStorage, archive_readback::{DocumentRecord, read_pages, scan_folder}};
use std::fs::File;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_PAIR_SOURCE: AtomicU64 = AtomicU64::new(1);

pub const FOLDER_ARCHIVE_PAGE_BYTES: usize = 4096;

/// 🧮️ Retains actual read bytes on success, refusal, cancellation and I/O failure.
pub struct FolderPairScanMeter { maximum_read_bytes: u64, bytes_read: u64 }
impl FolderPairScanMeter {
    pub fn new(maximum_read_bytes: u64) -> Self { Self { maximum_read_bytes, bytes_read: 0 } }
    pub fn bytes_read(&self) -> u64 { self.bytes_read }
}
struct MeteredPairFile<'a> { file: File, meter: &'a mut FolderPairScanMeter }
impl Read for MeteredPairFile<'_> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let requested = u64::try_from(output.len()).map_err(|_| io::Error::new(ErrorKind::FileTooLarge, "folder scan read exceeds its authority"))?;
        if self.meter.bytes_read.checked_add(requested).is_none_or(|total| total > self.meter.maximum_read_bytes) { return Err(io::Error::new(ErrorKind::FileTooLarge, "folder scan read exceeds its authority")); }
        let count = self.file.read(output)?;
        self.meter.bytes_read += count as u64;
        Ok(count)
    }
}
impl Seek for MeteredPairFile<'_> { fn seek(&mut self, position: SeekFrom) -> io::Result<u64> { self.file.seek(position) } }

/// 🔏 Identifies the selected archive in the verified folder prefix.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeFolderArchiveSeal {
    start: u64,
    pub extent: usize,
    pub sha256: [u8; 32],
}

/// 📄 Holds the descriptor of the verified record without borrowing a writer lock across guest turns.
pub struct NativeFolderArchiveSource {
    file: File,
    seal: NativeFolderArchiveSeal,
    offered: usize,
}

/// 🔏 Identifies both fields of one verified, schema-bound direct document record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeFolderPairSeal {
    pack_start: u64,
    spr_start: u64,
    pub pack_extent: usize,
    pub spr_extent: usize,
    pub pack_sha256: [u8; 32],
    pub spr_sha256: [u8; 32],
}

/// 📄 Retains the exact direct-pair file and independent bounded read frontiers; consumers verify both received hashes and revalidate the seal before publishing.
pub struct NativeFolderPairSource {
    file: File,
    seal: NativeFolderPairSeal,
    pack_offered: usize,
    spr_offered: usize,
    spr_peek: Option<NativeFolderSprPeek>,
    spr_stage: [u8; FOLDER_ARCHIVE_PAGE_BYTES],
    identity: u64,
}

/// 🪪️ Names the exact source frontier and bytes read before their paid destination commits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeFolderSprPeek { identity: u64, offset: usize, length: usize, sha256: [u8; 32] }

impl NativeFolderPairSource {
    pub fn seal(&self) -> NativeFolderPairSeal { self.seal }
    pub fn read_pack_next(&mut self, output: &mut [u8], cancelled: &impl Fn() -> bool) -> io::Result<usize> {
        Self::read_field(&mut self.file, self.seal.pack_start, self.seal.pack_extent, &mut self.pack_offered, output, cancelled)
    }
    pub fn read_spr_next(&mut self, output: &mut [u8], cancelled: &impl Fn() -> bool) -> io::Result<usize> {
        if self.spr_peek.is_some() { return Err(io::Error::new(ErrorKind::InvalidInput, "folder SPR has an unsettled peek")); }
        Self::read_field(&mut self.file, self.seal.spr_start, self.seal.spr_extent, &mut self.spr_offered, output, cancelled)
    }
    /// 📥️ Retains the exact physical page without moving the frontier; its caller funds this work before invoking it.
    pub fn stage_spr_next(&mut self, maximum: usize, cancelled: &impl Fn() -> bool) -> io::Result<Option<NativeFolderSprPeek>> {
        if cancelled() { return Err(io::Error::new(ErrorKind::Interrupted, "folder pair source cancelled")); }
        if let Some(peek) = self.spr_peek {
            if maximum < peek.length { return Err(io::Error::new(ErrorKind::InvalidInput, "folder SPR retry budget is too small")); }
            return Ok(Some(peek));
        }
        let count = maximum.min(FOLDER_ARCHIVE_PAGE_BYTES).min(self.seal.spr_extent - self.spr_offered);
        if count == 0 { return Ok(None); }
        self.file.seek(SeekFrom::Start(self.seal.spr_start + self.spr_offered as u64))?;
        self.file.read_exact(&mut self.spr_stage[..count])?;
        let mut hash = semio_framework_hash::Sha256::new();hash.update(&self.spr_stage[..count]);
        let peek = NativeFolderSprPeek { identity: self.identity, offset: self.spr_offered, length: count, sha256: hash.finalize() };
        self.spr_peek = Some(peek);Ok(Some(peek))
    }
    /// 🪢️ Borrows only the exact page still retained at this source frontier.
    pub fn staged_spr(&self, peek: NativeFolderSprPeek) -> io::Result<&[u8]> {
        if self.spr_peek != Some(peek) { return Err(io::Error::new(ErrorKind::InvalidInput, "folder SPR staged page is not current")); }
        Ok(&self.spr_stage[..peek.length])
    }
    /// 👁️ Copies the retained uncommitted frontier without moving it.
    pub fn peek_spr_next(&mut self, output: &mut [u8], cancelled: &impl Fn() -> bool) -> io::Result<Option<NativeFolderSprPeek>> {
        let Some(peek) = self.stage_spr_next(output.len(), cancelled)? else { return Ok(None); };
        output[..peek.length].copy_from_slice(self.staged_spr(peek)?);Ok(Some(peek))
    }
    /// 📏️ The staged page's exact byte count for a bounded original receiving quote.
    pub fn peek_length(peek: NativeFolderSprPeek) -> usize { peek.length }
    /// ✅️ Advances only the matching staged frontier after its actual destination receipt settled.
    pub fn commit_spr_peek(&mut self, peek: NativeFolderSprPeek) -> io::Result<()> {
        if self.spr_peek != Some(peek) || peek.offset != self.spr_offered { return Err(io::Error::new(ErrorKind::InvalidInput, "folder SPR peek is not the current frontier")); }
        self.spr_offered = self.spr_offered.checked_add(peek.length).filter(|offset| *offset <= self.seal.spr_extent).ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "folder SPR peek exceeds its source"))?;
        self.spr_peek = None;Ok(())
    }
    fn read_field(file: &mut File, start: u64, extent: usize, offered: &mut usize, output: &mut [u8], cancelled: &impl Fn() -> bool) -> io::Result<usize> {
        if cancelled() { return Err(io::Error::new(ErrorKind::Interrupted, "folder pair source cancelled")); }
        let count = output.len().min(FOLDER_ARCHIVE_PAGE_BYTES).min(extent - *offered);
        if count == 0 { return Ok(0); }
        file.seek(SeekFrom::Start(start + *offered as u64))?;
        file.read_exact(&mut output[..count])?;
        *offered += count;
        Ok(count)
    }
}

impl NativeFolderArchiveSource {
    pub fn seal(&self) -> NativeFolderArchiveSeal { self.seal }
    pub fn offered(&self) -> usize { self.offered }

    /// 🪟 Fills at most the next archive window and advances after a complete read.
    pub fn read_next(&mut self, output: &mut [u8], cancelled: &impl Fn() -> bool) -> io::Result<usize> {
        if cancelled() {
            return Err(io::Error::new(ErrorKind::Interrupted, "folder archive source cancelled"));
        }
        let count = output.len().min(FOLDER_ARCHIVE_PAGE_BYTES).min(self.seal.extent - self.offered);
        if count == 0 {
            return Ok(0);
        }
        self.file.seek(SeekFrom::Start(self.seal.start + self.offered as u64))?;
        self.file.read_exact(&mut output[..count])?;
        self.offered += count;
        Ok(count)
    }
}

impl FolderEventLogStorage {
    /// 📖️ Captures both bounded fields of the latest verified direct-pair event.
    pub fn open_pair_source(&self, document: &str, schema: &str, maximum_bytes: usize, maximum_journal_bytes: u64, meter: &mut FolderPairScanMeter, cancelled: &impl Fn() -> bool) -> io::Result<Option<NativeFolderPairSource>> {
        if document.is_empty() || schema.is_empty() || document.len() > 2048 || schema.len() > 2048 {
            return Err(io::Error::new(ErrorKind::InvalidInput, "folder pair source requires a bounded document and schema"));
        }
        let _guard = self.writer.try_lock().map_err(|_| io::Error::new(ErrorKind::WouldBlock, "folder event writer busy"))?;
        let file = match File::open(self.event_path()) { Ok(file) => file, Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None), Err(error) => return Err(error) };
        file.try_lock_shared().map_err(|error| io::Error::new(ErrorKind::WouldBlock, error))?;
        let file_len = file.metadata()?.len();
        if file_len > maximum_journal_bytes { return Err(io::Error::new(ErrorKind::FileTooLarge, "folder journal exceeds its scan authority")); }
        let mut file = MeteredPairFile { file, meter };
        let scan = scan_folder(&mut file, file_len, document, Some(schema), cancelled)?;
        let Some(DocumentRecord::Pair { pack_start, pack_length, spr_start, spr_length, schema_matches }) = scan.latest else { return Ok(None); };
        if !schema_matches { return Err(io::Error::new(ErrorKind::InvalidData, "stored pair schema does not match the mounted instance")); }
        let pack_extent = usize::try_from(pack_length).map_err(|_| io::Error::new(ErrorKind::InvalidData, "folder pair Pack exceeds its source authority"))?;
        let spr_extent = usize::try_from(spr_length).map_err(|_| io::Error::new(ErrorKind::InvalidData, "folder pair SPR exceeds its source authority"))?;
        if pack_extent.checked_add(spr_extent).is_none_or(|length| length > maximum_bytes) { return Err(io::Error::new(ErrorKind::InvalidData, "folder pair exceeds its source authority")); }
        let mut page = [0; FOLDER_ARCHIVE_PAGE_BYTES];
        let mut pack_hash = semio_framework_hash::Sha256::new();
        file.seek(SeekFrom::Start(pack_start))?; read_pages(&mut file, pack_length, &mut page, cancelled, |part| { pack_hash.update(part); Ok(()) })?;
        let mut spr_hash = semio_framework_hash::Sha256::new();
        file.seek(SeekFrom::Start(spr_start))?; read_pages(&mut file, spr_length, &mut page, cancelled, |part| { spr_hash.update(part); Ok(()) })?;
        let seal = NativeFolderPairSeal { pack_start, spr_start, pack_extent, spr_extent, pack_sha256: pack_hash.finalize(), spr_sha256: spr_hash.finalize() };
        file.file.unlock()?;
        let identity = loop { let value = NEXT_PAIR_SOURCE.load(Ordering::Relaxed); let next = value.checked_add(1).ok_or_else(|| io::Error::other("folder pair source identity exhausted"))?; if NEXT_PAIR_SOURCE.compare_exchange_weak(value, next, Ordering::Relaxed, Ordering::Relaxed).is_ok() { break value; } };
        Ok(Some(NativeFolderPairSource { file: file.file, seal, pack_offered: 0, spr_offered: 0, spr_peek: None, spr_stage: [0; FOLDER_ARCHIVE_PAGE_BYTES], identity }))
    }

    /// 🪪️ A later document record or changed pair invalidates this exact source seal.
    pub fn pair_source_is_current(&self, document: &str, schema: &str, seal: NativeFolderPairSeal, maximum_bytes: usize, maximum_journal_bytes: u64, meter: &mut FolderPairScanMeter, cancelled: &impl Fn() -> bool) -> io::Result<bool> {
        Ok(self.open_pair_source(document, schema, maximum_bytes, maximum_journal_bytes, meter, cancelled)?.is_some_and(|source| source.seal() == seal))
    }

    /// 🧾 Captures the latest exact schema-bound record in the folder's append-only event log.
    pub fn open_archive_source(
        &self, document: &str, schema: &str, maximum_bytes: usize, cancelled: &impl Fn() -> bool,
    ) -> io::Result<Option<NativeFolderArchiveSource>> {
        if document.is_empty() || schema.is_empty() || document.len() > 2048 || schema.len() > 2048 {
            return Err(io::Error::new(ErrorKind::InvalidInput, "folder archive source requires a bounded document and schema"));
        }
        let _guard = self.writer.try_lock().map_err(|_| io::Error::new(ErrorKind::WouldBlock, "folder event writer busy"))?;
        let mut file = match File::open(self.event_path()) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        file.try_lock_shared().map_err(|error| io::Error::new(ErrorKind::WouldBlock, error))?;
        let file_len = file.metadata()?.len();
        let scan = scan_folder(&mut file, file_len, document, Some(schema), cancelled)?;
        let Some(DocumentRecord::Archive { start, length, schema_matches }) = scan.latest else { return Ok(None); };
        if !schema_matches {
            return Err(io::Error::new(ErrorKind::InvalidData, "stored archive schema does not match the mounted instance"));
        }
        let extent = usize::try_from(length).ok().filter(|length| (6..=maximum_bytes).contains(length))
            .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "stored archive exceeds its encoded source authority"))?;
        file.seek(SeekFrom::Start(start))?;
        let mut page = [0; FOLDER_ARCHIVE_PAGE_BYTES];
        let mut digest = semio_framework_hash::Sha256::new();
        read_pages(&mut file, length, &mut page, cancelled, |part| {
            digest.update(part);
            Ok(())
        })?;
        let seal = NativeFolderArchiveSeal { start, extent, sha256: digest.finalize() };
        file.unlock()?;
        Ok(Some(NativeFolderArchiveSource { file, seal, offered: 0 }))
    }

    /// 🪪 A superseding record, changed schema, or changed bytes invalidates the previous record seal.
    pub fn archive_source_is_current(
        &self, document: &str, schema: &str, seal: NativeFolderArchiveSeal, maximum_bytes: usize, cancelled: &impl Fn() -> bool,
    ) -> io::Result<bool> {
        Ok(self.open_archive_source(document, schema, maximum_bytes, cancelled)?
            .is_some_and(|source| source.seal() == seal))
    }
}

#[cfg(test)]
mod pair_source_tests {
    use super::*;

    #[test]
    fn exact_pair_source_survives_interleaving_and_rejects_supersession() {
        let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🧪️tests/pair-source.json")).unwrap();
        let text = |name: &str| law[name].as_str().unwrap();
        let path = std::env::temp_dir().join(format!("semio-pair-source-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let storage = FolderEventLogStorage::new(path.clone());
        semio_framework_async::block_on(storage.write(text("document"), text("schema"), text("pack").as_bytes(), text("spr").as_bytes())).unwrap();
        assert_eq!(storage.open_pair_source(text("document"), text("schema"), 128, law["journalLimit"].as_u64().unwrap(), &mut FolderPairScanMeter::new(u64::MAX), &|| false).err().unwrap().kind()==ErrorKind::FileTooLarge,law["journalLimitRefused"].as_bool().unwrap());
        let mut limited=FolderPairScanMeter::new(law["readLimit"].as_u64().unwrap());
        assert_eq!(storage.open_pair_source(text("document"), text("schema"), 128, u64::MAX, &mut limited, &|| false).err().unwrap().kind(), ErrorKind::FileTooLarge);
        assert_eq!(limited.bytes_read(),law["readBeforeRefusal"].as_u64().unwrap());
        let mut meter=FolderPairScanMeter::new(u64::MAX);
        let mut source = storage.open_pair_source(text("document"), text("schema"), 128, u64::MAX, &mut meter, &|| false).unwrap().unwrap();
        assert!(meter.bytes_read()>limited.bytes_read());
        let seal = source.seal();
        let mut page = vec![0; law["pageBytes"].as_u64().unwrap() as usize];
        let mut pack = Vec::new();let mut spr = Vec::new();
        assert_eq!(source.read_pack_next(&mut page, &|| true).unwrap_err().kind(), ErrorKind::Interrupted);
        semio_framework_async::block_on(storage.write(text("other"), text("schema"), b"other-pack", b"other-spr")).unwrap();
        assert!(storage.pair_source_is_current(text("document"), text("schema"), seal, 128, u64::MAX, &mut FolderPairScanMeter::new(u64::MAX), &|| false).unwrap());
        loop { let n = source.read_pack_next(&mut page, &|| false).unwrap();if n == 0 { break }pack.extend_from_slice(&page[..n]); }
        let peek = source.peek_spr_next(&mut page, &|| false).unwrap().unwrap();let staged = page.clone();
        let mut foreign=storage.open_pair_source(text("document"),text("schema"),128,u64::MAX,&mut FolderPairScanMeter::new(u64::MAX),&||false).unwrap().unwrap();
        let foreign_peek=foreign.peek_spr_next(&mut page,&||false).unwrap().unwrap();
        assert_eq!(foreign.commit_spr_peek(peek).is_err(),law["foreignCommitRefused"].as_bool().unwrap());foreign.commit_spr_peek(foreign_peek).unwrap();drop(foreign);
        assert_eq!(source.staged_spr(foreign_peek).err().unwrap().kind(), ErrorKind::InvalidInput);
        assert_eq!(source.stage_spr_next(page.len(),&||true).err().unwrap().kind(),ErrorKind::Interrupted);
        let retry = source.peek_spr_next(&mut page, &|| false).unwrap().unwrap();
        assert_eq!(peek == retry && staged == page, law["peekRetrySame"].as_bool().unwrap());
        assert_eq!(source.read_spr_next(&mut page, &|| false).unwrap_err().kind(), ErrorKind::InvalidInput);
        spr.extend_from_slice(&staged[..NativeFolderPairSource::peek_length(peek)]);source.commit_spr_peek(peek).unwrap();
        assert_eq!(source.commit_spr_peek(peek).is_err(), law["duplicateCommitRefused"].as_bool().unwrap());
        loop { let n = source.read_spr_next(&mut page, &|| false).unwrap();if n == 0 { break }spr.extend_from_slice(&page[..n]); }
        assert_eq!(pack, text("pack").as_bytes());assert_eq!(spr, text("spr").as_bytes());
        assert_eq!(source.read_spr_next(&mut page, &|| true).unwrap_err().kind(), ErrorKind::Interrupted);
        semio_framework_async::block_on(storage.write(text("document"), text("schema"), text("replacementPack").as_bytes(), text("replacementSpr").as_bytes())).unwrap();
        assert!(!storage.pair_source_is_current(text("document"), text("schema"), seal, 128, u64::MAX, &mut FolderPairScanMeter::new(u64::MAX), &|| false).unwrap());
        assert_eq!(storage.open_pair_source(text("document"), "wrong", 128, u64::MAX, &mut FolderPairScanMeter::new(u64::MAX), &|| false).err().unwrap().kind(), ErrorKind::InvalidData);
        assert_eq!(storage.open_pair_source(text("document"), text("schema"), 1, u64::MAX, &mut FolderPairScanMeter::new(u64::MAX), &|| false).err().unwrap().kind(), ErrorKind::InvalidData);
        drop(source);std::fs::remove_dir_all(path).unwrap();
    }
}

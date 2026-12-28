//! 📑️ Allocation-free, budgeted ZIP central-directory enumeration.
use super::*;
use semio_framework_value::paged::ByteReadSource;

#[path = "🔎️range/🦀️.rs"]
mod range;
pub use range::*;

/// 🚨️ An index failure without an allocated entry name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZipDirectoryError { Truncated, Signature, Unsupported, NameNotUtf8, TooManyEntries, TooLarge, SourceChanged, InvalidBudget }

/// 🎟️ Maximum source-byte reads and work; `read_work` is the caller's per-byte source-access quote.
#[derive(Clone, Copy, Debug)]
pub struct ZipDirectoryBudget { pub reads: usize, pub items: usize, pub copy_bytes: usize, pub work: usize, pub read_work: usize }

/// 🧾️ The actual source-byte reads, work and at most one delivered entry.
#[derive(Clone, Debug, Default)]
pub struct ZipDirectoryProgress { pub reads: usize, pub items: usize, pub copy_bytes: usize, pub work: usize, pub entry: Option<ZipIndexedEntry>, pub done: bool }

/// 📍️ An entry's owned metadata and ranges into the immutable original archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZipIndexedEntry { name: std::ops::Range<usize>, data: Option<std::ops::Range<usize>>, directory: bool, source_len: usize, local_at: usize, method: u16, crc: u32, compressed_len: u32, raw_len: u32 }
impl ZipIndexedEntry {
    pub fn name_range(&self) -> std::ops::Range<usize> { self.name.clone() }
    pub fn data_range(&self) -> Option<std::ops::Range<usize>> { self.data.clone() }
    pub fn raw_len(&self) -> usize { self.raw_len as usize }
    pub fn compressed_len(&self) -> usize { self.compressed_len as usize }
    pub fn method(&self) -> u16 { self.method }
    pub fn crc(&self) -> u32 { self.crc }
    pub fn is_directory(&self) -> bool { self.directory }
    /// 📥️ Opens this validated indexed file without borrowing its archive.
    pub fn entry_decoder(&self, max_len: usize) -> Result<Option<ZipEntryDecoder>, ZipEntryOpenError> {
        if self.directory { return Ok(None); }
        let range = self.data.as_ref().ok_or(ZipEntryOpenError::Unvalidated)?;
        ZipEntryDecoder::from_index(range.clone(), self.method, self.raw_len as usize, self.crc, max_len).map(Some)
    }
    /// 🔎️ Defers the local-header read until after the caller admits this candidate path.
    pub fn into_range_cursor(self) -> Option<ZipEntryRangeCursor> {
        if self.directory { None } else { Some(ZipEntryRangeCursor { entry: Some(self), bytes: [0; 30], filled: 0, error: None }) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Search, End, Central, Name, Local, Done }

/// 🧭️ A retained directory cursor; the original source stays owned by the caller.
pub struct ZipDirectoryCursor {
    source_len: usize, max_entries: usize, max_raw: usize, raw_total: usize, headers_only: bool,
    phase: Phase, error: Option<ZipDirectoryError>, search: usize, lowest: usize, scan: [u8; 4], scan_len: usize,
    end_at: usize, at: usize, remaining: usize, bytes: [u8; 46], filled: usize,
    name_start: usize, name_len: usize, name_read: usize, next_at: usize, utf: [u8; 4], utf_len: usize, utf_need: usize, last_name: u8,
    local_at: usize, method: u16, crc: u32, compressed_len: u32, raw_len: u32,
}

fn u16_at(bytes: &[u8], at: usize) -> u16 { u16::from_le_bytes([bytes[at], bytes[at + 1]]) }
fn u32_at(bytes: &[u8], at: usize) -> u32 { u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) }

impl ZipDirectoryCursor {
    /// 🪫️ Starts the backwards end-record search without reading or allocating source data.
    pub fn new(source_len: usize, max_entries: usize, max_raw: usize) -> Result<Self, ZipDirectoryError> {
        if source_len < END_RECORD_LEN { return Err(ZipDirectoryError::Truncated); }
        Ok(Self { source_len, max_entries, max_raw, raw_total: 0, headers_only: false, phase: Phase::Search, error: None, search: source_len - END_RECORD_LEN, lowest: source_len.saturating_sub(END_RECORD_LEN + MAX_COMMENT_LEN), scan: [0; 4], scan_len: 0, end_at: 0, at: 0, remaining: 0, bytes: [0; 46], filled: 0, name_start: 0, name_len: 0, name_read: 0, next_at: 0, utf: [0; 4], utf_len: 0, utf_need: 0, last_name: 0, local_at: 0, method: 0, crc: 0, compressed_len: 0, raw_len: 0 })
    }

    /// 📑️ Enumerates and checks the central directory without touching any local header.
    pub fn new_headers(source_len: usize, max_entries: usize, max_raw: usize) -> Result<Self, ZipDirectoryError> {
        let mut cursor = Self::new(source_len, max_entries, max_raw)?; cursor.headers_only = true; Ok(cursor)
    }

    /// 📏️ Bounds the next byte store and, only at an entry boundary, its owned metadata handoff.
    pub const fn next_copy_byte_demand(&self) -> usize {
        match self.phase {
            Phase::Search => 1 + if self.scan_len == 3 { 4 } else { 0 },
            Phase::End => 1,
            Phase::Central => 1 + if self.headers_only && self.filled == 45 { std::mem::size_of::<ZipIndexedEntry>() } else { 0 },
            Phase::Name => 2 + if self.name_read + 1 == self.name_len { std::mem::size_of::<ZipIndexedEntry>() } else { 0 },
            Phase::Local => 1 + if self.filled == 29 { std::mem::size_of::<ZipIndexedEntry>() } else { 0 },
            Phase::Done => 0,
        }
    }
    /// 📬️ Whether the next byte can deliver an owned entry to the caller.
    pub const fn next_entry_may_emit(&self) -> bool {
        match self.phase {
            Phase::Central => self.headers_only && self.filled == 45,
            Phase::Name => self.name_read + 1 == self.name_len,
            Phase::Local => self.filled == 29,
            _ => false,
        }
    }

    /// 📦️ Directory turns and close allocate or release no heap; the owner separately pays for the fixed frame.
    pub const fn next_capacity_byte_demand(&self) -> usize { 0 }
    pub const fn next_close_release_byte_demand(&self) -> usize { 0 }

    /// ⛽️ Quotes the minimum one-byte turn for the caller's source-access cost.
    pub fn next_step_budget(&self, read_work: usize) -> Option<ZipDirectoryBudget> {
        if self.phase == Phase::Done || self.error.is_some() { return None; }
        Some(ZipDirectoryBudget { reads: 1, items: 1, copy_bytes: self.next_copy_byte_demand(), work: read_work.checked_add(1)?, read_work })
    }

    fn fail(&mut self, error: ZipDirectoryError) -> ZipDirectoryError { self.error = Some(error); error }

    fn name_byte(&mut self, byte: u8) -> Result<(), ZipDirectoryError> {
        self.last_name = byte;
        if self.utf_len == 0 {
            if byte < 0x80 { return Ok(()); }
            self.utf_need = match byte { 0xc2..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf4 => 4, _ => return Err(ZipDirectoryError::NameNotUtf8) };
        }
        self.utf[self.utf_len] = byte; self.utf_len += 1;
        if self.utf_len == self.utf_need {
            std::str::from_utf8(&self.utf[..self.utf_len]).map_err(|_| ZipDirectoryError::NameNotUtf8)?;
            self.utf_len = 0; self.utf_need = 0;
        }
        Ok(())
    }

    fn entry(&self, data: Option<std::ops::Range<usize>>) -> ZipIndexedEntry {
        ZipIndexedEntry { name: self.name_start..self.name_start + self.name_len, data, directory: self.last_name == b'/', source_len: self.source_len, local_at: self.local_at, method: self.method, crc: self.crc, compressed_len: self.compressed_len, raw_len: self.raw_len }
    }

    fn admit_raw(&mut self) -> Result<(), ZipDirectoryError> {
        self.raw_total = self.raw_total.checked_add(self.raw_len as usize).filter(|total| *total <= self.max_raw).ok_or(ZipDirectoryError::TooLarge)?;
        Ok(())
    }

    fn next_entry(&mut self) {
        self.remaining -= 1; self.at = self.next_at; self.filled = 0;
        self.phase = if self.remaining == 0 { Phase::Done } else { Phase::Central };
    }

    /// ⏩️ Reads at most the quoted bytes and returns at most one entry; `source` must remain unchanged across turns.
    pub fn advance<S: ByteReadSource + ?Sized>(&mut self, source: &S, budget: ZipDirectoryBudget, continue_work: &mut dyn FnMut() -> bool) -> (ZipDirectoryProgress, Result<(), ZipDirectoryError>) {
        let mut step = ZipDirectoryProgress::default();
        if let Some(error) = self.error { return (step, Err(error)); }
        if source.byte_len() != self.source_len { let error = self.fail(ZipDirectoryError::SourceChanged); return (step, Err(error)); }
        if self.phase == Phase::Done { step.done = true; return (step, Ok(())); }
        let Some(cost) = budget.read_work.checked_add(1) else { let error = self.fail(ZipDirectoryError::InvalidBudget); return (step, Err(error)); };
        while step.reads < budget.reads && step.items < budget.items && budget.work - step.work >= cost && continue_work() {
            let copy = self.next_copy_byte_demand();
            if budget.copy_bytes - step.copy_bytes < copy { break; }
            let index = match self.phase {
                Phase::Search => self.search.checked_add(self.scan_len),
                Phase::End => self.end_at.checked_add(self.filled),
                Phase::Central => self.at.checked_add(self.filled),
                Phase::Name => self.name_start.checked_add(self.name_read),
                Phase::Local => self.local_at.checked_add(self.filled),
                Phase::Done => { step.done = true; break; }
            };
            let Some(byte) = index.and_then(|index| source.byte_at(index)) else { let error = self.fail(ZipDirectoryError::Truncated); return (step, Err(error)); };
            step.reads += 1; step.items += 1; step.copy_bytes += copy; step.work += cost;
            match self.phase {
                Phase::Search => {
                    self.scan[self.scan_len] = byte; self.scan_len += 1;
                    if self.scan_len == 4 {
                        if u32::from_le_bytes(self.scan) == END_OF_CENTRAL_DIRECTORY {
                            self.end_at = self.search; self.bytes[..4].copy_from_slice(&self.scan); self.filled = 4; self.phase = Phase::End;
                        } else if self.search == self.lowest {
                            let error = self.fail(ZipDirectoryError::Signature); return (step, Err(error));
                        } else { self.search -= 1; self.scan_len = 0; }
                    }
                }
                Phase::End => {
                    self.bytes[self.filled] = byte; self.filled += 1;
                    if self.filled == END_RECORD_LEN {
                        let count = u16_at(&self.bytes, 10); let offset = u32_at(&self.bytes, 16);
                        if u16_at(&self.bytes, 4) != 0 || u16_at(&self.bytes, 6) != 0 || count == u16::MAX || offset == u32::MAX {
                            let error = self.fail(ZipDirectoryError::Unsupported); return (step, Err(error));
                        }
                        if usize::from(count) > self.max_entries { let error = self.fail(ZipDirectoryError::TooManyEntries); return (step, Err(error)); }
                        self.remaining = usize::from(count); self.at = offset as usize; self.filled = 0;
                        self.phase = if self.remaining == 0 { Phase::Done } else { Phase::Central };
                    }
                }
                Phase::Central => {
                    self.bytes[self.filled] = byte; self.filled += 1;
                    if self.filled == 46 {
                        if u32_at(&self.bytes, 0) != CENTRAL_HEADER { let error = self.fail(ZipDirectoryError::Signature); return (step, Err(error)); }
                        if u16_at(&self.bytes, 8) & FLAG_ENCRYPTED != 0 { let error = self.fail(ZipDirectoryError::Unsupported); return (step, Err(error)); }
                        self.method = u16_at(&self.bytes, 10); self.crc = u32_at(&self.bytes, 16);
                        self.compressed_len = u32_at(&self.bytes, 20); self.raw_len = u32_at(&self.bytes, 24);
                        let local = u32_at(&self.bytes, 42);
                        if [self.compressed_len, self.raw_len, local].contains(&u32::MAX) { let error = self.fail(ZipDirectoryError::Unsupported); return (step, Err(error)); }
                        self.local_at = local as usize; self.name_len = usize::from(u16_at(&self.bytes, 28));
                        let tail = self.name_len + usize::from(u16_at(&self.bytes, 30)) + usize::from(u16_at(&self.bytes, 32));
                        let Some(name_start) = self.at.checked_add(46) else { let error = self.fail(ZipDirectoryError::Truncated); return (step, Err(error)); };
                        let Some(next_at) = name_start.checked_add(tail).filter(|end| *end <= self.source_len) else { let error = self.fail(ZipDirectoryError::Truncated); return (step, Err(error)); };
                        self.name_start = name_start; self.next_at = next_at; self.name_read = 0; self.utf_len = 0; self.utf_need = 0; self.last_name = 0; self.filled = 0;
                        if self.name_len == 0 && self.headers_only {
                            if let Err(error) = self.admit_raw() { let error = self.fail(error); return (step, Err(error)); }
                            let entry = self.entry(None); self.next_entry(); step.entry = Some(entry); step.done = self.phase == Phase::Done; return (step, Ok(()));
                        }
                        self.phase = if self.name_len == 0 { Phase::Local } else { Phase::Name };
                    }
                }
                Phase::Name => {
                    if let Err(error) = self.name_byte(byte) { let error = self.fail(error); return (step, Err(error)); }
                    self.name_read += 1;
                    if self.name_read == self.name_len {
                        if self.utf_len != 0 { let error = self.fail(ZipDirectoryError::NameNotUtf8); return (step, Err(error)); }
                        if self.last_name == b'/' { let entry = self.entry(None); self.next_entry(); step.entry = Some(entry); step.done = self.phase == Phase::Done; return (step, Ok(())); }
                        if self.headers_only {
                            if let Err(error) = self.admit_raw() { let error = self.fail(error); return (step, Err(error)); }
                            let entry = self.entry(None); self.next_entry(); step.entry = Some(entry); step.done = self.phase == Phase::Done; return (step, Ok(()));
                        }
                        self.filled = 0; self.phase = Phase::Local;
                    }
                }
                Phase::Local => {
                    self.bytes[self.filled] = byte; self.filled += 1;
                    if self.filled == 30 {
                        if u32_at(&self.bytes, 0) != LOCAL_HEADER { let error = self.fail(ZipDirectoryError::Signature); return (step, Err(error)); }
                        let local_tail = 30 + usize::from(u16_at(&self.bytes, 26)) + usize::from(u16_at(&self.bytes, 28));
                        let Some(start) = self.local_at.checked_add(local_tail) else { let error = self.fail(ZipDirectoryError::Truncated); return (step, Err(error)); };
                        let Some(end) = start.checked_add(self.compressed_len as usize).filter(|end| *end <= self.source_len) else { let error = self.fail(ZipDirectoryError::Truncated); return (step, Err(error)); };
                        if let Err(error) = self.admit_raw() { let error = self.fail(error); return (step, Err(error)); }
                        let entry = self.entry(Some(start..end)); self.next_entry(); step.entry = Some(entry); step.done = self.phase == Phase::Done; return (step, Ok(()));
                    }
                }
                Phase::Done => unreachable!(),
            }
            if self.phase == Phase::Done { step.done = true; return (step, Ok(())); }
        }
        (step, Ok(()))
    }
}

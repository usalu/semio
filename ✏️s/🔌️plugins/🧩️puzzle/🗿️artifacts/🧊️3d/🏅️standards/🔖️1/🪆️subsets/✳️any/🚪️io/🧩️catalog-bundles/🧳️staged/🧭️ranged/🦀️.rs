//! 🧭️ Bounded random-access reader for portable ZIP32 stored catalogs.

use super::*;

/// 🔐️ Exact source whose reads validate the same live picker loan and revision.
pub trait RangeSource {
    fn identity(&self) -> u64;
    fn extent(&self) -> usize;
    fn maximum_read(&self) -> usize { CHUNK }
    fn read_at(&mut self, offset: usize, output: &mut [u8]) -> Result<(), &'static str>;
}

fn u16_at(bytes: &[u8], at: usize) -> u16 { u16::from_le_bytes([bytes[at], bytes[at + 1]]) }
fn u32_at(bytes: &[u8], at: usize) -> u32 { u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) }

struct Entry { slot: Option<usize>, local: usize, size: usize, crc: u32, flags: u16, name: String, payload: Range<usize> }
#[derive(Clone, Copy)]
enum Phase { Tail, Search, Central, Name, Local, LocalName, Descriptor, Manifest, Framing, Payload, Ready }

/// 🧳️ A bounded-step ZIP32 catalog reader that never materializes the full archive.
pub struct RangedCatalog<S: StagedPages> {
    source_id: u64, extent: usize, sink: Option<S>, phase: Phase,
    tail: Vec<u8>, tail_start: usize, tail_read: usize, search: usize,
    directory: Range<usize>, position: usize, count: usize, entries: Vec<Entry>, pending: Option<Entry>,
    manifest: Vec<u8>, fragment: Option<Value>, index: usize, offset: usize, frame: usize, second: bool,
    crc: Crc32, writer: Option<ByteTreeWriter>, references: Vec<(usize, ByteReference)>, completed: usize, total: usize,
}

impl<S: StagedPages> RangedCatalog<S> {
    /// 🌱️ Captures source identity and a fixed-size ZIP tail buffer before any read.
    pub fn new(source: &impl RangeSource, sink: S) -> Result<Self, &'static str> {
        let mut guard = StageGuard(Some(sink));
        let extent = source.extent();
        if !(22..=MAX_ARCHIVE).contains(&extent) { return Err("catalog-archive-budget-exceeded"); }
        let tail_len = extent.min(22 + u16::MAX as usize);
        Ok(Self { source_id: source.identity(), extent, sink: guard.0.take(), phase: Phase::Tail,
            tail: vec![0; tail_len], tail_start: extent - tail_len, tail_read: 0, search: 0,
            directory: 0..0, position: 0, count: 0, entries: Vec::new(), pending: None,
            manifest: Vec::new(), fragment: None, index: 0, offset: 0, frame: 0, second: true,
            crc: Crc32::new(), writer: None, references: Vec::new(), completed: 0, total: 0 })
    }

    /// 📊️ Reports processed attachment bytes and the validated total.
    pub fn progress(&self) -> (usize, usize) { (self.completed, self.total) }

    fn current(&self, source: &impl RangeSource) -> bool { self.source_id == source.identity() && self.extent == source.extent() }

    /// ⏭️ Performs at most one bounded source read or 4,096 end-record comparisons.
    pub fn advance(&mut self, source: &mut impl RangeSource) -> Result<bool, &'static str> {
        if self.sink.is_none() { return Err("catalog-staging-closed"); }
        if !self.current(source) { self.cancel(); return Err("catalog-source-changed"); }
        let result = self.step(source);
        if matches!(result, Err("source-not-funded")) { return Ok(false); }
        if result.is_err() { self.cancel(); }
        result
    }

    fn step(&mut self, source: &mut impl RangeSource) -> Result<bool, &'static str> {
        match self.phase {
            Phase::Tail => {
                let end = (self.tail_read + source.maximum_read().clamp(64, CHUNK)).min(self.tail.len());
                source.read_at(self.tail_start + self.tail_read, &mut self.tail[self.tail_read..end])?;
                self.tail_read = end;
                if end == self.tail.len() { self.search = end - 22; self.phase = Phase::Search; }
            }
            Phase::Search => {
                let mut left = 4096;
                loop {
                    let at = self.search;
                    if u32_at(&self.tail, at) == 0x0605_4b50 && self.tail.len() - at - 22 == u16_at(&self.tail, at + 20) as usize {
                        if u16_at(&self.tail, at + 4) != 0 || u16_at(&self.tail, at + 6) != 0 || u16_at(&self.tail, at + 8) != u16_at(&self.tail, at + 10) { return Err("invalid-catalog-archive"); }
                        let count = u16_at(&self.tail, at + 10) as usize;
                        let size = u32_at(&self.tail, at + 12) as usize;
                        let offset = u32_at(&self.tail, at + 16) as usize;
                        if !(2..=bundle::MAX_SOURCES + 1).contains(&count) || size == u32::MAX as usize || offset == u32::MAX as usize { return Err("invalid-catalog-archive-members"); }
                        let end = offset.checked_add(size).filter(|end| *end <= self.tail_start + at).ok_or("invalid-catalog-archive")?;
                        if count > size / 46 { return Err("invalid-catalog-archive"); }
                        self.directory = offset..end; self.position = offset; self.count = count; self.phase = Phase::Central; break;
                    }
                    if at == 0 { return Err("invalid-catalog-archive"); }
                    self.search -= 1; left -= 1; if left == 0 { break; }
                }
            }
            Phase::Central => {
                if self.entries.len() == self.count {
                    if self.position != self.directory.end { return Err("invalid-catalog-archive"); }
                    self.index = 0; self.phase = Phase::Local;
                    return Ok(false);
                }
                if self.position.checked_add(46).filter(|end| *end <= self.directory.end).is_none() { return Err("invalid-catalog-archive"); }
                let mut header = [0; 46]; source.read_at(self.position, &mut header)?;
                if u32_at(&header, 0) != 0x0201_4b50 { return Err("invalid-catalog-archive"); }
                let flags = u16_at(&header, 8);
                let size = u32_at(&header, 20) as usize;
                let original = u32_at(&header, 24) as usize;
                let name_len = u16_at(&header, 28) as usize;
                if flags & !0x0808 != 0 || u16_at(&header, 10) != 0 || size != original || size == u32::MAX as usize || name_len == 0 || name_len > 64 || u16_at(&header, 30) != 0 || u16_at(&header, 32) != 0 || u16_at(&header, 34) != 0 { return Err("invalid-catalog-archive-member"); }
                if self.position.checked_add(46 + name_len).filter(|end| *end <= self.directory.end).is_none() { return Err("invalid-catalog-archive"); }
                self.pending = Some(Entry { slot: None, local: u32_at(&header, 42) as usize, size, crc: u32_at(&header, 16), flags, name: String::new(), payload: 0..name_len });
                self.phase = Phase::Name;
            }
            Phase::Name => {
                let entry = self.pending.as_mut().ok_or("invalid-catalog-archive")?;
                let mut name = vec![0; entry.payload.end]; source.read_at(self.position + 46, &mut name)?;
                entry.name = String::from_utf8(name).map_err(|_| "invalid-catalog-archive-member")?;
                if self.entries.is_empty() {
                    if entry.name != bundle::JSON_ENTRY || entry.size > super::super::CATALOG_MANIFEST_BYTES { return Err("invalid-catalog-archive-member"); }
                } else {
                    let url = format!("semio-catalog:{}", entry.name);
                    let slot = bundle::referenced_slot(&url)?.ok_or("invalid-catalog-archive-member")?;
                    if self.entries.last().and_then(|entry| entry.slot).is_some_and(|prior| slot <= prior) || entry.size == 0 { return Err("invalid-catalog-archive-order"); }
                    entry.slot = Some(slot);
                    self.total = self.total.checked_add(entry.size).filter(|total| *total <= MAX_ARCHIVE).ok_or("catalog-archive-budget-exceeded")?;
                }
                self.position += 46 + entry.name.len();
                self.entries.push(self.pending.take().unwrap()); self.phase = Phase::Central;
            }
            Phase::Local => {
                if self.index == self.entries.len() { self.index = 0; self.phase = Phase::Manifest; return Ok(false); }
                let entry = &mut self.entries[self.index];
                if entry.local.checked_add(30).filter(|end| *end <= self.directory.start).is_none() { return Err("invalid-catalog-archive"); }
                let mut header = [0; 30]; source.read_at(entry.local, &mut header)?;
                if u32_at(&header, 0) != 0x0403_4b50 || u16_at(&header, 6) != entry.flags || u16_at(&header, 8) != 0 || u16_at(&header, 26) as usize != entry.name.len() || u16_at(&header, 28) != 0 { return Err("invalid-catalog-archive-member"); }
                if entry.flags & 8 == 0 && (u32_at(&header, 14) != entry.crc || u32_at(&header, 18) as usize != entry.size || u32_at(&header, 22) as usize != entry.size) { return Err("invalid-catalog-archive-member"); }
                let start = entry.local.checked_add(30 + entry.name.len()).ok_or("invalid-catalog-archive")?;
                let end = start.checked_add(entry.size).filter(|end| *end <= self.directory.start).ok_or("invalid-catalog-archive")?;
                entry.payload = start..end; self.phase = Phase::LocalName;
            }
            Phase::LocalName => {
                let entry = &self.entries[self.index];
                let mut name = vec![0; entry.name.len()]; source.read_at(entry.local + 30, &mut name)?;
                if name != entry.name.as_bytes() { return Err("invalid-catalog-archive-member"); }
                if entry.flags & 8 != 0 { self.phase = Phase::Descriptor; } else { self.index += 1; self.phase = Phase::Local; }
            }
            Phase::Descriptor => {
                let entry = &self.entries[self.index];
                let available = self.directory.start.saturating_sub(entry.payload.end);
                if available < 12 { return Err("invalid-catalog-archive-member"); }
                let size = available.min(16); let mut descriptor = [0; 16]; source.read_at(entry.payload.end, &mut descriptor[..size])?;
                let matches = |at: usize| size >= at + 12 && u32_at(&descriptor, at) == entry.crc && u32_at(&descriptor, at + 4) as usize == entry.size && u32_at(&descriptor, at + 8) as usize == entry.size;
                if !(matches(0) || (u32_at(&descriptor, 0) == 0x0807_4b50 && matches(4))) { return Err("invalid-catalog-archive-member"); }
                self.index += 1; self.phase = Phase::Local;
            }
            Phase::Manifest => {
                let entry = &self.entries[0];
                if self.offset < entry.size {
                    let size = (entry.size - self.offset).min(source.maximum_read().clamp(64, CHUNK)); let mut chunk = vec![0; size]; source.read_at(entry.payload.start + self.offset, &mut chunk)?;
                    self.crc.update(&chunk); self.manifest.extend_from_slice(&chunk); self.offset += size;
                } else {
                    if self.crc.value() != entry.crc { return Err("invalid-catalog-archive-checksum"); }
                    let text = std::str::from_utf8(&self.manifest).map_err(|_| "invalid-catalog-archive-manifest")?;
                    let mut fragment = parse(text, JsonMemberPolicy::Reject).map_err(|_| "invalid-catalog-archive-manifest")?;
                    if fragment.get("schema").and_then(Value::as_str) != Some("manifest") { return Err("invalid-catalog-archive-schema"); }
                    let kinds = fragment.get_mut("objectKinds").and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-kind")?;
                    let [kind] = kinds.as_mut_slice() else { return Err("invalid-catalog-archive-kind"); };
                    let rows = kind.get_mut("representations").and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-representations")?;
                    if rows.len() > bundle::MAX_SOURCES { return Err("representation-budget-exceeded"); }
                    let mut next = 1;
                    for (index, row) in rows.iter().enumerate() {
                        let url = row.get("url").and_then(Value::as_str).ok_or("invalid-catalog-asset-url")?;
                        match bundle::referenced_slot(url)? {
                            Some(slot) if slot != index => return Err("misplaced-catalog-asset-reference"),
                            Some(slot) if self.entries.get(next).and_then(|entry| entry.slot) == Some(slot) => next += 1,
                            Some(_) => return Err("missing-catalog-asset"),
                            None => bundle::validate_unattached_url(url)?,
                        }
                    }
                    if next != self.entries.len() { return Err("unreferenced-catalog-asset"); }
                    self.fragment = Some(fragment); self.manifest.clear(); self.index = 1; self.offset = 0; self.crc = Crc32::new(); self.phase = Phase::Framing;
                }
            }
            Phase::Framing => {
                let entry = &self.entries[self.index];
                if self.frame == 0 {
                    if entry.size < 20 { return Err("invalid-catalog-glb"); }
                    let mut header = [0; 20]; source.read_at(entry.payload.start, &mut header)?;
                    if &header[..4] != b"glTF" || u32_at(&header, 4) != 2 || u32_at(&header, 8) as usize != entry.size || &header[16..20] != b"JSON" { return Err("invalid-catalog-glb"); }
                    let size = u32_at(&header, 12) as usize;
                    if size == 0 || size % 4 != 0 || size > entry.size - 20 { return Err("invalid-catalog-glb"); }
                    self.frame = 20 + size;
                } else if self.frame < entry.size {
                    if entry.size - self.frame < 8 { return Err("invalid-catalog-glb"); }
                    let mut header = [0; 8]; source.read_at(entry.payload.start + self.frame, &mut header)?;
                    let size = u32_at(&header, 0) as usize;
                    if size % 4 != 0 || size > entry.size - self.frame - 8 || &header[4..8] == b"JSON" || (&header[4..8] == b"BIN\0" && !self.second) { return Err("invalid-catalog-glb"); }
                    self.frame += 8 + size; self.second = false;
                } else { self.writer = Some(ByteTreeWriter::default()); self.phase = Phase::Payload; }
            }
            Phase::Payload => {
                let entry = &self.entries[self.index];
                if self.offset < entry.size {
                    let size = (entry.size - self.offset).min(source.maximum_read().clamp(64, CHUNK)); let mut chunk = vec![0; size]; source.read_at(entry.payload.start + self.offset, &mut chunk)?;
                    self.crc.update(&chunk); let sink = self.sink.as_mut().ok_or("catalog-staging-closed")?; let mut failure = None;
                    self.writer.as_mut().ok_or("catalog-staging-closed")?.push(&chunk, &mut |hash, bytes| { if failure.is_none() { failure = sink.put(hash, bytes).err(); } }).map_err(|_| "catalog-asset-budget-exceeded")?;
                    if let Some(error) = failure { return Err(error); }
                    self.offset += size; self.completed += size;
                } else {
                    if self.crc.value() != entry.crc { return Err("invalid-catalog-archive-checksum"); }
                    let sink = self.sink.as_mut().ok_or("catalog-staging-closed")?; let mut failure = None;
                    let reference = self.writer.take().ok_or("catalog-staging-closed")?.finish(&mut |hash, bytes| { if failure.is_none() { failure = sink.put(hash, bytes).err(); } }).map_err(|_| "catalog-asset-budget-exceeded")?;
                    if let Some(error) = failure { return Err(error); }
                    self.references.push((entry.slot.ok_or("invalid-catalog-archive-member")?, reference));
                    self.index += 1; self.offset = 0; self.frame = 0; self.second = true; self.crc = Crc32::new();
                    self.phase = if self.index == self.entries.len() { Phase::Ready } else { Phase::Framing };
                }
            }
            Phase::Ready => return Ok(true),
        }
        Ok(matches!(self.phase, Phase::Ready))
    }

    /// 🛑️ Releases this operation's temporary page holder.
    pub fn cancel(&mut self) { if let Some(mut sink) = self.sink.take() { sink.rollback(); } }

    /// 📤️ Transfers a complete unpublished catalog while the original source remains live.
    pub fn take(mut self, source: &impl RangeSource) -> Result<PreparedCatalog<S>, &'static str> {
        if !self.current(source) { return Err("catalog-source-changed"); }
        if self.sink.is_none() || !matches!(self.phase, Phase::Ready) { return Err("catalog-staging-incomplete"); }
        let fragment = self.fragment.as_mut().ok_or("invalid-catalog-archive-manifest")?;
        let rows = fragment.get_mut("objectKinds").and_then(Value::as_array_mut).and_then(|kinds| kinds.first_mut()).and_then(|kind| kind.get_mut("representations")).and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-representations")?;
        for (slot, reference) in &self.references {
            let line = StoredReference::line(&[(*reference).into()]).ok_or("invalid-catalog-asset-reference")?;
            *rows[*slot].get_mut("url").ok_or("invalid-catalog-asset-url")? = Value::String(format!("semio-blob:{line}"));
        }
        Ok(PreparedCatalog { fragment: self.fragment.take().unwrap(), sink: self.sink.take() })
    }
}
impl<S: StagedPages> Drop for RangedCatalog<S> { fn drop(&mut self) { if let Some(sink) = self.sink.as_mut() { sink.rollback(); } } }

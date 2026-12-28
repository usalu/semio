//! 🧳️ Retained stored ZIP member staging for a portable Puzzle3D catalog.

use std::collections::BTreeMap;
use std::ops::Range;
use semio_framework_pack_json::{JsonMemberPolicy, Value, parse};
use semio_framework_replication_mutation::{ByteReference, ByteTreeWriter, StoredReference};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{Crc32, close_zip_directory, crc32, open_zip_directory, plan_zip_entry};
use super::bundle;

#[path = "🧭️ranged/🦀️.rs"]
pub mod ranged;

const CHUNK: usize = 65_536;
const MAX_ARCHIVE: usize = 1 << 30;

/// 🫙️ Temporarily holds exact content-addressed pages until publication transfers their custody.
pub trait StagedPages {
    fn put(&mut self, hash: [u8; 32], bytes: Vec<u8>) -> Result<(), &'static str>;
    fn rollback(&mut self);
}

struct Member { slot: usize, payload: Range<usize>, crc: u32 }
struct StageGuard<S: StagedPages>(Option<S>);
impl<S: StagedPages> Drop for StageGuard<S> {
    fn drop(&mut self) { if let Some(sink) = self.0.as_mut() { sink.rollback(); } }
}

/// 📦️ A reader that advances against the same contiguous source allocation in bounded chunks.
///
/// 🔐️ The caller must separately validate its original-media loan and revision for every turn;
/// address and extent alone are not authorization and cannot identify recycled allocations.
pub struct StagedCatalog<S: StagedPages> {
    source_address: usize, source_len: usize, sink: Option<S>, fragment: Value, members: Vec<Member>, index: usize,
    frame: usize, framing: bool, second: bool, offset: usize, crc: Crc32,
    writer: Option<ByteTreeWriter>, references: Vec<(usize, ByteReference)>, completed: usize, total: usize, failed: bool,
}

impl<S: StagedPages> StagedCatalog<S> {
    /// 📥️ Validates the bounded roster, manifest and attachment bindings before staging pages.
    pub fn new(source: &[u8], sink: S) -> Result<Self, &'static str> {
        let mut guard = StageGuard(Some(sink));
        if source.len() > MAX_ARCHIVE { return Err("catalog-archive-budget-exceeded"); }
        let directory = open_zip_directory(source).map_err(|_| "invalid-catalog-archive")?;
        if !(2..=bundle::MAX_SOURCES + 1).contains(&directory.count) { return Err("invalid-catalog-archive-members"); }
        let mut position = directory.offset;
        let mut members = BTreeMap::new();
        let mut fragment = None;
        let mut previous = None;
        for ordinal in 0..directory.count {
            let (entry, next) = plan_zip_entry(source, position).map_err(|_| "invalid-catalog-archive")?;
            position = next;
            if entry.deflated || entry.payload.end > directory.offset || entry.payload.len() != entry.uncompressed_size { return Err("invalid-catalog-archive-member"); }
            if ordinal == 0 {
                if entry.name != bundle::JSON_ENTRY || entry.uncompressed_size > super::CATALOG_MANIFEST_BYTES { return Err("invalid-catalog-archive-member"); }
                let bytes = &source[entry.payload];
                if crc32(bytes) != entry.crc { return Err("invalid-catalog-archive-checksum"); }
                let text = std::str::from_utf8(bytes).map_err(|_| "invalid-catalog-archive-manifest")?;
                fragment = Some(parse(text, JsonMemberPolicy::Reject).map_err(|_| "invalid-catalog-archive-manifest")?);
            } else {
                let url = format!("semio-catalog:{}", entry.name);
                let slot = bundle::referenced_slot(&url)?.ok_or("invalid-catalog-archive-member")?;
                if previous.is_some_and(|prior| slot <= prior) { return Err("invalid-catalog-archive-order"); }
                previous = Some(slot);
                if entry.uncompressed_size == 0 || entry.uncompressed_size > MAX_ARCHIVE { return Err("catalog-asset-budget-exceeded"); }
                members.insert(slot, Member { slot, payload: entry.payload, crc: entry.crc });
            }
        }
        close_zip_directory(&directory, position).map_err(|_| "invalid-catalog-archive")?;
        let mut fragment = fragment.ok_or("invalid-catalog-archive-manifest")?;
        if fragment.get("schema").and_then(Value::as_str) != Some("manifest") { return Err("invalid-catalog-archive-schema"); }
        let kinds = fragment.get_mut("objectKinds").and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-kind")?;
        let [kind] = kinds.as_mut_slice() else { return Err("invalid-catalog-archive-kind"); };
        let rows = kind.get_mut("representations").and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-representations")?;
        if rows.len() > bundle::MAX_SOURCES { return Err("representation-budget-exceeded"); }
        let mut ordered = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            let url = row.get("url").and_then(Value::as_str).ok_or("invalid-catalog-asset-url")?;
            match bundle::referenced_slot(url)? {
                Some(slot) if slot != index => return Err("misplaced-catalog-asset-reference"),
                Some(slot) => ordered.push(members.remove(&slot).ok_or("missing-catalog-asset")?),
                None => bundle::validate_unattached_url(url)?,
            }
        }
        if !members.is_empty() || ordered.is_empty() { return Err("unreferenced-catalog-asset"); }
        let total = ordered.iter().try_fold(0usize, |total, member| total.checked_add(member.payload.len()).filter(|total| *total <= MAX_ARCHIVE)).ok_or("catalog-archive-budget-exceeded")?;
        Ok(Self { source_address: source.as_ptr() as usize, source_len: source.len(), sink: guard.0.take(), fragment, members: ordered, index: 0, frame: 0, framing: true, second: true, offset: 0, crc: Crc32::new(), writer: None, references: Vec::new(), completed: 0, total, failed: false })
    }

    /// 📊️ Reports completed content bytes and the total attachment extent.
    pub fn progress(&self) -> (usize, usize) { (self.completed, self.total) }

    /// ⏭️ Advances one bounded header or content chunk against the live caller-validated source.
    pub fn advance(&mut self, source: &[u8]) -> Result<bool, &'static str> {
        if self.failed { return Err("catalog-staging-closed"); }
        if !self.matches(source) { self.cancel(); return Err("catalog-source-changed"); }
        let result = self.step(source);
        if result.is_err() { self.cancel(); }
        result
    }

    fn matches(&self, source: &[u8]) -> bool { source.len() == self.source_len && source.as_ptr() as usize == self.source_address }

    fn step(&mut self, source: &[u8]) -> Result<bool, &'static str> {
        if self.index == self.members.len() { return Ok(true); }
        let member = &self.members[self.index];
        let bytes = &source[member.payload.clone()];
        if self.framing {
            if self.frame == 0 {
                let header = bytes.get(..20).ok_or("invalid-catalog-glb")?;
                if &header[..4] != b"glTF" || header[4..8] != 2u32.to_le_bytes() || header[8..12] != (bytes.len() as u32).to_le_bytes() || &header[16..20] != b"JSON" { return Err("invalid-catalog-glb"); }
                let len = u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize;
                if len == 0 || len % 4 != 0 || len > bytes.len() - 20 { return Err("invalid-catalog-glb"); }
                self.frame = 20 + len;
            } else if self.frame < bytes.len() {
                let header = bytes.get(self.frame..self.frame + 8).ok_or("invalid-catalog-glb")?;
                let len = u32::from_le_bytes(header[..4].try_into().unwrap()) as usize;
                if len % 4 != 0 || len > bytes.len() - self.frame - 8 || &header[4..8] == b"JSON" || (&header[4..8] == b"BIN\0" && !self.second) { return Err("invalid-catalog-glb"); }
                self.frame += 8 + len;
                self.second = false;
            } else {
                self.framing = false;
                self.writer = Some(ByteTreeWriter::default());
            }
            return Ok(false);
        }
        if self.offset < bytes.len() {
            let end = (self.offset + CHUNK).min(bytes.len());
            let chunk = &bytes[self.offset..end];
            self.crc.update(chunk);
            let sink = self.sink.as_mut().ok_or("catalog-staging-closed")?;
            let mut failure = None;
            self.writer.as_mut().ok_or("catalog-staging-closed")?.push(chunk, &mut |hash, bytes| {
                if failure.is_none() { failure = sink.put(hash, bytes).err(); }
            }).map_err(|_| "catalog-asset-budget-exceeded")?;
            if let Some(error) = failure { return Err(error); }
            self.completed += end - self.offset;
            self.offset = end;
            return Ok(false);
        }
        if self.crc.value() != member.crc { return Err("invalid-catalog-archive-checksum"); }
        let sink = self.sink.as_mut().ok_or("catalog-staging-closed")?;
        let mut failure = None;
        let reference = self.writer.take().ok_or("catalog-staging-closed")?.finish(&mut |hash, bytes| {
            if failure.is_none() { failure = sink.put(hash, bytes).err(); }
        }).map_err(|_| "catalog-asset-budget-exceeded")?;
        if let Some(error) = failure { return Err(error); }
        self.references.push((member.slot, reference));
        self.index += 1; self.frame = 0; self.framing = true; self.second = true; self.offset = 0; self.crc = Crc32::new();
        Ok(self.index == self.members.len())
    }

    /// 🛑️ Releases this import's staged holder without publishing its catalog.
    pub fn cancel(&mut self) {
        if let Some(mut sink) = self.sink.take() { sink.rollback(); }
        self.failed = true;
    }

    /// 📤️ Transfers a complete unpublished catalog and its temporary page holder after source revalidation.
    pub fn take(mut self, source: &[u8]) -> Result<PreparedCatalog<S>, &'static str> {
        if !self.matches(source) { return Err("catalog-source-changed"); }
        if self.failed || self.index != self.members.len() { return Err("catalog-staging-incomplete"); }
        let rows = self.fragment.get_mut("objectKinds").and_then(Value::as_array_mut).and_then(|kinds| kinds.first_mut()).and_then(|kind| kind.get_mut("representations")).and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-representations")?;
        for (slot, reference) in &self.references {
            let line = StoredReference::line(&[(*reference).into()]).ok_or("invalid-catalog-asset-reference")?;
            *rows[*slot].get_mut("url").ok_or("invalid-catalog-asset-url")? = Value::String(format!("semio-blob:{line}"));
        }
        Ok(PreparedCatalog { fragment: std::mem::replace(&mut self.fragment, Value::Null), sink: self.sink.take() })
    }
}

impl<S: StagedPages> Drop for StagedCatalog<S> {
    fn drop(&mut self) { if let Some(sink) = self.sink.as_mut() { sink.rollback(); } }
}

/// 📋️ Holds staged roots until an atomic publication accepts their custody.
pub struct PreparedCatalog<S: StagedPages> { fragment: Value, sink: Option<S> }
impl<S: StagedPages> PreparedCatalog<S> {
    /// 🪢️ Publishes only through the caller's atomic catalog-and-custody operation.
    pub fn publish<T>(mut self, publish: impl FnOnce(&Value, &mut S) -> Result<T, &'static str>) -> Result<T, &'static str> {
        let result = publish(&self.fragment, self.sink.as_mut().ok_or("catalog-staging-closed")?);
        if result.is_ok() { self.sink.take(); }
        result
    }
}
impl<S: StagedPages> Drop for PreparedCatalog<S> {
    fn drop(&mut self) { if let Some(sink) = self.sink.as_mut() { sink.rollback(); } }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

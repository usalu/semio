//! 🔎️ Bounded, resumable expected-edge metadata. It grants no Source authority.

const MAGIC: &[u8; 4] = b"EQM1";
/// 📐️ Maximum complete query metadata bytes.
pub const MAXIMUM_METADATA_BYTES: usize = 4096;
const MAXIMUM_TEXT_BYTES: usize = 256;

/// 🎯️ Expected edge data. The separate host Source context provides authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeQueryMetadataRef<'a> {
    pub parent: &'a str, pub owner: &'a str, pub slot: &'a str, pub entry: &'a str, pub child: &'a str, pub artifact: &'a str, pub kind: &'a str, pub standard: &'a str, pub subset: &'a str, pub operation: &'a str,
    pub pack_sha256: &'a [u8; 32], pub spr_sha256: &'a [u8; 32], pub generation: u64, pub entry_index: u32,
}
impl EdgeQueryMetadataRef<'_> {
    /// 📏️ Checks bounded canonical field shapes without authorizing them.
    pub fn is_well_formed(&self) -> bool {
        self.owner.len() <= MAXIMUM_TEXT_BYTES && self.generation <= 9_007_199_254_740_991 && [self.parent, self.slot, self.entry, self.child, self.artifact, self.kind, self.standard, self.subset, self.operation].iter().all(|text| !text.is_empty() && text.len() <= MAXIMUM_TEXT_BYTES)
    }
}

/// 🧱️ Inline complete metadata encoding.
pub struct EdgeQueryMetadataFrame { bytes: [u8; MAXIMUM_METADATA_BYTES], len: usize }
impl EdgeQueryMetadataFrame {
    /// 📦️ Encodes one bounded expected-edge value.
    pub fn new(value: &EdgeQueryMetadataRef<'_>) -> Option<Self> {
        if !value.is_well_formed() { return None }
        let mut frame = Self { bytes: [0; MAXIMUM_METADATA_BYTES], len: 0 }; frame.put(MAGIC);
        for text in [value.parent, value.owner, value.slot, value.entry, value.child, value.artifact, value.kind, value.standard, value.subset, value.operation] { frame.text(text); }
        frame.put(value.pack_sha256); frame.put(value.spr_sha256); frame.put(&value.generation.to_be_bytes()); frame.put(&value.entry_index.to_be_bytes()); Some(frame)
    }
    fn put(&mut self, data: &[u8]) { let end = self.len + data.len(); self.bytes[self.len..end].copy_from_slice(data); self.len = end; }
    fn text(&mut self, value: &str) { self.put(&(value.len() as u16).to_be_bytes()); self.put(value.as_bytes()); }
    /// 🧾️ Borrows the exact canonical frame.
    pub fn as_bytes(&self) -> &[u8] { &self.bytes[..self.len] }
}

/// ⏩️ Non-borrowing cursor; the caller pins immutable input to the actual Source and funds each step.
pub struct EdgeQueryMetadataCursor { address: usize, length: usize, offset: usize, phase: u8, fields: [(usize, usize); 10], pack: usize, spr: usize, generation: u64, entry_index: u32 }
impl EdgeQueryMetadataCursor {
    /// 🌱️ Records the exact input identity without reading any field.
    pub fn new(bytes: &[u8]) -> Self { Self { address: bytes.as_ptr() as usize, length: bytes.len(), offset: 0, phase: 0, fields: [(0, 0); 10], pack: 0, spr: 0, generation: 0, entry_index: 0 } }
    fn same(&self, bytes: &[u8]) -> bool { self.address == bytes.as_ptr() as usize && self.length == bytes.len() && bytes.len() <= MAXIMUM_METADATA_BYTES }
    /// 💰️ Quotes the byte extent of the next field; the caller funds it before advancing.
    pub fn next_cost(&self, bytes: &[u8]) -> Option<usize> {
        if !self.same(bytes) { return None }
        let size = match self.phase {
            0 => 4,
            1..=10 => { let header = bytes.get(self.offset..self.offset.checked_add(2)?)?; let len = u16::from_be_bytes(header.try_into().ok()?) as usize; if len > MAXIMUM_TEXT_BYTES { return None } 2 + len },
            11 | 12 => 32, 13 => 8, 14 => 4, 15 => return Some(0), _ => return None,
        };
        bytes.get(self.offset..self.offset.checked_add(size)?)?; Some(size)
    }
    /// 🚦️ Advances one quoted field; a complete result still needs a funded view.
    pub fn advance(&mut self, bytes: &[u8]) -> Option<bool> {
        let size = self.next_cost(bytes)?; if self.phase == 15 { return (self.offset == bytes.len()).then_some(true) }
        let start = self.offset; let end = start.checked_add(size)?; let field = bytes.get(start..end)?;
        match self.phase {
            0 => if field != MAGIC { return None },
            1..=10 => { std::str::from_utf8(&field[2..]).ok()?; self.fields[(self.phase - 1) as usize] = (start + 2, end); },
            11 => self.pack = start, 12 => self.spr = start,
            13 => self.generation = u64::from_be_bytes(field.try_into().ok()?), 14 => self.entry_index = u32::from_be_bytes(field.try_into().ok()?), _ => return None,
        }
        self.offset = end; self.phase += 1;
        if self.phase == 15 && self.offset != bytes.len() { return None }
        Some(self.phase == 15)
    }
    /// 💰️ Quotes the full bounded revalidation before lending a complete view.
    pub fn view_cost(&self, bytes: &[u8]) -> Option<usize> { (self.same(bytes) && self.phase == 15 && self.offset == bytes.len()).then_some(bytes.len()) }
    /// 📖️ Lends fields only from the same complete, funded and structurally valid input.
    pub fn view<'a>(&self, bytes: &'a [u8]) -> Option<EdgeQueryMetadataRef<'a>> {
        self.view_cost(bytes)?;
        let field = |index: usize| { let (start, end) = self.fields[index]; std::str::from_utf8(bytes.get(start..end)?).ok() };
        let value = EdgeQueryMetadataRef { parent: field(0)?, owner: field(1)?, slot: field(2)?, entry: field(3)?, child: field(4)?, artifact: field(5)?, kind: field(6)?, standard: field(7)?, subset: field(8)?, operation: field(9)?, pack_sha256: bytes.get(self.pack..self.pack.checked_add(32)?)?.try_into().ok()?, spr_sha256: bytes.get(self.spr..self.spr.checked_add(32)?)?.try_into().ok()?, generation: self.generation, entry_index: self.entry_index };
        value.is_well_formed().then_some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_matches_portable_wire_and_advances_one_bounded_field() {
        let v: serde_json::Value = serde_json::from_str(include_str!("edge-query-metadata.json")).unwrap();
        let q = &v["query"]; let target = &q["target"]; let d = &target["dialect"];
        let text = |key| q[key].as_str().unwrap();
        let input = EdgeQueryMetadataRef { parent: text("parentArtifactId"), owner: text("owner"), slot: text("slot"), entry: text("entryId"), child: text("childId"), artifact: target["artifactId"].as_str().unwrap(), kind: d["artifactKind"].as_str().unwrap(), standard: d["standard"].as_str().unwrap(), subset: d["subset"].as_str().unwrap(), operation: text("operationId"), pack_sha256: &[0xaa;32], spr_sha256: &[0xbb;32], generation: q["sourceGeneration"].as_u64().unwrap(), entry_index: q["entryIndex"].as_u64().unwrap() as u32 };
        let frame = EdgeQueryMetadataFrame::new(&input).unwrap();
        assert_eq!(frame.as_bytes().iter().map(|b| format!("{b:02x}")).collect::<String>(), v["hex"].as_str().unwrap());
        let mut cursor = EdgeQueryMetadataCursor::new(frame.as_bytes());
        while !cursor.advance(frame.as_bytes()).unwrap() { assert!(cursor.next_cost(frame.as_bytes()).unwrap() <= 258); }
        assert_eq!(cursor.view_cost(frame.as_bytes()), Some(frame.as_bytes().len()));
        assert_eq!(cursor.view(frame.as_bytes()), Some(input));
        let mut truncated = EdgeQueryMetadataCursor::new(&frame.as_bytes()[..frame.as_bytes().len()-1]);
        while let Some(false) = truncated.advance(&frame.as_bytes()[..frame.as_bytes().len()-1]) {}
        assert!(truncated.view(&frame.as_bytes()[..frame.as_bytes().len()-1]).is_none());
    }
}

//! 🔒️ Bounded protected Source metadata; a decoded value is not authority.

const MAGIC: &[u8; 4] = b"SQH1";
/// 📐️ Maximum complete Source context bytes.
pub const MAXIMUM_CONTEXT_BYTES: usize = 2048;
const MAXIMUM_TEXT_BYTES: usize = 256;
const MAXIMUM_COUNTER: u64 = 9_007_199_254_740_991;

/// 📍️ Exact source metadata from the host-owned parent guard and staged pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeSourceContextRef<'a> {
    pub space: &'a str, pub document: &'a str, pub db_document: &'a str, pub actor: &'a str, pub operation: &'a str,
    pub authority_generation: u64, pub head_seq: u64, pub commit_seq: u64, pub chain_hash: &'a [u8; 32], pub epoch: u64, pub head_edit_id: Option<&'a str>,
    pub pack_sha256: &'a [u8; 32], pub spr_sha256: &'a [u8; 32],
}
impl<'a> EdgeSourceContextRef<'a> {
    /// 📏️ Checks complete bounded values without claiming their origin.
    pub fn is_well_formed(&self) -> bool {
        let texts = [self.space, self.document, self.db_document, self.actor, self.operation];
        let frontier = match (self.head_seq, self.commit_seq, self.head_edit_id) {
            (0, 0, None) => *self.chain_hash == [0; 32],
            (head, commit, Some(edit)) if head > 0 && commit > 0 && commit <= head => !edit.is_empty() && edit.len() <= MAXIMUM_TEXT_BYTES && *self.chain_hash != [0; 32],
            _ => false,
        };
        texts.iter().all(|text| !text.is_empty() && text.len() <= MAXIMUM_TEXT_BYTES) && [self.authority_generation, self.head_seq, self.commit_seq, self.epoch].iter().all(|value| *value <= MAXIMUM_COUNTER) && frontier
    }
    /// 🔎️ Borrows one complete, canonical bounded frame.
    pub fn read(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() > MAXIMUM_CONTEXT_BYTES { return None }
        let mut r = Reader { bytes, offset: 0 };
        if r.take(4)? != MAGIC { return None }
        let space = r.text()?; let document = r.text()?; let db_document = r.text()?; let actor = r.text()?; let operation = r.text()?;
        let authority_generation = r.u64()?; let head_seq = r.u64()?; let commit_seq = r.u64()?; let chain_hash = r.take(32)?.try_into().ok()?; let epoch = r.u64()?;
        let head_edit_id = match r.take(1)?[0] { 0 => None, 1 => Some(r.text()?), _ => return None };
        let pack_sha256 = r.take(32)?.try_into().ok()?; let spr_sha256 = r.take(32)?.try_into().ok()?;
        let source = Self { space, document, db_document, actor, operation, authority_generation, head_seq, commit_seq, chain_hash, epoch, head_edit_id, pack_sha256, spr_sha256 };
        (r.offset == bytes.len() && source.is_well_formed()).then_some(source)
    }
}

/// 🧱️ Inline complete metadata frame for a Source-owned lease.
pub struct EdgeSourceContextFrame { bytes: [u8; MAXIMUM_CONTEXT_BYTES], len: usize }
impl EdgeSourceContextFrame {
    /// 📦️ Encodes bounded metadata; a caller must establish its actual owner.
    pub fn new(source: &EdgeSourceContextRef<'_>) -> Option<Self> {
        if !source.is_well_formed() { return None }
        let mut frame = Self { bytes: [0; MAXIMUM_CONTEXT_BYTES], len: 0 }; frame.put(MAGIC);
        for text in [source.space, source.document, source.db_document, source.actor, source.operation] { frame.text(text); }
        for value in [source.authority_generation, source.head_seq, source.commit_seq] { frame.put(&value.to_be_bytes()); }
        frame.put(source.chain_hash); frame.put(&source.epoch.to_be_bytes());
        match source.head_edit_id { None => frame.put(&[0]), Some(edit) => { frame.put(&[1]); frame.text(edit); } }
        frame.put(source.pack_sha256); frame.put(source.spr_sha256); Some(frame)
    }
    fn put(&mut self, data: &[u8]) { let end = self.len + data.len(); self.bytes[self.len..end].copy_from_slice(data); self.len = end; }
    fn text(&mut self, text: &str) { self.put(&(text.len() as u16).to_be_bytes()); self.put(text.as_bytes()); }
    /// 🧾️ Borrows canonical bytes held by this exact owner.
    pub fn as_bytes(&self) -> &[u8] { &self.bytes[..self.len] }
}
struct Reader<'a> { bytes: &'a [u8], offset: usize }
impl<'a> Reader<'a> {
    fn take(&mut self, length: usize) -> Option<&'a [u8]> { let end = self.offset.checked_add(length)?; let value = self.bytes.get(self.offset..end)?; self.offset = end; Some(value) }
    fn text(&mut self) -> Option<&'a str> { let len = u16::from_be_bytes(self.take(2)?.try_into().ok()?) as usize; if len > MAXIMUM_TEXT_BYTES { return None } std::str::from_utf8(self.take(len)?).ok() }
    fn u64(&mut self) -> Option<u64> { Some(u64::from_be_bytes(self.take(8)?.try_into().ok()?)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_wire_matches_neutral_bytes_and_requires_exact_end() {
        let v: serde_json::Value = serde_json::from_str(include_str!("edge-source-context.json")).unwrap();
        let text = |key| v[key].as_str().unwrap();
        let source = EdgeSourceContextRef { space: text("spaceId"), document: text("documentId"), db_document: text("dbDocumentId"), actor: text("actor"), operation: text("operationId"), authority_generation: 0, head_seq: 0, commit_seq: 0, chain_hash: &[0;32], epoch: 0, head_edit_id: None, pack_sha256: &[0xaa;32], spr_sha256: &[0xbb;32] };
        let frame = EdgeSourceContextFrame::new(&source).unwrap();
        let expected: serde_json::Value = serde_json::from_str(include_str!("edge-source-context-wire.json")).unwrap();
        assert_eq!(frame.as_bytes().iter().map(|b| format!("{b:02x}")).collect::<String>(), expected["hex"].as_str().unwrap());
        assert_eq!(EdgeSourceContextRef::read(frame.as_bytes()), Some(source));
        assert!(EdgeSourceContextRef::read(&frame.as_bytes()[..frame.as_bytes().len()-1]).is_none());
        let mut bad = source; bad.head_seq = 1; bad.commit_seq = 2; bad.head_edit_id = Some("edit"); bad.chain_hash = &[1;32];
        assert!(EdgeSourceContextFrame::new(&bad).is_none());
        let mut extra = frame.as_bytes().to_vec(); extra.push(0);
        assert!(EdgeSourceContextRef::read(&extra).is_none());
    }
}

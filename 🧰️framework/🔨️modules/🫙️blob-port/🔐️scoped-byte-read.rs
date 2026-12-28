//! 🔐 Traverses a byte tree under one trusted current snapshot and operation scope.

use semio_framework_replication_mutation::{byte_link, byte_links, ByteReference, ByteTreeError, ByteTreeKind, ByteTreeLink};

/// 🪪 The exact mounted operation and committed snapshot that authorized this read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteReadScope {
    pub instance: u32,
    pub operation: u64,
    pub generation: u64,
    pub revision: [u8; 32],
}

/// 🛑 Why the scope or its next authenticated blob was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedByteReadError {
    Scope,
    Root,
    Extent,
    Frontier,
    Closed,
    Tree(ByteTreeError),
}

/// 🧭 One ordered traversal. The trusted owner must supply the live snapshot scope on every turn.
pub struct ScopedByteRead {
    scope: ByteReadScope,
    pending: Vec<ByteTreeLink>,
    maximum_frontier: usize,
    closed: bool,
}

impl ScopedByteRead {
    /// 🚪 Admits a root only from the caller's current typed-snapshot enumeration.
    pub fn new(scope: ByteReadScope, current: Option<ByteReadScope>, roots: &[ByteReference], root: ByteReference, maximum_bytes: u64, maximum_frontier: usize) -> Result<Self, ScopedByteReadError> {
        if scope.instance == 0 || scope.operation == 0 || current != Some(scope) { return Err(ScopedByteReadError::Scope); }
        if !roots.contains(&root) { return Err(ScopedByteReadError::Root); }
        if root.byte_size == 0 || root.byte_size > maximum_bytes { return Err(ScopedByteReadError::Extent); }
        if maximum_frontier == 0 { return Err(ScopedByteReadError::Frontier); }
        let link = byte_link(&root).map_err(ScopedByteReadError::Tree)?;
        Ok(Self { scope, pending: vec![link], maximum_frontier, closed: false })
    }

    fn check(&mut self, current: Option<ByteReadScope>) -> Result<(), ScopedByteReadError> {
        if self.closed { return Err(ScopedByteReadError::Closed); }
        if current != Some(self.scope) {
            self.cancel();
            return Err(ScopedByteReadError::Scope);
        }
        Ok(())
    }

    /// 🔎 Names only the next link in the authenticated frontier.
    pub fn next(&mut self, current: Option<ByteReadScope>) -> Result<Option<ByteTreeLink>, ScopedByteReadError> {
        self.check(current)?;
        Ok(self.pending.last().copied())
    }

    /// 📥 Authenticates one expected blob and returns only verified leaf bytes.
    pub fn accept<'a>(&mut self, current: Option<ByteReadScope>, link: ByteTreeLink, bytes: &'a [u8]) -> Result<Option<&'a [u8]>, ScopedByteReadError> {
        self.check(current)?;
        if self.pending.last() != Some(&link) { return Err(ScopedByteReadError::Frontier); }
        let children = byte_links(&link, bytes).map_err(ScopedByteReadError::Tree)?;
        if self.pending.len() - 1 + children.len() > self.maximum_frontier { return Err(ScopedByteReadError::Frontier); }
        self.pending.pop();
        self.pending.extend(children.into_iter().rev());
        Ok(matches!(link.kind, ByteTreeKind::Chunk { .. }).then_some(bytes))
    }

    /// 🛑 Retires all remaining authority immediately.
    pub fn cancel(&mut self) {
        self.pending.clear();
        self.closed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_replication_mutation::{address_text, ByteTreeWriter, BYTE_CHUNK_BYTES};
    use std::collections::BTreeMap;

    #[test]
    fn traverses_fixture_only_under_current_exact_scope() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../📡️replication/🎮️mutation/🧱️byte-reference/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let case = fixture["files"].as_array().unwrap().iter().find(|row| row["name"] == "a chunk and a byte").unwrap();
        let size = case["byteSize"].as_u64().unwrap() as usize;
        let seed = case["seed"].as_u64().unwrap() as usize;
        let bytes: Vec<u8> = (0..size).map(|i| ((i + seed + (i / BYTE_CHUNK_BYTES) * 7) % 251) as u8).collect();
        let mut blobs = BTreeMap::new();
        let mut writer = ByteTreeWriter::default();
        writer.push(&bytes, &mut |hash, data| { blobs.insert(hash, data); }).unwrap();
        let root = writer.finish(&mut |hash, data| { blobs.insert(hash, data); }).unwrap();
        assert_eq!(address_text(&root.root), case["root"].as_str().unwrap());
        let scope = ByteReadScope { instance: 7, operation: 9, generation: 3, revision: [4; 32] };
        assert!(matches!(ScopedByteRead::new(scope, Some(scope), &[], root, size as u64, 16), Err(ScopedByteReadError::Root)));
        assert!(matches!(ScopedByteRead::new(scope, Some(scope), &[root], root, 1, 16), Err(ScopedByteReadError::Extent)));
        let mut read = ScopedByteRead::new(scope, Some(scope), &[root], root, size as u64, 16).unwrap();
        let first = read.next(Some(scope)).unwrap().unwrap();
        assert!(matches!(read.accept(Some(scope), first, &[0]), Err(ScopedByteReadError::Tree(_))));
        assert_eq!(read.next(Some(scope)).unwrap(), Some(first));
        let mut result = Vec::new();
        while let Some(link) = read.next(Some(scope)).unwrap() {
            if let Some(chunk) = read.accept(Some(scope), link, &blobs[&link.hash]).unwrap() { result.extend_from_slice(chunk); }
        }
        assert_eq!(result, bytes);
        let mut stale = ScopedByteRead::new(scope, Some(scope), &[root], root, size as u64, 16).unwrap();
        let mut changed = scope; changed.generation += 1;
        assert_eq!(stale.next(Some(changed)), Err(ScopedByteReadError::Scope));
        assert_eq!(stale.next(Some(scope)), Err(ScopedByteReadError::Closed));
        for changed in [ByteReadScope { instance: 8, ..scope }, ByteReadScope { operation: 10, ..scope }, ByteReadScope { revision: [5; 32], ..scope }] {
            let mut read = ScopedByteRead::new(scope, Some(scope), &[root], root, size as u64, 16).unwrap();
            assert_eq!(read.next(Some(changed)), Err(ScopedByteReadError::Scope));
        }
        let mut cancelled = ScopedByteRead::new(scope, Some(scope), &[root], root, size as u64, 16).unwrap();
        cancelled.cancel();
        assert_eq!(cancelled.next(Some(scope)), Err(ScopedByteReadError::Closed));
        let mut bounded = ScopedByteRead::new(scope, Some(scope), &[root], root, size as u64, 1).unwrap();
        assert_eq!(bounded.accept(Some(scope), first, &blobs[&first.hash]), Err(ScopedByteReadError::Frontier));
        assert_eq!(bounded.next(Some(scope)).unwrap(), Some(first));
    }
}

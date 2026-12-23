//! 📦️ Content-addressed transport of the files an edit only names, the native twin of `🟦️.ts`. A store holds chunks of any
//! number of documents by digest. Every call does at most one chunk of work, so callers show progress and cancel between calls.

use semio_framework_hash::{hash, Hasher};
use std::collections::{BTreeMap, BTreeSet};

#[path = "🧬️schema/🦀️.rs"]
mod schema;
pub use schema::*;

#[path = "📏️probe/🦀️.rs"]
pub mod probe;

/// 📤️ Anything chunks can be taken from.
pub trait ContentSource {
    /// 🧱️ Chunk `ordinal` with its BLAKE3, or nothing while the source does not have it.
    fn chunk(&self, reference: ContentReference, ordinal: usize) -> Result<Option<(Vec<u8>, [u8; 32])>, ContentFault>;
}

/// 📥️ Anything chunks can be given to.
pub trait ContentSink {
    /// 🕳️ The ordinals still needed, which is what makes a transfer resumable.
    fn missing(&self, reference: ContentReference) -> Result<Vec<usize>, ContentFault>;
    /// ✍️ Keeps a verified chunk; `true` when this chunk completed the file.
    fn put_chunk(&mut self, reference: ContentReference, ordinal: usize, bytes: &[u8], digest: [u8; 32], now_ms: u64) -> Result<bool, ContentFault>;
}

struct Entry {
    byte_size: u64,
    chunks: Vec<Option<Vec<u8>>>,
    complete: bool,
    unreferenced_since_ms: u64,
}

/// 🧠️ The store in memory: the behaviour every persisted store has to reproduce.
#[derive(Default)]
pub struct MemoryContentStore {
    entries: BTreeMap<[u8; 32], Entry>,
    owners: BTreeMap<String, BTreeSet<[u8; 32]>>,
    arrived: Vec<[u8; 32]>,
}

impl MemoryContentStore {
    fn entry(&self, reference: ContentReference) -> Result<Option<&Entry>, ContentFault> {
        match self.entries.get(&reference.digest) {
            Some(entry) if entry.byte_size != reference.byte_size => Err(ContentFault::Damaged),
            entry => Ok(entry),
        }
    }

    fn referenced(&self, digest: &[u8; 32]) -> bool {
        self.owners.values().any(|set| set.contains(digest))
    }

    /// 📖️ The whole file once every chunk is here.
    pub fn read(&self, reference: ContentReference) -> Result<Option<Vec<u8>>, ContentFault> {
        Ok(self.entry(reference)?.filter(|entry| entry.complete).map(|entry| entry.chunks.iter().flatten().flatten().copied().collect()))
    }

    /// 📌️ Replaces what `owner` refers to: its document and every retained edit, forward and inverse.
    pub fn keep(&mut self, owner: &str, references: &[ContentReference], now_ms: u64) {
        let next: BTreeSet<_> = references.iter().map(|reference| reference.digest).collect();
        let before = self.owners.insert(owner.to_owned(), next).unwrap_or_default();
        for digest in before {
            if !self.referenced(&digest) {
                if let Some(entry) = self.entries.get_mut(&digest) {
                    entry.unreferenced_since_ms = now_ms;
                }
            }
        }
    }

    /// 🧹️ Drops what nothing has referred to for the grace period and answers its digests.
    pub fn collect(&mut self, now_ms: u64) -> Vec<[u8; 32]> {
        let collected: Vec<_> = self.entries.iter().filter(|(digest, entry)| !self.referenced(digest) && now_ms.saturating_sub(entry.unreferenced_since_ms) >= CONTENT_UNREFERENCED_GRACE_MS).map(|(digest, _)| *digest).collect();
        for digest in &collected {
            self.entries.remove(digest);
        }
        collected
    }

    /// 🔔️ Digests completed since the last call, so that waiting jobs run again.
    pub fn take_arrived(&mut self) -> Vec<[u8; 32]> {
        std::mem::take(&mut self.arrived)
    }
}

impl ContentSource for MemoryContentStore {
    fn chunk(&self, reference: ContentReference, ordinal: usize) -> Result<Option<(Vec<u8>, [u8; 32])>, ContentFault> {
        reference.chunk_length(ordinal)?;
        Ok(self.entry(reference)?.and_then(|entry| entry.chunks[ordinal].as_ref()).map(|bytes| (bytes.clone(), *hash(bytes).as_bytes())))
    }
}

impl ContentSink for MemoryContentStore {
    fn missing(&self, reference: ContentReference) -> Result<Vec<usize>, ContentFault> {
        let entry = self.entry(reference)?;
        Ok((0..reference.chunk_count()).filter(|ordinal| entry.is_none_or(|entry| entry.chunks[*ordinal].is_none())).collect())
    }

    fn put_chunk(&mut self, reference: ContentReference, ordinal: usize, bytes: &[u8], digest: [u8; 32], now_ms: u64) -> Result<bool, ContentFault> {
        if bytes.len() != reference.chunk_length(ordinal)? || *hash(bytes).as_bytes() != digest {
            return Err(ContentFault::Damaged);
        }
        self.entry(reference)?;
        let entry = self.entries.entry(reference.digest).or_insert_with(|| Entry { byte_size: reference.byte_size, chunks: vec![None; reference.chunk_count()], complete: false, unreferenced_since_ms: now_ms });
        if entry.complete {
            return Ok(false);
        }
        entry.chunks[ordinal] = Some(bytes.to_vec());
        entry.unreferenced_since_ms = now_ms;
        if entry.chunks.iter().any(Option::is_none) {
            return Ok(false);
        }
        let mut whole = Hasher::new();
        for chunk in entry.chunks.iter().flatten() {
            whole.update(chunk);
        }
        if *whole.finalize().as_bytes() != reference.digest {
            self.entries.remove(&reference.digest);
            return Err(ContentFault::Damaged);
        }
        entry.complete = true;
        self.arrived.push(reference.digest);
        Ok(true)
    }
}

/// 🚚️ Moves one missing chunk. Answers how many are still missing, or nothing when the source cannot give the next one yet.
pub fn transfer_chunk(source: &dyn ContentSource, sink: &mut dyn ContentSink, reference: ContentReference, now_ms: u64) -> Result<Option<usize>, ContentFault> {
    let missing = sink.missing(reference)?;
    let Some(&ordinal) = missing.first() else { return Ok(Some(0)) };
    let Some((bytes, digest)) = source.chunk(reference, ordinal)? else { return Ok(None) };
    sink.put_chunk(reference, ordinal, &bytes, digest, now_ms)?;
    Ok(Some(missing.len() - 1))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

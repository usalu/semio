//! 📒️ What an authority knows about stored content beyond the blobs themselves: which blobs each document's admitted edits
//! name, what admitted edits on their way to the log add, which uploads of a participant are not named yet and how many
//! transfers a participant runs. A blob is shown only to a document that names it or to the participant who sent it, so
//! knowing an address of another document gives nothing. The ledger is a projection of the logs and is rebuilt from them
//! after a restart; unconfirmed uploads and admissions die with the process and their edits are sent again. One process
//! owns a document's log, so one lock makes checking and entering an admission one step.

use crate::blob_limits::{blob_limit_refusal, BlobLimitRefusal, BlobLimits};
use crate::byte_reference::StoredReference;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// ⏳️ An upload no edit named for this long stops counting and being visible.
pub const UNCONFIRMED_EXPIRY_MS: u64 = 24 * 60 * 60 * 1000;

/// 🌲️ One reference with every stored blob of its tree and the bytes each takes.
pub type BlobTree = (StoredReference, Vec<([u8; 32], u64)>);

#[derive(Default)]
struct DocumentBlobs {
    references: HashSet<StoredReference>,
    blobs: HashMap<[u8; 32], u64>,
    bytes: u64,
}

impl DocumentBlobs {
    fn take(&mut self, (reference, blobs): BlobTree) {
        self.references.insert(reference);
        for (hash, bytes) in blobs {
            if self.blobs.insert(hash, bytes).is_none() {
                self.bytes = self.bytes.saturating_add(bytes);
            }
        }
    }
}

#[derive(Default)]
struct State {
    documents: HashMap<String, DocumentBlobs>,
    pending: HashMap<u64, (String, Vec<BlobTree>)>,
    admissions: u64,
    uploads: HashMap<String, HashMap<[u8; 32], (u64, u64)>>,
    transfers: HashMap<String, u32>,
}

impl State {
    fn pending_of<'a>(&'a self, document: &'a str) -> impl Iterator<Item = &'a BlobTree> {
        self.pending.values().filter(move |(held, _)| held == document).flat_map(|(_, trees)| trees)
    }
}

/// 📒️ The ledger of one authority.
#[derive(Default)]
pub struct BlobLedger {
    limits: BlobLimits,
    state: Mutex<State>,
}

/// 🎟️ What one admitted batch adds to its document. It counts against the document from the moment it exists; dropped
/// without [`BlobAdmission::commit`] it is taken back.
pub struct BlobAdmission {
    ledger: Arc<BlobLedger>,
    ticket: u64,
}

impl BlobAdmission {
    /// ✅️ The edits are in the log: the trees belong to the document and their uploads are no longer unconfirmed.
    pub fn commit(self) {
        let mut state = self.ledger.state();
        let Some((document, trees)) = state.pending.remove(&self.ticket) else { return };
        for (_, blobs) in &trees {
            for uploads in state.uploads.values_mut() {
                for (hash, _) in blobs {
                    uploads.remove(hash);
                }
            }
        }
        let held = state.documents.entry(document).or_default();
        for tree in trees {
            held.take(tree);
        }
    }
}

impl Drop for BlobAdmission {
    fn drop(&mut self) {
        self.ledger.state().pending.remove(&self.ticket);
    }
}

impl BlobLedger {
    /// 🆕️ An empty ledger under `limits`.
    pub fn new(limits: BlobLimits) -> Self {
        Self { limits, state: Mutex::default() }
    }

    /// ⚙️ The configured limits.
    pub const fn limits(&self) -> BlobLimits {
        self.limits
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// ❔️ Whether the document's references were loaded from its log.
    pub fn loaded(&self, document: &str) -> bool {
        self.state().documents.contains_key(document)
    }

    /// 📥️ Takes the trees a document's log names; no limit refuses what is already in a log.
    pub fn load(&self, document: &str, trees: Vec<BlobTree>) {
        let mut state = self.state();
        let held = state.documents.entry(document.to_owned()).or_default();
        for tree in trees {
            held.take(tree);
        }
    }

    /// 🔖️ Whether an admitted edit of the document names this reference.
    pub fn named(&self, document: &str, reference: &StoredReference) -> bool {
        self.state().documents.get(document).is_some_and(|held| held.references.contains(reference))
    }

    /// 👁️ Whether `participant` may learn of and fetch the blob through `document`.
    pub fn visible(&self, document: &str, participant: &str, hash: &[u8; 32], now_ms: u64) -> bool {
        let state = self.state();
        state.documents.get(document).is_some_and(|held| held.blobs.contains_key(hash))
            || state.uploads.get(participant).and_then(|uploads| uploads.get(hash)).is_some_and(|(_, at)| now_ms.saturating_sub(*at) < UNCONFIRMED_EXPIRY_MS)
    }

    /// 🎟️ Charges an upload to its participant before it is stored; a blob sent again is charged once.
    pub fn reserve(&self, participant: &str, hash: [u8; 32], bytes: u64, now_ms: u64) -> Result<(), BlobLimitRefusal> {
        let mut state = self.state();
        let uploads = state.uploads.entry(participant.to_owned()).or_default();
        uploads.retain(|_, (_, at)| now_ms.saturating_sub(*at) < UNCONFIRMED_EXPIRY_MS);
        let others: u64 = uploads.iter().filter(|(held, _)| **held != hash).map(|(_, (bytes, _))| *bytes).sum();
        if others.saturating_add(bytes) > self.limits.unconfirmed_bytes {
            return Err(BlobLimitRefusal::UploadsFull);
        }
        uploads.insert(hash, (bytes, now_ms));
        Ok(())
    }

    /// ↩️ Takes back the charge of a blob that was not stored.
    pub fn release(&self, participant: &str, hash: &[u8; 32]) {
        if let Some(uploads) = self.state().uploads.get_mut(participant) {
            uploads.remove(hash);
        }
    }

    /// 🚦️ Checks the trees a batch adds against the limits and enters them, in one step per document: what other batches
    /// have entered and not committed counts too, so two batches cannot pass a limit together.
    pub fn admit(self: &Arc<Self>, document: &str, trees: Vec<BlobTree>) -> Result<BlobAdmission, BlobLimitRefusal> {
        for (reference, blobs) in &trees {
            let bytes = blobs.iter().copied().collect::<HashMap<_, _>>().values().fold(0u64, |total, bytes| total.saturating_add(*bytes));
            if let Some(refusal) = blob_limit_refusal(BlobLimits { document_bytes: u64::MAX, unconfirmed_bytes: u64::MAX, ..self.limits }, &[], 0, &[(*reference, bytes)]) {
                return Err(refusal);
            }
        }
        let mut state = self.state();
        let held = state.documents.get(document);
        let unheld = |hash: &[u8; 32]| !held.is_some_and(|held| held.blobs.contains_key(hash));
        let mut entered: HashMap<[u8; 32], u64> = state.pending_of(document).flat_map(|(_, blobs)| blobs).filter(|(hash, _)| unheld(hash)).copied().collect();
        let before = entered.len();
        entered.extend(trees.iter().flat_map(|(_, blobs)| blobs).filter(|(hash, _)| unheld(hash)).copied());
        let total = entered.values().fold(held.map_or(0, |held| held.bytes), |total, bytes| total.saturating_add(*bytes));
        if entered.len() > before && total > self.limits.document_bytes {
            return Err(BlobLimitRefusal::DocumentFull);
        }
        state.admissions += 1;
        let ticket = state.admissions;
        state.pending.insert(ticket, (document.to_owned(), trees));
        Ok(BlobAdmission { ledger: Arc::clone(self), ticket })
    }

    /// 🚥️ Opens one of the participant's transfers; `false` when all are taken.
    pub fn begin_transfer(&self, participant: &str) -> bool {
        let mut state = self.state();
        let running = state.transfers.entry(participant.to_owned()).or_default();
        let free = *running < self.limits.transfers;
        *running += u32::from(free);
        free
    }

    /// 🏁️ Closes a transfer that was opened.
    pub fn end_transfer(&self, participant: &str) {
        if let Some(running) = self.state().transfers.get_mut(participant) {
            *running = running.saturating_sub(1);
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

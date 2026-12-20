//! 🩹️ The blobs a replica waits for and the re-judge of a head that nobody can supply: the wants are announced in the store and answered for the others (twin of `tendBlobsV1`), and a head whose blob stays absent past the bound is judged again against the newest entry of the snapshot and the journals whose blob exists; that entry goes through the ordinary fold and becomes the head.
//! @see ../../../🎣️tiers/🧬️schema/🔣️.json `RejudgePolicy`
//! @see ../../🩹️blobs/🧬️schema/🔣️.json

use super::{seed, Replica};
use semio_framework_replica_apply::wants::Queue;
use semio_framework_replica_journal::event::{Cursor, Event, Operation};
use std::collections::{BTreeMap, HashMap, HashSet};

const QUEUE_BLOBS: usize = 256;

/// 🩹️ A re-judge in progress: the snapshot rows and then the journal events of the stranded paths, collected slice by slice.
pub struct Pass { #[doc(hidden)] pub heads: HashMap<String, String>, #[doc(hidden)] pub found: HashMap<String, Vec<Event>>, #[doc(hidden)] pub seed: Option<seed::Seed>, #[doc(hidden)] pub at: BTreeMap<String, Cursor>, #[doc(hidden)] pub target: BTreeMap<String, Cursor> }

/// 🙋️ Everything a replica keeps about blobs it cannot read: the wants queue and what was announced, the offers it paused, the heads whose blob is absent (path to hlc, sha256 and the time it was first missed) and the running re-judge.
#[derive(Default)]
pub struct Strand { #[doc(hidden)] pub wants: Queue, #[doc(hidden)] pub announced: Option<String>, #[doc(hidden)] pub offered: HashMap<String, u64>, #[doc(hidden)] pub tended_ms: u64, #[doc(hidden)] pub stranded: HashMap<String, (String, String, u64)>, #[doc(hidden)] pub pass: Option<Pass>, #[doc(hidden)] pub next_ms: u64 }

impl Strand {
    /// 🙋️ Notes that the head `hlc` of `path` waits for the blob `sha256`: it is wanted from the fleet and the first miss of this head is remembered.
    pub fn miss(&mut self, path: &str, hlc: &str, sha256: &str, now: u64) {
        self.wants.want_blob(path, sha256);
        match self.stranded.get(path) { Some((held, sha, _)) if held == hlc && sha == sha256 => {} _ => { self.stranded.insert(path.to_owned(), (hlc.to_owned(), sha256.to_owned(), now)); } }
    }

    /// ✅️ The head of `path` was applied or left: its want and its miss end.
    pub fn settle(&mut self, path: &str) {
        if let Some((_, sha, _)) = self.stranded.remove(path) { self.wants.release_blob(&sha); }
    }

    /// 🔢️ How many heads are stranded.
    pub fn stranded(&self) -> usize { self.stranded.len() }

    /// 🔢️ How many hashes are wanted.
    pub fn wanted(&self) -> usize { self.wants.len() }
}

impl Replica {

    /// 🧺️ The blobs of the queued puts this replica has not applied yet, the unappliable ones first and then in path order, at most `Attestation.queue.blobs` of them: the attestation names them so the compaction of the store keeps what a worker still has to apply (twin of `queuedBlobsV1`).
    pub fn queue_blobs(&self) -> Vec<String> {
        let (mut first, mut rest, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
        for path in &self.queue {
            if semio_framework_replica_git::index_realm(path) { continue; }
            let Some(Operation::Put { sha256, .. }) = self.manifest.get(path).map(|entry| &entry.operation) else { continue };
            if !seen.insert(sha256.as_str()) { continue; }
            if self.unappliable(path) { first.push(sha256.clone()); } else if rest.len() < QUEUE_BLOBS { rest.push(sha256.clone()); }
        }
        first.extend(rest);
        first.truncate(QUEUE_BLOBS);
        first
    }



}

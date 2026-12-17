//! 🧾️ The ledger of held puts: a held put never becomes the head of its path on any machine and no holder answers it by publishing its head again (the answer of a holder was an echo with an ever newer hlc that two groups of holders sent each other for ever: a head moves only by a put written on it, see `../🧬️lineage/🦀️.rs` `admit_chain`). The ledger keeps the base of a proven fast-forward put that a receiver holds, which counts as the head for the probation (`held_fast_forward`).
//! @see ../../../🎣️tiers/🧬️schema/🔣️.json `HeldPutPolicy`

use super::{absolute, Replica};
use semio_framework_replica_journal::event::Operation;
use semio_framework_replica_tiers::held_fast_forward;
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, fs, io::{BufRead, BufReader, Seek, SeekFrom}};

const LEDGER: &str = ".cache/f/held-stale.jsonl";

/// 🧾️ What the replica keeps of the ledger: the fast-forward bases it holds per path.
#[derive(Default)]
pub struct Held { fast: HashMap<String, HashSet<String>>, fast_offset: u64 }

type HeldRow = (String, String, Option<String>, Option<String>, Option<String>);

/// 🧾️ The rows of the ledger from `offset` on: `(hlc, path, sha256, base, head)` of every held put or delete (`sha256` is `None` for a delete; a released row is no hold), and the offset after the last whole line.
fn read_rows(ledger: &std::path::Path, offset: u64, visit: impl FnMut(HeldRow)) -> u64 {
    let Ok(file) = fs::File::open(ledger) else { return offset };
    let length = file.metadata().map_or(0, |meta| meta.len());
    let from = if offset > length { 0 } else { offset };
    let mut reader = BufReader::new(file);
    if reader.seek(SeekFrom::Start(from)).is_err() { return offset; }
    visit_complete_rows(&mut reader, from, visit)
}

fn visit_complete_rows(reader: &mut impl BufRead, mut at: u64, mut visit: impl FnMut(HeldRow)) -> u64 {
    let mut line = String::new();
    while reader.read_line(&mut line).is_ok_and(|read| read > 0) {
        if !line.ends_with('\n') { break; }
        at += line.len() as u64;
        if let Ok(row) = serde_json::from_str::<Value>(&line) {
            let deleting = row["operation"].as_str() == Some("delete");
            let held = (deleting || row["operation"].as_str().is_none_or(|operation| operation == "put")) && row["reason"].as_str() != Some("released");
            if let (true, Some(hlc), Some(path)) = (held, row["hlc"].as_str(), row["path"].as_str()) {
                let sha256 = row["sha256"].as_str().map(str::to_owned);
                if deleting || sha256.is_some() { visit((hlc.to_owned(), path.to_owned(), sha256, row["base"].as_str().map(str::to_owned), row["head"].as_str().map(str::to_owned))); }
            }
        }
        line.clear();
    }
    at
}

impl Replica {
    /// 🧾️ Whether `base` is the content of a put this receiver holds as a proven fast-forward of `path` (`held_fast_forward`; a row without a recorded head, written before the head was recorded, is judged against the head the path has now: its base still being the head proves that nothing was published in between): the ledger is read once and then from where it ended.
    pub(crate) fn base_is_held(&mut self, path: &str, base: Option<&str>) -> bool {
        let Some(base) = base else { return false };
        let ledger = absolute(&self.settings.worktree, LEDGER);
        let manifest = &self.manifest;
        let fast = &mut self.held.fast;
        let end = read_rows(&ledger, self.held.fast_offset, |(_, path, sha256, base, head)| {
            let head = head.or_else(|| match manifest.get(&path).map(|entry| &entry.operation) { Some(Operation::Put { sha256, .. }) => Some(sha256.clone()), _ => None });
            if let (Some(sha256), true) = (sha256, held_fast_forward(base.as_deref(), head.as_deref())) { fast.entry(path).or_default().insert(sha256); }
        });
        self.held.fast_offset = end;
        self.held.fast.get(path).is_some_and(|held| held.contains(base))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

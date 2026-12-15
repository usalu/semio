//! 🧾️ The ledger of held puts and the one rule for them: a held put never becomes the head of its path on any machine, and the holder publishes its head again over a held put that is newer than the head (`held_put_verdict`), so the journal head, the manifest head and every detector name the same content. The rows that exist already resolve with the rule (a sweep over `.cache/f/held-stale.jsonl`, no migration); the base of a proven fast-forward put that a receiver holds counts as the head for the probation (`held_fast_forward`).
//! @see ../../../🎣️tiers/🧬️schema/🔣️.json `HeldPutPolicy`

use super::{absolute, wall, Replica};
use semio_framework_replica_journal::event::{Entry, Event, Operation};
use semio_framework_replica_tiers::{held_fast_forward, held_put_verdict, held_reassert_per_turn};
use serde_json::Value;
use std::{collections::{HashMap, HashSet, VecDeque}, fs, io::{BufRead, BufReader, Seek, SeekFrom}};

const LEDGER: &str = ".cache/f/held-stale.jsonl";
const SWEPT: &str = ".cache/f/held-swept.json";

/// 🧾️ What the replica keeps of the ledger: the fast-forward bases it holds per path and the rows still to be judged by the sweep.
#[derive(Default)]
pub struct Held { fast: HashMap<String, HashSet<String>>, fast_offset: u64, sweep: VecDeque<(String, String, Option<String>)>, offset: Option<u64>, target: u64 }

type HeldRow = (String, String, Option<String>, Option<String>, Option<String>);

/// 🧾️ The rows of the ledger from `offset` on: `(hlc, path, sha256, base, head)` of every held put or delete (`sha256` is `None` for a delete; a released row is no hold), and the offset after the last whole line.
fn read_rows(ledger: &std::path::Path, offset: u64) -> (Vec<HeldRow>, u64) {
    let Ok(file) = fs::File::open(ledger) else { return (Vec::new(), offset) };
    let length = file.metadata().map_or(0, |meta| meta.len());
    let from = if offset > length { 0 } else { offset };
    let mut reader = BufReader::new(file);
    if reader.seek(SeekFrom::Start(from)).is_err() { return (Vec::new(), offset); }
    let (mut rows, mut at, mut line) = (Vec::new(), from, String::new());
    while reader.read_line(&mut line).is_ok_and(|read| read > 0) {
        if !line.ends_with('\n') { break; }
        at += line.len() as u64;
        if let Ok(row) = serde_json::from_str::<Value>(&line) {
            let deleting = row["operation"].as_str() == Some("delete");
            let held = (deleting || row["operation"].as_str().is_none_or(|operation| operation == "put")) && row["reason"].as_str() != Some("released");
            if let (true, Some(hlc), Some(path)) = (held, row["hlc"].as_str(), row["path"].as_str()) {
                let sha256 = row["sha256"].as_str().map(str::to_owned);
                if deleting || sha256.is_some() { rows.push((hlc.to_owned(), path.to_owned(), sha256, row["base"].as_str().map(str::to_owned), row["head"].as_str().map(str::to_owned))); }
            }
        }
        line.clear();
    }
    (rows, at)
}

impl Replica {
    /// 🧾️ Whether `base` is the content of a put this receiver holds as a proven fast-forward of `path` (`held_fast_forward`; a row without a recorded head, written before the head was recorded, is judged against the head the path has now: its base still being the head proves that nothing was published in between): the ledger is read once and then from where it ended.
    pub(crate) fn base_is_held(&mut self, path: &str, base: Option<&str>) -> bool {
        let Some(base) = base else { return false };
        let (rows, end) = read_rows(&absolute(&self.settings.worktree, LEDGER), self.held.fast_offset);
        self.held.fast_offset = end;
        for (_, path, sha256, base, head) in rows {
            let head = head.or_else(|| match self.manifest.get(&path).map(|entry| &entry.operation) { Some(Operation::Put { sha256, .. }) => Some(sha256.clone()), _ => None });
            if let (Some(sha256), true) = (sha256, held_fast_forward(base.as_deref(), head.as_deref())) { self.held.fast.entry(path).or_default().insert(sha256); }
        }
        self.held.fast.get(path).is_some_and(|held| held.contains(base))
    }

    /// 🧾️ Publishes the head of `event.path` again over the held put or delete `event` once, when the put is newer than the head (`held_put_verdict`); the guards of `reassert_head` decide whether this tree holds the head.
    pub(crate) fn reassert_held(&mut self, event: &Event) {
        let sha256 = match &event.operation { Operation::Put { sha256, .. } => Some(sha256.as_str()), Operation::Delete => None, Operation::Link { .. } => return };
        if event.path.starts_with(".git/") || event.path.starts_with(".cache/f/") { return; }
        let Some(Entry { hlc, operation: Operation::Put { sha256: head, .. } }) = self.manifest.get(&event.path).cloned() else { return };
        if held_put_verdict(&event.hlc, sha256, Some((hlc.as_str(), head.as_str()))) == "reassert" { self.reassert_head(event, &head); }
    }

    /// 🧾️ One turn of the sweep over the rows of the ledger that exist already: it starts when the apply queue is empty, judges at most `reassertPerTurn` paths per call (the newest held put of each path) and records how far the ledger is judged in `.cache/f/held-swept.json` once nothing is left, so a restart does not read the rows again.
    pub(crate) fn sweep_held(&mut self) {
        if self.open_queue() > 0 || self.receive_only { return; }
        let swept = absolute(&self.settings.worktree, SWEPT);
        let offset = *self.held.offset.get_or_insert_with(|| fs::read_to_string(&swept).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["offset"].as_u64()).unwrap_or(0));
        if self.held.sweep.is_empty() {
            let (rows, end) = read_rows(&absolute(&self.settings.worktree, LEDGER), offset);
            if end == offset { return; }
            let mut newest: HashMap<String, (String, Option<String>)> = HashMap::new();
            for (hlc, path, sha256, _, _) in rows { if newest.get(&path).is_none_or(|(known, _)| *known < hlc) { newest.insert(path, (hlc, sha256)); } }
            let mut pending: Vec<(String, String, Option<String>)> = newest.into_iter().filter(|(path, (hlc, sha256))| matches!(self.manifest.get(path), Some(Entry { hlc: head, operation: Operation::Put { sha256: current, .. } }) if held_put_verdict(hlc, sha256.as_deref(), Some((head.as_str(), current.as_str()))) == "reassert")).map(|(path, (hlc, sha256))| (path, hlc, sha256)).collect();
            pending.sort();
            self.held.sweep = pending.into();
            self.held.target = end;
        }
        for _ in 0..held_reassert_per_turn() {
            let Some((path, hlc, sha256)) = self.held.sweep.pop_front() else { break };
            let Some(Entry { operation: Operation::Put { bytes, executable, .. }, .. }) = self.manifest.get(&path).cloned() else { continue };
            let operation = match sha256 { Some(sha256) => Operation::Put { sha256, bytes, executable }, None => Operation::Delete };
            self.reassert_held(&Event { hlc, path, operation, base: None, kind: None });
        }
        if self.held.sweep.is_empty() {
            self.held.offset = Some(self.held.target);
            let temp = swept.with_extension("json.tmp");
            if fs::write(&temp, serde_json::json!({"version": 1, "offset": self.held.target, "wallMs": wall(&self.settings)}).to_string()).is_ok() { let _ = fs::rename(&temp, &swept); }
        }
    }
}

//! 🧬️ The lineage of a path: every put names the version it was derived from, and a put that carries an older version of the path than the current one, without being derived from the current one, is a stale re-publication that neither publishes nor applies. Versions are ordered by derivation, never by wall clock or by the hlc, which only says when a machine published.
//! @see ../🧪️tests/🧫️fixtures/🧬️lineage.json

use semio_framework_replica_journal::event::{Entry, Event, Operation};
use std::collections::{HashMap, VecDeque};

const DEPTH: usize = 64;

/// 🧬️ The versions each path has been superseded by, newest last, bounded per path.
#[derive(Default, Debug, Clone)]
pub struct Lineage { ancestors: HashMap<String, VecDeque<String>> }

impl Lineage {
    /// 📌️ Records that `sha256` is no longer the current version of `path`.
    pub fn supersede(&mut self, path: &str, sha256: &str) {
        let row = self.ancestors.entry(path.to_owned()).or_default();
        if row.iter().any(|each| each == sha256) { return; }
        if row.len() == DEPTH { row.pop_front(); }
        row.push_back(sha256.to_owned());
    }

    pub fn knows(&self, path: &str, sha256: &str) -> bool { self.ancestors.get(path).is_some_and(|row| row.iter().any(|each| each == sha256)) }

    pub fn forget(&mut self, path: &str) { self.ancestors.remove(path); }
}

/// 🚫️ Whether a put of `sha256` derived from `base` is a stale re-publication: the current version is another content, the put is not derived from it, and the content is the base of the current version or a version it superseded.
pub fn stale(lineage: &Lineage, path: &str, current: Option<&Entry>, current_base: Option<&str>, sha256: &str, base: Option<&str>) -> bool {
    let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = current else { return false };
    head != sha256 && base != Some(head.as_str()) && (current_base == Some(sha256) || lineage.knows(path, sha256))
}

/// 🧹️ The events of a batch that are not stale, in hlc order, and the lineage and the current versions advanced by every kept event. `manifest` and `bases` are the current state before the batch.
pub fn admit(lineage: &mut Lineage, manifest: &HashMap<String, Entry>, bases: &HashMap<String, String>, events: Vec<Event>) -> (Vec<Event>, Vec<Event>) {
    let mut order: Vec<usize> = (0..events.len()).collect();
    order.sort_by(|left, right| events[*left].hlc.cmp(&events[*right].hlc));
    let mut now: HashMap<&str, (Option<Entry>, Option<String>)> = HashMap::new();
    let mut refused = vec![false; events.len()];
    for index in order {
        let event = &events[index];
        let path = event.path.as_str();
        let (current, current_base) = now.entry(path).or_insert_with(|| (manifest.get(path).cloned(), bases.get(path).cloned())).clone();
        match &event.operation {
            Operation::Put { sha256, .. } => {
                if current.as_ref().is_some_and(|entry| entry.hlc > event.hlc) { continue; }
                if stale(lineage, path, current.as_ref(), current_base.as_deref(), sha256, event.base.as_deref()) { refused[index] = true; continue; }
                if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = &current { if head != sha256 { lineage.supersede(path, head); } }
                if let Some(base) = &event.base { lineage.supersede(path, base); }
                now.insert(path, (Some(event.entry()), event.base.clone()));
            }
            Operation::Delete => { lineage.forget(path); now.insert(path, (Some(event.entry()), None)); }
            _ => { now.insert(path, (Some(event.entry()), None)); }
        }
    }
    let (mut kept, mut dropped) = (Vec::new(), Vec::new());
    for (event, refuse) in events.into_iter().zip(refused) { if refuse { dropped.push(event); } else { kept.push(event); } }
    (kept, dropped)
}

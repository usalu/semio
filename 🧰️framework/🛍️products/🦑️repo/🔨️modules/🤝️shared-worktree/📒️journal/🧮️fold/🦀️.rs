//! 🧮️ Folding events into a manifest: per path the greater hlc wins; the winners come back ordered by hlc then path.
//! @see ../🧬️schema/🔣️.json `ManifestEntry`

use super::{event::{Entry, Event}, hlc};
use std::collections::{BTreeMap, HashMap};

/// 🎯️ What a fold needs of a manifest: lookup and store of one path.
pub trait Manifest {
    /// 🔎️ The entry of a path.
    fn entry(&self, path: &str) -> Option<&Entry>;
    /// ✏️ Replaces the entry of a path.
    fn put(&mut self, path: &str, entry: Entry);
}

impl Manifest for HashMap<String, Entry> {
    fn entry(&self, path: &str) -> Option<&Entry> { self.get(path) }
    fn put(&mut self, path: &str, entry: Entry) { self.insert(path.to_owned(), entry); }
}

/// 🧮️ Folds events into the manifest in place and returns the indices of the events that won and still stand, in hlc then path order.
pub fn fold_events(manifest: &mut impl Manifest, events: &[Event]) -> Vec<usize> {
    let mut won: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, event) in events.iter().enumerate() {
        if !hlc::wins(&event.hlc, manifest.entry(&event.path).map(|entry| entry.hlc.as_str())) { continue; }
        manifest.put(&event.path, event.entry());
        won.insert(&event.path, index);
    }
    let mut order: Vec<usize> = won.into_values().collect();
    order.sort_by(|left, right| (&events[*left].hlc, &events[*left].path).cmp(&(&events[*right].hlc, &events[*right].path)));
    order
}

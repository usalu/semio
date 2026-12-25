//! 🗃️ Findings and live problems computed once per document revision: a render of an unchanged document reads
//! them back instead of converting and scanning the whole model again.

use super::*;
use semio_plugin::ArtifactView;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, PoisonError};

/// 🧮️ Entries each cache keeps, most recently used last.
const ENTRIES: usize = 4;

/// 🔑️ What the stored model a render sees depends on. Provisional content is per instance, so the instance
/// counts only while there is any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevisionKey {
    pub document: String,
    pub revision: [u8; 32],
    pub generation: u64,
    pub instance: u32,
}

impl RevisionKey {
    /// 🪪️ The key of one render; `None` when the view names no revision, so nothing may be reused.
    pub fn of<P>(doc: &ArtifactView<'_, P>) -> Option<Self> {
        let operation = doc.render_operation()?;
        let generation = doc.provisional_generation();
        Some(Self { document: doc.parent_document_id()?.to_string(), revision: operation.canonical_base_revision, generation, instance: if generation == 0 { 0 } else { operation.app_instance_id } })
    }
}

/// ♻️ A small least-recently-used cache; values are computed outside its lock.
struct Recent<K, V>(Mutex<Vec<(K, Arc<V>)>>);

impl<K: PartialEq, V> Recent<K, V> {
    const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    fn get(&self, key: Option<K>, compute: impl FnOnce() -> V) -> Arc<V> {
        let Some(key) = key else { return Arc::new(compute()) };
        let lock = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        {
            let mut entries = lock();
            if let Some(at) = entries.iter().position(|(other, _)| *other == key) {
                let entry = entries.remove(at);
                let value = entry.1.clone();
                entries.push(entry);
                return value;
            }
        }
        let value = Arc::new(compute());
        let mut entries = lock();
        if entries.len() == ENTRIES {
            entries.remove(0);
        }
        entries.push((key, value.clone()));
        value
    }
}

/// 📋️ One findings list: how many findings it has and its rows.
#[derive(Debug, PartialEq)]
pub struct Listing {
    pub count: usize,
    pub rows: Vec<FindingRow>,
}

static PROBLEMS: Recent<RevisionKey, Vec<problems::Problem>> = Recent::new();
static ENGINE: Recent<RevisionKey, Vec<coverage::CoverageFinding>> = Recent::new();
static MODEL: Recent<(RevisionKey, Locale, usize), Listing> = Recent::new();
static RUN: Recent<(RevisionKey, Locale, usize, u64), Listing> = Recent::new();

fn listing(found: &[Finding], max_bytes: usize, locale: Locale) -> Listing {
    Listing { count: found.len(), rows: rows(found, max_bytes, locale) }
}

/// 🩺️ [`problems::problems`] of the revision.
pub fn problems_for(key: Option<&RevisionKey>, view: &EnergyModelView<'_>) -> Arc<Vec<problems::Problem>> {
    PROBLEMS.get(key.cloned(), || problems::problems(view))
}

/// ⚙️ [`engine_findings`] of the revision, in every language.
pub fn engine_findings_for(key: Option<&RevisionKey>, snapshot: &EnergyModelSnapshot) -> Arc<Vec<coverage::CoverageFinding>> {
    ENGINE.get(key.cloned(), || engine_findings(snapshot))
}

/// 🔮️ The list of what a run of the revision would not take at face value.
pub fn model_listing(key: Option<&RevisionKey>, snapshot: &EnergyModelSnapshot, max_bytes: usize, locale: Locale) -> Arc<Listing> {
    MODEL.get(key.map(|key| (key.clone(), locale, max_bytes)), || listing(&model_findings(snapshot, &engine_findings_for(key, snapshot), locale), max_bytes, locale))
}

/// 🧾️ The list of a run's notes, resolved against the revision; other notes are another entry.
pub fn run_listing(key: Option<&RevisionKey>, snapshot: &EnergyModelSnapshot, notes: &[Note<'_>], ignored_outputs: &[String], synthetic_weather: bool, max_bytes: usize, locale: Locale) -> Arc<Listing> {
    let mut stated = DefaultHasher::new();
    for note in notes {
        (note.code, note.ignored, note.entities).hash(&mut stated);
    }
    (ignored_outputs, synthetic_weather).hash(&mut stated);
    RUN.get(key.map(|key| (key.clone(), locale, max_bytes, stated.finish())), || {
        let found = findings(&snapshot.model.read(), notes, &hints(&engine_findings_for(key, snapshot)), ignored_outputs, synthetic_weather, locale);
        listing(&found, max_bytes, locale)
    })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

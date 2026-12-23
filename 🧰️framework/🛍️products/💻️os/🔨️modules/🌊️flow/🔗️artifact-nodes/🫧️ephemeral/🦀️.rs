//! 🫧️ What the host told one app instance and nothing else keeps: the content of the artifacts its read nodes watch, the
//! listing, the target descriptors and the host loop's memory. Everything is held per instance and, for content, per space
//! and artifact, so one document never sees what another was allowed to read. None of it is written into a document;
//! evaluation receives content as an input of the read node, so a new revision is a new cache key.

use crate::ports::Descriptor;
use crate::Context;
use neural_engine::{Atom, Dictionary, Tree, Value};
use semio_framework_value::{DslValue, FromValue};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// 🧠️ What the host loop of one instance remembers between two answers.
#[derive(Default)]
pub struct Memory {
    pub context: Context,
    pub signature: String,
    pub watching: BTreeMap<String, DslValue>,
    pub described: BTreeMap<String, String>,
    pub progress: Option<(u64, u64)>,
    pub opening_write: bool,
    pub opening: BTreeSet<String>,
    pub cancelled: bool,
    pub selection: Vec<String>,
    pub provisional_generation: u64,
    pub holding: bool,
    pub held_nodes: Vec<String>,
    pub published_rows: Vec<String>,
    pub peer_overlay: u64,
    pub base_revision: [u8; 32],
}

#[derive(Default)]
struct Share {
    snapshots: BTreeMap<(String, String), (String, DslValue)>,
    listing: Vec<DslValue>,
    kinds: Option<Vec<String>>,
    descriptors: BTreeMap<String, Descriptor>,
    memory: Memory,
}

static STORE: Mutex<BTreeMap<u64, Share>> = Mutex::new(BTreeMap::new());

fn store() -> MutexGuard<'static, BTreeMap<u64, Share>> {
    STORE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn key(space_id: &str, artifact_id: &str) -> (String, String) {
    (space_id.to_string(), artifact_id.to_string())
}

/// 📥️ Keeps the latest snapshot of one artifact for one instance.
pub fn receive(instance: u64, space_id: &str, artifact_id: &str, revision: &str, content: DslValue) {
    store().entry(instance).or_default().snapshots.insert(key(space_id, artifact_id), (revision.to_string(), content));
}

/// 🧽️ Drops what one instance read from one artifact, once it may no longer see it.
pub fn forget(instance: u64, space_id: &str, artifact_id: &str) {
    if let Some(share) = store().get_mut(&instance) {
        share.snapshots.remove(&key(space_id, artifact_id));
    }
}

/// 🚪️ Drops every snapshot and the listing of one instance, once it lost the right to read.
pub fn revoke(instance: u64) {
    if let Some(share) = store().get_mut(&instance) {
        share.snapshots.clear();
        share.listing.clear();
        share.kinds = None;
        share.descriptors.clear();
    }
}

/// 🧹️ Drops everything held for an instance that closed.
pub fn clear(instance: u64) {
    store().remove(&instance);
}

/// 🔎️ The content one instance last received for one artifact.
pub fn content(instance: u64, space_id: &str, artifact_id: &str) -> Option<DslValue> {
    store().get(&instance)?.snapshots.get(&key(space_id, artifact_id)).map(|(_, content)| content.clone())
}

/// 📚️ Keeps the entries of the last `list` answer of one instance.
pub fn receive_listing(instance: u64, entries: Vec<DslValue>) {
    store().entry(instance).or_default().listing = entries;
}

/// 🗂️ The entries of the last `list` answer of one instance.
pub fn listing(instance: u64) -> Vec<DslValue> {
    store().get(&instance).map(|share| share.listing.clone()).unwrap_or_default()
}

/// 🧺️ Keeps the last `kinds` answer of one instance.
pub fn receive_kinds(instance: u64, kinds: Vec<String>) {
    store().entry(instance).or_default().kinds = Some(kinds);
}

/// 🆕️ The kinds the host can create, `None` before it has said.
pub fn kinds(instance: u64) -> Option<Vec<String>> {
    store().get(&instance)?.kinds.clone()
}

/// 🧬️ Keeps or drops what the host declares about the target of one node.
pub fn describe(instance: u64, node: &str, descriptor: Option<Descriptor>) {
    let mut store = store();
    let descriptors = &mut store.entry(instance).or_default().descriptors;
    match descriptor {
        Some(descriptor) => {
            descriptors.insert(node.to_string(), descriptor);
        }
        None => {
            descriptors.remove(node);
        }
    }
}

/// 📇️ The descriptor of the target of one node.
pub fn descriptor(instance: u64, node: &str) -> Option<Descriptor> {
    store().get(&instance)?.descriptors.get(node).cloned()
}

/// 🧠️ Reads or changes the memory of one instance; `body` must not call back into this module.
pub fn with_memory<R>(instance: u64, body: impl FnOnce(&mut Memory) -> R) -> R {
    body(&mut store().entry(instance).or_default().memory)
}

/// 🌳️ A JSON value as the evaluator holds it: arrays become list dictionaries, nulls are left out.
fn evaluable(value: &DslValue) -> Option<DslValue> {
    match value {
        DslValue::Null => None,
        DslValue::Array(items) => Some(DslValue::Object(std::iter::once(("$schema".to_string(), DslValue::String("list".into()))).chain(items.iter().filter_map(evaluable).enumerate().map(|(index, item)| (index.to_string(), item))).collect())),
        DslValue::Object(entries) => Some(DslValue::Object(entries.iter().filter_map(|(key, entry)| evaluable(entry).map(|entry| (key.clone(), entry))).collect())),
        other => Some(other.clone()),
    }
}

/// 💉️ Gives every read node of an execution tree the snapshot this instance holds of the artifact it names.
pub fn overlay(instance: u64, tree: &mut Tree) {
    let store = store();
    let Some(share) = store.get(&instance).filter(|share| !share.snapshots.is_empty()) else { return };
    for neuron in tree.neurons.iter_mut().filter(|neuron| neuron.kind == "artifact.read") {
        let text = |artifact: &Dictionary, name: &str| artifact.get(name).and_then(Value::as_atom).and_then(Atom::as_str).map(str::to_string);
        let found = neuron.params.get("@artifact").and_then(Value::as_dictionary).and_then(|artifact| Some((text(artifact, "spaceId")?, text(artifact, "artifactId")?))).and_then(|key| share.snapshots.get(&key));
        let Some((revision, content)) = found else { continue };
        let entries = [("content", evaluable(content)), ("revision", Some(DslValue::String(revision.clone())))];
        for (key, value) in entries {
            if let Some(value) = value.and_then(|value| Value::from_value(value).ok()) {
                let params: Dictionary = std::mem::take(&mut neuron.params);
                neuron.params = params.insert(key, value);
            }
        }
    }
}

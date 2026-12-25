//! 🧮️ The one translation of a `Wfc3dSnapshot` into an engine job, shared by the fill run and by every view that
//! needs consistent candidates: pins and held choices are fixed, restrictions become initial domains, a scope limits
//! which slots are observed. Holds the two ephemeral local-only records a run needs across commands.

use super::WFC_3D_DEFAULT_RELATION;
use crate::Wfc3dSnapshot;
use semio_framework_job::{allocate_operation_id, Generation, Operation, RevisionId};
use semio_s_plugin_wfc_engine::ids::{NodeId, PatternId, RelationId};
use semio_s_plugin_wfc_engine::job::{SearchPulse, WfcJob};
use semio_s_plugin_wfc_engine::model::{CompiledModel, ModelBuilder};
use semio_s_plugin_wfc_engine::topology::{GraphTopology, GraphTopologyBuild};
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

const MAX_ID_BYTES: usize = 1_024;

fn validate_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > MAX_ID_BYTES {
        return Err("wfc3d-fill-id-invalid".into());
    }
    Ok(())
}

//#region 🔖️Preparation
/// 🏗️ The staged build of one job; each stage is one bounded unit of the fill run.
pub struct Wfc3dPreparation {
    snapshot: Arc<Wfc3dSnapshot>,
    held: BTreeMap<String, String>,
    scope: Option<BTreeSet<String>>,
    pattern_of: BTreeMap<String, PatternId>,
    tile_ids: Vec<String>,
    relation_of: BTreeMap<String, RelationId>,
    model: Option<CompiledModel>,
    topology: Option<GraphTopology>,
}

impl Wfc3dPreparation {
    pub fn new(snapshot: Arc<Wfc3dSnapshot>, held: BTreeMap<String, String>, scope: Option<BTreeSet<String>>) -> Self {
        Self { snapshot, held, scope, pattern_of: BTreeMap::new(), tile_ids: Vec::new(), relation_of: BTreeMap::new(), model: None, topology: None }
    }

    pub fn snapshot(&self) -> &Arc<Wfc3dSnapshot> {
        &self.snapshot
    }

    pub fn tile_ids(&self) -> &[String] {
        &self.tile_ids
    }

    /// 🧩️ Compiles tiles, weights and rules into the engine model.
    pub fn build_model(&mut self) -> Result<(), String> {
        let mut weights = Vec::new();
        for (index, tile) in self.snapshot.tiles.iter().enumerate() {
            validate_id(&tile.id)?;
            self.pattern_of.insert(tile.id.clone(), PatternId::from_index(index));
            self.tile_ids.push(tile.id.clone());
            weights.push(if tile.weight.is_finite() && tile.weight > 0.0 { tile.weight } else { 1.0 });
        }
        let mut relations: BTreeSet<String> = BTreeSet::new();
        for edge in &self.snapshot.edges {
            validate_id(&edge.relation)?;
            relations.insert(edge.relation.clone());
        }
        if self.snapshot.slots.is_empty() || weights.is_empty() {
            return Ok(());
        }
        if relations.is_empty() {
            relations.insert(WFC_3D_DEFAULT_RELATION.to_string());
        }
        let mut builder = ModelBuilder::new();
        for weight in &weights {
            builder.add_pattern(*weight);
        }
        for name in &relations {
            let relation = builder.add_relation(name);
            self.relation_of.insert(name.clone(), relation);
        }
        for rule in &self.snapshot.rules {
            validate_id(&rule.id)?;
            validate_id(&rule.tile_a_id)?;
            validate_id(&rule.tile_b_id)?;
            let Some(&a) = self.pattern_of.get(&rule.tile_a_id) else { continue };
            let Some(&b) = self.pattern_of.get(&rule.tile_b_id) else { continue };
            let named: Vec<_> = match &rule.relation {
                Some(name) => self.relation_of.get(name).copied().into_iter().collect(),
                None => self.relation_of.values().copied().collect(),
            };
            for relation in named {
                if rule.allowed {
                    builder.allow(relation, a, b);
                    builder.allow(relation, b, a);
                } else {
                    builder.deny(relation, a, b);
                    builder.deny(relation, b, a);
                }
            }
        }
        self.model = Some(builder.compile().map_err(|error| format!("{error:?}"))?);
        Ok(())
    }

    /// 🕸️ Compiles the undirected adjacency graph.
    pub fn build_topology(&mut self) -> Result<(), String> {
        let mut node_of = BTreeMap::new();
        for (index, slot) in self.snapshot.slots.iter().enumerate() {
            validate_id(&slot.id)?;
            if let Some(pinned) = &slot.pinned_tile_id {
                validate_id(pinned)?;
            }
            node_of.insert(slot.id.as_str(), NodeId::from_index(index));
        }
        let mut build = GraphTopologyBuild::new(self.snapshot.slots.len());
        for edge in &self.snapshot.edges {
            validate_id(&edge.from_slot_id)?;
            validate_id(&edge.to_slot_id)?;
            if let (Some(&from), Some(&to), Some(&relation)) = (node_of.get(edge.from_slot_id.as_str()), node_of.get(edge.to_slot_id.as_str()), self.relation_of.get(&edge.relation)) {
                build.add_arc(from, to, relation).map_err(|error| format!("{error:?}"))?;
                build.add_arc(to, from, relation).map_err(|error| format!("{error:?}"))?;
            }
        }
        loop {
            if let Some(topology) = build.step() {
                self.topology = Some(topology);
                return Ok(());
            }
        }
    }

    /// 📌️ Fixes pins and held choices, narrows restricted slots and scopes the observation.
    pub fn build_job(&mut self, operation: Operation) -> Result<WfcJob<GraphTopology>, String> {
        let mut fixed = Vec::new();
        for (index, slot) in self.snapshot.slots.iter().enumerate() {
            let chosen = slot.pinned_tile_id.as_deref().or_else(|| self.held.get(&slot.id).map(String::as_str));
            if let Some(&pattern) = chosen.and_then(|tile| self.pattern_of.get(tile)) {
                fixed.push((NodeId::from_index(index), pattern));
            }
        }
        let initial = semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::allowed_patterns(&self.snapshot);
        let scope = self.scope.as_ref().map(|ids| self.snapshot.slots.iter().enumerate().filter(|(_, slot)| ids.contains(&slot.id)).map(|(index, _)| NodeId::from_index(index)).collect());
        let model = self.model.take().ok_or("wfc3d-fill-model-missing")?;
        let topology = self.topology.take().ok_or("wfc3d-fill-topology-missing")?;
        Ok(WfcJob::new(operation, model, topology, self.snapshot.solver.job_config(), initial, fixed).with_scope(scope))
    }
}
//#endregion 🔖️Preparation

//#region 🔖️Candidates
/// 🔢️ What propagation alone leaves possible: per slot (document order) the candidate tile indices and the weighted
/// entropy, and the slot whose domain emptied when the document contradicts itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wfc3dCandidates {
    pub candidates: Vec<Vec<usize>>,
    pub entropy: Vec<Option<f64>>,
    pub contradiction: Option<usize>,
}

impl Wfc3dCandidates {
    pub fn count(&self, slot: usize) -> usize {
        self.candidates.get(slot).map_or(0, Vec::len)
    }
}

fn propagate(snapshot: &Wfc3dSnapshot, held: &BTreeMap<String, String>) -> Wfc3dCandidates {
    let slots = snapshot.slots.len();
    let empty = Wfc3dCandidates { candidates: vec![Vec::new(); slots], entropy: vec![None; slots], contradiction: None };
    if slots == 0 || snapshot.tiles.is_empty() {
        return empty;
    }
    let mut preparation = Wfc3dPreparation::new(Arc::new(snapshot.clone()), held.clone(), Some(BTreeSet::new()));
    let operation = Operation::new(allocate_operation_id(), RevisionId(0), Generation(0), snapshot.seed);
    let Ok(mut job) = preparation.build_model().and_then(|()| preparation.build_topology()).and_then(|()| preparation.build_job(operation)) else {
        return empty;
    };
    let solved = loop {
        match job.advance_one() {
            SearchPulse::Solved => break true,
            SearchPulse::Unsatisfiable => break false,
            _ => {}
        }
    };
    let candidates = (0..slots).map(|slot| job.domain(NodeId::from_index(slot)).map_or_else(Vec::new, |domain| domain.iter_ones().map(PatternId::index).collect())).collect::<Vec<Vec<usize>>>();
    let contradiction = (!solved).then(|| job.activity().contradiction.map(NodeId::index).or_else(|| candidates.iter().position(Vec::is_empty)).unwrap_or(0));
    Wfc3dCandidates { entropy: (0..slots).map(|slot| job.entropy(NodeId::from_index(slot))).collect(), candidates, contradiction }
}

fn digest(snapshot: &Wfc3dSnapshot, held: &BTreeMap<String, String>) -> u64 {
    let mut hasher = DefaultHasher::new();
    for slot in &snapshot.slots {
        (&slot.id, &slot.pinned_tile_id, &slot.restricted_tile_ids).hash(&mut hasher);
    }
    for edge in &snapshot.edges {
        (&edge.from_slot_id, &edge.to_slot_id, &edge.relation).hash(&mut hasher);
    }
    for tile in &snapshot.tiles {
        (&tile.id, tile.weight.to_bits()).hash(&mut hasher);
    }
    for rule in &snapshot.rules {
        (&rule.tile_a_id, &rule.tile_b_id, &rule.relation, rule.allowed).hash(&mut hasher);
    }
    held.hash(&mut hasher);
    hasher.finish()
}

/// 🎭️ The consistent candidates of `snapshot` with `held` choices fixed. The last answer is kept, so every window of
/// one render pass propagates once.
pub fn consistent_candidates(snapshot: &Wfc3dSnapshot, held: &BTreeMap<String, String>) -> Arc<Wfc3dCandidates> {
    static LAST: Mutex<Option<(u64, Arc<Wfc3dCandidates>)>> = Mutex::new(None);
    let key = digest(snapshot, held);
    if let Ok(last) = LAST.lock() {
        if let Some((_, candidates)) = last.as_ref().filter(|(digest, _)| *digest == key) {
            return Arc::clone(candidates);
        }
    }
    let candidates = Arc::new(propagate(snapshot, held));
    if let Ok(mut last) = LAST.lock() {
        *last = Some((key, Arc::clone(&candidates)));
    }
    candidates
}
//#endregion 🔖️Candidates

//#region 🔖️Records
/// 🔭️ What a run was asked for: the slots it observes (every slot when absent) and the tiles shown when it was asked,
/// on the revision they were shown on. A live run keeps all of them; a new run keeps those outside its slots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wfc3dRunScope {
    pub slots: Option<BTreeSet<String>>,
    pub revision: Vec<u8>,
    pub held: BTreeMap<String, String>,
}

/// 🎯️ What the next run of an app instance observes; absent means every slot. Ephemeral local-only.
pub struct Wfc3dRunScopes;

static SCOPES: Mutex<BTreeMap<u32, Wfc3dRunScope>> = Mutex::new(BTreeMap::new());
static REQUESTS: Mutex<BTreeMap<u32, u64>> = Mutex::new(BTreeMap::new());

impl Wfc3dRunScopes {
    pub fn set(instance: u32, scope: Option<Wfc3dRunScope>) {
        if let Ok(mut requests) = REQUESTS.lock() {
            *requests.entry(instance).or_default() += 1;
        }
        let Ok(mut scopes) = SCOPES.lock() else { return };
        match scope {
            Some(scope) => scopes.insert(instance, scope),
            None => scopes.remove(&instance),
        };
    }

    /// 🧹️ Forgets a served request, so that the next run of the run panel solves every slot.
    pub fn clear(instance: u32) {
        if let Ok(mut scopes) = SCOPES.lock() {
            scopes.remove(&instance);
        }
    }

    /// 🔔️ How often a run was asked for; a live run that sees it grow searches anew.
    pub fn request(instance: u32) -> u64 {
        REQUESTS.lock().ok().and_then(|requests| requests.get(&instance).copied()).unwrap_or_default()
    }

    pub fn get(instance: u32) -> Option<Wfc3dRunScope> {
        SCOPES.lock().ok()?.get(&instance).cloned()
    }
}

/// ⏳️ The app instances whose run is closing without a result; a request made meanwhile is answered with a notice.
pub struct Wfc3dClosingRuns;

static CLOSING: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

impl Wfc3dClosingRuns {
    pub fn set(instance: u32, closing: bool) {
        let Ok(mut runs) = CLOSING.lock() else { return };
        if closing {
            runs.insert(instance);
        } else {
            runs.remove(&instance);
        }
    }

    pub fn holds(instance: u32) -> bool {
        CLOSING.lock().is_ok_and(|runs| runs.contains(&instance))
    }
}

/// 📒️ The assignment an app instance last showed, bound to the document revision it was solved on: what a partial
/// collapse holds and what `keep-preview` pins. Ephemeral local-only.
pub struct Wfc3dShownAssignments;

type Shown = (Vec<u8>, BTreeMap<String, String>);
static SHOWN: Mutex<BTreeMap<u32, Shown>> = Mutex::new(BTreeMap::new());

impl Wfc3dShownAssignments {
    /// 🧷️ The record as it is, so that a run which ends without a result can put it back.
    pub fn record(instance: u32) -> Option<(Vec<u8>, BTreeMap<String, String>)> {
        SHOWN.lock().ok()?.get(&instance).cloned()
    }

    /// ↩️ Puts `previous` back over what a cancelled run showed; a released instance keeps no record.
    pub fn restore(instance: u32, previous: Option<(Vec<u8>, BTreeMap<String, String>)>) {
        let Ok(mut shown) = SHOWN.lock() else { return };
        if shown.remove(&instance).is_some() {
            shown.extend(previous.map(|previous| (instance, previous)));
        }
    }

    pub fn set(instance: u32, revision: &[u8], assignments: BTreeMap<String, String>) {
        if let Ok(mut shown) = SHOWN.lock() {
            shown.insert(instance, (revision.to_vec(), assignments));
        }
    }

    /// 🎞️ Folds one published tick: a keyframe replaces the record, a delta touches only the slots it names.
    pub fn apply(instance: u32, revision: &[u8], tick: &super::Wfc3dFillTickPayload) {
        let Ok(mut shown) = SHOWN.lock() else { return };
        let entry = shown.entry(instance).or_default();
        if (!tick.delta && tick.part == 0) || entry.0 != revision {
            *entry = (revision.to_vec(), BTreeMap::new());
        }
        for slot in &tick.removed {
            entry.1.remove(slot);
        }
        for (slot, tile) in &tick.assignments {
            match tile {
                Some(tile) => entry.1.insert(slot.clone(), tile.clone()),
                None => entry.1.remove(slot),
            };
        }
    }

    /// 🕰️ Whether the instance shows an assignment of another revision.
    pub fn is_stale(instance: u32, revision: &[u8]) -> bool {
        SHOWN.lock().is_ok_and(|shown| shown.get(&instance).is_some_and(|(source, assignments)| source != revision && !assignments.is_empty()))
    }

    pub fn get(instance: u32, revision: &[u8]) -> BTreeMap<String, String> {
        SHOWN.lock().ok().and_then(|shown| shown.get(&instance).filter(|(source, _)| source == revision).map(|(_, assignments)| assignments.clone())).unwrap_or_default()
    }
}

/// 🔎️ Whether an app instance still holds a run record.
pub fn holds_instance(instance: u32) -> bool {
    SCOPES.lock().is_ok_and(|scopes| scopes.contains_key(&instance)) || REQUESTS.lock().is_ok_and(|requests| requests.contains_key(&instance)) || SHOWN.lock().is_ok_and(|shown| shown.contains_key(&instance))
}

/// 🚪️ Drops every run record of a closing app instance.
pub fn release_instance(instance: u32) {
    if let Ok(mut scopes) = SCOPES.lock() {
        scopes.remove(&instance);
    }
    if let Ok(mut requests) = REQUESTS.lock() {
        requests.remove(&instance);
    }
    Wfc3dClosingRuns::set(instance, false);
    if let Ok(mut shown) = SHOWN.lock() {
        shown.remove(&instance);
    }
}
//#endregion 🔖️Records

//! 🧱️ The editor's 3D surface of a slot graph. A decided slot shows its tile's media in its own box; an open slot is a
//! light wireframe volume around a core that shrinks as candidates fall away, labelled with their number; an edge is a
//! bar between box centres. Search marks differ by shape and text, never by colour alone, and the view mode ghosts or
//! drops everything outside the neighbourhood of the selection.

use super::{cached_meshes_json, mesh_entry, tile_has_geometry, tile_mesh_id, WFC_3D_PLACEHOLDER_MESH};
use crate::editor::wfc3d::modes::edit::tools::fill::problem::consistent_candidates;
use crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillTickPayload;
use crate::editor::wfc3d::neighbourhood;
use crate::editor::wfc3d::transient::{assignment_index, Wfc3dTransient};
use crate::schema::snapshot::{Slot3d, SlotEdge, Wfc3dSnapshot};
use semio_plugin::{World3dAnnotation, World3dLeader, World3dMarker, World3dMarkerShape, World3dText, World3dTone, WORLD3D_ANNOTATIONS_MAX};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};

/// 🖼️ The mesh of an open slot's wireframe volume.
pub const FRAME_MESH: &str = "wfc:frame";
/// 🫀️ The mesh of the core inside an open slot.
pub const CORE_MESH: &str = "wfc:core";
/// 🔗️ The mesh of one edge bar.
pub const EDGE_MESH: &str = "wfc:edge";
const STRUT: f64 = 0.02;

/// 🆔️ The interaction target of a slot.
pub fn slot_target(id: &str) -> String {
    format!("slot:{id}")
}

/// 🆔️ The interaction target of an edge.
pub fn edge_target(id: &str) -> String {
    format!("edge:{id}")
}

/// 👓️ How much of the graph the pane shows around the selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewMode {
    #[default]
    All,
    Ghost,
    Isolate,
}

/// 🔎️ The pane's view: the mode and how many edges the neighbourhood of the selection reaches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreviewView {
    pub mode: ViewMode,
    pub depth: u32,
}

/// 🖍️ Everything the surface shows about the solve, whether it comes from the live run or the last committed one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewMarks {
    pub shown: BTreeMap<String, String>,
    pub counts: BTreeMap<String, u32>,
    pub active: Option<String>,
    pub wave: BTreeSet<String>,
    pub conflict: Option<String>,
    pub undone: BTreeSet<String>,
}

impl PreviewMarks {
    /// 🧊️ The committed solve completed by propagation: what is assigned or pinned is shown, every other slot counts
    /// the candidates still consistent with it, and a slot with exactly one is shown as decided.
    pub fn from_transient(document: &Wfc3dSnapshot, transient: &Wfc3dTransient) -> Self {
        let held: BTreeMap<String, String> = if transient.contradiction { BTreeMap::new() } else { assignment_index(transient, document).into_iter().map(|(slot, tile)| (slot.to_string(), tile.to_string())).collect() };
        let candidates = consistent_candidates(document, &held);
        let mut marks = Self { conflict: candidates.contradiction.and_then(|index| Some(document.slots.get(index)?.id.clone())), ..Self::default() };
        for (index, slot) in document.slots.iter().enumerate() {
            let tile = held.get(&slot.id).or(slot.pinned_tile_id.as_ref()).cloned().or_else(|| match candidates.candidates.get(index).map(Vec::as_slice) {
                Some([only]) => document.tiles.get(*only).map(|tile| tile.id.clone()),
                _ => None,
            });
            match tile.filter(|_| marks.conflict.is_none() && !transient.contradiction) {
                Some(tile) => {
                    marks.shown.insert(slot.id.clone(), tile);
                }
                None => {
                    marks.counts.insert(slot.id.clone(), candidates.count(index) as u32);
                }
            }
        }
        marks
    }

    /// ↩️ How many candidates a slot shown as contradicted has again: the search publishes after it has rewound, so the
    /// mark of a step can stand beside a count above zero. `None` while nothing fits.
    pub fn taken_back(&self, slot: &str) -> Option<u32> {
        if self.conflict.as_deref() != Some(slot) {
            return None;
        }
        self.counts.get(slot).copied().or_else(|| self.shown.contains_key(slot).then_some(1)).filter(|count| *count > 0)
    }

    /// 🔢️ The candidates of a slot that shows no tile: the published count, else one for a pinned slot, whose count a
    /// tick leaves out because it is closed, and every tile for a slot nothing is known about yet.
    pub fn open_count(&self, slot: &Slot3d, tiles: usize) -> u32 {
        self.counts.get(&slot.id).copied().unwrap_or(if slot.pinned_tile_id.is_some() { 1 } else { tiles as u32 })
    }

    /// 🏃️ The live tick of a run.
    pub fn from_fill(payload: &Wfc3dFillTickPayload) -> Self {
        Self {
            shown: payload.assignments.iter().filter_map(|(slot, tile)| Some((slot.clone(), tile.clone()?))).collect(),
            counts: payload.counts.clone(),
            active: payload.active.clone(),
            wave: payload.wave.iter().cloned().collect(),
            conflict: payload.conflict.clone(),
            undone: payload.undone.iter().cloned().collect(),
        }
    }
}

fn push_box(positions: &mut Vec<f64>, indices: &mut Vec<u32>, low: [f64; 3], high: [f64; 3]) {
    let base = (positions.len() / 3) as u32;
    for corner in 0..8 {
        for axis in 0..3 {
            positions.push(if corner >> axis & 1 == 0 { low[axis] } else { high[axis] });
        }
    }
    for face in [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]] {
        indices.extend([face[0], face[1], face[2], face[0], face[2], face[3]].map(|corner| base + corner));
    }
}

fn box_mesh(id: &str, boxes: &[([f64; 3], [f64; 3])], color: [f64; 4]) -> Value {
    let (mut positions, mut indices) = (Vec::new(), Vec::new());
    for (low, high) in boxes {
        push_box(&mut positions, &mut indices, *low, *high);
    }
    mesh_entry(id, &positions, &indices, Some(color))
}

/// 🥽️ The tile catalogue plus the three meshes of the editor's own marks.
pub fn meshes_json(document: &Wfc3dSnapshot) -> String {
    let mut struts = Vec::new();
    for axis in 0..3 {
        for corner in 0..4 {
            let (mut low, mut high) = ([0.0; 3], [0.0; 3]);
            for (position, other) in (0..3).filter(|other| *other != axis).enumerate() {
                let at = if corner >> position & 1 == 0 { 0.0 } else { 1.0 - STRUT };
                low[other] = at;
                high[other] = at + STRUT;
            }
            high[axis] = 1.0;
            struts.push((low, high));
        }
    }
    let own = [box_mesh(FRAME_MESH, &struts, [0.55, 0.6, 0.68, 1.0]), box_mesh(CORE_MESH, &[([0.0; 3], [1.0; 3])], [0.78, 0.81, 0.86, 1.0]), box_mesh(EDGE_MESH, &[([0.0; 3], [1.0; 3])], [0.45, 0.47, 0.54, 1.0])];
    let catalogue = cached_meshes_json(document);
    let own = own.iter().map(Value::to_string).collect::<Vec<_>>().join(",");
    format!("{},{own}]", catalogue.strip_suffix(']').unwrap_or("["))
}

fn centre(slot: &Slot3d) -> [f64; 3] {
    [slot.x + slot.width / 2.0, slot.y + slot.height / 2.0, slot.z + slot.depth / 2.0]
}

fn extent(slot: &Slot3d) -> [f64; 3] {
    [slot.width.max(f64::EPSILON), slot.height.max(f64::EPSILON), slot.depth.max(f64::EPSILON)]
}

fn instance(id: String, mesh: &str, position: [f64; 3], rotation: [f64; 4], scale: [f64; 3], label: String, target: String, granularity: &str, ghost: bool) -> Value {
    let mut record = json!({ "id": id, "meshId": mesh, "position": position, "rotation": rotation, "scale": scale, "label": label, "interactionId": target, "interactionGranularityId": granularity });
    if ghost {
        record["disabled"] = Value::Bool(true);
    }
    record
}

/// 🔭️ The slots the view keeps in full: everything, unless a ghosting or isolating view has a selection to centre on.
/// A selected edge stands for its two slots, and a running search keeps the slot it works on.
pub fn focus(document: &Wfc3dSnapshot, marks: &PreviewMarks, selected: &[String], view: PreviewView) -> Option<BTreeSet<String>> {
    if view.mode == ViewMode::All {
        return None;
    }
    let targets: HashSet<&str> = selected.iter().map(String::as_str).collect();
    let mut seeds: BTreeSet<String> = document.slots.iter().filter(|slot| targets.contains(slot_target(&slot.id).as_str())).map(|slot| slot.id.clone()).collect();
    for edge in document.edges.iter().filter(|edge| targets.contains(edge_target(&edge.id).as_str())) {
        seeds.extend([edge.from_slot_id.clone(), edge.to_slot_id.clone()]);
    }
    if seeds.is_empty() {
        return None;
    }
    let mut kept = neighbourhood::within(document, &seeds, Some(view.depth));
    kept.extend(marks.active.iter().chain(&marks.conflict).cloned());
    Some(kept)
}

fn rotation_to(direction: [f64; 3]) -> [f64; 4] {
    if direction[0] < -1.0 + 1e-9 {
        return [0.0, 0.0, 1.0, 0.0];
    }
    let raw = [0.0, -direction[2], direction[1], 1.0 + direction[0]];
    let length = raw.iter().map(|value| value * value).sum::<f64>().sqrt();
    raw.map(|value| value / length)
}

fn rotate([x, y, z, w]: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [v[0] + w * t[0] + y * t[2] - z * t[1], v[1] + w * t[1] + z * t[0] - x * t[2], v[2] + w * t[2] + x * t[1] - y * t[0]]
}

fn edge_record(edge: &SlotEdge, from: &Slot3d, to: &Slot3d, in_wave: bool, ghost: bool) -> Option<Value> {
    let (start, end) = (centre(from), centre(to));
    let span = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let length = span.iter().map(|value| value * value).sum::<f64>().sqrt();
    if length <= f64::EPSILON {
        return None;
    }
    let smallest = extent(from).into_iter().chain(extent(to)).fold(f64::INFINITY, f64::min);
    let thickness = smallest * if in_wave { 0.09 } else { 0.03 };
    let rotation = rotation_to(span.map(|value| value / length));
    let offset = rotate(rotation, [0.0, thickness / 2.0, thickness / 2.0]);
    let position = [start[0] - offset[0], start[1] - offset[1], start[2] - offset[2]];
    Some(instance(edge_target(&edge.id), EDGE_MESH, position, rotation, [length, thickness, thickness], format!("{} → {} · {}", edge.from_slot_id, edge.to_slot_id, edge.relation), edge_target(&edge.id), "edge", ghost))
}

/// 🗃️ The records of one slot or edge and the fingerprint of everything they were built from.
struct Built {
    look: u64,
    seen: u64,
    records: Vec<(Value, String)>,
}

/// 🗃️ The records of a pane's last render; a slot or edge is built again only when what it shows changed.
#[derive(Default)]
pub struct SceneCache {
    slots: HashMap<String, Built>,
    edges: HashMap<String, Built>,
    round: u64,
    pub built: usize,
}

fn fingerprint(seed: impl Hash, slots: &[&Slot3d]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    seed.hash(&mut hasher);
    for slot in slots {
        slot.id.hash(&mut hasher);
        [slot.x, slot.y, slot.z, slot.width, slot.height, slot.depth].map(f64::to_bits).hash(&mut hasher);
    }
    hasher.finish()
}

fn hold(held: &mut HashMap<String, Built>, id: &str, look: u64, round: u64, built: &mut usize, build: impl FnOnce() -> Vec<Value>) {
    if let Some(entry) = held.get_mut(id).filter(|entry| entry.look == look) {
        entry.seen = round;
        return;
    }
    *built += 1;
    held.insert(id.to_string(), Built { look, seen: round, records: build().into_iter().map(|record| { let text = record.to_string(); (record, text) }).collect() });
}

fn slot_records(slot: &Slot3d, shown: Option<(&String, bool)>, count: u32, tiles: usize, ghost: bool) -> Vec<Value> {
    let identity = [0.0, 0.0, 0.0, 1.0];
    let corner = [slot.x, slot.y, slot.z];
    let size = extent(slot);
    let mut records = Vec::new();
    match shown {
        Some((tile, has_geometry)) => {
            let mesh = if has_geometry { tile_mesh_id(tile) } else { WFC_3D_PLACEHOLDER_MESH.to_string() };
            records.push(instance(slot.id.clone(), &mesh, corner, identity, size, format!("{} · {tile}", slot.id), slot_target(&slot.id), "node", ghost));
        }
        None => {
            let label = format!("{} · {count}", slot.id);
            records.push(instance(format!("{}#frame", slot.id), FRAME_MESH, corner, identity, size, label.clone(), slot_target(&slot.id), "node", ghost));
            if !ghost {
                let fraction = 0.12 + 0.38 * f64::from(count) / tiles.max(1) as f64;
                let core = size.map(|side| side * fraction.min(0.5));
                let position = [0, 1, 2].map(|axis| corner[axis] + (size[axis] - core[axis]) / 2.0);
                records.push(instance(slot.id.clone(), CORE_MESH, position, identity, core, label, slot_target(&slot.id), "node", false));
            }
        }
    }
    records
}

impl SceneCache {
    /// 🧱️ Every instance of the surface, slots in document order, then edges, beside their JSON array.
    pub fn update(&mut self, document: &Wfc3dSnapshot, marks: &PreviewMarks, selected: &[String], view: PreviewView) -> (Vec<&Value>, String) {
        self.round += 1;
        let round = self.round;
        let kept = focus(document, marks, selected, view);
        let hidden = |id: &str| kept.as_ref().is_some_and(|kept| !kept.contains(id));
        let tiles: BTreeMap<&str, bool> = document.tiles.iter().map(|tile| (tile.id.as_str(), tile_has_geometry(tile))).collect();
        let mut slot_ids = Vec::with_capacity(document.slots.len());
        for slot in &document.slots {
            let ghost = hidden(&slot.id);
            if ghost && view.mode == ViewMode::Isolate {
                continue;
            }
            let shown = marks.shown.get(&slot.id).and_then(|tile| Some((tile, *tiles.get(tile.as_str())?)));
            let count = if shown.is_some() { 1 } else { marks.open_count(slot, tiles.len()) };
            let look = fingerprint((shown, count, tiles.len(), ghost), &[slot]);
            hold(&mut self.slots, &slot.id, look, round, &mut self.built, || slot_records(slot, shown, count, tiles.len(), ghost));
            slot_ids.push(slot.id.as_str());
        }
        let by_id: BTreeMap<&str, &Slot3d> = document.slots.iter().map(|slot| (slot.id.as_str(), slot)).collect();
        let mut edge_ids = Vec::with_capacity(document.edges.len());
        for edge in &document.edges {
            let (Some(from), Some(to)) = (by_id.get(edge.from_slot_id.as_str()), by_id.get(edge.to_slot_id.as_str())) else { continue };
            let ghost = hidden(&from.id) || hidden(&to.id);
            if ghost && view.mode == ViewMode::Isolate {
                continue;
            }
            let wave = marks.wave.contains(&from.id) || marks.wave.contains(&to.id);
            let look = fingerprint((&edge.relation, wave, ghost), &[from, to]);
            hold(&mut self.edges, &edge.id, look, round, &mut self.built, || edge_record(edge, from, to, wave, ghost).into_iter().collect());
            edge_ids.push(edge.id.as_str());
        }
        self.slots.retain(|_, entry| entry.seen == round);
        self.edges.retain(|_, entry| entry.seen == round);
        let mut records = Vec::new();
        let mut json = String::from("[");
        for (record, text) in slot_ids.iter().filter_map(|id| self.slots.get(*id)).chain(edge_ids.iter().filter_map(|id| self.edges.get(*id))).flat_map(|entry| &entry.records) {
            if !records.is_empty() {
                json.push(',');
            }
            json.push_str(text);
            records.push(record);
        }
        json.push(']');
        (records, json)
    }
}

/// 🪟️ The most panes whose records are kept.
const PANES: usize = 8;
static CACHES: std::sync::Mutex<VecDeque<(String, SceneCache)>> = std::sync::Mutex::new(VecDeque::new());

/// 🗃️ Renders with the records `pane` kept from its last render, evicting the pane unused longest.
pub fn with_cache<R>(pane: &str, render: impl FnOnce(&mut SceneCache) -> R) -> R {
    let Ok(mut caches) = CACHES.lock() else { return render(&mut SceneCache::default()) };
    let mut cache = caches.iter().position(|(held, _)| held == pane).and_then(|at| caches.remove(at)).map_or_else(SceneCache::default, |(_, cache)| cache);
    let result = render(&mut cache);
    caches.push_back((pane.to_string(), cache));
    if caches.len() > PANES {
        caches.pop_front();
    }
    result
}

/// 🧱️ Every instance of the surface, built from nothing.
pub fn records(document: &Wfc3dSnapshot, marks: &PreviewMarks, selected: &[String], view: PreviewView) -> Vec<Value> {
    SceneCache::default().update(document, marks, selected, view).0.into_iter().cloned().collect()
}

fn text(en: impl Into<String>, de: impl Into<String>) -> World3dText {
    World3dText::new(en, de)
}

/// 🏷️ The labels and marks of the slots in view, the most urgent first: contradiction, active, taken back, selected, then
/// the other open slots; the surface carries at most [`WORLD3D_ANNOTATIONS_MAX`].
pub fn annotations(document: &Wfc3dSnapshot, marks: &PreviewMarks, selected: &[String], view: PreviewView) -> Vec<World3dAnnotation> {
    let kept = focus(document, marks, selected, view);
    let targets: HashSet<&str> = selected.iter().map(String::as_str).collect();
    let mut ranked: Vec<(u8, usize, World3dAnnotation)> = Vec::new();
    let mut ordinary = 0usize;
    for (index, slot) in document.slots.iter().enumerate() {
        if kept.as_ref().is_some_and(|kept| !kept.contains(&slot.id)) {
            continue;
        }
        let conflict = marks.conflict.as_ref() == Some(&slot.id);
        let active = marks.active.as_ref() == Some(&slot.id);
        let undone = marks.undone.contains(&slot.id);
        let open = !marks.shown.contains_key(&slot.id);
        let rank = match (conflict, active, undone, targets.contains(slot_target(&slot.id).as_str())) {
            (true, ..) => 0,
            (_, true, ..) => 1,
            (_, _, true, _) => 2,
            (.., true) => 3,
            _ => 4,
        };
        if rank == 4 {
            if ordinary >= WORLD3D_ANNOTATIONS_MAX {
                continue;
            }
            ordinary += usize::from(!marks.shown.contains_key(&slot.id) || slot.pinned_tile_id.is_some());
        }
        let anchor = centre(slot);
        let top = [anchor[0], anchor[1], slot.z + slot.depth];
        let selected_here = targets.contains(slot_target(&slot.id).as_str());
        if open || conflict || active || undone || selected_here {
            let name = if selected_here { slot.id.as_str() } else { "" };
            let name = if selected_here && (open || conflict || active || undone) { format!("{name} · ") } else { name.to_string() };
            let back = marks.taken_back(&slot.id);
            let sign = if back.is_some() { "✕ ↶ " } else if conflict { "✕ " } else if active { "▶ " } else if undone { "↶ " } else { "" };
            let count = if open { marks.open_count(slot, document.tiles.len()).to_string() } else if conflict || active || undone { "1".to_string() } else { String::new() };
            let (restricted_en, restricted_de) = if open && !slot.restricted_tile_ids.is_empty() { (" restricted", " eingeschränkt") } else { ("", "") };
            let tone = if back.is_some() { World3dTone::Warning } else if conflict { World3dTone::Danger } else if active { World3dTone::Primary } else if undone { World3dTone::Warning } else { World3dTone::Neutral };
            ranked.push((rank, index, World3dAnnotation::Leader(World3dLeader { id: format!("count:{}", slot.id), anchor: anchor.into(), label_offset_px: [0.0, -16.0], text: text(format!("{name}{sign}{count}{restricted_en}"), format!("{name}{sign}{count}{restricted_de}")), tone, color: None })));
        }
        let mut mark = |kind: &str, shape: World3dMarkerShape, label: World3dText, tone: World3dTone| ranked.push((rank, index, World3dAnnotation::Marker(World3dMarker { id: format!("{kind}:{}", slot.id), position: top.into(), shape, axis: None, text: label, tone, color: None })));
        if let Some(back) = marks.taken_back(&slot.id) {
            mark("conflict", World3dMarkerShape::Cross, text(format!("Contradicted, taken back · {back} possible again"), format!("Widerspruch, zurückgenommen · wieder {back} möglich")), World3dTone::Warning);
        } else if conflict {
            mark("conflict", World3dMarkerShape::Cross, text("Contradiction: no candidate left", "Widerspruch: kein Kandidat übrig"), World3dTone::Danger);
        }
        if active {
            mark("active", World3dMarkerShape::Ring, text("Choosing here", "Wird hier gewählt"), World3dTone::Primary);
        }
        if undone {
            mark("undone", World3dMarkerShape::Dot, text("Choice taken back", "Wahl zurückgenommen"), World3dTone::Warning);
        }
        if slot.pinned_tile_id.is_some() {
            mark("pinned", World3dMarkerShape::Dot, text("Pinned", "Angeheftet"), World3dTone::Secondary);
        }
    }
    ranked.sort_by_key(|(rank, index, _)| (*rank, *index));
    ranked.into_iter().take(WORLD3D_ANNOTATIONS_MAX).map(|(_, _, annotation)| annotation).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

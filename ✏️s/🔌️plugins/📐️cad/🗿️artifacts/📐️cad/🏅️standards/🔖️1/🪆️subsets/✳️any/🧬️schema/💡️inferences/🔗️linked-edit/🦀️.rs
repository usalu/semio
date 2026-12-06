//! 🔗️ `linked-edit` — editing inside a model space (`✏️s/🔌️plugins/📐️cad/AGENTS.md`, `## ModelSpace`): when a primitive is edited, every primitive with the same hash in every linked model is edited too, and models the edit cannot be carried into are reported as no longer linked.
//!
//! 🧾 Hashes are derived by [`crate::primitive_hash`] and recomputed after the edit; nothing here stores a hash. TypeScript twin: `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🔗️linked-edit/🟦️.ts`. Language-agnostic cases: `🧪️tests/🧫️fixtures/🔗️linked-editing/🔣️.json`.

use crate::primitive_hash::{primitive_hashes, primitive_vertex_ids, CadPrimitiveHashes, CadPrimitiveKind};
use semio_s_artifact_cad_cad_model::geometry::{CadFace, CadGeometry};
use std::collections::{BTreeMap, BTreeSet};

/// 🚨️ Fault notice code (en + de texts: `✏️editor/📣️fault-notices`) of a model the edit could not be carried into.
pub const CAD_MODELS_UNLINKED_CODE: &str = "cad.link.models-unlinked";

//#region 🔗️Types
/// 🗂️ One model of a model space with its geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct CadLinkedModel {
    pub id: String,
    pub geometry: CadGeometry,
}

/// ✏️ A geometry edit event; the read side (hashes, links) is derived from the edited geometry.
#[derive(Clone, Debug, PartialEq)]
pub enum CadGeometryEdit {
    TranslatePrimitives { moves: Vec<CadPrimitiveMove> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CadPrimitiveMove {
    pub primitive_id: String,
    pub delta: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CadLinkedPrimitive {
    pub model_id: String,
    pub primitive_id: String,
    pub kind: CadPrimitiveKind,
}

/// ⚠️ `model_id` could not follow the edit made in `origin_model_id`: it is no longer linked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CadUnlinkWarning {
    pub code: &'static str,
    pub origin_model_id: String,
    pub model_id: String,
    pub primitive_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CadLinkedEditOutcome {
    pub edited: Vec<CadLinkedPrimitive>,
    pub warnings: Vec<CadUnlinkWarning>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CadLinkedEditError {
    UnknownModel(String),
    UnknownPrimitive(String),
    Unrepresentable(String),
}
//#endregion 🔗️Types

//#region 🔄️Transfer
/// 🔄️ Copies `face_ids` with their whole subtree into a new model; ids get `prefix`, scalars are untouched, so every copy has the hash of its source.
pub fn transfer_primitives(source: &CadGeometry, face_ids: &[String], prefix: &str) -> CadGeometry {
    let faces: Vec<&CadFace> = source.faces.iter().filter(|face| face_ids.contains(&face.id)).collect();
    let wire_ids: BTreeSet<&str> = faces.iter().flat_map(|face| face.wire_ids.iter().map(String::as_str)).collect();
    let wires: Vec<_> = source.wires.iter().filter(|wire| wire_ids.contains(wire.id.as_str())).collect();
    let edge_ids: BTreeSet<&str> = wires.iter().flat_map(|wire| wire.edge_ids.iter().map(String::as_str)).collect();
    let edges: Vec<_> = source.edges.iter().filter(|edge| edge_ids.contains(edge.id.as_str())).collect();
    let vertex_ids: BTreeSet<&str> = edges.iter().flat_map(|edge| edge.vertex_ids.iter().map(String::as_str)).collect();
    let renamed = |id: &String| format!("{prefix}{id}");
    CadGeometry {
        vertices: source.vertices.iter().filter(|vertex| vertex_ids.contains(vertex.id.as_str())).map(|vertex| semio_s_artifact_cad_cad_model::geometry::CadVertex { id: renamed(&vertex.id), position: vertex.position }).collect(),
        edges: edges.iter().map(|edge| semio_s_artifact_cad_cad_model::geometry::CadEdge { id: renamed(&edge.id), vertex_ids: edge.vertex_ids.iter().map(renamed).collect(), curve: edge.curve.clone() }).collect(),
        wires: wires.iter().map(|wire| semio_s_artifact_cad_cad_model::geometry::CadWire { id: renamed(&wire.id), edge_ids: wire.edge_ids.iter().map(renamed).collect() }).collect(),
        faces: faces.iter().map(|face| CadFace { id: renamed(&face.id), wire_ids: face.wire_ids.iter().map(renamed).collect(), surface: face.surface.clone() }).collect(),
        ..CadGeometry::default()
    }
}
//#endregion 🔄️Transfer

//#region 📐️Refit
/// 🧵️ The vertex ids of a wire in traversal order, shared with the transformation crate.
pub fn wire_vertex_chain(geometry: &CadGeometry, wire_id: &str) -> Vec<String> {
    let mut chain: Vec<String> = Vec::new();
    let Some(wire) = geometry.wires.iter().find(|wire| wire.id == wire_id) else { return chain };
    for edge in wire.edge_ids.iter().filter_map(|id| geometry.edges.iter().find(|edge| &edge.id == id)) {
        let [first, second] = [edge.vertex_ids.first(), edge.vertex_ids.get(1)];
        let (Some(first), Some(second)) = (first, second) else { continue };
        match chain.last() {
            None => chain.extend([first.clone(), second.clone()]),
            Some(last) if last == first => chain.push(second.clone()),
            Some(last) if last == second => chain.push(first.clone()),
            Some(_) => chain.extend([first.clone(), second.clone()]),
        }
    }
    if chain.len() > 1 && chain.first() == chain.last() {
        chain.pop();
    }
    chain
}

fn refit_plane(geometry: &mut CadGeometry, moved: &BTreeSet<String>) {
    let positions: BTreeMap<String, [f64; 3]> = geometry.vertices.iter().map(|vertex| (vertex.id.clone(), vertex.position)).collect();
    let refits: Vec<(usize, [f64; 3], [f64; 3])> = geometry
        .faces
        .iter()
        .enumerate()
        .filter_map(|(index, face)| {
            let chain: Vec<[f64; 3]> = wire_vertex_chain(geometry, face.wire_ids.first()?).iter().filter_map(|id| positions.get(id).copied()).collect();
            let touched = wire_vertex_chain(geometry, face.wire_ids.first()?).iter().any(|id| moved.contains(id));
            if !touched || chain.len() < 3 {
                return None;
            }
            let count = chain.len() as f64;
            let origin = [0, 1, 2].map(|axis| chain.iter().map(|point| point[axis]).sum::<f64>() / count);
            let mut newell = [0.0_f64; 3];
            for (index, current) in chain.iter().enumerate() {
                let next = chain[(index + 1) % chain.len()];
                newell[0] += (current[1] - next[1]) * (current[2] + next[2]);
                newell[1] += (current[2] - next[2]) * (current[0] + next[0]);
                newell[2] += (current[0] - next[0]) * (current[1] + next[1]);
            }
            let length = (newell[0] * newell[0] + newell[1] * newell[1] + newell[2] * newell[2]).sqrt();
            if length <= 1e-12 {
                return None;
            }
            let mut normal = newell.map(|component| component / length);
            let old = face.surface.normal;
            if normal[0] * old[0] + normal[1] * old[1] + normal[2] * old[2] < 0.0 {
                normal = normal.map(|component| -component);
            }
            Some((index, origin, normal))
        })
        .collect();
    for (index, origin, normal) in refits {
        geometry.faces[index].surface.origin = origin;
        geometry.faces[index].surface.normal = normal;
    }
}
//#endregion 📐️Refit

//#region 🔗️Apply
fn shares_a_hash(left: &CadPrimitiveHashes, right: &CadPrimitiveHashes) -> bool {
    CadPrimitiveHashes::all_kinds().into_iter().any(|kind| left.of_kind(kind).values().any(|hash| right.contains_hash(kind, hash)))
}

fn is_derivable_container(geometry: &CadGeometry, before: &CadPrimitiveHashes, origin_before: &CadPrimitiveHashes, kind: CadPrimitiveKind, id: &str) -> bool {
    let shell_linked = |shell_id: &String| geometry.shells.iter().find(|shell| &shell.id == shell_id).is_some_and(|shell| shell.face_ids.iter().all(|face| before.faces.get(face).is_some_and(|hash| origin_before.contains_hash(CadPrimitiveKind::Face, hash))));
    match kind {
        CadPrimitiveKind::Shell => shell_linked(&id.to_string()),
        CadPrimitiveKind::Solid => geometry.solids.iter().find(|solid| solid.id == id).is_some_and(|solid| solid.shell_ids.iter().all(|shell| before.shells.get(shell).is_some_and(|hash| origin_before.contains_hash(CadPrimitiveKind::Shell, hash)) || shell_linked(shell))),
        _ => false,
    }
}

fn unlinked_primitive_ids(geometry: &CadGeometry, origin_before: &CadPrimitiveHashes, origin_after: &CadPrimitiveHashes, before: &CadPrimitiveHashes, after: &CadPrimitiveHashes) -> Vec<String> {
    let mut ids = Vec::new();
    for kind in CadPrimitiveHashes::all_kinds() {
        let origin_outcomes: BTreeMap<&str, BTreeSet<&str>> = origin_before.of_kind(kind).iter().fold(BTreeMap::new(), |mut acc, (id, hash)| {
            acc.entry(hash.as_str()).or_default().insert(origin_after.of_kind(kind).get(id).map_or("", String::as_str));
            acc
        });
        for (id, hash) in before.of_kind(kind) {
            let now = after.of_kind(kind).get(id).map_or("", String::as_str);
            let diverged = match origin_outcomes.get(hash.as_str()) {
                Some(outcomes) => !outcomes.contains(now),
                None => now != hash && !is_derivable_container(geometry, before, origin_before, kind, id),
            };
            if diverged {
                ids.push(id.clone());
            }
        }
    }
    ids
}

/// 🔗️ Applies `edit` in `origin_model_id` and in every linked model's primitives with the same hash, refits the planar faces the edit moved, and reports each linked model the edit could not be carried into (the primitive has no equal-hash counterpart there, or primitives of that model without a counterpart in the origin changed unless they are shells or solids composed only of linked primitives, or a pair of equal-hash primitives diverged).
pub fn apply_linked_edit(models: &mut [CadLinkedModel], origin_model_id: &str, edit: &CadGeometryEdit) -> Result<CadLinkedEditOutcome, CadLinkedEditError> {
    let CadGeometryEdit::TranslatePrimitives { moves } = edit;
    let origin = models.iter().position(|model| model.id == origin_model_id).ok_or_else(|| CadLinkedEditError::UnknownModel(origin_model_id.to_string()))?;
    let before: Vec<CadPrimitiveHashes> = models.iter().map(|model| primitive_hashes(&model.geometry)).collect();
    let mut resolved = Vec::new();
    for primitive_move in moves {
        let (kind, hash) = before[origin].lookup(&primitive_move.primitive_id).map(|(kind, hash)| (kind, hash.to_string())).ok_or_else(|| CadLinkedEditError::UnknownPrimitive(primitive_move.primitive_id.clone()))?;
        resolved.push((kind, hash, primitive_move.delta));
    }
    let mut outcome = CadLinkedEditOutcome::default();
    let mut matched = vec![0_usize; models.len()];
    for (index, model) in models.iter_mut().enumerate() {
        let mut deltas: BTreeMap<String, [f64; 3]> = BTreeMap::new();
        for (kind, hash, delta) in &resolved {
            let ids = before[index].ids_with(*kind, hash);
            matched[index] += ids.len();
            for vertex_id in ids.iter().flat_map(|id| primitive_vertex_ids(&model.geometry, id).unwrap_or_default()) {
                let total = deltas.entry(vertex_id).or_insert([0.0; 3]);
                *total = [0, 1, 2].map(|axis| total[axis] + delta[axis]);
            }
            outcome.edited.extend(ids.into_iter().map(|primitive_id| CadLinkedPrimitive { model_id: model.id.clone(), primitive_id, kind: *kind }));
        }
        for vertex in model.geometry.vertices.iter_mut() {
            if let Some(delta) = deltas.get(&vertex.id) {
                vertex.position = [0, 1, 2].map(|axis| vertex.position[axis] + delta[axis]);
            }
        }
        refit_plane(&mut model.geometry, &deltas.keys().cloned().collect());
    }
    let after: Vec<CadPrimitiveHashes> = models.iter().map(|model| primitive_hashes(&model.geometry)).collect();
    for (index, model) in models.iter().enumerate().filter(|(index, _)| *index != origin) {
        if !shares_a_hash(&before[origin], &before[index]) {
            continue;
        }
        let primitive_ids = unlinked_primitive_ids(&model.geometry, &before[origin], &after[origin], &before[index], &after[index]);
        if matched[index] == 0 || !primitive_ids.is_empty() {
            outcome.warnings.push(CadUnlinkWarning { code: CAD_MODELS_UNLINKED_CODE, origin_model_id: origin_model_id.to_string(), model_id: model.id.clone(), primitive_ids });
        }
    }
    Ok(outcome)
}
//#endregion 🔗️Apply

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

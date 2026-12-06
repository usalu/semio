//! #️⃣ `primitive-hash` — derived inference: the always up-to-date content hash of every geometry primitive (`✏️s/🔌️plugins/📐️cad/AGENTS.md`, `## Primitive`).
//!
//! 🌳 A hash is derived from the primitive's scalars, its child primitives' hashes and its referenced primitives' hashes — never from ids and never from attributes — so equal primitives hash equally across models. Hashes are read-side values recomputed from the geometry, never stored. TypeScript twin: `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🟦️.ts` (`hashModelPrimitives`).

use semio_s_artifact_cad_cad_model::geometry::{CadEdgeCurve, CadGeometry};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::{BTreeMap, HashMap};

//#region #️⃣Digest
const FNV_128_OFFSET: u128 = 0x6c62272e07bb014262b821756295c58d;
const FNV_128_PRIME: u128 = 0x0000000001000000000000000000013b;
const TICKS_PER_UNIT: f64 = 1e9;
const MISSING: &str = "~";

/// #️⃣ 128-bit FNV-1a digest as 32 lowercase hex digits.
pub fn fnv1a_128_hex(input: &str) -> String {
    let digest = input.bytes().fold(FNV_128_OFFSET, |hash, byte| (hash ^ u128::from(byte)).wrapping_mul(FNV_128_PRIME));
    format!("{digest:032x}")
}

fn ticks(value: f64) -> i64 {
    (value * TICKS_PER_UNIT + 0.5).floor() as i64
}

fn triple(value: [f64; 3]) -> String {
    format!("{},{},{}", ticks(value[0]), ticks(value[1]), ticks(value[2]))
}

fn optional_triple(value: Option<[f64; 3]>) -> String {
    value.map_or_else(|| "-".to_string(), triple)
}

fn optional_scalar(value: Option<f64>) -> String {
    value.map_or_else(|| "-".to_string(), |scalar| ticks(scalar).to_string())
}

fn triples(values: &[[f64; 3]]) -> String {
    values.iter().map(|value| triple(*value)).collect::<Vec<_>>().join("/")
}

fn curve_key(curve: &CadEdgeCurve) -> String {
    if curve.kind == "line" {
        return "line".to_string();
    }
    [
        curve.kind.clone(),
        optional_triple(curve.center),
        optional_triple(curve.normal),
        optional_scalar(curve.radius),
        optional_triple(curve.major_axis),
        optional_scalar(curve.major_radius),
        optional_scalar(curve.minor_radius),
        triples(&curve.poles),
        curve.degree.map_or_else(|| "-".to_string(), |degree| degree.to_string()),
        curve.through.to_string(),
        triples(&curve.points),
    ]
    .join(";")
}

fn digest(kind: &str, payload: &str) -> String {
    fnv1a_128_hex(&format!("{kind}|{payload}"))
}
//#endregion #️⃣Digest

//#region #️⃣Hashes
/// 🧱️ The topology kinds a primitive hash is defined for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CadPrimitiveKind {
    Vertex,
    Edge,
    Wire,
    Face,
    Shell,
    Solid,
}

impl CadPrimitiveKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vertex => "vertex",
            Self::Edge => "edge",
            Self::Wire => "wire",
            Self::Face => "face",
            Self::Shell => "shell",
            Self::Solid => "solid",
        }
    }
}

/// #️⃣ Every primitive id of one model mapped to its content hash, per kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CadPrimitiveHashes {
    pub vertices: BTreeMap<String, String>,
    pub edges: BTreeMap<String, String>,
    pub wires: BTreeMap<String, String>,
    pub faces: BTreeMap<String, String>,
    pub shells: BTreeMap<String, String>,
    pub solids: BTreeMap<String, String>,
}

impl CadPrimitiveHashes {
    pub fn of_kind(&self, kind: CadPrimitiveKind) -> &BTreeMap<String, String> {
        match kind {
            CadPrimitiveKind::Vertex => &self.vertices,
            CadPrimitiveKind::Edge => &self.edges,
            CadPrimitiveKind::Wire => &self.wires,
            CadPrimitiveKind::Face => &self.faces,
            CadPrimitiveKind::Shell => &self.shells,
            CadPrimitiveKind::Solid => &self.solids,
        }
    }

    pub fn all_kinds() -> [CadPrimitiveKind; 6] {
        [CadPrimitiveKind::Vertex, CadPrimitiveKind::Edge, CadPrimitiveKind::Wire, CadPrimitiveKind::Face, CadPrimitiveKind::Shell, CadPrimitiveKind::Solid]
    }

    /// 🔍️ The kind and hash of the primitive `id`.
    pub fn lookup(&self, id: &str) -> Option<(CadPrimitiveKind, &str)> {
        Self::all_kinds().into_iter().find_map(|kind| self.of_kind(kind).get(id).map(|hash| (kind, hash.as_str())))
    }

    /// 🔗️ Ids of the `kind` primitives that carry `hash`.
    pub fn ids_with(&self, kind: CadPrimitiveKind, hash: &str) -> Vec<String> {
        self.of_kind(kind).iter().filter(|(_, candidate)| candidate.as_str() == hash).map(|(id, _)| id.clone()).collect()
    }

    pub fn contains_hash(&self, kind: CadPrimitiveKind, hash: &str) -> bool {
        self.of_kind(kind).values().any(|candidate| candidate == hash)
    }
}

/// #️⃣ One derived primitive hash as the inference schema carries it: the primitive's `kind`, `id` and 32-digit `hash`.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadPrimitiveHash {
    pub kind: String,
    pub id: String,
    pub hash: String,
}

impl CadPrimitiveHashes {
    /// 📋️ The hashes as schema rows, ordered by kind then id.
    pub fn rows(&self) -> Vec<CadPrimitiveHash> {
        Self::all_kinds().into_iter().flat_map(|kind| self.of_kind(kind).iter().map(move |(id, hash)| CadPrimitiveHash { kind: kind.as_str().to_string(), id: id.clone(), hash: hash.clone() })).collect()
    }
}

fn child_hash(hashes: &BTreeMap<String, String>, id: &str) -> String {
    hashes.get(id).cloned().unwrap_or_else(|| MISSING.to_string())
}

fn sorted_join(mut hashes: Vec<String>) -> String {
    hashes.sort();
    hashes.join(",")
}

/// #️⃣ Derives every primitive hash of `geometry`: vertex from its position, edge from curve scalars and ordered vertex hashes, wire from ordered edge hashes, face from plane scalars and ordered wire hashes, shell and solid from their sorted child hashes.
pub fn primitive_hashes(geometry: &CadGeometry) -> CadPrimitiveHashes {
    let mut hashes = CadPrimitiveHashes::default();
    for vertex in &geometry.vertices {
        hashes.vertices.insert(vertex.id.clone(), digest("vertex", &triple(vertex.position)));
    }
    for edge in &geometry.edges {
        let children = edge.vertex_ids.iter().map(|id| child_hash(&hashes.vertices, id)).collect::<Vec<_>>().join(",");
        hashes.edges.insert(edge.id.clone(), digest("edge", &format!("{}|{children}", curve_key(&edge.curve))));
    }
    for wire in &geometry.wires {
        let children = wire.edge_ids.iter().map(|id| child_hash(&hashes.edges, id)).collect::<Vec<_>>().join(",");
        hashes.wires.insert(wire.id.clone(), digest("wire", &children));
    }
    for face in &geometry.faces {
        let children = face.wire_ids.iter().map(|id| child_hash(&hashes.wires, id)).collect::<Vec<_>>().join(",");
        let surface = &face.surface;
        hashes.faces.insert(face.id.clone(), digest("face", &format!("{};{};{}|{children}", surface.kind, triple(surface.origin), triple(surface.normal))));
    }
    for shell in &geometry.shells {
        let children = sorted_join(shell.face_ids.iter().map(|id| child_hash(&hashes.faces, id)).collect());
        hashes.shells.insert(shell.id.clone(), digest("shell", &children));
    }
    for solid in &geometry.solids {
        let children = sorted_join(solid.shell_ids.iter().map(|id| child_hash(&hashes.shells, id)).collect());
        hashes.solids.insert(solid.id.clone(), digest("solid", &format!("{children}|none")));
    }
    hashes
}

/// 🌳 Ids of the vertices `id` is built from (itself for a vertex); `None` when `id` names no primitive.
pub fn primitive_vertex_ids(geometry: &CadGeometry, id: &str) -> Option<Vec<String>> {
    let edges: HashMap<&str, &Vec<String>> = geometry.edges.iter().map(|edge| (edge.id.as_str(), &edge.vertex_ids)).collect();
    let wires: HashMap<&str, &Vec<String>> = geometry.wires.iter().map(|wire| (wire.id.as_str(), &wire.edge_ids)).collect();
    let faces: HashMap<&str, &Vec<String>> = geometry.faces.iter().map(|face| (face.id.as_str(), &face.wire_ids)).collect();
    let shells: HashMap<&str, &Vec<String>> = geometry.shells.iter().map(|shell| (shell.id.as_str(), &shell.face_ids)).collect();
    let solids: HashMap<&str, &Vec<String>> = geometry.solids.iter().map(|solid| (solid.id.as_str(), &solid.shell_ids)).collect();
    let wire_vertices = |wire: &str| -> Vec<String> { wires.get(wire).into_iter().flat_map(|ids| ids.iter()).filter_map(|edge| edges.get(edge.as_str())).flat_map(|ids| ids.iter().cloned()).collect() };
    let face_vertices = |face: &str| -> Vec<String> { faces.get(face).into_iter().flat_map(|ids| ids.iter()).flat_map(|wire| wire_vertices(wire)).collect() };
    let shell_vertices = |shell: &str| -> Vec<String> { shells.get(shell).into_iter().flat_map(|ids| ids.iter()).flat_map(|face| face_vertices(face)).collect() };
    let mut found = if geometry.vertices.iter().any(|vertex| vertex.id == id) {
        vec![id.to_string()]
    } else if let Some(ids) = edges.get(id) {
        (*ids).clone()
    } else if wires.contains_key(id) {
        wire_vertices(id)
    } else if faces.contains_key(id) {
        face_vertices(id)
    } else if shells.contains_key(id) {
        shell_vertices(id)
    } else if let Some(ids) = solids.get(id) {
        ids.iter().flat_map(|shell| shell_vertices(shell)).collect()
    } else {
        return None;
    };
    found.sort();
    found.dedup();
    Some(found)
}

/// #️⃣ Hash rows of every resolved pane's geometry, in pane order.
pub fn content_primitive_hashes(geometries: &[&CadGeometry]) -> Vec<CadPrimitiveHash> {
    geometries.iter().flat_map(|geometry| primitive_hashes(geometry).rows()).collect()
}
//#endregion #️⃣Hashes

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

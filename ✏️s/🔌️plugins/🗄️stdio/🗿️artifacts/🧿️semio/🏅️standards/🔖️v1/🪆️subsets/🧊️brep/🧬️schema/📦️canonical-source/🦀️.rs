//! 📦️ Conservative comparison of a canonical source box with its exact exchange topology.

use std::collections::{HashMap, HashSet};
use crate::carrier::{parse_source_carrier, Frame, Unit};
use crate::schema::snapshot::{BrepCurve, BrepSurface, SemioBrepSnapshot, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};

/// 🛡️ Checks bounded Pack and v2 topology for the same complete canonical box in metre Y-up coordinates.
pub fn canonical_box_source_matches_topology(carrier: &[u8], topology: &[u8]) -> bool {
    use pack::snapshot::ArtifactPack;
    use semio_framework_3d_brep_representation::topology::solid_exchange::decode_json;

    if topology.is_empty() || topology.len() > 262_144 { return false; }
    let Ok(source) = parse_source_carrier(carrier) else { return false; };
    if source.unit != Unit::Metre || source.frame != Frame::YUp || source.pack.len() > 65_536 { return false; }
    let Ok(exchange) = decode_json(topology) else { return false; };
    let Some(size) = exchange.recognized_axis_box() else { return false; };
    let mut options = pack::record::DecodeOptions::default();
    options.limits.max_file_len = 65_536;
    options.limits.max_total_alloc = 4 << 20;
    let Ok(snapshot) = SemioBrepSnapshot::decode_pack_with(source.pack, &options) else { return false; };
    if !canonical_box(&snapshot, size) || snapshot.encode_pack_with(&Default::default()).ok().as_deref() != Some(source.pack) { return false; }
    true
}

fn canonical_box(snapshot: &SemioBrepSnapshot, size: [f64; 3]) -> bool {
    if snapshot.schema != STDIO_SEMIOBREP_DOCUMENT_SCHEMA || snapshot.next_label > u64::MAX - 5000
        || snapshot.vertices.len() != 8 || snapshot.edges.len() != 12 || snapshot.loops.len() != 6 || snapshot.faces.len() != 6
        || snapshot.shells.len() != 1 || snapshot.solids.len() != 1 || !snapshot.coedges.is_empty() { return false; }
    let ids = snapshot.vertices.iter().map(|row| row.id.as_str()).chain(snapshot.edges.iter().map(|row| row.id.as_str()))
        .chain(snapshot.faces.iter().map(|row| row.id.as_str())).chain(snapshot.shells.iter().map(|row| row.id.as_str()))
        .chain(snapshot.solids.iter().map(|row| row.id.as_str()));
    let mut identities = HashSet::new();
    let mut numeric = HashSet::new();
    for id in ids {
        if id.is_empty() || !identities.insert(id) || id.parse::<u64>().is_ok_and(|value| value > u64::MAX - 5000 || !numeric.insert(value)) { return false; }
    }
    let point = |p: &semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3| [p.x, p.y, p.z];
    let valid_tol = |tol: f64| tol.is_finite() && tol > 0.0 && tol <= 1e-9;
    let mut vertices = HashMap::new();
    let mut masks = HashSet::new();
    for vertex in &snapshot.vertices {
        if !valid_tol(vertex.tol) { return false; }
        let p = point(&vertex.point);
        let mut mask = 0u8;
        for i in 0..3 {
            if p[i] == size[i] { mask |= 1 << i; } else if p[i] != 0.0 { return false; }
        }
        if !masks.insert(mask) || vertices.insert(vertex.id.as_str(), (mask, p)).is_some() { return false; }
    }
    let mut edges = HashMap::new();
    let mut pairs = HashSet::new();
    for edge in &snapshot.edges {
        if !valid_tol(edge.tol) { return false; }
        let (Some(&(a, start)), Some(&(b, end))) = (vertices.get(edge.start_vertex.as_str()), vertices.get(edge.end_vertex.as_str())) else { return false; };
        if (a ^ b).count_ones() != 1 { return false; }
        let pair = (a.min(b), a.max(b));
        let BrepCurve::Line { origin, direction } = &edge.curve else { return false; };
        if point(origin) != start || point(direction) != std::array::from_fn(|i| end[i] - start[i]) || !pairs.insert(pair)
            || edges.insert(edge.id.as_str(), (a, b)).is_some() { return false; }
    }
    let loops: HashMap<_, _> = snapshot.loops.iter().map(|ring| (ring.id.as_str(), ring)).collect();
    if loops.len() != 6 || snapshot.loops.iter().any(|ring| ring.id.is_empty()) { return false; }
    let mut sides = HashSet::new();
    let mut face_ids = HashSet::new();
    let mut used_loops = HashSet::new();
    let mut incidence: HashMap<&str, (bool, u8)> = HashMap::new();
    for face in &snapshot.faces {
        if !face.orientation || !valid_tol(face.tol) || !face.inner_loops.is_empty() || !face_ids.insert(face.id.as_str()) { return false; }
        let BrepSurface::Plane { origin, normal } = &face.surface else { return false; };
        let origin = point(origin);
        let n = point(normal);
        if !origin.into_iter().chain(n).all(f64::is_finite) { return false; }
        let Some(axis) = (0..3).find(|&i| n[i].abs() == 1.0 && (0..3).all(|j| j == i || n[j] == 0.0)) else { return false; };
        let high = n[axis] > 0.0;
        if origin[axis] != if high { size[axis] } else { 0.0 } || !sides.insert((axis, high)) { return false; }
        let Some(ring) = loops.get(face.outer_loop.as_str()) else { return false; };
        if ring.edges.len() != 4 || !used_loops.insert(face.outer_loop.as_str()) { return false; }
        let mut boundary = HashSet::new();
        let mut corners = Vec::with_capacity(4);
        let mut previous = None;
        for link in &ring.edges {
            let Some(&(a, b)) = edges.get(link.edge.as_str()) else { return false; };
            let bit = 1 << axis;
            let pair = (a.min(b), a.max(b));
            if (a & bit != 0) != high || (b & bit != 0) != high || !boundary.insert(pair) { return false; }
            let (start, end) = if link.orientation { (a, b) } else { (b, a) };
            if previous.is_some_and(|last| last != start) { return false; }
            corners.push(start);
            previous = Some(end);
            match incidence.get_mut(link.edge.as_str()) {
                None => { incidence.insert(link.edge.as_str(), (link.orientation, 1)); }
                Some((first, count)) if *count == 1 && *first != link.orientation => *count = 2,
                Some(_) => return false,
            }
        }
        if boundary.len() != 4 || previous != corners.first().copied() || corners.iter().copied().collect::<HashSet<_>>().len() != 4 { return false; }
        let corner = |mask: u8| -> [f64; 3] { std::array::from_fn(|i| if mask & (1 << i) != 0 { size[i] } else { 0.0 }) };
        let [a, b, c] = [corner(corners[0]), corner(corners[1]), corner(corners[2])];
        let u: [f64; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let v: [f64; 3] = std::array::from_fn(|i| c[i] - b[i]);
        let cross: [f64; 3] = std::array::from_fn(|i| u[(i + 1) % 3] * v[(i + 2) % 3] - u[(i + 2) % 3] * v[(i + 1) % 3]);
        if !(cross[axis] * n[axis] > 0.0) { return false; }
    }
    if incidence.len() != 12 || incidence.values().any(|(_, count)| *count != 2) { return false; }
    let shell = &snapshot.shells[0];
    if shell.faces.len() != 6 || shell.faces.iter().any(|face| !face.orientation || !face_ids.remove(face.face.as_str())) || !face_ids.is_empty() { return false; }
    let solid = &snapshot.solids[0];
    solid.shells.len() == 1 && !solid.shells[0].is_void && solid.shells[0].shell == shell.id
}

#[cfg(test)]
mod tests {
    use super::*;
    use pack::snapshot::ArtifactPack;
    use crate::carrier::encode_source_carrier;

    #[test]
    fn shared_pack_fixture_requires_canonical_ordered_box() {
        let topology = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json"));
        assert!(canonical_box_source_matches_topology(&crate::testkit::canonical_box_carrier(), topology));
        let mut snapshot = crate::testkit::canonical_box_snapshot();
        snapshot.loops[0].edges.reverse();
        for link in &mut snapshot.loops[0].edges { link.orientation = !link.orientation; }
        let carrier = encode_source_carrier("fixture", Unit::Metre, Frame::YUp, &snapshot.encode_pack()).unwrap();
        assert!(!canonical_box_source_matches_topology(&carrier, topology));
    }
}

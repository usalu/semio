//! 🧪️ Neutral canonical source fixtures for cross-crate native laws.

use std::collections::HashMap;
use pack::snapshot::ArtifactPack;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use crate::carrier::{encode_source_carrier, Frame, Unit};
use crate::schema::snapshot::{BrepCurve, BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell, BrepSurface, BrepVertex, SemioBrepSnapshot};

/// 🧊️ Builds the authored metre/Y-up canonical box from the shared neutral fixture.
pub fn canonical_box_snapshot() -> SemioBrepSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/canonical-box.json")).unwrap();
    let vertices: Vec<[f64; 3]> = serde_json::from_value(fixture["vertices"].clone()).unwrap();
    let point = |[x, y, z]: [f64; 3]| SemioPoint3 {x, y, z};
    let mut snapshot = SemioBrepSnapshot::default();
    snapshot.vertices = vertices.iter().enumerate().map(|(index, xyz)| BrepVertex { id: format!("vertex-{index}"), point: point(*xyz), tol: 1e-9 }).collect();
    let mut edges = HashMap::new();
    for face in fixture["faces"].as_array().unwrap() {
        let id = face["id"].as_str().unwrap();
        let corners: Vec<usize> = serde_json::from_value(face["vertices"].clone()).unwrap();
        let mut ring = Vec::new();
        for i in 0..corners.len() {
            let (from, to) = (corners[i], corners[(i + 1) % corners.len()]);
            let (start, end) = (from.min(to), from.max(to));
            let edge = edges.entry((start, end)).or_insert_with(|| {
                let id = format!("edge-{start}-{end}");
                snapshot.edges.push(BrepEdge { id: id.clone(), start_vertex: format!("vertex-{start}"), end_vertex: format!("vertex-{end}"),
                    curve: BrepCurve::Line { origin: point(vertices[start]), direction: point(std::array::from_fn(|axis| vertices[end][axis] - vertices[start][axis])) }, tol: 1e-9 });
                id
            });
            ring.push(BrepLoopEdge {edge: edge.clone(), orientation: from == start});
        }
        let loop_id = format!("{id}-loop");
        snapshot.loops.push(BrepLoop {id: loop_id.clone(), edges: ring});
        let [a, b, c] = [corners[0], corners[1], corners[2]].map(|index| vertices[index]);
        let u: [f64; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let v: [f64; 3] = std::array::from_fn(|i| c[i] - a[i]);
        let normal = std::array::from_fn(|i| u[(i+1)%3] * v[(i+2)%3] - u[(i+2)%3] * v[(i+1)%3]);
        snapshot.faces.push(BrepFace {id: id.into(), outer_loop: loop_id, inner_loops: Vec::new(),
            surface: BrepSurface::Plane {origin: point(a), normal: point(normal)}, orientation: true, tol: 1e-9});
    }
    let shell_id = fixture["shellId"].as_str().unwrap();
    snapshot.shells.push(BrepShell {id: shell_id.into(), faces: snapshot.faces.iter().map(|face| BrepShellFace {face: face.id.clone(), orientation: true}).collect()});
    snapshot.solids.push(BrepSolid {id: fixture["solidId"].as_str().unwrap().into(), shells: vec![BrepSolidShell {shell: shell_id.into(), is_void: false}]});
    snapshot
}

/// 📦️ Encodes the shared canonical box with the real Pack and source-carrier codecs.
pub fn canonical_box_carrier() -> Vec<u8> {
    encode_source_carrier("canonical-box", Unit::Metre, Frame::YUp, &canonical_box_snapshot().encode_pack()).unwrap()
}

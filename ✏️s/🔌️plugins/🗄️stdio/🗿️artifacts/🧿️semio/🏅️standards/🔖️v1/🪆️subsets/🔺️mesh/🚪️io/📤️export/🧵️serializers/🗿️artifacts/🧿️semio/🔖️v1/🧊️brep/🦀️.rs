//! 📤️ `s.stdio.semio/v1/mesh` -> `s.stdio.semio/v1/brep`: one planar face per triangle over shared vertices and edges.
//! A closed, consistently oriented part becomes a solid (an inward part inside another becomes its void); any other
//! part becomes a shell. Coordinates are kept; corners weld only when they are bit-identical.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::{BrepCurve, BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell, BrepSurface, BrepVertex, SemioBrepSnapshot};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId, semio_plugin::ArtifactSerializer};
use std::collections::{BTreeMap, HashMap};
use crate::serializers::artifacts::semio::v1::drawing::primitive_triangles;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("brep") };

/// 🧩️ One connected part: its triangles, whether it closes a volume, its signed volume and its bounds.
struct Part {
    triangles: Vec<usize>,
    closed: bool,
    volume: f64,
    low: [f64; 3],
    high: [f64; 3],
}

fn root(parents: &mut [usize], mut index: usize) -> usize {
    while parents[index] != index {
        parents[index] = parents[parents[index]];
        index = parents[index];
    }
    index
}

fn difference(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn point([x, y, z]: [f64; 3]) -> SemioPoint3 {
    SemioPoint3 { x, y, z }
}

/// 🧊️ The faceted boundary representation of the triangles of `mesh`, with the counts of degenerate triangles and of
/// parts that do not close a volume.
pub fn faceted_brep(mesh: &SemioMeshSnapshot) -> (SemioBrepSnapshot, usize, usize) {
    let mut corners: Vec<[f64; 3]> = Vec::new();
    let mut welded: HashMap<[u64; 3], usize> = HashMap::new();
    let mut triangles: Vec<[usize; 3]> = Vec::new();
    let mut degenerate = 0;
    for primitive in mesh.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        for triangle in primitive_triangles(primitive) {
            let [a, b, c] = triangle.map(|index| {
                let p = primitive.positions[index];
                let position = [p.x, p.y, p.z];
                *welded.entry(position.map(|value| (value + 0.0).to_bits())).or_insert_with(|| {
                    corners.push(position);
                    corners.len() - 1
                })
            });
            if a == b || b == c || a == c || length(cross(difference(corners[b], corners[a]), difference(corners[c], corners[a]))) == 0.0 {
                degenerate += 1;
            } else {
                triangles.push([a, b, c]);
            }
        }
    }
    let mut uses: BTreeMap<(usize, usize), Vec<(usize, bool)>> = BTreeMap::new();
    for (index, [a, b, c]) in triangles.iter().copied().enumerate() {
        for (from, to) in [(a, b), (b, c), (c, a)] {
            uses.entry((from.min(to), from.max(to))).or_default().push((index, from < to));
        }
    }
    let mut parents: Vec<usize> = (0..triangles.len()).collect();
    for sharing in uses.values() {
        for (other, _) in &sharing[1..] {
            let (left, right) = (root(&mut parents, sharing[0].0), root(&mut parents, *other));
            parents[left] = right;
        }
    }
    let mut parts: BTreeMap<usize, Part> = BTreeMap::new();
    for index in 0..triangles.len() {
        let part = parts.entry(root(&mut parents, index)).or_insert_with(|| Part { triangles: Vec::new(), closed: true, volume: 0.0, low: [f64::MAX; 3], high: [f64::MIN; 3] });
        let [a, b, c] = triangles[index].map(|corner| corners[corner]);
        let normal = cross(b, c);
        part.volume += (a[0] * normal[0] + a[1] * normal[1] + a[2] * normal[2]) / 6.0;
        for corner in [a, b, c] {
            for axis in 0..3 {
                part.low[axis] = part.low[axis].min(corner[axis]);
                part.high[axis] = part.high[axis].max(corner[axis]);
            }
        }
        part.triangles.push(index);
    }
    for sharing in uses.values() {
        if sharing.len() != 2 || sharing[0].1 == sharing[1].1 {
            if let Some(part) = parts.get_mut(&root(&mut parents, sharing[0].0)) {
                part.closed = false;
            }
        }
    }
    let mut brep = SemioBrepSnapshot::default();
    let mut next = 0u64;
    let mut label = |prefix: &str| {
        next += 1;
        format!("{prefix}{next}")
    };
    let vertices: Vec<String> = corners.iter().map(|corner| {
        let id = label("v");
        brep.vertices.push(BrepVertex { id: id.clone(), point: point(*corner), tol: 0.0 });
        id
    }).collect();
    let edges: HashMap<(usize, usize), String> = uses.keys().map(|&(start, end)| {
        let id = label("e");
        let along = difference(corners[end], corners[start]);
        let direction = along.map(|value| value / length(along));
        brep.edges.push(BrepEdge { id: id.clone(), start_vertex: vertices[start].clone(), end_vertex: vertices[end].clone(), curve: BrepCurve::Line { origin: point(corners[start]), direction: point(direction) }, tol: 0.0 });
        ((start, end), id)
    }).collect();
    let mut solids: Vec<(usize, BrepSolid)> = Vec::new();
    let mut voids: Vec<(usize, String)> = Vec::new();
    let mut open = 0;
    for (&key, part) in &parts {
        let shell = label("s");
        let mut shell_faces = Vec::with_capacity(part.triangles.len());
        for &index in &part.triangles {
            let [a, b, c] = triangles[index];
            let (ring, face) = (label("l"), label("f"));
            let loop_edges = [(a, b), (b, c), (c, a)].map(|(from, to)| BrepLoopEdge { edge: edges[&(from.min(to), from.max(to))].clone(), orientation: from < to });
            brep.loops.push(BrepLoop { id: ring.clone(), edges: loop_edges.to_vec() });
            let normal = cross(difference(corners[b], corners[a]), difference(corners[c], corners[a]));
            brep.faces.push(BrepFace { id: face.clone(), outer_loop: ring, inner_loops: Vec::new(), surface: BrepSurface::Plane { origin: point(corners[a]), normal: point(normal.map(|value| value / length(normal))) }, orientation: true, tol: 0.0 });
            shell_faces.push(BrepShellFace { face, orientation: true });
        }
        brep.shells.push(BrepShell { id: shell.clone(), faces: shell_faces });
        if !part.closed {
            open += 1;
        } else if part.volume < 0.0 {
            voids.push((key, shell));
        } else {
            solids.push((key, BrepSolid { id: label("b"), shells: vec![BrepSolidShell { shell, is_void: false }] }));
        }
    }
    for (key, shell) in voids {
        let part = &parts[&key];
        let host = solids.iter_mut().find(|(outer, _)| (0..3).all(|axis| parts[outer].low[axis] <= part.low[axis] && parts[outer].high[axis] >= part.high[axis]));
        match host {
            Some((_, solid)) => solid.shells.push(BrepSolidShell { shell, is_void: true }),
            None => solids.push((key, BrepSolid { id: label("b"), shells: vec![BrepSolidShell { shell, is_void: false }] })),
        }
    }
    brep.solids = solids.into_iter().map(|(_, solid)| solid).collect();
    brep.next_label = next + 1;
    (brep, degenerate, open)
}

/// 🧵️ Builds the faceted boundary representation of a mesh.
pub struct SemioMeshToBrep;

impl ArtifactSerializer for SemioMeshToBrep {
    type From = SemioMeshSnapshot;
    type Into = SemioBrepSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(faceted_brep(from).0)
    }

    async fn serialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let (brep, degenerate, open) = faceted_brep(from);
        let primitives: Vec<_> = from.meshes.iter().flat_map(|mesh| &mesh.primitives).collect();
        let faces = brep.faces.len();
        let mut out = Noticed::plain(brep);
        out = dropped(out, "semio.mesh-brep.faceted", faces, "triangles became separate planar faces; no curved surface is reconstructed.", "Dreiecke wurden zu einzelnen ebenen Fl\u{e4}chen; gekr\u{fc}mmte Fl\u{e4}chen werden nicht rekonstruiert.");
        out = dropped(out, "semio.mesh-brep.open", open, "parts are open or non-manifold and became shells without a solid.", "Teile sind offen oder nicht mannigfaltig und wurden zu Schalen ohne K\u{f6}rper.");
        out = dropped(out, "semio.mesh-brep.degenerate", degenerate, "triangles without area were dropped.", "Dreiecke ohne Fl\u{e4}cheninhalt wurden verworfen.");
        out = dropped(out, "semio.mesh-brep.lines", primitives.iter().filter(|primitive| primitive_triangles(primitive).is_empty()).count(), "point or line primitives were dropped.", "Punkt- oder Linienprimitive wurden verworfen.");
        out = dropped(out, "semio.mesh-brep.attributes", primitives.iter().filter(|primitive| !primitive.normals.is_empty() || !primitive.uvs.is_empty() || !primitive.colors.is_empty()).count(), "primitives lost normals, texture coordinates or colors.", "Primitive haben Normalen, Texturkoordinaten oder Farben verloren.");
        out = dropped(out, "semio.mesh-brep.materials", from.materials.len() + from.textures.len(), "materials and textures were dropped.", "Materialien und Texturen wurden verworfen.");
        Ok(out)
    }
}

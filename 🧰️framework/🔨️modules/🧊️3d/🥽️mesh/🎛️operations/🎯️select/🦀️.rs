//! 🎯️ Selection operations: all, invert, grow, shrink, edge and face loops, rings, linked and similar elements. The result
//! keeps the granularity of the selection.

use super::polygon::{dot, key, EdgeKey, Poly};
use super::{MeshFault, MeshSelection};
use semio_framework_3d_mesh_document::{EdgeId, FaceId, HalfedgeMesh, VertexId};
use std::collections::{BTreeSet, VecDeque};

/// 🧭️ How similar faces or edges are recognised.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SimilarBy {
    Normal,
    Angle(f32),
}

fn vertex_set(ids: impl IntoIterator<Item = usize>) -> MeshSelection {
    MeshSelection::Vertices(ids.into_iter().map(|v| VertexId(v as u32)).collect())
}

fn face_set(ids: impl IntoIterator<Item = usize>) -> MeshSelection {
    MeshSelection::Faces(ids.into_iter().map(|f| FaceId(f as u32)).collect())
}

fn edge_set(mesh: &HalfedgeMesh, poly: &Poly, edges: &BTreeSet<EdgeKey>) -> MeshSelection {
    MeshSelection::Edges(mesh.edge_ids().into_iter().filter(|&id| poly.edge_key(id).is_ok_and(|edge| edges.contains(&edge))).collect::<Vec<EdgeId>>())
}

/// 🔢️ Every element of the granularity of `like`.
pub fn select_all(mesh: &HalfedgeMesh, like: &MeshSelection) -> MeshSelection {
    match like {
        MeshSelection::Vertices(_) => vertex_set(0..mesh.vertex_count()),
        MeshSelection::Edges(_) => MeshSelection::Edges(mesh.edge_ids()),
        MeshSelection::Faces(_) => face_set(0..mesh.face_count()),
        MeshSelection::All => MeshSelection::All,
    }
}

/// 🔃️ Every element of the granularity that is not selected.
pub fn invert_selection(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<MeshSelection, MeshFault> {
    let poly = Poly::load(mesh);
    Ok(match selection {
        MeshSelection::Vertices(ids) => {
            let held: BTreeSet<usize> = ids.iter().map(|id| id.0 as usize).collect();
            vertex_set((0..mesh.vertex_count()).filter(|v| !held.contains(v)))
        }
        MeshSelection::Faces(ids) => {
            let held: BTreeSet<u32> = ids.iter().map(|id| id.0).collect();
            face_set((0..mesh.face_count()).filter(|&f| !held.contains(&(f as u32))))
        }
        MeshSelection::Edges(ids) => {
            let held: BTreeSet<EdgeKey> = ids.iter().map(|&id| poly.edge_key(id)).collect::<Result<_, _>>()?;
            edge_set(mesh, &poly, &poly.edge_faces().into_keys().filter(|edge| !held.contains(edge)).collect())
        }
        MeshSelection::All => return Err(MeshFault::NoChange),
    })
}

/// ➕️ Adds the neighbours of the selection.
pub fn grow(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<MeshSelection, MeshFault> {
    let poly = Poly::load(mesh);
    let touched: BTreeSet<usize> = poly.vertices_of(selection)?.into_iter().collect();
    Ok(match selection {
        MeshSelection::Faces(_) => face_set((0..mesh.face_count()).filter(|&f| poly.faces[f].loop_of().any(|v| touched.contains(&v)))),
        MeshSelection::Edges(_) => edge_set(mesh, &poly, &poly.edge_faces().into_keys().filter(|(a, b)| touched.contains(a) || touched.contains(b)).collect()),
        _ => {
            let mut grown = touched.clone();
            for (a, b) in poly.edge_faces().into_keys() {
                if touched.contains(&a) || touched.contains(&b) {
                    grown.extend([a, b]);
                }
            }
            vertex_set(grown)
        }
    })
}

/// ➖️ Removes the border of the selection.
pub fn shrink(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<MeshSelection, MeshFault> {
    let poly = Poly::load(mesh);
    let inverse = match invert_selection(mesh, selection)? {
        empty if empty.is_empty() => return Err(MeshFault::NoChange),
        other => other,
    };
    let outside: BTreeSet<usize> = poly.vertices_of(&inverse)?.into_iter().collect();
    Ok(match selection {
        MeshSelection::Faces(_) => face_set(poly.faces_of(selection)?.into_iter().filter(|&f| poly.faces[f].loop_of().all(|v| !outside.contains(&v)))),
        MeshSelection::Edges(_) => edge_set(mesh, &poly, &poly.edges_of(selection)?.into_iter().filter(|(a, b)| !outside.contains(a) && !outside.contains(b)).collect()),
        _ => {
            let beyond: BTreeSet<usize> = match &inverse {
                MeshSelection::Vertices(ids) => ids.iter().map(|id| id.0 as usize).collect(),
                _ => BTreeSet::new(),
            };
            let mut border = BTreeSet::new();
            for (a, b) in poly.edge_faces().into_keys() {
                if beyond.contains(&a) {
                    border.insert(b);
                }
                if beyond.contains(&b) {
                    border.insert(a);
                }
            }
            vertex_set(poly.vertices_of(selection)?.into_iter().filter(|v| !border.contains(v)))
        }
    })
}

/// 🔁️ Walks the edge loop through four-valent vertices from each start edge.
fn edge_loop(poly: &Poly, starts: &BTreeSet<EdgeKey>) -> BTreeSet<EdgeKey> {
    let adjacency = poly.edge_faces();
    let mut around: std::collections::HashMap<usize, Vec<EdgeKey>> = std::collections::HashMap::new();
    for &(a, b) in adjacency.keys() {
        around.entry(a).or_default().push((a, b));
        around.entry(b).or_default().push((a, b));
    }
    let faces_of = |edge: &EdgeKey| adjacency[edge].iter().map(|&(f, _)| f).collect::<BTreeSet<_>>();
    let mut found = starts.clone();
    for &start in starts {
        for mut at in [start.0, start.1] {
            let mut edge = start;
            loop {
                let boundary = adjacency[&edge].len() == 1;
                let faces = faces_of(&edge);
                let edges = &around[&at];
                let next = if boundary {
                    edges.iter().find(|&&other| other != edge && adjacency[&other].len() == 1).copied()
                } else if edges.len() == 4 {
                    edges.iter().find(|&&other| other != edge && faces_of(&other).is_disjoint(&faces)).copied()
                } else {
                    None
                };
                let Some(next) = next.filter(|next| found.insert(*next)) else { break };
                at = if next.0 == at { next.1 } else { next.0 };
                edge = next;
            }
        }
    }
    found
}

/// 🪜️ The edges opposite each other across the quads reached from the start edges, and those quads.
fn edge_ring(poly: &Poly, starts: &BTreeSet<EdgeKey>) -> (BTreeSet<EdgeKey>, BTreeSet<usize>) {
    let adjacency = poly.edge_faces();
    let mut ring = starts.clone();
    let mut faces = BTreeSet::new();
    let mut queue: VecDeque<EdgeKey> = starts.iter().copied().collect();
    while let Some(edge) = queue.pop_front() {
        for &(f, j) in &adjacency[&edge] {
            if poly.faces[f].len() != 4 {
                continue;
            }
            faces.insert(f);
            let opposite = key(poly.faces[f].vertex(j + 2), poly.faces[f].vertex(j + 3));
            if ring.insert(opposite) {
                queue.push_back(opposite);
            }
        }
    }
    (ring, faces)
}

/// 🔁️ The edge loops through the selected edges; for two adjacent selected faces, the face loop they start.
pub fn loop_selection(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<MeshSelection, MeshFault> {
    let poly = Poly::load(mesh);
    match selection {
        MeshSelection::Faces(_) => {
            let chosen: BTreeSet<usize> = poly.faces_of(selection)?.into_iter().collect();
            let shared: BTreeSet<EdgeKey> = poly.edge_faces().into_iter().filter(|(_, faces)| faces.len() == 2 && faces.iter().all(|(f, _)| chosen.contains(f))).map(|(edge, _)| edge).collect();
            if shared.is_empty() {
                return Err(MeshFault::NeedFaces);
            }
            let mut faces = edge_ring(&poly, &shared).1;
            faces.extend(chosen);
            Ok(face_set(faces))
        }
        _ => {
            let edges = poly.edges_of(selection)?;
            Ok(edge_set(mesh, &poly, &edge_loop(&poly, &edges)))
        }
    }
}

/// 🪜️ The edge rings through the selected edges.
pub fn ring_selection(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<MeshSelection, MeshFault> {
    let poly = Poly::load(mesh);
    let edges = poly.edges_of(selection)?;
    Ok(edge_set(mesh, &poly, &edge_ring(&poly, &edges).0))
}

/// 🧩️ Everything connected to the selection.
pub fn linked(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<MeshSelection, MeshFault> {
    let poly = Poly::load(mesh);
    let mut parent: Vec<usize> = (0..poly.points.len()).collect();
    fn root(parent: &mut [usize], mut at: usize) -> usize {
        while parent[at] != at {
            parent[at] = parent[parent[at]];
            at = parent[at];
        }
        at
    }
    for (a, b) in poly.edge_faces().into_keys() {
        let (a, b) = (root(&mut parent, a), root(&mut parent, b));
        parent[a] = b;
    }
    let seeds: BTreeSet<usize> = poly.vertices_of(selection)?.into_iter().map(|v| root(&mut parent, v)).collect();
    let reached: BTreeSet<usize> = (0..poly.points.len()).filter(|&v| seeds.contains(&root(&mut parent, v))).collect();
    Ok(match selection {
        MeshSelection::Faces(_) => face_set((0..mesh.face_count()).filter(|&f| reached.contains(&poly.faces[f].vertex(0)))),
        MeshSelection::Edges(_) => edge_set(mesh, &poly, &poly.edge_faces().into_keys().filter(|(a, _)| reached.contains(a)).collect()),
        _ => vertex_set(reached),
    })
}

/// 🧭️ The faces with the normal of a selected face, or reached from the selection across folds below the angle.
pub fn select_similar(mesh: &HalfedgeMesh, selection: &MeshSelection, by: SimilarBy) -> Result<MeshSelection, MeshFault> {
    let poly = Poly::load(mesh);
    let seeds = poly.faces_of(selection)?;
    match by {
        SimilarBy::Normal => {
            let normals: Vec<_> = seeds.iter().map(|&f| poly.normal(f)).collect();
            let all: Vec<_> = (0..poly.faces.len()).map(|f| poly.normal(f)).collect();
            Ok(face_set((0..mesh.face_count()).filter(|&f| normals.iter().any(|&n| dot(n, all[f]) > 0.9999))))
        }
        SimilarBy::Angle(angle) => {
            if !(angle.is_finite() && angle >= 0.0) {
                return Err(MeshFault::InvalidParameter);
            }
            let limit = f64::from(angle).cos() - 1e-6;
            let adjacency = poly.edge_faces();
            let mut found: BTreeSet<usize> = seeds.iter().copied().collect();
            let mut queue: VecDeque<usize> = seeds.into_iter().collect();
            while let Some(f) = queue.pop_front() {
                let face = &poly.faces[f];
                for j in 0..face.len() {
                    for &(g, _) in &adjacency[&key(face.vertex(j), face.vertex(j + 1))] {
                        if dot(poly.normal(f), poly.normal(g)) >= limit && found.insert(g) {
                            queue.push_back(g);
                        }
                    }
                }
            }
            Ok(face_set(found))
        }
    }
}

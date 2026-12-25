//! 🧲️ Delete, dissolve, merge and mirror.

use super::polygon::{dot, key, length, scale, sub, Corner, EdgeKey, Point, Poly};
use super::{cut, MeshFault, MeshOperationResult, MeshSelection};
use semio_framework_3d_mesh_document::{HalfedgeMesh, MirrorAxis};
use std::collections::{BTreeMap, BTreeSet};

/// 🧲️ Where merged vertices end up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MergeMode {
    #[default]
    Center,
    First,
    Last,
    ByDistance,
}

/// 🧲️ Merge target and the reach of merging by distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MergeParams {
    pub mode: MergeMode,
    pub distance: f32,
}

impl Default for MergeParams {
    fn default() -> Self {
        Self { mode: MergeMode::Center, distance: 0.001 }
    }
}

/// 🪞️ Mirror plane across one axis at `offset` on it, whether to cut the mesh there first, and the weld reach on the plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MirrorParams {
    pub axis: MirrorAxis,
    pub bisect: bool,
    pub weld: f32,
    pub offset: f32,
}

impl Default for MirrorParams {
    fn default() -> Self {
        Self { axis: MirrorAxis::X, bisect: true, weld: 0.001, offset: 0.0 }
    }
}

/// 🗑️ Removes the selected vertices, edges or faces together with the faces that use them; everything else stays as it is.
pub fn delete(mesh: &HalfedgeMesh, selection: &MeshSelection) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let doomed: BTreeSet<usize> = match selection {
        MeshSelection::Vertices(_) => {
            let vertices: BTreeSet<usize> = poly.vertices_of(selection)?.into_iter().collect();
            (0..poly.faces.len()).filter(|&f| poly.faces[f].loop_of().any(|v| vertices.contains(&v))).collect()
        }
        MeshSelection::Edges(_) => {
            let edges = poly.edges_of(selection)?;
            poly.edge_faces().into_iter().filter(|(edge, _)| edges.contains(edge)).flat_map(|(_, faces)| faces.into_iter().map(|(f, _)| f)).collect()
        }
        _ => poly.faces_of(selection)?.into_iter().collect(),
    };
    if doomed.is_empty() {
        return Err(MeshFault::NoChange);
    }
    let mut index = 0;
    poly.faces.retain(|_| {
        index += 1;
        !doomed.contains(&(index - 1))
    });
    poly.finish(MeshSelection::Faces(Vec::new()))
}

/// 🫧️ Replaces the faces of one connected patch by the single polygon around it.
fn fuse(poly: &mut Poly, faces: &BTreeSet<usize>) -> Result<(), MeshFault> {
    let mut directed: BTreeMap<(usize, usize), Corner> = BTreeMap::new();
    let mut inner: BTreeSet<EdgeKey> = BTreeSet::new();
    let mut uses: BTreeMap<EdgeKey, usize> = BTreeMap::new();
    for &f in faces {
        let face = &poly.faces[f];
        for j in 0..face.len() {
            *uses.entry(key(face.vertex(j), face.vertex(j + 1))).or_default() += 1;
        }
    }
    inner.extend(uses.iter().filter(|(_, &n)| n > 1).map(|(&edge, _)| edge));
    let mut next: BTreeMap<usize, usize> = BTreeMap::new();
    for &f in faces {
        let face = &poly.faces[f];
        for j in 0..face.len() {
            let (a, b) = (face.vertex(j), face.vertex(j + 1));
            if inner.contains(&key(a, b)) {
                continue;
            }
            if next.insert(a, b).is_some() {
                return Err(MeshFault::NonManifold);
            }
            directed.insert((a, b), face.corners[j].clone());
        }
    }
    let start = *next.keys().next().ok_or(MeshFault::Degenerate)?;
    let mut corners = Vec::new();
    let mut at = start;
    loop {
        let following = *next.get(&at).ok_or(MeshFault::NonManifold)?;
        corners.push(directed[&(at, following)].clone());
        at = following;
        if at == start {
            break;
        }
        if corners.len() > next.len() {
            return Err(MeshFault::NonManifold);
        }
    }
    if corners.len() != next.len() {
        return Err(MeshFault::NonManifold);
    }
    let keep = *faces.iter().next().ok_or(MeshFault::Degenerate)?;
    poly.faces[keep].corners = corners;
    poly.faces[keep].dirty = true;
    for &f in faces {
        if f != keep {
            poly.faces[f].corners.clear();
        }
    }
    Ok(())
}

/// 🧩️ Groups of faces connected across the given edges.
fn patches(poly: &Poly, across: &BTreeSet<EdgeKey>) -> Vec<BTreeSet<usize>> {
    let adjacency = poly.edge_faces();
    let mut parent: Vec<usize> = (0..poly.faces.len()).collect();
    fn root(parent: &mut [usize], mut at: usize) -> usize {
        while parent[at] != at {
            parent[at] = parent[parent[at]];
            at = parent[at];
        }
        at
    }
    for edge in across {
        if let Some(faces) = adjacency.get(edge).filter(|faces| faces.len() == 2) {
            let (a, b) = (root(&mut parent, faces[0].0), root(&mut parent, faces[1].0));
            parent[a.max(b)] = a.min(b);
        }
    }
    let mut groups: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for f in 0..poly.faces.len() {
        let r = root(&mut parent, f);
        groups.entry(r).or_default().insert(f);
    }
    groups.into_values().filter(|group| group.len() > 1).collect()
}

/// 🫧️ Dissolves the selected edges, faces or vertices, merging the faces around them.
pub fn dissolve(mesh: &HalfedgeMesh, selection: &MeshSelection) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let adjacency = poly.edge_faces();
    let mut removed = BTreeSet::new();
    let across: BTreeSet<EdgeKey> = match selection {
        MeshSelection::Vertices(_) => {
            removed = poly.vertices_of(selection)?.into_iter().collect();
            adjacency.keys().filter(|(a, b)| removed.contains(a) || removed.contains(b)).copied().collect()
        }
        MeshSelection::Faces(_) => {
            let chosen: BTreeSet<usize> = poly.faces_of(selection)?.into_iter().collect();
            adjacency.iter().filter(|(_, faces)| faces.len() == 2 && faces.iter().all(|(f, _)| chosen.contains(f))).map(|(&edge, _)| edge).collect()
        }
        _ => {
            let edges = poly.edges_of(selection)?;
            if edges.iter().any(|edge| adjacency[edge].len() != 2) {
                return Err(MeshFault::NeedInteriorEdge);
            }
            edges
        }
    };
    let groups = patches(&poly, &across);
    if groups.is_empty() && removed.is_empty() {
        return Err(MeshFault::NoChange);
    }
    for group in &groups {
        fuse(&mut poly, group)?;
    }
    poly.faces.retain(|face| !face.corners.is_empty());
    for face in &mut poly.faces {
        let before = face.corners.len();
        face.corners.retain(|corner| !removed.contains(&corner.vertex));
        face.dirty |= face.corners.len() != before;
    }
    poly.collapse_repeats()?;
    let selected = (0..poly.faces.len()).filter(|&f| poly.faces[f].dirty).collect();
    poly.finish_faces(selected)
}

/// 🧲️ Merges the selected vertices at their centre, the first, the last, or in clusters closer than the given distance.
pub fn merge(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &MergeParams) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let vertices = poly.vertices_of(selection)?;
    if vertices.len() < 2 {
        return Err(MeshFault::NeedTwoVertices);
    }
    let order: Vec<usize> = match selection {
        MeshSelection::Vertices(ids) => ids.iter().map(|id| id.0 as usize).collect(),
        _ => vertices.clone(),
    };
    let mut replace: BTreeMap<usize, usize> = BTreeMap::new();
    let mut targets = Vec::new();
    if params.mode == MergeMode::ByDistance {
        super::positive(params.distance)?;
        let reach = f64::from(params.distance);
        let mut kept: std::collections::HashMap<[i64; 3], Vec<usize>> = std::collections::HashMap::new();
        for &v in &vertices {
            let point = poly.points[v];
            let cell = point.map(|c| (c / reach).floor() as i64);
            let mut found = None;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        if found.is_none() {
                            found = kept.get(&[cell[0] + dx, cell[1] + dy, cell[2] + dz]).and_then(|held| held.iter().copied().find(|&other| length(sub(poly.points[other], point)) <= reach));
                        }
                    }
                }
            }
            match found {
                Some(other) => {
                    replace.insert(v, other);
                    if !targets.contains(&other) {
                        targets.push(other);
                    }
                }
                None => kept.entry(cell).or_default().push(v),
            }
        }
    } else {
        let target = match params.mode {
            MergeMode::First => order[0],
            MergeMode::Last => order[order.len() - 1],
            _ => vertices[0],
        };
        if params.mode == MergeMode::Center {
            poly.points[target] = poly.center(&vertices);
            let weight = 1.0 / vertices.len() as f32;
            let parts: Vec<(&super::polygon::Blend, f32)> = vertices.iter().map(|&v| (&poly.origins[v], weight)).collect();
            poly.origins[target] = super::polygon::blend(&parts);
            poly.touch(&[target]);
        }
        replace.extend(vertices.iter().filter(|&&v| v != target).map(|&v| (v, target)));
        targets.push(target);
    }
    if replace.is_empty() {
        return Err(MeshFault::NoChange);
    }
    for face in &mut poly.faces {
        for corner in &mut face.corners {
            if let Some(&target) = replace.get(&corner.vertex) {
                corner.vertex = target;
                face.dirty = true;
            }
        }
    }
    poly.collapse_repeats()?;
    poly.finish_vertices(&targets)
}

/// 🪞️ Mirrors the selected faces (all when nothing narrower is selected) across the stated plane. With `bisect` the
/// part behind the plane is replaced by the mirror image; vertices on the plane are welded and faces lying in it removed.
pub fn mirror(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &MirrorParams) -> MeshOperationResult {
    if !params.weld.is_finite() || params.weld < 0.0 || !params.offset.is_finite() {
        return Err(MeshFault::InvalidParameter);
    }
    let reach = f64::from(params.weld).max(1e-6);
    let axis = match params.axis {
        MirrorAxis::X => 0,
        MirrorAxis::Y => 1,
        MirrorAxis::Z => 2,
    };
    let mut poly = Poly::load(mesh);
    let shift = f64::from(params.offset);
    poly.points.iter_mut().for_each(|point| point[axis] -= shift);
    let mut chosen = if matches!(selection, MeshSelection::Faces(ids) if !ids.is_empty()) { poly.faces_of(selection)? } else { (0..poly.faces.len()).collect() };
    if chosen.is_empty() {
        return Err(MeshFault::Empty);
    }
    if params.bisect {
        let mut normal: Point = [0.0; 3];
        normal[axis] = 1.0;
        let side = |p: Point| dot(p, normal);
        let keep_positive = chosen.iter().flat_map(|&f| poly.faces[f].loop_of().collect::<Vec<_>>()).any(|v| side(poly.points[v]) > reach);
        if !keep_positive {
            normal = scale(normal, -1.0);
        }
        cut::slice(&mut poly, &mut chosen, [0.0; 3], normal, reach)?;
        let behind: BTreeSet<usize> = chosen.iter().copied().filter(|&f| poly.faces[f].loop_of().any(|v| dot(poly.points[v], normal) < -reach)).collect();
        let kept: BTreeSet<usize> = chosen.iter().copied().filter(|f| !behind.contains(f)).collect();
        chosen = Vec::new();
        let mut index = 0;
        let mut position = 0;
        poly.faces.retain(|_| {
            let current = index;
            index += 1;
            if behind.contains(&current) {
                return false;
            }
            if kept.contains(&current) {
                chosen.push(position);
            }
            position += 1;
            true
        });
    }
    let mut images: BTreeMap<usize, usize> = BTreeMap::new();
    let mut image = |poly: &mut Poly, v: usize| -> usize {
        if poly.points[v][axis].abs() <= reach {
            poly.points[v][axis] = 0.0;
            return v;
        }
        *images.entry(v).or_insert_with(|| {
            let mut point = poly.points[v];
            point[axis] = -point[axis];
            poly.split_point(v, point)
        })
    };
    let mut flat = BTreeSet::new();
    let mut copies = Vec::new();
    for &f in &chosen {
        if poly.faces[f].loop_of().all(|v| poly.points[v][axis].abs() <= reach) {
            flat.insert(f);
            continue;
        }
        let face = poly.faces[f].clone();
        let n = face.len();
        let corners: Vec<Corner> = (0..n)
            .rev()
            .map(|j| {
                let mut corner = face.corners[j].clone();
                corner.edge = face.corners[(j + n - 1) % n].edge;
                corner.vertex = image(&mut poly, corner.vertex);
                corner
            })
            .collect();
        copies.push((corners, face.smooth, face.flipped, face.source));
    }
    if copies.is_empty() {
        return Err(MeshFault::NoChange);
    }
    let mut selected = Vec::new();
    for (corners, smooth, flipped, source) in copies {
        let index = poly.push_face(corners, smooth, source);
        poly.faces[index].flipped = flipped;
        selected.push(index);
    }
    let removed = flat.len();
    let mut index = 0;
    poly.faces.retain(|_| {
        index += 1;
        !flat.contains(&(index - 1))
    });
    let selected: Vec<usize> = selected.into_iter().map(|f| f - removed).collect();
    let mut directed = BTreeSet::new();
    for face in &poly.faces {
        for j in 0..face.len() {
            if !directed.insert((face.vertex(j), face.vertex(j + 1))) && !face.flipped {
                return Err(MeshFault::MirrorOverlap);
            }
        }
    }
    let faces: BTreeSet<Vec<[i64; 3]>> = poly
        .faces
        .iter()
        .map(|face| {
            let mut points: Vec<[i64; 3]> = face.loop_of().map(|v| poly.points[v].map(|c| (c / reach).round() as i64)).collect();
            points.sort_unstable();
            points
        })
        .collect();
    if faces.len() != poly.faces.len() {
        return Err(MeshFault::MirrorOverlap);
    }
    poly.points.iter_mut().for_each(|point| point[axis] += shift);
    poly.finish_faces(selected)
}

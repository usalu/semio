//! 🔪️ Plane cuts (knife and bisect), triangulation, hole filling, bridging and consistent normals.

use super::stepping::{complete, Fuel, Stepped};
use super::polygon::{dot, key, length, lerp, newell, sub, unit, Corner, EdgeKey, Point, Poly};
use super::{finite, MeshFault, MeshOperationResult, MeshSelection};
use semio_framework_3d_mesh_contract::{Vec3, VertexId};
use semio_framework_3d_mesh_document::{triangulate_polygon, HalfedgeMesh};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// 🔪️ A cutting plane in object space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnifeParams {
    pub point: [f32; 3],
    pub normal: [f32; 3],
}

impl Default for KnifeParams {
    fn default() -> Self {
        Self { point: [0.0; 3], normal: [0.0, 1.0, 0.0] }
    }
}

/// 🔺️ Corner index triples covering one face.
fn triangles(poly: &Poly, f: usize) -> Result<Vec<[usize; 3]>, MeshFault> {
    let points: Vec<Vec3> = poly.faces[f].loop_of().map(|v| Vec3(super::polygon::narrow(poly.points[v]))).collect();
    triangulate_polygon(&points).map_err(|_| MeshFault::Degenerate)
}

/// 🧩️ Replaces face `f` by `pieces` (the first in place, the rest appended) and returns their indices.
fn replace(poly: &mut Poly, f: usize, pieces: Vec<Vec<Corner>>) -> Vec<usize> {
    let (smooth, flipped, source) = (poly.faces[f].smooth, poly.faces[f].flipped, poly.faces[f].source);
    let mut indices = Vec::new();
    for (i, piece) in pieces.into_iter().enumerate() {
        if i == 0 {
            poly.faces[f].corners = piece;
            poly.faces[f].dirty = true;
            indices.push(f);
        } else {
            let index = poly.push_face(piece, smooth, source);
            poly.faces[index].flipped = flipped;
            indices.push(index);
        }
    }
    indices
}

fn piece_of(poly: &Poly, f: usize, indices: &[usize; 3]) -> Vec<Corner> {
    let face = &poly.faces[f];
    let n = face.len();
    (0..3)
        .map(|k| {
            let mut corner = face.corners[indices[k]].clone();
            if (indices[k] + 1) % n != indices[(k + 1) % 3] {
                corner.edge = None;
            }
            corner
        })
        .collect()
}

/// 🔪️ Splits the faces in `faces` along the plane; `faces` receives every resulting piece. Returns the new edges.
pub(super) fn slice(poly: &mut Poly, faces: &mut Vec<usize>, point: Point, normal: Point, reach: f64) -> Result<Vec<(usize, usize)>, MeshFault> {
    let normal = unit(normal);
    if normal == [0.0; 3] {
        return Err(MeshFault::InvalidParameter);
    }
    let side = |p: Point| {
        let d = dot(sub(p, point), normal);
        if d > reach {
            1
        } else if d < -reach {
            -1
        } else {
            0
        }
    };
    let sides = |poly: &Poly, f: usize| poly.faces[f].loop_of().map(|v| side(poly.points[v])).collect::<Vec<i32>>();
    let straddles = |signs: &[i32]| signs.contains(&1) && signs.contains(&-1);
    let changes = |signs: &[i32]| {
        let strict: Vec<i32> = signs.iter().copied().filter(|&s| s != 0).collect();
        (0..strict.len()).filter(|&i| strict[i] != strict[(i + 1) % strict.len()]).count()
    };
    let mut all = Vec::new();
    for &f in faces.iter() {
        let signs = sides(poly, f);
        if straddles(&signs) && changes(&signs) > 2 {
            let pieces: Vec<Vec<Corner>> = triangles(poly, f)?.iter().map(|t| piece_of(poly, f, t)).collect();
            all.extend(replace(poly, f, pieces));
        } else {
            all.push(f);
        }
    }
    let mut crossings: BTreeMap<EdgeKey, f32> = BTreeMap::new();
    for &f in &all {
        let face = &poly.faces[f];
        for j in 0..face.len() {
            let (a, b) = key(face.vertex(j), face.vertex(j + 1));
            if side(poly.points[a]) * side(poly.points[b]) < 0 {
                let (da, db) = (dot(sub(poly.points[a], point), normal), dot(sub(poly.points[b], point), normal));
                crossings.insert((a, b), (da / (da - db)) as f32);
            }
        }
    }
    let adjacency = poly.edge_faces();
    for (&(a, b), &t) in &crossings {
        let origin = super::polygon::blend(&[(&poly.origins[a], 1.0 - t), (&poly.origins[b], t)]);
        let vertex = poly.add_point(lerp(poly.points[a], poly.points[b], f64::from(t)), origin);
        let adjacent: Vec<usize> = adjacency[&(a, b)].iter().map(|&(f, _)| f).collect();
        poly.split_edge(a, b, &[(vertex, t)], &BTreeSet::new(), &adjacent);
    }
    let mut result = Vec::new();
    let mut edges = Vec::new();
    for f in all {
        let signs = sides(poly, f);
        if !straddles(&signs) {
            result.push(f);
            continue;
        }
        let n = signs.len();
        let cuts: Vec<usize> = (0..n)
            .filter(|&i| signs[i] == 0 && {
                let before = (1..n).map(|k| signs[(i + n - k) % n]).find(|&s| s != 0);
                let after = (1..n).map(|k| signs[(i + k) % n]).find(|&s| s != 0);
                before != after
            })
            .collect();
        if cuts.len() < 2 {
            result.push(f);
            continue;
        }
        let (start, end) = (cuts[0], cuts[1]);
        let face = poly.faces[f].clone();
        let span = |from: usize, to: usize| {
            let mut piece: Vec<Corner> = (0..n).map(|k| (from + k) % n).take((to + n - from) % n + 1).map(|i| face.corners[i].clone()).collect();
            if let Some(last) = piece.last_mut() {
                last.edge = None;
            }
            piece
        };
        let pieces = vec![span(start, end), span(end, start)];
        if pieces.iter().any(|piece| piece.len() < 3) {
            result.push(f);
            continue;
        }
        edges.push((face.corners[start].vertex, face.corners[end].vertex));
        result.extend(replace(poly, f, pieces));
    }
    *faces = result;
    Ok(edges)
}

/// 🔪️ Cuts the selected faces (all when nothing narrower is selected) along a plane.
pub fn knife(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &KnifeParams) -> MeshOperationResult {
    finite(&params.point)?;
    finite(&params.normal)?;
    let mut poly = Poly::load(mesh);
    let mut faces = if selection.is_empty() { (0..poly.faces.len()).collect() } else { poly.faces_of(selection)? };
    let edges = slice(&mut poly, &mut faces, super::polygon::widen(params.point), super::polygon::widen(params.normal), 1e-5)?;
    if edges.is_empty() {
        return Err(MeshFault::NoChange);
    }
    poly.finish_edges(&edges)
}

/// 📍️ The points a selection names, in its order: selected vertices, or the midpoints of selected edges.
pub fn element_points(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<Vec<[f32; 3]>, MeshFault> {
    let position = |id: VertexId| mesh.vertex_position(id).map(|point| point.0).map_err(|_| MeshFault::UnknownElement);
    match selection {
        MeshSelection::Vertices(ids) => ids.iter().map(|&id| position(id)).collect(),
        MeshSelection::Edges(ids) => ids
            .iter()
            .map(|&id| {
                let (a, b) = mesh.edge_endpoints(id).map_err(|_| MeshFault::UnknownElement)?;
                let (a, b) = (position(a)?, position(b)?);
                Ok(std::array::from_fn(|i| (a[i] + b[i]) * 0.5))
            })
            .collect(),
        _ => Err(MeshFault::NeedVertices),
    }
}

/// 📍️ The vertex at `point`: an existing one within `reach`, else a new one splitting the nearest edge within `reach`.
fn land(poly: &mut Poly, point: Point, reach: f64) -> Result<usize, MeshFault> {
    let used: BTreeSet<usize> = poly.faces.iter().flat_map(|face| face.loop_of().collect::<Vec<_>>()).collect();
    if let Some(vertex) = used.iter().copied().map(|v| (v, length(sub(poly.points[v], point)))).filter(|(_, d)| *d <= reach).min_by(|a, b| a.1.total_cmp(&b.1)) {
        return Ok(vertex.0);
    }
    let adjacency = poly.edge_faces();
    let (a, b, t) = adjacency
        .keys()
        .map(|&(a, b)| {
            let span = sub(poly.points[b], poly.points[a]);
            let t = (dot(sub(point, poly.points[a]), span) / dot(span, span).max(1e-18)).clamp(0.0, 1.0);
            (a, b, t, length(sub(lerp(poly.points[a], poly.points[b], t), point)))
        })
        .filter(|&(_, _, _, distance)| distance <= reach)
        .min_by(|x, y| x.3.total_cmp(&y.3))
        .map(|(a, b, t, _)| (a, b, t))
        .ok_or(MeshFault::KnifeNoSurface)?;
    let origin = super::polygon::blend(&[(&poly.origins[a], 1.0 - t as f32), (&poly.origins[b], t as f32)]);
    let vertex = poly.add_point(lerp(poly.points[a], poly.points[b], t), origin);
    let adjacent: Vec<usize> = adjacency[&(a, b)].iter().map(|&(f, _)| f).collect();
    poly.split_edge(a, b, &[(vertex, t as f32)], &BTreeSet::new(), &adjacent);
    Ok(vertex)
}

/// 🔪️ Cuts faces along a path over the surface: consecutive points lie on edges or vertices of one shared face.
pub fn knife_path(mesh: &HalfedgeMesh, points: &[[f32; 3]], reach: f32) -> MeshOperationResult {
    super::positive(reach)?;
    if points.len() < 2 {
        return Err(MeshFault::NeedVertices);
    }
    let mut poly = Poly::load(mesh);
    let mut path = Vec::with_capacity(points.len());
    for &point in points {
        finite(&point)?;
        path.push(land(&mut poly, super::polygon::widen(point), f64::from(reach))?);
    }
    let mut edges = Vec::new();
    for pair in path.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        if from == to || poly.edge_faces().contains_key(&key(from, to)) {
            continue;
        }
        let f = (0..poly.faces.len()).find(|&f| poly.faces[f].loop_of().any(|v| v == from) && poly.faces[f].loop_of().any(|v| v == to)).ok_or(MeshFault::KnifeNoSurface)?;
        let face = poly.faces[f].clone();
        let n = face.len();
        let at = |v: usize| face.loop_of().position(|x| x == v).unwrap_or(0);
        let span = |start: usize, end: usize| {
            let mut piece: Vec<Corner> = (0..(end + n - start) % n + 1).map(|k| face.corners[(start + k) % n].clone()).collect();
            if let Some(last) = piece.last_mut() {
                last.edge = None;
            }
            piece
        };
        replace(&mut poly, f, vec![span(at(from), at(to)), span(at(to), at(from))]);
        edges.push((from, to));
    }
    if edges.is_empty() {
        return Err(MeshFault::NoChange);
    }
    poly.finish_edges(&edges)
}

/// 🔺️ Splits the selected faces into triangles.
pub fn triangulate(mesh: &HalfedgeMesh, selection: &MeshSelection) -> MeshOperationResult {
    complete(async |fuel: &Fuel| triangulate_steps(fuel, mesh, selection).await)
}

/// 🪜️ [`triangulate`] as a stepped operation.
pub fn triangulate_stepped(mesh: Arc<HalfedgeMesh>, selection: MeshSelection) -> Stepped<MeshOperationResult> {
    Stepped::new(|fuel| async move { triangulate_steps(&fuel, &mesh, &selection).await })
}

pub(super) async fn triangulate_steps(fuel: &Fuel, mesh: &HalfedgeMesh, selection: &MeshSelection) -> MeshOperationResult {
    let mut poly = Poly::load_stepped(fuel, mesh).await;
    let faces = poly.faces_of(selection)?;
    let mut result = Vec::new();
    for (index, f) in faces.into_iter().enumerate() {
        fuel.at(index).await;
        if poly.faces[f].len() == 3 {
            result.push(f);
            continue;
        }
        let pieces: Vec<Vec<Corner>> = triangles(&poly, f)?.iter().map(|t| piece_of(&poly, f, t)).collect();
        result.extend(replace(&mut poly, f, pieces));
    }
    let selection = MeshSelection::Faces(result.into_iter().map(|f| semio_framework_3d_mesh_document::FaceId(f as u32)).collect());
    poly.finish_stepped(fuel, selection).await
}

/// 🕳️ The open boundary loops as directed corners `(from, to, face, corner)` in the direction a filling face must run.
fn boundary_loops(poly: &Poly) -> Result<Vec<Vec<(usize, usize, usize)>>, MeshFault> {
    let adjacency = poly.edge_faces();
    let mut next: BTreeMap<usize, Vec<(usize, usize, usize)>> = BTreeMap::new();
    for faces in adjacency.values().filter(|faces| faces.len() == 1) {
        let (f, j) = faces[0];
        let (a, b) = (poly.faces[f].vertex(j), poly.faces[f].vertex(j + 1));
        next.entry(b).or_default().push((a, f, j));
    }
    let mut loops = Vec::new();
    while let Some(&start) = next.keys().next() {
        let mut ring = Vec::new();
        let mut at = start;
        loop {
            let Some(outgoing) = next.get_mut(&at) else { return Err(MeshFault::Degenerate) };
            let (to, f, j) = outgoing.pop().ok_or(MeshFault::Degenerate)?;
            if outgoing.is_empty() {
                next.remove(&at);
            }
            ring.push((at, f, j));
            at = to;
            if at == start {
                break;
            }
        }
        loops.push(ring);
    }
    Ok(loops)
}

/// 🕳️ The boundary loops the selection touches (all when nothing narrower is selected).
fn chosen_loops(poly: &Poly, selection: &MeshSelection) -> Result<Vec<Vec<(usize, usize, usize)>>, MeshFault> {
    let loops = boundary_loops(poly)?;
    let vertices: Option<BTreeSet<usize>> = match selection {
        MeshSelection::All => None,
        _ if selection.is_empty() => None,
        _ => Some(poly.vertices_of(selection)?.into_iter().collect()),
    };
    Ok(loops.into_iter().filter(|ring| vertices.as_ref().is_none_or(|set| ring.iter().any(|(v, _, _)| set.contains(v)))).collect())
}

fn ring_corner(poly: &Poly, v: usize, f: usize, j: usize) -> Corner {
    let face = &poly.faces[f];
    let source = if face.vertex(j) == v { &face.corners[j] } else { &face.corners[(j + 1) % face.len()] };
    let mut corner = source.clone();
    corner.vertex = v;
    corner.edge = face.corners[j].edge;
    corner
}

/// 🕳️ Closes the selected boundary loops with one face each.
pub fn fill_holes(mesh: &HalfedgeMesh, selection: &MeshSelection) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let loops = chosen_loops(&poly, selection)?;
    if loops.is_empty() {
        return Err(MeshFault::NeedHole);
    }
    let mut added = Vec::new();
    for ring in loops {
        let corners: Vec<Corner> = ring.iter().map(|&(v, f, j)| ring_corner(&poly, v, f, j)).collect();
        let source = &poly.faces[ring[0].1];
        let (smooth, source) = (source.smooth, source.source);
        added.push(poly.push_face(corners, smooth, source));
    }
    poly.collapse_repeats()?;
    poly.finish_faces(added)
}

/// 🌉️ Connects two selected faces, or two selected boundary loops, with a band of faces.
pub fn bridge(mesh: &HalfedgeMesh, selection: &MeshSelection) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let rings: Vec<Vec<Corner>> = match selection {
        MeshSelection::Faces(_) => {
            let faces = poly.faces_of(selection)?;
            if faces.len() != 2 {
                return Err(MeshFault::NeedTwoLoops);
            }
            let rings: Vec<Vec<Corner>> = faces.iter().map(|&f| poly.faces[f].corners.clone()).collect();
            if rings[0].iter().any(|a| rings[1].iter().any(|b| a.vertex == b.vertex)) {
                return Err(MeshFault::NeedTwoLoops);
            }
            let mut index = 0;
            poly.faces.retain(|_| {
                index += 1;
                !faces.contains(&(index - 1))
            });
            rings
        }
        _ => {
            let loops = chosen_loops(&poly, selection)?;
            if loops.len() != 2 {
                return Err(MeshFault::NeedTwoLoops);
            }
            loops.iter().map(|ring| ring.iter().map(|&(v, f, j)| ring_corner(&poly, v, f, j)).collect()).collect()
        }
    };
    let (first, second) = (&rings[0], &rings[1]);
    let (n, m) = (first.len(), second.len());
    let at = |c: &Corner| poly.points[c.vertex];
    let other: Vec<Corner> = second.iter().rev().cloned().collect();
    let offset = (0..m)
        .min_by(|&a, &b| {
            let cost = |offset: usize| (0..n).map(|i| length(sub(at(&first[i]), at(&other[(offset + i * m / n) % m])))).sum::<f64>();
            cost(a).total_cmp(&cost(b))
        })
        .ok_or(MeshFault::NeedTwoLoops)?;
    let mut faces = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        let a = &first[i % n];
        let b = &other[(offset + j) % m];
        let advance_first = i < n && (j >= m || (i + 1) * m <= (j + 1) * n);
        let advance_second = j < m && (i >= n || (j + 1) * n <= (i + 1) * m);
        let mut face = vec![a.clone()];
        face.push(b.clone());
        if advance_second {
            face.push(other[(offset + j + 1) % m].clone());
            j += 1;
        }
        if advance_first {
            face.push(first[(i + 1) % n].clone());
            i += 1;
        }
        face.reverse();
        face.iter_mut().for_each(|corner| corner.edge = None);
        faces.push(face);
    }
    let mut added = Vec::new();
    for face in faces {
        added.push(poly.push_face(face, false, 0));
    }
    poly.finish_faces(added)
}

/// 🧭️ Makes the winding of the selected shells consistent and pointing outwards (`inside` points them inwards).
pub fn recalculate_normals(mesh: &HalfedgeMesh, selection: &MeshSelection, inside: bool) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let adjacency = poly.edge_faces();
    let chosen: BTreeSet<usize> = if selection.is_empty() { (0..poly.faces.len()).collect() } else { poly.faces_of(selection)?.into_iter().collect() };
    let mut visited = BTreeSet::new();
    let mut flips = BTreeSet::new();
    for &seed in &chosen {
        if !visited.insert(seed) {
            continue;
        }
        let mut shell = vec![seed];
        let mut at = 0;
        while at < shell.len() {
            let f = shell[at];
            let face = &poly.faces[f];
            for j in 0..face.len() {
                let (a, b) = (face.vertex(j), face.vertex(j + 1));
                let same_direction = |g: usize| (0..poly.faces[g].len()).any(|k| poly.faces[g].vertex(k) == a && poly.faces[g].vertex(k + 1) == b);
                for &(g, _) in &adjacency[&key(a, b)] {
                    if g != f && visited.insert(g) {
                        if same_direction(g) != flips.contains(&f) {
                            flips.insert(g);
                        }
                        shell.push(g);
                    }
                }
            }
            at += 1;
        }
        let centre = poly.center(&shell.iter().flat_map(|&f| poly.faces[f].loop_of().collect::<Vec<_>>()).collect::<Vec<_>>());
        let volume: f64 = shell
            .iter()
            .map(|&f| {
                let face = &poly.faces[f];
                let area = newell(face.loop_of().map(|v| poly.points[v]));
                let flux = dot(sub(poly.centroid(f), centre), area);
                if flips.contains(&f) {
                    -flux
                } else {
                    flux
                }
            })
            .sum();
        if (volume < 0.0) != inside && volume.abs() > 1e-12 {
            for &f in &shell {
                if !flips.remove(&f) {
                    flips.insert(f);
                }
            }
        }
    }
    let flips: Vec<usize> = flips.into_iter().collect();
    if flips.is_empty() {
        return Err(MeshFault::NoChange);
    }
    for &f in &flips {
        poly.flip(f);
    }
    poly.finish_faces(flips)
}

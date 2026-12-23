//! 🔳️ Subdivision through edge midpoints (optionally smoothed with the Catmull-Clark rules) and loop cuts across quads.

use super::stepping::{complete, Fuel, Stepped};
use super::polygon::{add, key, lerp, scale, Corner, EdgeKey, Point, Poly};
use super::{MeshFault, MeshOperationResult, MeshSelection, MAXIMUM_FACES};
use semio_framework_3d_mesh_document::{FaceId, HalfedgeMesh};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

/// 🔳️ Number of subdivision levels and whether to round the surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubdivideParams {
    pub levels: u32,
    pub smooth: bool,
}

impl Default for SubdivideParams {
    fn default() -> Self {
        Self { levels: 1, smooth: false }
    }
}

/// 🔁️ Number of cuts across the edge loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopCutParams {
    pub cuts: u32,
}

impl Default for LoopCutParams {
    fn default() -> Self {
        Self { cuts: 1 }
    }
}

/// 🔳️ Splits every selected face into one quad per corner; neighbours receive the shared midpoints.
pub fn subdivide(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &SubdivideParams) -> MeshOperationResult {
    complete(async |fuel: &Fuel| subdivide_steps(fuel, mesh, selection, params).await)
}

/// 🪜️ [`subdivide`] as a stepped operation.
pub fn subdivide_stepped(mesh: Arc<HalfedgeMesh>, selection: MeshSelection, params: SubdivideParams) -> Stepped<MeshOperationResult> {
    Stepped::new(|fuel| async move { subdivide_steps(&fuel, &mesh, &selection, &params).await })
}

async fn subdivide_steps(fuel: &Fuel, mesh: &HalfedgeMesh, selection: &MeshSelection, params: &SubdivideParams) -> MeshOperationResult {
    if params.levels == 0 || params.levels > 4 {
        return Err(MeshFault::InvalidParameter);
    }
    let mut poly = Poly::load_stepped(fuel, mesh).await;
    let mut faces = poly.faces_of(selection)?;
    for _ in 0..params.levels {
        faces = level(fuel, &mut poly, &faces, params.smooth).await?;
    }
    let selection = MeshSelection::Faces(faces.into_iter().map(|f| FaceId(f as u32)).collect());
    poly.finish_stepped(fuel, selection).await
}

async fn level(fuel: &Fuel, poly: &mut Poly<'_>, faces: &[usize], smooth: bool) -> Result<Vec<usize>, MeshFault> {
    let corners: usize = faces.iter().map(|&f| poly.faces[f].len()).sum();
    if poly.faces.len() + corners > MAXIMUM_FACES {
        return Err(MeshFault::TooLarge);
    }
    let chosen: BTreeSet<usize> = faces.iter().copied().collect();
    let adjacency = poly.edge_faces_stepped(fuel).await;
    let original = poly.points.clone();
    let mut centres: BTreeMap<usize, Point> = BTreeMap::new();
    let mut edges: BTreeSet<EdgeKey> = BTreeSet::new();
    for (index, &f) in faces.iter().enumerate() {
        fuel.at(index).await;
        centres.insert(f, poly.centroid(f));
        for j in 0..poly.faces[f].len() {
            edges.insert(key(poly.faces[f].vertex(j), poly.faces[f].vertex(j + 1)));
        }
    }
    let mut midpoints: BTreeMap<EdgeKey, usize> = BTreeMap::new();
    for (index, &(a, b)) in edges.iter().enumerate() {
        fuel.at(index).await;
        let mut point = lerp(original[a], original[b], 0.5);
        let inner = adjacency[&(a, b)].len() == 2 && adjacency[&(a, b)].iter().all(|(f, _)| chosen.contains(f));
        if smooth && inner {
            let mut sum = add(original[a], original[b]);
            for (f, _) in &adjacency[&(a, b)] {
                sum = add(sum, centres[f]);
            }
            point = scale(sum, 0.25);
        }
        let origin = super::polygon::blend(&[(&poly.origins[a], 0.5), (&poly.origins[b], 0.5)]);
        midpoints.insert((a, b), poly.add_point(point, origin));
    }
    if smooth {
        move_old_vertices(fuel, poly, &adjacency, &chosen, &centres, &original).await;
    }
    poly.split_edges(fuel, &midpoints, &chosen).await;
    let mut result = Vec::with_capacity(corners);
    for (index, &f) in faces.iter().enumerate() {
        fuel.at(index).await;
        let face = poly.faces[f].clone();
        let n = face.len();
        let weight = 1.0 / n as f32;
        let parts: Vec<(&super::polygon::Blend, f32)> = face.loop_of().map(|v| (&poly.origins[v], weight)).collect();
        let origin = super::polygon::blend(&parts);
        let centre = poly.add_point(centres[&f], origin);
        let centre_corner = Corner {
            vertex: centre,
            uv: std::array::from_fn(|i| face.corners.iter().map(|c| c.uv[i]).sum::<f32>() * weight),
            from: super::polygon::blend(&face.corners.iter().map(|c| (&c.from, weight)).collect::<Vec<_>>()),
            edge: None,
        };
        for j in 0..n {
            let (previous, corner, next) = (&face.corners[(j + n - 1) % n], &face.corners[j], &face.corners[(j + 1) % n]);
            let forward = Poly::mix(corner, next, 0.5, midpoints[&key(corner.vertex, next.vertex)]);
            let mut backward = Poly::mix(previous, corner, 0.5, midpoints[&key(previous.vertex, corner.vertex)]);
            backward.edge = previous.edge;
            let mut toward = forward;
            toward.edge = None;
            let quad = vec![corner.clone(), toward, centre_corner.clone(), backward];
            if j == 0 {
                poly.faces[f].corners = quad;
                poly.faces[f].dirty = true;
                result.push(f);
            } else {
                let index = poly.push_face(quad, face.smooth, face.source);
                poly.faces[index].flipped = face.flipped;
                result.push(index);
            }
        }
    }
    Ok(result)
}

async fn move_old_vertices(fuel: &Fuel, poly: &mut Poly<'_>, adjacency: &super::polygon::EdgeFaces, chosen: &BTreeSet<usize>, centres: &BTreeMap<usize, Point>, original: &[Point]) {
    let mut neighbours: BTreeMap<usize, Vec<EdgeKey>> = BTreeMap::new();
    for (index, &(a, b)) in adjacency.keys().enumerate() {
        fuel.at(index).await;
        neighbours.entry(a).or_default().push((a, b));
        neighbours.entry(b).or_default().push((a, b));
    }
    for (index, (v, edges)) in neighbours.into_iter().enumerate() {
        fuel.at(index).await;
        let faces: BTreeSet<usize> = edges.iter().flat_map(|edge| adjacency[edge].iter().map(|&(f, _)| f)).collect();
        if !faces.iter().all(|f| chosen.contains(f)) {
            continue;
        }
        let other = |edge: &EdgeKey| if edge.0 == v { edge.1 } else { edge.0 };
        let border: Vec<usize> = edges.iter().filter(|edge| adjacency[edge].len() == 1).map(other).collect();
        poly.points[v] = if border.is_empty() {
            let n = edges.len() as f64;
            let q = scale(faces.iter().fold([0.0; 3], |sum, f| add(sum, centres[f])), 1.0 / faces.len() as f64);
            let r = scale(edges.iter().fold([0.0; 3], |sum, edge| add(sum, lerp(original[edge.0], original[edge.1], 0.5))), 1.0 / n);
            scale(add(add(q, scale(r, 2.0)), scale(original[v], n - 3.0)), 1.0 / n)
        } else if border.len() == 2 {
            scale(add(add(original[border[0]], original[border[1]]), scale(original[v], 6.0)), 0.125)
        } else {
            original[v]
        };
    }
}

/// 🔁️ Cuts the quad loops crossing the selected edges.
pub fn loop_cut(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &LoopCutParams) -> MeshOperationResult {
    if params.cuts == 0 || params.cuts > 256 {
        return Err(MeshFault::InvalidParameter);
    }
    let cuts = params.cuts as usize;
    let mut poly = Poly::load(mesh);
    let adjacency = poly.edge_faces();
    let mut ring = poly.edges_of(selection)?;
    let mut queue: VecDeque<EdgeKey> = ring.iter().copied().collect();
    let mut crossed: BTreeSet<usize> = BTreeSet::new();
    while let Some(edge) = queue.pop_front() {
        for &(f, j) in &adjacency[&edge] {
            let face = &poly.faces[f];
            if face.len() != 4 {
                continue;
            }
            crossed.insert(f);
            let opposite = key(face.vertex(j + 2), face.vertex(j + 3));
            if ring.insert(opposite) {
                queue.push_back(opposite);
            }
        }
    }
    if crossed.is_empty() {
        return Err(MeshFault::NeedQuad);
    }
    if poly.faces.len() + crossed.len() * (cuts + 1) * (cuts + 1) > MAXIMUM_FACES {
        return Err(MeshFault::TooLarge);
    }
    let points: BTreeMap<EdgeKey, Vec<usize>> = ring
        .iter()
        .map(|&(a, b)| {
            let line = (1..=cuts)
                .map(|i| {
                    let t = i as f32 / (cuts + 1) as f32;
                    let origin = super::polygon::blend(&[(&poly.origins[a], 1.0 - t), (&poly.origins[b], t)]);
                    let point = lerp(poly.points[a], poly.points[b], f64::from(t));
                    poly.add_point(point, origin)
                })
                .collect();
            ((a, b), line)
        })
        .collect();
    for (&(a, b), line) in &points {
        let weighted: Vec<(usize, f32)> = line.iter().enumerate().map(|(i, &v)| (v, (i + 1) as f32 / (cuts + 1) as f32)).collect();
        let adjacent: Vec<usize> = adjacency[&(a, b)].iter().map(|&(f, _)| f).collect();
        poly.split_edge(a, b, &weighted, &crossed, &adjacent);
    }
    let mut new_edges = Vec::new();
    for &f in &crossed {
        let face = poly.faces[f].clone();
        let quad = &face.corners;
        let cut = |j: usize| ring.contains(&key(quad[j].vertex, quad[(j + 1) % 4].vertex));
        let lines = |from: &Corner, to: &Corner| -> Vec<Corner> {
            let held = &points[&key(from.vertex, to.vertex)];
            let mut line: Vec<usize> = held.clone();
            if from.vertex > to.vertex {
                line.reverse();
            }
            let mut corners = vec![from.clone()];
            corners.extend(line.iter().enumerate().map(|(i, &v)| Poly::mix(from, to, (i + 1) as f32 / (cuts + 1) as f32, v)));
            corners.push(to.clone());
            corners
        };
        let grid: Vec<Vec<Corner>> = if cut(0) && cut(1) {
            let bottom = lines(&quad[0], &quad[1]);
            let top = lines(&quad[3], &quad[2]);
            let left = lines(&quad[0], &quad[3]);
            let right = lines(&quad[1], &quad[2]);
            (0..=cuts + 1)
                .map(|row| {
                    if row == 0 {
                        return bottom.clone();
                    }
                    if row == cuts + 1 {
                        return top.clone();
                    }
                    (0..=cuts + 1)
                        .map(|column| {
                            if column == 0 {
                                return left[row].clone();
                            }
                            if column == cuts + 1 {
                                return right[row].clone();
                            }
                            let t = column as f32 / (cuts + 1) as f32;
                            let (a, b) = (left[row].clone(), right[row].clone());
                            let point = lerp(poly.points[a.vertex], poly.points[b.vertex], f64::from(t));
                            let origin = super::polygon::blend(&[(&poly.origins[a.vertex], 1.0 - t), (&poly.origins[b.vertex], t)]);
                            let vertex = poly.add_point(point, origin);
                            Poly::mix(&a, &b, t, vertex)
                        })
                        .collect()
                })
                .collect()
        } else {
            let start = if cut(0) { 0 } else { 1 };
            vec![lines(&quad[start], &quad[start + 1]), lines(&quad[(start + 3) % 4], &quad[(start + 2) % 4])]
        };
        let mut sides: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for j in 0..4 {
            let (a, b) = (quad[j].vertex, quad[(j + 1) % 4].vertex);
            let line = points.get(&key(a, b)).into_iter().flatten().copied();
            for v in [a, b].into_iter().chain(line) {
                sides.entry(v).or_default().push(j);
            }
        }
        let side_of = |a: usize, b: usize| sides.get(&a).zip(sides.get(&b)).and_then(|(x, y)| x.iter().find(|j| y.contains(j)).copied());
        let mut first = true;
        for row in 0..grid.len() - 1 {
            for column in 0..grid[row].len() - 1 {
                let mut piece = vec![grid[row][column].clone(), grid[row][column + 1].clone(), grid[row + 1][column + 1].clone(), grid[row + 1][column].clone()];
                for i in 0..4 {
                    let (a, b) = (piece[i].vertex, piece[(i + 1) % 4].vertex);
                    let side = side_of(a, b);
                    piece[i].edge = side.and_then(|j| quad[j].edge);
                    if side.is_none() {
                        new_edges.push((a, b));
                    }
                }
                if first {
                    poly.faces[f].corners = piece;
                    poly.faces[f].dirty = true;
                    first = false;
                } else {
                    let index = poly.push_face(piece, face.smooth, face.source);
                    poly.faces[index].flipped = face.flipped;
                }
            }
        }
    }
    poly.finish_edges(&new_edges)
}

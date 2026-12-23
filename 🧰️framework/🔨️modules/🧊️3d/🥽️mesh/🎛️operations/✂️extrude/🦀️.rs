//! ✂️ Extrude and inset, per connected region or per face.

use super::polygon::{add, cross, dot, key, length, scale, sub, unit, Corner, Point, Poly};
use super::{finite, MeshFault, MeshOperationResult, MeshSelection};
use semio_framework_3d_mesh_document::HalfedgeMesh;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// 📏️ Extrusion along the face normals; `individual` extrudes every face on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtrudeParams {
    pub distance: f32,
    pub individual: bool,
}

impl Default for ExtrudeParams {
    fn default() -> Self {
        Self { distance: 0.25, individual: false }
    }
}

/// 📏️ Inward offset of the faces; `individual` insets every face on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InsetParams {
    pub amount: f32,
    pub individual: bool,
}

impl Default for InsetParams {
    fn default() -> Self {
        Self { amount: 0.1, individual: true }
    }
}

/// 🧩️ The selected faces as groups: one per face, or one per edge-connected region.
fn groups(poly: &Poly, faces: &[usize], individual: bool) -> Vec<Vec<usize>> {
    if individual {
        return faces.iter().map(|&f| vec![f]).collect();
    }
    let chosen: BTreeSet<usize> = faces.iter().copied().collect();
    let adjacency = poly.edge_faces();
    let mut seen = BTreeSet::new();
    let mut groups = Vec::new();
    for &start in faces {
        if !seen.insert(start) {
            continue;
        }
        let mut group = vec![start];
        let mut at = 0;
        while at < group.len() {
            let face = &poly.faces[group[at]];
            for j in 0..face.len() {
                for &(other, _) in &adjacency[&key(face.vertex(j), face.vertex(j + 1))] {
                    if chosen.contains(&other) && seen.insert(other) {
                        group.push(other);
                    }
                }
            }
            at += 1;
        }
        group.sort_unstable();
        groups.push(group);
    }
    groups
}

/// 🚧️ The boundary of a group as directed `(face, corner)` entries.
fn boundary(poly: &Poly, group: &[usize]) -> Vec<(usize, usize)> {
    let mut uses: HashMap<(usize, usize), usize> = HashMap::new();
    for &f in group {
        let face = &poly.faces[f];
        for j in 0..face.len() {
            *uses.entry(key(face.vertex(j), face.vertex(j + 1))).or_default() += 1;
        }
    }
    group
        .iter()
        .flat_map(|&f| (0..poly.faces[f].len()).map(move |j| (f, j)))
        .filter(|&(f, j)| uses[&key(poly.faces[f].vertex(j), poly.faces[f].vertex(j + 1))] == 1)
        .collect()
}

/// 🧱️ Moves the group onto new copies of `vertices` and builds one wall per boundary edge.
fn raise(poly: &mut Poly, group: &[usize], edges: &[(usize, usize)], moved: &BTreeMap<usize, Point>) {
    let copies: BTreeMap<usize, usize> = moved.iter().map(|(&v, &point)| (v, poly.split_point(v, point))).collect();
    let walls: Vec<(Corner, Corner, bool, u32)> = edges
        .iter()
        .map(|&(f, j)| {
            let face = &poly.faces[f];
            (face.corners[j].clone(), face.corners[(j + 1) % face.len()].clone(), face.smooth, face.source)
        })
        .collect();
    for &f in group {
        for corner in &mut poly.faces[f].corners {
            if let Some(&copy) = copies.get(&corner.vertex) {
                corner.vertex = copy;
            }
        }
        poly.faces[f].dirty = true;
    }
    for (a, b, smooth, source) in walls {
        if !copies.contains_key(&a.vertex) && !copies.contains_key(&b.vertex) {
            continue;
        }
        let outward = [(b.uv[1] - a.uv[1]) * 0.25, (a.uv[0] - b.uv[0]) * 0.25];
        let mut top_b = b.clone();
        top_b.vertex = copies.get(&b.vertex).copied().unwrap_or(b.vertex);
        top_b.uv = [b.uv[0] + outward[0], b.uv[1] + outward[1]];
        top_b.edge = a.edge;
        let mut top_a = a.clone();
        top_a.vertex = copies.get(&a.vertex).copied().unwrap_or(a.vertex);
        top_a.uv = [a.uv[0] + outward[0], a.uv[1] + outward[1]];
        let mut wall = vec![a.clone(), b.clone()];
        if top_b.vertex != b.vertex {
            wall.push(top_b);
        }
        if top_a.vertex != a.vertex {
            wall.push(top_a);
        }
        if let Some(last) = wall.last_mut() {
            last.edge = None;
        }
        wall[1].edge = None;
        poly.push_face(wall, smooth, source);
    }
}

/// 📤️ Extrudes the selected faces along their normals with even thickness.
pub fn extrude(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &ExtrudeParams) -> MeshOperationResult {
    finite(&[params.distance])?;
    if params.distance == 0.0 {
        return Err(MeshFault::NoChange);
    }
    let mut poly = Poly::load(mesh);
    let faces = poly.faces_of(selection)?;
    for group in groups(&poly, &faces, params.individual) {
        let edges = boundary(&poly, &group);
        let mut normals: BTreeMap<usize, Vec<Point>> = BTreeMap::new();
        for &f in &group {
            let normal = poly.normal(f);
            if normal == [0.0; 3] {
                return Err(MeshFault::Degenerate);
            }
            for v in poly.faces[f].loop_of() {
                normals.entry(v).or_default().push(normal);
            }
        }
        let moved = normals
            .into_iter()
            .map(|(v, normals)| {
                let mut distinct: Vec<Point> = Vec::new();
                for n in normals {
                    if distinct.iter().all(|held| dot(*held, n) < 0.9999) {
                        distinct.push(n);
                    }
                }
                let average = unit(distinct.iter().fold([0.0; 3], |sum, &n| add(sum, n)));
                let agreement = distinct.iter().map(|&n| dot(average, n)).sum::<f64>() / distinct.len() as f64;
                if average == [0.0; 3] || agreement < 0.2 {
                    return Err(MeshFault::Degenerate);
                }
                Ok((v, add(poly.points[v], scale(average, f64::from(params.distance) / agreement))))
            })
            .collect::<Result<BTreeMap<_, _>, MeshFault>>()?;
        raise(&mut poly, &group, &edges, &moved);
    }
    poly.finish_faces(faces)
}

/// 📥️ Insets the selected faces towards their inside.
pub fn inset(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &InsetParams) -> MeshOperationResult {
    finite(&[params.amount])?;
    if params.amount <= 0.0 {
        return Err(MeshFault::InvalidParameter);
    }
    let amount = f64::from(params.amount);
    let mut poly = Poly::load(mesh);
    let faces = poly.faces_of(selection)?;
    for group in groups(&poly, &faces, params.individual) {
        let edges = boundary(&poly, &group);
        if edges.is_empty() {
            return Err(MeshFault::NoChange);
        }
        let mut inward: BTreeMap<usize, Vec<Point>> = BTreeMap::new();
        for &(f, j) in &edges {
            let (a, b) = (poly.faces[f].vertex(j), poly.faces[f].vertex(j + 1));
            let direction = unit(sub(poly.points[b], poly.points[a]));
            let normal = unit(cross(poly.normal(f), direction));
            inward.entry(a).or_default().push(normal);
            inward.entry(b).or_default().push(normal);
        }
        let moved: BTreeMap<usize, Point> = inward
            .into_iter()
            .map(|(v, normals)| {
                let sum = normals.iter().fold([0.0; 3], |sum, &n| add(sum, n));
                let along = dot(unit(sum), normals[0]);
                if length(sum) < 1e-9 || along < 0.05 {
                    return Err(MeshFault::Degenerate);
                }
                Ok((v, add(poly.points[v], scale(unit(sum), amount / along))))
            })
            .collect::<Result<_, MeshFault>>()?;
        for &(f, j) in &edges {
            let (a, b) = (poly.faces[f].vertex(j), poly.faces[f].vertex(j + 1));
            if dot(sub(moved[&b], moved[&a]), sub(poly.points[b], poly.points[a])) <= 0.0 {
                return Err(MeshFault::AmountTooLarge);
            }
        }
        let uvs: Vec<(usize, usize, [f32; 2])> = group.iter().flat_map(|&f| (0..poly.faces[f].len()).map(move |j| (f, j))).filter_map(|(f, j)| Some((f, j, inset_uv(&poly, f, j, *moved.get(&poly.faces[f].vertex(j))?)))).collect();
        let walls_before = poly.faces.len();
        raise(&mut poly, &group, &edges, &moved);
        for (f, j, uv) in uvs {
            poly.faces[f].corners[j].uv = uv;
        }
        for wall in walls_before..poly.faces.len() {
            for index in 0..poly.faces[wall].len() {
                let vertex = poly.faces[wall].vertex(index);
                if let Some(uv) = group.iter().flat_map(|&f| poly.faces[f].corners.iter()).find(|c| c.vertex == vertex).map(|c| c.uv) {
                    poly.faces[wall].corners[index].uv = uv;
                }
            }
        }
    }
    poly.finish_faces(faces)
}

/// 🗺️ The UV of `target`, read from the plane of the corner's two neighbouring edges.
fn inset_uv(poly: &Poly, f: usize, j: usize, target: Point) -> [f32; 2] {
    let face = &poly.faces[f];
    let n = face.len();
    let (corner, next, previous) = (&face.corners[j], &face.corners[(j + 1) % n], &face.corners[(j + n - 1) % n]);
    let origin = poly.points[corner.vertex];
    let (e1, e2, d) = (sub(poly.points[next.vertex], origin), sub(poly.points[previous.vertex], origin), sub(target, origin));
    let (a, b, c) = (dot(e1, e1), dot(e1, e2), dot(e2, e2));
    let det = a * c - b * b;
    if det.abs() < 1e-12 {
        return corner.uv;
    }
    let (p, q) = (dot(d, e1), dot(d, e2));
    let (s, t) = ((c * p - b * q) / det, (a * q - b * p) / det);
    std::array::from_fn(|i| corner.uv[i] + (next.uv[i] - corner.uv[i]) * s as f32 + (previous.uv[i] - corner.uv[i]) * t as f32)
}

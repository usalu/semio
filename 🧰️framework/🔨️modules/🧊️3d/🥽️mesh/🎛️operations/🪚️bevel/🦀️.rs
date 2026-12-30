//! 🪚️ Edge bevel on open, closed, convex and concave meshes: every face corner at a bevelled vertex slides inside its own
//! face, each bevelled edge becomes a strip of `segments` faces along a rounded profile, and the corner holes are capped.

use super::polygon::{add, cross, dot, key, length, scale, sub, unit, Corner, EdgeKey, Point, Poly};
use super::{positive, MeshFault, MeshOperationResult, MeshSelection, MAXIMUM_FACES};
use semio_framework_3d_mesh_document::HalfedgeMesh;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// 🪚️ Bevel width and number of profile segments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BevelParams {
    pub amount: f32,
    pub segments: u32,
}

impl Default for BevelParams {
    fn default() -> Self {
        Self { amount: 0.05, segments: 1 }
    }
}

/// 📍️ One corner of a face at a bevelled vertex after sliding: one point, or two when neither edge is bevelled.
struct Slid {
    face: usize,
    corner: usize,
    before: usize,
    after: usize,
}

/// 🪚️ Bevels the selected edges.
pub fn bevel(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &BevelParams) -> MeshOperationResult {
    positive(params.amount)?;
    if params.segments == 0 || params.segments > 64 {
        return Err(MeshFault::InvalidParameter);
    }
    let amount = f64::from(params.amount);
    let segments = params.segments as usize;
    let mut poly = Poly::load(mesh);
    let adjacency = poly.edge_faces();
    let chosen: BTreeSet<EdgeKey> = poly.edges_of(selection)?.into_iter().filter(|edge| adjacency[edge].len() == 2).collect();
    if chosen.is_empty() {
        return Err(MeshFault::NeedInteriorEdge);
    }
    if chosen.len().saturating_mul(segments) > MAXIMUM_FACES {
        return Err(MeshFault::TooLarge);
    }
    let touched: BTreeSet<usize> = chosen.iter().flat_map(|&(a, b)| [a, b]).collect();
    let around = poly.vertex_faces();
    let normals: Vec<Point> = (0..poly.faces.len()).map(|f| poly.normal(f)).collect();
    let mut slides: BTreeMap<(usize, usize), Vec<f64>> = BTreeMap::new();
    let mut miters: BTreeMap<(usize, usize), Point> = BTreeMap::new();
    for &v in &touched {
        for &f in &around[v] {
            let face = &poly.faces[f];
            let n = face.len();
            let j = face.loop_of().position(|x| x == v).ok_or(MeshFault::NonManifold)?;
            let (p, q) = (face.vertex(j + n - 1), face.vertex(j + 1));
            let origin = poly.points[v];
            let inward = |from: usize, to: usize| unit(cross(normals[f], unit(sub(poly.points[to], poly.points[from]))));
            let (into_previous, into_next) = (inward(p, v), inward(v, q));
            match (chosen.contains(&key(p, v)), chosen.contains(&key(v, q))) {
                (true, true) => {
                    let sum = add(into_previous, into_next);
                    let along = 1.0 + dot(into_previous, into_next);
                    if along < 1e-3 {
                        return Err(MeshFault::Degenerate);
                    }
                    miters.insert((v, f), add(origin, scale(sum, amount / along)));
                }
                (true, false) => {
                    let sine = length(cross(unit(sub(poly.points[p], origin)), unit(sub(poly.points[q], origin))));
                    slides.entry((v, q)).or_default().push(amount / sine.max(0.2));
                }
                (false, true) => {
                    let sine = length(cross(unit(sub(poly.points[p], origin)), unit(sub(poly.points[q], origin))));
                    slides.entry((v, p)).or_default().push(amount / sine.max(0.2));
                }
                (false, false) => {
                    for other in [p, q] {
                        slides.entry((v, other)).or_default();
                    }
                }
            }
        }
    }
    let distances: BTreeMap<(usize, usize), f64> = slides.iter().map(|(&edge, wanted)| (edge, if wanted.is_empty() { amount } else { wanted.iter().sum::<f64>() / wanted.len() as f64 })).collect();
    for (&(v, other), &distance) in &distances {
        let span = length(sub(poly.points[other], poly.points[v]));
        let opposite = distances.get(&(other, v)).copied().unwrap_or(0.0);
        if distance + opposite >= span - 1e-6 {
            return Err(MeshFault::AmountTooLarge);
        }
    }
    let original = poly.points.clone();
    let slid_ids: BTreeMap<(usize, usize), usize> = distances
        .iter()
        .map(|(&(v, other), &distance)| {
            let direction = unit(sub(original[other], original[v]));
            ((v, other), poly.split_point(v, add(original[v], scale(direction, distance))))
        })
        .collect();
    let miter_ids: BTreeMap<(usize, usize), usize> = miters.iter().map(|(&(v, f), &point)| ((v, f), poly.split_point(v, point))).collect();
    let mut points_of: HashMap<usize, usize> = slid_ids.iter().map(|(&(v, _), &id)| (id, v)).collect();
    points_of.extend(miter_ids.iter().map(|(&(v, _), &id)| (id, v)));
    let mut slid: BTreeMap<(usize, usize), Slid> = BTreeMap::new();
    let mut inserts: BTreeMap<usize, Vec<(usize, Vec<Corner>)>> = BTreeMap::new();
    for &v in &touched {
        for &f in &around[v] {
            let face = &poly.faces[f];
            let n = face.len();
            let j = face.loop_of().position(|x| x == v).ok_or(MeshFault::NonManifold)?;
            let (p, q) = (face.vertex(j + n - 1), face.vertex(j + 1));
            let corner = &face.corners[j];
            let towards = |other: usize, id: usize| {
                let span = length(sub(original[other], original[v]));
                let neighbour = if other == p { &face.corners[(j + n - 1) % n] } else { &face.corners[(j + 1) % n] };
                let mut mixed = Poly::mix(corner, neighbour, (distances[&(v, other)] / span) as f32, id);
                mixed.edge = corner.edge;
                mixed
            };
            let corners = match (chosen.contains(&key(p, v)), chosen.contains(&key(v, q))) {
                (true, true) => {
                    let mut moved = corner.clone();
                    moved.vertex = miter_ids[&(v, f)];
                    vec![moved]
                }
                (true, false) => vec![towards(q, slid_ids[&(v, q)])],
                (false, true) => vec![towards(p, slid_ids[&(v, p)])],
                (false, false) => {
                    let mut first = towards(p, slid_ids[&(v, p)]);
                    first.edge = None;
                    vec![first, towards(q, slid_ids[&(v, q)])]
                }
            };
            slid.insert((v, f), Slid { face: f, corner: j, before: corners[0].vertex, after: corners[corners.len() - 1].vertex });
            inserts.entry(f).or_default().push((j, corners));
        }
    }
    let unslid = poly.faces.clone();
    for (f, mut changes) in inserts {
        let face = &unslid[f];
        for j in 0..face.len() {
            let (a, b) = (face.vertex(j), face.vertex(j + 1));
            let start = slid.get(&(a, f)).map_or(a, |corner| corner.after);
            let end = slid.get(&(b, f)).map_or(b, |corner| corner.before);
            if dot(sub(poly.points[end], poly.points[start]), sub(original[b], original[a])) <= 0.0 {
                return Err(MeshFault::AmountTooLarge);
            }
        }
        changes.sort_by(|a, b| b.0.cmp(&a.0));
        for (j, corners) in changes {
            poly.faces[f].corners.splice(j..=j, corners);
        }
        poly.faces[f].dirty = true;
    }
    let mut profiles: HashMap<(usize, usize, usize), Vec<usize>> = HashMap::new();
    let mut profile = |poly: &mut Poly, v: usize, from: usize, to: usize| -> Vec<usize> {
        if let Some(held) = profiles.get(&(v, from, to)) {
            return held.clone();
        }
        let (a, b, control) = (poly.points[from], poly.points[to], original[v]);
        let mut line = vec![from];
        for step in 1..segments {
            let t = step as f64 / segments as f64;
            let point = std::array::from_fn(|i| (1.0 - t) * (1.0 - t) * a[i] + 2.0 * t * (1.0 - t) * control[i] + t * t * b[i]);
            line.push(poly.split_point(v, point));
        }
        line.push(to);
        profiles.insert((v, from, to), line.clone());
        profiles.insert((v, to, from), line.iter().rev().copied().collect());
        line
    };
    let mut strips = Vec::new();
    for &(a, b) in &chosen {
        let pair = &adjacency[&(a, b)];
        let (first, j) = pair[0];
        let (second, _) = pair[1];
        let (from, to) = (unslid[first].vertex(j), unslid[first].vertex(j + 1));
        let next = |v: usize, f: usize, leaving: bool| {
            let entry = &slid[&(v, f)];
            if leaving {
                entry.after
            } else {
                entry.before
            }
        };
        let consistent = (0..unslid[second].len()).any(|k| unslid[second].vertex(k) == to && unslid[second].vertex(k + 1) == from);
        if !consistent {
            return Err(MeshFault::Degenerate);
        }
        let start = profile(&mut poly, from, next(from, first, true), next(from, second, false));
        let end = profile(&mut poly, to, next(to, first, false), next(to, second, true));
        let n = unslid[first].len();
        let (near, far) = (unslid[first].corners[j].clone(), unslid[first].corners[(j + 1) % n].clone());
        for step in 0..segments {
            let corner = |template: &Corner, vertex: usize| Corner { vertex, uv: template.uv, from: template.from.clone(), edge: None };
            let mut face = vec![corner(&far, end[step]), corner(&near, start[step]), corner(&near, start[step + 1]), corner(&far, end[step + 1])];
            if step == 0 {
                face[0].edge = near.edge;
            }
            strips.push((face, unslid[first].smooth, unslid[first].source));
        }
    }
    let strip_start = poly.faces.len();
    for (face, smooth, source) in strips {
        poly.push_face(face, smooth, source);
    }
    cap(&mut poly, &touched, &points_of, &profiles, &slid, strip_start)?;
    let selected: Vec<usize> = (strip_start..poly.faces.len()).collect();
    poly.collapse_repeats()?;
    let selected: Vec<usize> = selected.into_iter().filter(|&f| f < poly.faces.len()).collect();
    poly.finish_faces(selected)
}

/// 🧢️ Closes the hole left at every bevelled vertex: the unmatched directed edges between that vertex's new points are
/// walked backwards into one face.
fn cap(poly: &mut Poly, touched: &BTreeSet<usize>, points_of: &HashMap<usize, usize>, profiles: &HashMap<(usize, usize, usize), Vec<usize>>, slid: &BTreeMap<(usize, usize), Slid>, strip_start: usize) -> Result<(), MeshFault> {
    let mut owner: HashMap<usize, usize> = points_of.clone();
    for (&(v, _, _), line) in profiles {
        owner.extend(line.iter().map(|&id| (id, v)));
    }
    let mut directed: BTreeSet<(usize, usize)> = BTreeSet::new();
    for face in &poly.faces {
        for j in 0..face.len() {
            directed.insert((face.vertex(j), face.vertex(j + 1)));
        }
    }
    let mut open: BTreeMap<usize, BTreeMap<usize, usize>> = BTreeMap::new();
    for &(a, b) in &directed {
        if a != b && !directed.contains(&(b, a)) && owner.get(&a).is_some() && owner.get(&a) == owner.get(&b) {
            open.entry(owner[&a]).or_default().insert(b, a);
        }
    }
    let mut uv_index: HashMap<usize, ([f32; 2], Vec<(u32, f32)>)> = HashMap::new();
    for corner in poly.faces[..strip_start].iter().flat_map(|f| f.corners.iter()) {
        uv_index.entry(corner.vertex).or_insert_with(|| (corner.uv, corner.from.clone()));
    }
    for &v in touched {
        let Some(mut links) = open.remove(&v) else { continue };
        while !links.is_empty() {
            let targets: BTreeSet<usize> = links.values().copied().collect();
            let start = links.keys().copied().find(|id| !targets.contains(id)).or_else(|| links.keys().next().copied()).ok_or(MeshFault::Degenerate)?;
            let mut ring = vec![start];
            while let Some(next) = links.remove(ring.last().ok_or(MeshFault::Degenerate)?) {
                if next == start {
                    break;
                }
                ring.push(next);
            }
            if ring.len() < 3 {
                continue;
            }
            let template = slid.iter().find(|((vertex, _), _)| *vertex == v).map(|(_, s)| (s.face, s.corner, s.before)).ok_or(MeshFault::Degenerate)?;
            let (face, _, _) = template;
            let uv_of = |id: usize| uv_index.get(&id).cloned();
            let fallback = uv_of(template.2).unwrap_or(([0.0; 2], Vec::new()));
            let corners = ring
                .iter()
                .map(|&vertex| {
                    let (uv, from) = uv_of(vertex).unwrap_or_else(|| fallback.clone());
                    Corner { vertex, uv, from, edge: None }
                })
                .collect();
            let (smooth, source) = (poly.faces[face].smooth, poly.faces[face].source);
            poly.push_face(corners, smooth, source);
        }
    }
    Ok(())
}

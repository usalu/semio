//! 🔷️ Offsets of convex planar solids as intersections of moved half-spaces: a corner where four or
//! more faces stop meeting in one point gains edges, and edges and faces that run out disappear.
//! <https://en.wikipedia.org/wiki/Half-space_(geometry)>

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use semio_framework_3d_brep_construction::staged::Rung;

/// 📏️ Points closer than this are one corner.
const WELD: f64 = 1e-7;

impl Rung for ConvexPlanes {
    fn release(&mut self) -> bool {
        self.normals.release() || self.offsets.release() || self.corners.release() || self.edges.release() || self.neighbours.release()
    }
}

/// 🔷️ A convex solid with planar faces: face `i` bounds the half-space `normals[i] · x <= offsets[i]`.
pub(super) struct ConvexPlanes {
    normals: Vec<Vec3>,
    offsets: Vec<f64>,
    /// 📍️ Every corner with the faces meeting there.
    corners: Vec<(Pnt3, Vec<usize>)>,
    /// 📏️ Every edge as its two corners.
    edges: Vec<(usize, usize)>,
    /// 🤝️ Every pair of faces sharing an edge.
    neighbours: BTreeSet<(usize, usize)>,
    center: Pnt3,
    size: f64,
    /// 🕳️ Round faces that ran out and left only the planes.
    collapsed: usize,
}

/// 🧱️ A solid built from planar polygons, with the pairs of source faces that now share an edge.
pub(super) struct PlanarSolid {
    pub(super) solid: SolidId,
    neighbours: BTreeSet<(usize, usize)>,
    faces: usize,
}

impl ConvexPlanes {
    /// 🔎️ Reads `solid` when every face is a plane with one loop of straight edges, no two faces share a
    /// plane, and every corner lies behind every plane.
    pub(super) fn recognize(body: &Body, solid: SolidId) -> Option<Self> {
        let faces = body.solid_faces(solid);
        let scope: HashSet<FaceId> = faces.iter().copied().collect();
        let mut planes = Vec::with_capacity(faces.len());
        for &face in &faces {
            let data = body.faces.get(face)?;
            let Surface::Plane { frame } = body.surfaces.get(data.surface)? else { return None };
            if !data.inners.is_empty() {
                return None;
            }
            let normal = if data.flipped { -frame.z } else { frame.z };
            planes.push((normal, normal.dot(frame.origin.to_vec())));
        }
        let same = |a: &(Vec3, f64), b: &(Vec3, f64)| a.0.dot(b.0) > 1.0 - 1e-12 && (a.1 - b.1).abs() <= WELD;
        if planes.len() < 4 || planes.iter().enumerate().any(|(i, a)| planes[i + 1..].iter().any(|b| same(a, b))) {
            return None;
        }
        let index = |face: FaceId| faces.iter().position(|&other| other == face);
        let mut ids: Vec<VertexId> = Vec::new();
        let mut corners: Vec<(Pnt3, Vec<usize>)> = Vec::new();
        let mut edges = Vec::new();
        let mut neighbours = BTreeSet::new();
        let mut listed: Vec<EdgeId> = solid_edges(body, &scope).into_iter().collect();
        listed.sort_unstable();
        for edge in listed {
            let entity = body.edges.get(edge)?;
            if !matches!(body.curves3.get(entity.curve)?, Curve3::Line { .. }) {
                return None;
            }
            let adjacent: Vec<usize> = edge_unique_faces(body, &scope, edge).into_iter().filter_map(index).collect();
            let &[first, second] = adjacent.as_slice() else { return None };
            neighbours.insert((first.min(second), first.max(second)));
            let mut ends = [0; 2];
            for (end, vertex) in ends.iter_mut().zip([entity.v0, entity.v1]) {
                *end = match ids.iter().position(|&id| id == vertex) {
                    Some(found) => found,
                    None => {
                        ids.push(vertex);
                        corners.push((body.vertices.get(vertex)?.position, Vec::new()));
                        ids.len() - 1
                    }
                };
                for face in [first, second] {
                    if !corners[*end].1.contains(&face) {
                        corners[*end].1.push(face);
                    }
                }
            }
            edges.push((ends[0], ends[1]));
        }
        if corners.iter().any(|(point, _)| planes.iter().any(|&(normal, offset)| normal.dot(point.to_vec()) > offset + WELD)) {
            return None;
        }
        let sum = corners.iter().fold(Vec3::ZERO, |sum, (point, _)| sum + point.to_vec());
        let middle = sum * (1.0 / corners.len() as f64);
        let center = Pnt3::new(middle.x, middle.y, middle.z);
        let size = corners.iter().fold(1.0_f64, |size, (point, _)| size.max(point.distance(center)));
        let (normals, offsets) = planes.into_iter().unzip();
        Some(Self { normals, offsets, corners, edges, neighbours, center, size, collapsed: 0 })
    }

    /// 🕳️ Reads the planes of a convex solid whose every round face runs out at `distance`: rounded
    /// edges and corners of at most the inward distance, or holes of at most the outward one.
    pub(super) fn without_collapsed(body: &Body, solid: SolidId, distance: f64) -> Option<Self> {
        let faces = body.solid_faces(solid);
        let mut planes: Vec<(Vec3, f64)> = Vec::new();
        let mut collapsed = 0;
        for &face in &faces {
            let data = body.faces.get(face)?;
            let surface = body.surfaces.get(data.surface)?;
            match surface {
                Surface::Plane { frame } => {
                    let normal = if data.flipped { -frame.z } else { frame.z };
                    let offset = normal.dot(frame.origin.to_vec());
                    if !planes.iter().any(|&(n, d)| n.dot(normal) > 1.0 - 1e-12 && (d - offset).abs() <= WELD) {
                        planes.push((normal, offset));
                    }
                }
                Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => {
                    let rounded = outward_distance(surface, data.flipped, 1.0) > 0.0;
                    let left = radius + if rounded { distance } else { -distance };
                    if rounded != (distance < 0.0) || left > OFFSET_TOL || (!rounded && matches!(surface, Surface::Sphere { .. })) {
                        return None;
                    }
                    collapsed += 1;
                }
                _ => return None,
            }
        }
        if collapsed == 0 || planes.len() < 4 || (distance < 0.0 && has_sharp_edge(body, &faces)) {
            return None;
        }
        let scope: HashSet<FaceId> = faces.iter().copied().collect();
        let mut listed: Vec<VertexId> = solid_vertices(body, &solid_edges(body, &scope)).into_iter().collect();
        listed.sort_unstable();
        let points: Vec<Pnt3> = listed.iter().filter_map(|&vertex| body.vertices.get(vertex).map(|entity| entity.position)).collect();
        if points.iter().any(|point| planes.iter().any(|&(normal, offset)| normal.dot(point.to_vec()) > offset + WELD)) {
            return None;
        }
        let middle = points.iter().fold(Vec3::ZERO, |sum, point| sum + point.to_vec()) * (1.0 / points.len() as f64);
        let center = Pnt3::new(middle.x, middle.y, middle.z);
        let size = points.iter().fold(1.0_f64, |size, point| size.max(point.distance(center)));
        let (normals, offsets): (Vec<Vec3>, Vec<f64>) = planes.into_iter().unzip();
        let read = Self { normals, offsets, corners: Vec::new(), edges: Vec::new(), neighbours: BTreeSet::new(), center, size, collapsed };
        let still = vec![0.0; read.face_count()];
        let bounded = (0..read.face_count()).all(|face| read.polygon(face, &still).iter().all(|point| point.distance(center) <= 1e2 * size));
        bounded.then_some(read)
    }

    /// 🧮️ The number of faces.
    pub(super) fn face_count(&self) -> usize {
        self.normals.len()
    }

    /// ✅️ Whether moving face `i` by `moves[i]` keeps every corner and every edge, so that the faces
    /// can be rebuilt one by one.
    pub(super) fn survives(&self, moves: &[f64]) -> bool {
        let mut moved = Vec::with_capacity(self.corners.len());
        for (point, faces) in &self.corners {
            let constraints: Vec<(Vec3, f64)> = faces.iter().map(|&face| (self.normals[face], moves[face])).collect();
            let Some(delta) = solve_displacement(&constraints) else { return false };
            moved.push(*point + delta);
        }
        self.edges.iter().all(|&(a, b)| {
            let before = self.corners[b].0 - self.corners[a].0;
            (moved[b] - moved[a]).dot(before) > OFFSET_TOL * before.norm()
        })
    }

    /// ✂️ The polygon of face `face` after every face moved by `moves`, counterclockwise around its
    /// outward normal; empty when the face no longer bounds the solid.
    pub(super) fn polygon(&self, face: usize, moves: &[f64]) -> Vec<Pnt3> {
        let normal = self.normals[face];
        let offset = self.offsets[face] + moves[face];
        let origin = self.center + normal * (offset - normal.dot(self.center.to_vec()));
        let Some(frame) = Frame3::from_normal(origin, normal) else { return Vec::new() };
        let reach = 1e3 * (self.size + moves.iter().fold(0.0_f64, |most, step| most.max(step.abs())));
        let mut polygon: Vec<Pnt3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| origin + frame.x * (x * reach) + frame.y * (y * reach)).to_vec();
        for other in (0..self.face_count()).filter(|&other| other != face) {
            let height = |point: Pnt3| self.normals[other].dot(point.to_vec()) - self.offsets[other] - moves[other];
            let mut clipped = Vec::with_capacity(polygon.len() + 1);
            for (i, &current) in polygon.iter().enumerate() {
                let next = polygon[(i + 1) % polygon.len()];
                let (here, there) = (height(current), height(next));
                if here <= WELD {
                    clipped.push(current);
                }
                if (here > WELD && there < -WELD) || (here < -WELD && there > WELD) {
                    clipped.push(current + (next - current) * (here / (here - there)));
                }
            }
            polygon = clipped;
            if polygon.is_empty() {
                break;
            }
        }
        polygon
    }

    /// 🔧️ How the edges and faces of `built` differ from the ones read.
    pub(super) fn changes(&self, built: &PlanarSolid) -> Vec<OffsetAdjustment> {
        if self.collapsed > 0 {
            return vec![OffsetAdjustment::FacesRemoved { count: self.collapsed }];
        }
        let added = built.neighbours.difference(&self.neighbours).count();
        let removed = self.neighbours.difference(&built.neighbours).count();
        let gone = self.face_count() - built.faces;
        [(added, OffsetAdjustment::EdgesAdded { count: added }), (removed, OffsetAdjustment::EdgesRemoved { count: removed }), (gone, OffsetAdjustment::FacesRemoved { count: gone })]
            .into_iter()
            .filter_map(|(count, adjustment)| (count > 0).then_some(adjustment))
            .collect()
    }
}

/// 🧱️ The closed solid bounded by `polygons`, one per source face in order and counterclockwise around
/// the outward normal; `None` when they enclose no volume.
pub(super) fn planar_solid(body: &mut Body, polygons: &[Vec<Pnt3>], rec: &mut OpRecorder) -> Option<PlanarSolid> {
    let mut points: Vec<Pnt3> = Vec::new();
    let mut rings: Vec<(usize, Vec<usize>, Vec3)> = Vec::new();
    for (source, polygon) in polygons.iter().enumerate() {
        let mut ring: Vec<usize> = Vec::new();
        for &point in polygon {
            let found = points.iter().position(|other| other.distance(point) <= 10.0 * WELD).unwrap_or_else(|| {
                points.push(point);
                points.len() - 1
            });
            if ring.last() != Some(&found) {
                ring.push(found);
            }
        }
        while ring.len() > 1 && ring.first() == ring.last() {
            ring.pop();
        }
        if ring.len() < 3 {
            continue;
        }
        let area = (1..ring.len() - 1).fold(Vec3::ZERO, |sum, i| sum + (points[ring[i]] - points[ring[0]]).cross(points[ring[i + 1]] - points[ring[0]]));
        let Some(normal) = (area.norm() > WELD).then(|| area * (1.0 / area.norm())) else { continue };
        rings.push((source, ring, normal));
    }
    let mut uses: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (source, ring, _) in &rings {
        for (i, &from) in ring.iter().enumerate() {
            let to = ring[(i + 1) % ring.len()];
            uses.entry((from.min(to), from.max(to))).or_default().push(*source);
        }
    }
    if rings.len() < 4 || uses.values().any(|faces| faces.len() != 2) {
        return None;
    }
    let vertices: BTreeMap<usize, VertexId> = rings.iter().flat_map(|(_, ring, _)| ring.iter().copied()).collect::<BTreeSet<usize>>().into_iter().map(|i| (i, make_vertex(body, points[i], Tol::DEFAULT, rec))).collect();
    let mut edges: BTreeMap<(usize, usize), EdgeId> = BTreeMap::new();
    for &(a, b) in uses.keys() {
        edges.insert((a, b), line_edge(body, points[a], points[b], vertices[&a], vertices[&b], Tol::DEFAULT, rec));
    }
    let mut faces = Vec::with_capacity(rings.len());
    for (_, ring, normal) in &rings {
        let surface = Surface::Plane { frame: Frame3::from_normal(points[ring[0]], *normal)? };
        let surface_id = body.surfaces.insert(surface.clone());
        let mut members = Vec::with_capacity(ring.len());
        let mut geometry: HashMap<EdgeId, (Curve3, (f64, f64))> = HashMap::new();
        for (i, &from) in ring.iter().enumerate() {
            let to = ring[(i + 1) % ring.len()];
            let (a, b) = (from.min(to), from.max(to));
            let edge = edges[&(a, b)];
            members.push((edge, from == a));
            geometry.insert(edge, (Curve3::Line { origin: points[a], dir: points[b] - points[a] }, (0.0, 1.0)));
        }
        let face = attach_face(body, surface_id, &members, false, Tol::DEFAULT, rec);
        set_face_pcurves(body, face, &surface, &geometry, OFFSET_TOL);
        faces.push(face);
    }
    let neighbours = uses.values().map(|faces| (faces[0].min(faces[1]), faces[0].max(faces[1]))).collect();
    let count = faces.len();
    Some(PlanarSolid { solid: finish_solid(body, faces, rec), neighbours, faces: count })
}

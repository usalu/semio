//! 🕸️ View-independent edge adjacency of one mesh for creases, boundaries and silhouettes.

use std::collections::HashMap;

type Point = [f32; 3];
type Vector = [f64; 3];

const ANGLE_ROUNDING: f64 = 1e-12;

/// 👁️ Where a contour is seen from, in the space of the added positions and normals.
#[derive(Clone, Copy, Debug)]
pub enum View {
    /// 🧭️ Parallel projection: the vector that points from the surface towards the viewer.
    Direction(Vector),
    /// 📍️ Perspective projection: the eye position.
    Eye(Vector),
}

/// 🪶️ Which lines answer a silhouette query.
#[derive(Clone, Copy, Debug)]
pub enum Silhouettes<'a> {
    /// 📐️ Mesh edges whose faces fold onto the same side.
    Edges { facing: &'a [f64] },
    /// 🌊️ Zero crossings of the interpolated vertex normals, with mesh edges where a face has no normals or an edge is hard.
    Interpolated { facing: &'a [f64], view: View },
}

#[derive(Clone, Copy)]
struct Face {
    corners: [u32; 3],
    normal: Vector,
    normals: Option<[Point; 3]>,
}

/// 🧱️ Collects triangles; every call does a constant amount of work apart from table growth.
#[derive(Default)]
pub struct MeshTopologyBuilder {
    welded: HashMap<[u32; 3], u32>,
    lookup: HashMap<[u32; 2], u32>,
    positions: Vec<Point>,
    faces: Vec<Face>,
    edges: Vec<[u32; 2]>,
    incidences: Vec<[u32; 2]>,
    start: Vec<u32>,
    cursor: Vec<u32>,
    incident: Vec<u32>,
    counted: usize,
    summed: usize,
    filled: usize,
}

impl MeshTopologyBuilder {
    /// 📦️ Reserves the tables for a mesh of known size so that no call has to grow them.
    pub fn with_capacity(triangles: usize) -> Self {
        Self {
            welded: HashMap::with_capacity(triangles),
            lookup: HashMap::with_capacity(triangles.saturating_mul(2)),
            positions: Vec::with_capacity(triangles),
            faces: Vec::with_capacity(triangles),
            edges: Vec::with_capacity(triangles.saturating_mul(2)),
            incidences: Vec::with_capacity(triangles.saturating_mul(3)),
            ..Self::default()
        }
    }

    /// 🔺️ Adds one triangle with optional vertex normals and returns its face index; a degenerate triangle keeps its index and joins no edge.
    pub fn add(&mut self, points: [Point; 3], normals: Option<[Point; 3]>) -> u32 {
        let face = self.faces.len() as u32;
        let corners = points.map(|point| {
            let point = point.map(|value| if value == 0.0 { 0.0 } else { value });
            *self.welded.entry(point.map(f32::to_bits)).or_insert_with(|| {
                self.positions.push(point);
                self.positions.len() as u32 - 1
            })
        });
        let [a, b, c] = corners.map(|corner| self.positions[corner as usize].map(f64::from));
        let u: Vector = std::array::from_fn(|axis| b[axis] - a[axis]);
        let v: Vector = std::array::from_fn(|axis| c[axis] - a[axis]);
        let normal = unit([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]);
        self.faces.push(Face { corners, normal: normal.unwrap_or_default(), normals });
        if normal.is_some() {
            for side in 0..3 {
                let [from, to] = [corners[side], corners[(side + 1) % 3]];
                let forward = precedes(self.positions[from as usize], self.positions[to as usize]);
                let ends = if forward { [from, to] } else { [to, from] };
                let edge = *self.lookup.entry(ends).or_insert_with(|| {
                    self.edges.push(ends);
                    self.edges.len() as u32 - 1
                });
                self.incidences.push([edge, face * 2 + u32::from(forward)]);
            }
        }
        face
    }

    /// ⏳️ Builds the flat adjacency in at most `budget` units and hands out the topology once complete.
    pub fn step(&mut self, budget: usize) -> Option<MeshTopology> {
        let mut budget = budget.max(1);
        if self.start.is_empty() {
            self.start = vec![0; self.edges.len() + 1];
        }
        while budget > 0 && self.counted < self.incidences.len() {
            self.start[self.incidences[self.counted][0] as usize + 1] += 1;
            self.counted += 1;
            budget -= 1;
        }
        while budget > 0 && self.summed < self.edges.len() {
            self.cursor.push(self.start[self.summed]);
            self.start[self.summed + 1] += self.start[self.summed];
            self.summed += 1;
            budget -= 1;
        }
        if self.incident.is_empty() {
            self.incident = vec![0; self.incidences.len()];
        }
        while budget > 0 && self.filled < self.incidences.len() {
            let [edge, entry] = self.incidences[self.filled];
            self.incident[self.cursor[edge as usize] as usize] = entry;
            self.cursor[edge as usize] += 1;
            self.filled += 1;
            budget -= 1;
        }
        if budget == 0 {
            return None;
        }
        let built = std::mem::take(self);
        Some(MeshTopology { positions: built.positions, faces: built.faces, edges: built.edges, start: built.start, incident: built.incident })
    }
}

/// 🕸️ Unique edges of a mesh welded by exact position, each with its faces in flat arrays.
pub struct MeshTopology {
    positions: Vec<Point>,
    faces: Vec<Face>,
    edges: Vec<[u32; 2]>,
    start: Vec<u32>,
    incident: Vec<u32>,
}

impl MeshTopology {
    pub fn faces(&self) -> usize {
        self.faces.len()
    }

    pub fn edges(&self) -> usize {
        self.edges.len()
    }

    /// 📍️ The welded end points of an edge, the lexicographically smaller one first.
    pub fn points(&self, edge: usize) -> [Point; 2] {
        self.edges[edge].map(|vertex| self.positions[vertex as usize])
    }

    /// 👥️ The faces that share an edge.
    pub fn edge_faces(&self, edge: usize) -> impl ExactSizeIterator<Item = u32> + '_ {
        self.entries(edge).iter().map(|entry| entry / 2)
    }

    /// 🧭️ The unit normal of a face by winding, zero for a degenerate one.
    pub fn normal(&self, face: usize) -> Vector {
        self.faces[face].normal
    }

    fn entries(&self, edge: usize) -> &[u32] {
        &self.incident[self.start[edge] as usize..self.start[edge + 1] as usize]
    }

    pub fn is_boundary(&self, edge: usize) -> bool {
        self.entries(edge).len() == 1
    }

    /// ⛰️ Whether two faces of an edge meet at more than `angle` degrees, independent of their winding.
    pub fn is_crease(&self, edge: usize, angle: f64) -> bool {
        let entries = self.entries(edge);
        if entries.len() < 2 || angle >= 180.0 {
            return false;
        }
        if entries.len() as f64 * (180.0 - angle) > 360.0 {
            return true;
        }
        let limit = angle.max(0.0).to_radians().cos() - ANGLE_ROUNDING;
        entries.iter().enumerate().any(|(index, a)| {
            entries[index + 1..].iter().any(|b| {
                let orientation = if a % 2 == b % 2 { -1.0 } else { 1.0 };
                orientation * dot(self.faces[(a / 2) as usize].normal, self.faces[(b / 2) as usize].normal) < limit
            })
        })
    }

    /// 🪶️ Whether two faces of an edge project onto the same side of it; `facing` holds one signed screen area or view dot product per face, not finite for a face that is not seen at all.
    pub fn is_silhouette(&self, edge: usize, facing: &[f64]) -> bool {
        let mut seen = [false; 2];
        self.entries(edge).iter().any(|entry| {
            let Some(value) = facing.get((entry / 2) as usize).filter(|value| value.is_finite()) else { return false };
            let side = usize::from((*value > 0.0) != (entry % 2 == 1));
            std::mem::replace(&mut seen[side], true)
        })
    }

    /// 🔪️ Whether the faces of an edge disagree about a vertex normal or lack one.
    pub fn is_hard(&self, edge: usize) -> bool {
        let ends = self.edges[edge];
        let normals = |entry: u32| {
            let face = &self.faces[(entry / 2) as usize];
            let normals = face.normals?;
            Some(ends.map(|end| normals[face.corners.iter().position(|corner| *corner == end).expect("edge end of its own face")]))
        };
        let mut entries = self.entries(edge).iter().map(|entry| normals(*entry));
        let Some(Some(first)) = entries.next() else { return true };
        entries.any(|other| other != Some(first))
    }

    /// 🌊️ The segment of a face on which the interpolated vertex normal is perpendicular to the view; faces that share both normals of an edge share the crossing bit for bit.
    pub fn contour(&self, face: usize, view: View) -> Option<[Point; 2]> {
        let face = &self.faces[face];
        let normals = face.normals?;
        if face.normal == [0.0; 3] {
            return None;
        }
        let points = face.corners.map(|corner| self.positions[corner as usize]);
        let values: [f64; 3] = std::array::from_fn(|corner| {
            let towards = match view {
                View::Direction(direction) => direction,
                View::Eye(eye) => std::array::from_fn(|axis| eye[axis] - f64::from(points[corner][axis])),
            };
            dot(normals[corner].map(f64::from), towards)
        });
        let mut crossings = [None; 2];
        let mut found = 0;
        for side in 0..3 {
            let next = (side + 1) % 3;
            if (values[side] > 0.0) == (values[next] > 0.0) {
                continue;
            }
            let [from, to] = if precedes(points[side], points[next]) { [side, next] } else { [next, side] };
            let at = values[from] / (values[from] - values[to]);
            crossings[found.min(1)] = Some(std::array::from_fn(|axis| (f64::from(points[from][axis]) + at * (f64::from(points[to][axis]) - f64::from(points[from][axis]))) as f32));
            found += 1;
        }
        match crossings {
            [Some(a), Some(b)] if a != b => Some([a, b]),
            _ => None,
        }
    }

    pub fn boundaries(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.edges()).filter(|edge| self.is_boundary(*edge))
    }

    pub fn creases(&self, angle: f64) -> impl Iterator<Item = usize> + '_ {
        (0..self.edges()).filter(move |edge| self.is_crease(*edge, angle))
    }

    /// 🪶️ Silhouette segments, linear in faces and edges.
    pub fn silhouettes<'a>(&'a self, mode: Silhouettes<'a>) -> impl Iterator<Item = [Point; 2]> + 'a {
        let (facing, view) = match mode {
            Silhouettes::Edges { facing } => (facing, None),
            Silhouettes::Interpolated { facing, view } => (facing, Some(view)),
        };
        let contours = view.into_iter().flat_map(move |view| (0..self.faces()).filter_map(move |face| self.contour(face, view)));
        let edges = (0..self.edges()).filter(move |edge| (view.is_none() || self.is_hard(*edge)) && self.is_silhouette(*edge, facing)).map(|edge| self.points(edge));
        contours.chain(edges)
    }
}

fn precedes(a: Point, b: Point) -> bool {
    a.partial_cmp(&b) == Some(std::cmp::Ordering::Less)
}

fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(value: Vector) -> Option<Vector> {
    let length = dot(value, value).sqrt();
    (length.is_finite() && length > 0.0).then(|| value.map(|part| part / length))
}

#[cfg(test)]
#[path = "../🧪️tests/🕸️topology/🦀️.rs"]
mod tests;

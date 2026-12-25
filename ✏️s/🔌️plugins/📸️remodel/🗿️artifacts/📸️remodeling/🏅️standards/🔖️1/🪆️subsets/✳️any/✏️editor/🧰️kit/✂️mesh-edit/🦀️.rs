//! ✂️ Pure, resumable editing operations on a finished textured triangle mesh. Topology is welded by exact position while
//! every corner keeps its own vertex (its texture coordinate and colour), so chart seams stay closed and keep their UVs.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

const SCALE: usize = 1_000;
const UNSET: u32 = u32::MAX;

/// 🩶️ Vertex colour of the faces that close a hole.
pub const NEUTRAL_COLOR: [f32; 3] = [128.0 / 255.0; 3];

/// 🧊️ A triangle mesh with optional per-vertex normals, texture coordinates and colours (each empty or one per position).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditableMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 3]>,
    pub indices: Vec<[u32; 3]>,
}

/// 🛠️ One editing operation.
#[derive(Clone, Debug, PartialEq)]
pub enum MeshEditOperation {
    /// 📉️ Quadric half-edge collapse down to the target; stops earlier when no collapse keeps the surface, its seams and UVs valid.
    Simplify { target_triangles: usize },
    /// 🧽️ Taubin smoothing: `iterations` pairs of a shrinking (`lambda` > 0) and an inflating (`mu` < -`lambda`) pass.
    Smooth { iterations: usize, lambda: f32, mu: f32 },
    /// 🕳️ Closes every boundary loop of at most `max_rim_vertices` vertices.
    FillHoles { max_rim_vertices: usize },
    /// 🧹️ Drops connected components with fewer than `min_triangles` triangles.
    RemoveSmallComponents { min_triangles: usize },
    /// 🏔️ Keeps the component with the most triangles (the first one on a tie).
    KeepLargestComponent,
    /// 🗑️ Deletes the triangles with these indices into the input.
    DeleteTriangles { triangles: Vec<u32> },
    /// 🔲️ Deletes the triangles whose centroid lies outside the box of `half` edges turned by the `xyzw` `rotation` about `center`.
    Crop { center: [f64; 3], rotation: [f64; 4], half: [f64; 3] },
    /// 🔃️ Reverses every winding and normal.
    FlipNormals,
}

/// 🗺️ What a mesh edit run does: an operation that reads the stored mesh alone, or the deletion of faces of its displayed
/// copy, resolved to stored triangles once the mesh is read.
#[derive(Clone, Debug, PartialEq)]
pub enum MeshEditPlan {
    Operation(MeshEditOperation),
    DeleteFaces { mesh: String, faces: Vec<u32> },
}

impl From<MeshEditOperation> for MeshEditPlan {
    fn from(operation: MeshEditOperation) -> Self {
        Self::Operation(operation)
    }
}

/// 🚫️ Why a mesh or an operation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshEditError {
    AttributeLength,
    IndexOutOfRange,
    NonFinite,
    SelectionOutOfRange,
    InvalidParameter,
}

impl std::fmt::Display for MeshEditError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::AttributeLength => "mesh-edit.attribute-length",
            Self::IndexOutOfRange => "mesh-edit.index-out-of-range",
            Self::NonFinite => "mesh-edit.non-finite",
            Self::SelectionOutOfRange => "mesh-edit.selection-out-of-range",
            Self::InvalidParameter => "mesh-edit.invalid-parameter",
        })
    }
}

impl std::error::Error for MeshEditError {}

/// 🧾️ What an edit changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditReport {
    pub triangles_before: usize,
    pub triangles_after: usize,
    pub vertices_before: usize,
    pub vertices_after: usize,
    pub holes_filled: usize,
    pub holes_skipped: usize,
    pub components_removed: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Weld,
    Faces,
    Select,
    Flip,
    Union,
    Count,
    Mark,
    Adjacency,
    Relax,
    Edges,
    Planes,
    Queue,
    Collapse,
    Rim,
    Trace,
    Fill,
    Normals,
    Emit,
    Done,
}

fn route(operation: &MeshEditOperation) -> &'static [Phase] {
    use Phase::*;
    match operation {
        MeshEditOperation::Simplify { .. } => &[Weld, Faces, Edges, Planes, Queue, Normals, Emit],
        MeshEditOperation::Smooth { .. } => &[Weld, Faces, Adjacency, Relax, Normals, Emit],
        MeshEditOperation::FillHoles { .. } => &[Weld, Faces, Edges, Rim, Trace, Fill, Normals, Emit],
        MeshEditOperation::RemoveSmallComponents { .. } | MeshEditOperation::KeepLargestComponent => &[Weld, Faces, Union, Count, Mark, Emit],
        MeshEditOperation::DeleteTriangles { .. } | MeshEditOperation::Crop { .. } => &[Weld, Faces, Select, Emit],
        MeshEditOperation::FlipNormals => &[Weld, Faces, Flip, Emit],
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], factor: f64) -> [f64; 3] {
    [a[0] * factor, a[1] * factor, a[2] * factor]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn face_normal([a, b, c]: [[f64; 3]; 3]) -> [f64; 3] {
    cross(sub(b, a), sub(c, a))
}

fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let length = dot(a, a).sqrt();
    (length > 0.0).then(|| scale(a, 1.0 / length))
}

fn sorted(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

fn share(done: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        done.min(total).saturating_mul(SCALE - 1) / total
    }
}

fn root(parent: &mut [u32], mut point: u32) -> u32 {
    while parent[point as usize] != point {
        parent[point as usize] = parent[parent[point as usize] as usize];
        point = parent[point as usize];
    }
    point
}

/// 📐️ Symmetric 4×4 error quadric of a set of planes, upper triangle row by row.
/// <https://www.cs.cmu.edu/~garland/Papers/quadrics.pdf>
#[derive(Clone, Copy, Default)]
struct Quadric([f64; 10]);

impl Quadric {
    fn plane(normal: [f64; 3], through: [f64; 3], weight: f64) -> Self {
        let [a, b, c] = normal;
        let d = -dot(normal, through);
        Self([a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].map(|value| value * weight))
    }

    fn add(&mut self, other: &Self) {
        self.0.iter_mut().zip(other.0).for_each(|(value, more)| *value += more);
    }

    fn error(&self, [x, y, z]: [f64; 3]) -> f64 {
        let [aa, ab, ac, ad, bb, bc, bd, cc, cd, dd] = self.0;
        (aa * x * x + bb * y * y + cc * z * z + 2.0 * (ab * x * y + ac * x * z + bc * y * z + ad * x + bd * y + cd * z) + dd).max(0.0)
    }
}

#[derive(Clone, Copy, Default)]
struct EdgeUse {
    faces: u32,
    face: u32,
    corner: usize,
    wedges: [u32; 2],
    seam: bool,
}

#[derive(Default)]
struct Collapser {
    vertex_faces: Vec<Vec<u32>>,
    quadrics: Vec<Quadric>,
    versions: Vec<u32>,
    rim: Vec<bool>,
    locked: Vec<bool>,
    queue: BTreeSet<(u64, u32, u32, u32, u32)>,
    start: usize,
    live: usize,
    collapsed: usize,
}

#[derive(Default)]
struct Holes {
    last: Option<(u32, u32)>,
    outgoing: BTreeMap<u32, Vec<(u32, u32)>>,
    path: Vec<(u32, u32)>,
    on_path: BTreeMap<u32, usize>,
    at: Option<u32>,
    loops: Vec<Vec<(u32, u32)>>,
    ring: Vec<(u32, u32)>,
    normal: [f64; 3],
    ear: usize,
    misses: usize,
}

#[derive(Default)]
struct Components {
    parent: Vec<u32>,
    sizes: Vec<usize>,
    first: Vec<usize>,
    largest: Option<u32>,
    gone: BTreeSet<u32>,
}

/// 🪛️ One resumable edit: call [`MeshEdit::step`] until it returns `true`, then [`MeshEdit::finish`]; drop it to cancel.
pub struct MeshEdit {
    operation: MeshEditOperation,
    mesh: EditableMesh,
    points: Vec<[f64; 3]>,
    point_of: Vec<u32>,
    removed: Vec<bool>,
    welded: BTreeMap<[u32; 3], u32>,
    twins: BTreeMap<(u32, [u32; 5]), u32>,
    canonical: Vec<u32>,
    edges: BTreeMap<(u32, u32), EdgeUse>,
    collapser: Collapser,
    neighbors: Vec<BTreeSet<u32>>,
    relaxed: Vec<[f64; 3]>,
    pass: usize,
    holes: Holes,
    components: Components,
    normals: Vec<[f64; 3]>,
    remap: Vec<u32>,
    output: EditableMesh,
    report: EditReport,
    phase: Phase,
    stage: usize,
    cursor: usize,
}

impl MeshEdit {
    /// 🚦️ Admits the mesh and the operation.
    pub fn new(mesh: EditableMesh, operation: MeshEditOperation) -> Result<Self, MeshEditError> {
        let vertices = mesh.positions.len();
        let fits = |length: usize| length == 0 || length == vertices;
        if !(fits(mesh.normals.len()) && fits(mesh.uvs.len()) && fits(mesh.colors.len())) {
            return Err(MeshEditError::AttributeLength);
        }
        if vertices >= UNSET as usize || mesh.indices.iter().flatten().any(|&index| index as usize >= vertices) {
            return Err(MeshEditError::IndexOutOfRange);
        }
        let finite = mesh.positions.iter().chain(&mesh.normals).chain(&mesh.colors).flatten().chain(mesh.uvs.iter().flatten()).all(|value| value.is_finite());
        if !finite {
            return Err(MeshEditError::NonFinite);
        }
        match &operation {
            MeshEditOperation::Smooth { lambda, mu, .. } if !(lambda.is_finite() && mu.is_finite()) => return Err(MeshEditError::InvalidParameter),
            MeshEditOperation::DeleteTriangles { triangles } if triangles.iter().any(|&triangle| triangle as usize >= mesh.indices.len()) => return Err(MeshEditError::SelectionOutOfRange),
            _ => {}
        }
        let report = EditReport { triangles_before: mesh.indices.len(), vertices_before: vertices, ..EditReport::default() };
        let removed = vec![false; mesh.indices.len()];
        Ok(Self {
            phase: route(&operation)[0],
            operation,
            mesh,
            points: Vec::new(),
            point_of: Vec::new(),
            removed,
            welded: BTreeMap::new(),
            twins: BTreeMap::new(),
            canonical: Vec::new(),
            edges: BTreeMap::new(),
            collapser: Collapser::default(),
            neighbors: Vec::new(),
            relaxed: Vec::new(),
            pass: 0,
            holes: Holes::default(),
            components: Components::default(),
            normals: Vec::new(),
            remap: Vec::new(),
            output: EditableMesh::default(),
            report,
            stage: 0,
            cursor: 0,
        })
    }

    /// ⏭️ Processes at most `max_items` (at least one) vertices, faces, edges or candidates; `true` once done.
    pub fn step(&mut self, max_items: usize) -> bool {
        for _ in 0..max_items.max(1) {
            if self.phase == Phase::Done {
                break;
            }
            self.advance();
        }
        self.phase == Phase::Done
    }

    /// 📊️ Monotone `(done, total)`; equal exactly when the edit is done.
    pub fn progress(&self) -> (usize, usize) {
        let total = route(&self.operation).len() * SCALE;
        let faces = self.mesh.indices.len();
        let within = match self.phase {
            Phase::Done => return (total, total),
            Phase::Weld => share(self.cursor, self.mesh.positions.len()),
            Phase::Select => match &self.operation {
                MeshEditOperation::DeleteTriangles { triangles } => share(self.cursor, triangles.len()),
                _ => 0,
            },
            Phase::Queue | Phase::Collapse => match self.operation {
                MeshEditOperation::Simplify { target_triangles } => share(self.collapser.start.saturating_sub(self.collapser.live), self.collapser.start.saturating_sub(target_triangles)),
                _ => 0,
            },
            Phase::Relax => match self.operation {
                MeshEditOperation::Smooth { iterations, .. } => share(self.pass.saturating_mul(self.points.len()).saturating_add(self.cursor), iterations.saturating_mul(2).saturating_mul(self.points.len())),
                _ => 0,
            },
            Phase::Fill => share(self.cursor, self.holes.loops.len()),
            Phase::Planes | Phase::Rim | Phase::Trace => 0,
            _ => share(self.cursor, faces),
        };
        (self.stage * SCALE + within, total)
    }

    /// 🏁️ Completes any remaining work and hands out the edited mesh.
    pub fn finish(mut self) -> (EditableMesh, EditReport) {
        while !self.step(usize::MAX) {}
        self.report.triangles_after = self.output.indices.len();
        self.report.vertices_after = self.output.positions.len();
        (self.output, self.report)
    }

    fn next_stage(&mut self) {
        self.stage += 1;
        self.phase = route(&self.operation).get(self.stage).copied().unwrap_or(Phase::Done);
        self.cursor = 0;
    }

    fn corners(&self, face: usize) -> [u32; 3] {
        self.mesh.indices[face].map(|wedge| self.point_of[wedge as usize])
    }

    fn positions_of(&self, points: [u32; 3]) -> [[f64; 3]; 3] {
        points.map(|point| self.points[point as usize])
    }

    fn advance(&mut self) {
        match self.phase {
            Phase::Weld => self.weld(),
            Phase::Faces => self.load_face(),
            Phase::Select => self.select(),
            Phase::Flip => self.flip(),
            Phase::Union => self.union(),
            Phase::Count => self.count(),
            Phase::Mark => self.mark(),
            Phase::Adjacency => self.adjacency(),
            Phase::Relax => self.relax(),
            Phase::Edges => self.collect_edge(),
            Phase::Planes => self.plane(),
            Phase::Queue => self.queue(),
            Phase::Collapse => self.collapse_next(),
            Phase::Rim => self.rim(),
            Phase::Trace => self.trace(),
            Phase::Fill => self.fill(),
            Phase::Normals => self.accumulate_normal(),
            Phase::Emit => self.emit(),
            Phase::Done => {}
        }
    }

    fn weld(&mut self) {
        let Some(&position) = self.mesh.positions.get(self.cursor) else {
            self.welded.clear();
            self.twins.clear();
            return self.next_stage();
        };
        let position = position.map(|value| value + 0.0);
        let next = self.points.len() as u32;
        let point = *self.welded.entry(position.map(f32::to_bits)).or_insert(next);
        if point == next {
            self.points.push(position.map(f64::from));
        }
        self.point_of.push(point);
        if matches!(self.operation, MeshEditOperation::Simplify { .. }) {
            let uv = self.mesh.uvs.get(self.cursor).copied().unwrap_or_default();
            let color = self.mesh.colors.get(self.cursor).copied().unwrap_or_default();
            let key = [uv[0], uv[1], color[0], color[1], color[2]].map(|value| (value + 0.0).to_bits());
            let twin = *self.twins.entry((point, key)).or_insert(self.cursor as u32);
            self.canonical.push(twin);
        }
        self.cursor += 1;
    }

    fn load_face(&mut self) {
        if self.canonical.is_empty() || self.cursor >= self.mesh.indices.len() {
            return self.next_stage();
        }
        let face = self.mesh.indices[self.cursor];
        self.mesh.indices[self.cursor] = face.map(|wedge| self.canonical[wedge as usize]);
        self.cursor += 1;
    }

    fn select(&mut self) {
        match &self.operation {
            MeshEditOperation::DeleteTriangles { triangles } => {
                let Some(&triangle) = triangles.get(self.cursor) else { return self.next_stage() };
                self.removed[triangle as usize] = true;
            }
            &MeshEditOperation::Crop { center, rotation, half } => {
                let Some(face) = self.mesh.indices.get(self.cursor) else { return self.next_stage() };
                let sum = face.map(|wedge| self.mesh.positions[wedge as usize]).iter().fold([0.0; 3], |sum, position| add(sum, position.map(f64::from)));
                self.removed[self.cursor] = !crate::editor::remodeling::alignment::inside_box(center, rotation, half, scale(sum, 1.0 / 3.0));
            }
            _ => return self.next_stage(),
        }
        self.cursor += 1;
    }

    fn flip(&mut self) {
        let Some(face) = self.mesh.indices.get_mut(self.cursor) else { return self.next_stage() };
        face.swap(1, 2);
        self.cursor += 1;
    }

    fn union(&mut self) {
        if self.cursor == 0 {
            self.components.parent = (0..self.points.len() as u32).collect();
        }
        if self.cursor >= self.mesh.indices.len() {
            return self.next_stage();
        }
        let [a, b, c] = self.corners(self.cursor);
        for other in [b, c] {
            let (from, to) = (root(&mut self.components.parent, a), root(&mut self.components.parent, other));
            self.components.parent[from.max(to) as usize] = from.min(to);
        }
        self.cursor += 1;
    }

    fn count(&mut self) {
        if self.cursor == 0 {
            self.components.sizes = vec![0; self.points.len()];
            self.components.first = vec![0; self.points.len()];
        }
        if self.cursor >= self.mesh.indices.len() {
            return self.next_stage();
        }
        let point = self.corners(self.cursor)[0];
        let component = root(&mut self.components.parent, point);
        let slot = component as usize;
        if self.components.sizes[slot] == 0 {
            self.components.first[slot] = self.cursor;
        }
        self.components.sizes[slot] += 1;
        let size = self.components.sizes[slot];
        let larger = self.components.largest.is_none_or(|best| size > self.components.sizes[best as usize] || size == self.components.sizes[best as usize] && self.components.first[slot] < self.components.first[best as usize]);
        if larger {
            self.components.largest = Some(component);
        }
        self.cursor += 1;
    }

    fn mark(&mut self) {
        if self.cursor >= self.mesh.indices.len() {
            return self.next_stage();
        }
        let point = self.corners(self.cursor)[0];
        let component = root(&mut self.components.parent, point);
        let dropped = match self.operation {
            MeshEditOperation::RemoveSmallComponents { min_triangles } => self.components.sizes[component as usize] < min_triangles,
            _ => self.components.largest != Some(component),
        };
        if dropped {
            self.removed[self.cursor] = true;
            if self.components.gone.insert(component) {
                self.report.components_removed += 1;
            }
        }
        self.cursor += 1;
    }

    fn adjacency(&mut self) {
        if self.cursor == 0 {
            self.neighbors = vec![BTreeSet::new(); self.points.len()];
        }
        if self.cursor >= self.mesh.indices.len() {
            return self.next_stage();
        }
        let corners = self.corners(self.cursor);
        for corner in 0..3 {
            let (a, b) = (corners[corner], corners[(corner + 1) % 3]);
            if a != b {
                self.neighbors[a as usize].insert(b);
                self.neighbors[b as usize].insert(a);
            }
        }
        self.cursor += 1;
    }

    fn relax(&mut self) {
        let MeshEditOperation::Smooth { iterations, lambda, mu } = self.operation else { return self.next_stage() };
        if self.pass >= iterations.saturating_mul(2) || self.points.is_empty() {
            return self.next_stage();
        }
        if self.cursor == self.points.len() {
            std::mem::swap(&mut self.points, &mut self.relaxed);
            self.relaxed.clear();
            self.pass += 1;
            self.cursor = 0;
            return;
        }
        let position = self.points[self.cursor];
        let around = &self.neighbors[self.cursor];
        let moved = if around.is_empty() {
            position
        } else {
            let sum = around.iter().fold([0.0; 3], |sum, &other| add(sum, self.points[other as usize]));
            let factor = f64::from(if self.pass.is_multiple_of(2) { lambda } else { mu });
            add(position, scale(sub(scale(sum, 1.0 / around.len() as f64), position), factor))
        };
        self.relaxed.push(moved);
        self.cursor += 1;
    }

    fn collect_edge(&mut self) {
        let simplifying = matches!(self.operation, MeshEditOperation::Simplify { .. });
        if self.cursor == 0 && simplifying {
            let points = self.points.len();
            self.collapser.vertex_faces = vec![Vec::new(); points];
            self.collapser.quadrics = vec![Quadric::default(); points];
            self.collapser.versions = vec![0; points];
            self.collapser.rim = vec![false; points];
            self.collapser.locked = vec![false; points];
        }
        if self.cursor >= self.mesh.indices.len() {
            return self.next_stage();
        }
        let face = self.cursor;
        let wedges = self.mesh.indices[face];
        let corners = self.corners(face);
        self.cursor += 1;
        if corners[0] == corners[1] || corners[1] == corners[2] || corners[2] == corners[0] {
            if simplifying {
                self.removed[face] = true;
            }
            return;
        }
        for corner in 0..3 {
            let next = (corner + 1) % 3;
            let (a, b) = (corners[corner], corners[next]);
            let ordered = if a < b { [wedges[corner], wedges[next]] } else { [wedges[next], wedges[corner]] };
            self.edges
                .entry(sorted(a, b))
                .and_modify(|used| {
                    used.faces += 1;
                    used.seam |= used.wedges != ordered;
                })
                .or_insert(EdgeUse { faces: 1, face: face as u32, corner, wedges: ordered, seam: false });
        }
        if simplifying {
            let positions = self.positions_of(corners);
            let normal = face_normal(positions);
            if let Some(direction) = unit(normal) {
                let quadric = Quadric::plane(direction, positions[0], dot(normal, normal).sqrt());
                corners.iter().for_each(|&point| self.collapser.quadrics[point as usize].add(&quadric));
            }
            corners.iter().for_each(|&point| self.collapser.vertex_faces[point as usize].push(face as u32));
            self.collapser.live += 1;
            self.collapser.start += 1;
        }
    }

    fn plane(&mut self) {
        let Some(((a, b), used)) = self.edges.pop_first() else { return self.next_stage() };
        if used.faces == 2 && !used.seam {
            return;
        }
        let (from, to) = (self.points[a as usize], self.points[b as usize]);
        let along = sub(to, from);
        let normal = face_normal(self.positions_of(self.corners(used.face as usize)));
        if let Some(across) = unit(cross(along, normal)) {
            let quadric = Quadric::plane(across, from, 10.0 * dot(along, along));
            self.collapser.quadrics[a as usize].add(&quadric);
            self.collapser.quadrics[b as usize].add(&quadric);
        }
        for point in [a as usize, b as usize] {
            self.collapser.rim[point] |= used.faces == 1;
            self.collapser.locked[point] |= used.faces > 2;
        }
    }

    fn enqueue(&mut self, gone: u32, kept: u32) {
        if self.collapser.locked[gone as usize] {
            return;
        }
        let mut quadric = self.collapser.quadrics[gone as usize];
        quadric.add(&self.collapser.quadrics[kept as usize]);
        let along = sub(self.points[kept as usize], self.points[gone as usize]);
        let cost = quadric.error(self.points[kept as usize]) + 1e-9 * dot(along, along);
        self.collapser.queue.insert((cost.to_bits(), gone, kept, self.collapser.versions[gone as usize], self.collapser.versions[kept as usize]));
    }

    fn queue(&mut self) {
        if self.cursor >= self.mesh.indices.len() {
            self.phase = Phase::Collapse;
            self.collapser.collapsed = 0;
            return;
        }
        if !self.removed[self.cursor] {
            let corners = self.corners(self.cursor);
            for corner in 0..3 {
                let (a, b) = (corners[corner], corners[(corner + 1) % 3]);
                self.enqueue(a, b);
                self.enqueue(b, a);
            }
        }
        self.cursor += 1;
    }

    fn collapse_next(&mut self) {
        let MeshEditOperation::Simplify { target_triangles } = self.operation else { return self.next_stage() };
        let wanted = self.collapser.live > target_triangles;
        let Some((_, gone, kept, gone_version, kept_version)) = wanted.then(|| self.collapser.queue.pop_first()).flatten() else {
            self.collapser.queue.clear();
            if wanted && self.collapser.collapsed > 0 {
                self.phase = Phase::Queue;
                self.cursor = 0;
                return;
            }
            return self.next_stage();
        };
        if self.collapser.versions[gone as usize] == gone_version && self.collapser.versions[kept as usize] == kept_version && self.collapse(gone, kept) {
            self.collapser.collapsed += 1;
        }
    }

    fn around(&self, point: u32) -> BTreeSet<u32> {
        self.collapser.vertex_faces[point as usize].iter().flat_map(|&face| self.corners(face as usize)).filter(|&other| other != point).collect()
    }

    fn uv_area(&self, wedges: [u32; 3]) -> f64 {
        if self.mesh.uvs.is_empty() {
            return 0.0;
        }
        let [a, b, c] = wedges.map(|wedge| self.mesh.uvs[wedge as usize].map(f64::from));
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }

    /// 🧲️ Moves `gone` onto `kept` when every corner at `gone` has a partner corner at `kept` in its own UV chart.
    fn collapse(&mut self, gone: u32, kept: u32) -> bool {
        let shared: Vec<u32> = self.collapser.vertex_faces[gone as usize].iter().copied().filter(|&face| self.corners(face as usize).contains(&kept)).collect();
        if shared.is_empty() || shared.len() > 2 || (self.collapser.rim[gone as usize] && shared.len() != 1) {
            return false;
        }
        let (near_gone, near_kept) = (self.around(gone), self.around(kept));
        let opposite: BTreeSet<u32> = shared.iter().flat_map(|&face| self.corners(face as usize)).filter(|&point| point != gone && point != kept).collect();
        if near_gone.intersection(&near_kept).copied().collect::<BTreeSet<_>>() != opposite || near_gone.union(&near_kept).count() <= 4 {
            return false;
        }
        let mut partners = BTreeMap::new();
        for &face in &shared {
            let wedges = self.mesh.indices[face as usize];
            let corners = self.corners(face as usize);
            let (Some(from), Some(to)) = (corners.iter().position(|&point| point == gone), corners.iter().position(|&point| point == kept)) else { return false };
            if *partners.entry(wedges[from]).or_insert(wedges[to]) != wedges[to] {
                return false;
            }
        }
        for &face in &self.collapser.vertex_faces[gone as usize] {
            if shared.contains(&face) {
                continue;
            }
            let wedges = self.mesh.indices[face as usize];
            let corners = self.corners(face as usize);
            let Some(corner) = corners.iter().position(|&point| point == gone) else { return false };
            let Some(&partner) = partners.get(&wedges[corner]) else { return false };
            let (mut moved_wedges, mut moved_corners) = (wedges, corners);
            moved_wedges[corner] = partner;
            moved_corners[corner] = kept;
            let before = face_normal(self.positions_of(corners));
            let after = face_normal(self.positions_of(moved_corners));
            if dot(before, after) <= 0.2 * dot(before, before).sqrt() * dot(after, after).sqrt() {
                return false;
            }
            let chart = self.uv_area(wedges);
            if chart != 0.0 && chart * self.uv_area(moved_wedges) <= 0.0 {
                return false;
            }
        }
        for &face in &shared {
            self.removed[face as usize] = true;
            self.collapser.live -= 1;
            for point in self.corners(face as usize) {
                self.collapser.vertex_faces[point as usize].retain(|&other| other != face);
            }
        }
        for face in std::mem::take(&mut self.collapser.vertex_faces[gone as usize]) {
            for slot in &mut self.mesh.indices[face as usize] {
                if let Some(&partner) = partners.get(&*slot) {
                    *slot = partner;
                }
            }
            self.collapser.vertex_faces[kept as usize].push(face);
        }
        let quadric = self.collapser.quadrics[gone as usize];
        self.collapser.quadrics[kept as usize].add(&quadric);
        self.collapser.versions[gone as usize] += 1;
        self.collapser.versions[kept as usize] += 1;
        for other in self.around(kept) {
            self.enqueue(kept, other);
            self.enqueue(other, kept);
        }
        true
    }

    fn rim(&mut self) {
        let after = self.holes.last.map_or(Bound::Unbounded, Bound::Excluded);
        let Some((&key, &used)) = self.edges.range((after, Bound::Unbounded)).next() else { return self.next_stage() };
        self.holes.last = Some(key);
        if used.faces == 1 {
            let wedges = self.mesh.indices[used.face as usize];
            let (from, to) = (wedges[used.corner], wedges[(used.corner + 1) % 3]);
            self.holes.outgoing.entry(self.point_of[from as usize]).or_default().push((self.point_of[to as usize], from));
        }
    }

    fn trace(&mut self) {
        let Some(from) = self.holes.at.or_else(|| self.holes.outgoing.keys().next().copied()) else { return self.next_stage() };
        let Some(leaving) = self.holes.outgoing.get_mut(&from) else {
            self.holes.path.clear();
            self.holes.on_path.clear();
            self.holes.at = None;
            return;
        };
        let next = leaving.pop();
        if leaving.is_empty() {
            self.holes.outgoing.remove(&from);
        }
        let Some((to, wedge)) = next else { return };
        self.holes.on_path.insert(from, self.holes.path.len());
        self.holes.path.push((from, wedge));
        self.holes.at = Some(to);
        if let Some(&start) = self.holes.on_path.get(&to) {
            let cycle = self.holes.path.split_off(start);
            for (point, _) in &cycle {
                self.holes.on_path.remove(point);
            }
            self.holes.loops.push(cycle);
            if self.holes.path.is_empty() {
                self.holes.at = None;
            }
        }
    }

    fn add_wedge(&mut self, point: u32, uv: Option<[f32; 2]>) -> u32 {
        let wedge = self.point_of.len() as u32;
        self.point_of.push(point);
        if let Some(uv) = uv {
            self.mesh.uvs.push(uv);
        }
        if !self.mesh.colors.is_empty() {
            self.mesh.colors.push(NEUTRAL_COLOR);
        }
        if !self.mesh.normals.is_empty() {
            self.mesh.normals.push([0.0; 3]);
        }
        wedge
    }

    fn add_face(&mut self, wedges: [u32; 3]) {
        self.mesh.indices.push(wedges);
        self.removed.push(false);
    }

    /// 🩹️ Every corner of one patch takes the UV of a single rim corner, so a patch never stretches across the atlas.
    fn open_patch(&mut self, max_rim_vertices: usize) {
        let cycle = std::mem::take(&mut self.holes.loops[self.cursor]);
        let lone_triangle = cycle.len() == 3 && {
            let face = |corner: usize| self.edges.get(&sorted(cycle[corner].0, cycle[(corner + 1) % 3].0)).map(|used| used.face);
            face(0) == face(1) && face(1) == face(2)
        };
        if cycle.len() < 3 || cycle.len() > max_rim_vertices || lone_triangle {
            self.report.holes_skipped += 1;
            self.cursor += 1;
            return;
        }
        let uv = self.mesh.uvs.get(cycle[0].1 as usize).copied();
        for &(point, _) in cycle[..1].iter().chain(cycle[1..].iter().rev()) {
            let wedge = self.add_wedge(point, uv);
            self.holes.ring.push((point, wedge));
        }
        let ring = &self.holes.ring;
        self.holes.normal = (0..ring.len()).fold([0.0; 3], |sum, at| {
            let base = self.points[ring[0].0 as usize];
            add(sum, cross(sub(self.points[ring[at].0 as usize], base), sub(self.points[ring[(at + 1) % ring.len()].0 as usize], base)))
        });
        self.holes.ear = 0;
        self.holes.misses = 0;
    }

    fn close_patch(&mut self) {
        self.holes.ring.clear();
        self.report.holes_filled += 1;
        self.cursor += 1;
    }

    fn is_ear(&self, at: usize) -> bool {
        let ring = &self.holes.ring;
        let count = ring.len();
        let picked = [(at + count - 1) % count, at, (at + 1) % count];
        let points = picked.map(|slot| ring[slot].0);
        let [a, b, c] = self.positions_of(points);
        let left = |from: [f64; 3], to: [f64; 3], of: [f64; 3]| dot(cross(sub(to, from), sub(of, from)), self.holes.normal);
        left(a, b, c) > 0.0
            && !self.edges.contains_key(&sorted(points[0], points[2]))
            && (0..count).filter(|slot| !picked.contains(slot)).all(|slot| {
                let other = self.points[ring[slot].0 as usize];
                left(a, b, other) < 0.0 || left(b, c, other) < 0.0 || left(c, a, other) < 0.0
            })
    }

    fn fill(&mut self) {
        let MeshEditOperation::FillHoles { max_rim_vertices } = self.operation else { return self.next_stage() };
        if self.holes.ring.is_empty() {
            if self.cursor >= self.holes.loops.len() {
                return self.next_stage();
            }
            return self.open_patch(max_rim_vertices);
        }
        let count = self.holes.ring.len();
        if count == 3 {
            self.add_face([self.holes.ring[0].1, self.holes.ring[1].1, self.holes.ring[2].1]);
            return self.close_patch();
        }
        let at = self.holes.ear % count;
        if self.is_ear(at) {
            let (before, after) = (self.holes.ring[(at + count - 1) % count], self.holes.ring[(at + 1) % count]);
            self.add_face([before.1, self.holes.ring[at].1, after.1]);
            self.edges.insert(sorted(before.0, after.0), EdgeUse::default());
            self.holes.ring.remove(at);
            self.holes.ear = at + 1;
            self.holes.misses = 0;
            return;
        }
        self.holes.ear = at + 1;
        self.holes.misses += 1;
        if self.holes.misses >= count {
            self.fan_patch();
        }
    }

    /// 🪭️ Fallback for a rim no ear can be cut from: a fan around one new point at its centre.
    fn fan_patch(&mut self) {
        let ring = std::mem::take(&mut self.holes.ring);
        let sum = ring.iter().fold([0.0; 3], |sum, &(point, _)| add(sum, self.points[point as usize]));
        let centre = self.points.len() as u32;
        self.points.push(scale(sum, 1.0 / ring.len() as f64));
        let uv = self.mesh.uvs.get(ring[0].1 as usize).copied();
        let hub = self.add_wedge(centre, uv);
        for at in 0..ring.len() {
            self.add_face([ring[at].1, ring[(at + 1) % ring.len()].1, hub]);
        }
        self.close_patch();
    }

    fn accumulate_normal(&mut self) {
        if self.cursor == 0 {
            self.normals = vec![[0.0; 3]; self.points.len()];
        }
        if self.cursor >= self.mesh.indices.len() {
            return self.next_stage();
        }
        if !self.removed[self.cursor] {
            let corners = self.corners(self.cursor);
            let normal = face_normal(self.positions_of(corners));
            for point in corners {
                self.normals[point as usize] = add(self.normals[point as usize], normal);
            }
        }
        self.cursor += 1;
    }

    fn emit(&mut self) {
        if self.cursor == 0 {
            self.remap = vec![UNSET; self.point_of.len()];
        }
        if self.cursor >= self.mesh.indices.len() {
            return self.next_stage();
        }
        if !self.removed[self.cursor] {
            let recompute = route(&self.operation).contains(&Phase::Normals);
            let flip = self.operation == MeshEditOperation::FlipNormals;
            let mut triangle = [0; 3];
            for (slot, wedge) in self.mesh.indices[self.cursor].into_iter().enumerate() {
                let wedge = wedge as usize;
                if self.remap[wedge] == UNSET {
                    self.remap[wedge] = self.output.positions.len() as u32;
                    let point = self.point_of[wedge] as usize;
                    self.output.positions.push(self.points[point].map(|value| value as f32));
                    if recompute {
                        self.output.normals.push(unit(self.normals[point]).unwrap_or([0.0, 0.0, 1.0]).map(|value| value as f32));
                    } else if let Some(&normal) = self.mesh.normals.get(wedge) {
                        self.output.normals.push(if flip { normal.map(|value| -value) } else { normal });
                    }
                    if let Some(&uv) = self.mesh.uvs.get(wedge) {
                        self.output.uvs.push(uv);
                    }
                    if let Some(&color) = self.mesh.colors.get(wedge) {
                        self.output.colors.push(color);
                    }
                }
                triangle[slot] = self.remap[wedge];
            }
            self.output.indices.push(triangle);
        }
        self.cursor += 1;
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

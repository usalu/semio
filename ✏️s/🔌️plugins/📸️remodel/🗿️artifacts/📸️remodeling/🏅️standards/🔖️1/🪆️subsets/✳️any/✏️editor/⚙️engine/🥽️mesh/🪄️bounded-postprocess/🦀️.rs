//! 🪄️ Bounded post-processing of the mesh pipeline: the resumable outward orientation, Taubin smoothing, simplification, UV unwrapping and texturing preparations. See [`super`].

use super::*;

// #region 🔖️BoundedPostprocess
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct BoundedOutwardPreparation {
    pub(super) cursor: usize,
    pub(super) signed_volume: f64,
    flip: Option<bool>,
}

impl BoundedOutwardPreparation {
    pub(super) fn new() -> Self {
        Self { cursor: 0, signed_volume: 0.0, flip: None }
    }

    pub(super) fn advance(&mut self, mesh: &mut TriMesh, triangle_budget: usize) -> bool {
        let end = self.cursor.saturating_add(triangle_budget.max(1)).min(mesh.triangles.len());
        if let Some(flip) = self.flip {
            if flip {
                for triangle in &mut mesh.triangles[self.cursor..end] {
                    triangle.swap(1, 2);
                }
            }
        } else {
            for triangle in &mesh.triangles[self.cursor..end] {
                let [a, b, c] = triangle.map(|vertex| mesh.positions[vertex as usize]);
                self.signed_volume += dot3(a, cross3(b, c)) / 6.0;
            }
        }
        self.cursor = end;
        if end < mesh.triangles.len() {
            return false;
        }
        if self.flip.is_none() {
            self.flip = Some(self.signed_volume < 0.0);
            self.cursor = 0;
            return mesh.triangles.is_empty();
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum BoundedTaubinPhase {
    AllocateNeighbors,
    Edges,
    Vertices,
    Done,
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct BoundedTaubinPreparation {
    pub(super) phase: BoundedTaubinPhase,
    pub(super) cursor: usize,
    neighbors: Vec<BTreeSet<u32>>,
    pub(super) next: Vec<[f64; 3]>,
    pass: usize,
    passes: usize,
    lambda: f64,
    mu: f64,
}

impl BoundedTaubinPreparation {
    pub(super) fn new(iterations: usize, lambda: f64, mu: f64) -> Self {
        Self { phase: BoundedTaubinPhase::AllocateNeighbors, cursor: 0, neighbors: Vec::new(), next: Vec::new(), pass: 0, passes: iterations.saturating_mul(2), lambda, mu }
    }

    pub(super) fn advance(&mut self, mesh: &mut TriMesh, item_budget: usize) -> bool {
        for _ in 0..item_budget.max(1) {
            match self.phase {
                BoundedTaubinPhase::AllocateNeighbors => {
                    if self.neighbors.len() < mesh.positions.len() {
                        self.neighbors.push(BTreeSet::new());
                    } else {
                        self.phase = BoundedTaubinPhase::Edges;
                    }
                }
                BoundedTaubinPhase::Edges => {
                    let Some(triangle) = mesh.triangles.get(self.cursor).copied() else {
                        self.cursor = 0;
                        self.next = Vec::with_capacity(mesh.positions.len());
                        self.phase = if self.passes == 0 { BoundedTaubinPhase::Done } else { BoundedTaubinPhase::Vertices };
                        continue;
                    };
                    for edge in 0..3 {
                        let a = triangle[edge];
                        let b = triangle[(edge + 1) % 3];
                        self.neighbors[a as usize].insert(b);
                        self.neighbors[b as usize].insert(a);
                    }
                    self.cursor += 1;
                }
                BoundedTaubinPhase::Vertices => {
                    if self.cursor < mesh.positions.len() {
                        let position = mesh.positions[self.cursor];
                        let neighbors = &self.neighbors[self.cursor];
                        if neighbors.is_empty() {
                            self.next.push(position);
                        } else {
                            let sum = neighbors.iter().fold([0.0; 3], |sum, &neighbor| add3(sum, mesh.positions[neighbor as usize]));
                            let average = scale3(sum, 1.0 / neighbors.len() as f64);
                            let factor = if self.pass.is_multiple_of(2) { self.lambda } else { self.mu };
                            self.next.push(add3(position, scale3(sub3(average, position), factor)));
                        }
                        self.cursor += 1;
                    } else {
                        mesh.positions = std::mem::take(&mut self.next);
                        self.pass += 1;
                        self.cursor = 0;
                        if self.pass == self.passes {
                            self.phase = BoundedTaubinPhase::Done;
                        } else {
                            self.next = Vec::with_capacity(mesh.positions.len());
                        }
                    }
                }
                BoundedTaubinPhase::Done => return true,
            }
        }
        self.phase == BoundedTaubinPhase::Done
    }
}

/// 📐️ Symmetric 4×4 error quadric of a set of planes, upper triangle row by row.
#[derive(Clone, Copy, Default, semio_framework_value::RetireOwned)]
struct PlaneQuadric([f64; 10]);

impl PlaneQuadric {
    fn plane(normal: [f64; 3], offset: f64, weight: f64) -> Self {
        let [a, b, c] = normal;
        Self([a * a, a * b, a * c, a * offset, b * b, b * c, b * offset, c * c, c * offset, offset * offset].map(|value| value * weight))
    }

    fn add(&mut self, other: &Self) {
        self.0.iter_mut().zip(other.0).for_each(|(value, more)| *value += more);
    }

    fn error(&self, p: [f64; 3]) -> f64 {
        let [aa, ab, ac, ad, bb, bc, bd, cc, cd, dd] = self.0;
        let [x, y, z] = p;
        (aa * x * x + bb * y * y + cc * z * z + 2.0 * (ab * x * y + ac * x * z + bc * y * z + ad * x + bd * y + cd * z) + dd).max(0.0)
    }

    /// 🎯️ The cheapest of the two ends, their midpoint and, when it exists and stays near the edge, the quadric minimiser.
    fn best(&self, a: [f64; 3], b: [f64; 3]) -> ([f64; 3], f64) {
        let middle = scale3(add3(a, b), 0.5);
        let [aa, ab, ac, ad, bb, bc, bd, cc, cd, _] = self.0;
        let determinant = aa * (bb * cc - bc * bc) - ab * (ab * cc - bc * ac) + ac * (ab * bc - bb * ac);
        let solved = (determinant.abs() > 1e-12).then(|| {
            let right = [-ad, -bd, -cd];
            [
                (right[0] * (bb * cc - bc * bc) - ab * (right[1] * cc - bc * right[2]) + ac * (right[1] * bc - bb * right[2])) / determinant,
                (aa * (right[1] * cc - bc * right[2]) - right[0] * (ab * cc - bc * ac) + ac * (ab * right[2] - right[1] * ac)) / determinant,
                (aa * (bb * right[2] - right[1] * bc) - ab * (ab * right[2] - right[1] * ac) + right[0] * (ab * bc - bb * ac)) / determinant,
            ]
        });
        [Some(middle), Some(a), Some(b), solved.filter(|point| norm3(sub3(*point, middle)) <= norm3(sub3(a, b)))]
            .into_iter()
            .flatten()
            .map(|point| (point, self.error(point)))
            .min_by(|left, right| left.1.total_cmp(&right.1))
            .expect("the midpoint is always a candidate")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum BoundedSimplifyPhase {
    Faces,
    Boundaries,
    Queue,
    Collapse,
    Compact,
    Done,
}

/// 📉️ Resumable quadric edge collapse down to a triangle target, keeping the surface manifold, its rim in place and its faces unflipped.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct BoundedSimplifyPreparation {
    phase: BoundedSimplifyPhase,
    cursor: usize,
    target: usize,
    live: usize,
    vertex_faces: Vec<Vec<u32>>,
    quadrics: Vec<PlaneQuadric>,
    versions: Vec<u32>,
    dead: Vec<bool>,
    edges: BTreeMap<(u32, u32), (u32, u32)>,
    rim: Vec<bool>,
    queue: BTreeSet<(u64, u32, u32, u32, u32)>,
    pub(super) triangles: Vec<[u32; 3]>,
    removed: Vec<bool>,
    remap: Vec<u32>,
    positions: Vec<[f64; 3]>,
}

impl BoundedSimplifyPreparation {
    pub(super) fn new(mesh: &TriMesh, target: usize) -> Self {
        let vertices = mesh.positions.len();
        Self { phase: BoundedSimplifyPhase::Faces, cursor: 0, target, live: mesh.triangles.len(), vertex_faces: vec![Vec::new(); vertices], quadrics: vec![PlaneQuadric::default(); vertices], versions: vec![0; vertices], dead: vec![false; vertices], edges: BTreeMap::new(), rim: vec![false; vertices], queue: BTreeSet::new(), triangles: mesh.triangles.clone(), removed: vec![false; mesh.triangles.len()], remap: vec![u32::MAX; vertices], positions: Vec::new() }
    }

    fn normal(positions: &[[f64; 3]], triangle: [u32; 3]) -> [f64; 3] {
        let [a, b, c] = triangle.map(|vertex| positions[vertex as usize]);
        cross3(sub3(b, a), sub3(c, a))
    }

    fn enqueue(&mut self, mesh: &TriMesh, a: u32, b: u32) {
        let mut quadric = self.quadrics[a as usize];
        quadric.add(&self.quadrics[b as usize]);
        let along = sub3(mesh.positions[b as usize], mesh.positions[a as usize]);
        let cost = quadric.best(mesh.positions[a as usize], mesh.positions[b as usize]).1 + 1e-9 * dot3(along, along);
        self.queue.insert((cost.to_bits(), a.min(b), a.max(b), self.versions[a.min(b) as usize], self.versions[a.max(b) as usize]));
    }

    fn neighbors(&self, vertex: u32) -> BTreeSet<u32> {
        self.vertex_faces[vertex as usize].iter().flat_map(|&face| self.triangles[face as usize]).filter(|&other| other != vertex).collect()
    }

    fn collapse(&mut self, mesh: &mut TriMesh, u: u32, v: u32) {
        let shared: Vec<u32> = self.vertex_faces[u as usize].iter().copied().filter(|&face| self.triangles[face as usize].contains(&v)).collect();
        if shared.is_empty() || shared.len() > 2 || (self.rim[u as usize] && self.rim[v as usize] && shared.len() != 1) {
            return;
        }
        let around_u = self.neighbors(u);
        let around_v = self.neighbors(v);
        let opposite: BTreeSet<u32> = shared.iter().flat_map(|&face| self.triangles[face as usize]).filter(|&other| other != u && other != v).collect();
        if around_u.intersection(&around_v).copied().collect::<BTreeSet<_>>() != opposite || around_u.union(&around_v).count() <= 4 {
            return;
        }
        let mut quadric = self.quadrics[u as usize];
        quadric.add(&self.quadrics[v as usize]);
        let point = quadric.best(mesh.positions[u as usize], mesh.positions[v as usize]).0;
        for &face in self.vertex_faces[u as usize].iter().chain(&self.vertex_faces[v as usize]) {
            if shared.contains(&face) {
                continue;
            }
            let triangle = self.triangles[face as usize];
            let before = Self::normal(&mesh.positions, triangle);
            let [a, b, c] = triangle.map(|vertex| if vertex == u || vertex == v { point } else { mesh.positions[vertex as usize] });
            let after = cross3(sub3(b, a), sub3(c, a));
            if dot3(before, after) <= 0.2 * norm3(before) * norm3(after) {
                return;
            }
        }
        mesh.positions[u as usize] = point;
        self.quadrics[u as usize] = quadric;
        self.dead[v as usize] = true;
        self.rim[u as usize] |= self.rim[v as usize];
        for &face in &shared {
            self.removed[face as usize] = true;
            self.live -= 1;
            for vertex in self.triangles[face as usize] {
                self.vertex_faces[vertex as usize].retain(|&other| other != face);
            }
        }
        for face in std::mem::take(&mut self.vertex_faces[v as usize]) {
            self.triangles[face as usize].iter_mut().filter(|slot| **slot == v).for_each(|slot| *slot = u);
            self.vertex_faces[u as usize].push(face);
        }
        self.versions[u as usize] += 1;
        for other in self.neighbors(u) {
            self.enqueue(mesh, u, other);
        }
    }

    /// ⏭️ At most `item_budget` faces, edges, collapse candidates or output elements.
    pub(super) fn advance(&mut self, mesh: &mut TriMesh, item_budget: usize) -> bool {
        for _ in 0..item_budget.max(1) {
            match self.phase {
                BoundedSimplifyPhase::Faces => {
                    let Some(&triangle) = self.triangles.get(self.cursor) else {
                        self.cursor = 0;
                        self.phase = BoundedSimplifyPhase::Boundaries;
                        continue;
                    };
                    let normal = Self::normal(&mesh.positions, triangle);
                    let area = norm3(normal);
                    if area > 1e-15 {
                        let unit = scale3(normal, 1.0 / area);
                        let quadric = PlaneQuadric::plane(unit, -dot3(unit, mesh.positions[triangle[0] as usize]), area);
                        triangle.iter().for_each(|&vertex| self.quadrics[vertex as usize].add(&quadric));
                    }
                    for corner in 0..3 {
                        let vertex = triangle[corner];
                        self.vertex_faces[vertex as usize].push(self.cursor as u32);
                        let edge = sorted_edge(vertex, triangle[(corner + 1) % 3]);
                        self.edges.entry(edge).and_modify(|entry| entry.0 += 1).or_insert((1, self.cursor as u32));
                    }
                    self.cursor += 1;
                }
                BoundedSimplifyPhase::Boundaries => {
                    let Some(((a, b), (faces, face))) = self.edges.pop_first() else {
                        self.phase = BoundedSimplifyPhase::Queue;
                        continue;
                    };
                    if faces == 1 {
                        let along = sub3(mesh.positions[b as usize], mesh.positions[a as usize]);
                        let across = normalize3(cross3(along, Self::normal(&mesh.positions, self.triangles[face as usize])));
                        let quadric = PlaneQuadric::plane(across, -dot3(across, mesh.positions[a as usize]), 10.0 * dot3(along, along));
                        for vertex in [a, b] {
                            self.quadrics[vertex as usize].add(&quadric);
                            self.rim[vertex as usize] = true;
                        }
                    }
                }
                BoundedSimplifyPhase::Queue => {
                    let Some(&triangle) = self.triangles.get(self.cursor) else {
                        self.cursor = 0;
                        self.phase = BoundedSimplifyPhase::Collapse;
                        continue;
                    };
                    for corner in 0..3 {
                        let (a, b) = (triangle[corner], triangle[(corner + 1) % 3]);
                        if a < b || self.rim[a as usize] && self.rim[b as usize] {
                            self.enqueue(mesh, a, b);
                        }
                    }
                    self.cursor += 1;
                }
                BoundedSimplifyPhase::Collapse => {
                    let next = if self.live > self.target { self.queue.pop_first() } else { None };
                    let Some((_, u, v, version_u, version_v)) = next else {
                        self.queue.clear();
                        self.cursor = 0;
                        self.phase = BoundedSimplifyPhase::Compact;
                        continue;
                    };
                    if !self.dead[u as usize] && !self.dead[v as usize] && self.versions[u as usize] == version_u && self.versions[v as usize] == version_v {
                        self.collapse(mesh, u, v);
                    }
                }
                BoundedSimplifyPhase::Compact => {
                    let Some(&triangle) = self.triangles.get(self.cursor) else {
                        self.phase = BoundedSimplifyPhase::Done;
                        continue;
                    };
                    if !self.removed[self.cursor] {
                        let renumbered = triangle.map(|vertex| {
                            if self.remap[vertex as usize] == u32::MAX {
                                self.remap[vertex as usize] = self.positions.len() as u32;
                                self.positions.push(mesh.positions[vertex as usize]);
                            }
                            self.remap[vertex as usize]
                        });
                        self.triangles[self.cursor] = renumbered;
                    }
                    self.cursor += 1;
                }
                BoundedSimplifyPhase::Done => return true,
            }
        }
        self.phase == BoundedSimplifyPhase::Done
    }

    /// 🧵️ Installs the surviving surface and returns how many of the last `tail` triangles survived.
    pub(super) fn finish(self, mesh: &mut TriMesh, tail: usize) -> usize {
        let survivors = self.removed[self.removed.len() - tail..].iter().filter(|removed| !**removed).count();
        mesh.triangles = self.triangles.into_iter().zip(self.removed).filter(|(_, removed)| !removed).map(|(triangle, _)| triangle).collect();
        mesh.positions = self.positions;
        survivors
    }
}

/// 🩶️ Colour of texels no camera observed, filled holes included.
const NEUTRAL_TEXEL: u8 = 128;

/// 📏️ Empty texels kept around every chart.
const ATLAS_PADDING: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum BoundedUnwrapPhase {
    Edges,
    Classify,
    Smooth,
    Flood,
    Split,
    Pack,
    Assign,
    Done,
}

/// 🗺️ Charts of connected faces sharing a dominant normal axis, each projected along that axis and shelf-packed into one square atlas; chart seams duplicate their vertices.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct BoundedUnwrapPreparation {
    phase: BoundedUnwrapPhase,
    cursor: usize,
    pass: u8,
    atlas_size: u32,
    density: Option<f64>,
    edges: BTreeMap<(u32, u32), Vec<u32>>,
    normals: Vec<[f64; 3]>,
    classes: Vec<u8>,
    chart_of: Vec<u32>,
    queue: VecDeque<u32>,
    charts: u32,
    split: BTreeMap<(u32, u32), u32>,
    vertex_chart: Vec<u32>,
    planar: Vec<[f64; 2]>,
    positions: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
    bounds: Vec<[f64; 4]>,
    corners: Vec<[u32; 2]>,
    scale: f64,
    pub(super) uvs: Vec<[f32; 2]>,
}

/// 🗄️ Shelf packing of `sizes` (tallest first) at `scale`; the texel corner of every chart, or `None` when they do not fit.
fn shelf_pack(bounds: &[[f64; 4]], order: &[usize], scale: f64, atlas: u32, padding: u32) -> Option<Vec<[u32; 2]>> {
    let mut corners = vec![[0; 2]; bounds.len()];
    let (mut x, mut y, mut shelf) = (0u32, 0u32, 0u32);
    for &chart in order {
        let [low_u, low_v, high_u, high_v] = bounds[chart];
        let width = ((high_u - low_u) * scale).ceil() as u32 + 1 + 2 * padding;
        let height = ((high_v - low_v) * scale).ceil() as u32 + 1 + 2 * padding;
        if x + width > atlas {
            (x, y, shelf) = (0, y + shelf, 0);
        }
        if width > atlas || y + height > atlas {
            return None;
        }
        corners[chart] = [x + padding, y + padding];
        x += width;
        shelf = shelf.max(height);
    }
    Some(corners)
}

impl BoundedUnwrapPreparation {
    pub(super) fn new(mesh: &TriMesh, atlas_size: u32) -> Self {
        Self { phase: BoundedUnwrapPhase::Edges, cursor: 0, pass: 0, atlas_size: atlas_size.max(8), density: None, edges: BTreeMap::new(), normals: Vec::with_capacity(mesh.triangles.len()), classes: Vec::with_capacity(mesh.triangles.len()), chart_of: vec![u32::MAX; mesh.triangles.len()], queue: VecDeque::new(), charts: 0, split: BTreeMap::new(), vertex_chart: Vec::new(), planar: Vec::new(), positions: Vec::new(), triangles: Vec::with_capacity(mesh.triangles.len()), bounds: Vec::new(), corners: Vec::new(), scale: 0.0, uvs: Vec::new() }
    }

    /// 📐️ Takes the smallest atlas, halving down from the maximum, whose texels are no larger on the surface than
    /// `texels_per_unit` asks; without it the atlas has the maximum size.
    pub(super) fn with_texel_density(mut self, texels_per_unit: Option<f64>) -> Self {
        self.density = texels_per_unit.filter(|density| density.is_finite() && *density > 0.0);
        self
    }

    /// 🖼️ Edge of the packed atlas in texels.
    pub(super) fn atlas_size(&self) -> u32 {
        self.atlas_size
    }

    fn neighbors(&self, triangle: [u32; 3], face: u32) -> impl Iterator<Item = u32> + '_ {
        (0..3).flat_map(move |corner| self.edges.get(&sorted_edge(triangle[corner], triangle[(corner + 1) % 3])).into_iter().flatten().copied()).filter(move |&other| other != face)
    }

    fn class_of(normal: [f64; 3]) -> u8 {
        let axis = (0..3).max_by(|&a, &b| normal[a].abs().total_cmp(&normal[b].abs())).expect("three axes");
        axis as u8 * 2 + u8::from(normal[axis] < 0.0)
    }

    fn pack(&mut self) {
        let mut order: Vec<usize> = (0..self.bounds.len()).collect();
        order.sort_by(|&a, &b| (self.bounds[b][3] - self.bounds[b][1]).total_cmp(&(self.bounds[a][3] - self.bounds[a][1])));
        let largest = self.atlas_size;
        let smaller: Vec<u32> = match self.density {
            Some(_) => (8..12).map(|power| 1 << power).filter(|&size| size < largest).collect(),
            None => Vec::new(),
        };
        for size in smaller.into_iter().chain([largest]) {
            let packed = self.pack_into(&order, size);
            if size != largest && packed.as_ref().is_none_or(|(scale, _)| self.density.is_some_and(|density| *scale < density)) {
                continue;
            }
            self.atlas_size = size;
            (self.scale, self.corners) = packed.unwrap_or_else(|| (0.0, vec![[0; 2]; self.bounds.len()]));
            return;
        }
    }

    /// 🗄️ The largest texels per world unit at which the charts fit an atlas of `size`, with their corners.
    fn pack_into(&self, order: &[usize], size: u32) -> Option<(f64, Vec<[u32; 2]>)> {
        let area: f64 = self.bounds.iter().map(|b| (b[2] - b[0]) * (b[3] - b[1])).sum();
        let widest = self.bounds.iter().map(|b| (b[2] - b[0]).max(b[3] - b[1])).fold(0.0, f64::max);
        let upper = (f64::from(size) / area.sqrt().max(1e-12)).min(f64::from(size) / widest.max(1e-12));
        for padding in [ATLAS_PADDING, 0] {
            let (mut low, mut high) = (0.0, upper);
            let mut best = shelf_pack(&self.bounds, order, 0.0, size, padding).map(|corners| (0.0, corners));
            for _ in 0..24 {
                if best.is_none() {
                    break;
                }
                let middle = (low + high) * 0.5;
                match shelf_pack(&self.bounds, order, middle, size, padding) {
                    Some(corners) => {
                        best = Some((middle, corners));
                        low = middle;
                    }
                    None => high = middle,
                }
            }
            if best.is_some() {
                return best;
            }
        }
        None
    }

    pub(super) fn advance(&mut self, mesh: &TriMesh, item_budget: usize) -> bool {
        for _ in 0..item_budget.max(1) {
            match self.phase {
                BoundedUnwrapPhase::Edges => {
                    let Some(triangle) = mesh.triangles.get(self.cursor) else {
                        self.cursor = 0;
                        self.phase = BoundedUnwrapPhase::Classify;
                        continue;
                    };
                    for corner in 0..3 {
                        self.edges.entry(sorted_edge(triangle[corner], triangle[(corner + 1) % 3])).or_default().push(self.cursor as u32);
                    }
                    self.cursor += 1;
                }
                BoundedUnwrapPhase::Classify => {
                    if self.cursor == mesh.triangles.len() {
                        self.cursor = 0;
                        self.phase = BoundedUnwrapPhase::Smooth;
                        continue;
                    }
                    let normal = normalize3(mesh.face_normal_unnormalized(self.cursor));
                    self.normals.push(normal);
                    self.classes.push(Self::class_of(normal));
                    self.cursor += 1;
                }
                BoundedUnwrapPhase::Smooth => {
                    let Some(&triangle) = mesh.triangles.get(self.cursor) else {
                        self.cursor = 0;
                        self.pass += 1;
                        if self.pass == 2 {
                            self.phase = BoundedUnwrapPhase::Flood;
                        }
                        continue;
                    };
                    let mut votes = [0u8; 6];
                    self.neighbors(triangle, self.cursor as u32).for_each(|other| votes[usize::from(self.classes[other as usize])] += 1);
                    if let Some(class) = (0..6u8).find(|&class| votes[usize::from(class)] >= 2) {
                        let axis = usize::from(class / 2);
                        let facing = self.normals[self.cursor][axis] * if class % 2 == 0 { 1.0 } else { -1.0 };
                        if facing > 0.3 {
                            self.classes[self.cursor] = class;
                        }
                    }
                    self.cursor += 1;
                }
                BoundedUnwrapPhase::Flood => {
                    let Some(face) = self.queue.pop_front() else {
                        while self.cursor < self.chart_of.len() && self.chart_of[self.cursor] != u32::MAX {
                            self.cursor += 1;
                        }
                        if self.cursor == self.chart_of.len() {
                            self.cursor = 0;
                            self.phase = BoundedUnwrapPhase::Split;
                        } else {
                            self.chart_of[self.cursor] = self.charts;
                            self.charts += 1;
                            self.queue.push_back(self.cursor as u32);
                        }
                        continue;
                    };
                    let next: Vec<u32> = self.neighbors(mesh.triangles[face as usize], face).collect();
                    for other in next {
                        if self.chart_of[other as usize] == u32::MAX && self.classes[other as usize] == self.classes[face as usize] {
                            self.chart_of[other as usize] = self.chart_of[face as usize];
                            self.queue.push_back(other);
                        }
                    }
                }
                BoundedUnwrapPhase::Split => {
                    let Some(&triangle) = mesh.triangles.get(self.cursor) else {
                        self.cursor = 0;
                        self.edges = BTreeMap::new();
                        self.phase = BoundedUnwrapPhase::Pack;
                        continue;
                    };
                    let chart = self.chart_of[self.cursor];
                    let axis = usize::from(self.classes[self.cursor] / 2);
                    let renumbered = triangle.map(|vertex| {
                        let next = self.positions.len() as u32;
                        let index = *self.split.entry((vertex, chart)).or_insert(next);
                        if index == next {
                            let position = mesh.positions[vertex as usize];
                            let planar = [position[(axis + 1) % 3], position[(axis + 2) % 3]];
                            self.positions.push(position);
                            self.vertex_chart.push(chart);
                            self.planar.push(planar);
                            if self.bounds.len() <= chart as usize {
                                self.bounds.resize(chart as usize + 1, [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY]);
                            }
                            let bounds = &mut self.bounds[chart as usize];
                            *bounds = [bounds[0].min(planar[0]), bounds[1].min(planar[1]), bounds[2].max(planar[0]), bounds[3].max(planar[1])];
                        }
                        index
                    });
                    self.triangles.push(renumbered);
                    self.cursor += 1;
                }
                BoundedUnwrapPhase::Pack => {
                    self.pack();
                    self.phase = BoundedUnwrapPhase::Assign;
                }
                BoundedUnwrapPhase::Assign => {
                    let Some(&planar) = self.planar.get(self.uvs.len()) else {
                        self.phase = BoundedUnwrapPhase::Done;
                        continue;
                    };
                    let chart = self.vertex_chart[self.uvs.len()] as usize;
                    let atlas = f64::from(self.atlas_size);
                    let column = f64::from(self.corners[chart][0]) + 0.5 + (planar[0] - self.bounds[chart][0]) * self.scale;
                    let row = f64::from(self.corners[chart][1]) + 0.5 + (planar[1] - self.bounds[chart][1]) * self.scale;
                    self.uvs.push([(column / atlas) as f32, (1.0 - row / atlas) as f32]);
                }
                BoundedUnwrapPhase::Done => return true,
            }
        }
        self.phase == BoundedUnwrapPhase::Done
    }

    /// 🧵️ Installs the seam-split surface and returns its texture coordinates.
    pub(super) fn finish(self, mesh: &mut TriMesh) -> Vec<[f32; 2]> {
        mesh.positions = self.positions;
        mesh.triangles = self.triangles;
        self.uvs
    }
}

/// 🔭️ Longest edge of the depth buffer each view is tested against for occlusion.
const DEPTH_EDGE: f64 = 640.0;
/// 🎨️ Views a face keeps, best first, so a texel outside the best one still finds colour.
const VIEWS_PER_FACE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum BoundedTexturePhase {
    Allocate,
    Depth,
    Faces,
    Dilate,
    Fill,
    Done,
}

/// 🖌️ Bakes the colour atlas face by face from the least oblique, unoccluded views, then grows chart rims into the padding.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct BoundedTexturePreparation {
    phase: BoundedTexturePhase,
    atlas_size: u32,
    pub(super) data: Vec<u8>,
    view: usize,
    cursor: usize,
    depths: Vec<Vec<f32>>,
    chosen: Vec<usize>,
    texel: u32,
    unobserved_tail: usize,
}

/// 🔺️ Barycentric weights of `point` in a triangle of the plane, `None` for a degenerate one.
fn barycentric(corners: [[f64; 2]; 3], point: [f64; 2]) -> Option<[f64; 3]> {
    let [a, b, c] = corners;
    let denominator = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    if denominator.abs() < 1e-12 {
        return None;
    }
    let first = ((b[1] - c[1]) * (point[0] - c[0]) + (c[0] - b[0]) * (point[1] - c[1])) / denominator;
    let second = ((c[1] - a[1]) * (point[0] - c[0]) + (a[0] - c[0]) * (point[1] - c[1])) / denominator;
    Some([first, second, 1.0 - first - second])
}

/// 📦️ Integer pixel window covering the corners, clipped to `0..width`×`0..height`.
fn window(corners: [[f64; 2]; 3], width: u32, height: u32) -> [u32; 4] {
    let low = |axis: usize, limit: u32| (corners.iter().map(|c| c[axis]).fold(f64::INFINITY, f64::min) - 1.0).clamp(0.0, f64::from(limit)) as u32;
    let high = |axis: usize, limit: u32| (corners.iter().map(|c| c[axis]).fold(f64::NEG_INFINITY, f64::max) + 2.0).clamp(0.0, f64::from(limit)) as u32;
    [low(0, width), low(1, height), high(0, width), high(1, height)]
}

impl BoundedTexturePreparation {
    pub(super) fn new(atlas_size: u32, unobserved_tail: usize) -> Self {
        Self { unobserved_tail, phase: BoundedTexturePhase::Allocate, atlas_size, data: Vec::new(), view: 0, cursor: 0, depths: Vec::new(), chosen: Vec::new(), texel: 0 }
    }

    fn depth_scale(view: &TextureView) -> f64 {
        (DEPTH_EDGE / f64::from(view.image.width.max(view.image.height).max(1))).min(1.0)
    }

    /// 📷️ Image pixel and camera depth of a world point in front of the view.
    fn project(view: &TextureView, world: [f64; 3]) -> Option<([f64; 2], f64)> {
        let camera = view.pose.0.act(world);
        (camera[2] > 0.0).then(|| view.intrinsics.project(camera)).flatten().map(|pixel| ([pixel[0], pixel[1]], camera[2]))
    }

    fn inside(view: &TextureView, pixel: [f64; 2]) -> bool {
        pixel[0] >= 0.0 && pixel[1] >= 0.0 && pixel[0] < f64::from(view.image.width) && pixel[1] < f64::from(view.image.height)
    }

    fn rasterize_depth(&mut self, view: &TextureView, corners: [[f64; 3]; 3]) {
        let scale = Self::depth_scale(view);
        let (width, height) = ((f64::from(view.image.width) * scale).ceil() as u32, (f64::from(view.image.height) * scale).ceil() as u32);
        let depth = &mut self.depths[self.view];
        let [Some(a), Some(b), Some(c)] = corners.map(|corner| Self::project(view, corner)) else { return };
        let pixels = [a, b, c].map(|(pixel, _)| [pixel[0] * scale, pixel[1] * scale]);
        let [left, top, right, bottom] = window(pixels, width, height);
        for y in top..bottom {
            for x in left..right {
                let Some(weights) = barycentric(pixels, [f64::from(x) + 0.5, f64::from(y) + 0.5]).filter(|w| w.iter().all(|w| *w >= -0.05)) else { continue };
                let inverse = weights[0] / a.1 + weights[1] / b.1 + weights[2] / c.1;
                if inverse > 0.0 {
                    let slot = &mut depth[(y * width + x) as usize];
                    *slot = slot.min((1.0 / inverse) as f32);
                }
            }
        }
    }

    /// 🏅️ The views of one face, least oblique and closest first; views that see its centre past other faces come before occluded ones.
    fn rank(&self, views: &[TextureView], corners: [[f64; 3]; 3]) -> Vec<usize> {
        let normal = normalize3(cross3(sub3(corners[1], corners[0]), sub3(corners[2], corners[0])));
        let centre = scale3(add3(add3(corners[0], corners[1]), corners[2]), 1.0 / 3.0);
        let mut ranked: Vec<(bool, f64, usize)> = views
            .iter()
            .enumerate()
            .filter_map(|(index, view)| {
                let (pixel, depth) = Self::project(view, centre).filter(|(pixel, _)| Self::inside(view, *pixel))?;
                let camera = view.pose.0.act(centre);
                let turned = view.pose.0.act(add3(centre, normal));
                let facing = dot3(normalize3(sub3(turned, camera)), normalize3(camera)).abs();
                let scale = Self::depth_scale(view);
                let width = (f64::from(view.image.width) * scale).ceil() as usize;
                let nearest = self.depths[index].get((pixel[1] * scale) as usize * width + (pixel[0] * scale) as usize).copied().unwrap_or(f32::INFINITY);
                Some((depth <= f64::from(nearest) * 1.02, facing / depth, index))
            })
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)));
        ranked.into_iter().take(VIEWS_PER_FACE).map(|(_, _, index)| index).collect()
    }

    pub(super) fn advance(&mut self, mesh: &TriMesh, uvs: &[[f32; 2]], views: &[TextureView], item_budget: usize) -> bool {
        let size = self.atlas_size as usize;
        for _ in 0..item_budget.max(1) {
            match self.phase {
                BoundedTexturePhase::Allocate => {
                    let target = size * size * 4;
                    let end = self.data.len().saturating_add(4096).min(target);
                    self.data.resize(end, 0);
                    if end == target {
                        self.phase = BoundedTexturePhase::Depth;
                    }
                }
                BoundedTexturePhase::Depth => {
                    let Some(view) = views.get(self.view) else {
                        self.phase = BoundedTexturePhase::Faces;
                        self.cursor = 0;
                        continue;
                    };
                    if self.depths.len() == self.view {
                        let scale = Self::depth_scale(view);
                        self.depths.push(vec![f32::INFINITY; (f64::from(view.image.width) * scale).ceil() as usize * (f64::from(view.image.height) * scale).ceil() as usize]);
                    }
                    let Some(triangle) = mesh.triangles[..mesh.triangles.len() - self.unobserved_tail].get(self.cursor) else {
                        self.view += 1;
                        self.cursor = 0;
                        continue;
                    };
                    self.rasterize_depth(view, triangle.map(|vertex| mesh.positions[vertex as usize]));
                    self.cursor += 1;
                }
                BoundedTexturePhase::Faces => {
                    let Some(&triangle) = mesh.triangles.get(self.cursor) else {
                        self.phase = BoundedTexturePhase::Dilate;
                        self.depths = Vec::new();
                        self.cursor = 0;
                        self.view = 0;
                        continue;
                    };
                    let corners = triangle.map(|vertex| mesh.positions[vertex as usize]);
                    let pixels = triangle.map(|vertex| [f64::from(uvs[vertex as usize][0]) * size as f64, (1.0 - f64::from(uvs[vertex as usize][1])) * size as f64]);
                    let [left, top, right, bottom] = window(pixels, self.atlas_size, self.atlas_size);
                    let area = (right - left) * (bottom - top);
                    let observed = self.cursor < mesh.triangles.len() - self.unobserved_tail;
                    if self.texel == 0 {
                        self.chosen = if observed { self.rank(views, corners) } else { Vec::new() };
                    }
                    let end = area.min(self.texel + 64);
                    for texel in self.texel..end {
                        let (x, y) = (left + texel % (right - left), top + texel / (right - left));
                        let Some(weights) = barycentric(pixels, [f64::from(x) + 0.5, f64::from(y) + 0.5]) else { continue };
                        let covered = weights.iter().all(|w| *w >= -1e-6);
                        let index = (y as usize * size + x as usize) * 4;
                        if !covered && (weights.iter().any(|w| *w < -0.35) || self.data[index + 3] == 255) {
                            continue;
                        }
                        let world = add3(add3(scale3(corners[0], weights[0]), scale3(corners[1], weights[1])), scale3(corners[2], weights[2]));
                        let sample = if observed {
                            self.chosen.iter().find_map(|&view| {
                                let view = &views[view];
                                Self::project(view, world).filter(|(pixel, _)| Self::inside(view, *pixel)).map(|(pixel, _)| view.image.sample_rgb(pixel[0] as f32, pixel[1] as f32).map(|channel| (channel.clamp(0.0, 1.0) * 255.0) as u8))
                            })
                        } else {
                            covered.then_some([NEUTRAL_TEXEL; 3])
                        };
                        if let Some(rgb) = sample {
                            self.data[index..index + 3].copy_from_slice(&rgb);
                            self.data[index + 3] = if covered { 255 } else { 254 };
                        }
                    }
                    self.texel = end;
                    if end == area {
                        self.texel = 0;
                        self.cursor += 1;
                    }
                }
                BoundedTexturePhase::Dilate => {
                    if self.cursor == size * size {
                        self.cursor = 0;
                        self.view += 1;
                        if self.view == ATLAS_PADDING as usize {
                            self.phase = BoundedTexturePhase::Fill;
                        }
                        continue;
                    }
                    let end = (size * size).min(self.cursor + 256);
                    let ripe = 254 - self.view as u8;
                    for at in self.cursor..end {
                        if self.data[at * 4 + 3] != 0 {
                            continue;
                        }
                        let (x, y) = (at % size, at / size);
                        let neighbor = [(x > 0).then(|| at - 1), (x + 1 < size).then(|| at + 1), (y > 0).then(|| at - size), (y + 1 < size).then(|| at + size)].into_iter().flatten().find(|&other| self.data[other * 4 + 3] >= ripe);
                        if let Some(other) = neighbor {
                            self.data.copy_within(other * 4..other * 4 + 3, at * 4);
                            self.data[at * 4 + 3] = ripe - 1;
                        }
                    }
                    self.cursor = end;
                }
                BoundedTexturePhase::Fill => {
                    if self.cursor == size * size {
                        self.phase = BoundedTexturePhase::Done;
                        continue;
                    }
                    let end = (size * size).min(self.cursor + 1024);
                    for at in self.cursor..end {
                        if self.data[at * 4 + 3] == 0 {
                            self.data[at * 4..at * 4 + 3].fill(NEUTRAL_TEXEL);
                        }
                        self.data[at * 4 + 3] = 255;
                    }
                    self.cursor = end;
                }
                BoundedTexturePhase::Done => return true,
            }
        }
        self.phase == BoundedTexturePhase::Done
    }

    pub(super) fn finish(self) -> remodeling_image::ImageRgba8 {
        remodeling_image::ImageRgba8 { width: self.atlas_size, height: self.atlas_size, data: self.data }
    }
}
// #endregion 🔖️BoundedPostprocess

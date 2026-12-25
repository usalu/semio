//! 🪡️ Refinement and fairing of a hole's patch (after Liepa, "Filling Holes in Meshes", 2003): triangles larger than the
//! rim asks for are split and relaxed by edge flips, then the new vertices are moved onto a smooth surface. See [`super`].

use super::*;

// #region 🔖️PatchRefinement
/// 🪡️ The patch's edges are no shorter than the boundary's perimeter over this, which bounds the vertices a large hole gets.
const PATCH_EDGES_ACROSS: f64 = 96.0;
/// 🪡️ Most new vertices of one patch.
const PATCH_VERTICES_MAX: usize = 2_048;
/// 🪡️ Most edge flips per patch vertex: a surface in space has no flip order that is sure to end.
const PATCH_FLIPS_PER_VERTEX: usize = 20;
/// 🌐️ Least mean cosine between the surrounding faces and the rim's plane at which the patch continues their curvature;
/// steeper surroundings (the walls above an unseen floor) would bulge it, so it stays a membrane.
const CURVED_PATCH_MINIMUM_COSINE: f64 = 0.7;
/// 🧮️ Most conjugate-gradient iterations of the fairing.
const FAIRING_ITERATIONS: usize = 600;
/// 🧮️ Share of the starting residual at which the fairing has converged.
const FAIRING_TOLERANCE: f64 = 1e-12;
/// ⏱️ Vertices one unit of the fairing multiplies.
const FAIRING_VERTICES_PER_UNIT: usize = 8;
/// 🕸️ Least cotangent weight of an edge: an obtuse pair of angles gives a negative one, which would leave the system
/// indefinite.
const FAIRING_MINIMUM_WEIGHT: f64 = 0.02;

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum PatchPhase {
    Index,
    Split,
    Surroundings,
    Stencil,
    Weights,
    Spread,
    Gather,
    Step,
    Done,
}

/// 🪡️ One hole's patch while it is refined and faired. Its triangles are the mesh's from `start` on; the fairing solves
/// `L x = 0` (membrane) or the thin plate's `L M⁻¹ L x = 0` over the new vertices with the cotangent Laplacian `L` and
/// the vertex areas `M` (Pinkall and Polthier 1993), the boundary and its surroundings held. Equal weights would bend
/// the patch by the shape of its triangles.
#[derive(semio_framework_value::RetireOwned)]
pub struct PatchRefinement {
    phase: PatchPhase,
    start: usize,
    cursor: usize,
    split: bool,
    boundary: Vec<u32>,
    /// 📏️ Edge length each patch vertex asks for.
    scales: BTreeMap<u32, f64>,
    edges: BTreeMap<(u32, u32), Vec<u32>>,
    flips: VecDeque<(u32, u32)>,
    flipped: usize,
    added_vertices: Vec<u32>,
    centroid: [f64; 3],
    normal: [f64; 3],
    outward_edges: usize,
    cosines: f64,
    thin_plate: bool,
    /// 🕸️ Nodes of the system: the new vertices, then the boundary, then the held surroundings.
    nodes: Vec<u32>,
    node_of: BTreeMap<u32, u32>,
    around: Vec<Vec<(u32, f64)>>,
    /// 📐️ A third of the area of each node's triangles.
    areas: Vec<f64>,
    /// 🔺️ Mesh triangles outside the patch that touch the boundary.
    flanks: BTreeSet<u32>,
    edge_key: Option<(u32, u32)>,
    /// 🧮️ The vector being multiplied and the intermediate Laplacian, per node.
    value: Vec<[f64; 3]>,
    spread: Vec<[f64; 3]>,
    product: Vec<[f64; 3]>,
    solution: Vec<[f64; 3]>,
    residual: Vec<[f64; 3]>,
    direction: Vec<[f64; 3]>,
    energy: [f64; 3],
    start_energy: f64,
    iteration: usize,
}

/// 📐️ Angle at `corner` between the directions to `a` and `b`.
fn corner_angle(a: [f64; 3], corner: [f64; 3], b: [f64; 3]) -> f64 {
    dot3(normalize3(sub3(a, corner)), normalize3(sub3(b, corner))).clamp(-1.0, 1.0).acos()
}

fn triangle_cross(mesh: &TriMesh, triangle: [u32; 3]) -> [f64; 3] {
    let [a, b, c] = triangle.map(|vertex| mesh.positions[vertex as usize]);
    cross3(sub3(b, a), sub3(c, a))
}

impl PatchRefinement {
    /// 🆕️ The patch triangulating the loop `boundary`, whose triangles are the mesh's from `start` on.
    pub fn new(mesh: &TriMesh, start: usize, boundary: Vec<u32>) -> Self {
        let count = boundary.len();
        let point = |index: usize| mesh.positions[boundary[index % count] as usize];
        let length = |index: usize| norm3(sub3(point(index + 1), point(index)));
        let perimeter: f64 = (0..count).map(&length).sum();
        let scales = (0..count).map(|index| (boundary[index], ((length(index) + length(index + count - 1)) / 2.0).max(perimeter / PATCH_EDGES_ACROSS))).collect();
        let centroid = scale3((0..count).fold([0.0; 3], |sum, index| add3(sum, point(index))), 1.0 / count.max(1) as f64);
        let normal = normalize3((0..count).fold([0.0; 3], |sum, index| add3(sum, cross3(sub3(point(index), centroid), sub3(point(index + 1), centroid)))));
        Self {
            phase: PatchPhase::Index,
            start,
            cursor: start,
            split: false,
            boundary,
            scales,
            edges: BTreeMap::new(),
            flips: VecDeque::new(),
            flipped: 0,
            added_vertices: Vec::new(),
            centroid,
            normal,
            outward_edges: 0,
            cosines: 0.0,
            thin_plate: false,
            nodes: Vec::new(),
            node_of: BTreeMap::new(),
            around: Vec::new(),
            areas: Vec::new(),
            flanks: BTreeSet::new(),
            edge_key: None,
            value: Vec::new(),
            spread: Vec::new(),
            product: Vec::new(),
            solution: Vec::new(),
            residual: Vec::new(),
            direction: Vec::new(),
            energy: [0.0; 3],
            start_energy: 0.0,
            iteration: 0,
        }
    }

    fn replace_face(&mut self, a: u32, b: u32, from: usize, to: usize) {
        if let Some(faces) = self.edges.get_mut(&sorted_edge(a, b)) {
            faces.iter_mut().filter(|face| **face as usize == from).for_each(|face| *face = to as u32);
        }
    }

    /// 🔪️ Splits a triangle that is larger than its corners ask for at its centre.
    fn split_face(&mut self, mesh: &mut TriMesh, face: usize) {
        let triangle = mesh.triangles[face];
        if self.added_vertices.len() >= PATCH_VERTICES_MAX || mesh.triangles.len() >= 1 << 20 {
            return;
        }
        let corners = triangle.map(|vertex| mesh.positions[vertex as usize]);
        let centre = scale3(add3(add3(corners[0], corners[1]), corners[2]), 1.0 / 3.0);
        let scale = triangle.iter().map(|vertex| self.scales.get(vertex).copied().unwrap_or(0.0)).sum::<f64>() / 3.0;
        let large = triangle.iter().zip(corners).all(|(vertex, corner)| {
            let reach = std::f64::consts::SQRT_2 * norm3(sub3(centre, corner));
            reach > scale && reach > self.scales.get(vertex).copied().unwrap_or(0.0)
        });
        if !large {
            return;
        }
        let middle = mesh.positions.len() as u32;
        mesh.positions.push(centre);
        self.scales.insert(middle, scale);
        self.added_vertices.push(middle);
        let [a, b, c] = triangle;
        let (first, second) = (mesh.triangles.len(), mesh.triangles.len() + 1);
        mesh.triangles[face] = [a, b, middle];
        mesh.triangles.push([b, c, middle]);
        mesh.triangles.push([c, a, middle]);
        self.replace_face(b, c, face, first);
        self.replace_face(c, a, face, second);
        self.edges.insert(sorted_edge(a, middle), vec![face as u32, second as u32]);
        self.edges.insert(sorted_edge(b, middle), vec![face as u32, first as u32]);
        self.edges.insert(sorted_edge(c, middle), vec![first as u32, second as u32]);
        self.flips.extend([(a, b), (b, c), (c, a)]);
        self.split = true;
    }

    /// 🔄️ Flips an inner patch edge whose two opposite angles exceed a half turn together.
    fn flip(&mut self, mesh: &mut TriMesh, edge: (u32, u32), records: &BTreeMap<(u32, u32), BoundedEdgeRecord>, added: &mut BTreeSet<(u32, u32)>) {
        let key = sorted_edge(edge.0, edge.1);
        let Some(&[first, second]) = self.edges.get(&key).map(Vec::as_slice) else { return };
        if self.flipped >= PATCH_FLIPS_PER_VERTEX * (self.boundary.len() + self.added_vertices.len()) {
            return;
        }
        let (first, second) = (first as usize, second as usize);
        let triangle = mesh.triangles[first];
        let Some(side) = (0..3).find(|&side| sorted_edge(triangle[side], triangle[(side + 1) % 3]) == key) else { return };
        let (u, v, p) = (triangle[side], triangle[(side + 1) % 3], triangle[(side + 2) % 3]);
        let Some(q) = mesh.triangles[second].into_iter().find(|&vertex| vertex != u && vertex != v) else { return };
        let across = sorted_edge(p, q);
        if p == q || self.edges.contains_key(&across) || records.contains_key(&across) || added.contains(&across) {
            return;
        }
        let at = |vertex: u32| mesh.positions[vertex as usize];
        if corner_angle(at(u), at(p), at(v)) + corner_angle(at(u), at(q), at(v)) <= std::f64::consts::PI + 1e-6 {
            return;
        }
        let before = add3(triangle_cross(mesh, triangle), triangle_cross(mesh, mesh.triangles[second]));
        let (one, other) = ([p, u, q], [q, v, p]);
        if dot3(triangle_cross(mesh, one), before) <= 0.0 || dot3(triangle_cross(mesh, other), before) <= 0.0 {
            return;
        }
        mesh.triangles[first] = one;
        mesh.triangles[second] = other;
        self.edges.remove(&key);
        added.remove(&key);
        self.edges.insert(across, vec![first as u32, second as u32]);
        added.insert(across);
        self.replace_face(u, q, second, first);
        self.replace_face(v, p, first, second);
        self.flips.extend([(p, u), (u, q), (q, v), (v, p)]);
        self.flipped += 1;
    }

    fn node(&mut self, vertex: u32) -> u32 {
        let next = self.nodes.len() as u32;
        let node = *self.node_of.entry(vertex).or_insert(next);
        if node == next {
            self.nodes.push(vertex);
            self.around.push(Vec::new());
        }
        node
    }

    /// 🕸️ Rows the Laplacian is taken over: the new vertices, and for the thin plate the boundary too.
    fn rows(&self) -> usize {
        self.added_vertices.len() + if self.thin_plate { self.boundary.len() } else { 0 }
    }

    fn laplacian(&self, values: &[[f64; 3]], node: usize) -> [f64; 3] {
        self.around[node].iter().fold([0.0; 3], |sum, &(other, weight)| add3(sum, scale3(sub3(values[node], values[other as usize]), weight)))
    }

    /// 📐️ Adds one triangle's cotangents to the weights of its edges and its area to its corners.
    fn weigh(&mut self, mesh: &TriMesh, triangle: [u32; 3]) {
        let doubled = norm3(triangle_cross(mesh, triangle));
        let corners = triangle.map(|vertex| mesh.positions[vertex as usize]);
        let longest = (0..3).map(|side| dot3(sub3(corners[(side + 1) % 3], corners[side]), sub3(corners[(side + 1) % 3], corners[side]))).fold(0.0, f64::max);
        if doubled <= 1e-12 * longest {
            return;
        }
        let nodes = triangle.map(|vertex| self.node_of.get(&vertex).copied());
        for side in 0..3 {
            let (a, b, c) = (side, (side + 1) % 3, (side + 2) % 3);
            let half = dot3(sub3(corners[a], corners[c]), sub3(corners[b], corners[c])) / doubled / 2.0;
            if let Some(node) = nodes[c] {
                self.areas[node as usize] += doubled / 6.0;
            }
            for (from, to) in [(nodes[a], nodes[b]), (nodes[b], nodes[a])] {
                if let (Some(from), Some(to)) = (from, to) {
                    if let Some(entry) = self.around[from as usize].iter_mut().find(|entry| entry.0 == to) {
                        entry.1 += half;
                    }
                }
            }
        }
    }

    /// 🧮️ Starts one multiplication of the system with `value`.
    fn multiply(&mut self) {
        self.cursor = 0;
        self.phase = if self.thin_plate { PatchPhase::Spread } else { PatchPhase::Gather };
    }

    /// 🧮️ One conjugate-gradient step over the finished product; the first one only sets up residual and direction.
    fn step(&mut self, mesh: &mut TriMesh) {
        let free = self.added_vertices.len();
        let squares = |vectors: &[[f64; 3]]| vectors.iter().fold([0.0; 3], |sum: [f64; 3], v| std::array::from_fn(|axis| sum[axis] + v[axis] * v[axis]));
        if self.residual.is_empty() {
            self.residual = self.product[..free].iter().map(|&value| scale3(value, -1.0)).collect();
            self.direction = self.residual.clone();
            self.energy = squares(&self.residual);
            self.start_energy = self.energy.iter().sum();
        } else {
            let curvature = self.direction.iter().zip(&self.product).fold([0.0; 3], |sum: [f64; 3], (d, q)| std::array::from_fn(|axis| sum[axis] + d[axis] * q[axis]));
            let along: [f64; 3] = std::array::from_fn(|axis| if curvature[axis] > 0.0 { self.energy[axis] / curvature[axis] } else { 0.0 });
            for index in 0..free {
                for axis in 0..3 {
                    self.solution[index][axis] += along[axis] * self.direction[index][axis];
                    self.residual[index][axis] -= along[axis] * self.product[index][axis];
                }
            }
            let energy = squares(&self.residual);
            for index in 0..free {
                for axis in 0..3 {
                    let keep = if self.energy[axis] > 0.0 { energy[axis] / self.energy[axis] } else { 0.0 };
                    self.direction[index][axis] = self.residual[index][axis] + keep * self.direction[index][axis];
                }
            }
            self.energy = energy;
            self.iteration += 1;
        }
        if self.iteration == FAIRING_ITERATIONS || self.energy.iter().sum::<f64>() <= FAIRING_TOLERANCE * self.start_energy {
            for (&vertex, &position) in self.added_vertices.iter().zip(&self.solution) {
                mesh.positions[vertex as usize] = position;
            }
            self.phase = PatchPhase::Done;
            return;
        }
        self.value.iter_mut().for_each(|value| *value = [0.0; 3]);
        self.value[..free].copy_from_slice(&self.direction);
        self.multiply();
    }

    /// ⏭️ One unit: a triangle, a flip, an edge or a few vertices of the fairing; `true` once the patch is done.
    pub fn advance(&mut self, mesh: &mut TriMesh, records: &BTreeMap<(u32, u32), BoundedEdgeRecord>, neighbours: &BTreeMap<u32, Vec<u32>>, added: &mut BTreeSet<(u32, u32)>) -> bool {
        match self.phase {
            PatchPhase::Index => {
                if self.cursor < mesh.triangles.len() {
                    let triangle = mesh.triangles[self.cursor];
                    for side in 0..3 {
                        self.edges.entry(sorted_edge(triangle[side], triangle[(side + 1) % 3])).or_default().push(self.cursor as u32);
                    }
                    self.cursor += 1;
                } else {
                    self.cursor = self.start;
                    self.phase = PatchPhase::Split;
                }
            }
            PatchPhase::Split => {
                if let Some(edge) = self.flips.pop_front() {
                    self.flip(mesh, edge, records, added);
                } else if self.cursor < mesh.triangles.len() {
                    self.cursor += 1;
                    self.split_face(mesh, self.cursor - 1);
                } else if self.split {
                    self.split = false;
                    self.cursor = self.start;
                } else {
                    self.cursor = 0;
                    self.phase = if self.added_vertices.is_empty() { PatchPhase::Done } else { PatchPhase::Surroundings };
                }
            }
            PatchPhase::Surroundings => {
                let count = self.boundary.len();
                if self.cursor == count {
                    self.thin_plate = self.outward_edges * 4 >= count * 3 && self.cosines >= CURVED_PATCH_MINIMUM_COSINE * count as f64;
                    for index in 0..self.added_vertices.len() {
                        let vertex = self.added_vertices[index];
                        self.node(vertex);
                    }
                    for index in 0..count {
                        let vertex = self.boundary[index];
                        self.node(vertex);
                    }
                    self.edge_key = self.edges.keys().next().copied();
                    self.cursor = 0;
                    self.phase = PatchPhase::Stencil;
                    return false;
                }
                let (a, b) = (self.boundary[self.cursor], self.boundary[(self.cursor + 1) % count]);
                self.cursor += 1;
                let Some(&face) = records.get(&sorted_edge(a, b)).and_then(|record| record.faces.first()) else { return false };
                let triangle = mesh.triangles[face as usize];
                let Some(third) = triangle.into_iter().find(|&vertex| vertex != a && vertex != b) else { return false };
                let in_plane = |point: [f64; 3]| {
                    let from = sub3(point, self.centroid);
                    norm3(sub3(from, scale3(self.normal, dot3(from, self.normal))))
                };
                let middle = scale3(add3(mesh.positions[a as usize], mesh.positions[b as usize]), 0.5);
                if in_plane(mesh.positions[third as usize]) > in_plane(middle) {
                    self.outward_edges += 1;
                }
                self.cosines += dot3(normalize3(triangle_cross(mesh, triangle)), self.normal).abs();
            }
            PatchPhase::Stencil => {
                let held = self.added_vertices.len() + self.boundary.len();
                if let Some(key) = self.edge_key {
                    for (vertex, other) in [(key.0, key.1), (key.1, key.0)] {
                        if let Some(&node) = self.node_of.get(&vertex) {
                            let other = self.node(other);
                            self.around[node as usize].push((other, 0.0));
                        }
                    }
                    self.edge_key = self.edges.range((std::ops::Bound::Excluded(key), std::ops::Bound::Unbounded)).next().map(|(next, _)| *next);
                } else if self.cursor < held {
                    let vertex = self.nodes[self.cursor];
                    for index in 0..neighbours.get(&vertex).map_or(0, Vec::len) {
                        let neighbour = neighbours[&vertex][index];
                        if let Some(record) = records.get(&sorted_edge(vertex, neighbour)) {
                            self.flanks.extend(record.faces.iter().copied());
                        }
                        let other = self.node(neighbour);
                        self.around[self.cursor].push((other, 0.0));
                    }
                    self.around[self.cursor].sort_unstable_by_key(|entry| entry.0);
                    self.around[self.cursor].dedup_by_key(|entry| entry.0);
                    self.cursor += 1;
                } else {
                    self.areas = vec![0.0; self.nodes.len()];
                    self.cursor = self.start;
                    self.phase = PatchPhase::Weights;
                }
            }
            PatchPhase::Weights => {
                if let Some(face) = self.flanks.pop_first() {
                    self.weigh(mesh, mesh.triangles[face as usize]);
                } else if self.cursor < mesh.triangles.len() {
                    let triangle = mesh.triangles[self.cursor];
                    self.weigh(mesh, triangle);
                    self.cursor += 1;
                } else {
                    self.around.iter_mut().flatten().for_each(|entry| entry.1 = entry.1.max(FAIRING_MINIMUM_WEIGHT));
                    self.value = self.nodes.iter().map(|&vertex| mesh.positions[vertex as usize]).collect();
                    self.spread = vec![[0.0; 3]; self.nodes.len()];
                    self.product = vec![[0.0; 3]; self.added_vertices.len()];
                    self.solution = self.value[..self.added_vertices.len()].to_vec();
                    self.multiply();
                }
            }
            PatchPhase::Spread => {
                let end = (self.cursor + FAIRING_VERTICES_PER_UNIT).min(self.rows());
                for node in self.cursor..end {
                    self.spread[node] = scale3(self.laplacian(&self.value, node), 1.0 / self.areas[node].max(f64::MIN_POSITIVE));
                }
                self.cursor = end;
                if end == self.rows() {
                    self.cursor = 0;
                    self.phase = PatchPhase::Gather;
                }
            }
            PatchPhase::Gather => {
                let free = self.added_vertices.len();
                let end = (self.cursor + FAIRING_VERTICES_PER_UNIT).min(free);
                for node in self.cursor..end {
                    self.product[node] = self.laplacian(if self.thin_plate { &self.spread } else { &self.value }, node);
                }
                self.cursor = end;
                if end == free {
                    self.phase = PatchPhase::Step;
                }
            }
            PatchPhase::Step => self.step(mesh),
            PatchPhase::Done => return true,
        }
        self.phase == PatchPhase::Done
    }
}
// #endregion 🔖️PatchRefinement

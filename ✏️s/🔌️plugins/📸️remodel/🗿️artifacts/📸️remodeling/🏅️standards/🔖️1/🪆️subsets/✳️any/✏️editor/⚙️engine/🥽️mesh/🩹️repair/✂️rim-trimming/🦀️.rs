//! ✂️ Rim trimming of an open surface: the ragged triangles at its boundary go and the boundary curve is smoothed. Surface
//! without observation never reaches it (the extraction's weight floor), so nothing observed is cut for being seen by few. See [`super`].

use super::*;

// #region 🔖️RimTrimming
/// ✂️ Rounds of removing triangles that hang on the surface by one edge or none; each shortens a spike by one triangle.
const RIM_TRIM_PASSES: usize = 3;
/// 〰️ Shortest boundary loop that is smoothed: a shorter one is a shape of its own, not a frayed edge.
const RIM_SMOOTH_MINIMUM_LOOP: u32 = 12;
/// 〰️ Shrink and inflate factors of the boundary curve's smoothing, a pair without shrinkage (Taubin 1995).
const RIM_SMOOTH_FACTORS: [f64; 2] = [0.5, -0.53];
/// 〰️ One pass that counts each loop's vertices, then twenty pairs of smoothing passes.
const RIM_SMOOTH_PASSES: usize = 41;

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum BoundedRimPhase {
    Edges,
    Ears,
    Collect,
    Smooth,
    Compact,
    Done,
}

/// ✂️ Resumable trim of an open surface's rim: one triangle, edge record or boundary vertex per unit.
#[derive(semio_framework_value::RetireOwned)]
pub struct BoundedRimPreparation {
    phase: BoundedRimPhase,
    cursor: usize,
    pass: usize,
    edges: BoundedEdgePreparation,
    edge_key: Option<(u32, u32)>,
    kept: Vec<[u32; 3]>,
    neighbours: BTreeMap<u32, Vec<u32>>,
    loops: Option<DisjointSet>,
    loop_sizes: BTreeMap<u32, u32>,
    vertex: Option<u32>,
    moved: Vec<(u32, [f64; 3])>,
    weld: BoundedWeldPreparation,
}

impl BoundedRimPreparation {
    pub fn new() -> Self {
        Self { phase: BoundedRimPhase::Edges, cursor: 0, pass: 0, edges: BoundedEdgePreparation::new(), edge_key: None, kept: Vec::new(), neighbours: BTreeMap::new(), loops: None, loop_sizes: BTreeMap::new(), vertex: None, moved: Vec::new(), weld: BoundedWeldPreparation::new() }
    }

    pub fn advance(&mut self, mesh: &mut TriMesh, item_budget: usize) -> bool {
        for _ in 0..item_budget.max(1) {
            match self.phase {
                BoundedRimPhase::Edges => {
                    if self.edges.advance(mesh, 1) {
                        self.cursor = 0;
                        self.phase = BoundedRimPhase::Ears;
                    }
                }
                BoundedRimPhase::Ears => {
                    let Some(&triangle) = mesh.triangles.get(self.cursor) else {
                        self.cursor = 0;
                        if self.kept.len() < mesh.triangles.len() && self.pass < RIM_TRIM_PASSES {
                            mesh.triangles = std::mem::take(&mut self.kept);
                            self.pass += 1;
                            self.edges = BoundedEdgePreparation::new();
                            self.phase = BoundedRimPhase::Edges;
                        } else {
                            self.kept.clear();
                            self.loops = Some(DisjointSet::new(mesh.positions.len()));
                            self.edge_key = self.edges.records.keys().next().copied();
                            self.phase = BoundedRimPhase::Collect;
                        }
                        continue;
                    };
                    let mut open = 0;
                    for side in 0..3 {
                        let (a, b) = (triangle[side], triangle[(side + 1) % 3]);
                        if self.edges.records.get(&sorted_edge(a, b)).is_some_and(|record| record.faces.len() == 1) {
                            open += 1;
                        }
                    }
                    if open < 2 || self.pass == RIM_TRIM_PASSES {
                        self.kept.push(triangle);
                    }
                    self.cursor += 1;
                }
                BoundedRimPhase::Collect => {
                    let Some(key) = self.edge_key else {
                        self.vertex = None;
                        self.pass = 0;
                        self.phase = BoundedRimPhase::Smooth;
                        continue;
                    };
                    if self.edges.records.get(&key).is_some_and(|record| record.faces.len() == 1) {
                        self.neighbours.entry(key.0).or_default().push(key.1);
                        self.neighbours.entry(key.1).or_default().push(key.0);
                        if let Some(loops) = self.loops.as_mut() {
                            loops.union(key.0, key.1);
                        }
                    }
                    self.edge_key = self.edges.records.range((std::ops::Bound::Excluded(key), std::ops::Bound::Unbounded)).next().map(|(next, _)| *next);
                }
                BoundedRimPhase::Smooth => {
                    if self.pass == RIM_SMOOTH_PASSES || self.neighbours.is_empty() {
                        self.cursor = 0;
                        self.kept.clear();
                        self.phase = BoundedRimPhase::Compact;
                        continue;
                    }
                    let next = match self.vertex {
                        Some(vertex) => self.neighbours.range((std::ops::Bound::Excluded(vertex), std::ops::Bound::Unbounded)).next(),
                        None => self.neighbours.iter().next(),
                    };
                    let Some((&vertex, around)) = next else {
                        for (vertex, position) in self.moved.drain(..) {
                            mesh.positions[vertex as usize] = position;
                        }
                        self.vertex = None;
                        self.pass += 1;
                        continue;
                    };
                    self.vertex = Some(vertex);
                    let Some(loops) = self.loops.as_mut() else { continue };
                    let root = loops.find(vertex);
                    if self.pass == 0 {
                        *self.loop_sizes.entry(root).or_insert(0) += 1;
                    } else if let [first, second] = around[..] {
                        if self.loop_sizes.get(&root).is_some_and(|&size| size >= RIM_SMOOTH_MINIMUM_LOOP) {
                            let position = mesh.positions[vertex as usize];
                            let middle = scale3(add3(mesh.positions[first as usize], mesh.positions[second as usize]), 0.5);
                            self.moved.push((vertex, add3(position, scale3(sub3(middle, position), RIM_SMOOTH_FACTORS[(self.pass - 1) % 2]))));
                        }
                    }
                }
                BoundedRimPhase::Compact => {
                    if self.weld.advance(mesh, 1) {
                        self.phase = BoundedRimPhase::Done;
                    }
                }
                BoundedRimPhase::Done => return true,
            }
        }
        self.phase == BoundedRimPhase::Done
    }

    /// 🧵️ Installs the vertices the trimmed surface still uses.
    pub fn finish(self, mesh: &mut TriMesh) {
        self.weld.finish(mesh);
    }
}
// #endregion 🔖️RimTrimming

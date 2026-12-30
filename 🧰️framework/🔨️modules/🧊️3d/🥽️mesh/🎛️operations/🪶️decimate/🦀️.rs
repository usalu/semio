//! 🪶️ Decimation by edge collapse under the quadric error metric (Garland and Heckbert), keeping borders and seams.
//! @see <https://www.cs.cmu.edu/~garland/Papers/quadrics.pdf>

use super::stepping::{complete, Fuel, Stepped};
use super::polygon::{cross, dot, key, length, lerp, sub, unit, Corner, EdgeKey, Point, Poly};
use super::{MeshFault, MeshOperationResult, MeshSelection};
use semio_framework_3d_mesh_document::HalfedgeMesh;
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};
use std::sync::Arc;

/// 🪶️ The share of triangles to keep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecimateParams {
    pub ratio: f32,
}

impl Default for DecimateParams {
    fn default() -> Self {
        Self { ratio: 0.5 }
    }
}

/// 🧮️ The upper triangle of a symmetric 4x4 error quadric.
#[derive(Clone, Copy, Default)]
struct Quadric([f64; 10]);

impl Quadric {
    fn plane(normal: Point, point: Point, weight: f64) -> Self {
        let [a, b, c] = normal;
        let d = -dot(normal, point);
        Self([a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].map(|v| v * weight))
    }

    fn plus(self, other: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + other.0[i]))
    }

    fn error(&self, [x, y, z]: Point) -> f64 {
        let [aa, ab, ac, ad, bb, bc, bd, cc, cd, dd] = self.0;
        aa * x * x + 2.0 * ab * x * y + 2.0 * ac * x * z + 2.0 * ad * x + bb * y * y + 2.0 * bc * y * z + 2.0 * bd * y + cc * z * z + 2.0 * cd * z + dd
    }

    fn minimum(&self) -> Option<Point> {
        let [aa, ab, ac, ad, bb, bc, bd, cc, cd, _] = self.0;
        let rows = [[aa, ab, ac], [ab, bb, bc], [ac, bc, cc]];
        let det = dot(rows[0], cross(rows[1], rows[2]));
        if det.abs() < 1e-9 {
            return None;
        }
        let rhs = [-ad, -bd, -cd];
        let columns = [cross(rows[1], rows[2]), cross(rows[2], rows[0]), cross(rows[0], rows[1])];
        Some(std::array::from_fn(|i| (columns[0][i] * rhs[0] + columns[1][i] * rhs[1] + columns[2][i] * rhs[2]) / det))
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Candidate {
    cost: Reverse<Ordered>,
    edge: Reverse<EdgeKey>,
    stamps: (u32, u32),
}

#[derive(PartialEq, PartialOrd)]
struct Ordered(f64);

impl Eq for Ordered {}

impl Ord for Ordered {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

struct Collapser<'a> {
    poly: Poly<'a>,
    alive: Vec<bool>,
    around: Vec<BTreeSet<usize>>,
    quadrics: Vec<Quadric>,
    stamps: Vec<u32>,
    border: Vec<bool>,
    features: BTreeSet<EdgeKey>,
}

impl Collapser<'_> {
    fn neighbours(&self, v: usize) -> BTreeSet<usize> {
        self.around[v].iter().flat_map(|&f| self.poly.faces[f].loop_of().collect::<Vec<_>>()).filter(|&w| w != v).collect()
    }

    /// 📍️ Where the collapsed vertex goes and what it costs; a feature vertex pulls the target onto itself.
    fn target(&self, a: usize, b: usize) -> (Point, f64, f32) {
        let quadric = self.quadrics[a].plus(self.quadrics[b]);
        let (pa, pb) = (self.poly.points[a], self.poly.points[b]);
        let along = self.features.contains(&key(a, b));
        let fixed = match (self.border[a], self.border[b]) {
            (true, false) => Some((pa, 0.0)),
            (false, true) => Some((pb, 1.0)),
            _ => None,
        };
        let candidates: Vec<(Point, f32)> = match fixed {
            Some(held) => vec![held],
            None => {
                let mut candidates = vec![(pa, 0.0), (pb, 1.0), (lerp(pa, pb, 0.5), 0.5)];
                if !along && !self.border[a] {
                    if let Some(point) = quadric.minimum().filter(|&p| length(sub(p, lerp(pa, pb, 0.5))) <= length(sub(pb, pa))) {
                        let span = sub(pb, pa);
                        let t = (dot(sub(point, pa), span) / dot(span, span).max(1e-18)).clamp(0.0, 1.0);
                        candidates.push((point, t as f32));
                    }
                }
                candidates
            }
        };
        candidates.into_iter().map(|(p, t)| (p, quadric.error(p), t)).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or((pa, f64::MAX, 0.0))
    }

    fn allowed(&self, a: usize, b: usize, target: Point) -> bool {
        let shared: Vec<usize> = self.around[a].intersection(&self.around[b]).copied().collect();
        if shared.is_empty() || (self.border[a] && self.border[b] && !self.features.contains(&key(a, b))) {
            return false;
        }
        let common = self.neighbours(a).intersection(&self.neighbours(b)).count();
        if common != shared.len() {
            return false;
        }
        [a, b].iter().flat_map(|&v| self.around[v].iter()).filter(|f| !shared.contains(f)).all(|&f| {
            let face = &self.poly.faces[f];
            let before: Vec<Point> = face.loop_of().map(|v| self.poly.points[v]).collect();
            let after: Vec<Point> = face.loop_of().map(|v| if v == a || v == b { target } else { self.poly.points[v] }).collect();
            let normal = |p: &[Point]| unit(cross(sub(p[1], p[0]), sub(p[2], p[0])));
            let turned = normal(&after);
            turned != [0.0; 3] && dot(normal(&before), turned) > 0.2
        })
    }

    fn collapse(&mut self, a: usize, b: usize, target: Point, t: f32) -> usize {
        let shared: Vec<usize> = self.around[a].intersection(&self.around[b]).copied().collect();
        let mut wedges: Vec<(Corner, Corner)> = Vec::new();
        for &f in &shared {
            let face = &self.poly.faces[f];
            let corner = |v: usize| face.corners.iter().find(|c| c.vertex == v).cloned();
            if let (Some(x), Some(y)) = (corner(a), corner(b)) {
                wedges.push((x, y));
            }
        }
        for &f in &shared {
            self.alive[f] = false;
            let vertices: Vec<usize> = self.poly.faces[f].loop_of().collect();
            for v in vertices {
                self.around[v].remove(&f);
            }
        }
        let origin = super::polygon::blend(&[(&self.poly.origins[a], 1.0 - t), (&self.poly.origins[b], t)]);
        self.poly.origins[a] = origin;
        self.poly.points[a] = target;
        let moved: Vec<usize> = self.around[a].union(&self.around[b]).copied().collect();
        for &f in &moved {
            let face = &mut self.poly.faces[f];
            face.dirty = true;
            for corner in &mut face.corners {
                if corner.vertex != a && corner.vertex != b {
                    continue;
                }
                let own = corner.vertex;
                if let Some((x, y)) = wedges.iter().find(|(x, y)| if own == a { x.uv == corner.uv } else { y.uv == corner.uv }) {
                    let mixed = Poly::mix(x, y, t, a);
                    corner.uv = mixed.uv;
                    corner.from = mixed.from;
                }
                corner.vertex = a;
            }
        }
        let incoming: Vec<usize> = self.around[b].iter().copied().collect();
        self.around[a].extend(incoming);
        self.around[b].clear();
        self.border[a] |= self.border[b];
        self.quadrics[a] = self.quadrics[a].plus(self.quadrics[b]);
        let carried: Vec<EdgeKey> = self.features.iter().copied().filter(|&(x, y)| x == b || y == b).collect();
        for (x, y) in carried {
            self.features.remove(&(x, y));
            let other = if x == b { y } else { x };
            if other != a {
                self.features.insert(key(a, other));
            }
        }
        self.stamps[a] += 1;
        self.stamps[b] += 1;
        shared.len()
    }
}

/// 🔥️ Queue entries examined per unit of fuel; a collapse costs far more than one element of a linear pass.
const DECIMATE_POPS_PER_UNIT: usize = 32;

/// 🪶️ Collapses the cheapest edges until the selected share of triangles remains.
pub fn decimate(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &DecimateParams) -> MeshOperationResult {
    complete(async |fuel: &Fuel| decimate_steps(fuel, mesh, selection, params).await)
}

/// 🪜️ [`decimate`] as a stepped operation.
pub fn decimate_stepped(mesh: Arc<HalfedgeMesh>, selection: MeshSelection, params: DecimateParams) -> Stepped<MeshOperationResult> {
    Stepped::new(|fuel| async move { decimate_steps(&fuel, &mesh, &selection, &params).await })
}

/// ➕️ Queues the collapse of one edge unless an end is frozen.
fn queue_edge(state: &Collapser<'_>, queue: &mut BinaryHeap<Candidate>, frozen: &BTreeSet<usize>, a: usize, b: usize) {
    if frozen.contains(&a) || frozen.contains(&b) {
        return;
    }
    let (a, b) = key(a, b);
    let (_, cost, _) = state.target(a, b);
    queue.push(Candidate { cost: Reverse(Ordered(cost + 1e-9 * length(sub(state.poly.points[a], state.poly.points[b])))), edge: Reverse((a, b)), stamps: (state.stamps[a], state.stamps[b]) });
}

async fn decimate_steps(fuel: &Fuel, mesh: &HalfedgeMesh, selection: &MeshSelection, params: &DecimateParams) -> MeshOperationResult {
    if !(params.ratio > 0.0 && params.ratio < 1.0) {
        return Err(MeshFault::InvalidParameter);
    }
    let chosen_faces = if selection.is_empty() || *selection == MeshSelection::All {
        None
    } else {
        Some(Poly::load_stepped(fuel, mesh).await.faces_of(selection)?)
    };
    let triangulated = match super::cut::triangulate_steps(fuel, mesh, chosen_faces.as_ref().map_or(&MeshSelection::All, |_| selection)).await {
        Ok(edit) => Some(edit),
        Err(MeshFault::NoChange) => None,
        Err(fault) => return Err(fault),
    };
    let (base, selected): (&HalfedgeMesh, Option<BTreeSet<usize>>) = match &triangulated {
        Some(edit) => (&edit.mesh, chosen_faces.as_ref().map(|_| match &edit.selection {
            MeshSelection::Faces(ids) => ids.iter().map(|id| id.0 as usize).collect(),
            _ => BTreeSet::new(),
        })),
        None => (mesh, chosen_faces.map(|faces| faces.into_iter().collect())),
    };
    let poly = Poly::load_stepped(fuel, base).await;
    let adjacency = poly.edge_faces_stepped(fuel).await;
    let mut frozen: BTreeSet<usize> = selected.as_ref().map_or_else(BTreeSet::new, |set| (0..poly.faces.len()).filter(|f| !set.contains(f)).flat_map(|f| poly.faces[f].loop_of().collect::<Vec<_>>()).collect());
    let mut features = BTreeSet::new();
    let mut quadrics = vec![Quadric::default(); poly.points.len()];
    for f in 0..poly.faces.len() {
        fuel.at(f).await;
        let normal = poly.normal(f);
        for v in poly.faces[f].loop_of() {
            quadrics[v] = quadrics[v].plus(Quadric::plane(normal, poly.points[v], 1.0));
        }
    }
    let mut border = vec![false; poly.points.len()];
    for (index, (&(a, b), faces)) in adjacency.iter().enumerate() {
        fuel.at(index).await;
        let seam = faces.iter().any(|&(f, j)| poly.faces[f].corners[j].edge.is_some_and(|h| base.is_uv_seam(semio_framework_3d_mesh_document::EdgeId(h))));
        let outside = selected.as_ref().is_some_and(|set| faces.iter().any(|(f, _)| !set.contains(f)));
        if seam {
            frozen.extend([a, b]);
        } else if faces.len() == 2 && !outside {
            continue;
        }
        features.insert((a, b));
        border[a] = true;
        border[b] = true;
        for &(f, _) in faces {
            let side = unit(cross(sub(poly.points[b], poly.points[a]), poly.normal(f)));
            let quadric = Quadric::plane(side, poly.points[a], 1000.0);
            quadrics[a] = quadrics[a].plus(quadric);
            quadrics[b] = quadrics[b].plus(quadric);
        }
    }
    let count = selected.as_ref().map_or(poly.faces.len(), BTreeSet::len);
    let goal = ((count as f32 * params.ratio).ceil() as usize).max(1);
    let around = poly.vertex_faces_stepped(fuel).await.into_iter().map(|faces| faces.into_iter().collect()).collect();
    let mut state = Collapser { alive: vec![true; poly.faces.len()], around, quadrics, stamps: vec![0; poly.points.len()], border, features, poly };
    let mut queue = BinaryHeap::new();
    for (index, &(a, b)) in adjacency.keys().enumerate() {
        fuel.at(index).await;
        queue_edge(&state, &mut queue, &frozen, a, b);
    }
    let mut remaining = count;
    let mut popped = 0;
    while remaining > goal {
        fuel.every(popped, DECIMATE_POPS_PER_UNIT).await;
        popped += 1;
        let Some(candidate) = queue.pop() else { break };
        let (a, b) = candidate.edge.0;
        if candidate.stamps != (state.stamps[a], state.stamps[b]) {
            continue;
        }
        let (target, _, t) = state.target(a, b);
        if !state.allowed(a, b, target) {
            continue;
        }
        remaining -= state.collapse(a, b, target, t).min(remaining);
        for w in state.neighbours(a) {
            queue_edge(&state, &mut queue, &frozen, a, w);
        }
    }
    if remaining == count {
        return Err(MeshFault::NoChange);
    }
    let Collapser { mut poly, alive, .. } = state;
    let mut index = 0;
    poly.faces.retain(|_| {
        index += 1;
        alive[index - 1]
    });
    poly.finish_stepped(fuel, MeshSelection::Faces(Vec::new())).await
}

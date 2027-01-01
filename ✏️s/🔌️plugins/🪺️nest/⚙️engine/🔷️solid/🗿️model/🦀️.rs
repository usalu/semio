//! 🗿️ The compiled problem: every allowed orientation of every part as a solid, and every
//! container kind as interior, hull and obstacles.

use crate::math::{add, compose, cross, dot, matrix, normalized, rotate, sub, Aabb, Quat, IDENTITY, V3};
use crate::problem::{ContainerShape, OrientationPolicy, SpatialProblem, SpatialShape};
use crate::shape::{Solid, EPS};
use semio_s_plugin_nest_foundation::{InstanceId, Rng};
use std::sync::{Arc, OnceLock};

const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;
const FREE_SAMPLES: usize = 24;

/// 🔄️ One rotation a part may take and the solid it yields.
#[derive(Clone, Debug)]
pub struct Orientation {
    pub rotation: Quat,
    pub bounds: Aabb,
    pub boxy: bool,
    pub volume: f64,
    compiled: OnceLock<Arc<Solid>>,
}

impl Orientation {
    /// 🧊️ The solid at this rotation, compiled on first use.
    #[inline]
    pub fn solid(&self, shape: &SpatialShape) -> &Arc<Solid> {
        self.compiled.get_or_init(|| Arc::new(Solid::new(shape, self.rotation)))
    }

    /// ♻️ The solid, when it has been compiled.
    #[inline]
    pub fn compiled(&self) -> Option<&Arc<Solid>> {
        self.compiled.get()
    }

    fn new_box(size: V3, rotation: Quat) -> Self {
        let m = matrix(rotation);
        let half: V3 = std::array::from_fn(|i| 0.5 * dot(m[i].map(f64::abs), size));
        let bounds = Aabb { min: half.map(|v| -v), max: half };
        let boxy = m.iter().flatten().all(|&v| v == 0.0 || v.abs() == 1.0);
        let volume = size[0] * size[1] * size[2];
        Self { rotation, bounds, boxy, volume, compiled: OnceLock::new() }
    }
}

#[cfg(test)]
thread_local! { static ENCLOSED_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

/// 🫙️ A container kind ready for tests.
#[derive(Clone, Debug)]
pub struct Bin {
    /// 📦️ Bounding box of the usable volume, wall clearance applied for box containers.
    pub interior: Aabb,
    pub round: Option<(f64, f64)>,
    pub hull: Option<Arc<Solid>>,
    pub obstacles: Vec<(Arc<Solid>, V3)>,
    pub volume: f64,
}

/// 🗿️ A validated problem with its derived geometry.
#[derive(Clone, Debug)]
pub struct Model {
    pub problem: SpatialProblem,
    pub orientations: Vec<Vec<Orientation>>,
    pub bins: Vec<Bin>,
}

fn quarter_turns() -> Vec<Quat> {
    static TURNS: OnceLock<Vec<Quat>> = OnceLock::new();
    TURNS.get_or_init(|| {
        let turns = [[HALF, HALF, 0.0, 0.0], [HALF, 0.0, HALF, 0.0], [HALF, 0.0, 0.0, HALF]];
        let mut out = vec![IDENTITY];
        let mut next = 0;
        while next < out.len() {
            for t in turns {
                let q = normalized(compose(t, out[next]));
                if !out.iter().any(|&o| matrix(o) == matrix(q)) {
                    out.push(q);
                }
            }
            next += 1;
        }
        out
    }).clone()
}

fn random_rotations() -> Vec<Quat> {
    let mut rng = Rng::from_seed(0x51D3_A11F);
    let mut disc = move || loop {
        let (x, y) = (2.0 * rng.next_f64() - 1.0, 2.0 * rng.next_f64() - 1.0);
        let s = x * x + y * y;
        if s > 1e-6 && s < 1.0 {
            return (x, y, s);
        }
    };
    (0..FREE_SAMPLES)
        .map(|_| {
            let ((a, b, s), (c, d, t)) = (disc(), disc());
            let k = ((1.0 - s) / t).sqrt();
            [a, b, c * k, d * k]
        })
        .collect()
}

/// 🧭️ The rotations a policy offers, upright and axis aligned ones first.
#[inline]
pub fn rotations(policy: &OrientationPolicy) -> Vec<Quat> {
    match policy {
        OrientationPolicy::Fixed => vec![IDENTITY],
        OrientationPolicy::Upright => vec![IDENTITY, [HALF, 0.0, 0.0, HALF], [0.0, 0.0, 0.0, 1.0], [HALF, 0.0, 0.0, -HALF]],
        OrientationPolicy::Quarter => quarter_turns(),
        OrientationPolicy::List(list) => list.iter().map(|&q| normalized(q)).collect(),
        OrientationPolicy::Free => quarter_turns().into_iter().chain(random_rotations()).collect(),
    }
}

/// ✅️ Whether a rotation is one the policy permits.
#[inline]
pub fn permits(policy: &OrientationPolicy, q: Quat) -> bool {
    let m = matrix(q);
    let close = |a: &[V3; 3], b: &[V3; 3]| a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-6);
    match policy {
        OrientationPolicy::Free => true,
        OrientationPolicy::Upright => (m[2][2] - 1.0).abs() < 1e-6,
        OrientationPolicy::Quarter => m.iter().flatten().all(|v| v.abs() < 1e-6 || (v.abs() - 1.0).abs() < 1e-6),
        OrientationPolicy::Fixed => close(&m, &matrix(IDENTITY)),
        OrientationPolicy::List(list) => list.iter().any(|&o| close(&m, &matrix(o))),
    }
}

fn same_solid(a: &Orientation, b: &Orientation) -> bool {
    a.boxy && b.boxy && (0..3).all(|i| (a.bounds.size()[i] - b.bounds.size()[i]).abs() < EPS)
}

fn bin(container: &crate::problem::SpatialContainer) -> Bin {
    let wall = container.wall_clearance;
    let obstacles: Vec<(Arc<Solid>, V3)> = container.obstacles.iter().map(|o| (Arc::new(Solid::new(&o.shape, o.rotation)), o.position)).collect();
    let blocked: f64 = obstacles.iter().map(|(s, _)| s.volume).sum();
    let (interior, round, hull, volume) = match &container.shape {
        ContainerShape::Box { size } => (Aabb { min: [wall; 3], max: [size[0] - wall, size[1] - wall, size[2] - wall] }, None, None, size[0] * size[1] * size[2]),
        ContainerShape::Cylinder { radius, height } => (
            Aabb { min: [wall, wall, wall], max: [2.0 * radius - wall, 2.0 * radius - wall, height - wall] },
            Some((*radius, *radius - wall)),
            None,
            std::f64::consts::PI * radius * radius * height,
        ),
        ContainerShape::Mesh { vertices, triangles } => {
            let solid = Solid::from_mesh(vertices, triangles, IDENTITY);
            let (bounds, volume) = (solid.bounds, solid.volume);
            (bounds, None, Some(Arc::new(solid)), volume)
        }
    };
    Bin { interior, round, hull, obstacles, volume: (volume - blocked).max(0.0) }
}

fn reused_orientations(part: &crate::problem::SpatialPart, earlier: Option<&Model>) -> Option<Vec<Orientation>> {
    let same = |old: &crate::problem::SpatialPart| old.shape == part.shape && old.orientations == part.orientations && old.centre_of_mass.is_some() == part.centre_of_mass.is_some();
    let (old, i) = earlier.and_then(|model| model.problem.parts.iter().position(same).map(|i| (model, i)))?;
    Some(old.orientations[i].clone())
}

fn part_orientations(part: &crate::problem::SpatialPart) -> Vec<Orientation> {
    let SpatialShape::Box { size } = &part.shape else { unreachable!("box source") };
    let mut out: Vec<Orientation> = Vec::new();
    for rotation in rotations(&part.orientations) {
        let next = Orientation::new_box(*size, rotation);
        let symmetric = part.centre_of_mass.is_none() && out.iter().any(|old| same_solid(old, &next));
        if !symmetric { out.push(next); }
    }
    out
}

struct MeshOrientationWork {
    rotations: Vec<Quat>,
    next_rotation: usize,
    face: usize,
    matrix: [V3; 3],
    bounds: Aabb,
    volume: Option<f64>,
    volume_sum: f64,
    orientations: Vec<Orientation>,
}

/// 🧵️ Owned model input and retained previous source, prepared one part or container at a time.
pub struct ModelPreparation<S: std::borrow::Borrow<Model>> {
    problem: SpatialProblem,
    earlier: Option<S>,
    orientations: Vec<Vec<Orientation>>,
    bins: Vec<Bin>,
    mesh: Option<MeshOrientationWork>,
}

impl<S: std::borrow::Borrow<Model>> ModelPreparation<S> {
    /// 🆕️ Keeps the problem and its optional immutable prior model without copying either.
    pub fn new(problem: SpatialProblem, earlier: Option<S>) -> Self {
        Self { problem, earlier, orientations: Vec::new(), bins: Vec::new(), mesh: None }
    }

    /// 📊️ Completed and total authored part and container kinds.
    pub fn progress(&self) -> (usize, usize) {
        (self.orientations.len() + self.bins.len(), self.problem.parts.len() + self.problem.containers.len())
    }

    /// 🔺️ Completed and total triangle visits for the active mesh part, when present.
    pub fn mesh_progress(&self) -> Option<(u64, u64)> {
        let work = self.mesh.as_ref()?;
        let SpatialShape::Mesh { triangles, .. } = &self.problem.parts[self.orientations.len()].shape else { return None };
        let faces = u64::try_from(triangles.len()).unwrap_or(u64::MAX);
        let rotations = u64::try_from(work.rotations.len()).unwrap_or(u64::MAX);
        let done = u64::try_from(work.next_rotation).unwrap_or(u64::MAX).saturating_mul(faces).saturating_add(u64::try_from(work.face).unwrap_or(u64::MAX));
        Some((done, faces.saturating_mul(rotations)))
    }

    /// ⏭️ Processes at most `credits` setup items or mesh triangles; reuse and container compilation remain synchronous.
    pub fn advance(&mut self, credits: usize) -> bool {
        for _ in 0..credits {
            let earlier = self.earlier.as_ref().map(std::borrow::Borrow::borrow);
            if let Some(work) = &mut self.mesh {
                let SpatialShape::Mesh { vertices, triangles } = &self.problem.parts[self.orientations.len()].shape else { unreachable!("mesh source") };
                if let Some(triangle) = triangles.get(work.face) {
                    for &index in triangle { work.bounds.include(rotate(&work.matrix, vertices[index as usize])); }
                    if work.volume.is_none() {
                        let [a, b, c] = triangle.map(|index| sub(vertices[index as usize], vertices[0]));
                        work.volume_sum += dot(a, cross(b, c));
                    }
                    work.face += 1;
                }
                if work.face == triangles.len() {
                    let volume = *work.volume.get_or_insert_with(|| work.volume_sum.abs() / 6.0);
                    work.orientations.push(Orientation { rotation: work.rotations[work.next_rotation], bounds: work.bounds, boxy: false, volume, compiled: OnceLock::new() });
                    work.next_rotation += 1;
                    if work.next_rotation == work.rotations.len() {
                        let completed = self.mesh.take().expect("mesh work");
                        self.orientations.push(completed.orientations);
                    } else {
                        work.matrix = matrix(work.rotations[work.next_rotation]);
                        work.bounds = Aabb::EMPTY;
                        work.face = 0;
                    }
                }
            } else if self.orientations.len() < self.problem.parts.len() {
                let part = &self.problem.parts[self.orientations.len()];
                if let Some(reused) = reused_orientations(part, earlier) {
                    self.orientations.push(reused);
                } else if let SpatialShape::Mesh { vertices, .. } = &part.shape {
                    let rotations = rotations(&part.orientations);
                    if rotations.is_empty() {
                        self.orientations.push(Vec::new());
                    } else {
                        let _ = vertices[0];
                        #[cfg(test)]
                        ENCLOSED_CALLS.with(|count| count.set(count.get() + 1));
                        self.mesh = Some(MeshOrientationWork { matrix: matrix(rotations[0]), rotations, next_rotation: 0, face: 0, bounds: Aabb::EMPTY, volume: None, volume_sum: 0.0, orientations: Vec::new() });
                    }
                } else {
                    self.orientations.push(part_orientations(part));
                }
            } else if self.bins.len() < self.problem.containers.len() {
                let container = &self.problem.containers[self.bins.len()];
                self.bins.push(earlier.and_then(|model: &Model| model.problem.containers.iter().position(|old| old == container).map(|i| model.bins[i].clone())).unwrap_or_else(|| bin(container)));
            } else { return true; }
        }
        self.progress().0 == self.progress().1
    }

    /// 🏁️ Returns the completed model, or `None` if preparation has not finished.
    pub fn finish(self) -> Option<Model> {
        if self.progress().0 != self.progress().1 { return None; }
        Some(Model { problem: self.problem, orientations: self.orientations, bins: self.bins })
    }
}

/// 🧵️ Replacement geometry and its ordered physical instances, prepared under one credit budget.
pub struct RetargetModelPreparation<S: std::borrow::Borrow<Model>> {
    work: Option<ModelPreparation<S>>,
    model: Option<Model>,
    instances: Vec<InstanceId>,
    part: usize,
    copy: u32,
    geometry_total: usize,
    total: usize,
}

impl<S: std::borrow::Borrow<Model>> RetargetModelPreparation<S> {
    /// 🆕️ Retains the old model and the complete target problem.
    pub fn new(problem: SpatialProblem, earlier: Option<S>) -> Self {
        let geometry_total = problem.parts.len() + problem.containers.len();
        let total = problem.parts.iter().fold(geometry_total + problem.parts.len(), |sum, part| sum.saturating_add(part.quantity as usize));
        Self { work: Some(ModelPreparation::new(problem, earlier)), model: None, instances: Vec::new(), part: 0, copy: 0, geometry_total, total }
    }

    /// 📊️ Completed and total geometry and instance enumeration units.
    pub fn progress(&self) -> (usize, usize) {
        let geometry = self.work.as_ref().map_or(self.geometry_total, |work| work.progress().0);
        (geometry + self.instances.len() + self.part, self.total)
    }

    /// 🔺️ Triangle progress within the current mesh orientation.
    pub fn mesh_progress(&self) -> Option<(u64, u64)> { self.work.as_ref().and_then(ModelPreparation::mesh_progress) }

    /// ⏭️ Advances geometry or one ordered instance per credit.
    pub fn advance(&mut self, credits: usize) -> bool {
        for _ in 0..credits {
            if let Some(work) = &mut self.work {
                if work.advance(1) { self.model = self.work.take().and_then(ModelPreparation::finish); }
            } else if let Some(model) = &self.model {
                if self.part == model.problem.parts.len() { return true; }
                if self.copy < model.problem.parts[self.part].quantity {
                    self.instances.push(InstanceId::new(self.part as u32, self.copy));
                    self.copy += 1;
                } else {
                    self.part += 1;
                    self.copy = 0;
                }
            }
        }
        self.model.as_ref().is_some_and(|model| self.part == model.problem.parts.len())
    }

    /// 🏁️ Consumes a completed replacement and its ordered instances.
    pub fn finish(self) -> Option<(Model, Vec<InstanceId>)> {
        let model = self.model?;
        (self.part == model.problem.parts.len()).then_some((model, self.instances))
    }
}

impl Model {
    /// 🆕️ Compiles a validated problem.
    #[inline]
    pub fn new(problem: SpatialProblem) -> Self {
        Self::reusing(problem, None)
    }

    /// ♻️ Compiles a problem, taking over the geometry of parts and containers an earlier one shares.
    pub fn reusing(problem: SpatialProblem, earlier: Option<&Self>) -> Self {
        let mut preparation = ModelPreparation::new(problem, earlier);
        while !preparation.advance(usize::MAX) {}
        preparation.finish().expect("model preparation completed")
    }

    /// 🧊️ The solid of a part at any rotation, reusing a compiled one when it matches.
    #[inline]
    pub fn solid(&self, part: u32, rotation: Quat) -> Arc<Solid> {
        let m = matrix(rotation);
        match self.orientations[part as usize].iter().find(|o| matrix(o.rotation) == m) {
            Some(o) => Arc::clone(o.solid(&self.problem.parts[part as usize].shape)),
            None => Arc::new(Solid::new(&self.problem.parts[part as usize].shape, rotation)),
        }
    }

    /// 🎯️ World centre of mass of a placed part.
    #[inline]
    pub fn centre_of_mass(&self, part: u32, rotation: Quat, position: V3, solid: &Solid) -> V3 {
        match self.problem.parts[part as usize].centre_of_mass {
            Some(local) => add(rotate(&matrix(rotation), local), position),
            None => add(solid.centroid, position),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

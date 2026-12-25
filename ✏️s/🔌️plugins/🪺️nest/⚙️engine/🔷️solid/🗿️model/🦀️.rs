//! 🗿️ The compiled problem: every allowed orientation of every part as a solid, and every
//! container kind as interior, hull and obstacles.

use crate::math::{add, compose, cross, dot, matrix, normalized, rotate, sub, Aabb, Quat, IDENTITY, V3};
use crate::problem::{ContainerShape, OrientationPolicy, SpatialProblem, SpatialShape};
use crate::shape::{Solid, EPS};
use semio_s_plugin_nest_foundation::Rng;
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

    fn new(shape: &SpatialShape, rotation: Quat) -> Self {
        let m = matrix(rotation);
        let mut bounds = Aabb::EMPTY;
        let (boxy, volume) = match shape {
            SpatialShape::Box { size } => {
                let half: V3 = std::array::from_fn(|i| 0.5 * dot(m[i].map(f64::abs), *size));
                bounds = Aabb { min: half.map(|v| -v), max: half };
                (m.iter().flatten().all(|&v| v == 0.0 || v.abs() == 1.0), size[0] * size[1] * size[2])
            }
            SpatialShape::Mesh { vertices, triangles } => {
                triangles.iter().flatten().for_each(|&i| bounds.include(rotate(&m, vertices[i as usize])));
                (false, enclosed(vertices, triangles))
            }
        };
        Self { rotation, bounds, boxy, volume, compiled: OnceLock::new() }
    }
}

fn enclosed(vertices: &[V3], triangles: &[[u32; 3]]) -> f64 {
    let origin = vertices[0];
    triangles.iter().map(|t| t.map(|i| sub(vertices[i as usize], origin))).map(|[a, b, c]| dot(a, cross(b, c))).sum::<f64>().abs() / 6.0
}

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
            let solid = Solid::new(&SpatialShape::Mesh { vertices: vertices.clone(), triangles: triangles.clone() }, IDENTITY);
            (solid.bounds, None, Some(Arc::new(solid.clone())), solid.volume)
        }
    };
    Bin { interior, round, hull, obstacles, volume: (volume - blocked).max(0.0) }
}

impl Model {
    /// 🆕️ Compiles a validated problem.
    #[inline]
    pub fn new(problem: SpatialProblem) -> Self {
        Self::reusing(problem, None)
    }

    /// ♻️ Compiles a problem, taking over the geometry of parts and containers an earlier one shares.
    pub fn reusing(problem: SpatialProblem, earlier: Option<&Self>) -> Self {
        let orientations = problem
            .parts
            .iter()
            .map(|part| {
                let same = |p: &crate::problem::SpatialPart| p.shape == part.shape && p.orientations == part.orientations && p.centre_of_mass.is_some() == part.centre_of_mass.is_some();
                if let Some((old, i)) = earlier.and_then(|m| m.problem.parts.iter().position(same).map(|i| (m, i))) {
                    return old.orientations[i].clone();
                }
                let mut out: Vec<Orientation> = Vec::new();
                for rotation in rotations(&part.orientations) {
                    let next = Orientation::new(&part.shape, rotation);
                    let symmetric = part.centre_of_mass.is_none() && out.iter().any(|o| same_solid(o, &next));
                    if !symmetric {
                        out.push(next);
                    }
                }
                out
            })
            .collect();
        let bins = problem
            .containers
            .iter()
            .map(|c| earlier.and_then(|m| m.problem.containers.iter().position(|o| o == c).map(|i| m.bins[i].clone())).unwrap_or_else(|| bin(c)))
            .collect();
        Self { problem, orientations, bins }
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

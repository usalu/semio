//! 📋️ The 3D nesting problem: parts, containers and rules. Lengths are millimetres, masses
//! kilograms, z points up.

use crate::math::{cross, dot, sub, Quat, V3};
use semio_s_plugin_nest_foundation::{InstanceId, NestRefusal, StockId};

/// 🧱️ Geometry of a part or obstacle. A box is centred on its local origin; mesh vertices are used
/// as given.
#[derive(Clone, Debug, PartialEq)]
pub enum SpatialShape {
    Box { size: V3 },
    Mesh { vertices: Vec<V3>, triangles: Vec<[u32; 3]> },
}

/// 🧭️ Which rotations a part may take.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum OrientationPolicy {
    Fixed,
    Upright,
    #[default]
    Quarter,
    List(Vec<Quat>),
    Free,
}

/// 🧩️ A part and how many copies of it are wanted.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialPart {
    pub shape: SpatialShape,
    pub quantity: u32,
    pub priority: i32,
    pub value: f64,
    pub mass: f64,
    /// 🎯️ Local coordinates; the volume centroid when absent.
    pub centre_of_mass: Option<V3>,
    pub orientations: OrientationPolicy,
    pub stackable: bool,
    pub max_load: Option<f64>,
    pub fragile: bool,
    pub group: Option<u32>,
    /// 🚏️ Delivery stop: lower stops are unloaded first.
    pub stop: Option<u32>,
    pub clearance: f64,
    /// 📦️ Allowed container indices; empty allows all.
    pub containers: Vec<u32>,
}

impl SpatialPart {
    /// 🆕️ A part with neutral settings.
    pub fn new(shape: SpatialShape, quantity: u32) -> Self {
        Self {
            shape,
            quantity,
            priority: 0,
            value: 0.0,
            mass: 1.0,
            centre_of_mass: None,
            orientations: OrientationPolicy::default(),
            stackable: true,
            max_load: None,
            fragile: false,
            group: None,
            stop: None,
            clearance: 0.0,
            containers: Vec::new(),
        }
    }
}

/// 🫙️ Geometry of a container. A box spans `[0, size]`, a cylinder stands on the floor with its
/// axis at `(radius, radius)`, a mesh is the closed inner surface.
#[derive(Clone, Debug, PartialEq)]
pub enum ContainerShape {
    Box { size: V3 },
    Cylinder { radius: f64, height: f64 },
    Mesh { vertices: Vec<V3>, triangles: Vec<[u32; 3]> },
}

/// 🚧️ Fixed matter inside a container.
#[derive(Clone, Debug, PartialEq)]
pub struct Obstacle {
    pub shape: SpatialShape,
    pub position: V3,
    pub rotation: Quat,
}

/// 🚪️ Face a container is loaded and unloaded through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadingSide {
    #[default]
    Top,
    PositiveX,
    NegativeX,
    PositiveY,
    NegativeY,
}

impl LoadingSide {
    /// ➡️ Axis and sign pointing out of the door.
    #[inline]
    pub const fn direction(self) -> (usize, f64) {
        match self {
            Self::Top => (2, 1.0),
            Self::PositiveX => (0, 1.0),
            Self::NegativeX => (0, -1.0),
            Self::PositiveY => (1, 1.0),
            Self::NegativeY => (1, -1.0),
        }
    }
}

/// 📦️ A container kind.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialContainer {
    pub shape: ContainerShape,
    pub obstacles: Vec<Obstacle>,
    pub quantity: u32,
    pub cost: f64,
    pub max_mass: Option<f64>,
    pub wall_clearance: f64,
    pub loading_side: LoadingSide,
}

impl SpatialContainer {
    /// 🆕️ An empty container with neutral settings.
    #[inline]
    pub fn new(shape: ContainerShape, quantity: u32) -> Self {
        Self { shape, obstacles: Vec::new(), quantity, cost: 1.0, max_mass: None, wall_clearance: 0.0, loading_side: LoadingSide::Top }
    }
}

/// 🏆️ What a better layout means once priorities are served.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpatialObjective {
    #[default]
    MinimiseHeight,
    MinimiseContainers,
    MinimiseCost,
    MaximiseValue,
    SubsetSum,
}

/// ⚖️ Largest horizontal offset of a container's cargo centre of mass from its centre, as a
/// fraction of the container's size on each axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Balance {
    pub x: f64,
    pub y: f64,
}

/// 📜️ Rules of a run.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialRules {
    pub clearance: f64,
    pub objective: SpatialObjective,
    /// 🪵️ Smallest supported share of a part's base, `0..=1`; ignored without gravity.
    pub min_support: f64,
    pub gravity: bool,
    pub balance: Option<Balance>,
    /// 🚚️ Last in, first out: parts of earlier stops never hide behind or under later ones.
    pub unload_order: bool,
    pub no_interlocking: bool,
    pub cavities: bool,
    pub work_limit: Option<u64>,
    pub target_volume: Option<f64>,
    pub search_lanes: u32,
    pub stall_rounds: u32,
}

impl SpatialRules {
    /// ⏱️ Whether the improvement budget is supported by the resident portfolio.
    pub fn supports_stall_rounds(rounds: u32) -> bool {
        (1..=10_000).contains(&rounds)
    }

    /// 🎚️ The active subset-sum volume limit.
    pub fn volume_limit(&self) -> Option<f64> {
        self.target_volume.filter(|_| self.objective == SpatialObjective::SubsetSum)
    }
}

impl Default for SpatialRules {
    fn default() -> Self {
        Self {
            clearance: 0.0,
            objective: SpatialObjective::default(),
            min_support: 0.0,
            gravity: true,
            balance: None,
            unload_order: false,
            no_interlocking: false,
            cavities: true,
            work_limit: None,
            target_volume: None,
            search_lanes: 4,
            stall_rounds: 400,
        }
    }
}

/// 📋️ Everything a run is about.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpatialProblem {
    pub parts: Vec<SpatialPart>,
    pub containers: Vec<SpatialContainer>,
    pub rules: SpatialRules,
}

/// 🔢️ Largest number of part copies or container copies of one problem.
pub const INSTANCE_LIMIT: u64 = 20_000;

fn finite_positive(v: f64) -> bool {
    v.is_finite() && v > 0.0
}

fn non_negative(v: f64) -> bool {
    v.is_finite() && v >= 0.0
}

fn shape_fault(shape: &SpatialShape) -> Option<&'static str> {
    match shape {
        SpatialShape::Box { size } => (!size.iter().all(|&v| finite_positive(v))).then_some("box size must be positive"),
        SpatialShape::Mesh { vertices, triangles } => mesh_fault(vertices, triangles, false),
    }
}

fn mesh_fault(vertices: &[V3], triangles: &[[u32; 3]], require_manifold: bool) -> Option<&'static str> {
    if triangles.len() < 4 {
        return Some("mesh needs at least four triangles");
    }
    if !vertices.iter().flatten().all(|v| v.is_finite()) {
        return Some("mesh vertex is not finite");
    }
    if triangles.iter().flatten().any(|&i| i as usize >= vertices.len()) {
        return Some("mesh index out of range");
    }
    let mut edges = std::collections::BTreeMap::new();
    let welded = weld(vertices);
    for t in triangles {
        for k in 0..3 {
            let (a, b) = (welded[t[k] as usize], welded[t[(k + 1) % 3] as usize]);
            if a != b {
                let (forward, backward) = edges.entry((a.min(b), a.max(b))).or_insert((0usize, 0usize));
                if a < b { *forward += 1; } else { *backward += 1; }
            } else if require_manifold {
                return Some("container mesh has a degenerate edge");
            }
        }
    }
    if require_manifold {
        edges.values().any(|&directions| directions != (1, 1)).then_some("container mesh is not a closed, consistently oriented surface")
    } else {
        edges.values().any(|&(forward, backward)| (forward + backward) % 2 != 0).then_some("mesh is not closed")
    }
}

/// 🥣️ Refuses target meshes without a closed, positive-volume interior.
pub fn validate_container_mesh(vertices: &[V3], triangles: &[[u32; 3]]) -> Result<(), &'static str> {
    if let Some(reason) = mesh_fault(vertices, triangles, true) {
        return Err(reason);
    }
    let origin = vertices[triangles[0][0] as usize];
    let six_volume: f64 = triangles.iter().map(|triangle| {
        let [a, b, c] = triangle.map(|index| sub(vertices[index as usize], origin));
        dot(a, cross(b, c))
    }).sum();
    if six_volume.is_finite() && six_volume != 0.0 { Ok(()) } else { Err("container mesh has no finite interior volume") }
}

fn weld(vertices: &[V3]) -> Vec<u32> {
    let mut first = std::collections::BTreeMap::new();
    vertices.iter().enumerate().map(|(i, v)| *first.entry(v.map(|c| (c * 1e6).round() as i64)).or_insert(i as u32)).collect()
}

impl SpatialProblem {
    /// ✅️ Refuses a problem no run can start on.
    pub fn validate(&self) -> Result<(), NestRefusal> {
        if self.parts.iter().all(|p| p.quantity == 0) || self.containers.iter().all(|c| c.quantity == 0) {
            return Err(NestRefusal::EmptyProblem);
        }
        let copies: u64 = self.parts.iter().map(|p| u64::from(p.quantity)).sum();
        let stocks: u64 = self.containers.iter().map(|c| u64::from(c.quantity)).sum();
        if copies > INSTANCE_LIMIT || stocks > INSTANCE_LIMIT {
            return Err(NestRefusal::TooManyInstances);
        }
        let rules = &self.rules;
        if !non_negative(rules.clearance) || !(0.0..=1.0).contains(&rules.min_support) || rules.balance.is_some_and(|b| !non_negative(b.x) || !non_negative(b.y)) {
            return Err(NestRefusal::InvalidRules { reason: "clearance, support or balance out of range" });
        }
        if !(1..=16).contains(&rules.search_lanes) || !SpatialRules::supports_stall_rounds(rules.stall_rounds) {
            return Err(NestRefusal::InvalidRules { reason: "search lanes or stall rounds out of range" });
        }
        if rules.target_volume.is_some_and(|v| !finite_positive(v)) || (rules.objective == SpatialObjective::SubsetSum && rules.target_volume.is_none()) {
            return Err(NestRefusal::InvalidRules { reason: "subset sum needs a positive target volume" });
        }
        for (i, part) in self.parts.iter().enumerate() {
            let fault = shape_fault(&part.shape)
                .or_else(|| (!non_negative(part.mass) || !non_negative(part.clearance) || !part.value.is_finite()).then_some("mass, clearance or value out of range"))
                .or_else(|| part.max_load.is_some_and(|v| !non_negative(v)).then_some("load limit out of range"))
                .or_else(|| matches!(&part.orientations, OrientationPolicy::List(l) if l.is_empty()).then_some("orientation list is empty"));
            if let Some(reason) = fault {
                return Err(NestRefusal::InvalidPart { part: i as u32, reason });
            }
        }
        for (i, c) in self.containers.iter().enumerate() {
            let fault = match &c.shape {
                ContainerShape::Box { size } => (!size.iter().all(|&v| finite_positive(v))).then_some("container size must be positive"),
                ContainerShape::Cylinder { radius, height } => (!finite_positive(*radius) || !finite_positive(*height)).then_some("cylinder size must be positive"),
                ContainerShape::Mesh { vertices, triangles } => validate_container_mesh(vertices, triangles).err(),
            }
            .or_else(|| (!non_negative(c.wall_clearance) || !non_negative(c.cost)).then_some("wall clearance or cost out of range"))
            .or_else(|| c.obstacles.iter().find_map(|o| shape_fault(&o.shape)));
            if let Some(reason) = fault {
                return Err(NestRefusal::InvalidStock { stock: i as u32, reason });
            }
        }
        Ok(())
    }

    /// 🧩️ Every part copy, in ascending order.
    #[inline]
    pub fn instances(&self) -> impl Iterator<Item = InstanceId> + '_ {
        self.parts.iter().enumerate().flat_map(|(p, part)| (0..part.quantity).map(move |c| InstanceId::new(p as u32, c)))
    }

    /// 📦️ Every container copy, in ascending order.
    #[inline]
    pub fn stocks(&self) -> impl Iterator<Item = StockId> + '_ {
        self.containers.iter().enumerate().flat_map(|(s, c)| (0..c.quantity).map(move |k| StockId::new(s as u32, k)))
    }

    /// 🔎️ Whether the instance names an existing copy.
    #[inline]
    pub fn has_instance(&self, id: InstanceId) -> bool {
        self.parts.get(id.part as usize).is_some_and(|p| id.copy < p.quantity)
    }

    /// 🔎️ Whether the stock id names an existing container copy.
    #[inline]
    pub fn has_stock(&self, id: StockId) -> bool {
        self.containers.get(id.stock as usize).is_some_and(|c| id.copy < c.quantity)
    }

    /// ↔️ Required distance between two parts.
    #[inline]
    pub fn pair_clearance(&self, a: u32, b: u32) -> f64 {
        self.rules.clearance.max(self.parts[a as usize].clearance).max(self.parts[b as usize].clearance)
    }

    /// 🚪️ Whether a part may go into a container kind.
    #[inline]
    pub fn allows(&self, part: u32, stock: u32) -> bool {
        let allowed = &self.parts[part as usize].containers;
        allowed.is_empty() || allowed.contains(&stock)
    }
}

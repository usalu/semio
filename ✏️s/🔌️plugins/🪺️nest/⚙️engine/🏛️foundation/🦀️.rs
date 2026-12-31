//! 🏛️ Vocabulary shared by the planar and spatial nesting engines: identities, holds, amendments,
//! progress, metrics, violations, refusals, layouts, deterministic randomness and trigonometry.

#[path = "📐️trig/🦀️.rs"]
pub mod trig;

#[path = "🎲️random/🦀️.rs"]
mod random;

pub use random::{Rng, SplitMix64};

/// 🏷️ One physical copy of a part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstanceId {
    pub part: u32,
    pub copy: u32,
}

impl InstanceId {
    /// 🆕️ Copy `copy` of part `part`.
    pub const fn new(part: u32, copy: u32) -> Self {
        Self { part, copy }
    }
}

/// 📦️ One physical sheet or container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StockId {
    pub stock: u32,
    pub copy: u32,
}

impl StockId {
    /// 🆕️ Copy `copy` of stock `stock`.
    pub const fn new(stock: u32, copy: u32) -> Self {
        Self { stock, copy }
    }
}

/// ✋️ Who owns a placement: the solver (`Free`) or the user (`Pinned`, `Dragged`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Hold {
    #[default]
    Free,
    Pinned,
    Dragged,
}

impl Hold {
    /// 🔒️ Whether the solver must leave the placement exactly where it is.
    pub const fn fixed(self) -> bool {
        !matches!(self, Self::Free)
    }
}

/// ✍️ A user edit applied to a running solver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Amendment<Pose> {
    Drag { instance: InstanceId, stock: StockId, pose: Pose },
    Drop { instance: InstanceId, stock: StockId, pose: Pose, pin: bool },
    Pin(InstanceId),
    Unpin(InstanceId),
    Unplace(InstanceId),
    Restore(InstanceId),
}

/// ⏭️ Outcome of one solver step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Advance {
    Working,
    Improved,
    Exhausted,
}

/// 🚦️ Solver phase.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NestPhase {
    #[default]
    Constructing,
    Improving,
    Compressing,
    Done,
}

impl NestPhase {
    /// 🔤️ Stable identifier.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Constructing => "constructing",
            Self::Improving => "improving",
            Self::Compressing => "compressing",
            Self::Done => "done",
        }
    }
}

/// 📈️ One recorded improvement of the best layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Improvement {
    pub work_units: u64,
    pub utilization: f64,
    pub used_stock: u32,
    pub used_length: f64,
}

/// 📊️ Live numbers of a nesting run; `utilization` and `used_length` describe the best layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NestMetrics {
    pub utilization: f64,
    pub used_stock: u32,
    pub used_length: f64,
    pub placed: u32,
    pub unplaced: u32,
    pub overlap: f64,
    pub phase: NestPhase,
    pub iterations: u64,
    pub work_units: u64,
    pub history: Vec<Improvement>,
}

/// 🗂️ Longest improvement history a [`NestMetrics`] keeps.
pub const HISTORY_LIMIT: usize = 256;

/// ⚖️ Whether a three-component objective beats another by more than noise.
pub fn better(a: [f64; 3], b: [f64; 3]) -> bool {
    for i in 0..3 {
        let slack = 1e-9 * (1.0 + b[i].abs());
        if a[i] < b[i] - slack { return true; }
        if a[i] > b[i] + slack { return false; }
    }
    false
}

impl NestMetrics {
    /// ➕️ Records an improvement; when full, every second older entry is dropped.
    pub fn record(&mut self, improvement: Improvement) {
        if self.history.len() >= HISTORY_LIMIT {
            let mut index = 0;
            self.history.retain(|_| {
                index += 1;
                index % 2 == 1
            });
        }
        self.history.push(improvement);
    }
}

/// 🚫️ Kind of a rule a layout breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ViolationKind {
    Overlap,
    Spacing,
    OutsideStock,
    Defect,
    QualityZone,
    Rotation,
    Mirroring,
    Grain,
    Material,
    StockNotAllowed,
    Group,
    Guillotine,
    Duplicate,
    UnknownInstance,
    UnknownStock,
    Support,
    Load,
    Fragile,
    Stackable,
    Mass,
    Volume,
    Balance,
    UnloadOrder,
    Interlocked,
}

impl ViolationKind {
    /// 🔤️ Stable identifier.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Overlap => "overlap",
            Self::Spacing => "spacing",
            Self::OutsideStock => "outside-stock",
            Self::Defect => "defect",
            Self::QualityZone => "quality-zone",
            Self::Rotation => "rotation",
            Self::Mirroring => "mirroring",
            Self::Grain => "grain",
            Self::Material => "material",
            Self::StockNotAllowed => "stock-not-allowed",
            Self::Group => "group",
            Self::Guillotine => "guillotine",
            Self::Duplicate => "duplicate",
            Self::UnknownInstance => "unknown-instance",
            Self::UnknownStock => "unknown-stock",
            Self::Support => "support",
            Self::Load => "load",
            Self::Fragile => "fragile",
            Self::Stackable => "stackable",
            Self::Mass => "mass",
            Self::Volume => "volume",
            Self::Balance => "balance",
            Self::UnloadOrder => "unload-order",
            Self::Interlocked => "interlocked",
        }
    }
}

/// ⚠️ One broken rule, naming the instances involved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub kind: ViolationKind,
    pub instances: Vec<InstanceId>,
    pub stock: Option<StockId>,
}

/// 🔀️ How a changed problem renumbers parts and stock: the value at an old index is the new index, `None` when removed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProblemMapping {
    pub parts: Vec<Option<u32>>,
    pub stock: Vec<Option<u32>>,
}

impl ProblemMapping {
    /// 🟰️ Keeps the first `parts` part and `stock` stock indices.
    pub fn identity(parts: usize, stock: usize) -> Self {
        Self { parts: (0..parts as u32).map(Some).collect(), stock: (0..stock as u32).map(Some).collect() }
    }

    /// 🏷️ The new identity of an instance.
    pub fn instance(&self, old: InstanceId) -> Option<InstanceId> {
        self.parts.get(old.part as usize).copied().flatten().map(|part| InstanceId::new(part, old.copy))
    }

    /// 📦️ The new identity of a sheet or container.
    pub fn stock(&self, old: StockId) -> Option<StockId> {
        self.stock.get(old.stock as usize).copied().flatten().map(|stock| StockId::new(stock, old.copy))
    }
}

/// 🛑️ Why an engine refuses a problem, amendment or checkpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NestRefusal {
    EmptyProblem,
    TooManyInstances,
    InvalidPart { part: u32, reason: &'static str },
    InvalidStock { stock: u32, reason: &'static str },
    InvalidRules { reason: &'static str },
    UnknownInstance(InstanceId),
    UnknownStock(StockId),
    InvalidPose(InstanceId),
    Checkpoint { reason: &'static str },
}

impl NestRefusal {
    /// 🔤️ Stable identifier.
    pub fn id(&self) -> &'static str {
        match self {
            Self::EmptyProblem => "empty-problem",
            Self::TooManyInstances => "too-many-instances",
            Self::InvalidPart { reason: "curve-tolerance-budget", .. } | Self::InvalidStock { reason: "curve-tolerance-budget", .. } => "curve-tolerance-budget",
            Self::InvalidPart { .. } => "invalid-part",
            Self::InvalidStock { .. } => "invalid-stock",
            Self::InvalidRules { .. } => "invalid-rules",
            Self::UnknownInstance(_) => "unknown-instance",
            Self::UnknownStock(_) => "unknown-stock",
            Self::InvalidPose(_) => "invalid-pose",
            Self::Checkpoint { .. } => "checkpoint",
        }
    }
}

impl std::fmt::Display for NestRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPart { part, reason } => write!(f, "{}: {part}: {reason}", self.id()),
            Self::InvalidStock { stock, reason } => write!(f, "{}: {stock}: {reason}", self.id()),
            Self::InvalidRules { reason } | Self::Checkpoint { reason } => write!(f, "{}: {reason}", self.id()),
            Self::UnknownInstance(id) => write!(f, "{}: {}/{}", self.id(), id.part, id.copy),
            Self::InvalidPose(id) => write!(f, "{}: {}/{}", self.id(), id.part, id.copy),
            Self::UnknownStock(id) => write!(f, "{}: {}/{}", self.id(), id.stock, id.copy),
            _ => f.write_str(self.id()),
        }
    }
}

impl std::error::Error for NestRefusal {}

/// 🧾️ A layout snapshot: placements sorted by instance and the instances that have none.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout<P> {
    pub placements: Vec<P>,
    pub unplaced: Vec<InstanceId>,
}

impl<P> Default for Layout<P> {
    fn default() -> Self {
        Self { placements: Vec::new(), unplaced: Vec::new() }
    }
}

/// 👁️ Borrowed view of the working layout, which may overlap mid-search.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveLayout<'a, P> {
    pub placements: &'a [P],
    pub unplaced: &'a [InstanceId],
    pub overlapping: &'a [InstanceId],
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[path = "⚖️violation-order/🦀️.rs"]
pub mod violation_order;
#[path = "💾️checkpoint/🦀️.rs"]
pub mod checkpoint;
#[path = "📋️pending/🦀️.rs"]
pub mod pending;

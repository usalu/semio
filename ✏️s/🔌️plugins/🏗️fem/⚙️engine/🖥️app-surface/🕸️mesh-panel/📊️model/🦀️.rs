//! 📊️ The plain data the shared mesh panel renders: the document's meshing and solver settings, its local mesh sizes and the mesh reports of the live session. Each FEM app maps its own snapshot and session into these views, so the builder never names a dimension.

//#region 🔖️Kinds
/// 🎯️ What a local mesh size attaches to; `Region` is the 2D spelling of `Solid`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshTargetKind {
    Node,
    Element,
    Region,
    Solid,
    Point,
}

impl MeshTargetKind {
    /// 🔑️ The `targetKind` spelling `addMeshSize` and `patchMeshSize` take.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Node => "node",
            Self::Element => "element",
            Self::Region => "region",
            Self::Solid => "solid",
            Self::Point => "point",
        }
    }

    /// 🔎️ The kind a `targetKind` key names.
    pub fn from_key(key: &str) -> Option<Self> {
        [Self::Node, Self::Element, Self::Region, Self::Solid, Self::Point].into_iter().find(|kind| kind.key() == key)
    }
}

/// 🎯️ One target kind a document offers, with the ids a size can attach to (`(id, label)`; empty for a point).
#[derive(Clone, Debug, PartialEq)]
pub struct MeshTargetChoices {
    pub kind: MeshTargetKind,
    pub options: Vec<(String, String)>,
}
//#endregion 🔖️Kinds

//#region 🔖️Settings
/// 🕸️ The meshing controls of a document as the rows show them.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshSettingsView {
    pub order: String,
    pub size: Option<f64>,
    pub min_size: f64,
    pub max_size: f64,
    pub growth_rate: f64,
    pub min_angle: f64,
    pub max_elements: usize,
    pub smoothing_iterations: u32,
    pub singularity_mode: String,
    pub corner_angle: f64,
    pub size_ratio: f64,
    pub singularity_radius: Option<f64>,
    pub point_loads: bool,
    pub point_supports: bool,
    pub adaptive_enabled: bool,
    pub target_error: f64,
    pub adaptive_iterations: u32,
    pub singular_reach: f64,
    pub pass_growth: f64,
}

/// 📏️ One local mesh size: where it attaches (`at` holds the point's coordinates), how fine and how far it grades.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshSizeView {
    pub id: String,
    pub kind: MeshTargetKind,
    pub target_id: String,
    pub at: Vec<f64>,
    pub size: f64,
    pub radius: Option<f64>,
}

/// 🧮️ The solver controls of a document, every default already resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct SolverSettingsView {
    pub solver: String,
    pub tolerance: f64,
    pub max_iterations: usize,
    pub preconditioner: String,
    pub residual_limit: f64,
    pub eigen_tolerance: f64,
    pub eigen_max_iterations: usize,
    pub formulation: Option<String>,
}
//#endregion 🔖️Settings

//#region 🔖️Reports
/// 🚩️ What made a point singular.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SingularityKindView {
    ReentrantCorner { angle_deg: f64 },
    PointLoad,
    PointSupport,
}

/// 🚩️ One singular point of a mesh and the element size around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SingularityView {
    pub at: [f64; 2],
    pub kind: SingularityKindView,
    pub size: f64,
}

/// 📊️ The mesh report of one region or solid: counts, quality, angle histogram, singularities and whether the element budget truncated it.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshReportView {
    pub owner_id: String,
    pub elements: usize,
    pub nodes: usize,
    pub min_angle_deg: f64,
    pub max_angle_deg: f64,
    pub max_aspect_ratio: f64,
    pub min_edge: f64,
    pub max_edge: f64,
    pub angle_histogram: Vec<u32>,
    pub bucket_deg: f64,
    pub singularities: Vec<SingularityView>,
    pub truncated: bool,
    pub error_estimate: Option<f64>,
}

/// 🏁️ Why an adaptive loop ended, as the readout names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdaptiveStopView {
    Converged,
    MaxIterations,
    MaxElements,
    NoRefinement,
}

/// 🪜️ One finished pass of the adaptive loop: the mesh it solved and the relative energy-norm error it measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptivePassView {
    pub iteration: usize,
    pub elements: usize,
    pub error_percent: f64,
}

/// 🪜️ The error history of the adaptive loop, one entry per finished pass (pass 0 is the initial mesh), with the target, the pass limit and, once the loop ended, why.
#[derive(Clone, Debug, PartialEq)]
pub struct AdaptiveHistoryView {
    pub passes: Vec<AdaptivePassView>,
    pub target_percent: f64,
    pub iteration_limit: usize,
    pub stop: Option<AdaptiveStopView>,
}

impl AdaptiveHistoryView {
    /// 🧭️ The view of an engine history: the loop's own passes, target and limit, and its stop reason.
    pub fn new(history: &[semio_s_fem_analyses::AdaptiveIteration], target_percent: f64, iteration_limit: usize, stop: Option<semio_s_fem_analyses::AdaptiveStop>) -> Self {
        use semio_s_fem_analyses::AdaptiveStop;
        Self {
            passes: history.iter().map(|pass| AdaptivePassView { iteration: pass.iteration, elements: pass.element_count, error_percent: pass.relative_percent }).collect(),
            target_percent,
            iteration_limit,
            stop: stop.map(|stop| match stop {
                AdaptiveStop::Converged => AdaptiveStopView::Converged,
                AdaptiveStop::MaxIterations => AdaptiveStopView::MaxIterations,
                AdaptiveStop::MaxElements => AdaptiveStopView::MaxElements,
                AdaptiveStop::NoRefinement => AdaptiveStopView::NoRefinement,
            }),
        }
    }

    /// 📈️ The error of the last finished pass, the number the ZZ row of every report shows.
    pub fn last_percent(&self) -> Option<f64> {
        self.passes.last().map(|pass| pass.error_percent)
    }
}
//#endregion 🔖️Reports

//#region 🔖️Model
/// 🕸️ Everything the mesh panel shows for one document and one session state.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshPanelModel {
    pub settings: MeshSettingsView,
    pub orders: Vec<&'static str>,
    pub violation: Option<String>,
    pub sizes: Vec<MeshSizeView>,
    pub targets: Vec<MeshTargetChoices>,
    pub default_size: f64,
    pub point_dimension: usize,
    pub reports: Vec<MeshReportView>,
    pub adaptive: Option<AdaptiveHistoryView>,
}
//#endregion 🔖️Model

//! 🎛️ The document's meshing controls resolved into the plain inputs the mesh engine takes: node, member and region targets become point and segment size sources, and the loaded and supported nodes become the singularity candidates.
//!
//! 🔗️ Contract: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/gap-analysis-and-contract.md`, "Engine API". The structs mirror `MeshControls` field for field, so the wiring into `build_nodes_and_elements` maps them one to one.

use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{element_id, FemElement, FemElementOrder, FemLoad, FemMeshSettings, FemMeshTarget, FemSingularityMode};

/// 🎛️ Singularity handling of the mesher.
#[derive(Clone, Debug, PartialEq)]
pub struct SingularityControlsInput {
    pub mode: FemSingularityMode,
    pub corner_angle_deg: f64,
    pub size_ratio: f64,
    pub radius: Option<f64>,
    pub point_loads: bool,
    pub point_supports: bool,
}

/// 📏️ One local size source in model coordinates; `radius` is the distance the size grades out over, absent meaning the engine's default.
#[derive(Clone, Debug, PartialEq)]
pub enum SizeSourceInput {
    Point { at: [f64; 2], size: f64, radius: Option<f64> },
    Segment { a: [f64; 2], b: [f64; 2], size: f64, radius: Option<f64> },
}

/// 🕸️ Everything the mesher needs from the document. `size` is the global target edge length, absent when the document sets none and each region's own `meshSize` rules.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshControlsInput {
    pub order: FemElementOrder,
    pub size: Option<f64>,
    pub min_size: f64,
    pub max_size: f64,
    pub growth_rate: f64,
    pub min_angle_deg: f64,
    pub max_elements: usize,
    pub smoothing_iterations: u32,
    pub singularities: SingularityControlsInput,
    pub sources: Vec<SizeSourceInput>,
    pub load_points: Vec<[f64; 2]>,
    pub support_points: Vec<[f64; 2]>,
}

fn unique(points: impl Iterator<Item = [f64; 2]>) -> Vec<[f64; 2]> {
    points.fold(Vec::new(), |mut all, point| {
        if !all.contains(&point) {
            all.push(point);
        }
        all
    })
}

/// 🎯️ Resolves one target into the sources it stands for; a target that names an entity the document no longer has resolves to nothing, so a dangling size never fails a mesh.
fn target_sources(doc: &Fem2dSnapshotValue, target: &FemMeshTarget, size: f64, radius: Option<f64>) -> Vec<SizeSourceInput> {
    let node = |id: &str| doc.nodes.iter().find(|node| node.id == id).map(|node| [node.x, node.y]);
    match target {
        FemMeshTarget::Point { at } => vec![SizeSourceInput::Point { at: *at, size, radius }],
        FemMeshTarget::Node { id } => node(id).map(|at| SizeSourceInput::Point { at, size, radius }).into_iter().collect(),
        FemMeshTarget::Element { id } => doc.elements.iter().filter(|element| element_id(element) == id).filter_map(|element| {
            let (FemElement::Bar { start, end, .. } | FemElement::Beam { start, end, .. }) = element;
            Some(SizeSourceInput::Segment { a: node(start)?, b: node(end)?, size, radius })
        }).collect(),
        FemMeshTarget::Region { id } => doc.regions.iter().filter(|region| &region.id == id).flat_map(|region| std::iter::once(&region.outline).chain(region.holes.iter())).flat_map(|ring| {
            ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| SizeSourceInput::Segment { a: *a, b: *b, size, radius })
        }).collect(),
    }
}

/// 🎛️ Converts the document into the mesh engine's inputs: the settings (their defaults when the document has none), the size sources of every local size, the nodes carrying loads and the nodes carrying supports.
pub fn mesh_controls(doc: &Fem2dSnapshotValue) -> MeshControlsInput {
    let settings = doc.mesh.clone().unwrap_or_default();
    let FemMeshSettings { order, size, min_size, max_size, growth_rate, min_angle, max_elements, smoothing_iterations, singularities, sizes, .. } = settings;
    let node = |id: &str| doc.nodes.iter().find(|node| node.id == id).map(|node| [node.x, node.y]);
    MeshControlsInput {
        order,
        size,
        min_size,
        max_size,
        growth_rate,
        min_angle_deg: min_angle,
        max_elements,
        smoothing_iterations,
        singularities: SingularityControlsInput { mode: singularities.mode, corner_angle_deg: singularities.corner_angle, size_ratio: singularities.size_ratio, radius: singularities.radius, point_loads: singularities.point_loads, point_supports: singularities.point_supports },
        sources: sizes.iter().flat_map(|row| target_sources(doc, &row.target, row.size, row.radius)).collect(),
        load_points: unique(doc.load_cases.iter().flat_map(|case| case.loads.iter()).filter_map(|load| match load {
            FemLoad::Nodal { node_id, .. } => node(node_id),
            _ => None,
        })),
        support_points: unique(doc.supports.iter().filter_map(|support| node(&support.node_id))),
    }
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

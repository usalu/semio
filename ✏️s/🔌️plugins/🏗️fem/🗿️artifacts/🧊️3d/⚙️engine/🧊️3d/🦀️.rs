//! 💽️ artifact is a schema + io system, never an engine). Errors and the top-level `build_model`/
//! ⚙️ FEM 3D module engine — headless compute (pure FE algorithm, moved out of the artifact tree: an
//! `fem3d_solve`/`fem3d_solve_all` entry points live here. Solid meshing lives in `🕸️meshing`,
//! modal/buckling in `🎵️modal-buckling`, mesh preview + nodal stress in `🗺️mesh-preview`.
//! `empty_fem3d_snapshot` lives in the artifact's own `🧬️schema/🦀️component.rs` (pure document
//! helper); `fem3d_io`/its ports and the scene-render bridge (`fem3d_scene_parts`/`fem3d_camera_json`
//! and their helpers — app-facing, reference `crate::app_surface` and shared by the model/results
//! windows) live in `🎛️apps/🧊️3d/🦀️.rs`.

use crate::fem3d_engine::meshing;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use std::collections::HashMap;

/// 🚫️ Whether `doc` authors mesh size controls, adaptive refinement or solver settings, which only the cold analysis honours; the live session refuses such a document instead of solving it with its own settings.
pub fn live_controls_unsupported(doc: &Fem3dSnapshot) -> bool {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemMeshSettings;
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::FemAnalysisSettings;
    let mesh = doc.mesh.as_ref().is_some_and(|mesh| *mesh != FemMeshSettings { order: mesh.order, ..Default::default() });
    let analysis = &doc.analysis;
    mesh || *analysis != FemAnalysisSettings { modal_count: analysis.modal_count, buckling_count: analysis.buckling_count, deformation_scale: analysis.deformation_scale, ..Default::default() }
}

// #region 🔖️Errors
/// ⚠️ Everything that can go wrong resolving or solving a `Fem3dSnapshot`.
#[derive(Clone, Debug, PartialEq)]
pub enum Fem3dError {
    MaterialNotFound(String),
    SectionNotFound(String),
    NodeNotFound(String),
    UnknownSolidId(String),
    UnknownElementId(String),
    UnknownFace { solid_id: String, face: usize },
    PointOutsideSolid { solid_id: String, point: [f64; 3] },
    MeshFailed { solid_id: String, reason: String },
    LoadCaseNotFound(String),
    ModeIndexOutOfRange(usize),
    Fem(semio_s_fem_model::FemError),
    ResultSource(semio_s_fem_analyses_model::ResultSourceIdentityError),
}

impl std::fmt::Display for Fem3dError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MaterialNotFound(id) => write!(formatter, "material not found: {id}"),
            Self::SectionNotFound(id) => write!(formatter, "section not found: {id}"),
            Self::NodeNotFound(id) => write!(formatter, "node not found: {id}"),
            Self::UnknownSolidId(id) => write!(formatter, "unknown solid id: {id}"),
            Self::UnknownElementId(id) => write!(formatter, "unknown element id: {id}"),
            Self::UnknownFace { solid_id, face } => write!(formatter, "solid {solid_id} has no face {face}"),
            Self::PointOutsideSolid { solid_id, point: [x, y, z] } => write!(formatter, "point ({x}, {y}, {z}) is outside solid {solid_id}"),
            Self::MeshFailed { solid_id, reason } => write!(formatter, "solid {solid_id} failed to mesh: {reason}"),
            Self::LoadCaseNotFound(id) => write!(formatter, "load case not found: {id}"),
            Self::ModeIndexOutOfRange(index) => write!(formatter, "mode index out of range: {index}"),
            Self::Fem(error) => std::fmt::Display::fmt(error, formatter),
            Self::ResultSource(error) => std::fmt::Display::fmt(error, formatter),
        }
    }
}

impl std::error::Error for Fem3dError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Fem(error) => Some(error),
            Self::ResultSource(error) => Some(error),
            _ => None,
        }
    }
}

impl From<semio_s_fem_model::FemError> for Fem3dError {
    fn from(error: semio_s_fem_model::FemError) -> Self {
        Self::Fem(error)
    }
}
// #endregion 🔖️Errors

// #region 🔖️Bridge
/// 🌉️ Resolves a `Fem3dSnapshot` load case into a `semio_s_fem_static::Model`: nodes, `Bar3`/`Frame3`/`Tet4`/`GroundSpring`
/// elements (materials/sections looked up by id), supports, and the forces of the named load case. Thermal strains and
/// prescribed displacements exist on the analysis path only, which [`fem3d_solve`] takes.
pub fn build_model(doc: &Fem3dSnapshot, case_id: &str) -> Result<semio_s_fem_static::Model, Fem3dError> {
    let (nodes, elements, solids, supports) = meshing::resolve_geometry(doc)?;
    let case = doc.load_cases.iter().find(|c| c.id == case_id).ok_or_else(|| Fem3dError::LoadCaseNotFound(case_id.to_string()))?;
    let meshing::TranslatedLoads { nodal_loads, member_loads, .. } = meshing::translate_loads(doc, &case.loads, &solids)?;
    Ok(semio_s_fem_static::Model { nodes, elements, supports, nodal_loads, member_loads })
}

/// 🚀️ Frozen entry point: solves the load case `case_id` alone, without self-weight.
/// Consumed directly by `fem-plugin`; do not rename or change this signature.
pub fn fem3d_solve(doc: &Fem3dSnapshot, case_id: &str) -> Result<semio_s_fem_model::StaticResult, String> {
    let solve = || -> Result<semio_s_fem_model::StaticResult, Fem3dError> {
        let (nodes, elements, solids, supports) = meshing::resolve_geometry(doc)?;
        let case = doc.load_cases.iter().find(|c| c.id == case_id).ok_or_else(|| Fem3dError::LoadCaseNotFound(case_id.to_string()))?;
        let case = analysis_case(doc, &case.id, &case.loads, false, &solids)?;
        let model = semio_s_fem_analyses_model::AnalysisModel { nodes, elements, supports };
        semio_s_fem_analyses::solve_multi_case(&model, std::slice::from_ref(&case), &[], [0.0, 0.0, -meshing::GRAVITY_G], &crate::fem3d_engine::solver_settings::solver_settings(doc))?.into_values().next().ok_or_else(|| Fem3dError::LoadCaseNotFound(case_id.to_string()))
    };
    solve().map_err(|e| e.to_string())
}

/// 🧾️ One document load case as the analyses solve it.
pub(crate) fn analysis_case(doc: &Fem3dSnapshot, id: &str, loads: &[semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad], self_weight: bool, solids: &[meshing::SolidMesh]) -> Result<semio_s_fem_analyses_model::LoadCase, Fem3dError> {
    let meshing::TranslatedLoads { nodal_loads, member_loads, thermal, prescribed } = meshing::translate_loads(doc, loads, solids)?;
    Ok(semio_s_fem_analyses_model::LoadCase { id: id.to_string(), nodal_loads, member_loads, self_weight, thermal, prescribed })
}

/// 🌉️ Builds an `AnalysisModel` plus one `analyses::LoadCase` per `doc.load_cases` entry and one
/// `analyses::Combination` per `doc.combinations` entry, solving them ALL at once via
/// `semio_s_fem_analyses::solve_multi_case` (self-weight honored via `doc.materials`' `rho`, gravity
/// fixed at `[0.0, 0.0, -9.81]` — this crate is Z-up, per `FemNode`'s `{x,y,z}` fields and the existing
/// cantilever test's `Dof::Tz` tip load). Returns results keyed by the encoded result-source identity of each case and combination
/// (`semio_s_fem_analyses_model::encode_result_source_parts`).
pub fn fem3d_solve_all(doc: &Fem3dSnapshot) -> Result<HashMap<String, semio_s_fem_model::StaticResult>, Fem3dError> {
    for (kind, id) in doc.load_cases.iter().map(|case| ("loadCase", case.id.as_str())).chain(doc.combinations.iter().map(|combination| ("combination", combination.id.as_str()))) {
        semio_s_fem_analyses_model::validate_result_source_parts(kind, id).map_err(Fem3dError::ResultSource)?;
    }
    let (nodes, elements, solids, supports) = meshing::resolve_geometry(doc)?;
    let model = semio_s_fem_analyses_model::AnalysisModel { nodes, elements, supports };
    let mut cases = Vec::with_capacity(doc.load_cases.len());
    for case in &doc.load_cases {
        cases.push(analysis_case(doc, &case.id, &case.loads, case.self_weight, &solids)?);
    }
    let combinations: Vec<semio_s_fem_analyses_model::Combination> = doc.combinations.iter().map(|combination| semio_s_fem_analyses_model::Combination { id: combination.id.clone(), terms: combination.terms.iter().map(|(id, factor)| (id.clone(), *factor)).collect() }).collect();
    semio_s_fem_analyses::solve_multi_case(&model, &cases, &combinations, [0.0, 0.0, -meshing::GRAVITY_G], &crate::fem3d_engine::solver_settings::solver_settings(doc)).map_err(Fem3dError::from)?.into_iter().map(|(source, result)| semio_s_fem_analyses_model::encode_result_source_identity(&source).map(|identity| (identity, result)).map_err(Fem3dError::ResultSource)).collect()
}
// #endregion 🔖️Bridge

// #region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🌀️uniform-states/🦀️.rs"]
mod uniform_states_tests;
#[cfg(test)]
#[path = "🧪️tests/🌡️loads-supports/🦀️.rs"]
mod loads_supports_tests;
#[cfg(test)]
#[path = "🧪️tests/🧱️face-supports/🦀️.rs"]
mod face_supports_tests;
#[cfg(test)]
#[path = "🧪️tests/🔟️tet10/🦀️.rs"]
mod tet10_tests;
// #endregion 🧪️Tests

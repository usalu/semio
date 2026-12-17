//! 🪜️ Adaptive refinement of the solid document: solve, estimate the Zienkiewicz-Zhu error of the tetrahedra (volume-weighted nodal averaging), remesh the footprints with the size demands it produces, repeat.
//!
//! 🔗️ Contract: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/ws18-adaptive.md`. The size demands act on the footprints of the solids (lateral refinement); the layers along an extrusion axis stay those of `solid.layers`.

use crate::fem3d_engine::meshing;
use crate::fem3d_engine::meshing::resolve_geometry_refined;
use crate::fem3d_engine::solver_settings::solver_settings;
use crate::fem3d_engine::Fem3dError;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_fem_analyses::solve_multi_case_observed;
use semio_s_fem_analyses::AdaptiveError;
pub use semio_s_fem_analyses::AdaptiveDecision;
pub use semio_s_fem_analyses::AdaptiveIteration;
pub use semio_s_fem_analyses::AdaptiveStop;
use semio_s_fem_analyses::AdaptiveProblem;
use semio_s_fem_analyses::AdaptiveProgress;
use semio_s_fem_analyses::AdaptiveReport;
pub use semio_s_fem_analyses::AdaptiveSettings;
pub use semio_s_fem_analyses::EstimateCancelled;
pub use semio_s_fem_analyses::EstimateJob;
pub use semio_s_fem_analyses::EstimatePhase;
pub use semio_s_fem_analyses::EstimateProgress;
pub use semio_s_fem_analyses::ZzError;
pub use semio_s_fem_model::ThermalStrain;
use semio_s_fem_analyses::AdaptiveStage;
pub use semio_s_fem_analyses::SizePoint;
pub use semio_s_fem_analyses_model::AnalysisModel;
use semio_s_fem_analyses_model::Combination;
use semio_s_fem_analyses_model::LoadCase;
use semio_s_fem_analyses_model::ResultSource;
use semio_s_fem_model::FemError;
use semio_s_fem_model::StaticResult;
use std::collections::HashMap;

const REFINEMENT_ENTRIES: usize = 8;

thread_local! {
    static REFINEMENTS: std::cell::RefCell<Vec<(u64, Fem3dAdaptiveReport)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 📜️ What the adaptive loop of a document did, see [`AdaptiveReport`].
pub type Fem3dAdaptiveReport = AdaptiveReport;

/// 📡️ Where the adaptive loop of a mounted session stands, kept beside the live mesh reports so a readout shows the error history: whether the loop runs, the pass in flight, the pass limit and the target, every finished pass (the error and size of each mesh, pass 0 the initial one) and, once it ended, why.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fem3dAdaptiveStatus {
    pub enabled: bool,
    pub iteration: usize,
    pub iteration_limit: usize,
    pub target_percent: f64,
    pub history: Vec<AdaptiveIteration>,
    pub stop: Option<AdaptiveStop>,
}

impl Fem3dAdaptiveStatus {
    /// 🎚️ The status of a session that starts the loop of `doc` (disabled when the document does not ask for it).
    pub fn of(doc: &Fem3dSnapshot) -> Self {
        adaptive_settings(doc).map_or_else(Self::default, |settings| Self { enabled: true, iteration_limit: settings.max_iterations, target_percent: settings.target_percent, ..Self::default() })
    }

    /// 🏁️ `true` once the loop ended with the target error reached.
    pub fn converged(&self) -> bool {
        self.stop == Some(AdaptiveStop::Converged)
    }

    /// 📈️ The relative energy-norm error of the last finished pass in percent.
    pub fn last_percent(&self) -> Option<f64> {
        self.history.last().map(|entry| entry.relative_percent)
    }
}

/// 🧾️ The results of every load case and combination under their encoded source identities, and the adaptive report when `mesh.adaptive` ran.
pub struct Fem3dSolve {
    pub results: HashMap<String, StaticResult>,
    pub adaptive: Option<Fem3dAdaptiveReport>,
}

/// 🎚️ The loop controls of the document, `None` unless `mesh.adaptive.enabled`: the target error, the refinement passes, the budget `mesh.maxElements` (counted in tetrahedra here) and the size range of the mesh.
pub fn adaptive_settings(doc: &Fem3dSnapshot) -> Option<AdaptiveSettings> {
    let mesh = doc.mesh.as_ref().filter(|mesh| mesh.adaptive.enabled)?;
    Some(AdaptiveSettings { target_percent: mesh.adaptive.target_error, max_iterations: mesh.adaptive.max_iterations as usize, max_elements: mesh.max_elements, min_size: mesh.min_size, max_size: mesh.max_size, min_factor: 0.5, singular_reach: mesh.adaptive.singular_reach, pass_growth: mesh.adaptive.pass_growth, ..Default::default() })
}

/// 🎯️ The result sources the loop watches: every load case and every combination of the document.
pub fn adaptive_sources(doc: &Fem3dSnapshot) -> Vec<ResultSource> {
    doc.load_cases.iter().map(|case| ResultSource::LoadCase(case.id.clone())).chain(doc.combinations.iter().map(|combination| ResultSource::Combination(combination.id.clone()))).collect()
}

/// 🪜️ The size demands a finished loop left for `doc`, empty when the loop is off or has not run for this physics yet: the solid meshes follow them, so the preview and the nodal fields of a solved document show the mesh its results belong to.
pub(crate) fn refinement_of(doc: &Fem3dSnapshot) -> Vec<SizePoint> {
    fem3d_adaptive_report(doc).map(|report| report.points).unwrap_or_default()
}

/// 📜️ The report of the last finished loop of this document, `None` when the loop is off or has not run for its current physics.
pub fn fem3d_adaptive_report(doc: &Fem3dSnapshot) -> Option<Fem3dAdaptiveReport> {
    adaptive_settings(doc)?;
    let key = doc.physics_fingerprint();
    REFINEMENTS.with(|cache| cache.borrow().iter().find(|(entry, _)| *entry == key).map(|(_, report)| report.clone()))
}

fn remember(doc: &Fem3dSnapshot, report: &Fem3dAdaptiveReport) {
    let key = doc.physics_fingerprint();
    REFINEMENTS.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.retain(|(entry, _)| *entry != key);
        if cache.len() >= REFINEMENT_ENTRIES {
            cache.remove(0);
        }
        cache.push((key, report.clone()));
    });
}

/// 🧊️ A copy of a tetrahedral continuum element rebuilt from its public fields, `None` for every other kind: what a retained model hands the estimate of a mounted pass (see [`estimate_pass`]).
pub fn continuum_copy(element: &semio_s_fem_static::Elements) -> Option<semio_s_fem_static::Elements> {
    semio_s_fem_analyses::rebuilt_tetrahedron(element)
}

/// 🔬️ The estimate of one pass of the loop as a resumable job: the Zienkiewicz-Zhu error of the continuum `elements` over `nodes` under the nodal `displacements` (one per node, in node order) with the free `thermal` strains removed (the mechanical stress `D(ε − ε₀)`), worked off in chunks by [`EstimateJob::step`] so a mounted session interleaves it with its turns and cancels between chunks. A mounted session holds only a displacement field, no solved result.
pub fn estimate_job(nodes: Vec<semio_s_fem_model::Node>, elements: Vec<semio_s_fem_static::Elements>, displacements: Vec<semio_s_fem_model::NodeDisplacement>, thermal: &[ThermalStrain]) -> EstimateJob {
    EstimateJob::new(AnalysisModel { nodes, elements, supports: Vec::new() }, displacements, thermal)
}

/// 🚩️ The singular points the footprint mesher found for `solid` as lines of the world: a footprint point is singular along the whole extrusion, so the coordinate of the extrusion axis is `NaN` (free, see [`semio_s_fem_analyses::near_singularity`]).
pub fn singular_world_lines(solid: &semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid, singularities: &[semio_s_fem_mesh::Singularity]) -> Vec<[f64; 3]> {
    singularities.iter().map(|singularity| {
        let (low, high) = (solid.axis.to_world(singularity.at[0], singularity.at[1], 0.0), solid.axis.to_world(singularity.at[0], singularity.at[1], 1.0));
        [0, 1, 2].map(|axis| if low[axis] == high[axis] { low[axis] } else { f64::NAN })
    }).collect()
}

/// 🧭️ The decision that ends one pass of the loop: [`semio_s_fem_analyses::adaptive_decision`] on the estimates `errors` of every watched source (the size demands follow their envelope) on the estimated `model` at pass `iteration`. `truncated` tells that the element budget cut the mesh of this pass.
pub fn decide_pass(settings: &AdaptiveSettings, iteration: usize, truncated: bool, model: &AnalysisModel, errors: &[&ZzError], singular: &[[f64; 3]]) -> AdaptiveDecision {
    semio_s_fem_analyses::adaptive_decision_away(settings, iteration, model, truncated, errors, singular)
}

/// 🧩️ The analysis problem of `doc` over the solid meshes the size demands `refinement` produce: model, load cases and combinations of every case of the document, gravity along `-z`.
pub fn adaptive_problem(doc: &Fem3dSnapshot, refinement: &[SizePoint]) -> Result<AdaptiveProblem, Fem3dError> {
    let (nodes, elements, solids, supports) = resolve_geometry_refined(doc, refinement)?;
    let truncated = solids.iter().any(|solid| solid.truncated);
    let singular = solids.iter().filter_map(|mesh| doc.solids.iter().find(|solid| solid.id == mesh.solid_id).map(|solid| singular_world_lines(solid, &mesh.singularities))).flatten().collect();
    let mut cases = Vec::with_capacity(doc.load_cases.len());
    for case in &doc.load_cases {
        let meshing::TranslatedLoads { nodal_loads, member_loads, thermal, prescribed } = meshing::translate_loads(doc, &case.loads, &solids)?;
        cases.push(LoadCase { id: case.id.clone(), nodal_loads, member_loads, self_weight: case.self_weight, thermal, prescribed });
    }
    let combinations = doc.combinations.iter().map(|combination| Combination { id: combination.id.clone(), terms: combination.terms.iter().map(|(id, factor)| (id.clone(), *factor)).collect() }).collect();
    Ok(AdaptiveProblem { model: AnalysisModel { nodes, elements, supports }, cases, combinations, gravity: [0.0, 0.0, -meshing::GRAVITY_G], truncated, singular })
}

fn encoded(results: HashMap<ResultSource, StaticResult>) -> Result<HashMap<String, StaticResult>, Fem3dError> {
    results.into_iter().map(|(source, result)| semio_s_fem_analyses_model::encode_result_source_identity(&source).map(|identity| (identity, result)).map_err(Fem3dError::ResultSource)).collect()
}

fn failure(error: AdaptiveError<Fem3dError>) -> Fem3dError {
    match error {
        AdaptiveError::Remesh(error) => error,
        AdaptiveError::Solve(error) => Fem3dError::Fem(error),
        AdaptiveError::Cancelled => Fem3dError::Fem(FemError::Cancelled),
        AdaptiveError::MissingSource => Fem3dError::LoadCaseNotFound(String::new()),
    }
}

fn solve_once(problem: &AdaptiveProblem, solver: &semio_s_fem_analyses::SolverSettings, observe: &mut dyn FnMut(AdaptiveProgress) -> bool) -> Result<HashMap<ResultSource, StaticResult>, Fem3dError> {
    let count = problem.model.elements.len();
    let mut forward = |solve| observe(AdaptiveProgress { iteration: 0, iteration_limit: 0, stage: AdaptiveStage::Solve, element_count: count, relative_percent: None, solve: Some(solve) });
    solve_multi_case_observed(&problem.model, &problem.cases, &problem.combinations, problem.gravity, solver, &mut forward).map_err(Fem3dError::Fem)
}

/// 🌉️ Resolves and solves EVERY load case and combination of `doc`. Without `mesh.adaptive.enabled` (or without any load case) that is one mesh and one solve. With it, a finished loop of the same physics is reused (its size demands mesh the problem, one solve), else the loop runs: solve, ZZ error of every case and combination, remesh the solid footprints under the accumulated size points, until the worst error is at most `mesh.adaptive.targetError`, `mesh.adaptive.maxIterations` refinement passes have run, `mesh.maxElements` tetrahedra are reached or no element asks for refinement. `observe` receives one progress per stage and per solver iteration and stops the whole computation with `FemError::Cancelled` when it returns `false`.
pub fn fem3d_solve_all_observed(doc: &Fem3dSnapshot, observe: &mut dyn FnMut(AdaptiveProgress) -> bool) -> Result<Fem3dSolve, Fem3dError> {
    for (kind, id) in doc.load_cases.iter().map(|case| ("loadCase", case.id.as_str())).chain(doc.combinations.iter().map(|combination| ("combination", combination.id.as_str()))) {
        semio_s_fem_analyses_model::validate_result_source_parts(kind, id).map_err(Fem3dError::ResultSource)?;
    }
    let solver = solver_settings(doc);
    let sources = adaptive_sources(doc);
    let Some(settings) = adaptive_settings(doc).filter(|_| !sources.is_empty()) else {
        let problem = adaptive_problem(doc, &[])?;
        return Ok(Fem3dSolve { results: encoded(solve_once(&problem, &solver, observe)?)?, adaptive: None });
    };
    if let Some(report) = fem3d_adaptive_report(doc) {
        let problem = adaptive_problem(doc, &report.points)?;
        return Ok(Fem3dSolve { results: encoded(solve_once(&problem, &solver, observe)?)?, adaptive: Some(report) });
    }
    let mut remesh = |points: &[SizePoint]| adaptive_problem(doc, points);
    let outcome = semio_s_fem_analyses::adaptive_solve(&settings, &solver, &sources, &mut remesh, observe).map_err(failure)?;
    let report = outcome.report(&settings);
    remember(doc, &report);
    Ok(Fem3dSolve { results: encoded(outcome.results)?, adaptive: Some(report) })
}

// #region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🧪️Tests

//! 🪜️ Adaptive refinement of the planar document: solve, estimate the Zienkiewicz-Zhu error, remesh with the size demands it produces, repeat.
//!
//! 🔗️ Contract: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/ws18-adaptive.md`.

use crate::fem2d_engine::meshing::build_nodes_and_elements_from;
use crate::fem2d_engine::meshing::mesh_regions_refined;
use crate::fem2d_engine::meshing::resolve_supports;
use crate::fem2d_engine::meshing::translate_loads;
use crate::fem2d_engine::meshing::TranslatedLoads;
use crate::fem2d_engine::meshing::GRAVITY_G;
use crate::fem2d_engine::solver_settings::solver_settings;
use crate::fem2d_engine::Fem2dError;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_fem_analyses::AdaptiveError;
use semio_s_fem_analyses::AdaptiveIteration;
use semio_s_fem_analyses::AdaptiveReport;
use semio_s_fem_analyses::AdaptiveStop;
use semio_s_fem_analyses::AdaptiveProblem;
use semio_s_fem_analyses::AdaptiveProgress;
use semio_s_fem_analyses::AdaptiveSettings;
use semio_s_fem_analyses::AdaptiveStage;
use semio_s_fem_analyses::SizePoint;
use semio_s_fem_analyses::solve_multi_case_observed;
use semio_s_fem_analyses_model::AnalysisModel;
use semio_s_fem_analyses_model::Combination;
use semio_s_fem_analyses_model::LoadCase;
use semio_s_fem_analyses_model::ResultSource;
use semio_s_fem_mesh::MeshOutcome;
use semio_s_fem_model::FemError;
use semio_s_fem_model::StaticResult;
use std::collections::HashMap;

const REFINEMENT_ENTRIES: usize = 8;

thread_local! {
    static REFINEMENTS: std::cell::RefCell<Vec<(u64, Fem2dAdaptiveReport)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 📜️ What the adaptive loop of a document did, see [`AdaptiveReport`].
pub type Fem2dAdaptiveReport = AdaptiveReport;

/// 📡️ Where the adaptive loop of a mounted session stands, kept in the live visual beside the mesh reports so a readout shows the error history: whether the loop runs, the pass in flight, the pass limit and the target, every finished pass (the error and size of each mesh, pass 0 the initial one) and, once it ended, why.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fem2dAdaptiveStatus {
    pub enabled: bool,
    pub iteration: usize,
    pub iteration_limit: usize,
    pub target_percent: f64,
    pub history: Vec<AdaptiveIteration>,
    pub stop: Option<AdaptiveStop>,
}

impl Fem2dAdaptiveStatus {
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
pub struct Fem2dSolve {
    pub results: HashMap<String, StaticResult>,
    pub adaptive: Option<Fem2dAdaptiveReport>,
}

/// 🎚️ The loop controls of the document, `None` unless `mesh.adaptive.enabled`: the target error, the refinement passes, the element budget `mesh.maxElements` and the size range of the mesh.
pub fn adaptive_settings(doc: &Fem2dSnapshot) -> Option<AdaptiveSettings> {
    let mesh = doc.mesh.as_ref().filter(|mesh| mesh.adaptive.enabled)?;
    Some(AdaptiveSettings { target_percent: mesh.adaptive.target_error, max_iterations: mesh.adaptive.max_iterations as usize, max_elements: mesh.max_elements, min_size: mesh.min_size, max_size: mesh.max_size, min_factor: 0.5, singular_reach: mesh.adaptive.singular_reach, pass_growth: mesh.adaptive.pass_growth, ..Default::default() })
}

/// 🎯️ The result sources the loop watches: every load case and every combination of the document.
pub fn adaptive_sources(doc: &Fem2dSnapshot) -> Vec<ResultSource> {
    doc.load_cases.iter().map(|case| ResultSource::LoadCase(case.id.clone())).chain(doc.combinations.iter().map(|combination| ResultSource::Combination(combination.id.clone()))).collect()
}

/// 🪜️ The size demands a finished loop left for `doc`, empty when the loop is off or has not run for this physics yet: [`crate::fem2d_engine::meshing::mesh_regions`] meshes under them, so the preview, the nodal fields and the exports of a solved document show the mesh its results belong to.
pub(crate) fn refinement_of(doc: &Fem2dSnapshot) -> Vec<SizePoint> {
    fem2d_adaptive_report(doc).map(|report| report.points).unwrap_or_default()
}

/// 📜️ The report of the last finished loop of this document, `None` when the loop is off or has not run for its current physics.
pub fn fem2d_adaptive_report(doc: &Fem2dSnapshot) -> Option<Fem2dAdaptiveReport> {
    adaptive_settings(doc)?;
    let key = doc.physics_fingerprint();
    REFINEMENTS.with(|cache| cache.borrow().iter().find(|(entry, _)| *entry == key).map(|(_, report)| report.clone()))
}

fn remember(doc: &Fem2dSnapshot, report: &Fem2dAdaptiveReport) {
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

/// 🧩️ The analysis problem of `doc` over one conforming mesh `outcomes`: model, load cases and combinations of every case of the document, gravity along `-y`.
pub fn adaptive_problem(doc: &Fem2dSnapshot, outcomes: Vec<MeshOutcome>) -> Result<AdaptiveProblem, Fem2dError> {
    let truncated = outcomes.iter().any(|outcome| outcome.truncated);
    let singular = outcomes.iter().flat_map(|outcome| outcome.singularities.iter()).map(|singularity| [singularity.at[0], singularity.at[1], 0.0]).collect();
    let (nodes, mut elements, regions) = build_nodes_and_elements_from(doc, outcomes)?;
    let supports = resolve_supports(doc, &regions, &mut elements)?;
    let mut cases = Vec::with_capacity(doc.load_cases.len());
    for load_case in &doc.load_cases {
        let TranslatedLoads { nodal_loads, member_loads, thermal, prescribed } = translate_loads(doc, &load_case.loads, &regions)?;
        cases.push(LoadCase { id: load_case.id.clone(), nodal_loads, member_loads, self_weight: load_case.self_weight, thermal, prescribed });
    }
    let combinations = doc.combinations.iter().map(|c| Combination { id: c.id.clone(), terms: c.terms.iter().map(|t| (t.case_id.clone(), t.factor)).collect() }).collect();
    Ok(AdaptiveProblem { model: AnalysisModel { nodes, elements, supports }, cases, combinations, gravity: [0.0, -GRAVITY_G, 0.0], truncated, singular })
}

fn encoded(results: HashMap<ResultSource, StaticResult>) -> Result<HashMap<String, StaticResult>, Fem2dError> {
    results.into_iter().map(|(source, result)| semio_s_fem_analyses_model::encode_result_source_identity(&source).map(|identity| (identity, result)).map_err(Fem2dError::ResultSource)).collect()
}

fn failure(error: AdaptiveError<Fem2dError>) -> Fem2dError {
    match error {
        AdaptiveError::Remesh(error) => error,
        AdaptiveError::Solve(error) => Fem2dError::Fem(error),
        AdaptiveError::Cancelled => Fem2dError::Fem(FemError::Cancelled),
        AdaptiveError::MissingSource => Fem2dError::LoadCaseNotFound(String::new()),
    }
}

/// 🌉️ Resolves and solves EVERY load case and combination of `doc`. Without `mesh.adaptive.enabled` (or without any load case) that is one mesh and one solve. With it, a finished loop of the same physics is reused (its size demands mesh the problem, one solve), else the loop runs: solve, ZZ error of every case and combination, remesh through [`mesh_regions_refined`] under the accumulated size points (the conforming mesher, so touching regions stay joined), until the worst error is at most `mesh.adaptive.targetError`, `mesh.adaptive.maxIterations` refinement passes have run, `mesh.maxElements` is reached or no element asks for refinement. `observe` receives one progress per stage and per solver iteration and stops the whole computation with `FemError::Cancelled` when it returns `false`.
pub fn fem2d_solve_all_observed(doc: &Fem2dSnapshot, observe: &mut dyn FnMut(AdaptiveProgress) -> bool) -> Result<Fem2dSolve, Fem2dError> {
    for (kind, id) in doc.load_cases.iter().map(|case| ("loadCase", case.id.as_str())).chain(doc.combinations.iter().map(|combination| ("combination", combination.id.as_str()))) {
        semio_s_fem_analyses_model::validate_result_source_parts(kind, id).map_err(Fem2dError::ResultSource)?;
    }
    let solver = solver_settings(doc);
    let sources = adaptive_sources(doc);
    let Some(settings) = adaptive_settings(doc).filter(|_| !sources.is_empty()) else {
        let problem = adaptive_problem(doc, mesh_regions_refined(doc, &[])?)?;
        return Ok(Fem2dSolve { results: encoded(solve_once(&problem, &solver, observe)?)?, adaptive: None });
    };
    if let Some(report) = fem2d_adaptive_report(doc) {
        let problem = adaptive_problem(doc, mesh_regions_refined(doc, &report.points)?)?;
        return Ok(Fem2dSolve { results: encoded(solve_once(&problem, &solver, observe)?)?, adaptive: Some(report) });
    }
    let document_budget = settings.max_elements;
    let mut remesh = |points: &[SizePoint]| {
        let mut problem = adaptive_problem(doc, mesh_regions_refined(doc, points)?)?;
        problem.truncated &= semio_s_fem_analyses::pass_element_budget(points, 2, document_budget, settings.pass_growth) >= document_budget;
        Ok(problem)
    };
    let outcome = semio_s_fem_analyses::adaptive_solve(&settings, &solver, &sources, &mut remesh, observe).map_err(failure)?;
    let report = outcome.report(&settings);
    remember(doc, &report);
    Ok(Fem2dSolve { results: encoded(outcome.results)?, adaptive: Some(report) })
}

fn solve_once(problem: &AdaptiveProblem, solver: &semio_s_fem_analyses::SolverSettings, observe: &mut dyn FnMut(AdaptiveProgress) -> bool) -> Result<HashMap<ResultSource, StaticResult>, Fem2dError> {
    let count = problem.model.elements.len();
    let mut forward = |solve| observe(AdaptiveProgress { iteration: 0, iteration_limit: 0, stage: AdaptiveStage::Solve, element_count: count, relative_percent: None, solve: Some(solve) });
    solve_multi_case_observed(&problem.model, &problem.cases, &problem.combinations, problem.gravity, solver, &mut forward).map_err(Fem2dError::Fem)
}

// #region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🧪️Tests

//! 🪜️ Error-driven adaptive refinement: per-element target sizes from the Zienkiewicz-Zhu error, and the solve-estimate-remesh loop around them.

use super::*;

// #region 🔖️AdaptiveSizes
/// 📍️ A local size demand for the mesher: elements near `at` (to `radius`, when given) should have edges of about `size`; `at[2]` is zero for planar models.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizePoint {
    pub at: [f64; 3],
    pub size: f64,
    pub radius: Option<f64>,
}

/// 🎚️ The adaptive loop's controls: the relative energy-norm error to reach in percent, the refinement passes allowed, the factor range a size may change by per pass, and the absolute size range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveSettings {
    pub target_percent: f64,
    pub max_iterations: usize,
    pub min_factor: f64,
    pub max_factor: f64,
    pub min_size: f64,
    pub max_size: f64,
}

impl Default for AdaptiveSettings {
    fn default() -> Self {
        Self { target_percent: 5.0, max_iterations: 3, min_factor: 0.2, max_factor: 1.0, min_size: 0.001, max_size: 10.0 }
    }
}

fn mean_edge(positions: &[[f64; 3]]) -> f64 {
    let edge = |a: [f64; 3], b: [f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    (edge(positions[0], positions[1]) + edge(positions[1], positions[2]) + edge(positions[2], positions[0])) / 3.0
}

/// 📏️ The new target edge sizes the equidistribution principle asks for: with `ē = (target / 100) · sqrt((U + Ση²) / m)` the error every one of the `m` elements may carry, an element with indicator `η_e` and current mean edge `h` gets `h · (ē / η_e)^(1/p)` (`p` is 1 for a Tri3, 2 for a Tri6), the factor clamped to `[min_factor, max_factor]` and the size to `[min_size, max_size]`. Only elements that shrink by more than 2 percent produce a `SizePoint` (at the element's centroid, reaching to twice its current size), so an accurate region keeps what the mesher already gives it.
pub fn adaptive_size_points(model: &AnalysisModel, error: &ZzError, settings: &AdaptiveSettings) -> Vec<SizePoint> {
    let node_slot = node_index_of(&model.nodes);
    let element_slot: HashMap<&str, usize> = model.elements.iter().enumerate().map(|(slot, element)| (element.id(), slot)).collect();
    let count = error.elements.len().max(1) as f64;
    let allowed = settings.target_percent / 100.0 * ((error.energy + error.error_squared) / count).sqrt();
    let mut points = Vec::new();
    for indicator in &error.elements {
        let Some(&slot) = element_slot.get(indicator.element_id.as_str()) else { continue };
        let element = &model.elements[slot];
        let Some(view) = triangle_view(element) else { continue };
        let node_ids = element.node_ids();
        let positions = positions_of(&node_slot, &model.nodes, &node_ids[..3]);
        let h = mean_edge(&positions);
        let factor = if indicator.eta > 0.0 { (allowed / indicator.eta).powf(1.0 / view.order as f64) } else { settings.max_factor };
        let size = (h * factor.clamp(settings.min_factor, settings.max_factor)).clamp(settings.min_size, settings.max_size);
        if size < 0.98 * h {
            let centroid = [0, 1, 2].map(|axis| (positions[0][axis] + positions[1][axis] + positions[2][axis]) / 3.0);
            points.push(SizePoint { at: centroid, size, radius: Some(2.0 * h) });
        }
    }
    points
}

fn merge_points(points: &mut Vec<SizePoint>, fresh: Vec<SizePoint>) {
    for point in fresh {
        let distance = |other: &SizePoint| (0..3).map(|axis| (other.at[axis] - point.at[axis]).powi(2)).sum::<f64>().sqrt();
        match points.iter_mut().find(|other| distance(other) < 0.5 * point.size.max(other.size)) {
            Some(existing) if existing.size <= point.size => {}
            Some(existing) => *existing = point,
            None => points.push(point),
        }
    }
}
// #endregion 🔖️AdaptiveSizes

// #region 🔖️AdaptiveLoop
/// 🧩️ What a remesh produces: the model and the load cases referencing its (new) node and element ids, plus the combinations and gravity of the analysis.
pub struct AdaptiveProblem {
    pub model: AnalysisModel,
    pub cases: Vec<LoadCase>,
    pub combinations: Vec<Combination>,
    pub gravity: [f64; 3],
}

/// 🧾️ One solve of the loop: the pass number (0 is the initial mesh), the mesh size, the error in percent and the number of size points the pass produced.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveIteration {
    pub iteration: usize,
    pub element_count: usize,
    pub relative_percent: f64,
    pub new_points: usize,
}

/// 📡️ Progress of the loop: the pass, the pass limit, the error of the last finished solve (if any) and the running solve's own progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveProgress {
    pub iteration: usize,
    pub iteration_limit: usize,
    pub relative_percent: Option<f64>,
    pub solve: Option<FemSolveProgress>,
}

/// 🏁️ The finished loop: whether `target_percent` was reached, every pass, and the last problem with its results, error indicator and the accumulated size points that produced it.
pub struct AdaptiveOutcome {
    pub converged: bool,
    pub history: Vec<AdaptiveIteration>,
    pub problem: AdaptiveProblem,
    pub results: HashMap<ResultSource, StaticResult>,
    pub error: ZzError,
    pub points: Vec<SizePoint>,
}

/// ⚠️ Why the loop stopped without an outcome.
#[derive(Debug, PartialEq)]
pub enum AdaptiveError<E> {
    Remesh(E),
    Solve(FemError),
    MissingSource,
    Cancelled,
}

/// 🔁️ Solves, estimates the Zienkiewicz-Zhu error of `source` and remeshes with the size points it demands until the error is at most `settings.target_percent` or `settings.max_iterations` refinement passes (so at most one more solve) have run, or no element asks for refinement. `remesh` receives the accumulated size points (empty for the initial mesh) and returns the next problem; `observe` receives progress and cancels the loop when it returns `false`.
pub fn adaptive_solve<E>(settings: &AdaptiveSettings, solver: &SolverSettings, source: &ResultSource, remesh: &mut dyn FnMut(&[SizePoint]) -> Result<AdaptiveProblem, E>, observe: &mut dyn FnMut(AdaptiveProgress) -> bool) -> Result<AdaptiveOutcome, AdaptiveError<E>> {
    let mut points: Vec<SizePoint> = Vec::new();
    let mut history = Vec::new();
    for iteration in 0..=settings.max_iterations {
        let problem = remesh(&points).map_err(AdaptiveError::Remesh)?;
        let last = history.last().map(|entry: &AdaptiveIteration| entry.relative_percent);
        let mut forward = |solve: FemSolveProgress| observe(AdaptiveProgress { iteration, iteration_limit: settings.max_iterations, relative_percent: last, solve: Some(solve) });
        let results = solve_multi_case_observed(&problem.model, &problem.cases, &problem.combinations, problem.gravity, solver, &mut forward).map_err(|error| if error == FemError::Cancelled { AdaptiveError::Cancelled } else { AdaptiveError::Solve(error) })?;
        let result = results.get(source).ok_or(AdaptiveError::MissingSource)?;
        let error = zz_error(&problem.model, result);
        let converged = error.relative_percent <= settings.target_percent;
        let fresh = if converged || iteration == settings.max_iterations { Vec::new() } else { adaptive_size_points(&problem.model, &error, settings) };
        history.push(AdaptiveIteration { iteration, element_count: problem.model.elements.len(), relative_percent: error.relative_percent, new_points: fresh.len() });
        if !observe(AdaptiveProgress { iteration, iteration_limit: settings.max_iterations, relative_percent: Some(error.relative_percent), solve: None }) {
            return Err(AdaptiveError::Cancelled);
        }
        if converged || iteration == settings.max_iterations || fresh.is_empty() {
            return Ok(AdaptiveOutcome { converged, history, problem, results, error, points });
        }
        merge_points(&mut points, fresh);
    }
    Err(AdaptiveError::MissingSource)
}
// #endregion 🔖️AdaptiveLoop

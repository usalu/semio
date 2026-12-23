//! 🪜️ Error-driven adaptive refinement: per-element target sizes from the Zienkiewicz-Zhu error, the zones around stress singularities, and the solve-estimate-remesh loop around them.

use super::*;

/// 🚧️ How many times the elements its size demands predict one refinement pass may hold by default.
pub const PASS_ELEMENT_SLACK: f64 = 4.0;
const PASS_MINIMUM_DEMANDS: usize = 16;
const SINGULAR_REACH: f64 = 2.0;
const ALLOWANCE_ROUNDS: usize = 8;

// #region 🔖️AdaptiveSizes
/// 📍️ A local size demand for the mesher: elements near `at` (to `radius`, when given) should have edges of about `size`; `at[2]` is zero for planar models.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizePoint {
    pub at: [f64; 3],
    pub size: f64,
    pub radius: Option<f64>,
}

/// 🎚️ The adaptive loop's controls: the relative energy-norm error to reach in percent, the refinement passes and elements allowed, the factor range a size may change by per pass, the absolute size range, the share of the current error one pass aims for, the reach of a singularity in element edges and the growth cap of a pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveSettings {
    pub target_percent: f64,
    pub max_iterations: usize,
    pub max_elements: usize,
    pub min_size: f64,
    pub max_size: f64,
    pub min_factor: f64,
    pub max_factor: f64,
    pub pass_reduction: f64,
    pub singular_reach: f64,
    pub pass_growth: f64,
}

impl Default for AdaptiveSettings {
    fn default() -> Self {
        Self { target_percent: 5.0, max_iterations: 3, max_elements: 50_000, min_size: 0.001, max_size: 10.0, min_factor: 0.25, max_factor: 2.0, pass_reduction: 0.7, singular_reach: SINGULAR_REACH, pass_growth: PASS_ELEMENT_SLACK }
    }
}

struct Shape {
    centroid: [f64; 3],
    edge: f64,
    order: usize,
    dimension: usize,
}

fn shapes<'a>(model: &'a AnalysisModel) -> HashMap<&'a str, Shape> {
    let positions: HashMap<&str, [f64; 3]> = model.nodes.iter().map(|node| (node.id.as_str(), node.pos)).collect();
    model.elements.iter().filter_map(|element| {
        let (order, dimension) = triangle_view(element).map(|view| (view.order, 2)).or_else(|| tetrahedron_view(element).map(|view| (view.order, 3)))?;
        let corners: Vec<[f64; 3]> = element.node_ids().iter().take(dimension + 1).filter_map(|id| positions.get(id.as_str()).copied()).collect();
        if corners.len() != dimension + 1 {
            return None;
        }
        let (mut length, mut edges) = (0.0, 0);
        for (k, a) in corners.iter().enumerate() {
            for b in &corners[k + 1..] {
                length += (0..3).map(|axis| (a[axis] - b[axis]).powi(2)).sum::<f64>().sqrt();
                edges += 1;
            }
        }
        let centroid = std::array::from_fn(|axis| corners.iter().map(|corner| corner[axis]).sum::<f64>() / corners.len() as f64);
        Some((element.id(), Shape { centroid, edge: length / f64::from(edges), order, dimension }))
    }).collect()
}

/// 🚩️ Whether `point` lies within `radius` of a singular point; a `NaN` coordinate of `singular` is a free axis, so a footprint point is a line.
pub fn near_singularity(point: [f64; 3], singular: [f64; 3], radius: f64) -> bool {
    (0..3).filter(|&axis| !singular[axis].is_nan()).map(|axis| (point[axis] - singular[axis]).powi(2)).sum::<f64>().sqrt() <= radius
}

/// 🚩️ Whether `point` lies in the zone of any singular point, `reach_sizes[k]` being the radius of `singular[k]`.
pub fn in_singular_zone(point: [f64; 3], singular: &[[f64; 3]], reach_sizes: &[f64]) -> bool {
    singular.iter().zip(reach_sizes).any(|(&at, &radius)| near_singularity(point, at, radius))
}

fn singular_zones(shapes: &HashMap<&str, Shape>, singular: &[[f64; 3]], reach: f64) -> Vec<f64> {
    singular.iter().map(|at| {
        let distance = |shape: &Shape| (0..3).filter(|&axis| !at[axis].is_nan()).map(|axis| (shape.centroid[axis] - at[axis]).powi(2)).sum::<f64>();
        shapes.values().min_by(|a, b| distance(a).total_cmp(&distance(b)).then(a.edge.total_cmp(&b.edge))).map_or(0.0, |shape| reach * shape.edge)
    }).collect()
}

/// 🎯️ The error measured away from the singularities: elements within `reach` of their neighbouring edge length of a singular point drop out of the elements and totals.
pub fn error_away(model: &AnalysisModel, error: &ZzError, singular: &[[f64; 3]], reach: f64) -> ZzError {
    if singular.is_empty() {
        return error.clone();
    }
    let shapes = shapes(model);
    let zones = singular_zones(&shapes, singular, reach);
    zz_totals(error.elements.iter().filter(|indicator| shapes.get(indicator.element_id.as_str()).is_none_or(|shape| !in_singular_zone(shape.centroid, singular, &zones))).cloned().collect())
}

fn size_points(shapes: &HashMap<&str, Shape>, error: &ZzError, settings: &AdaptiveSettings) -> Vec<SizePoint> {
    let stage = settings.target_percent.max(settings.pass_reduction * error.relative_percent) / 100.0;
    let demands: Vec<(&Shape, f64)> = error.elements.iter().filter_map(|indicator| Some((shapes.get(indicator.element_id.as_str())?, indicator.eta))).collect();
    let factor = |shape: &Shape, eta: f64, allowed: f64| if eta > 0.0 { (allowed / eta).powf(1.0 / (shape.order as f64 + shape.dimension as f64 / 2.0)).clamp(settings.min_factor, settings.max_factor) } else { settings.max_factor };
    let allowance = |count: f64| stage * (error.energy / count.max(1.0)).sqrt();
    let mut predicted = demands.len() as f64;
    for _ in 0..ALLOWANCE_ROUNDS {
        let allowed = allowance(predicted);
        predicted = demands.iter().map(|&(shape, eta)| factor(shape, eta, allowed).powi(-(shape.dimension as i32))).sum();
    }
    let allowed = allowance(predicted);
    demands.iter().map(|&(shape, eta)| SizePoint { at: shape.centroid, size: (shape.edge * factor(shape, eta, allowed)).clamp(settings.min_size, settings.max_size), radius: Some(shape.edge) }).collect()
}

fn refines(points: &[SizePoint]) -> bool {
    points.iter().any(|point| point.radius.is_some_and(|edge| point.size < 0.98 * edge))
}

/// 📏️ One size demand per continuum element from the equidistribution of the error: with `e` the allowance every element of the predicted mesh may carry towards `max(target, pass_reduction · current)`, an element with indicator `η` and mean edge `h` asks for `h · (e / η)^(1/(p + d/2))`, clamped. Empty when no element has to shrink.
pub fn adaptive_size_points(model: &AnalysisModel, error: &ZzError, settings: &AdaptiveSettings) -> Vec<SizePoint> {
    let points = size_points(&shapes(model), error, settings);
    if refines(&points) { points } else { Vec::new() }
}

/// 🔢️ The elements the demands of a pass describe: every demand stands for `(radius / size)^order` elements.
pub fn predicted_elements(points: &[SizePoint], order: usize) -> usize {
    points.iter().map(|point| point.radius.map_or(1.0, |radius| (radius / point.size).powi(order as i32))).sum::<f64>().round() as usize
}

/// 🚧️ The element budget of one pass: `growth` times what its demands predict, never above `max_elements`; fewer than a handful of demands do not describe a whole mesh and keep `max_elements`.
pub fn pass_element_budget(points: &[SizePoint], order: usize, max_elements: usize, growth: f64) -> usize {
    if points.len() < PASS_MINIMUM_DEMANDS {
        return max_elements;
    }
    max_elements.min((growth * predicted_elements(points, order) as f64) as usize)
}
// #endregion 🔖️AdaptiveSizes

// #region 🔖️Decision
/// 🏁️ Why the loop ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdaptiveStop {
    Converged,
    MaxIterations,
    MaxElements,
    NoRefinement,
}

/// 🧭️ What one solved pass leads to: the stop reason or the size demands of the next pass, with the pass' element count, error and energy.
#[derive(Clone, Debug, PartialEq)]
pub struct AdaptiveDecision {
    pub stop: Option<AdaptiveStop>,
    pub fresh: Vec<SizePoint>,
    pub element_count: usize,
    pub relative_percent: f64,
    pub energy: f64,
}

/// 🧭️ The stop rule shared by the cold loop and the mounted sessions, on the estimates of every watched source.
pub fn adaptive_decision(settings: &AdaptiveSettings, iteration: usize, model: &AnalysisModel, truncated: bool, errors: &[&ZzError]) -> AdaptiveDecision {
    adaptive_decision_away(settings, iteration, model, truncated, errors, &[])
}

/// 🚩️ [`adaptive_decision`] with the error measured away from the `singular` points; elements in their zones keep their size.
pub fn adaptive_decision_away(settings: &AdaptiveSettings, iteration: usize, model: &AnalysisModel, truncated: bool, errors: &[&ZzError], singular: &[[f64; 3]]) -> AdaptiveDecision {
    let shapes = shapes(model);
    let zones = singular_zones(&shapes, singular, settings.singular_reach);
    let held = |id: &str| shapes.get(id).is_some_and(|shape| in_singular_zone(shape.centroid, singular, &zones));
    let away: Vec<ZzError> = errors.iter().map(|&error| if singular.is_empty() { error.clone() } else { zz_totals(error.elements.iter().filter(|indicator| !held(&indicator.element_id)).cloned().collect()) }).collect();
    let envelope = zz_envelope(&away.iter().collect::<Vec<_>>());
    let element_count = model.elements.len();
    let mut fresh = Vec::new();
    let stop = if envelope.relative_percent <= settings.target_percent {
        Some(AdaptiveStop::Converged)
    } else if truncated || element_count >= settings.max_elements {
        Some(AdaptiveStop::MaxElements)
    } else if iteration >= settings.max_iterations {
        Some(AdaptiveStop::MaxIterations)
    } else {
        fresh = size_points(&shapes, &envelope, settings);
        if refines(&fresh) {
            fresh.extend(model.elements.iter().filter(|element| held(element.id())).filter_map(|element| shapes.get(element.id())).map(|shape| SizePoint { at: shape.centroid, size: shape.edge, radius: Some(shape.edge) }));
            None
        } else {
            fresh.clear();
            Some(AdaptiveStop::NoRefinement)
        }
    };
    AdaptiveDecision { stop, fresh, element_count, relative_percent: envelope.relative_percent, energy: envelope.energy }
}
// #endregion 🔖️Decision

// #region 🔖️AdaptiveLoop
/// 🧩️ What a remesh produces: the model and the load cases referencing its (new) node and element ids, the combinations and gravity of the analysis, whether the mesher cut the mesh at the document budget, and the singular points it found.
pub struct AdaptiveProblem {
    pub model: AnalysisModel,
    pub cases: Vec<LoadCase>,
    pub combinations: Vec<Combination>,
    pub gravity: [f64; 3],
    pub truncated: bool,
    pub singular: Vec<[f64; 3]>,
}

/// 🧾️ One solve of the loop: the pass number (0 is the initial mesh), the mesh size, the error in percent, the energy and the number of size demands the pass produced.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveIteration {
    pub iteration: usize,
    pub element_count: usize,
    pub relative_percent: f64,
    pub energy: f64,
    pub new_points: usize,
}

/// 🪜️ The stage of the running pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdaptiveStage {
    Remesh,
    Solve,
    Estimate,
}

/// 📡️ Progress of the loop: the pass, the pass limit, the stage, the size of the pass' mesh, the error of the last finished pass (if any) and the running solve's own progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveProgress {
    pub iteration: usize,
    pub iteration_limit: usize,
    pub stage: AdaptiveStage,
    pub element_count: usize,
    pub relative_percent: Option<f64>,
    pub solve: Option<FemSolveProgress>,
}

/// 📜️ What a finished loop reports: why it ended, every pass and the size demands of the last mesh.
#[derive(Clone, Debug, PartialEq)]
pub struct AdaptiveReport {
    pub converged: bool,
    pub stop: AdaptiveStop,
    pub target_percent: f64,
    pub history: Vec<AdaptiveIteration>,
    pub points: Vec<SizePoint>,
}

impl AdaptiveReport {
    pub fn final_elements(&self) -> usize {
        self.history.last().map_or(0, |pass| pass.element_count)
    }
}

/// 🏁️ The finished loop: why it ended, every pass, and the last problem with its results, error envelope and the size demands that produced it.
pub struct AdaptiveOutcome {
    pub converged: bool,
    pub stop: AdaptiveStop,
    pub history: Vec<AdaptiveIteration>,
    pub problem: AdaptiveProblem,
    pub results: HashMap<ResultSource, StaticResult>,
    pub error: ZzError,
    pub points: Vec<SizePoint>,
}

impl AdaptiveOutcome {
    pub fn report(&self, settings: &AdaptiveSettings) -> AdaptiveReport {
        AdaptiveReport { converged: self.converged, stop: self.stop, target_percent: settings.target_percent, history: self.history.clone(), points: self.points.clone() }
    }
}

/// ⚠️ Why the loop stopped without an outcome.
#[derive(Debug, PartialEq)]
pub enum AdaptiveError<E> {
    Remesh(E),
    Solve(FemError),
    MissingSource,
    Cancelled,
}

/// 🔁️ Solves, estimates the Zienkiewicz-Zhu error of every one of `sources` and remeshes with the size demands of their envelope until [`adaptive_decision_away`] stops. `remesh` receives the demands of the previous pass (empty for the initial mesh) and returns the next problem; `observe` receives progress and cancels the loop when it returns `false`.
pub fn adaptive_solve<E>(settings: &AdaptiveSettings, solver: &SolverSettings, sources: &[ResultSource], remesh: &mut dyn FnMut(&[SizePoint]) -> Result<AdaptiveProblem, E>, observe: &mut dyn FnMut(AdaptiveProgress) -> bool) -> Result<AdaptiveOutcome, AdaptiveError<E>> {
    let mut points: Vec<SizePoint> = Vec::new();
    let mut history: Vec<AdaptiveIteration> = Vec::new();
    let mut iteration = 0;
    loop {
        let last = history.last().map(|pass| pass.relative_percent);
        let progress = |stage, element_count, solve| AdaptiveProgress { iteration, iteration_limit: settings.max_iterations, stage, element_count, relative_percent: last, solve };
        if !observe(progress(AdaptiveStage::Remesh, history.last().map_or(0, |pass| pass.element_count), None)) {
            return Err(AdaptiveError::Cancelled);
        }
        let problem = remesh(&points).map_err(AdaptiveError::Remesh)?;
        let count = problem.model.elements.len();
        let mut forward = |solve: FemSolveProgress| observe(progress(AdaptiveStage::Solve, count, Some(solve)));
        let results = solve_multi_case_observed(&problem.model, &problem.cases, &problem.combinations, problem.gravity, solver, &mut forward).map_err(|error| if error == FemError::Cancelled { AdaptiveError::Cancelled } else { AdaptiveError::Solve(error) })?;
        if !observe(progress(AdaptiveStage::Estimate, count, None)) {
            return Err(AdaptiveError::Cancelled);
        }
        let errors = sources.iter().map(|source| results.get(source).map(|result| zz_error(&problem.model, result))).collect::<Option<Vec<_>>>().filter(|errors| !errors.is_empty()).ok_or(AdaptiveError::MissingSource)?;
        let errors: Vec<&ZzError> = errors.iter().collect();
        let decision = adaptive_decision_away(settings, iteration, &problem.model, problem.truncated, &errors, &problem.singular);
        history.push(AdaptiveIteration { iteration, element_count: decision.element_count, relative_percent: decision.relative_percent, energy: decision.energy, new_points: decision.fresh.len() });
        if let Some(stop) = decision.stop {
            let error = zz_envelope(&errors);
            return Ok(AdaptiveOutcome { converged: stop == AdaptiveStop::Converged, stop, history, problem, results, error, points });
        }
        points = decision.fresh;
        iteration += 1;
    }
}
// #endregion 🔖️AdaptiveLoop

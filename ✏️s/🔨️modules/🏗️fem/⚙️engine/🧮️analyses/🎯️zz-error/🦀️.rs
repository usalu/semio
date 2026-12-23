//! 🎯️ Zienkiewicz-Zhu recovered-stress error indicator and the global relative energy-norm error of triangular and tetrahedral continuum meshes.

use super::*;
use semio_s_fem_elements2d::PlaneKind;
use semio_s_fem_formulation::d_matrix_plane_strain;
use semio_s_fem_formulation::d_matrix_plane_stress;
use semio_s_fem_model::ThermalStrain;

// #region 🔖️ZzError
/// 🎯️ One element's share of the Zienkiewicz-Zhu error: `eta` is the energy norm `sqrt(∫ (σ* − σh)ᵀ D⁻¹ (σ* − σh) dV)` of the difference between the recovered and the computed stress, `energy` the element's `∫ σhᵀ D⁻¹ σh dV`, `measure` its area or volume.
#[derive(Clone, Debug, PartialEq)]
pub struct ZzElementError {
    pub element_id: String,
    pub eta: f64,
    pub energy: f64,
    pub measure: f64,
}

/// 📈️ The error indicator of a whole result: per-element `ZzElementError`s, the summed `energy` (`U`), the summed squared `error_squared` (`Ση²`) and `relative_percent = 100 · sqrt(Ση² / (U + Ση²))`, the relative energy-norm error in percent. Energies are twice the strain energy; the ratio does not depend on that factor.
#[derive(Clone, Debug, PartialEq)]
pub struct ZzError {
    pub elements: Vec<ZzElementError>,
    pub energy: f64,
    pub error_squared: f64,
    pub relative_percent: f64,
}

pub(super) fn relative_percent(energy: f64, error_squared: f64) -> f64 {
    let total = energy + error_squared;
    if total > 0.0 { 100.0 * (error_squared / total).sqrt() } else { 0.0 }
}

pub(super) fn zz_totals(elements: Vec<ZzElementError>) -> ZzError {
    let (energy, error_squared) = elements.iter().fold((0.0, 0.0), |(u, e), element| (u + element.energy, e + element.eta * element.eta));
    ZzError { elements, energy, error_squared, relative_percent: relative_percent(energy, error_squared) }
}
// #endregion 🔖️ZzError

// #region 🔖️Sample
#[derive(Clone, Copy)]
enum Compliance {
    Plane([f64; 3]),
    Solid { e: f64, nu: f64 },
}

impl Compliance {
    fn plane(view: &TriangleView) -> Self {
        let d = match view.kind {
            PlaneKind::Stress => d_matrix_plane_stress(view.e, view.nu),
            PlaneKind::Strain => d_matrix_plane_strain(view.e, view.nu),
        };
        let (a, b, g) = (d.get(0, 0), d.get(0, 1), d.get(2, 2));
        let determinant = a * a - b * b;
        Self::Plane([a / determinant, -b / determinant, 1.0 / g])
    }

    fn energy_density(self, s: [f64; 6]) -> f64 {
        match self {
            Self::Plane(c) => c[0] * (s[0] * s[0] + s[1] * s[1]) + 2.0 * c[1] * s[0] * s[1] + c[2] * s[2] * s[2],
            Self::Solid { e, nu } => (s[0] * s[0] + s[1] * s[1] + s[2] * s[2] - 2.0 * nu * (s[0] * s[1] + s[1] * s[2] + s[0] * s[2]) + 2.0 * (1.0 + nu) * (s[3] * s[3] + s[4] * s[4] + s[5] * s[5])) / e,
        }
    }
}

/// 🧪️ What the estimate keeps of one continuum element: its corner nodes, the stress at the corners and at the integration points, and its integration data.
pub(super) struct Sample {
    solid: bool,
    corners: usize,
    nodes: [usize; 4],
    corner: [[f64; 6]; 4],
    computed: [[f64; 6]; 4],
    measure: f64,
    thickness: f64,
    compliance: Compliance,
}

pub(super) fn is_continuum(element: &Elements) -> bool {
    triangle_view(element).is_some() || tetrahedron_view(element).is_some()
}

pub(super) fn sample(model: &AnalysisModel, node_slot: &HashMap<String, usize>, element: &Elements, result: &ElementResult) -> Option<Sample> {
    let node_ids = element.node_ids();
    let corners = if tetrahedron_view(element).is_some() { 4 } else { 3 };
    let mut nodes = [0; 4];
    let mut positions = [[0.0; 3]; 4];
    for corner in 0..corners {
        let slot = *node_slot.get(node_ids.get(corner)?.as_str())?;
        nodes[corner] = slot;
        positions[corner] = model.nodes[slot].pos;
    }
    let measure = element_measure(element, &positions[..corners])?;
    let mut corner = [[0.0; 6]; 4];
    let mut computed = [[0.0; 6]; 4];
    match result {
        ElementResult::Plane { gauss } if !gauss.is_empty() => {
            let view = triangle_view(element)?;
            for (target, s) in corner.iter_mut().zip(triangle_corner_stress(gauss, view.order)) {
                *target = [s[0], s[1], s[2], 0.0, 0.0, 0.0];
            }
            for (k, target) in computed.iter_mut().take(3).enumerate() {
                let g = &gauss[if view.order == 1 { 0 } else { k.min(gauss.len() - 1) }];
                *target = [g.sxx, g.syy, g.sxy, 0.0, 0.0, 0.0];
            }
            Some(Sample { solid: false, corners, nodes, corner, computed, measure, thickness: view.thickness, compliance: Compliance::plane(&view) })
        }
        ElementResult::Solid { gauss } if !gauss.is_empty() => {
            let view = tetrahedron_view(element)?;
            corner = tetrahedron_corner_stress(gauss, view.order);
            for (k, target) in computed.iter_mut().enumerate() {
                let g = &gauss[if view.order == 1 { 0 } else { k.min(gauss.len() - 1) }];
                *target = [g.sxx, g.syy, g.szz, g.sxy, g.syz, g.sxz];
            }
            Some(Sample { solid: true, corners, nodes, corner, computed, measure, thickness: 1.0, compliance: Compliance::Solid { e: view.e, nu: view.nu } })
        }
        _ => None,
    }
}

/// 🧲️ The measure-weighted nodal sums of the recovered stress, plane and solid elements apart.
pub(super) struct Recovery {
    sums: [Vec<([f64; 6], f64)>; 2],
}

impl Recovery {
    pub(super) fn new(nodes: usize) -> Self {
        Self { sums: [vec![([0.0; 6], 0.0); nodes], vec![([0.0; 6], 0.0); nodes]] }
    }

    pub(super) fn add(&mut self, sample: &Sample) {
        for corner in 0..sample.corners {
            let entry = &mut self.sums[usize::from(sample.solid)][sample.nodes[corner]];
            for component in 0..6 {
                entry.0[component] += sample.measure * sample.corner[corner][component];
            }
            entry.1 += sample.measure;
        }
    }

    fn at(&self, solid: bool, node: usize) -> Option<[f64; 6]> {
        let (sum, weight) = self.sums[usize::from(solid)][node];
        (weight > 0.0).then(|| sum.map(|value| value / weight))
    }

    pub(super) fn error(&self, element_id: &str, sample: &Sample) -> ZzElementError {
        let nodal: [[f64; 6]; 4] = std::array::from_fn(|corner| if corner < sample.corners { self.at(sample.solid, sample.nodes[corner]).unwrap_or_default() } else { [0.0; 6] });
        let rule: Vec<([f64; 4], f64)> = if sample.solid { tetrahedron_rule() } else { triangle_rule(2).into_iter().map(|(bary, w)| ([bary[0], bary[1], bary[2], 0.0], 2.0 * w)).collect() };
        let (mut energy, mut error) = (0.0, 0.0);
        for (k, (bary, fraction)) in rule.iter().enumerate() {
            let computed = sample.computed[k];
            let delta: [f64; 6] = std::array::from_fn(|c| (0..sample.corners).map(|corner| bary[corner] * nodal[corner][c]).sum::<f64>() - computed[c]);
            let scale = fraction * sample.measure * sample.thickness;
            energy += scale * sample.compliance.energy_density(computed);
            error += scale * sample.compliance.energy_density(delta);
        }
        ZzElementError { element_id: element_id.to_string(), eta: error.max(0.0).sqrt(), energy, measure: sample.measure }
    }
}

fn node_slots(model: &AnalysisModel) -> HashMap<String, usize> {
    model.nodes.iter().enumerate().map(|(slot, node)| (node.id.clone(), slot)).collect()
}

fn samples<'a>(model: &AnalysisModel, result: &'a StaticResult) -> Vec<(&'a str, Sample)> {
    let node_slot = node_slots(model);
    let element_slot: HashMap<&str, usize> = model.elements.iter().enumerate().map(|(slot, element)| (element.id(), slot)).collect();
    result.elements.iter().filter_map(|(id, element_result)| Some((id.as_str(), sample(model, &node_slot, &model.elements[*element_slot.get(id.as_str())?], element_result)?))).collect()
}

/// 🧲️ The recovered stress of every corner node of the triangular (`solid = false`) or tetrahedral continuum elements of `result`.
pub(super) fn nodal_stress(model: &AnalysisModel, result: &StaticResult, solid: bool) -> HashMap<String, [f64; 6]> {
    let mut recovery = Recovery::new(model.nodes.len());
    for (_, sample) in samples(model, result) {
        recovery.add(&sample);
    }
    model.nodes.iter().enumerate().filter_map(|(slot, node)| Some((node.id.clone(), recovery.at(solid, slot)?))).collect()
}

/// 🎯️ The Zienkiewicz-Zhu error of the continuum elements (Tri3, Tri6, Tet4, Tet10) of `result`: the measure-weighted nodal stress `σ*` is interpolated linearly over each element and compared with the computed stress by a rule exact for the quadratic integrand. Other elements contribute neither energy nor error.
pub fn zz_error(model: &AnalysisModel, result: &StaticResult) -> ZzError {
    let samples = samples(model, result);
    let mut recovery = Recovery::new(model.nodes.len());
    for (_, sample) in &samples {
        recovery.add(sample);
    }
    zz_totals(samples.iter().map(|(id, sample)| recovery.error(id, sample)).collect())
}

/// 🔀️ The envelope of the estimates of several load cases: every element's largest indicator, and the totals of the case with the largest relative error.
pub fn zz_envelope(errors: &[&ZzError]) -> ZzError {
    let mut elements: Vec<ZzElementError> = Vec::new();
    let mut slot: HashMap<&str, usize> = HashMap::new();
    for error in errors {
        for element in &error.elements {
            match slot.get(element.element_id.as_str()) {
                Some(&k) => {
                    if element.eta > elements[k].eta {
                        elements[k] = element.clone();
                    }
                }
                None => {
                    slot.insert(element.element_id.as_str(), elements.len());
                    elements.push(element.clone());
                }
            }
        }
    }
    let worst = errors.iter().max_by(|a, b| a.relative_percent.total_cmp(&b.relative_percent));
    let (energy, error_squared, relative_percent) = worst.map_or((0.0, 0.0, 0.0), |error| (error.energy, error.error_squared, error.relative_percent));
    ZzError { elements, energy, error_squared, relative_percent }
}

/// 🎨️ The relative error in percent at every node: the measure-weighted mean of the relative errors of the elements around it.
pub fn zz_nodal_error(model: &AnalysisModel, result: &StaticResult) -> HashMap<String, f64> {
    let elements: HashMap<&str, &Elements> = model.elements.iter().map(|element| (element.id(), element)).collect();
    let mut sums: HashMap<String, (f64, f64)> = HashMap::new();
    for indicator in zz_error(model, result).elements {
        let Some(element) = elements.get(indicator.element_id.as_str()) else { continue };
        let percent = relative_percent(indicator.energy, indicator.eta * indicator.eta);
        for node_id in element.node_ids() {
            let entry = sums.entry(node_id).or_insert((0.0, 0.0));
            entry.0 += indicator.measure * percent;
            entry.1 += indicator.measure;
        }
    }
    sums.into_iter().filter(|(_, (_, weight))| *weight > 0.0).map(|(node_id, (sum, weight))| (node_id, sum / weight)).collect()
}
// #endregion 🔖️ZzError

// #region 🔖️EstimateJob
/// 🪜️ The phase of a chunked estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstimatePhase {
    Recover,
    Average,
    Measure,
    Done,
}

/// 📡️ Where a chunked estimate stands: `done` of `total` element units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EstimateProgress {
    pub phase: EstimatePhase,
    pub done: usize,
    pub total: usize,
}

/// 🛑️ The estimate was cancelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EstimateCancelled;

struct EstimateState {
    model: AnalysisModel,
    displacements: Vec<NodeDisplacement>,
    thermal: HashMap<String, f64>,
    node_slot: HashMap<String, usize>,
    samples: Vec<Option<Sample>>,
    recovery: Recovery,
    elements: Vec<ZzElementError>,
}

/// 🔭️ The resumable estimate of a solved displacement field: three element units per model element (recover, average, measure), bit-identical to [`zz_error_of_displacements`] whatever the chunk size.
pub struct EstimateJob {
    state: Option<EstimateState>,
    done: usize,
    total: usize,
}

impl EstimateJob {
    /// 🌱️ An estimate of `model` under `displacements` (in model node order) and the free `thermal` strains.
    pub fn new(model: AnalysisModel, displacements: Vec<NodeDisplacement>, thermal: &[ThermalStrain]) -> Self {
        let mut strains = HashMap::new();
        for strain in thermal {
            *strains.entry(strain.element_id.clone()).or_insert(0.0) += strain.strain;
        }
        let total = 3 * model.elements.len();
        let node_slot = node_slots(&model);
        let recovery = Recovery::new(model.nodes.len());
        Self { state: Some(EstimateState { model, displacements, thermal: strains, node_slot, samples: Vec::new(), recovery, elements: Vec::new() }), done: 0, total }
    }

    pub fn progress(&self) -> EstimateProgress {
        let phase = match (3 * self.done).checked_div(self.total) {
            Some(0) => EstimatePhase::Recover,
            Some(1) => EstimatePhase::Average,
            Some(2) => EstimatePhase::Measure,
            _ => EstimatePhase::Done,
        };
        EstimateProgress { phase, done: self.done, total: self.total }
    }

    /// ⏭️ Advances by at most `budget` element units.
    pub fn step(&mut self, budget: usize) -> Result<EstimateProgress, EstimateCancelled> {
        let state = self.state.as_mut().ok_or(EstimateCancelled)?;
        let count = state.model.elements.len();
        for _ in 0..budget.min(self.total - self.done) {
            state.advance(self.done / count, self.done % count);
            self.done += 1;
        }
        Ok(self.progress())
    }

    pub fn is_done(&self) -> bool {
        self.state.is_some() && self.done == self.total
    }

    pub fn cancel(&mut self) {
        self.state = None;
    }

    /// 🏁️ The model and its estimate, `None` unless the job ran to its end.
    pub fn finish(self) -> Option<(AnalysisModel, ZzError)> {
        if !self.is_done() {
            return None;
        }
        self.state.map(|state| (state.model, zz_totals(state.elements)))
    }
}

impl EstimateState {
    fn advance(&mut self, phase: usize, index: usize) {
        match phase {
            0 => {
                let element = &self.model.elements[index];
                let thermal = self.thermal.get(element.id()).copied();
                let sampled = is_continuum(element).then(|| recover_element(&self.model, &self.node_slot, element, &self.displacements, None, thermal)).flatten().and_then(|result| sample(&self.model, &self.node_slot, element, &result));
                self.samples.push(sampled);
            }
            1 => {
                if let Some(sampled) = &self.samples[index] {
                    self.recovery.add(sampled);
                }
            }
            _ => {
                if let Some(sampled) = &self.samples[index] {
                    self.elements.push(self.recovery.error(self.model.elements[index].id(), sampled));
                }
            }
        }
    }
}

/// 🔭️ The Zienkiewicz-Zhu error of a displacement field alone, with the mechanical stress `D(ε − ε₀)` of thermally strained elements.
pub fn zz_error_of_displacements(model: &AnalysisModel, displacements: &[NodeDisplacement], thermal: &[ThermalStrain]) -> ZzError {
    let node_slot = node_slots(model);
    let mut strains: HashMap<&str, f64> = HashMap::new();
    for strain in thermal {
        *strains.entry(strain.element_id.as_str()).or_insert(0.0) += strain.strain;
    }
    let elements = model.elements.iter().filter(|element| is_continuum(element)).filter_map(|element| Some((element.id().to_string(), recover_element(model, &node_slot, element, displacements, None, strains.get(element.id()).copied())?))).collect();
    zz_error(model, &StaticResult { displacements: Vec::new(), reactions: Vec::new(), elements, checks: SolutionChecks { residual_norm: 0.0, reaction_sum: [0.0; 6] } })
}
// #endregion 🔖️EstimateJob

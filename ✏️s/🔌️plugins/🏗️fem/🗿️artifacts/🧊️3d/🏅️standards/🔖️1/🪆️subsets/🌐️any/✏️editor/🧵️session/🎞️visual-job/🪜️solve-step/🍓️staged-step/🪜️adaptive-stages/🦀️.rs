//! 🪜️ Adaptive stage: the error estimate that ends one pass of the mounted adaptive loop. See [`super`] and [`crate::Fem3dAdaptivePasses`].

use super::*;
use semio_s_artifact_fem_3d_engine::fem3d_engine::adaptive::{adaptive_settings, continuum_copy, decide_pass, estimate_job, AdaptiveIteration, EstimateJob, ThermalStrain, ZzError};

/// 🔭️ Element units of the estimate one staged unit works off: a few thousand elements take about a millisecond, so a turn reports progress and is cancelled between chunks.
pub(crate) const ESTIMATE_ELEMENTS_PER_UNIT: usize = 256;

impl Fem3dNumericalChild {
    /// 🧮️ The solved displacement of analysis node `index` along `axis`: the free equation of the PCG solution, else the prescribed value of the restrained one.
    fn solved_displacement(&self, index: usize, axis: usize) -> f64 {
        match self.equation(index, axis) {
            Some(equation) => self.solved_scalar(equation).map_or(0.0, |value| value.displacement),
            None => self.node_values.get(index).and_then(|fields| fields.full_equations[axis]).and_then(|full| self.prescribed_values.get(full)).unwrap_or(0.0),
        }
    }

    /// 🔁️ The sources one pass solves, one round each: every load case and combination of the document of a static loop, the displayed source last so the published fields are its own; a plain run, a modal or buckling run and a document without sources solve the displayed source alone.
    pub(crate) fn adaptive_rounds(&self, doc: &Fem3dSnapshot) -> usize {
        let total = doc.load_cases.len() + doc.combinations.len();
        let watching = adaptive_settings(doc).is_some() && self.request.mode.is_none() && self.request.buckling.is_none();
        if watching && self.displayed_index(doc).is_some() { total } else { 1 }
    }

    fn displayed_index(&self, doc: &Fem3dSnapshot) -> Option<usize> {
        let index = match self.request.source {
            Fem3dResultSource::FirstCase => 0,
            Fem3dResultSource::Case(index) => index,
            Fem3dResultSource::Combination(index) => doc.load_cases.len() + index,
        };
        (index < doc.load_cases.len() + doc.combinations.len()).then_some(index)
    }

    /// 🎯️ The source the current round solves: the sources in document order without the displayed one, then the displayed one.
    pub(crate) fn solving_source(&self, doc: &Fem3dSnapshot) -> Fem3dResultSource {
        let rounds = self.adaptive_rounds(doc);
        let Some(displayed) = self.displayed_index(doc).filter(|_| rounds > 1) else { return self.request.source };
        let index = if self.adaptive_round + 1 >= rounds { displayed } else if self.adaptive_round < displayed { self.adaptive_round } else { self.adaptive_round + 1 };
        if index < doc.load_cases.len() { Fem3dResultSource::Case(index) } else { Fem3dResultSource::Combination(index - doc.load_cases.len()) }
    }

    /// 📡️ The progress of the estimate in flight, `None` outside the estimate.
    pub fn estimate_progress(&self) -> Option<semio_s_artifact_fem_3d_engine::fem3d_engine::adaptive::EstimateProgress> {
        self.adaptive_job.as_ref().map(EstimateJob::progress)
    }

    fn estimate_cancelled(&mut self) -> Fem3dNumericalFailure {
        if let Some(job) = self.adaptive_job.as_mut() {
            job.cancel();
        }
        self.adaptive_job = None;
        (b"fem3d.numerical-cancelled".to_vec()).into()
    }

    /// 🔭️ Starts the estimate job of this round: the retained model, the solved displacements and the free thermal strain of every continuum element of the displayed solids (the mechanical stress is what the estimate measures).
    fn begin_estimate(&mut self) -> Result<EstimateJob, Fem3dNumericalFailure> {
        let build = self.csr_build.as_ref().ok_or_else(|| b"fem3d.numerical-adaptive-assembly".to_vec())?;
        let count = self.analysis_node_ids.len();
        let nodes: Vec<semio_s_fem_model::Node> = (0..count).map(|index| build.model_node(index).cloned().ok_or_else(|| b"fem3d.numerical-adaptive-node".to_vec())).collect::<Result<_, _>>()?;
        let (mut elements, mut thermal) = (Vec::new(), Vec::new());
        for index in 0..build.model_elements_len() {
            let Some(copy) = build.model_element(index).and_then(continuum_copy) else { continue };
            let strain = self.element_thermal_strain(index);
            if strain != 0.0 {
                thermal.push(ThermalStrain { element_id: semio_s_fem_model::Element::id(&copy).to_string(), strain });
            }
            elements.push(copy);
        }
        let displacements: Vec<semio_s_fem_model::NodeDisplacement> = nodes.iter().enumerate().map(|(index, node)| {
            let mut values = [0.0; 6];
            for axis in 0..3 {
                values[axis] = self.solved_displacement(index, axis);
            }
            semio_s_fem_model::NodeDisplacement { node_id: node.id.clone(), values }
        }).collect();
        Ok(estimate_job(nodes, elements, displacements, &thermal))
    }

    /// 🔬️ Runs the `adaptive estimate` stage, one chunk of [`ESTIMATE_ELEMENTS_PER_UNIT`] element units per staged unit through an [`EstimateJob`] (the recovery the cold loop runs, on the mechanical stress), cancellable between chunks. When the job is done, a round that is not the last hands its estimate to the loop and the child ends for the session to retire it (the next round solves the next source on the same mesh); the last round weighs the estimates of all rounds with the loop's rule against the document's target, pass limit and element budget (the size demands follow the envelope of the element indicators). The loop ends (`PublishProgress`, the stop reason recorded) or the size demands of the next pass are kept and the stage is `AdaptiveRetire`, where the child reports done and the session retires it.
    pub(super) fn step_adaptive_estimate(&mut self, doc: &Fem3dSnapshot, context: &mut StepContext<'_>) -> Result<bool, Fem3dNumericalFailure> {
        let Some(settings) = adaptive_settings(doc) else {
            self.stage = Fem3dNumericalStage::PublishProgress;
            return Ok(false);
        };
        if context.is_cancelled() {
            return Err(self.estimate_cancelled());
        }
        if self.adaptive_job.is_none() {
            self.adaptive_job = Some(self.begin_estimate()?);
        }
        let stepped = self.adaptive_job.as_mut().map(|job| job.step(ESTIMATE_ELEMENTS_PER_UNIT));
        if !matches!(stepped, Some(Ok(_))) {
            return Err(self.estimate_cancelled());
        }
        context.consume_fuel(1);
        if !self.adaptive_job.as_ref().is_some_and(EstimateJob::is_done) {
            return Ok(false);
        }
        let (model, error) = self.adaptive_job.take().and_then(EstimateJob::finish).ok_or_else(|| b"fem3d.numerical-adaptive-estimate".to_vec())?;
        self.adaptive_errors.push(error);
        if self.adaptive_round + 1 < self.adaptive_rounds(doc) {
            self.adaptive_round_done = true;
            self.stage = Fem3dNumericalStage::AdaptiveRetire;
            return Ok(false);
        }
        let truncated = self.mesh_reports.iter().any(|entry| entry.truncated) || self.plan.as_ref().is_some_and(|plan| plan.document_bound);
        let errors: Vec<&ZzError> = self.adaptive_errors.iter().collect();
        let singular: Vec<[f64; 3]> = self.mesh_reports.iter().filter_map(|entry| doc.solids.iter().find(|solid| solid.id == entry.solid_id).map(|solid| semio_s_artifact_fem_3d_engine::fem3d_engine::adaptive::singular_world_lines(solid, &entry.singularities))).flatten().collect();
        let decision = decide_pass(&settings, self.adaptive_pass, truncated, &model, &errors, &singular);
        self.adaptive_errors = Vec::new();
        self.adaptive_record = Some(AdaptiveIteration { iteration: self.adaptive_pass, element_count: decision.element_count, relative_percent: decision.relative_percent, energy: decision.energy, new_points: decision.fresh.len() });
        match decision.stop {
            Some(stop) => {
                self.adaptive_stop = Some(stop);
                self.stage = Fem3dNumericalStage::PublishProgress;
            }
            None => {
                self.adaptive_next = decision.fresh;
                self.stage = Fem3dNumericalStage::AdaptiveRetire;
            }
        }
        Ok(false)
    }
}

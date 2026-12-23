//! 🏁️ The PCG job run loop, its interactive step and the one-shot `pcg` entry.

use super::*;

// #region 🔖️Pcg
/// 🏃️ Most scalar units one PCG run step advances before it re-reads the clock, fuel and cancellation.
const PCG_UNITS_PER_CHUNK: usize = 1024;
/// 🧹️ Most single-owner close rungs one PCG close turn runs back to back: every rung stays one scalar or one page under the same grant, the turn reports the largest item count and the summed released bytes, so closing a matrix of a few hundred thousand scalars takes a hundred turns, not hundreds of thousands.
const PCG_CLOSE_RUNGS_PER_TURN: usize = 4096;

impl PcgJob {
    fn run(&mut self, context: &mut StepContext<'_>) -> Result<NumericalRun, OriginalTurnFailure> {
        if context.is_cancelled() {
            return Ok(NumericalRun::Cancelled);
        }
        if context.operation() != self.operation.operation || context.generation() != self.operation.generation {
            return Ok(NumericalRun::Fault);
        }
        if self.closing || self.publication_fault.is_some() {
            return Ok(NumericalRun::Fault);
        }
        if self.terminal_published { return Ok(NumericalRun::Yield); }
        if !self.publishes && self.state.stage == PcgStage::Complete {
            self.terminal_published = true;
            return Ok(NumericalRun::Complete);
        }
        let publication_kind = self.publication.as_ref().map(|publication| publication.kind).or_else(|| {
            if self.state.stage == PcgStage::Complete { Some(PcgPublicationKind::Complete) }
            else if self.state.preview_due { Some(PcgPublicationKind::Preview) }
            else if self.state.checkpoint_due { Some(PcgPublicationKind::Checkpoint) }
            else { None }
        });
        if let Some(kind) = publication_kind {
            context.set_stage(match kind {
                PcgPublicationKind::Checkpoint => "fem.pcg.checkpoint-page",
                PcgPublicationKind::Preview => "fem.pcg.preview-page",
                PcgPublicationKind::Complete => "fem.pcg.complete-page",
            });
            return self.step_publication(context, kind).map_err(|error| { self.publication_fault = Some(NumericalCheckpointFault::Admission); error.into() });
        }
        context.set_stage("fem.pcg");
        let mut units = 0;
        while units < self.state.batch_units && !context.should_yield() && self.state.stage != PcgStage::Complete && !self.state.preview_due && !self.state.checkpoint_due {
            let chunk = (self.state.batch_units - units).min(PCG_UNITS_PER_CHUNK).min(usize::try_from(context.fuel_remaining()).unwrap_or(usize::MAX)).max(1);
            let advanced = self.state.advance(chunk);
            self.state.checkpoint_due &= self.publishes;
            self.state.preview_due &= self.publishes;
            units += advanced;
            context.consume_fuel(advanced as u64);
            if context.is_cancelled() {
                return Ok(NumericalRun::Cancelled);
            }
        }
        Ok(NumericalRun::Yield)
    }

    pub(super) fn close_frontier(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if let Some(demand) = self.desk.retirement_demands() {
            return demand.map(Some);
        }
        if let Some(demand) = self.publication.as_ref().and_then(|publication| numerical_writer_demand(&publication.writer)) {
            return demand.map(Some);
        }
        if self.close_lane == 0 {
            if let Some(demand) = matrix_close_frontier(&self.state.a)? { return Ok(Some(demand)); }
        }
        self.state.vector_close_frontier(self.close_lane)
    }

    fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(self.close_frontier()?.unwrap_or_else(|| RetirementDemand { depth: usize::from(self.close_lane < 8), ..Default::default() }))
    }

    fn close_turn(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<InteractiveJobCloseStep, ValueError> {
        let grant = effect.grant();
        if let Some(step) = self.desk.close_step(effect) {
            return step;
        }
        if let Some(publication) = self.publication.as_mut() {
            match numerical_writer_close(&mut publication.writer, effect) {
                Some(step) => return step,
                None => self.publication = None,
            }
        }
        let maximum_bytes = grant.maximum_release_bytes;
        let (mut complete, mut items, mut bytes) = self.close_retained_step(maximum_bytes);
        for _ in 1..PCG_CLOSE_RUNGS_PER_TURN {
            if complete || (items == 0 && bytes == 0) || bytes >= maximum_bytes { break; }
            let (next_complete, next_items, next_bytes) = self.close_retained_step(maximum_bytes - bytes);
            if next_items == 0 && next_bytes == 0 { break; }
            complete = next_complete;
            items = items.max(next_items);
            bytes += next_bytes;
        }
        Ok(numerical_ladder_turn((complete, items, bytes)))
    }

    /// 🎟️ One close turn under an explicit grant; the parents that own a job (construction, restore) and the
    /// original-context `close_step` both admit it through the job's own quote.
    fn close_granted(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<InteractiveJobCloseStep, ValueError> {
        let grant = effect.grant();
        let frontier = self.close_frontier()?;
        if self.terminal_is_empty() {
            return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
        }
        if !numerical_close_gate(grant, frontier) {
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
        }
        self.close_turn(effect)?.admit(grant, self.terminal_is_empty())
    }
}

impl InteractiveJob for PcgJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_plain(cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        self.desk.borrow_outcome(descriptor)
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() {
            return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
        }
        let demand = self.close_demand()?;
        numerical_close_effect(cx, self, demand, Self::close_granted, Self::terminal_is_empty)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, ValueError> { Ok(self.close_demand()?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.depth) }

    fn terminal_is_empty(&self) -> bool {
        self.close_lane == 8 && self.publication.is_none() && self.desk.terminal_is_empty()
    }
}

impl NumericalStep for PcgJob {
    fn step_plain<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.desk.retire_due(cx, self.operation) {
            self.desk.retire_delivered(cx)?;
            return Ok(None);
        }
        let run = match self.desk.take_pending() {
            Some(run) => run,
            None => run_turn(cx, |cx| self.run(cx))?,
        };
        Ok(self.desk.admit(cx, run)?)
    }
}

/// ➰️ Jacobi-preconditioned conjugate gradient — mutates `x0` in place, converges when
/// `‖r‖ / ‖b‖ < tol_rel` or `max_iter` is reached.
pub fn pcg(a: &Csr, b: &VecD, x0: &mut VecD, tol_rel: f64, max_iter: usize) -> PcgStats {
    pcg_preconditioned(a, b, x0, tol_rel, max_iter, PcgPreconditioner::Jacobi)
}

/// 🧮️ [`pcg`] under a chosen preconditioner.
pub fn pcg_preconditioned(a: &Csr, b: &VecD, x0: &mut VecD, tol_rel: f64, max_iter: usize, preconditioner: PcgPreconditioner) -> PcgStats {
    let mut state = PcgCheckpoint::new(a.clone(), b.clone(), x0.clone(), tol_rel, max_iter, 1);
    state.preconditioner = preconditioner;
    while state.stage != PcgStage::Complete {
        state.advance_one();
    }
    let stats = PcgStats { iterations: state.iteration, residual_norm: state.residual_norm, converged: state.converged };
    for (target, scalar) in x0.0.iter_mut().zip(state.x.iter()) { *target = *scalar; }
    stats
}

/// 📡️ [`pcg_preconditioned`] reporting every finished iteration and its residual norm; `None` when `observe` cancelled by returning `false`.
pub fn pcg_observed(a: &Csr, b: &VecD, x0: &mut VecD, tol_rel: f64, max_iter: usize, preconditioner: PcgPreconditioner, observe: &mut dyn FnMut(usize, f64) -> bool) -> Option<PcgStats> {
    let mut state = PcgCheckpoint::new(a.clone(), b.clone(), x0.clone(), tol_rel, max_iter, 1);
    state.preconditioner = preconditioner;
    let mut reported = 0;
    while state.stage != PcgStage::Complete {
        state.advance_one();
        if state.iteration != reported {
            reported = state.iteration;
            if !observe(reported, state.residual_norm) { return None; }
        }
    }
    let stats = PcgStats { iterations: state.iteration, residual_norm: state.residual_norm, converged: state.converged };
    for (target, scalar) in x0.0.iter_mut().zip(state.x.iter()) { *target = *scalar; }
    Some(stats)
}

// #endregion 🔖️Pcg

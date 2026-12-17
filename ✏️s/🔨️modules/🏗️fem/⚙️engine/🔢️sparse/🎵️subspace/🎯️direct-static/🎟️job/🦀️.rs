//! 🎟️ The host turn of the direct static kernel: fuel in proportion to the multiply-adds a slice ran, typed faults for the mounted child.

use super::*;

/// 🔭 Work one slice runs before the turn re-reads its fuel, clock and cancellation.
const DIRECT_SLICE_WORK: u64 = 1 << 20;

/// 🎟️ A mounted direct static solve: [`DirectSolve`] under a host turn.
pub struct DirectSolveJob {
    kernel: DirectSolve,
}

impl DirectSolveJob {
    /// 🌱 The solve of `matrix x = rhs`; see [`DirectSolve::new`].
    pub fn new(matrix: Csr, rhs: MountedScalarSlots, tolerance: f64, storage_limit: usize) -> Self {
        Self { kernel: DirectSolve::new(matrix, rhs, tolerance, storage_limit) }
    }

    pub fn phase(&self) -> DirectPhase { self.kernel.phase() }
    pub fn kernel(&self) -> &DirectSolve { &self.kernel }

    /// 🔬 Runs the kernel without a host turn; for tests.
    #[cfg(test)]
    pub(crate) fn kernel_advance_for_test(&mut self, budget: &mut u64) -> bool { self.kernel.advance(budget) }

    /// ▶️ Runs slices until the turn's fuel or clock is spent; true once the solve is complete.
    pub fn step(&mut self, context: &mut StepContext<'_>) -> Result<bool, DirectFault> {
        loop {
            if context.is_cancelled() { return Err(DirectFault::Cancelled); }
            if context.should_yield() || context.fuel_remaining() == 0 { return Ok(false); }
            let slice = context.fuel_remaining().saturating_mul(BLOCK_WORK_PER_FUEL).min(DIRECT_SLICE_WORK);
            let mut budget = slice;
            let finished = self.kernel.advance(&mut budget);
            context.consume_fuel((slice - budget).div_ceil(BLOCK_WORK_PER_FUEL).max(1).min(context.fuel_remaining()));
            if finished { return self.kernel.fault().map_or(Ok(true), Err); }
        }
    }

    /// 🧹 One context-free close step; see [`DirectSolve::close_step`].
    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) { self.kernel.close_step(maximum_bytes) }
    pub fn terminal_is_empty(&self) -> bool { self.kernel.terminal_is_empty() }

    /// 👁️ The displacement and residual of free equation `index`.
    pub fn visual_scalar(&self, index: usize) -> Option<StaticVisualScalar> {
        Some(StaticVisualScalar::new(self.kernel.displacement(index)?, self.kernel.residual_row(index)?))
    }

    /// 📈️ `(phase ordinal, phase count, relative residual, tolerance, converged)`.
    pub fn visual_progress(&self) -> (usize, usize, f64, f64, bool) {
        (self.kernel.phase() as usize, DirectPhase::Done as usize, self.kernel.relative_residual(), self.kernel.tolerance(), self.kernel.converged())
    }

    /// 🎼️ Moves the stiffness owner out once the solve is complete.
    pub fn take_completed_matrix(&mut self) -> Option<Csr> { self.kernel.take_completed_matrix() }

    /// 📦️ Returns both original inputs for an iterative retry after direct storage refusal.
    pub fn take_storage_rejected_inputs(&mut self) -> Option<(Csr, MountedScalarSlots)> { self.kernel.take_storage_rejected_inputs() }
}

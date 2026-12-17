//! 🎟️ The host turn of the block eigen kernel: fuel in proportion to the multiply-adds a slice ran, paged inputs released under the turn's release grant, typed results for the mounted child.

use super::*;

/// 🔭 Work one slice runs before the turn re-reads its fuel, clock and cancellation.
const BLOCK_SLICE_WORK: u64 = 1 << 20;

/// 🧹 Release steps one turn runs back to back: each frees one element or one empty page, so a paged input of millions of entries is released in tens of turns.
const BLOCK_RELEASE_STEPS_PER_TURN: u64 = 1 << 20;
/// ⛽️ Release steps one unit of fuel pays for.
const BLOCK_RELEASE_STEPS_PER_FUEL: u64 = 4;

/// 🎟️ A mounted block eigen solve: [`BlockEigen`] under a host turn.
pub struct BlockEigenJob {
    kernel: BlockEigen,
}

impl BlockEigenJob {
    /// 🌱 The solve of `modes` pairs of `K φ = λ B φ`; see [`BlockEigen::new`].
    pub fn new(operation: Operation, stiffness: Csr, right: BlockRight, modes: usize, max_iterations: usize, tolerance: f64, storage_limit: usize) -> Self {
        Self { kernel: BlockEigen::new(stiffness, right, modes, max_iterations, tolerance, storage_limit, operation.seed) }
    }

    pub fn phase(&self) -> BlockPhase { self.kernel.phase() }
    pub fn kernel(&self) -> &BlockEigen { &self.kernel }

    /// ▶️ Runs slices until the turn's fuel or clock is spent; true once the solve is complete.
    pub fn step(&mut self, context: &mut StepContext<'_>) -> Result<bool, &'static [u8]> {
        loop {
            if context.is_cancelled() { return Err(b"fem3d.numerical-cancelled"); }
            if context.should_yield() || context.fuel_remaining() == 0 { return Ok(false); }
            if self.kernel.releasing() {
                let grant = context.retained_grant();
                if grant.maximum_items == 0 || grant.maximum_release_bytes == 0 || context.fuel_remaining() < 2 { return Ok(false); }
                let (mut released, mut steps) = (0usize, 0u64);
                while self.kernel.releasing() && released < grant.maximum_release_bytes && steps < BLOCK_RELEASE_STEPS_PER_TURN && !context.should_yield() && context.fuel_remaining() > 1 {
                    let (_, _, bytes) = self.kernel.release_step(grant.maximum_release_bytes - released);
                    released += bytes;
                    steps += 1;
                    if steps % BLOCK_RELEASE_STEPS_PER_FUEL == 0 && context.fuel_remaining() > 1 { context.consume_fuel(1); }
                }
                context.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: released, ..Default::default() }).map_err(|_| b"fem3d.numerical-modal-transfer" as &'static [u8])?;
                if context.fuel_remaining() > 1 { context.consume_fuel(1); }
                if self.kernel.releasing() { return Ok(false); }
                continue;
            }
            let slice = context.fuel_remaining().saturating_mul(BLOCK_WORK_PER_FUEL).min(BLOCK_SLICE_WORK);
            let mut budget = slice;
            let finished = self.kernel.advance(&mut budget);
            context.consume_fuel((slice - budget).div_ceil(BLOCK_WORK_PER_FUEL).max(1).min(context.fuel_remaining()));
            if finished {
                return match self.kernel.fault() {
                    None => Ok(true),
                    Some(BlockFault::Input) => Err(b"fem3d.numerical-modal-mass"),
                    Some(BlockFault::Storage) => Err(b"fem3d.numerical-modal-storage"),
                    Some(BlockFault::Pivot) => Err(b"fem3d.numerical-modal-pivot"),
                    Some(BlockFault::Numerical) => Err(b"fem3d.numerical-modal-numerical"),
                };
            }
        }
    }

    /// 🧹 One context-free close step; see [`BlockEigen::close_step`].
    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) { self.kernel.close_step(maximum_bytes) }
    pub fn terminal_is_empty(&self) -> bool { self.kernel.terminal_is_empty() }

    /// 🧭 Whether the finished solve found its positive spectrum, none, or did not converge.
    pub fn spectrum(&self) -> SubspaceSpectrum { self.kernel.spectrum() }

    /// 🧭 Classifies the finished solve for `index`; `geometric` names a buckling pencil.
    pub fn outcome(&self, index: usize, geometric: bool) -> EigenOutcome { self.kernel.outcome(index, geometric) }

    /// 🎬 Component `index` of mode `mode` and its eigenvalue.
    pub fn visual_mode_scalar(&self, mode: usize, index: usize) -> Option<(f64, f64)> { self.kernel.mode_scalar(mode, index) }

    /// 📊 `(iteration, maximum iterations, residual, converged)`.
    pub fn visual_progress(&self) -> (usize, usize, f64, bool) { (self.kernel.iteration(), self.kernel.max_iterations(), self.kernel.residual(), self.kernel.converged()) }

    /// 🔬 Dense `(order, K, B)` for a third-party cross-check; diagnostic only.
    pub fn dense_pencil(&self) -> Option<(usize, Vec<f64>, Vec<f64>)> { self.kernel.dense_pencil() }
}

//! 🌬️ Block shift-invert eigensolver of the generalized pencil `Kφ = λBφ` for a large sparse positive definite `K` and a symmetric `B` (a lumped mass, or the negated geometric stiffness): a fill-reducing minimum degree order, one `LDLᵀ` factor, then block subspace iteration with Rayleigh-Ritz in the `K` inner product. Every phase is a work-budgeted slice, so a host turn pays fuel in proportion to the multiply-adds it ran. See [`super`] for the paged per-scalar solver this replaces on large mounted models.

use super::*;
use semio_s_fem_sparse::MountedScalarSlots;

#[path = "🪢️minimum-degree/🦀️.rs"]
mod minimum_degree;
pub use minimum_degree::MinimumDegree;

#[path = "🧱️ordered-ldl/🦀️.rs"]
mod ordered_ldl;
pub use ordered_ldl::{LdlFault, OrderedLdl, SolveCursor};

#[path = "🎟️turn/🦀️.rs"]
mod turn;
pub use turn::BlockEigenJob;

#[path = "🧮️dense-block/🦀️.rs"]
mod dense_block;
pub use dense_block::*;

/// ⛽️ Multiply-adds one unit of host fuel pays for (a turn of 100 000 fuel is about a 4 ms release slice).
pub const BLOCK_WORK_PER_FUEL: u64 = 8;

/// 🧭 The most columns the block holds.
pub const BLOCK_MAXIMUM_COLUMNS: usize = 128;

/// 🎯 Fraction of the tolerance one Ritz value may still move between iterations: the error of a slowly converging value is several times its last change.
const BLOCK_STABLE_FRACTION: f64 = 0.02;

/// 🌡️ Power steps that estimate the spectral radius of `K⁻¹B` for the shift.
const SHIFT_POWER_STEPS: usize = 24;
/// 🌡️ Shift margin per estimated radius when the dominant eigenvalue is positive.
const SHIFT_POSITIVE_MARGIN: f64 = 0.1;
/// 🌡️ Shift margin per estimated radius when the dominant eigenvalue is negative.
const SHIFT_NEGATIVE_MARGIN: f64 = 0.75;

/// 🚫 Why the block solver stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockFault {
    /// 📥 An input entry or mass is not finite, or a mass is not positive, or the request has no shape.
    Input,
    /// 🪣 The factor and blocks would not fit the storage the caller admitted.
    Storage,
    /// 🔻 `K` is not positive definite.
    Pivot,
    /// 🧮 The block lost rank.
    Numerical,
}

/// 📐 The right matrix of the pencil as the owner the caller holds it in: a positive lumped diagonal, a positive semidefinite matrix (a consistent mass: no spectral shift is needed) or any symmetric matrix (a geometric stiffness: the spectral shift ranks positive modes above negative ones).
pub enum BlockRight {
    Diagonal(MountedScalarSlots),
    Semidefinite(Csr),
    General(Csr),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockPhase {
    CopyStiffness,
    CopyRight,
    Release,
    Adjacency,
    Order,
    Permute,
    Symbolic,
    Numeric,
    Initialize,
    Shift,
    Iterate,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Start,
    Product,
    Solve,
    Gram,
    Rotate,
    Update,
    Output,
    InitProduct,
    InitGram,
    InitScale,
    ShiftProduct,
    ShiftSolve,
    ShiftNorm,
}

/// 🗜️ A plain compressed row matrix the kernels of this crate gather their paged inputs into.
pub(crate) struct Sparse {
    pub(crate) pointer: Vec<u32>,
    pub(crate) index: Vec<u32>,
    pub(crate) value: Vec<f64>,
}

impl Sparse {
    pub(crate) fn empty() -> Self { Self { pointer: Vec::new(), index: Vec::new(), value: Vec::new() } }
    pub(crate) fn average_row(&self, n: usize) -> u64 { (self.value.len() / n.max(1)) as u64 + 2 }
}

/// 🌬️ The block eigen kernel; see the module documentation.
pub struct BlockEigen {
    n: usize,
    p: usize,
    m: usize,
    tolerance: f64,
    max_iterations: usize,
    storage_limit: usize,
    seed: u64,
    phase: BlockPhase,
    step: Step,
    cursor: usize,
    sub: usize,
    semidefinite_right: bool,
    right_entries: usize,
    stiffness_input: Option<Csr>,
    right_input: Option<BlockRight>,
    original_k: Sparse,
    original_b: Sparse,
    ordering: Option<MinimumDegree>,
    permutation: Vec<u32>,
    inverse: Vec<u32>,
    full_k: Sparse,
    perm_b: Sparse,
    factor: Option<OrderedLdl>,
    solve_cursor: SolveCursor,
    x: Vec<f64>,
    kx: Vec<f64>,
    bx: Vec<f64>,
    w: Vec<f64>,
    y: Vec<f64>,
    ky: Vec<f64>,
    probe: Vec<f64>,
    probe_product: Vec<f64>,
    gram: Vec<f64>,
    rotation: Vec<f64>,
    theta: Vec<f64>,
    previous_theta: Vec<f64>,
    residual_sq: Vec<f64>,
    shift: f64,
    shift_ratio: f64,
    shift_tangent: f64,
    shift_norm_x: f64,
    relative_residual: Vec<f64>,
    cholesky: Vec<f64>,
    iteration: usize,
    converged: bool,
    positives: usize,
    column_scale: Vec<f64>,
    fault: Option<BlockFault>,
    factor_entries: usize,
}

fn splitmix(mut bits: u64) -> f64 {
    bits = bits.wrapping_add(0x9e3779b97f4a7c15);
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d049bb133111eb);
    bits ^= bits >> 31;
    (bits >> 11) as f64 / 9007199254740992.0 - 0.5
}

impl BlockEigen {
    /// 🌱 `modes` wanted pairs over the stiffness `K` and the right matrix; `storage_limit` bounds the bytes the factor and blocks may own.
    pub fn new(stiffness: Csr, right: BlockRight, modes: usize, max_iterations: usize, tolerance: f64, storage_limit: usize, seed: u64) -> Self {
        let n = stiffness.n;
        let m = semio_s_fem_sparse::eigen_block_columns(n, modes).min(BLOCK_MAXIMUM_COLUMNS);
        let semidefinite_right = matches!(right, BlockRight::Diagonal(_) | BlockRight::Semidefinite(_));
        let shapeless = n == 0 || modes == 0 || modes > m;
        let mut kernel = Self::emptied();
        kernel.n = n;
        kernel.p = modes;
        kernel.m = m;
        kernel.tolerance = tolerance;
        kernel.max_iterations = max_iterations;
        kernel.storage_limit = storage_limit;
        kernel.seed = seed;
        kernel.semidefinite_right = semidefinite_right;
        kernel.stiffness_input = Some(stiffness);
        kernel.right_input = Some(right);
        kernel.phase = if shapeless { BlockPhase::Release } else { BlockPhase::CopyStiffness };
        kernel.fault = shapeless.then_some(BlockFault::Input);
        kernel
    }

    fn emptied() -> Self {
        Self { n: 0, p: 0, m: 0, tolerance: 0.0, max_iterations: 0, storage_limit: 0, seed: 0, phase: BlockPhase::Done, step: Step::Start, cursor: 0, sub: 0, semidefinite_right: false, right_entries: 0, stiffness_input: None, right_input: None, original_k: Sparse::empty(), original_b: Sparse::empty(), ordering: None, permutation: Vec::new(), inverse: Vec::new(), full_k: Sparse::empty(), perm_b: Sparse::empty(), factor: None, solve_cursor: SolveCursor::default(), x: Vec::new(), kx: Vec::new(), bx: Vec::new(), w: Vec::new(), y: Vec::new(), ky: Vec::new(), probe: Vec::new(), probe_product: Vec::new(), gram: Vec::new(), rotation: Vec::new(), theta: Vec::new(), previous_theta: Vec::new(), residual_sq: Vec::new(), shift: 0.0, shift_ratio: 0.0, shift_tangent: 0.0, shift_norm_x: 0.0, relative_residual: Vec::new(), cholesky: Vec::new(), iteration: 0, converged: false, positives: 0, column_scale: Vec::new(), fault: None, factor_entries: 0 }
    }

    pub fn phase(&self) -> BlockPhase { self.phase }
    pub fn fault(&self) -> Option<BlockFault> { self.fault }
    pub fn order(&self) -> usize { self.n }
    pub fn block_columns(&self) -> usize { self.m }
    pub fn converged(&self) -> bool { self.converged }
    pub fn positive_count(&self) -> usize { self.positives }
    pub fn right_is_empty(&self) -> bool { self.right_entries == 0 }
    pub fn iteration(&self) -> usize { self.iteration }
    pub fn max_iterations(&self) -> usize { self.max_iterations }
    pub fn factor_entries(&self) -> usize { self.factor_entries }
    pub fn requested(&self) -> usize { self.p }

    /// 🧹 Whether the kernel awaits the release of its paged inputs.
    pub fn releasing(&self) -> bool { self.phase == BlockPhase::Release }

    /// 🧹 Frees the paged inputs in steps of at most `maximum_bytes`; the last step moves the kernel on.
    pub fn release_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if let Some(matrix) = self.stiffness_input.as_mut() {
            let step = matrix.close_step(maximum_bytes);
            if step.0 { self.stiffness_input = None; return (false, step.1.max(1), step.2); }
            return step;
        }
        if let Some(right) = self.right_input.as_mut() {
            let step = match right { BlockRight::Diagonal(slots) => slots.close_step(maximum_bytes), BlockRight::Semidefinite(matrix) | BlockRight::General(matrix) => matrix.close_step(maximum_bytes) };
            if step.0 { self.right_input = None; return (false, step.1.max(1), step.2); }
            return step;
        }
        self.phase = if self.fault.is_some() { BlockPhase::Done } else { BlockPhase::Adjacency };
        self.cursor = 0;
        (true, 1, 0)
    }

    /// 🧹 Closes every owner: the paged inputs in steps of at most `maximum_bytes`, then the plain buffers at once.
    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if self.stiffness_input.is_some() || self.right_input.is_some() { return self.release_step(maximum_bytes); }
        if self.terminal_is_empty() { return (true, 0, 0); }
        *self = Self::emptied();
        (false, 1, 0)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.stiffness_input.is_none() && self.right_input.is_none() && self.n == 0
    }

    fn fail(&mut self, fault: BlockFault) {
        self.fault = Some(fault);
        self.phase = BlockPhase::Done;
    }

    /// 📖 The eigenvalues `λ = 1/θ` of the positive Ritz values, ascending.
    pub fn eigenvalues(&self) -> Vec<f64> {
        self.theta.iter().take(self.positives).map(|theta| theta.recip()).collect()
    }

    /// 📖 The relative residual of the first Ritz pair, for progress.
    pub fn residual(&self) -> f64 {
        self.relative_residual.first().copied().unwrap_or(f64::INFINITY)
    }

    /// 📖 The worst relative residual of the wanted pairs, for a stalled solve.
    pub fn worst_residual(&self) -> f64 {
        self.relative_residual.iter().take(self.p).copied().fold(0.0, f64::max)
    }

    /// 🧭 Whether the finished solve found its positive spectrum, none, or did not converge.
    pub fn spectrum(&self) -> SubspaceSpectrum {
        if !self.converged { SubspaceSpectrum::Unresolved } else if self.positives == 0 { SubspaceSpectrum::NoPositive } else { SubspaceSpectrum::Positive { available: self.positives } }
    }

    /// 🧭 Classifies the finished solve for `index`; `geometric` names a buckling pencil.
    pub fn outcome(&self, index: usize, geometric: bool) -> EigenOutcome {
        match self.spectrum() {
            SubspaceSpectrum::Unresolved => EigenOutcome::NotConverged,
            SubspaceSpectrum::Positive { available } if index < available => EigenOutcome::Solved,
            SubspaceSpectrum::Positive { available } => EigenOutcome::BeyondAvailable { available },
            SubspaceSpectrum::NoPositive if !geometric => EigenOutcome::BeyondAvailable { available: 0 },
            SubspaceSpectrum::NoPositive if self.right_is_empty() => EigenOutcome::NoLoad,
            SubspaceSpectrum::NoPositive => EigenOutcome::TensionDominated,
        }
    }

    /// 🎬 Mode `mode` over every equation (original numbering), scaled to unit maximum.
    pub fn mode_vector(&self, mode: usize) -> Option<Vec<f64>> {
        (0..self.n).map(|equation| self.mode_scalar(mode, equation).map(|(value, _)| value)).collect()
    }

    /// 🎬 Component `equation` (original numbering) of mode `mode`, scaled to unit maximum, with its eigenvalue.
    pub fn mode_scalar(&self, mode: usize, equation: usize) -> Option<(f64, f64)> {
        if mode >= self.positives || equation >= self.n || self.y.is_empty() { return None; }
        let row = self.inverse[equation] as usize;
        Some((self.y[row * self.m + mode] * self.column_scale[mode], self.theta[mode].recip()))
    }

    /// 🔬 Dense row-major `(order, K, B)` in the original numbering for a third-party cross-check; diagnostic only.
    pub fn dense_pencil(&self) -> Option<(usize, Vec<f64>, Vec<f64>)> {
        let n = self.n;
        if self.permutation.len() != n || self.full_k.pointer.len() != n + 1 || self.perm_b.pointer.len() != n + 1 { return None; }
        let (mut k, mut b) = (vec![0.0; n * n], vec![0.0; n * n]);
        for row in 0..n {
            let at = self.permutation[row] as usize * n;
            for entry in self.full_k.pointer[row] as usize..self.full_k.pointer[row + 1] as usize { k[at + self.permutation[self.full_k.index[entry] as usize] as usize] += self.full_k.value[entry]; }
            for entry in self.perm_b.pointer[row] as usize..self.perm_b.pointer[row + 1] as usize { b[at + self.permutation[self.perm_b.index[entry] as usize] as usize] += self.perm_b.value[entry]; }
        }
        Some((n, k, b))
    }

    /// ⏭ Advances by at most `budget` work units; true once the solve is over (converged, exhausted or faulted). A releasing kernel returns false until the caller has run [`Self::release_step`] to its end.
    pub fn advance(&mut self, budget: &mut u64) -> bool {
        while *budget > 0 && self.phase != BlockPhase::Done {
            match self.phase {
                BlockPhase::CopyStiffness => self.copy_stiffness(budget),
                BlockPhase::CopyRight => self.copy_right(budget),
                BlockPhase::Release => return false,
                BlockPhase::Adjacency => self.adjacency(budget),
                BlockPhase::Order => self.order_step(budget),
                BlockPhase::Permute => self.permute(budget),
                BlockPhase::Symbolic => self.symbolic(budget),
                BlockPhase::Numeric => self.numeric(budget),
                BlockPhase::Initialize => self.initialize(budget),
                BlockPhase::Shift => self.shift_step(budget),
                BlockPhase::Iterate => self.iterate(budget),
                BlockPhase::Done => {}
            }
        }
        if self.phase == BlockPhase::Done && std::env::var_os("WS42_KEEP").is_none() { self.release_workspaces(); }
        self.phase == BlockPhase::Done
    }

    /// 🧹 Whether the ordering, the factor, both matrices and every iteration block are freed: true from the moment the solve is over, so a displayed result owns the modes and nothing else.
    pub fn workspaces_released(&self) -> bool {
        self.ordering.is_none() && self.factor.is_none() && self.permutation.is_empty()
            && [&self.original_k, &self.original_b, &self.full_k, &self.perm_b].iter().all(|matrix| matrix.pointer.capacity() + matrix.index.capacity() + matrix.value.capacity() == 0)
            && [&self.x, &self.kx, &self.bx, &self.w, &self.ky, &self.probe, &self.probe_product, &self.gram, &self.rotation, &self.cholesky, &self.previous_theta, &self.residual_sq].iter().all(|block| block.capacity() == 0)
    }

    /// 🧹 Frees every workspace the iteration needed (ordering, factor, matrices, blocks) once the solve is over: a finished kernel keeps only what [`Self::mode_scalar`], the spectrum and the progress read, so a displayed result no longer owns the factor.
    fn release_workspaces(&mut self) {
        self.ordering = None;
        self.factor = None;
        self.original_k = Sparse::empty();
        self.original_b = Sparse::empty();
        self.full_k = Sparse::empty();
        self.perm_b = Sparse::empty();
        self.permutation = Vec::new();
        for block in [&mut self.x, &mut self.kx, &mut self.bx, &mut self.w, &mut self.ky, &mut self.probe, &mut self.probe_product, &mut self.gram, &mut self.rotation, &mut self.cholesky, &mut self.previous_theta, &mut self.residual_sq] { *block = Vec::new(); }
    }

    fn copy_stiffness(&mut self, budget: &mut u64) {
        let Some(input) = self.stiffness_input.as_ref() else { self.fail(BlockFault::Numerical); return };
        let n = self.n;
        if self.original_k.pointer.is_empty() { self.original_k.pointer.reserve_exact(n + 1); self.original_k.pointer.push(0); }
        let mut spent = 0u64;
        while self.cursor < n && spent < *budget {
            let (start, end) = (input.indptr(self.cursor).unwrap_or(0) as usize, input.indptr(self.cursor + 1).unwrap_or(0) as usize);
            for entry in start..end {
                let (Some(column), Some(value)) = (input.index(entry), input.value(entry)) else { self.fail(BlockFault::Input); return };
                if column as usize >= n || !value.is_finite() { self.fail(BlockFault::Input); return; }
                self.original_k.index.push(column);
                self.original_k.value.push(value);
            }
            self.original_k.pointer.push(self.original_k.index.len() as u32);
            spent += 4 * (end - start) as u64 + 8;
            self.cursor += 1;
        }
        *budget = budget.saturating_sub(spent.max(1));
        if self.cursor == n { self.phase = BlockPhase::CopyRight; self.cursor = 0; }
    }

    fn copy_right(&mut self, budget: &mut u64) {
        let n = self.n;
        let mut spent = 0u64;
        if self.original_b.pointer.is_empty() { self.original_b.pointer.push(0); }
        match self.right_input.as_ref() {
            None => { self.fail(BlockFault::Numerical); return; }
            Some(BlockRight::Diagonal(slots)) => {
                while self.cursor < n && spent < *budget {
                    let Some(value) = slots.get(self.cursor) else { self.fail(BlockFault::Input); return };
                    if !value.is_finite() || value <= 0.0 { self.fail(BlockFault::Input); return; }
                    self.original_b.index.push(self.cursor as u32);
                    self.original_b.value.push(value);
                    self.original_b.pointer.push(self.original_b.index.len() as u32);
                    self.cursor += 1;
                    spent += 6;
                }
            }
            Some(BlockRight::Semidefinite(matrix) | BlockRight::General(matrix)) => {
                while self.cursor < n && spent < *budget {
                    let (start, end) = (matrix.indptr(self.cursor).unwrap_or(0) as usize, matrix.indptr(self.cursor + 1).unwrap_or(0) as usize);
                    for entry in start..end {
                        let (Some(column), Some(value)) = (matrix.index(entry), matrix.value(entry)) else { self.fail(BlockFault::Input); return };
                        if column as usize >= n || !value.is_finite() { self.fail(BlockFault::Input); return; }
                        self.original_b.index.push(column);
                        self.original_b.value.push(value);
                    }
                    self.original_b.pointer.push(self.original_b.index.len() as u32);
                    spent += 4 * (end - start) as u64 + 8;
                    self.cursor += 1;
                }
            }
        }
        *budget = budget.saturating_sub(spent.max(1));
        if self.cursor == n {
            self.right_entries = self.original_b.value.iter().filter(|value| **value != 0.0).count();
            self.phase = BlockPhase::Release;
        }
    }

    fn adjacency(&mut self, budget: &mut u64) {
        let n = self.n;
        let ordering = self.ordering.get_or_insert_with(|| MinimumDegree::new(n));
        let mut spent = 0u64;
        while self.cursor < n && spent < *budget {
            let row = self.cursor;
            let mut neighbours: Vec<u32> = self.original_k.index[self.original_k.pointer[row] as usize..self.original_k.pointer[row + 1] as usize].iter().copied().filter(|&column| column as usize != row).collect();
            neighbours.sort_unstable();
            neighbours.dedup();
            spent += 3 * neighbours.len() as u64 + 4;
            ordering.set_row(row, neighbours);
            self.cursor += 1;
        }
        *budget = budget.saturating_sub(spent.max(1));
        if self.cursor == n { self.phase = BlockPhase::Order; }
    }

    fn order_step(&mut self, budget: &mut u64) {
        let Some(ordering) = self.ordering.as_mut() else { self.fail(BlockFault::Numerical); return };
        if ordering.advance(budget) {
            self.permutation = self.ordering.take().map(MinimumDegree::into_order).unwrap_or_default();
            self.inverse = vec![0; self.n];
            for (new, &old) in self.permutation.iter().enumerate() { self.inverse[old as usize] = new as u32; }
            self.cursor = 0;
            self.phase = BlockPhase::Permute;
        }
    }

    fn permute(&mut self, budget: &mut u64) {
        let n = self.n;
        if self.full_k.pointer.is_empty() { self.full_k.pointer.push(0); self.perm_b.pointer.push(0); }
        let mut spent = 0u64;
        while self.cursor < n && spent < *budget {
            let old = self.permutation[self.cursor] as usize;
            for entry in self.original_k.pointer[old] as usize..self.original_k.pointer[old + 1] as usize {
                self.full_k.index.push(self.inverse[self.original_k.index[entry] as usize]);
                self.full_k.value.push(self.original_k.value[entry]);
            }
            self.full_k.pointer.push(self.full_k.index.len() as u32);
            for entry in self.original_b.pointer[old] as usize..self.original_b.pointer[old + 1] as usize {
                self.perm_b.index.push(self.inverse[self.original_b.index[entry] as usize]);
                self.perm_b.value.push(self.original_b.value[entry]);
            }
            self.perm_b.pointer.push(self.perm_b.index.len() as u32);
            spent += 4 * (self.full_k.pointer[self.cursor + 1] - self.full_k.pointer[self.cursor]) as u64 + 8;
            self.cursor += 1;
        }
        *budget = budget.saturating_sub(spent.max(1));
        if self.cursor == n {
            self.original_k = Sparse::empty();
            self.original_b = Sparse::empty();
            let (mut pointer, mut index, mut value, mut diagonal) = (vec![0u32; 1], Vec::new(), Vec::new(), vec![0.0; n]);
            for row in 0..n {
                for entry in self.full_k.pointer[row] as usize..self.full_k.pointer[row + 1] as usize {
                    let column = self.full_k.index[entry] as usize;
                    if column < row { index.push(column as u32); value.push(self.full_k.value[entry]); } else if column == row { diagonal[row] += self.full_k.value[entry]; }
                }
                pointer.push(index.len() as u32);
            }
            self.factor = Some(OrderedLdl::new(n, pointer, index, value, diagonal));
            self.phase = BlockPhase::Symbolic;
        }
    }

    fn symbolic(&mut self, budget: &mut u64) {
        let Some(factor) = self.factor.as_mut() else { self.fail(BlockFault::Numerical); return };
        if !factor.advance_symbolic(budget) { return; }
        let entries = factor.factor_entries();
        self.factor_entries = entries;
        let bytes = entries.saturating_mul(12).saturating_add(self.n.saturating_mul(self.m).saturating_mul(8 * 6)).saturating_add((self.full_k.value.len() + self.perm_b.value.len()) * 12);
        if bytes > self.storage_limit { self.fail(BlockFault::Storage); return; }
        if factor.allocate().is_err() { self.fail(BlockFault::Storage); return; }
        self.phase = BlockPhase::Numeric;
    }

    fn numeric(&mut self, budget: &mut u64) {
        let Some(factor) = self.factor.as_mut() else { self.fail(BlockFault::Numerical); return };
        match factor.advance_numeric(budget) {
            Ok(true) => { factor.release_inputs(); self.phase = BlockPhase::Initialize; self.start_pass(Step::Start); }
            Ok(false) => {}
            Err(_) => self.fail(BlockFault::Pivot),
        }
    }

    fn rows(&mut self, per_row: u64, budget: &mut u64) -> Option<(usize, usize)> {
        if self.cursor >= self.n { return None; }
        let rows = ((*budget / per_row.max(1)).max(1) as usize).min(self.n - self.cursor).min(4096);
        let (lo, hi) = (self.cursor, self.cursor + rows);
        self.cursor = hi;
        *budget = budget.saturating_sub(rows as u64 * per_row.max(1));
        Some((lo, hi))
    }

    fn start_pass(&mut self, step: Step) {
        self.step = step;
        self.cursor = 0;
        self.solve_cursor = SolveCursor::default();
    }

    fn initialize(&mut self, budget: &mut u64) {
        let (n, m) = (self.n, self.m);
        match self.step {
            Step::Start => {
                self.x = (0..n * m).map(|index| if m == n { f64::from(index / m == index % m) } else { splitmix((index as u64).wrapping_add(self.seed)) }).collect();
                for block in [&mut self.kx, &mut self.bx, &mut self.w, &mut self.y, &mut self.ky] { *block = vec![0.0; n * m]; }
                self.gram = vec![0.0; m * m];
                self.rotation = vec![0.0; m * m];
                self.theta = vec![0.0; m];
                self.previous_theta = vec![f64::NAN; m];
                self.residual_sq = vec![0.0; m];
                self.relative_residual = vec![f64::INFINITY; m];
                self.column_scale = vec![1.0; m];
                *budget = budget.saturating_sub((2 * n * m) as u64);
                self.start_pass(Step::InitProduct);
            }
            Step::InitProduct => {
                let per_row = self.full_k.average_row(n) * m as u64;
                let Some((lo, hi)) = self.rows(per_row, budget) else { self.gram.fill(0.0); self.start_pass(Step::InitGram); return };
                spmv_rows(&self.full_k.pointer, &self.full_k.index, &self.full_k.value, &self.x, &mut self.kx, m, lo, hi);
            }
            Step::InitGram => {
                let Some((lo, hi)) = self.rows((m * m) as u64, budget) else {
                    match cholesky_upper(&self.gram, m) { Some(r) => { self.cholesky = r; self.start_pass(Step::InitScale); } None => self.fail(BlockFault::Numerical) }
                    return;
                };
                for row in lo..hi { accumulate_gram(&mut self.gram, &self.x[row * m..row * m + m], &self.kx[row * m..row * m + m], m); }
            }
            _ => {
                let Some((lo, hi)) = self.rows((m * m) as u64, budget) else {
                    self.iteration = 0;
                    self.shift = 0.0;
                    if self.semidefinite_right || m == n {
                        self.start_pass(Step::Product);
                        self.phase = BlockPhase::Iterate;
                    } else {
                        self.probe = (0..n).map(|row| self.x[row * m]).collect();
                        self.probe_product = vec![0.0; n];
                        self.sub = 0;
                        self.start_pass(Step::ShiftProduct);
                        self.phase = BlockPhase::Shift;
                    }
                    return;
                };
                right_divide_upper(&mut self.x[lo * m..hi * m], &self.cholesky, m);
                right_divide_upper(&mut self.kx[lo * m..hi * m], &self.cholesky, m);
            }
        }
    }

    fn shift_step(&mut self, budget: &mut u64) {
        let n = self.n;
        match self.step {
            Step::ShiftProduct => {
                let per_row = self.perm_b.average_row(n);
                let Some((lo, hi)) = self.rows(per_row, budget) else {
                    self.shift_tangent = (0..n).map(|row| self.probe[row] * self.probe_product[row]).sum();
                    self.shift_norm_x = self.probe.iter().map(|value| value * value).sum::<f64>();
                    if self.probe_product.iter().all(|value| *value == 0.0) {
                        self.converged = true;
                        self.positives = 0;
                        self.phase = BlockPhase::Done;
                        return;
                    }
                    self.probe.copy_from_slice(&self.probe_product);
                    self.start_pass(Step::ShiftSolve);
                    return;
                };
                let source = self.probe.clone();
                spmv_rows(&self.perm_b.pointer, &self.perm_b.index, &self.perm_b.value, &source, &mut self.probe_product, 1, lo, hi);
            }
            Step::ShiftSolve => {
                let Some(factor) = self.factor.as_ref() else { self.fail(BlockFault::Numerical); return };
                if factor.solve(&mut self.probe, 1, &mut self.solve_cursor, budget) { self.start_pass(Step::ShiftNorm); }
            }
            _ => {
                let norm_y = self.probe.iter().map(|value| value * value).sum::<f64>();
                *budget = budget.saturating_sub(n as u64);
                self.shift_ratio = (norm_y / self.shift_norm_x).sqrt();
                if !self.shift_ratio.is_finite() { self.fail(BlockFault::Numerical); return; }
                let scale = norm_y.sqrt().recip();
                self.sub += 1;
                if self.sub >= SHIFT_POWER_STEPS || !scale.is_finite() {
                    let margin = if self.shift_tangent < 0.0 { SHIFT_NEGATIVE_MARGIN } else { SHIFT_POSITIVE_MARGIN };
                    self.shift = self.shift_ratio * margin * (1.0 + 64.0 * f64::EPSILON);
                    self.start_pass(Step::Product);
                    self.phase = BlockPhase::Iterate;
                    return;
                }
                for value in &mut self.probe { *value *= scale; }
                self.start_pass(Step::ShiftProduct);
            }
        }
    }

    fn iterate(&mut self, budget: &mut u64) {
        let (n, m) = (self.n, self.m);
        match self.step {
            Step::Product => {
                let per_row = self.perm_b.average_row(n) * m as u64;
                let Some((lo, hi)) = self.rows(per_row, budget) else {
                    self.w.copy_from_slice(&self.bx);
                    self.start_pass(Step::Solve);
                    return;
                };
                spmv_rows(&self.perm_b.pointer, &self.perm_b.index, &self.perm_b.value, &self.x, &mut self.bx, m, lo, hi);
            }
            Step::Solve => {
                let Some(factor) = self.factor.as_ref() else { self.fail(BlockFault::Numerical); return };
                if factor.solve(&mut self.w, m, &mut self.solve_cursor, budget) { self.gram.fill(0.0); self.start_pass(Step::Gram); }
            }
            Step::Gram => {
                let Some((lo, hi)) = self.rows((m * m) as u64, budget) else {
                    for a in 0..m { for b in 0..a { self.gram[a * m + b] = self.gram[b * m + a]; } }
                    let (values, vectors) = symmetric_eigen_descending(&self.gram, m);
                    self.previous_theta.copy_from_slice(&self.theta);
                    self.theta = values;
                    self.rotation = vectors;
                    self.residual_sq.fill(0.0);
                    self.gram.fill(0.0);
                    self.start_pass(Step::Rotate);
                    return;
                };
                for row in lo..hi { accumulate_gram(&mut self.gram, &self.x[row * m..row * m + m], &self.bx[row * m..row * m + m], m); }
            }
            Step::Rotate => {
                let Some((lo, hi)) = self.rows((6 * m * m) as u64, budget) else { self.finish_rotation(); return };
                let (mut xq, mut wq, mut bq, mut kq) = (vec![0.0; m], vec![0.0; m], vec![0.0; m], vec![0.0; m]);
                for row in lo..hi {
                    let at = row * m..row * m + m;
                    rotate_row(&self.x[at.clone()], &self.rotation, m, &mut xq);
                    rotate_row(&self.w[at.clone()], &self.rotation, m, &mut wq);
                    rotate_row(&self.bx[at.clone()], &self.rotation, m, &mut bq);
                    rotate_row(&self.kx[at.clone()], &self.rotation, m, &mut kq);
                    for j in 0..m {
                        let d = wq[j] - self.theta[j] * xq[j];
                        self.residual_sq[j] += d * (bq[j] - self.theta[j] * kq[j]);
                        self.y[row * m + j] = wq[j] + self.shift * xq[j];
                        self.ky[row * m + j] = bq[j] + self.shift * kq[j];
                    }
                    accumulate_gram(&mut self.gram, &self.y[at.clone()], &self.ky[at], m);
                }
            }
            Step::Update => {
                let Some((lo, hi)) = self.rows((2 * m * m) as u64, budget) else {
                    std::mem::swap(&mut self.x, &mut self.y);
                    std::mem::swap(&mut self.kx, &mut self.ky);
                    self.iteration += 1;
                    self.start_pass(Step::Product);
                    return;
                };
                right_divide_upper(&mut self.y[lo * m..hi * m], &self.cholesky, m);
                right_divide_upper(&mut self.ky[lo * m..hi * m], &self.cholesky, m);
            }
            _ => {
                let Some((lo, hi)) = self.rows((2 * m * m) as u64, budget) else {
                    for column in 0..m {
                        let largest = (0..n).map(|row| self.y[row * m + column].abs()).fold(0.0, f64::max);
                        self.column_scale[column] = if largest > 0.0 { largest.recip() } else { 1.0 };
                    }
                    self.phase = BlockPhase::Done;
                    return;
                };
                let mut out = vec![0.0; m];
                for row in lo..hi {
                    rotate_row(&self.x[row * m..row * m + m], &self.rotation, m, &mut out);
                    self.y[row * m..row * m + m].copy_from_slice(&out);
                }
            }
        }
    }

    fn finish_rotation(&mut self) {
        let m = self.m;
        let scale = self.theta.iter().fold(0.0f64, |largest, theta| largest.max(theta.abs()));
        self.positives = self.theta.iter().take_while(|theta| **theta > scale * 1e-12).count();
        let operator = scale.max(self.shift_ratio);
        for j in 0..m {
            let floor = if j == self.positives { operator } else { scale };
            let reference = self.theta[j].abs().max(if j == self.positives { 1e-2 } else { 1e-3 } * floor).max(f64::MIN_POSITIVE);
            self.relative_residual[j] = self.residual_sq[j].max(0.0).sqrt() / reference;
        }
        let residual_limit = self.tolerance.sqrt().max(self.tolerance);
        let wanted = self.p.min(self.positives);
        let judged = if self.positives < self.p { (self.positives + 1).min(m) } else { wanted };
        let stable = |j: usize| { let before = self.previous_theta[j]; before.is_finite() && (self.theta[j] - before).abs() <= BLOCK_STABLE_FRACTION * self.tolerance * self.theta[j].abs().max(f64::MIN_POSITIVE) };
        let settled = m == self.n || ((0..judged).all(|j| self.relative_residual[j] <= residual_limit) && (0..wanted).all(stable));
        if settled {
            self.converged = true;
            self.start_pass(Step::Output);
            return;
        }
        if self.iteration + 1 >= self.max_iterations {
            self.converged = false;
            self.positives = 0;
            self.phase = BlockPhase::Done;
            return;
        }
        match cholesky_upper(&self.gram, m) {
            Some(r) => { self.cholesky = r; self.start_pass(Step::Update); }
            None => self.fail(BlockFault::Numerical),
        }
    }
}

//! 🎯️ Direct static solve of `K x = b` for a large sparse symmetric positive definite stiffness: the fill-reducing minimum degree order, the exact-fill symbolic pass, the up-looking numeric `LDLᵀ`, one forward and backward substitution and the residual `b - K x`, every phase a work-budgeted slice. It exposes what the preconditioned conjugate gradient job exposes (see [`StaticSolution`]) so the stages after it do not know which of the two ran.

use super::*;
use semio_s_fem_sparse::{StaticSolution, StaticVisualScalar};

#[path = "🎟️job/🦀️.rs"]
mod job;
pub use job::DirectSolveJob;

/// 🚫 Why the direct solve stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectFault {
    /// 📥 An entry of the matrix or of the right-hand side is not finite, or the system has no shape.
    Input,
    /// 🪣 The exact fill of the factor does not fit the storage the caller admitted; an iterative solve needs none.
    Storage,
    /// 🔻 A pivot was not positive: the system is not positive definite (a mechanism or a missing support).
    Pivot,
    /// 🧮 The solution or its residual is not finite.
    Numerical,
    /// 🛑 The turn was cancelled.
    Cancelled,
}

/// 🧭 The phase a direct solve is in, in execution order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DirectPhase {
    CopyMatrix,
    CopyRhs,
    Adjacency,
    Order,
    Permute,
    Symbolic,
    Numeric,
    Solve,
    Residual,
    Done,
}

/// 🎯️ The direct static kernel: no framework types, only the paged owners it gathers and keeps for the close and the modal handoff.
pub struct DirectSolve {
    n: usize,
    tolerance: f64,
    storage_limit: usize,
    phase: DirectPhase,
    cursor: usize,
    matrix: Option<Csr>,
    rhs: Option<MountedScalarSlots>,
    original: Sparse,
    right: Vec<f64>,
    ordering: Option<MinimumDegree>,
    permutation: Vec<u32>,
    inverse: Vec<u32>,
    full: Sparse,
    factor: Option<OrderedLdl>,
    solve_cursor: SolveCursor,
    x: Vec<f64>,
    residual: Vec<f64>,
    right_norm: f64,
    residual_squared: f64,
    relative_residual: f64,
    solution: Vec<f64>,
    residual_rows: Vec<f64>,
    fault: Option<DirectFault>,
    factor_entries: usize,
}

impl DirectSolve {
    /// 🌱 The solve of `matrix x = rhs` (a system without free equations is solved at once); `tolerance` is the relative residual the result is reported converged under, `storage_limit` bounds the bytes the factor and the working vectors may own.
    pub fn new(matrix: Csr, rhs: MountedScalarSlots, tolerance: f64, storage_limit: usize) -> Self {
        let n = matrix.n;
        let shapeless = rhs.len() != n;
        let empty = n == 0 && !shapeless;
        Self {
            n, tolerance, storage_limit,
            phase: if shapeless || empty { DirectPhase::Done } else { DirectPhase::CopyMatrix },
            cursor: 0, matrix: Some(matrix), rhs: Some(rhs),
            original: Sparse::empty(), right: Vec::new(), ordering: None, permutation: Vec::new(), inverse: Vec::new(), full: Sparse::empty(),
            factor: None, solve_cursor: SolveCursor::default(), x: Vec::new(), residual: Vec::new(),
            right_norm: 0.0, residual_squared: 0.0, relative_residual: if empty { 0.0 } else { f64::INFINITY }, solution: Vec::new(), residual_rows: Vec::new(),
            fault: shapeless.then_some(DirectFault::Input), factor_entries: 0,
        }
    }

    pub fn phase(&self) -> DirectPhase { self.phase }
    pub fn fault(&self) -> Option<DirectFault> { self.fault }
    pub fn order(&self) -> usize { self.n }
    pub fn factor_entries(&self) -> usize { self.factor_entries }
    pub fn relative_residual(&self) -> f64 { self.relative_residual }
    pub fn tolerance(&self) -> f64 { self.tolerance }

    /// ✅ Whether the solution and its residual are complete and finite.
    pub fn converged(&self) -> bool { self.phase == DirectPhase::Done && self.fault.is_none() && self.relative_residual.is_finite() }

    /// 📖 The solution of free equation `index`, in the numbering of the matrix.
    pub fn displacement(&self, index: usize) -> Option<f64> { self.solution.get(index).copied() }

    /// 📖 The residual `b - K x` of row `index`.
    pub fn residual_row(&self, index: usize) -> Option<f64> { self.residual_rows.get(index).copied() }

    /// 🎼️ Moves the stiffness owner out once the solve is complete.
    pub fn take_completed_matrix(&mut self) -> Option<Csr> { self.converged().then(|| self.matrix.take()).flatten() }

    /// 📦️ Returns both original inputs for an iterative retry after direct storage refusal.
    pub fn take_storage_rejected_inputs(&mut self) -> Option<(Csr, MountedScalarSlots)> {
        if self.phase != DirectPhase::Done || self.fault != Some(DirectFault::Storage) || self.matrix.is_none() || self.rhs.is_none() { return None; }
        let inputs = (self.matrix.take()?, self.rhs.take()?);
        self.n = 0;
        Some(inputs)
    }

    fn fail(&mut self, fault: DirectFault) {
        self.fault = Some(fault);
        self.phase = DirectPhase::Done;
        self.drop_working();
    }

    fn drop_working(&mut self) {
        self.original = Sparse::empty();
        self.right = Vec::new();
        self.ordering = None;
        self.permutation = Vec::new();
        self.inverse = Vec::new();
        self.full = Sparse::empty();
        self.factor = None;
        self.x = Vec::new();
        self.residual = Vec::new();
    }

    /// 🧹 Closes the paged owners in steps of at most `maximum_bytes`, then the plain buffers at once; `(terminal, items, released bytes)`.
    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if let Some(matrix) = self.matrix.as_mut() {
            let step = matrix.close_step(maximum_bytes);
            if step.0 { self.matrix = None; return (false, step.1.max(1), step.2); }
            return step;
        }
        if let Some(rhs) = self.rhs.as_mut() {
            let step = rhs.close_step(maximum_bytes);
            if step.0 { self.rhs = None; return (false, step.1.max(1), step.2); }
            return step;
        }
        if self.terminal_is_empty() { return (true, 0, 0); }
        self.drop_working();
        self.solution = Vec::new();
        self.residual_rows = Vec::new();
        self.n = 0;
        (false, 1, 0)
    }

    pub fn terminal_is_empty(&self) -> bool { self.matrix.is_none() && self.rhs.is_none() && self.n == 0 }

    /// ⏭ Advances by at most `budget` work units; true once the solve is over (solved or faulted).
    pub fn advance(&mut self, budget: &mut u64) -> bool {
        while *budget > 0 && self.phase != DirectPhase::Done {
            match self.phase {
                DirectPhase::CopyMatrix => self.copy_matrix(budget),
                DirectPhase::CopyRhs => self.copy_rhs(budget),
                DirectPhase::Adjacency => self.adjacency(budget),
                DirectPhase::Order => self.order_step(budget),
                DirectPhase::Permute => self.permute(budget),
                DirectPhase::Symbolic => self.symbolic(budget),
                DirectPhase::Numeric => self.numeric(budget),
                DirectPhase::Solve => self.solve(budget),
                DirectPhase::Residual => self.residual_step(budget),
                DirectPhase::Done => {}
            }
        }
        self.phase == DirectPhase::Done
    }

    fn copy_matrix(&mut self, budget: &mut u64) {
        let Some(input) = self.matrix.as_ref() else { self.fail(DirectFault::Numerical); return };
        let n = self.n;
        if self.original.pointer.is_empty() { self.original.pointer.reserve_exact(n + 1); self.original.pointer.push(0); }
        let mut spent = 0u64;
        while self.cursor < n && spent < *budget {
            let (start, end) = (input.indptr(self.cursor).unwrap_or(0) as usize, input.indptr(self.cursor + 1).unwrap_or(0) as usize);
            for entry in start..end {
                let (Some(column), Some(value)) = (input.index(entry), input.value(entry)) else { self.fail(DirectFault::Input); return };
                if column as usize >= n || !value.is_finite() { self.fail(DirectFault::Input); return; }
                self.original.index.push(column);
                self.original.value.push(value);
            }
            self.original.pointer.push(self.original.index.len() as u32);
            spent += 4 * (end - start) as u64 + 8;
            self.cursor += 1;
        }
        *budget = budget.saturating_sub(spent.max(1));
        if self.cursor == n { self.phase = DirectPhase::CopyRhs; self.cursor = 0; }
    }

    fn copy_rhs(&mut self, budget: &mut u64) {
        let Some(rhs) = self.rhs.as_ref() else { self.fail(DirectFault::Numerical); return };
        let n = self.n;
        let mut spent = 0u64;
        while self.cursor < n && spent < *budget {
            let Some(value) = rhs.get(self.cursor) else { self.fail(DirectFault::Input); return };
            if !value.is_finite() { self.fail(DirectFault::Input); return; }
            self.right.push(value);
            self.cursor += 1;
            spent += 2;
        }
        *budget = budget.saturating_sub(spent.max(1));
        if self.cursor == n {
            self.right_norm = self.right.iter().map(|value| value * value).sum::<f64>().sqrt().max(1e-300);
            self.phase = DirectPhase::Adjacency;
            self.cursor = 0;
        }
    }

    fn adjacency(&mut self, budget: &mut u64) {
        let n = self.n;
        let ordering = self.ordering.get_or_insert_with(|| MinimumDegree::new(n));
        let mut spent = 0u64;
        while self.cursor < n && spent < *budget {
            let row = self.cursor;
            let mut neighbours: Vec<u32> = self.original.index[self.original.pointer[row] as usize..self.original.pointer[row + 1] as usize].iter().copied().filter(|&column| column as usize != row).collect();
            neighbours.sort_unstable();
            neighbours.dedup();
            spent += 3 * neighbours.len() as u64 + 4;
            ordering.set_row(row, neighbours);
            self.cursor += 1;
        }
        *budget = budget.saturating_sub(spent.max(1));
        if self.cursor == n { self.phase = DirectPhase::Order; }
    }

    fn order_step(&mut self, budget: &mut u64) {
        let Some(ordering) = self.ordering.as_mut() else { self.fail(DirectFault::Numerical); return };
        if ordering.advance(budget) {
            self.permutation = self.ordering.take().map(MinimumDegree::into_order).unwrap_or_default();
            self.inverse = vec![0; self.n];
            for (new, &old) in self.permutation.iter().enumerate() { self.inverse[old as usize] = new as u32; }
            self.cursor = 0;
            self.phase = DirectPhase::Permute;
        }
    }

    fn permute(&mut self, budget: &mut u64) {
        let n = self.n;
        if self.full.pointer.is_empty() { self.full.pointer.push(0); }
        let mut spent = 0u64;
        while self.cursor < n && spent < *budget {
            let old = self.permutation[self.cursor] as usize;
            for entry in self.original.pointer[old] as usize..self.original.pointer[old + 1] as usize {
                self.full.index.push(self.inverse[self.original.index[entry] as usize]);
                self.full.value.push(self.original.value[entry]);
            }
            self.full.pointer.push(self.full.index.len() as u32);
            spent += 4 * (self.full.pointer[self.cursor + 1] - self.full.pointer[self.cursor]) as u64 + 8;
            self.cursor += 1;
        }
        *budget = budget.saturating_sub(spent.max(1));
        if self.cursor == n {
            self.original = Sparse::empty();
            let (mut pointer, mut index, mut value, mut diagonal) = (vec![0u32; 1], Vec::new(), Vec::new(), vec![0.0; n]);
            for row in 0..n {
                for entry in self.full.pointer[row] as usize..self.full.pointer[row + 1] as usize {
                    let column = self.full.index[entry] as usize;
                    if column < row { index.push(column as u32); value.push(self.full.value[entry]); } else if column == row { diagonal[row] += self.full.value[entry]; }
                }
                pointer.push(index.len() as u32);
            }
            self.x = self.permutation.iter().map(|&old| self.right[old as usize]).collect();
            self.factor = Some(OrderedLdl::new(n, pointer, index, value, diagonal));
            self.phase = DirectPhase::Symbolic;
        }
    }

    fn symbolic(&mut self, budget: &mut u64) {
        let Some(factor) = self.factor.as_mut() else { self.fail(DirectFault::Numerical); return };
        if !factor.advance_symbolic(budget) { return; }
        let entries = factor.factor_entries();
        self.factor_entries = entries;
        let bytes = entries.saturating_mul(12).saturating_add(self.n.saturating_mul(8 * 6)).saturating_add(self.full.value.len().saturating_mul(12));
        if bytes > self.storage_limit { self.fail(DirectFault::Storage); return; }
        if factor.allocate().is_err() { self.fail(DirectFault::Storage); return; }
        self.phase = DirectPhase::Numeric;
    }

    fn numeric(&mut self, budget: &mut u64) {
        let Some(factor) = self.factor.as_mut() else { self.fail(DirectFault::Numerical); return };
        match factor.advance_numeric(budget) {
            Ok(true) => { factor.release_inputs(); self.solve_cursor = SolveCursor::default(); self.phase = DirectPhase::Solve; }
            Ok(false) => {}
            Err(_) => self.fail(DirectFault::Pivot),
        }
    }

    fn solve(&mut self, budget: &mut u64) {
        let Some(factor) = self.factor.as_ref() else { self.fail(DirectFault::Numerical); return };
        if factor.solve(&mut self.x, 1, &mut self.solve_cursor, budget) {
            if self.x.iter().any(|value| !value.is_finite()) { self.fail(DirectFault::Numerical); return; }
            self.factor = None;
            self.residual = vec![0.0; self.n];
            self.residual_squared = 0.0;
            self.cursor = 0;
            self.phase = DirectPhase::Residual;
        }
    }

    fn residual_step(&mut self, budget: &mut u64) {
        let n = self.n;
        let per_row = self.full.average_row(n);
        if self.cursor < n {
            let rows = ((*budget / per_row.max(1)).max(1) as usize).min(n - self.cursor).min(4096);
            let (lo, hi) = (self.cursor, self.cursor + rows);
            spmv_rows(&self.full.pointer, &self.full.index, &self.full.value, &self.x, &mut self.residual, 1, lo, hi);
            for row in lo..hi {
                let value = self.permutation_right(row) - self.residual[row];
                self.residual[row] = value;
                self.residual_squared += value * value;
            }
            self.cursor = hi;
            *budget = budget.saturating_sub(rows as u64 * per_row);
        }
        if self.cursor < n { return; }
        self.relative_residual = self.residual_squared.sqrt() / self.right_norm;
        if !self.relative_residual.is_finite() { self.fail(DirectFault::Numerical); return; }
        self.solution = vec![0.0; n];
        self.residual_rows = vec![0.0; n];
        for (new, &old) in self.permutation.iter().enumerate() {
            self.solution[old as usize] = self.x[new];
            self.residual_rows[old as usize] = self.residual[new];
        }
        self.drop_working();
        self.phase = DirectPhase::Done;
    }

    fn permutation_right(&self, row: usize) -> f64 { self.right[self.permutation[row] as usize] }
}

impl StaticSolution for DirectSolveJob {
    fn visual_scalar(&self, index: usize) -> Option<StaticVisualScalar> { DirectSolveJob::visual_scalar(self, index) }
    fn visual_progress(&self) -> (usize, usize, f64, f64, bool) { DirectSolveJob::visual_progress(self) }
    fn take_completed_matrix(&mut self) -> Option<Csr> { DirectSolveJob::take_completed_matrix(self) }
}

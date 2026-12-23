//! 🕸️ The Schur-complement bundle solver: bipartite residual terms, the accumulator, the damped step, covariances and the resumable preparation.

use super::*;

// #region 🔖️SchurBundle
/// 🌉️ One residual term in a bipartite least-squares problem: touches an "A" block, a "B" block, or
/// both (a pure prior on one side is expressed by leaving the other index `None`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct ResidualTerm {
    pub a_index: Option<usize>,
    pub b_index: Option<usize>,
    pub dim: usize,
}

/// 🌉️ A bundle-adjustment-shaped bipartite least-squares problem: many small "A" blocks (e.g. cameras)
/// and many small "B" blocks (e.g. points), where every residual term touches at most one A block and
/// one B block — the structure [`schur_lm`] exploits to eliminate the B blocks analytically. Generic
/// over what A/B actually are; camera- or `SE3`-specific parameterizations belong in a dependent crate.
pub trait BipartiteResiduals {
    fn num_a_blocks(&self) -> usize;
    fn num_b_blocks(&self) -> usize;
    fn a_block_dim(&self) -> usize;
    fn b_block_dim(&self) -> usize;
    fn residual_terms(&self) -> &[ResidualTerm];
    fn evaluate(&self, a_params: &[VecD], b_params: &[VecD], term: &ResidualTerm) -> (VecD, MatD, MatD);
    /// 🔗️ [`Self::evaluate`] plus, for parameters many A blocks share (one lens calibrating several
    /// cameras), a second A block the term couples and the Jacobian w.r.t. it. Its index is above `a_index`.
    fn evaluate_coupled(&self, a_params: &[VecD], b_params: &[VecD], term: &ResidualTerm) -> (VecD, MatD, MatD, Option<(usize, MatD)>) {
        let (r, ja, jb) = self.evaluate(a_params, b_params, term);
        (r, ja, jb, None)
    }
    /// 🧭️ Applies a solver step to one A block, in the tangent space [`Self::evaluate`] differentiates in.
    fn term_loss(&self, _term: &ResidualTerm, loss: &RobustLoss) -> RobustLoss {
        *loss
    }
    fn retract_a(&self, _block: usize, a: &VecD, step: &VecD) -> VecD {
        a.add(step)
    }
}

/// 📦️ Outcome of [`schur_lm`]: refined A/B blocks, final cost, and the marginal covariance diagonal
/// (one block per A-index) recoverable via [`camera_covariances`].
#[derive(Clone, Debug)]
pub struct SchurResult {
    pub a_params: Vec<VecD>,
    pub b_params: Vec<VecD>,
    pub cost: f64,
    pub iterations: usize,
    pub converged: bool,
    pub a_block_covariance_diagonals: Vec<MatD>,
    /// 🎚️ The damping the solver ended on, so a caller that spends one iteration per call can
    /// resume the schedule where it left off instead of restarting from [`LmConfig::initial_lambda`].
    pub lambda: f64,
}

/// 🧮️ Accumulates `Jᵀ W J` into `target` (`target` sized `j.cols x j.cols`) for a single term's block Jacobian.
fn add_weighted_gram(target: &mut MatD, j: &MatD, w: f64) {
    for row in 0..j.rows {
        for a in 0..j.cols {
            let ja = j.get(row, a);
            if ja == 0.0 {
                continue;
            }
            for b in 0..j.cols {
                target.add_at(a, b, w * ja * j.get(row, b));
            }
        }
    }
}

/// 🧮️ Accumulates the `ja^T W jb` cross block (sized `ja.cols x jb.cols`) for a term touching both sides.
fn add_weighted_cross(target: &mut MatD, ja: &MatD, jb: &MatD, w: f64) {
    for row in 0..ja.rows {
        for a in 0..ja.cols {
            let va = ja.get(row, a);
            if va == 0.0 {
                continue;
            }
            for b in 0..jb.cols {
                target.add_at(a, b, w * va * jb.get(row, b));
            }
        }
    }
}

/// 🧮️ Accumulates `Jᵀ W r` into `target`.
fn add_weighted_jt_r(target: &mut VecD, j: &MatD, r: &VecD, w: f64) {
    for row in 0..j.rows {
        let rw = w * r.get(row);
        for a in 0..j.cols {
            target.add_at(a, rw * j.get(row, a));
        }
    }
}

/// ✖️ The `Hab` cross blocks of one B block, each with the A block it couples to, in first-seen order.
type CrossRow = Vec<(usize, MatD)>;

/// 🎰️ The cross block of `row` that couples A block `ai`, opened on first use.
fn cross_slot(row: &mut CrossRow, ai: usize, ad: usize, bd: usize) -> &mut MatD {
    let slot = row.iter().position(|(block, _)| *block == ai).unwrap_or_else(|| {
        row.push((ai, MatD::zeros(ad, bd)));
        row.len() - 1
    });
    &mut row[slot].1
}

/// 📐️ The damped reduced camera system `(Hpp - Hpb Hbb⁻¹ Hbp) da = -(gp - Hpb Hbb⁻¹ gb)`, built one
/// B block at a time and factorized one column at a time, so neither stage runs longer than its
/// budget however many blocks the problem has. Only the lower triangle of `h` is filled.
#[derive(semio_framework_value::RetireOwned)]
struct ReducedSystem {
    size: usize,
    h: Vec<f64>,
    g: Vec<f64>,
    point_inverses: Vec<MatD>,
    column: usize,
}

impl ReducedSystem {
    fn new(ad: usize, haa: &[MatD], coupling: &[Option<(usize, MatD)>], ga: &[VecD], lambda: f64) -> Self {
        let size = haa.len() * ad;
        let mut h = vec![0.0; size * size];
        let mut g = vec![0.0; size];
        for (ai, block) in haa.iter().enumerate() {
            for row in 0..ad {
                for col in 0..=row {
                    let damping = if row == col { lambda * block.get(row, row).max(1e-12) } else { 0.0 };
                    h[(ai * ad + row) * size + ai * ad + col] = block.get(row, col) + damping;
                }
                g[ai * ad + row] = -ga[ai].get(row);
            }
        }
        for (ai, shared) in coupling.iter().enumerate() {
            let Some((si, block)) = shared else { continue };
            for row in 0..ad {
                for col in 0..ad {
                    h[(si * ad + row) * size + ai * ad + col] = block.get(col, row);
                }
            }
        }
        Self { size, h, g, point_inverses: Vec::new(), column: 0 }
    }

    /// 🧹️ Eliminates up to `budget` further B blocks; `Some(true)` once all are, `None` when a damped
    /// block is singular.
    fn eliminate(&mut self, ad: usize, hbb: &[MatD], hab: &[CrossRow], gb: &[VecD], lambda: f64, budget: usize) -> Option<bool> {
        let size = self.size;
        let start = self.point_inverses.len();
        let end = start.saturating_add(budget.max(1)).min(hbb.len());
        for bi in start..end {
            let bd = hbb[bi].rows;
            let mut damped = hbb[bi].clone();
            for k in 0..bd {
                damped.add_at(k, k, lambda * hbb[bi].get(k, k).max(1e-12));
            }
            let mut inverse = MatD::zeros(bd, bd);
            for col in 0..bd {
                let mut unit = VecD::zeros(bd);
                unit.set(col, 1.0);
                let solved = solve_normal_equations(&damped, &unit)?;
                for row in 0..bd {
                    inverse.set(row, col, solved.get(row));
                }
            }
            for (ai, hab_ai) in &hab[bi] {
                let y = hab_ai.matmul(&inverse);
                for row in 0..ad {
                    let global_row = ai * ad + row;
                    for k in 0..bd {
                        self.g[global_row] += y.get(row, k) * gb[bi].get(k);
                    }
                    for (aj, hab_aj) in &hab[bi] {
                        if aj > ai {
                            continue;
                        }
                        let width = if aj == ai { row + 1 } else { ad };
                        for col in 0..width {
                            let mut value = 0.0;
                            for k in 0..bd {
                                value += y.get(row, k) * hab_aj.get(col, k);
                            }
                            self.h[global_row * size + aj * ad + col] -= value;
                        }
                    }
                }
            }
            self.point_inverses.push(inverse);
        }
        Some(end == hbb.len())
    }

    /// 🔺️ In-place Cholesky of the lower triangle, whole columns until `budget` multiply-adds are
    /// spent; `Some(true)` once factorized, `None` when the system is not positive definite.
    fn factorize(&mut self, budget: usize) -> Option<bool> {
        let size = self.size;
        let mut spent = 0usize;
        while self.column < size && spent < budget {
            let col = self.column;
            let (head, tail) = self.h.split_at_mut((col + 1) * size);
            let pivot_row = &mut head[col * size..];
            let squared = pivot_row[col] - pivot_row[..col].iter().map(|value| value * value).sum::<f64>();
            if squared.is_nan() || squared <= 0.0 {
                return None;
            }
            let pivot = squared.sqrt();
            pivot_row[col] = pivot;
            for row in tail.chunks_exact_mut(size) {
                let dot: f64 = row[..col].iter().zip(&pivot_row[..col]).map(|(a, b)| a * b).sum();
                row[col] = (row[col] - dot) / pivot;
            }
            spent += (size - col) * (col + 1);
            self.column += 1;
        }
        Some(self.column == size)
    }

    /// 🔙️ Solves the factorized system for the A steps and back-substitutes the B steps.
    fn solve(&self, ad: usize, hab: &[CrossRow], gb: &[VecD]) -> (Vec<VecD>, Vec<VecD>) {
        let size = self.size;
        let mut x = self.g.clone();
        for row in 0..size {
            let dot: f64 = self.h[row * size..row * size + row].iter().zip(&x[..row]).map(|(a, b)| a * b).sum();
            x[row] = (x[row] - dot) / self.h[row * size + row];
        }
        for row in (0..size).rev() {
            x[row] /= self.h[row * size + row];
            let value = x[row];
            for (col, above) in x[..row].iter_mut().enumerate() {
                *above -= self.h[row * size + col] * value;
            }
        }
        let da: Vec<VecD> = x.chunks_exact(ad.max(1)).map(|block| VecD::from_vec(block.to_vec())).collect();
        let db = self
            .point_inverses
            .iter()
            .enumerate()
            .map(|(bi, inverse)| {
                let mut rhs = gb[bi].scale(-1.0);
                for (ai, block) in &hab[bi] {
                    for k in 0..rhs.len() {
                        let mut value = 0.0;
                        for row in 0..ad {
                            value += block.get(row, k) * da[*ai].get(row);
                        }
                        rhs.add_at(k, -value);
                    }
                }
                inverse.mul_vec(&rhs)
            })
            .collect();
        (da, db)
    }

    /// 🪞️ The unfactorized system as a full symmetric matrix.
    fn symmetric(&self) -> MatD {
        let mut full = MatD::zeros(self.size, self.size);
        for row in 0..self.size {
            for col in 0..=row {
                full.set(row, col, self.h[row * self.size + col]);
                full.set(col, row, self.h[row * self.size + col]);
            }
        }
        full
    }
}

/// 🧮️ The A steps, the B steps and the reduced camera system of one damped step.
type SchurStep = (Vec<VecD>, Vec<VecD>, MatD);

/// 🧮️ One damped Schur-complement LM step in one go: eliminates every B block analytically, solves
/// the dense reduced camera-only system, then back-substitutes for the B-block updates. Returns `None`
/// if any linear solve fails.
fn schur_step(ad: usize, accumulator: &BipartiteAccumulator, lambda: f64) -> Option<SchurStep> {
    let mut system = ReducedSystem::new(ad, &accumulator.haa, &accumulator.coupling, &accumulator.ga, lambda);
    system.eliminate(ad, &accumulator.hbb, &accumulator.hab, &accumulator.gb, lambda, usize::MAX)?;
    let reduced = system.symmetric();
    system.factorize(usize::MAX)?;
    let (da, db) = system.solve(ad, &accumulator.hab, &accumulator.gb);
    Some((da, db, reduced))
}

/// 🔮️ The cost decrease the damped quadratic model predicts for a step.
fn predicted_reduction(accumulator: &BipartiteAccumulator, da: &[VecD], db: &[VecD], lambda: f64) -> f64 {
    let a: f64 = accumulator.haa.iter().zip(da).zip(&accumulator.ga).map(|((h, d), g)| quadratic_gain(h, g, d, lambda)).sum();
    let b: f64 = accumulator.hbb.iter().zip(db).zip(&accumulator.gb).map(|((h, d), g)| quadratic_gain(h, g, d, lambda)).sum();
    0.5 * (a + b)
}

/// 🧮️ Marginal covariance diagonal blocks: inverts the dense reduced system once (column-by-column
/// solves) and slices out each A block's own `ad x ad` diagonal submatrix.
fn covariance_diagonals(h: &MatD, ad: usize, num_a: usize) -> Vec<MatD> {
    let total = h.rows;
    let mut inv = MatD::zeros(total, total);
    let factor = cholesky(h).ok();
    for col in 0..total {
        let mut e = VecD::zeros(total);
        e.set(col, 1.0);
        if let Some(x) = factor.as_ref().map(|l| cholesky_solve(l, &e)).or_else(|| h.lu_solve(&e)) {
            for row in 0..total {
                inv.set(row, col, x.get(row));
            }
        }
    }
    (0..num_a)
        .map(|ai| {
            let mut block = MatD::zeros(ad, ad);
            for row in 0..ad {
                for col in 0..ad {
                    block.set(row, col, inv.get(ai * ad + row, ai * ad + col));
                }
            }
            block
        })
        .collect()
}

/// 🎯️ Levenberg-Marquardt over a [`BipartiteResiduals`] problem via Schur-complement elimination of
/// the B blocks each iteration; algebraically exact (not an approximation of the dense normal
/// equations) and Nielsen accept/reject exactly as [`levenberg_marquardt`]. Both A and B updates are
/// applied via plain elementwise addition — this generic solver has no notion of a manifold retraction.
pub fn schur_lm(problem: &impl BipartiteResiduals, a0: Vec<VecD>, b0: Vec<VecD>, cfg: &LmConfig) -> SchurResult {
    let ad = problem.a_block_dim();
    let num_a = a0.len();
    let mut a_params = a0;
    let mut b_params = b0;
    let accumulate = |a: &[VecD], b: &[VecD]| {
        let mut accumulator = BipartiteAccumulator::new(problem);
        accumulator.advance(problem, a, b, &cfg.loss, usize::MAX);
        accumulator
    };
    let mut base = accumulate(&a_params, &b_params);
    let mut lambda = cfg.initial_lambda;
    let mut nu = 2.0_f64;
    let mut iterations = 0usize;
    let mut converged = base.gradient_infinity_norm() <= cfg.tol_grad;
    let mut last_reduced_h: Option<MatD> = None;
    while !converged && iterations < cfg.max_iters {
        iterations += 1;
        let Some((da, db, reduced_h)) = schur_step(ad, &base, lambda) else {
            lambda *= nu;
            nu *= 2.0;
            if lambda > 1e15 {
                break;
            }
            continue;
        };
        let dx_norm = (da.iter().map(|v| v.dot(v)).sum::<f64>() + db.iter().map(|v| v.dot(v)).sum::<f64>()).sqrt();
        if dx_norm <= cfg.tol_dx {
            converged = true;
            last_reduced_h = Some(reduced_h);
            break;
        }
        let a_new: Vec<VecD> = a_params.iter().zip(da.iter()).enumerate().map(|(block, (a, d))| problem.retract_a(block, a, d)).collect();
        let b_new: Vec<VecD> = b_params.iter().zip(db.iter()).map(|(b, d)| b.add(d)).collect();
        let candidate = accumulate(&a_new, &b_new);
        let predicted = predicted_reduction(&base, &da, &db, lambda);
        let actual = base.cost - candidate.cost;
        let rho = if predicted.abs() < 1e-300 { 0.0 } else { actual / predicted };
        let negligible = cfg.tol_cost * base.cost;
        if rho > 0.0 {
            converged = actual <= negligible;
            a_params = a_new;
            b_params = b_new;
            base = candidate;
            lambda *= (1.0 - (2.0 * rho - 1.0).powi(3)).max(1.0 / 3.0);
            nu = 2.0;
            last_reduced_h = Some(reduced_h);
            converged |= base.gradient_infinity_norm() <= cfg.tol_grad;
        } else {
            converged = predicted <= negligible;
            lambda *= nu;
            nu *= 2.0;
        }
    }
    let final_reduced_h = last_reduced_h.or_else(|| schur_step(ad, &base, 0.0).map(|(_, _, h)| h));
    let covariances = final_reduced_h.map_or_else(Vec::new, |h| covariance_diagonals(&h, ad, num_a));
    SchurResult { a_params, b_params, cost: base.cost, iterations, converged, a_block_covariance_diagonals: covariances, lambda }
}

/// 📊️ The marginal covariance diagonal blocks computed during `result`'s final accepted iteration.
pub fn camera_covariances(result: &SchurResult) -> &[MatD] {
    &result.a_block_covariance_diagonals
}

/// 🧮️ [`accumulate_bipartite`] spread over calls: `Jᵀ W J` and `Jᵀ W r` per block plus the robust
/// cost, `term_budget` residual terms at a time, so a worker step never evaluates more terms than
/// its budget however large the problem.
#[derive(semio_framework_value::RetireOwned)]
pub struct BipartiteAccumulator {
    haa: Vec<MatD>,
    hbb: Vec<MatD>,
    hab: Vec<CrossRow>,
    /// 🔗️ Per A block, the shared block it couples to and their cross block.
    coupling: Vec<Option<(usize, MatD)>>,
    ga: Vec<VecD>,
    gb: Vec<VecD>,
    pub(super) cost: f64,
    weighted_squares: f64,
    weights: f64,
    cursor: usize,
}

impl BipartiteAccumulator {
    pub(super) fn new(problem: &impl BipartiteResiduals) -> Self {
        let (ad, bd) = (problem.a_block_dim(), problem.b_block_dim());
        Self {
            haa: (0..problem.num_a_blocks()).map(|_| MatD::zeros(ad, ad)).collect(),
            hbb: (0..problem.num_b_blocks()).map(|_| MatD::zeros(bd, bd)).collect(),
            hab: (0..problem.num_b_blocks()).map(|_| Vec::new()).collect(),
            coupling: (0..problem.num_a_blocks()).map(|_| None).collect(),
            ga: (0..problem.num_a_blocks()).map(|_| VecD::zeros(ad)).collect(),
            gb: (0..problem.num_b_blocks()).map(|_| VecD::zeros(bd)).collect(),
            cost: 0.0,
            weighted_squares: 0.0,
            weights: 0.0,
            cursor: 0,
        }
    }

    /// 📶️ `true` once every term is accumulated.
    fn advance(&mut self, problem: &impl BipartiteResiduals, a_params: &[VecD], b_params: &[VecD], loss: &RobustLoss, term_budget: usize) -> bool {
        let (ad, bd) = (problem.a_block_dim(), problem.b_block_dim());
        let terms = problem.residual_terms();
        let end = self.cursor.saturating_add(term_budget.max(1)).min(terms.len());
        for term in &terms[self.cursor..end] {
            let (r, ja, jb, shared) = problem.evaluate_coupled(a_params, b_params, term);
            let r2 = r.dot(&r);
            let loss = problem.term_loss(term, loss);
            let w = loss.weight(r2);
            self.cost += loss.rho(r2);
            if term.b_index.is_some() {
                self.weighted_squares += w * r2;
                self.weights += w;
            }
            if let Some(ai) = term.a_index {
                add_weighted_gram(&mut self.haa[ai], &ja, w);
                add_weighted_jt_r(&mut self.ga[ai], &ja, &r, w);
            }
            if let Some(bi) = term.b_index {
                add_weighted_gram(&mut self.hbb[bi], &jb, w);
                add_weighted_jt_r(&mut self.gb[bi], &jb, &r, w);
            }
            if let (Some(ai), Some(bi)) = (term.a_index, term.b_index) {
                add_weighted_cross(cross_slot(&mut self.hab[bi], ai, ad, bd), &ja, &jb, w);
            }
            if let Some((si, js)) = shared {
                add_weighted_gram(&mut self.haa[si], &js, w);
                add_weighted_jt_r(&mut self.ga[si], &js, &r, w);
                if let Some(ai) = term.a_index {
                    add_weighted_cross(&mut self.coupling[ai].get_or_insert_with(|| (si, MatD::zeros(ad, ad))).1, &ja, &js, w);
                }
                if let Some(bi) = term.b_index {
                    add_weighted_cross(cross_slot(&mut self.hab[bi], si, ad, bd), &js, &jb, w);
                }
            }
        }
        self.cursor = end;
        end == terms.len()
    }

    fn gradient_infinity_norm(&self) -> f64 {
        self.ga.iter().map(VecD::norm_inf).fold(0.0_f64, f64::max).max(self.gb.iter().map(VecD::norm_inf).fold(0.0_f64, f64::max))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum SchurLmPhase {
    /// 🧺️ Accumulating the normal equations at the current parameters.
    Base,
    /// 🧹️ Eliminating the B blocks of one damped step.
    Eliminate,
    /// 🔺️ Factorizing the reduced camera system, then taking the step.
    Factorize,
    /// 🗳️ Accumulating the normal equations at the candidate parameters, to accept or reject the step.
    Candidate,
    Done,
}

/// 🧹️ Residual terms of budget that buy the elimination of one B block.
const TERMS_PER_ELIMINATED_BLOCK: usize = 8;

/// 🔺️ Factorization multiply-adds one residual term of budget buys.
const FLOPS_PER_TERM: usize = 1_024;

/// 🗳️ A step awaiting its verdict: the retracted parameters and the raw steps.
#[derive(semio_framework_value::RetireOwned)]
pub struct SchurCandidate {
    a_params: Vec<VecD>,
    b_params: Vec<VecD>,
    da: Vec<VecD>,
    db: Vec<VecD>,
    accumulator: BipartiteAccumulator,
}

/// 🎯️ [`schur_lm`] spread over worker steps: the same Nielsen-damped Gauss–Newton iterations, each
/// pass over the residual terms (`term_budget` terms per call), elimination of the B blocks and
/// factorization of the reduced system cut into bounded units. An accepted candidate's accumulation
/// becomes the next iteration's base, so an iteration costs one pass over the terms.
#[derive(semio_framework_value::RetireOwned)]
pub struct SchurLmPreparation {
    pub a_params: Vec<VecD>,
    pub b_params: Vec<VecD>,
    pub(super) lambda: f64,
    nu: f64,
    pub(super) iterations: usize,
    pub(super) converged: bool,
    phase: SchurLmPhase,
    base: BipartiteAccumulator,
    system: Option<ReducedSystem>,
    pub(super) candidate: Option<SchurCandidate>,
}

impl SchurLmPreparation {
    pub fn new(problem: &impl BipartiteResiduals, a0: Vec<VecD>, b0: Vec<VecD>, cfg: &LmConfig) -> Self {
        Self { a_params: a0, b_params: b0, lambda: cfg.initial_lambda, nu: 2.0, iterations: 0, converged: false, phase: SchurLmPhase::Base, base: BipartiteAccumulator::new(problem), system: None, candidate: None }
    }

    /// 🎚️ The damping the schedule stands at.
    pub fn lambda(&self) -> f64 {
        self.lambda
    }

    pub fn converged(&self) -> bool {
        self.converged
    }

    pub fn iterations(&self) -> usize {
        self.iterations
    }

    /// 📉️ Robust cost at the accepted parameters.
    pub fn cost(&self) -> f64 {
        self.base.cost
    }

    /// 📏️ Root-mean-square residual of the data terms at the accepted parameters, each weighted by the robust loss.
    pub fn weighted_rms(&self) -> f64 {
        (self.base.weighted_squares / self.base.weights.max(f64::MIN_POSITIVE)).sqrt()
    }

    fn finish(&mut self, converged: bool) {
        self.converged = converged;
        self.system = None;
        self.phase = SchurLmPhase::Done;
    }

    fn reject(&mut self, cfg: &LmConfig) {
        self.system = None;
        self.lambda *= self.nu;
        self.nu *= 2.0;
        if self.lambda > 1e15 || self.iterations >= cfg.max_iters {
            self.phase = SchurLmPhase::Done;
        } else {
            self.phase = SchurLmPhase::Eliminate;
        }
    }

    /// ⏳️ One bounded unit; `true` once the adjustment is done (converged, out of iterations, or the
    /// damping exhausted).
    pub fn advance(&mut self, problem: &impl BipartiteResiduals, cfg: &LmConfig, term_budget: usize) -> bool {
        let ad = problem.a_block_dim();
        match self.phase {
            SchurLmPhase::Base => {
                if self.base.advance(problem, &self.a_params, &self.b_params, &cfg.loss, term_budget) {
                    if self.base.gradient_infinity_norm() <= cfg.tol_grad {
                        self.finish(true);
                    } else {
                        self.phase = SchurLmPhase::Eliminate;
                    }
                }
            }
            SchurLmPhase::Eliminate => {
                if self.system.is_none() {
                    if self.iterations >= cfg.max_iters {
                        self.phase = SchurLmPhase::Done;
                        return true;
                    }
                    self.iterations += 1;
                }
                let system = self.system.get_or_insert_with(|| ReducedSystem::new(ad, &self.base.haa, &self.base.coupling, &self.base.ga, self.lambda));
                match system.eliminate(ad, &self.base.hbb, &self.base.hab, &self.base.gb, self.lambda, term_budget / TERMS_PER_ELIMINATED_BLOCK) {
                    Some(true) => self.phase = SchurLmPhase::Factorize,
                    Some(false) => {}
                    None => self.reject(cfg),
                }
            }
            SchurLmPhase::Factorize => {
                let system = self.system.as_mut().expect("a reduced system");
                match system.factorize(term_budget.saturating_mul(FLOPS_PER_TERM)) {
                    Some(true) => {}
                    Some(false) => return false,
                    None => {
                        self.reject(cfg);
                        return self.phase == SchurLmPhase::Done;
                    }
                }
                let (da, db) = system.solve(ad, &self.base.hab, &self.base.gb);
                self.system = None;
                let dx_norm = (da.iter().map(|v| v.dot(v)).sum::<f64>() + db.iter().map(|v| v.dot(v)).sum::<f64>()).sqrt();
                if dx_norm <= cfg.tol_dx {
                    self.finish(true);
                    return true;
                }
                let a_params = self.a_params.iter().zip(da.iter()).enumerate().map(|(block, (a, d))| problem.retract_a(block, a, d)).collect();
                let b_params = self.b_params.iter().zip(db.iter()).map(|(b, d)| b.add(d)).collect();
                self.candidate = Some(SchurCandidate { a_params, b_params, da, db, accumulator: BipartiteAccumulator::new(problem) });
                self.phase = SchurLmPhase::Candidate;
            }
            SchurLmPhase::Candidate => {
                let candidate = self.candidate.as_mut().expect("a candidate step");
                if !candidate.accumulator.advance(problem, &candidate.a_params, &candidate.b_params, &cfg.loss, term_budget) {
                    return false;
                }
                let candidate = self.candidate.take().expect("a candidate step");
                let predicted = predicted_reduction(&self.base, &candidate.da, &candidate.db, self.lambda);
                let actual = self.base.cost - candidate.accumulator.cost;
                let rho = if predicted.abs() < 1e-300 { 0.0 } else { actual / predicted };
                let negligible = cfg.tol_cost * self.base.cost;
                if rho > 0.0 {
                    self.a_params = candidate.a_params;
                    self.b_params = candidate.b_params;
                    self.base = candidate.accumulator;
                    self.lambda *= (1.0 - (2.0 * rho - 1.0).powi(3)).max(1.0 / 3.0);
                    self.nu = 2.0;
                    if actual <= negligible || self.base.gradient_infinity_norm() <= cfg.tol_grad {
                        self.finish(true);
                        return true;
                    }
                    self.phase = if self.iterations >= cfg.max_iters { SchurLmPhase::Done } else { SchurLmPhase::Eliminate };
                } else if predicted <= negligible {
                    self.finish(true);
                } else {
                    self.reject(cfg);
                }
            }
            SchurLmPhase::Done => {}
        }
        self.phase == SchurLmPhase::Done
    }
}
// #endregion 🔖️SchurBundle

//! 📏️ What a reconstruction learned about each lens it refined, with the one-sigma uncertainty of the focal length and
//! radial coefficients: the points are eliminated from the normal equations of the final adjustment one by one, the
//! priors stay outside the pixel noise, and the covariance is read from the reduced camera system. See [`super`].

use super::*;

/// 🔭️ One refined lens.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct LensEstimate {
    /// 🎞️ A frame taken through this lens.
    pub frame: usize,
    pub intrinsics: Intrinsics,
    pub cameras: usize,
    pub observations: usize,
    pub focal_sigma_px: f64,
    /// 📐️ One sigma of `k1` and `k2`; `None` for a lens whose distortion is not refined.
    pub radial_sigma: Option<[f64; 2]>,
    /// 📏️ Root-mean-square reprojection error of the observations through this lens.
    pub rms_px: f64,
}

/// ⏱️ Multiply-adds of factor columns that count as one unit of work.
const FACTOR_FLOPS_PER_UNIT: usize = 125_000;

#[derive(Clone, Copy, PartialEq, semio_framework_value::RetireOwned)]
enum LensPhase {
    Points,
    Factor,
    Done,
}

/// ⏱️ A resumable lens estimate: points first, then the factorization of the reduced system column by column.
#[derive(semio_framework_value::RetireOwned)]
pub struct LensEstimatePreparation {
    problem: SfmBundleProblem,
    a: Vec<VecD>,
    b: Vec<VecD>,
    loss: RobustLoss,
    point_terms: Vec<Vec<usize>>,
    camera_offsets: Vec<Option<usize>>,
    shared_offset: usize,
    dimension: usize,
    reduced: Vec<f64>,
    weighted_squares: f64,
    weights: f64,
    group_squares: Vec<(f64, f64, usize)>,
    frames: Vec<usize>,
    cursor: usize,
    phase: LensPhase,
}

/// 🔁️ The inverse of a symmetric 3×3 matrix; `None` where it is singular.
fn inverse3(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let cofactor = |r: usize, c: usize| m[(r + 1) % 3][(c + 1) % 3] * m[(r + 2) % 3][(c + 2) % 3] - m[(r + 1) % 3][(c + 2) % 3] * m[(r + 2) % 3][(c + 1) % 3];
    let determinant: f64 = (0..3).map(|c| m[0][c] * cofactor(0, c)).sum();
    (determinant.abs() > f64::MIN_POSITIVE).then(|| std::array::from_fn(|r| std::array::from_fn(|c| cofactor(c, r) / determinant)))
}

impl LensEstimatePreparation {
    fn accumulate_point(&mut self, point: usize) {
        let mut mixed: std::collections::BTreeMap<usize, Vec<[f64; 3]>> = std::collections::BTreeMap::new();
        let mut own = [[0.0; 3]; 3];
        let n = self.dimension;
        for &index in &self.point_terms[point] {
            let term = &self.problem.terms[index];
            let (residual, ja, jb, shared) = self.problem.evaluate_coupled(&self.a, &self.b, term);
            let square = residual.get(0) * residual.get(0) + residual.get(1) * residual.get(1);
            let weight = self.loss.weight(square);
            self.weighted_squares += weight * square;
            self.weights += weight;
            let camera = term.a_index.expect("a reprojection term has a camera");
            let mut blocks: Vec<(usize, usize, &MatD)> = self.camera_offsets[camera].map(|offset| (offset, 6, &ja)).into_iter().collect();
            if let Some((block, jacobian)) = shared.as_ref() {
                let group = block - self.problem.num_cameras;
                blocks.push((self.shared_offset + 3 * group, 3, jacobian));
                let totals = &mut self.group_squares[group];
                totals.0 += weight * square;
                totals.1 += weight;
                totals.2 += 1;
            }
            for (i, row) in own.iter_mut().enumerate() {
                for (j, value) in row.iter_mut().enumerate() {
                    *value += weight * (jb.get(0, i) * jb.get(0, j) + jb.get(1, i) * jb.get(1, j));
                }
            }
            for &(offset, size, jacobian) in &blocks {
                let rows = mixed.entry(offset).or_insert_with(|| vec![[0.0; 3]; size]);
                for (i, row) in rows.iter_mut().enumerate() {
                    for (j, value) in row.iter_mut().enumerate() {
                        *value += weight * (jacobian.get(0, i) * jb.get(0, j) + jacobian.get(1, i) * jb.get(1, j));
                    }
                }
                for &(other, other_size, other_jacobian) in &blocks {
                    for i in 0..size {
                        for j in 0..other_size {
                            self.reduced[(offset + i) * n + other + j] += weight * (jacobian.get(0, i) * other_jacobian.get(0, j) + jacobian.get(1, i) * other_jacobian.get(1, j));
                        }
                    }
                }
            }
        }
        for (i, row) in own.iter_mut().enumerate() {
            row[i] = row[i] * (1.0 + 1e-9) + 1e-12;
        }
        let Some(inverse) = inverse3(own) else { return };
        for (&offset, rows) in &mixed {
            for (i, row) in rows.iter().enumerate() {
                let projected: [f64; 3] = std::array::from_fn(|c| (0..3).map(|k| row[k] * inverse[k][c]).sum());
                for (&other, other_rows) in &mixed {
                    for (j, other_row) in other_rows.iter().enumerate() {
                        self.reduced[(offset + i) * n + other + j] -= (0..3).map(|k| projected[k] * other_row[k]).sum::<f64>();
                    }
                }
            }
        }
    }

    fn noise_variance(&self) -> f64 {
        let parameters = (self.dimension + 3 * self.point_terms.len()) as f64;
        (self.weighted_squares / (2.0 * self.weights - parameters).max(1.0)).max(f64::EPSILON)
    }

    fn weigh_priors(&mut self) {
        let (n, variance) = (self.dimension, self.noise_variance());
        self.reduced.iter_mut().for_each(|value| *value /= variance);
        for term in self.problem.terms.iter().filter(|term| term.b_index.is_none()) {
            let (_, jacobian, _, _) = self.problem.evaluate_coupled(&self.a, &self.b, term);
            let group = term.a_index.expect("a prior term has a shared block") - self.problem.num_cameras;
            for k in 0..3 {
                let at = self.shared_offset + 3 * group + k;
                self.reduced[at * n + at] += jacobian.get(k, k) * jacobian.get(k, k);
            }
        }
        for i in 0..n {
            self.reduced[i * n + i] = self.reduced[i * n + i] * (1.0 + 1e-9) + 1e-12;
        }
    }

    /// 🧮️ One column of the in-place lower Cholesky factor.
    fn factor_column(&mut self, column: usize) {
        let n = self.dimension;
        let pivot = self.reduced[column * n + column] - (0..column).map(|k| self.reduced[column * n + k].powi(2)).sum::<f64>();
        let pivot = pivot.max(f64::MIN_POSITIVE).sqrt();
        self.reduced[column * n + column] = pivot;
        for row in column + 1..n {
            let value = self.reduced[row * n + column] - (0..column).map(|k| self.reduced[row * n + k] * self.reduced[column * n + k]).sum::<f64>();
            self.reduced[row * n + column] = value / pivot;
        }
    }

    /// 📊️ The diagonal entry of the inverse at `index`: the squared norm of the forward-solved unit vector.
    fn variance(&self, index: usize) -> f64 {
        let n = self.dimension;
        let mut solved = vec![0.0; n];
        for row in index..n {
            let unit = if row == index { 1.0 } else { 0.0 };
            solved[row] = (unit - (index..row).map(|k| self.reduced[row * n + k] * solved[k]).sum::<f64>()) / self.reduced[row * n + row];
        }
        solved.iter().map(|value| value * value).sum()
    }

    /// 🎯️ Up to `budget` points or units of factor columns; `true` once the estimate is ready.
    pub fn advance(&mut self, budget: usize) -> bool {
        for _ in 0..budget.max(1) {
            match self.phase {
                LensPhase::Points if self.cursor < self.point_terms.len() => {
                    self.accumulate_point(self.cursor);
                    self.cursor += 1;
                }
                LensPhase::Points => {
                    self.weigh_priors();
                    self.cursor = 0;
                    self.phase = LensPhase::Factor;
                }
                LensPhase::Factor if self.cursor < self.dimension => {
                    let mut spent = 0;
                    while self.cursor < self.dimension && spent < FACTOR_FLOPS_PER_UNIT {
                        spent += (self.cursor + 1) * (self.dimension - self.cursor);
                        self.factor_column(self.cursor);
                        self.cursor += 1;
                    }
                }
                LensPhase::Factor => self.phase = LensPhase::Done,
                LensPhase::Done => break,
            }
        }
        self.phase == LensPhase::Done
    }

    /// 📦️ The estimates of a completed preparation, in group order.
    pub fn estimates(&self) -> Vec<LensEstimate> {
        if self.phase != LensPhase::Done {
            return Vec::new();
        }
        self.group_squares
            .iter()
            .enumerate()
            .filter_map(|(group, &(squares, weights, observations))| {
                let shared = self.problem.shared.as_ref()?;
                let camera = shared.group_of.iter().position(|&other| other == Some(group))?;
                let block = &self.a[self.problem.num_cameras + group];
                let intrinsics = refined_intrinsics(&self.problem.intrinsics[camera], [block.get(0), block.get(1), block.get(2)]);
                let at = self.shared_offset + 3 * group;
                Some(LensEstimate {
                    frame: self.frames[camera],
                    cameras: shared.group_of.iter().filter(|&&other| other == Some(group)).count(),
                    observations,
                    focal_sigma_px: intrinsics.fx * self.variance(at).sqrt(),
                    radial_sigma: matches!(intrinsics.distortion, Distortion::BrownConrady { .. }).then(|| [self.variance(at + 1).sqrt(), self.variance(at + 2).sqrt()]),
                    rms_px: (squares / weights.max(f64::MIN_POSITIVE)).sqrt(),
                    intrinsics,
                })
            })
            .collect()
    }
}

impl IncrementalSfm {
    /// 🔭️ Opens the estimate of every refined lens under `loss`; `None` where no lens was released.
    pub fn begin_lens_estimates(&self, loss: RobustLoss) -> Option<LensEstimatePreparation> {
        let frames = self.registered_frames();
        let (problem, a, b, _) = self.build_bundle_problem(&frames, &frames[..frames.len().min(1)]);
        let groups = problem.shared.as_ref()?.priors.len();
        let mut point_terms = vec![Vec::new(); problem.num_points];
        for (index, term) in problem.terms.iter().enumerate() {
            if let Some(point) = term.b_index {
                point_terms[point].push(index);
            }
        }
        let mut free = 0;
        let camera_offsets = problem.fixed_cameras.iter().map(|&fixed| (!fixed).then(|| {
            let offset = free;
            free += 6;
            offset
        })).collect();
        let dimension = free + 3 * groups;
        Some(LensEstimatePreparation { problem, a, b, loss, point_terms, camera_offsets, shared_offset: free, dimension, reduced: vec![0.0; dimension * dimension], weighted_squares: 0.0, weights: 0.0, group_squares: vec![(0.0, 0.0, 0); groups], frames, cursor: 0, phase: LensPhase::Points })
    }
}

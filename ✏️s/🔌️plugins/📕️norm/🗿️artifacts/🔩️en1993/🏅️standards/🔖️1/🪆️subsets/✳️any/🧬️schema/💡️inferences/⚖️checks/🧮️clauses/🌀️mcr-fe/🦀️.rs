//! 🌀️ Mcr of an arbitrarily loaded and supported thin-walled I-beam by a Hermite finite-element eigenproblem (mm, N). See [Mcr by FE](https://doi.org/10.1016/0045-7949(95)00034-8).

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

const STORE_LIMIT: usize = 1024;

/// 🔑️ Every number a solve reads, by bit pattern.
pub type SolveKey = [u64; 15];

/// 🗄️ Solved modes by their inputs, shared by the units, the scene and the remedies of every evaluation.
#[derive(Default)]
pub struct SolveStore(Mutex<HashMap<SolveKey, Arc<Option<McrResult>>>>);

impl SolveStore {
    /// 🤝️ The mode of `key`, solved by `solve` only when these inputs were not solved before.
    pub fn shared(&self, key: SolveKey, solve: impl FnOnce() -> Option<McrResult>) -> Arc<Option<McrResult>> {
        if let Some(known) = self.0.lock().ok().and_then(|store| store.get(&key).cloned()) {
            return known;
        }
        let solved = Arc::new(solve());
        if let Ok(mut store) = self.0.lock() {
            if store.len() >= STORE_LIMIT {
                store.clear();
            }
            store.insert(key, solved.clone());
        }
        solved
    }
}

/// 🗄️ The store of the restraint rows.
pub static SOLVED: LazyLock<SolveStore> = LazyLock::new(SolveStore::default);

pub struct BeamProps {
    pub l: f64,
    pub e: f64,
    pub g: f64,
    pub iz: f64,
    pub it: f64,
    pub iw: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Support {
    pub x: f64,
    pub lateral: bool,
    pub twist: bool,
    pub warping: bool,
    pub lateral_rotation: bool,
}

impl Support {
    pub fn fork(x: f64) -> Self {
        Self { x, lateral: true, twist: true, warping: false, lateral_rotation: false }
    }
    pub fn fixed(x: f64) -> Self {
        Self { x, lateral: true, twist: true, warping: true, lateral_rotation: true }
    }
}

pub struct Load<'a> {
    pub moment: &'a dyn Fn(f64) -> f64,
    pub line_load: &'a dyn Fn(f64) -> f64,
    pub zg: f64,
}

pub struct Restraints {
    pub supports: Vec<Support>,
    pub torsional_spring_per_length: f64,
    pub lateral_springs: Vec<(f64, f64)>,
}

pub struct McrResult {
    pub lambda: f64,
    pub mode_v: Vec<f64>,
    pub mode_phi: Vec<f64>,
    pub stations: Vec<f64>,
}

const GP: [(f64, f64); 4] = [
    (0.069431844202973714, 0.173927422568727),
    (0.330009478207571867, 0.326072577431273),
    (0.669990521792428133, 0.326072577431273),
    (0.930568155797026286, 0.173927422568727),
];

fn shape(xi: f64, h: f64) -> ([f64; 4], [f64; 4], [f64; 4]) {
    let n = [1.0 - 3.0 * xi * xi + 2.0 * xi.powi(3), h * (xi - 2.0 * xi * xi + xi.powi(3)), 3.0 * xi * xi - 2.0 * xi.powi(3), h * (-xi * xi + xi.powi(3))];
    let d1 = [(-6.0 * xi + 6.0 * xi * xi) / h, 1.0 - 4.0 * xi + 3.0 * xi * xi, (6.0 * xi - 6.0 * xi * xi) / h, -2.0 * xi + 3.0 * xi * xi];
    let d2 = [(-6.0 + 12.0 * xi) / (h * h), (-4.0 + 6.0 * xi) / h, (6.0 - 12.0 * xi) / (h * h), (-2.0 + 6.0 * xi) / h];
    (n, d1, d2)
}

/// 🎞️ Entries kept per row of the lower triangle: two neighbouring stations with four freedoms each couple over at most seven off-diagonals.
const BAND: usize = 8;

/// 🎞️ Lower triangle of a symmetric banded matrix: `m[i][k]` is the entry in row `i` and column `i - k`.
type Banded = Vec<[f64; BAND]>;

fn add(m: &mut Banded, row: usize, column: usize, value: f64) {
    if column <= row {
        m[row][row - column] += value;
    }
}

/// 🧮️ Banded Cholesky factor of `ke + load * kh`, `None` when the sum is not positive definite, i.e. when `load` is at or above the smallest critical load factor.
fn factor(ke: &Banded, kh: &Banded, load: f64) -> Option<Banded> {
    let mut l: Banded = vec![[0.0; BAND]; ke.len()];
    for i in 0..ke.len() {
        let first = i.saturating_sub(BAND - 1);
        for j in first..=i {
            let mut s = ke[i][i - j] + load * kh[i][i - j];
            for p in first..j {
                s -= l[i][i - p] * l[j][j - p];
            }
            if j < i {
                l[i][i - j] = s / l[j][0];
            } else if s > 0.0 {
                l[i][0] = s.sqrt();
            } else {
                return None;
            }
        }
    }
    Some(l)
}

fn solve(l: &Banded, mut x: Vec<f64>) -> Vec<f64> {
    let n = l.len();
    for i in 0..n {
        for k in 1..BAND.min(i + 1) {
            x[i] -= l[i][k] * x[i - k];
        }
        x[i] /= l[i][0];
    }
    for i in (0..n).rev() {
        for k in 1..BAND.min(n - i) {
            x[i] -= l[i + k][k] * x[i + k];
        }
        x[i] /= l[i][0];
    }
    x
}

fn times(m: &Banded, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; x.len()];
    for i in 0..x.len() {
        y[i] += m[i][0] * x[i];
        for k in 1..BAND.min(i + 1) {
            y[i] += m[i][k] * x[i - k];
            y[i - k] += m[i][k] * x[i];
        }
    }
    y
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn peak(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(0.0_f64, |a, b| a.max(b.abs()))
}

/// 🎯️ The largest load factor within 1e-4 below the smallest critical one, with its Cholesky factor: `ke + load * kh` is positive definite exactly below it, so the bracket cannot settle on a higher mode.
fn below_critical(ke: &Banded, kh: &Banded) -> Option<Banded> {
    let largest = peak(kh.iter().flatten().copied());
    if !(largest > 0.0 && largest.is_finite()) {
        return None;
    }
    let mut below = factor(ke, kh, 0.0)?;
    let (mut low, mut high) = (0.0, 1e-6 / largest);
    while let Some(l) = factor(ke, kh, high) {
        (below, low) = (l, high);
        high *= 8.0;
        if high * largest > 1e9 {
            return None;
        }
    }
    while high - low > 1e-4 * high {
        let middle = if high < 4.0 * low || low == 0.0 { 0.5 * (low + high) } else { (low * high).sqrt() };
        match factor(ke, kh, middle) {
            Some(l) => (below, low) = (l, middle),
            None => high = middle,
        }
    }
    Some(below)
}

/// 🌀️ Smallest positive load factor λ such that λ·(M(x), q(x)) buckles; `n_el` elements per beam. The factor is bracketed by the definiteness of the banded stiffness and settled with its mode by [inverse iteration](https://en.wikipedia.org/wiki/Inverse_iteration) and the Rayleigh quotient.
pub fn mcr_fe(p: &BeamProps, load: &Load, r: &Restraints, n_el: usize) -> Option<McrResult> {
    let nn = n_el + 1;
    let nd = 4 * nn;
    let h = p.l / n_el as f64;
    let mut ke: Banded = vec![[0.0; BAND]; nd];
    let mut kh: Banded = vec![[0.0; BAND]; nd];
    for el in 0..n_el {
        let x0 = el as f64 * h;
        let base = 4 * el;
        for &(xi, w) in GP.iter() {
            let (n, d1, d2) = shape(xi, h);
            let x = x0 + xi * h;
            let m = (load.moment)(x);
            let q = (load.line_load)(x);
            let wgt = w * h;
            for a in 0..4 {
                for b in 0..4 {
                    let (ia, ib) = (base + 4 * (a / 2) + a % 2, base + 4 * (b / 2) + b % 2);
                    add(&mut ke, ia, ib, wgt * p.e * p.iz * d2[a] * d2[b]);
                    add(&mut ke, ia + 2, ib + 2, wgt * (p.e * p.iw * d2[a] * d2[b] + p.g * p.it * d1[a] * d1[b] + r.torsional_spring_per_length * n[a] * n[b]));
                    add(&mut kh, ia, ib + 2, -wgt * m * d2[a] * n[b]);
                    add(&mut kh, ib + 2, ia, -wgt * m * d2[a] * n[b]);
                    add(&mut kh, ia + 2, ib + 2, -wgt * q * load.zg * n[a] * n[b]);
                }
            }
        }
    }
    let station = |x: f64| ((x / h).round() as usize).min(n_el);
    for &(x, k) in &r.lateral_springs {
        ke[4 * station(x)][0] += k;
    }
    if !ke.iter().chain(&kh).flatten().all(|v| v.is_finite()) {
        return None;
    }
    let mut fixed = vec![false; nd];
    for s in &r.supports {
        let j = 4 * station(s.x);
        fixed[j] |= s.lateral;
        fixed[j + 1] |= s.lateral_rotation;
        fixed[j + 2] |= s.twist;
        fixed[j + 3] |= s.warping;
    }
    for i in 0..nd {
        for k in 0..BAND.min(i + 1) {
            if fixed[i] || fixed[i - k] {
                ke[i][k] = if k == 0 { 1.0 } else { 0.0 };
                kh[i][k] = 0.0;
            }
        }
    }
    let d: Vec<f64> = ke.iter().map(|row| 1.0 / row[0].max(1e-300).sqrt()).collect();
    for i in 0..nd {
        for k in 0..BAND.min(i + 1) {
            ke[i][k] *= d[i] * d[i - k];
            kh[i][k] *= d[i] * d[i - k];
        }
    }
    let l = below_critical(&ke, &kh)?;
    let mut mode: Vec<f64> = (0..nd).map(|i| if fixed[i] { 0.0 } else { 1.0 + ((7 * i) % 11) as f64 / 11.0 }).collect();
    let mut lambda = 0.0;
    for _ in 0..40 {
        mode = solve(&l, times(&kh, &mode));
        let largest = peak(mode.iter().copied());
        mode.iter_mut().for_each(|v| *v /= largest);
        let next = -dot(&mode, &times(&ke, &mode)) / dot(&mode, &times(&kh, &mode));
        let settled = (next - lambda).abs() <= 1e-12 * next.abs();
        lambda = next;
        if settled {
            break;
        }
    }
    if !(lambda.is_finite() && lambda > 0.0) {
        return None;
    }
    let (mut mode_v, mut mode_phi): (Vec<f64>, Vec<f64>) = (0..nn).map(|j| (mode[4 * j] * d[4 * j], mode[4 * j + 2] * d[4 * j + 2])).unzip();
    if mode_phi.iter().copied().fold(0.0, |a: f64, b| if b.abs() > a.abs() * (1.0 + 1e-6) { b } else { a }) < 0.0 {
        mode_v.iter_mut().chain(mode_phi.iter_mut()).for_each(|v| *v = -*v);
    }
    Some(McrResult { lambda, mode_v, mode_phi, stations: (0..nn).map(|j| j as f64 * h).collect() })
}

/// 🌀️ Equivalent C1 = Mcr,FE/Mcr(C1=1) for the maximum moment of the diagram.
pub fn c1_equivalent(mcr_max_moment: f64, mcr_uniform_closed_form: f64) -> f64 {
    mcr_max_moment / mcr_uniform_closed_form
}

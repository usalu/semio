//! 🧭️ General marching: the finite domain and cell helpers, the Gauss-Newton seeds, the tangent predictor and corrector march and the stepped general marching tracer. See [`super`].

use super::*;

// #region 🔖️General
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn finite_domain(surface: &Surface) -> ((f64, f64), (f64, f64)) {
    let ((u0, u1), (v0, v1)) = surface.domain();
    let u_hi = if u1.is_finite() { u1 } else { u0 + std::f64::consts::TAU };
    let u_lo = if u0.is_finite() { u0 } else { u_hi - std::f64::consts::TAU };
    let v_hi = if v1.is_finite() { v1 } else { 10.0 };
    let v_lo = if v0.is_finite() { v0 } else { -10.0 };
    ((u_lo, u_hi), (v_lo, v_hi))
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn cell_aabb(surface: &Surface, u0: f64, u1: f64, v0: f64, v1: f64) -> (Pnt3, Pnt3) {
    let mut lo = surface.eval(u0, v0);
    let mut hi = lo;
    for &(u, v) in &[(u0, v0), (u0, v1), (u1, v0), (u1, v1), ((u0 + u1) * 0.5, (v0 + v1) * 0.5)] {
        let p = surface.eval(u, v);
        lo = Pnt3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        hi = Pnt3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
    }
    (lo, hi)
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn aabb_overlap(a: (Pnt3, Pnt3), b: (Pnt3, Pnt3), tol: f64) -> bool {
    a.0.x - tol <= b.1.x && b.0.x - tol <= a.1.x && a.0.y - tol <= b.1.y && b.0.y - tol <= a.1.y && a.0.z - tol <= b.1.z && b.0.z - tol <= a.1.z
}

/// 🏄 One damped Gauss-Newton step of the normal equations `JᵀJ δ = −Jᵀ r` over the four columns `cols` of the 3×4 Jacobian, with `damping` added on the diagonal, on the stack.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn newton_step(cols: [Vec3; 4], r: Vec3, damping: f64) -> [f64; 4] {
    let mut rows = [[0.0; 4]; 4];
    let mut rhs = [0.0; 4];
    for i in 0..4 {
        for j in 0..4 {
            rows[i][j] = cols[i].dot(cols[j]);
        }
        rows[i][i] += damping;
        rhs[i] = -cols[i].dot(r);
    }
    super::super::intersection_numerics::solve4(rows, rhs)
}

/// 🏄 Damped Gauss-Newton on the 4-unknown, 3-residual system `S_a(u_a,v_a) − S_b(u_b,v_b) = 0`
/// (underdetermined by one DOF along the curve — the damping just picks the nearby minimum-norm
/// root, which is exactly what a marching seed needs).
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn gauss_newton_seed(a: &Surface, mut ua: f64, mut va: f64, b: &Surface, mut ub: f64, mut vb: f64, tol: f64) -> Option<SurfaceIntersectionSample> {
    for _ in 0..30 {
        let da = a.derivatives(ua, va);
        let db = b.derivatives(ub, vb);
        let r = da.point - db.point;
        if r.norm() <= tol {
            return Some((da.point, ua, va, ub, vb));
        }
        let delta = newton_step([da.du, da.dv, -db.du, -db.dv], r, 1e-6);
        ua += delta[0];
        va += delta[1];
        ub += delta[2];
        vb += delta[3];
    }
    let pa = a.eval(ua, va);
    let pb = b.eval(ub, vb);
    if pa.distance(pb) <= tol * 20.0 {
        Some((pa, ua, va, ub, vb))
    } else {
        None
    }
}

/// 🏄 The finite window of an unbounded `surface` (a plane, or a cylinder/cone along its axis) that can meet the finite `other`: the extent of `other`'s sampled bounding box in the surface's own `(u, v)`, widened by a tenth, so the seed grid covers the contact region instead of an arbitrary `±10`.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn window_against(surface: &Surface, own: ((f64, f64), (f64, f64)), other: &Surface, other_domain: ((f64, f64), (f64, f64))) -> ((f64, f64), (f64, f64)) {
    let ((u0, u1), (v0, v1)) = surface.domain();
    if u0.is_finite() && u1.is_finite() && v0.is_finite() && v1.is_finite() {
        return own;
    }
    let (ou, ov) = other_domain;
    let mut points = Vec::with_capacity(33 * 33);
    for i in 0..=32 {
        for j in 0..=32 {
            points.push(other.eval(ou.0 + (ou.1 - ou.0) * i as f64 / 32.0, ov.0 + (ov.1 - ov.0) * j as f64 / 32.0));
        }
    }
    let widen = |lo: f64, hi: f64| {
        let margin = 0.1 * (hi - lo).max(1e-6);
        (lo - margin, hi + margin)
    };
    match surface {
        Surface::Plane { frame } => {
            let local: Vec<Pnt3> = points.iter().map(|&p| frame.to_local(p)).collect();
            let range = |f: &dyn Fn(&Pnt3) -> f64| widen(local.iter().map(f).fold(f64::INFINITY, f64::min), local.iter().map(f).fold(f64::NEG_INFINITY, f64::max));
            (range(&|p| p.x), range(&|p| p.y))
        }
        Surface::Cylinder { frame, .. } => {
            let heights: Vec<f64> = points.iter().map(|&p| frame.to_local(p).z).collect();
            (own.0, widen(heights.iter().copied().fold(f64::INFINITY, f64::min), heights.iter().copied().fold(f64::NEG_INFINITY, f64::max)))
        }
        _ => own,
    }
}

/// 🏄 Newton-polishes a Gauss-Newton seed until both supports agree within a thousandth of `tol`, so a traced loop that closes on its seed carries no more error than the marched samples do.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn polish_seed(a: &Surface, b: &Surface, seed: SurfaceIntersectionSample, tol: f64) -> SurfaceIntersectionSample {
    let (_, mut ua, mut va, mut ub, mut vb) = seed;
    for _ in 0..12 {
        let (da, db) = (a.derivatives(ua, va), b.derivatives(ub, vb));
        let r = da.point - db.point;
        if r.norm() <= tol * 1e-3 {
            break;
        }
        let delta = newton_step([da.du, da.dv, -db.du, -db.dv], r, 1e-12);
        (ua, va, ub, vb) = (ua + delta[0], va + delta[1], ub + delta[2], vb + delta[3]);
    }
    let polished = (a.eval(ua, va), ua, va, ub, vb);
    if a.eval(ua, va).distance(b.eval(ub, vb)) <= seed.0.distance(b.eval(seed.3, seed.4)) { polished } else { seed }
}

/// 🏄 Cells per parameter direction of the coarse seed grid.
const N: usize = 10;

/// 🏄 Seed rows of one marching run: one row pairs one cell of `a` with every cell of `b`.
pub(super) const SEED_ROWS: usize = N * N;

/// 🏄 Covered seeds one trace unit may skip before it yields.
const SKIPPED_SEEDS_PER_UNIT: usize = 64;

/// 🏄 Bins a surface's finite domain into an `N×N` cell grid with sampled bounds.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn seed_cells(surface: &Surface, dom: ((f64, f64), (f64, f64))) -> Vec<SurfacePatchBounds> {
    let mut out = Vec::with_capacity(SEED_ROWS);
    for i in 0..N {
        for j in 0..N {
            let u0 = dom.0 .0 + (dom.0 .1 - dom.0 .0) * (i as f64 / N as f64);
            let u1 = dom.0 .0 + (dom.0 .1 - dom.0 .0) * ((i + 1) as f64 / N as f64);
            let v0 = dom.1 .0 + (dom.1 .1 - dom.1 .0) * (j as f64 / N as f64);
            let v1 = dom.1 .0 + (dom.1 .1 - dom.1 .0) * ((j + 1) as f64 / N as f64);
            out.push((u0, u1, v0, v1, cell_aabb(surface, u0, u1, v0, v1)));
        }
    }
    out
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn march_step(surface: &Surface, dom: ((f64, f64), (f64, f64)), tol: f64) -> f64 {
    let (mut lo, mut hi) = (Pnt3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY), Pnt3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY));
    for i in 0..=8 {
        for j in 0..=8 {
            let p = surface.eval(dom.0 .0 + (dom.0 .1 - dom.0 .0) * i as f64 / 8.0, dom.1 .0 + (dom.1 .1 - dom.1 .0) * j as f64 / 8.0);
            (lo, hi) = (Pnt3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)), Pnt3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)));
        }
    }
    let diag = lo.distance(hi).max(tol * 100.0);
    (diag * 0.02).clamp(tol * 20.0, diag.max(tol * 20.0))
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn tangent_step_predict(du: Vec3, dv: Vec3, delta: Vec3) -> (f64, f64) {
    let e = du.dot(du);
    let f = du.dot(dv);
    let g = dv.dot(dv);
    let r0 = du.dot(delta);
    let r1 = dv.dot(delta);
    let det = e * g - f * f;
    if det.abs() <= 1e-300 {
        return (0.0, 0.0);
    }
    ((g * r0 - f * r1) / det, (e * r1 - f * r0) / det)
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn out_of_domain(x: f64, lo: f64, hi: f64, periodic: bool, tol: f64) -> bool {
    if periodic || !(lo.is_finite() && hi.is_finite()) {
        false
    } else {
        x < lo - tol || x > hi + tol
    }
}

/// 🏄 Unit tangent `na × nb` of the intersection curve at one pair of surface parameters, oriented to continue `towards` (or as computed when `None`).
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn curve_tangent(a: &Surface, (ua, va): (f64, f64), b: &Surface, (ub, vb): (f64, f64), towards: Option<Vec3>) -> Option<Vec3> {
    let (da, db) = (a.derivatives(ua, va), b.derivatives(ub, vb));
    let (na, nb) = (da.du.cross(da.dv).normalized()?, db.du.cross(db.dv).normalized()?);
    let raw = na.cross(nb);
    let norm = raw.norm();
    if norm <= 1e-9 {
        return None;
    }
    let unit = raw * (1.0 / norm);
    Some(match towards {
        Some(direction) if unit.dot(direction) < 0.0 => unit * -1.0,
        _ => unit,
    })
}

/// 🏄 Predictor-corrector march from `start` in one direction along the intersection curve:
/// predicts the next 3D point along `na × nb` (the curve's tangent), projects that step into each
/// surface's own tangent-plane basis for an initial `(u, v)` guess, then Newton-corrects the joint
/// system back onto `S_a = S_b`. The step adapts to the curve's turning (a corrector that fails or a step that turns the tangent
/// by more than [`MAX_TURN`] is retried at half the length; a nearly straight run doubles it), so a small loop on a huge surface is
/// still sampled finely. Stops at a domain border, a tangential-contact point, or loop closure back onto `start`, which is
/// then appended exactly so a closed loop leaves the march closed.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
#[allow(clippy::too_many_arguments)]
fn march_direction(a: &Surface, dom_a: ((f64, f64), (f64, f64)), b: &Surface, dom_b: ((f64, f64), (f64, f64)), start: SurfaceIntersectionSample, tol: f64, sign: f64, max_steps: usize) -> Vec<SurfaceIntersectionSample> {
    const MAX_TURN: f64 = 0.06;
    const TARGET_TURN: f64 = 0.04;
    let mut out: Vec<SurfaceIntersectionSample> = Vec::new();
    let (_, mut ua, mut va, mut ub, mut vb) = start;
    let h_max = march_step(a, dom_a, tol).min(march_step(b, dom_b, tol));
    let h_min = (tol * 20.0).min(h_max);
    let mut h = h_max;
    let Some(mut tangent) = curve_tangent(a, (ua, va), b, (ub, vb), None).map(|t| t * sign) else { return out };
    for _ in 0..max_steps {
        let (da, db) = (a.derivatives(ua, va), b.derivatives(ub, vb));
        let mut accepted: Option<([f64; 4], Vec3, f64)> = None;
        for _ in 0..14 {
            let (dua, dva) = tangent_step_predict(da.du, da.dv, tangent * h);
            let (dub, dvb) = tangent_step_predict(db.du, db.dv, tangent * h);
            let mut guess = [ua + dua, va + dva, ub + dub, vb + dvb];
            let mut converged = false;
            for _ in 0..8 {
                let (da2, db2) = (a.derivatives(guess[0], guess[1]), b.derivatives(guess[2], guess[3]));
                let r = da2.point - db2.point;
                if r.norm() <= tol * 1e-3 {
                    converged = true;
                    break;
                }
                let delta = newton_step([da2.du, da2.dv, -db2.du, -db2.dv], r, 1e-8);
                for (g, d) in guess.iter_mut().zip(delta) {
                    *g += d;
                }
            }
            let next = converged.then(|| curve_tangent(a, (guess[0], guess[1]), b, (guess[2], guess[3]), Some(tangent))).flatten();
            let turn = next.map_or(f64::INFINITY, |t| t.dot(tangent).clamp(-1.0, 1.0).acos());
            let step_back = (a.eval(guess[0], guess[1]) - a.eval(ua, va)).dot(tangent) <= 0.0;
            if let Some(t) = next {
                let angular = [(guess[0] - ua, a.is_u_periodic()), (guess[1] - va, a.is_v_periodic()), (guess[2] - ub, b.is_u_periodic()), (guess[3] - vb, b.is_v_periodic())];
                if turn <= MAX_TURN && !step_back && angular.iter().all(|&(change, periodic)| !periodic || change.abs() <= 0.08) {
                    accepted = Some((guess, t, turn));
                    break;
                }
            }
            if h <= h_min * 1.0000001 {
                if let (Some(t), false) = (next, step_back) {
                    accepted = Some((guess, t, turn));
                }
                break;
            }
            h = (h * 0.5).max(h_min);
        }
        let Some((guess, next_tangent, turn)) = accepted else {
            break;
        };
        let [nua, nva, nub, nvb] = guess;
        if out_of_domain(nua, dom_a.0 .0, dom_a.0 .1, a.is_u_periodic(), tol)
            || out_of_domain(nva, dom_a.1 .0, dom_a.1 .1, a.is_v_periodic(), tol)
            || out_of_domain(nub, dom_b.0 .0, dom_b.0 .1, b.is_u_periodic(), tol)
            || out_of_domain(nvb, dom_b.1 .0, dom_b.1 .1, b.is_v_periodic(), tol)
        {
            let outside = |g: &[f64; 4]| {
                out_of_domain(g[0], dom_a.0 .0, dom_a.0 .1, a.is_u_periodic(), 0.0)
                    || out_of_domain(g[1], dom_a.1 .0, dom_a.1 .1, a.is_v_periodic(), 0.0)
                    || out_of_domain(g[2], dom_b.0 .0, dom_b.0 .1, b.is_u_periodic(), 0.0)
                    || out_of_domain(g[3], dom_b.1 .0, dom_b.1 .1, b.is_v_periodic(), 0.0)
            };
            let (mut low, mut high, mut border) = (0.0, h, None);
            for _ in 0..40 {
                let middle = 0.5 * (low + high);
                match correct_step(a, b, (ua, va, ub, vb), tangent, middle, tol) {
                    Some(guess) if !outside(&guess) => {
                        low = middle;
                        border = Some(guess);
                    }
                    _ => high = middle,
                }
            }
            if let Some([bua, bva, bub, bvb]) = border {
                let pt = a.eval(bua, bva);
                if out.last().map_or(start.0, |sample| sample.0).distance(pt) > tol * 20.0 {
                    out.push((pt, bua, bva, bub, bvb));
                }
            }
            break;
        }
        let before = out.last().map_or(start.0, |sample| sample.0);
        (ua, va, ub, vb) = (nua, nva, nub, nvb);
        let pt = a.eval(ua, va);
        if out.len() >= 3 && distance_to_segment(start.0, before, pt) <= tol * 20.0 + 0.05 * h && (pt - before).dot(tangent) > 0.0 {
            let near = |from: f64, to: f64, periodic: bool| if periodic { from + std::f64::consts::TAU * ((to - from) / std::f64::consts::TAU).round() } else { from };
            if out.len() > 3 && out.last().is_some_and(|last| last.0.distance(start.0) < 0.6 * h) {
                out.pop();
            }
            out.push((start.0, near(start.1, ua, a.is_u_periodic()), near(start.2, va, a.is_v_periodic()), near(start.3, ub, b.is_u_periodic()), near(start.4, vb, b.is_v_periodic())));
            break;
        }
        out.push((pt, ua, va, ub, vb));
        tangent = next_tangent;
        h = (h * (TARGET_TURN / turn.max(1e-9)).clamp(0.5, 1.25)).clamp(h_min, h_max);
    }
    out
}

/// 🏄 One predictor-corrector step of length `h` along `tangent` from the surface parameters `(ua, va, ub, vb)`, Newton-corrected back onto `S_a = S_b`: `None` when the corrector does not converge.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn correct_step(a: &Surface, b: &Surface, (ua, va, ub, vb): (f64, f64, f64, f64), tangent: Vec3, h: f64, tol: f64) -> Option<[f64; 4]> {
    let (da, db) = (a.derivatives(ua, va), b.derivatives(ub, vb));
    let (dua, dva) = tangent_step_predict(da.du, da.dv, tangent * h);
    let (dub, dvb) = tangent_step_predict(db.du, db.dv, tangent * h);
    let mut guess = [ua + dua, va + dva, ub + dub, vb + dvb];
    for _ in 0..8 {
        let (da2, db2) = (a.derivatives(guess[0], guess[1]), b.derivatives(guess[2], guess[3]));
        let r = da2.point - db2.point;
        if r.norm() <= tol * 1e-3 {
            return Some(guess);
        }
        let delta = newton_step([da2.du, da2.dv, -db2.du, -db2.dv], r, 1e-8);
        for (g, d) in guess.iter_mut().zip(delta) {
            *g += d;
        }
    }
    None
}

/// 🏄 Distance from `point` to the segment `a`–`b`.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn distance_to_segment(point: Pnt3, a: Pnt3, b: Pnt3) -> f64 {
    let edge = b - a;
    let length_sq = edge.dot(edge);
    let t = if length_sq <= 1e-300 { 0.0 } else { ((point - a).dot(edge) / length_sq).clamp(0.0, 1.0) };
    point.distance(a + edge * t)
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn trace_from_seed(a: &Surface, dom_a: ((f64, f64), (f64, f64)), b: &Surface, dom_b: ((f64, f64), (f64, f64)), seed: SurfaceIntersectionSample, tol: f64) -> Option<Vec<SurfaceIntersectionSample>> {
    const MAX_STEPS: usize = 400;
    let fwd = march_direction(a, dom_a, b, dom_b, seed, tol, 1.0, MAX_STEPS);
    if fwd.len() >= 3 && fwd.last().unwrap().0.distance(seed.0) <= tol * 20.0 {
        let mut trace = vec![seed];
        trace.extend(fwd);
        return Some(trace);
    }
    let bwd = march_direction(a, dom_a, b, dom_b, seed, tol, -1.0, MAX_STEPS);
    let mut trace: Vec<_> = bwd.into_iter().rev().collect();
    trace.push(seed);
    trace.extend(fwd);
    if trace.len() < 2 {
        return None;
    }
    Some(trace)
}

/// 🏄 The fallback for every pair without a dedicated exact case: window, seed, march, fit, held between units. Each traced
/// branch becomes one `Fitted` [`IntCurve`] with an honestly measured `max_error` (the actual
/// deviation of the fitted curve/p-curves from the original traced samples). The stages run in the order
/// [`Marching::window_a`], [`Marching::window_b`], [`Marching::grid`], [`SEED_ROWS`] × [`Marching::seed_row`], [`Marching::trace`], [`Marching::fit`].
#[derive(Default)]
pub(super) struct Marching {
    dom_a: ((f64, f64), (f64, f64)),
    dom_b: ((f64, f64), (f64, f64)),
    reach: f64,
    cells_a: Vec<SurfacePatchBounds>,
    cells_b: Vec<SurfacePatchBounds>,
    seeds: Vec<SurfaceIntersectionSample>,
    next_seed: usize,
    covered: Vec<(Pnt3, Pnt3)>,
    traces: Vec<Vec<SurfaceIntersectionSample>>,
    traced: bool,
    untraced_contact: bool,
    fitting: Option<FitRun>,
    branches: Vec<IntCurve>,
}

impl Marching {
    /// 🏄 One unit: the seed window of `a`, at most one 33² scan of `b`.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn window_a(&mut self, a: &Surface, b: &Surface) {
        self.dom_a = window_against(a, finite_domain(a), b, finite_domain(b));
    }

    /// 🏄 One unit: the seed window of `b`, at most one 33² scan of `a`.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn window_b(&mut self, a: &Surface, b: &Surface) {
        self.dom_b = window_against(b, finite_domain(b), a, finite_domain(a));
    }

    /// 🏄 One unit: both cell grids (2 × 100 cells) and the coverage reach (2 × 81 samples).
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn grid(&mut self, a: &Surface, b: &Surface, tol: f64) {
        self.cells_a = seed_cells(a, self.dom_a);
        self.cells_b = seed_cells(b, self.dom_b);
        self.reach = march_step(a, self.dom_a, tol).min(march_step(b, self.dom_b, tol)) * 0.05 + tol * 20.0;
    }

    /// 🏄 One unit: cell `row` of `a` against all 100 cells of `b`, at most 100 × 30 Newton steps; every overlapping pair that converges becomes a seed.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn seed_row(&mut self, row: usize, a: &Surface, b: &Surface, tol: f64) {
        let (au0, au1, av0, av1, abox) = self.cells_a[row];
        for &(bu0, bu1, bv0, bv1, bbox) in &self.cells_b {
            if !aabb_overlap(abox, bbox, tol) {
                continue;
            }
            if let Some(seed) = gauss_newton_seed(a, (au0 + au1) * 0.5, (av0 + av1) * 0.5, b, (bu0 + bu1) * 0.5, (bv0 + bv1) * 0.5, tol) {
                self.seeds.push(seed);
            }
        }
    }

    /// 🏄 One unit: polishes seeds in order, skips at most 64 that lie on an earlier branch and marches at most one new branch (≤ 2 × 400 steps).
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn trace(&mut self, a: &Surface, b: &Surface, tol: f64) {
        let inside = |surface: &Surface, ((u0, u1), (v0, v1)): ((f64, f64), (f64, f64)), u: f64, v: f64| {
            !out_of_domain(u, u0, u1, surface.is_u_periodic(), tol) && !out_of_domain(v, v0, v1, surface.is_v_periodic(), tol)
        };
        let mut skipped = 0;
        while self.next_seed < self.seeds.len() && skipped < SKIPPED_SEEDS_PER_UNIT {
            let seed = polish_seed(a, b, self.seeds[self.next_seed], tol);
            self.next_seed += 1;
            if self.covered.iter().any(|&(p, q)| distance_to_segment(seed.0, p, q) <= self.reach) {
                skipped += 1;
                continue;
            }
            if let Some(trace) = trace_from_seed(a, self.dom_a, b, self.dom_b, seed, tol) {
                self.covered.extend(trace.windows(2).map(|w| (w[0].0, w[1].0)));
                self.traces.push(trace);
            } else {
                self.untraced_contact |= inside(a, self.dom_a, seed.1, seed.2) && inside(b, self.dom_b, seed.3, seed.4);
            }
            break;
        }
        if !self.seeds_left() {
            self.traced = !self.traces.is_empty();
            self.traces.reverse();
        }
    }

    /// 🏄 Whether a seed is still waiting for [`Marching::trace`].
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn seeds_left(&self) -> bool {
        self.next_seed < self.seeds.len()
    }

    /// 🏄 One unit: one fit round of one branch over its current samples (a round at most doubles them; six rounds at most).
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn fit(&mut self, a: &Surface, b: &Surface, tol: f64) {
        let Some(mut run) = self.fitting.take().or_else(|| self.traces.pop().map(|trace| FitRun::new(trace, tol))) else { return };
        match run.round(a, b, tol) {
            FitRound::Again => self.fitting = Some(run),
            FitRound::Ended(branch) => self.branches.extend(branch),
        }
    }

    /// 🏄 Branches that still need at least one [`Marching::fit`] unit.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn fits_left(&self) -> usize {
        self.traces.len() + usize::from(self.fitting.is_some())
    }

    /// 🏄 The fitted branches, or the refusal for a contact no branch could be traced through.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn finish(&mut self) -> Result<Vec<IntCurve>, IntersectError> {
        if self.branches.is_empty() && (self.traced || self.untraced_contact) {
            return Err(IntersectError::Unresolved(crate::EvaluationRefusal::UntracedContact.message().into()));
        }
        Ok(std::mem::take(&mut self.branches))
    }

    /// 🏄 Releases one owned buffer; `true` once nothing is held.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub(super) fn close(&mut self) -> bool {
        fn release<T>(buffer: &mut Vec<T>) -> bool {
            let held = buffer.capacity() > 0;
            *buffer = Vec::new();
            held
        }
        !(release(&mut self.cells_a)
            || release(&mut self.cells_b)
            || release(&mut self.seeds)
            || release(&mut self.covered)
            || self.fitting.take().is_some()
            || self.traces.pop().is_some()
            || release(&mut self.traces)
            || self.branches.pop().is_some()
            || release(&mut self.branches))
    }
}

/// 🏄 The samples of one branch between two fit rounds. The fit uses C¹ cubic Hermite splines through the marched samples with their exact tangents (the 3D curve and both p-curves share one arc-length parameter, so they agree within the interpolation error `O(h⁴)` rather than the `O(h²)` a global interpolation through uneven chord parameters gives). Every span's midpoint is then measured against both supports and the spans that miss by more than [`FIT_ACCEPT`] get an exact Newton-projected sample at their midpoint and the fit is redone, so the certified error does not rest on a step heuristic. A closed loop is unrolled twice so an imprint that re-anchors it anywhere on the first lap still finds the curve defined for a full period beyond; its [`IntCurve::domain`] is the first lap.
struct FitRun {
    trace: Vec<SurfaceIntersectionSample>,
    closed: bool,
    round: usize,
}

/// 🏄 What one fit round left behind: a refined sample list, or the branch (none when the samples do not fit).
enum FitRound {
    Again,
    Ended(Option<IntCurve>),
}

/// 🏄 Midpoint distance from either support up to which a fitted span is accepted.
const FIT_ACCEPT: f64 = 2e-8;

impl FitRun {
    /// 🏄 A run over one traced branch.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn new(trace: Vec<SurfaceIntersectionSample>, tol: f64) -> Self {
        let closed = trace.len() > 3 && trace[0].0.distance(trace[trace.len() - 1].0) <= tol * 20.0;
        Self { trace, closed, round: 0 }
    }

    /// 🏄 Fits the current samples once.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn round(&mut self, a: &Surface, b: &Surface, tol: f64) -> FitRound {
        let lap = self.trace.len();
        if lap < 2 {
            return FitRound::Ended(None);
        }
        let mut unrolled = self.trace.clone();
        if self.closed {
            let trace = &self.trace;
            let shift = (trace[lap - 1].1 - trace[0].1, trace[lap - 1].2 - trace[0].2, trace[lap - 1].3 - trace[0].3, trace[lap - 1].4 - trace[0].4);
            unrolled.extend(trace[1..].iter().map(|s| (s.0, s.1 + shift.0, s.2 + shift.1, s.3 + shift.2, s.4 + shift.3)));
        }
        let Some((curve, errors)) = fit_samples(a, b, &unrolled, self.closed.then_some(lap)) else { return FitRound::Ended(None) };
        let bad: Vec<usize> = errors.iter().take(lap - 1).enumerate().filter(|&(_, &e)| e > FIT_ACCEPT).map(|(i, _)| i).collect();
        if bad.is_empty() || self.round == 5 {
            return FitRound::Ended(Some(curve.curve));
        }
        let mut refined = Vec::with_capacity(lap + bad.len());
        for (i, sample) in self.trace.iter().enumerate() {
            refined.push(*sample);
            if bad.binary_search(&i).is_ok() {
                let middle = 0.5 * (curve.domain_params[i] + curve.domain_params[i + 1]);
                let (uv_a, uv_b) = (curve.curve.pcurve_a.eval(middle), curve.curve.pcurve_b.eval(middle));
                let guess = (a.eval(uv_a.x, uv_a.y), uv_a.x, uv_a.y, uv_b.x, uv_b.y);
                refined.push(polish_seed(a, b, guess, tol));
            }
        }
        self.trace = refined;
        self.round += 1;
        FitRound::Again
    }
}

/// 🏄 One Hermite fit of `trace` (a closed loop already unrolled twice when `lap` is `Some`), with the midpoint error of each span and the parameters the samples sit at.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn fit_samples(a: &Surface, b: &Surface, trace: &[SurfaceIntersectionSample], lap: Option<usize>) -> Option<(FittedBranch, Vec<f64>)> {
    let n = trace.len();
    let pts3: Vec<Pnt3> = trace.iter().map(|s| s.0).collect();
    let mut tangents: Vec<Vec3> = Vec::with_capacity(n);
    for (i, s) in trace.iter().enumerate() {
        let towards = tangents.last().copied().unwrap_or(pts3[1] - pts3[0]);
        let slope = curve_tangent(a, (s.1, s.2), b, (s.3, s.4), Some(towards)).or_else(|| (pts3[(i + 1).min(n - 1)] - pts3[i.saturating_sub(1)]).normalized())?;
        tangents.push(slope);
    }
    let mut params = vec![0.0; n];
    for i in 0..n - 1 {
        let turn = tangents[i].dot(tangents[i + 1]).clamp(-1.0, 1.0).acos();
        let stretch = if turn < 1e-6 { 1.0 } else { (turn * 0.5) / (turn * 0.5).sin() };
        params[i + 1] = params[i] + pts3[i].distance(pts3[i + 1]) * stretch;
    }
    let nurbs = super::super::intersection_numerics::hermite_params_3d(&pts3, &tangents, &params)?;
    let curve3 = Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights };
    let mut pcurves = Vec::with_capacity(2);
    for (surface, picks) in [(a, (1usize, 2usize)), (b, (3, 4))] {
        let at = |s: &SurfaceIntersectionSample, k: usize| [s.0.x, s.1, s.2, s.3, s.4][k];
        let mut pts2: Vec<Pnt2> = trace.iter().map(|s| Pnt2::new(at(s, picks.0), at(s, picks.1))).collect();
        unwrap_pts2(&mut pts2, surface);
        let slopes: Vec<Vec2> = (0..n)
            .map(|i| {
                let d = surface.derivatives(pts2[i].x, pts2[i].y);
                let (du, dv) = tangent_step_predict(d.du, d.dv, tangents[i]);
                if du.is_finite() && dv.is_finite() && du.hypot(dv) > 1e-12 {
                    Vec2::new(du, dv)
                } else {
                    let (lo, hi) = (i.saturating_sub(1), (i + 1).min(n - 1));
                    let span = params[hi] - params[lo];
                    Vec2::new((pts2[hi].x - pts2[lo].x) / span, (pts2[hi].y - pts2[lo].y) / span)
                }
            })
            .collect();
        pcurves.push(super::super::intersection_numerics::hermite_params_2d(&pts2, &slopes, &params)?);
    }
    let pcurve_b = pcurves.pop()?;
    let pcurve_a = pcurves.pop()?;
    let last = lap.map_or(n - 1, |lap| lap - 1);
    let errors: Vec<f64> = (0..n - 1)
        .map(|i| {
            let t = 0.5 * (params[i] + params[i + 1]);
            let p = curve3.eval(t);
            let (uv_a, uv_b) = (pcurve_a.eval(t), pcurve_b.eval(t));
            a.eval(uv_a.x, uv_a.y).distance(p).max(b.eval(uv_b.x, uv_b.y).distance(p))
        })
        .collect();
    let max_error = errors.iter().take(last).copied().fold(0.0f64, f64::max);
    let curve = IntCurve { curve3, pcurve_a, pcurve_b, domain: ParamDomain { min: params[0], max: params[last] }, kind: IntCurveKind::Fitted { max_error } };
    Some((FittedBranch { curve, domain_params: params }, errors))
}

/// 🏄 A fitted branch together with the parameter every marched sample sits at.
struct FittedBranch {
    curve: IntCurve,
    domain_params: Vec<f64>,
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn unwrap_pts2(pts: &mut [Pnt2], surface: &Surface) {
    if surface.is_u_periodic() {
        let mut us: Vec<f64> = pts.iter().map(|p| p.x).collect();
        super::super::intersection_numerics::unwrap_periodic(&mut us, std::f64::consts::TAU);
        for (p, u) in pts.iter_mut().zip(us) {
            p.x = u;
        }
    }
    if surface.is_v_periodic() {
        let mut vs: Vec<f64> = pts.iter().map(|p| p.y).collect();
        super::super::intersection_numerics::unwrap_periodic(&mut vs, std::f64::consts::TAU);
        for (p, v) in pts.iter_mut().zip(vs) {
            p.y = v;
        }
    }
}
// #endregion 🔖️General

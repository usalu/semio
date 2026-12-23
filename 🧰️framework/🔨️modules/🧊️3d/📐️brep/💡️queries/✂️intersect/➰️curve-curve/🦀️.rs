//! ➰ Curve/curve intersection (analytic + Bézier branch-and-bound).
//!
//! Analytic fast paths cover lines, circles and ellipses. Every other combination subdivides the
//! Bézier spans of both NURBS forms until they are flat within the tolerance, refines each surviving
//! pair with a damped Gauss-Newton closest-point iteration (defined at tangential contacts), and joins
//! the samples that stay within tolerance of each other into one contact.
//!
//! See ticket `26/07/26/NATIVE-BREP-KERNEL-AND-VCS-BREP-DOCUMENT`, upgraded in
//! `26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME` wave 2 (W2-A).

use super::LineIntersectionRefusal;
use semio_framework_3d_brep_representation::contract::CurveStretch;
use semio_framework_3d_brep_curve::bezier::RationalBezier3;
use semio_framework_3d_brep_curve::{Curve3, NurbsCurve3};
use semio_framework_3d_brep_representation::error::IntersectError;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

#[path = "🎟️original/🦀️.rs"]
mod original;
pub use original::intersect_original_curve_curve;
pub(super) use original::conic_parameter;

// #region 🔖️Api

/// ➰ An isolated curve/curve intersection: world point, parameters on each operand, whether the
/// curves are tangent (rather than transversal) there, and how many raw samples the general path
/// joined into this one contact (always `1` for the analytic branches, which detect tangency
/// directly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveCurveHit {
    pub point: Pnt3,
    pub t_a: f64,
    pub t_b: f64,
    pub tangent: bool,
    pub multiplicity: u32,
}

/// ➰ Everything two curves share: isolated hits, overlapping stretches, and stretches the bounded search left open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveContacts {
    pub hits: Vec<CurveCurveHit>,
    pub overlaps: Vec<CurveStretch>,
    pub unresolved: Vec<CurveStretch>,
}

/// ➰ Intersects two 3D curves. Supported original line and conic pairs use fixed analytic equations.
pub fn intersect_curve_curve(a: &Curve3, b: &Curve3, tol: f64) -> Result<CurveContacts, IntersectError> {
    if let Some(hits) = intersect_original_curve_curve((a, None), (b, None), tol)? {
        return Ok(CurveContacts { hits: hits.into_iter().flatten().collect(), ..CurveContacts::default() });
    }
    intersect_general(a, b, tol)
}

// #endregion 🔖️Api

// #region 🔖️Analytic

/// 📍️ Intersects two supporting lines without allocating a result list.
pub fn intersect_line_line_unique(o1: Pnt3, d1: Vec3, o2: Pnt3, d2: Vec3, tol: f64) -> Result<Option<CurveCurveHit>, LineIntersectionRefusal> {
    use LineIntersectionRefusal::{DegenerateDirection, Infinite, InvalidTolerance, NonFinite};
    if !(tol > 0.0 && tol.is_finite()) { return Err(InvalidTolerance); }
    let n1 = d1.norm();
    let n2 = d2.norm();
    if n1 <= tol || n2 <= tol { return Err(DegenerateDirection); }
    let w0 = o1 - o2;
    let a = d1.dot(d1);
    let b = d1.dot(d2);
    let c = d2.dot(d2);
    let d = d1.dot(w0);
    let e = d2.dot(w0);
    let denom = a * c - b * b;
    if ![n1, n2, d, e, denom].into_iter().all(f64::is_finite) { return Err(NonFinite); }
    if denom.abs() <= tol * tol * a * c {
        let distance = w0.cross(d1).norm() / n1;
        if !distance.is_finite() { return Err(NonFinite); }
        if distance <= tol { return Err(Infinite); }
        return Ok(None);
    }
    let t_a = (b * e - c * d) / denom;
    let t_b = (a * e - b * d) / denom;
    let p_a = o1 + d1 * t_a;
    let p_b = o2 + d2 * t_b;
    let distance = p_a.distance(p_b);
    if ![t_a, t_b, distance].into_iter().all(f64::is_finite) { return Err(NonFinite); }
    if distance > tol { return Ok(None); }
    let point = p_a + (p_b - p_a) * 0.5;
    Ok(Some(CurveCurveHit { point, t_a, t_b, tangent: false, multiplicity: 1 }))
}

fn pack_hit(point: Pnt3, t_line: f64, t_circle: f64, swap: bool, tangent: bool) -> CurveCurveHit {
    if swap {
        CurveCurveHit { point, t_a: t_circle, t_b: t_line, tangent, multiplicity: 1 }
    } else {
        CurveCurveHit { point, t_a: t_line, t_b: t_circle, tangent, multiplicity: 1 }
    }
}

// #endregion 🔖️Analytic

// #region 🔖️General

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn intersect_general(a: &Curve3, b: &Curve3, tol: f64) -> Result<CurveContacts, IntersectError> {
    let (_, nurbs_a) = curve_as_nurbs(a, b, tol)?;
    let (dom_b, nurbs_b) = curve_as_nurbs(b, a, tol)?;
    let segs_a = nurbs_to_bezier_segments(&nurbs_a)?;
    let segs_b = nurbs_to_bezier_segments(&nurbs_b)?;
    let full_a = Curve3::Nurbs { knots: nurbs_a.knots, controls: nurbs_a.controls, weights: nurbs_a.weights };
    let full_b = Curve3::Nurbs { knots: nurbs_b.knots, controls: nurbs_b.controls, weights: nurbs_b.weights };
    let mut isolation = Isolation { a: &full_a, b: &full_b, tol, visits: 0, samples: Vec::new(), open: Vec::new() };
    for (bez_a, a0, a1) in &segs_a {
        for (bez_b, b0, b1) in &segs_b {
            isolation.isolate((bez_a, *a0, *a1), (bez_b, *b0, *b1), 0);
        }
    }
    let Isolation { samples, open, .. } = isolation;
    let mut contacts = cluster_contacts((a, &full_a), (b, &full_b), dom_b, tol, samples);
    contacts.unresolved = join_open((a, &full_a), (b, &full_b), open);
    Ok(contacts)
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn curve_as_nurbs(curve: &Curve3, other: &Curve3, tol: f64) -> Result<((f64, f64), NurbsCurve3), IntersectError> {
    let domain = match curve {
        Curve3::Line { origin, dir } => line_domain_against(origin, dir, other, tol)?,
        Curve3::Circle { .. } | Curve3::Ellipse { .. } => curve.domain(),
        Curve3::Nurbs { knots, .. } => knots.domain(),
    };
    if !domain.0.is_finite() || !domain.1.is_finite() || domain.1 <= domain.0 {
        return Err(IntersectError::Degenerate("unable to form a finite NURBS domain".into()));
    }
    Ok((domain, curve.to_nurbs(domain)))
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn line_domain_against(origin: &Pnt3, dir: &Vec3, other: &Curve3, tol: f64) -> Result<(f64, f64), IntersectError> {
    let n = dir.norm();
    if n <= tol {
        return Err(IntersectError::Degenerate("zero-length line direction".into()));
    }
    let unit = *dir * (1.0 / n);
    let (t0, t1) = other.domain();
    let samples = if t0.is_finite() && t1.is_finite() {
        let mut ts = Vec::new();
        for i in 0..=16 {
            ts.push(t0 + (t1 - t0) * (i as f64 / 16.0));
        }
        ts
    } else {
        vec![0.0]
    };
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for t in samples {
        let p = other.eval(t);
        let s = (p - *origin).dot(unit);
        lo = lo.min(s);
        hi = hi.max(s);
    }
    let pad = ((hi - lo).abs() + 1.0).max(1.0);
    lo -= pad;
    hi += pad;
    Ok((lo / n, hi / n))
}

/// ➰ Re-extracts Bézier spans for a NURBS already computed via [`curve_as_nurbs`] (kept local
/// rather than routed through `intersection_numerics::curve_to_bezier_segments`, which starts from a [`Curve3`]
/// + domain rather than an already-converted [`NurbsCurve3`] — this file needs the latter because
///   `curve_as_nurbs`'s domain resolution against the *other* curve has no `intersection_numerics` equivalent).
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn nurbs_to_bezier_segments(nurbs: &NurbsCurve3) -> Result<Vec<(RationalBezier3, f64, f64)>, IntersectError> {
    let mut knots = nurbs.knots.clone();
    let mut hx: Vec<f64> = nurbs.controls.iter().zip(&nurbs.weights).map(|(p, w)| p.x * w).collect();
    let mut hy: Vec<f64> = nurbs.controls.iter().zip(&nurbs.weights).map(|(p, w)| p.y * w).collect();
    let mut hz: Vec<f64> = nurbs.controls.iter().zip(&nurbs.weights).map(|(p, w)| p.z * w).collect();
    let mut hw = nurbs.weights.clone();
    let p = knots.degree;
    let (d0, d1) = knots.domain();
    let mut unique: Vec<f64> = Vec::new();
    for &k in &knots.knots {
        if k > d0 + 1e-15 && k < d1 - 1e-15 && unique.last().is_none_or(|&u| (u - k).abs() > 1e-15) {
            unique.push(k);
        }
    }
    for u in unique {
        while knots.multiplicity(u) < p {
            let (nk, nx) = semio_framework_3d_brep_curve::bspline::insert_knot(&knots, &hx, u);
            let (_, ny) = semio_framework_3d_brep_curve::bspline::insert_knot(&knots, &hy, u);
            let (_, nz) = semio_framework_3d_brep_curve::bspline::insert_knot(&knots, &hz, u);
            let (_, nw) = semio_framework_3d_brep_curve::bspline::insert_knot(&knots, &hw, u);
            knots = nk;
            hx = nx;
            hy = ny;
            hz = nz;
            hw = nw;
        }
    }
    let mut spans = Vec::new();
    let mut i = p;
    let last = knots.knots.len() - p - 1;
    while i < last {
        let u0 = knots.knots[i];
        let u1 = knots.knots[i + 1];
        if (u1 - u0).abs() > 1e-15 {
            let mut controls = Vec::with_capacity(p + 1);
            let mut weights = Vec::with_capacity(p + 1);
            for j in 0..=p {
                let idx = i - p + j;
                let w = hw[idx];
                if w.abs() <= 1e-300 {
                    return Err(IntersectError::Degenerate("zero weight in NURBS segment".into()));
                }
                controls.push(Pnt3::new(hx[idx] / w, hy[idx] / w, hz[idx] / w));
                weights.push(w);
            }
            spans.push((RationalBezier3::new(controls, weights), u0, u1));
        }
        i += 1;
        while i < last && (knots.knots[i + 1] - knots.knots[i]).abs() <= 1e-15 {
            i += 1;
        }
    }
    if spans.is_empty() {
        return Err(IntersectError::Unresolved("NURBS produced no Bézier spans".into()));
    }
    Ok(spans)
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn boxes_overlap3(a: (Pnt3, Pnt3), b: (Pnt3, Pnt3), tol: f64) -> bool {
    a.0.x - tol <= b.1.x && b.0.x - tol <= a.1.x && a.0.y - tol <= b.1.y && b.0.y - tol <= a.1.y && a.0.z - tol <= b.1.z && b.0.z - tol <= a.1.z
}

/// ➰ Subdivision depth after which a pair of spans is refined as it stands.
const MAX_DEPTH: u32 = 48;
/// ➰ Span pairs one intersection may visit; the pairs beyond are reported as unresolved.
const MAX_VISITS: usize = 200_000;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn chord(bez: &RationalBezier3) -> (Pnt3, Pnt3) {
    (bez.controls[0], bez.controls[bez.controls.len() - 1])
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn along((from, to): (Pnt3, Pnt3), fraction: f64) -> Pnt3 {
    from + (to - from) * fraction
}

/// ➰ Largest distance of a control point from the span's chord, which bounds the curve's own deviation from it.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn flatness(bez: &RationalBezier3) -> f64 {
    let (from, to) = chord(bez);
    let edge = to - from;
    let length = edge.dot(edge);
    bez.controls.iter().map(|&point| {
        let fraction = if length > 0.0 { ((point - from).dot(edge) / length).clamp(0.0, 1.0) } else { 0.0 };
        point.distance(along((from, to), fraction))
    }).fold(0.0, f64::max)
}

/// ➰ Fractions of the closest points of two segments.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn segment_fractions(first: (Pnt3, Pnt3), second: (Pnt3, Pnt3)) -> (f64, f64) {
    let (d1, d2, r) = (first.1 - first.0, second.1 - second.0, first.0 - second.0);
    let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    if a <= 0.0 {
        return (0.0, if e > 0.0 { (f / e).clamp(0.0, 1.0) } else { 0.0 });
    }
    let c = d1.dot(r);
    if e <= 0.0 {
        return ((-c / a).clamp(0.0, 1.0), 0.0);
    }
    let b = d1.dot(d2);
    let denom = a * e - b * b;
    let s = if denom > 1e-12 * a * e { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
    let t = (b * s + f) / e;
    if t < 0.0 {
        ((-c / a).clamp(0.0, 1.0), 0.0)
    } else if t > 1.0 {
        (((b - c) / a).clamp(0.0, 1.0), 1.0)
    } else {
        (s, t)
    }
}

/// ➰ Damped Gauss-Newton minimisation of `|a(s) − b(t)|` inside both parameter intervals, which stays defined where the curves are tangent.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn closest_pair(a: &Curve3, (a0, a1): (f64, f64), b: &Curve3, (b0, b1): (f64, f64), mut s: f64, mut t: f64) -> (f64, f64, f64) {
    let mut residual = a.eval(s) - b.eval(t);
    let mut distance = residual.norm();
    let mut damping = 1e-6;
    for _ in 0..64 {
        let (da, db) = (a.d1(s), b.d1(t));
        let scale = da.dot(da) + db.dot(db);
        if distance == 0.0 || !(scale > 0.0) {
            break;
        }
        let j11 = da.dot(da) + damping * scale;
        let j22 = db.dot(db) + damping * scale;
        let j12 = -da.dot(db);
        let r1 = -da.dot(residual);
        let r2 = db.dot(residual);
        let det = j11 * j22 - j12 * j12;
        if det > 0.0 {
            let next_s = (s + (j22 * r1 - j12 * r2) / det).clamp(a0, a1);
            let next_t = (t + (j11 * r2 - j12 * r1) / det).clamp(b0, b1);
            let next = a.eval(next_s) - b.eval(next_t);
            let next_distance = next.norm();
            if next_distance < distance {
                (s, t, residual, distance) = (next_s, next_t, next, next_distance);
                damping = (damping * 0.1).max(1e-12);
                continue;
            }
        }
        damping *= 10.0;
        if damping > 1e6 {
            break;
        }
    }
    (s, t, distance)
}

/// ➰ One raw contact sample: the parameters on both curves and their gap.
type Sample = (f64, f64, f64);

/// ➰ Branch-and-bound over Bézier span pairs: a pair is discarded only when its chords are farther apart than both deviations plus the tolerance.
struct Isolation<'a> {
    a: &'a Curve3,
    b: &'a Curve3,
    tol: f64,
    visits: usize,
    samples: Vec<Sample>,
    open: Vec<OpenPair>,
}

/// ➰ A span pair the search left unexamined: both parameter intervals and the bound of the gap between them.
type OpenPair = ((f64, f64), (f64, f64), f64);

impl Isolation<'_> {
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn isolate(&mut self, (bez_a, a0, a1): (&RationalBezier3, f64, f64), (bez_b, b0, b1): (&RationalBezier3, f64, f64), depth: u32) {
        if !boxes_overlap3(bez_a.control_hull_box(), bez_b.control_hull_box(), self.tol) {
            return;
        }
        self.visits += 1;
        let (flat_a, flat_b) = (flatness(bez_a), flatness(bez_b));
        let (chord_a, chord_b) = (chord(bez_a), chord(bez_b));
        let (u, v) = segment_fractions(chord_a, chord_b);
        let gap = along(chord_a, u).distance(along(chord_b, v));
        if gap > flat_a + flat_b + self.tol {
            return;
        }
        if self.visits > MAX_VISITS {
            self.open.push(((a0, a1), (b0, b1), gap + flat_a + flat_b));
            return;
        }
        let flat = 0.5 * self.tol;
        if (flat_a <= flat && flat_b <= flat) || depth >= MAX_DEPTH {
            let (s, t, distance) = closest_pair(self.a, (a0, a1), self.b, (b0, b1), a0 + (a1 - a0) * u, b0 + (b1 - b0) * v);
            if distance <= self.tol {
                self.samples.push((s, t, distance));
            }
            return;
        }
        if flat_a >= flat_b {
            let (left, right) = bez_a.subdivide(0.5);
            let mid = 0.5 * (a0 + a1);
            self.isolate((&left, a0, mid), (bez_b, b0, b1), depth + 1);
            self.isolate((&right, mid, a1), (bez_b, b0, b1), depth + 1);
        } else {
            let (left, right) = bez_b.subdivide(0.5);
            let mid = 0.5 * (b0 + b1);
            self.isolate((bez_a, a0, a1), (&left, b0, mid), depth + 1);
            self.isolate((bez_a, a0, a1), (&right, mid, b1), depth + 1);
        }
    }
}

/// ➰ Whether the curves stay within `bound` of each other at the quarter points between two samples.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn within_between(a: &Curve3, b: &Curve3, domain_b: (f64, f64), from: Sample, to: Sample, bound: f64) -> bool {
    [0.25, 0.5, 0.75].into_iter().all(|fraction| {
        let s = from.0 + (to.0 - from.0) * fraction;
        let t = from.1 + (to.1 - from.1) * fraction;
        closest_pair(a, (s, s), b, domain_b, s, t).2 <= bound
    })
}

/// ➰ The parameter of `point` on the authored curve; conics are refined on their NURBS form, whose parameter is not the angle.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn source_parameter(curve: &Curve3, point: Pnt3, fitted: f64) -> f64 {
    let angle = |frame: &Frame3, major: f64, minor: f64| {
        let local = frame.to_local(point);
        (local.y / minor).atan2(local.x / major).rem_euclid(std::f64::consts::TAU)
    };
    match curve {
        Curve3::Circle { frame, radius } => angle(frame, *radius, *radius),
        Curve3::Ellipse { frame, major_radius, minor_radius } => angle(frame, *major_radius, *minor_radius),
        Curve3::Line { .. } | Curve3::Nurbs { .. } => fitted,
    }
}

/// ➰ One isolated contact: the span of samples it covers, its closest sample and how many samples met it.
struct Contact {
    first: Sample,
    last: Sample,
    best: Sample,
    count: u32,
}

/// ➰ Joins the unexamined span pairs whose intervals on the first curve touch.
fn join_open((source_a, a): (&Curve3, &Curve3), (source_b, b): (&Curve3, &Curve3), mut open: Vec<OpenPair>) -> Vec<CurveStretch> {
    open.sort_by(|left, right| left.0 .0.total_cmp(&right.0 .0));
    let mut joined: Vec<OpenPair> = Vec::new();
    for (on_a, on_b, bound) in open {
        match joined.last_mut().filter(|last| on_a.0 <= last.0 .1) {
            Some(last) => {
                last.0 .1 = last.0 .1.max(on_a.1);
                last.1 = (last.1 .0.min(on_b.0), last.1 .1.max(on_b.1));
                last.2 = last.2.max(bound);
            }
            None => joined.push((on_a, on_b, bound)),
        }
    }
    joined.into_iter().map(|(on_a, on_b, bound)| stretch((source_a, a), (source_b, b), on_a, on_b, bound)).collect()
}

/// ➰ A stretch given on the NURBS forms, expressed in the parameters of the authored curves.
fn stretch((source_a, a): (&Curve3, &Curve3), (source_b, b): (&Curve3, &Curve3), (s0, s1): (f64, f64), (t0, t1): (f64, f64), tolerance: f64) -> CurveStretch {
    let (start, end) = (a.eval(s0), a.eval(s1));
    CurveStretch {
        a: source_interval(source_a, a, (s0, s1), (s0, s1)),
        b: source_interval(source_b, a, (s0, s1), (t0, t1)),
        start: [start.x, start.y, start.z],
        end: [end.x, end.y, end.z],
        tolerance,
    }
}

/// ➰ The parameters of `source` over the stretch `along` runs from `s0` to `s1`. A conic's angles are followed through its
/// seam, so a whole turn spans `2π`; any other curve keeps the parameters `fitted` of its NURBS form.
fn source_interval(source: &Curve3, along: &Curve3, (s0, s1): (f64, f64), fitted: (f64, f64)) -> (f64, f64) {
    if !matches!(source, Curve3::Circle { .. } | Curve3::Ellipse { .. }) {
        return fitted;
    }
    let at = |step: u32| source_parameter(source, along.eval(s0 + (s1 - s0) * f64::from(step) / 8.0), fitted.0);
    let first = at(0);
    let last = (1..=8).fold(first, |near, step| {
        let angle = at(step);
        angle + std::f64::consts::TAU * ((near - angle) / std::f64::consts::TAU).round()
    });
    (first, last)
}

/// ➰ Joins samples that stay within tolerance of each other into one contact; a contact that coincides along a stretch is an overlap.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn cluster_contacts((source_a, a): (&Curve3, &Curve3), (source_b, b): (&Curve3, &Curve3), domain_b: (f64, f64), tol: f64, mut samples: Vec<Sample>) -> CurveContacts {
    samples.sort_by(|left, right| left.0.total_cmp(&right.0));
    let mut contacts: Vec<Contact> = Vec::new();
    for sample in samples {
        let point = a.eval(sample.0);
        let near = contacts.iter_mut().rev().find(|contact| a.eval(contact.best.0).distance(point) <= tol || within_between(a, b, domain_b, contact.last, sample, tol));
        if let Some(contact) = near {
            contact.last = sample;
            contact.count += 1;
            if sample.2 < contact.best.2 {
                contact.best = sample;
            }
        } else {
            contacts.push(Contact { first: sample, last: sample, best: sample, count: 1 });
        }
    }
    let mut found = CurveContacts::default();
    for contact in contacts {
        let start = a.eval(contact.first.0);
        let extent = start.distance(a.eval(contact.last.0)).max(start.distance(a.eval(0.5 * (contact.first.0 + contact.last.0))));
        if extent > tol.sqrt().max(100.0 * tol) && within_between(a, b, domain_b, contact.first, contact.last, 0.01 * tol) {
            let gap = contact.first.2.max(contact.last.2).max(contact.best.2);
            found.overlaps.push(stretch((source_a, a), (source_b, b), (contact.first.0, contact.last.0), (contact.first.1, contact.last.1), gap));
            continue;
        }
        let (s, t, _) = contact.best;
        let (on_a, on_b) = (a.eval(s), b.eval(t));
        let (da, db) = (a.d1(s), b.d1(t));
        let tangent = da.cross(db).norm() <= 1e-5 * da.norm() * db.norm();
        found.hits.push(CurveCurveHit { point: along((on_a, on_b), 0.5), t_a: source_parameter(source_a, on_a, s), t_b: source_parameter(source_b, on_b, t), tangent, multiplicity: contact.count });
    }
    found
}

// #endregion 🔖️General

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests

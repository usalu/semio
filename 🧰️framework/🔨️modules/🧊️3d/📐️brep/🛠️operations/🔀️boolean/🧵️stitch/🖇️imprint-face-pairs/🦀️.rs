//! 🖇️ Imprint face pairs: the pending imprint record, the face pair imprint through the surface intersection and the range splitting. See [`super`].

use super::*;
use std::collections::BTreeMap;
use semio_framework_3d_brep_boolean_arrangement::{EdgeSplit, Pending};
use semio_framework_3d_brep_construction::staged::{Rung, StageDetail};
use semio_framework_3d_brep_intersect::surface_surface::SurfaceIntersection;
use semio_framework_3d_brep_representation::contract::Aabb;

// #region 🔖️ExactImprintEngine
/// ✂️ The curves a face pair has to imprint. [`IntersectError::Tangent`] (coincident plane supports, or a sphere touching a
/// plane or sphere in one point) has none; every other failure refuses the boolean, because skipping the pair would leave
/// the operands unimprinted and the result silently wrong.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn transverse_curves(outcome: Result<Vec<IntCurve>, IntersectError>) -> Result<Vec<IntCurve>, KernelError> {
    match outcome {
        Ok(curves) => Ok(curves),
        Err(IntersectError::Tangent) => Ok(Vec::new()),
        Err(error) => Err(KernelError::Boolean(BooleanError::ImprintFailed(format!("{} ({error})", BooleanRefusal::SurfaceIntersection)))),
    }
}

/// 🌐️ Whether both supports are one sphere. Such a pair shares its support like two coincident planes: the neighbouring
/// pairs imprint the boundaries, and pieces bounding the same region are resolved as coincident faces.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn coincident_spheres(sa: &Surface, sb: &Surface, tol: f64) -> bool {
    matches!((sa, sb), (Surface::Sphere { frame: fa, radius: ra }, Surface::Sphere { frame: fb, radius: rb }) if (ra - rb).abs() <= tol && (fa.origin - fb.origin).norm() <= tol)
}

/// ✂️ Whether `face` has a boundary edge with a length that is not one of its seams, so a neighbouring face crosses the support there.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn has_open_boundary(body: &Body, face: FaceId, tol: f64) -> bool {
    body.face_coedges(face).into_iter().filter_map(|c| body.coedges.get(c)).any(|coedge| {
        !edge_is_seam_of(body, face, coedge.edge)
            && body.edges.get(coedge.edge).is_some_and(|edge| body.curves3.get(edge.curve).is_some_and(|curve| curve3_extent(curve, edge.range) > tol))
    })
}

/// 🎯️ The job state an imprint unit writes: the body, the weld table, each operand's queued imprints and the history recorder.
pub struct ImprintTarget<'a> {
    pub body: &'a mut Body,
    pub weld: &'a mut Vec<(Pnt3, VertexId)>,
    pub pending_a: &'a mut HashMap<FaceId, Vec<Pending>>,
    pub pending_b: &'a mut HashMap<FaceId, Vec<Pending>>,
    pub rec: &'a mut OpRecorder,
}

/// ✂️ A clipped run of an intersection curve: its range, whether it is a full period, and where it touches a boundary.
type Run = (f64, f64, bool, Vec<f64>);

/// 🔀 One face pair between two units: intersecting the supports, clipping the next curve, or imprinting that curve's next run.
pub enum PairState {
    Intersect(SurfaceIntersection),
    Clip { curves: Vec<IntCurve>, next: usize },
    Imprint { curves: Vec<IntCurve>, next: usize, runs: Vec<Run>, run: usize },
}

impl PairState {
    /// 🔎️ The first unit of a pair: the second support and the pair's state, or `None` when the pair has nothing to imprint.
    // 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
    fn admit(body: &Body, (fa, fb): (FaceId, FaceId), (sa, bb_a): (&Surface, &Aabb), tol: f64) -> Option<(Surface, Self)> {
        let bb_b = face_aabb(body, fb).ok()?;
        if !aabb_overlap(bb_a, &bb_b, tol) {
            return None;
        }
        let sb = body.surfaces.get(body.faces.get(fb)?.surface)?.clone();
        if coincident_spheres(sa, &sb, tol) && (has_open_boundary(body, fa, tol) || has_open_boundary(body, fb, tol)) {
            return None;
        }
        let job = SurfaceIntersection::new(sa, &sb, tol);
        Some((sb, Self::Intersect(job)))
    }

    /// ⏱️ Runs one unit of this pair and returns `true` when it was the last one. `minted` receives the imprint edges it built.
    // 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
    fn advance(&mut self, faces: (FaceId, FaceId), supports: (&Surface, &Surface), tol: f64, target: &mut ImprintTarget<'_>, minted: &mut Vec<EdgeId>) -> Result<bool, KernelError> {
        match self {
            Self::Intersect(job) => {
                let Some(outcome) = job.advance() else { return Ok(false) };
                let curves = transverse_curves(outcome)?;
                let done = curves.is_empty();
                *self = Self::Clip { curves, next: 0 };
                Ok(done)
            }
            Self::Clip { curves, next } => {
                let Some(ic) = curves.get(*next) else { return Ok(true) };
                let runs = clipped_runs(target.body, ic, faces, tol);
                if runs.is_empty() {
                    *next += 1;
                    return Ok(*next >= curves.len());
                }
                let (curves, next) = (std::mem::take(curves), *next);
                *self = Self::Imprint { curves, next, runs, run: 0 };
                Ok(false)
            }
            Self::Imprint { curves, next, runs, run } => {
                let mut splits = Vec::new();
                imprint_run(target, faces, supports, tol, (&curves[*next], &runs[*run]), (&mut splits, minted))?;
                repoint_pending(target.pending_a, target.pending_b, &splits);
                *run += 1;
                if *run < runs.len() {
                    return Ok(false);
                }
                let (curves, next) = (std::mem::take(curves), *next + 1);
                let done = next >= curves.len();
                *self = Self::Clip { curves, next };
                Ok(done)
            }
        }
    }

    /// 🧹️ Releases one owned buffer per call; `true` once nothing is held.
    // 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
    fn close(&mut self) -> bool {
        match self {
            Self::Intersect(job) => job.close(),
            Self::Clip { curves, .. } => !curves.release(),
            Self::Imprint { curves, runs, .. } => !(runs.release() || curves.release()),
        }
    }
}

/// 🔀 The imprint of every face pair of A and B in row order, one bounded unit per [`ImprintState::advance`]: the screen of a
/// pair, one unit of its surface intersection, the clip of one curve, or the imprint of one run.
pub struct ImprintState {
    faces_a: Vec<FaceId>,
    faces_b: Vec<FaceId>,
    tol: f64,
    next: usize,
    last: usize,
    row: Option<(Surface, Aabb)>,
    pair: Option<([Surface; 2], PairState)>,
    minted: Vec<EdgeId>,
    cancelled: bool,
}

impl ImprintState {
    /// 🔀 Retains the pairs; no geometry runs yet. `faces_a` holds only the faces that are to be imprinted.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn new(faces_a: Vec<FaceId>, faces_b: Vec<FaceId>, tol: f64) -> Self {
        Self { faces_a, faces_b, tol, next: 0, last: 0, row: None, pair: None, minted: Vec::new(), cancelled: false }
    }

    /// 🧮️ Face pairs in the whole plan.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn pairs_total(&self) -> usize {
        self.faces_a.len() * self.faces_b.len()
    }

    /// 📈 Face pairs finished.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn pairs_done(&self) -> usize {
        self.next.min(self.pairs_total())
    }

    /// ✅️ Whether every pair is imprinted.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn is_done(&self) -> bool {
        self.next >= self.pairs_total()
    }

    /// 🔍️ The pair the last unit worked on, counted from one, and the imprint edges it minted.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn detail(&self) -> StageDetail {
        let (pairs_total, faces_total) = (self.pairs_total(), self.faces_a.len());
        let pair = if pairs_total == 0 { (0, 0) } else { (self.last / self.faces_b.len() + 1, self.last % self.faces_b.len() + 1) };
        StageDetail { pair, pairs_total, face: pair.0, faces_total, edges: self.minted.clone() }
    }

    /// ⏱️ Runs one unit and returns `true` once every pair is imprinted. Advancing a cancelled imprint is an error.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn advance(&mut self, target: &mut ImprintTarget<'_>) -> Result<bool, KernelError> {
        if self.cancelled {
            return Err(KernelError::Operation("imprint advanced after it was cancelled".into()));
        }
        self.minted.clear();
        if self.is_done() {
            return Ok(true);
        }
        let width = self.faces_b.len();
        let (i, j) = (self.next / width, self.next % width);
        let faces = (self.faces_a[i], self.faces_b[j]);
        self.last = self.next;
        let finished = match &mut self.pair {
            Some(([sa, sb], pair)) => pair.advance(faces, (&*sa, &*sb), self.tol, target, &mut self.minted)?,
            None => {
                if self.row.is_none() {
                    self.row = support_row(target.body, faces.0);
                }
                let Some((sa, bb_a)) = &self.row else {
                    self.next = (i + 1) * width;
                    return Ok(self.is_done());
                };
                self.pair = PairState::admit(target.body, faces, (sa, bb_a), self.tol).map(|(sb, pair)| ([sa.clone(), sb], pair));
                self.pair.is_none()
            }
        };
        if finished {
            self.pair = None;
            self.next += 1;
            if self.next % width == 0 {
                self.row = None;
            }
        }
        Ok(self.is_done())
    }

    /// 🚫️ Marks the imprint cancelled; nothing is allocated or released here.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }

    /// 🧹️ Cancels and releases one owned buffer per call; `true` once nothing is held.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn close(&mut self) -> bool {
        self.cancel();
        if let Some((_, pair)) = &mut self.pair {
            if pair.close() {
                self.pair = None;
            }
            return false;
        }
        !(self.row.take().is_some() || self.minted.release() || self.faces_a.release() || self.faces_b.release())
    }
}

/// 🧱️ The support and bounds of one face of A, kept while its row of pairs runs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn support_row(body: &Body, face: FaceId) -> Option<(Surface, Aabb)> {
    let surface = body.surfaces.get(body.faces.get(face)?.surface)?.clone();
    Some((surface, face_aabb(body, face).ok()?))
}

/// ✂️ The runs of one intersection curve inside both trims; none when the curve has no length.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn clipped_runs(body: &Body, ic: &IntCurve, (fa, fb): (FaceId, FaceId), tol: f64) -> Vec<Run> {
    let bracket = intcurve_finite_bracket(body, ic, fa, fb);
    if curve3_extent(&ic.curve3, bracket) <= tol {
        return Vec::new();
    }
    let runs = clip_intcurve_to_faces(body, ic, fa, fb, tol);
    let runs = snap_runs_to_vertices(body, ic, (fa, fb), runs, tol);
    split_coincident_runs_at_vertices(body, ic, (fa, fb), runs, tol)
}

/// 🔀 Imprints one run on the pair: reuses the boundary it runs along or mints the shared edge, and queues what each side owes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn imprint_run(
    target: &mut ImprintTarget<'_>,
    (fa, fb): (FaceId, FaceId),
    (sa, sb): (&Surface, &Surface),
    tol: f64,
    (ic, &(t0, t1, full_period, ref touches)): (&IntCurve, &Run),
    (splits, minted): (&mut Vec<EdgeSplit>, &mut Vec<EdgeId>),
) -> Result<(), KernelError> {
    let (body, weld, pending_a, pending_b, rec) = (&mut *target.body, &mut *target.weld, &mut *target.pending_a, &mut *target.pending_b, &mut *target.rec);
    if (t1 - t0).abs() < 1e-9 {
        return Ok(());
    }
    let p0 = ic.curve3.eval(t0);
    let p1 = ic.curve3.eval(t1);
    if !full_period && p0.distance(p1) <= tol.max(1e-9) {
        return Ok(());
    }
    let along_a = coincident_boundary_edge(body, fa, ic, (t0, t1), tol);
    let along_b = coincident_boundary_edge(body, fb, ic, (t0, t1), tol);
    let (t0, t1) = if full_period {
        if let Some(edge) = along_a.or(along_b).and_then(|id| body.edges.get(id)) {
            let point = body.vertices.get(edge.v0).ok_or_else(|| KernelError::MissingEntity(format!("vertex {}", edge.v0)))?.position;
            let anchor = closest_parameter(&ic.curve3, (t0, t1), point, tol).t;
            (anchor, anchor + (t1 - t0))
        } else { (t0, t1) }
    } else { (t0, t1) };
    let endpoints = (ic.curve3.eval(t0), ic.curve3.eval(t1));
    let middle = ic.curve3.eval(0.5 * (t0 + t1));
    for (face, along, pending) in [(fa, along_a, &mut *pending_a), (fb, along_b, &mut *pending_b)] {
        if let Some(edge_id) = along.filter(|&edge| edge_is_seam_of(body, face, edge)) {
            let marker = body.curves2.insert(Curve2::Line { origin: Pnt2::new(0.0, 0.0), dir: Vec2::new(0.0, 0.0) });
            pending.entry(face).or_default().push(Pending { edge_id, pcurve_id: marker, prange: (0.0, 0.0), cut_only: true });
        }
    }
    if let (Some(existing_a), Some(existing_b)) = (along_a, along_b) {
        let ea = if full_period { existing_a } else { boundary_subedge(body, fa, endpoints, middle, (tol, &mut *weld, &mut *splits), rec)? };
        let eb = if full_period { existing_b } else { boundary_subedge(body, fb, endpoints, middle, (tol, &mut *weld, &mut *splits), rec)? };
        if full_period { unify_closed_boundary_vertices(body, eb, ea, tol, weld)?; }
        if ea != eb {
            unify_boundary_edges(body, eb, ea, tol, weld)?;
        }
        return Ok(());
    }
    if full_period && !touches.is_empty() && (along_a.is_some() != along_b.is_some()) {
        let (owner, other, other_surface, pending) = if along_a.is_some() { (fa, fb, sb, &mut *pending_b) } else { (fb, fa, sa, &mut *pending_a) };
        for &mark in touches {
            boundary_vertex_at(body, owner, ic.curve3.eval(mark), (tol, &mut *weld, &mut *splits), rec)?;
        }
        let linear = tol.max(1e-9);
        let arcs: Vec<EdgeId> = body
            .face_coedges(owner)
            .into_iter()
            .filter_map(|c| body.coedges.get(c).map(|co| co.edge))
            .filter(|&edge| {
                body.edges.get(edge).is_some_and(|e| body.curves3.get(e.curve).is_some_and(|curve| [0.25, 0.5, 0.75].into_iter().all(|f| closest_parameter(&ic.curve3, (t0, t1), curve.eval(e.range.0 + (e.range.1 - e.range.0) * f), linear).distance <= linear * 10.0)))
            })
            .collect();
        for edge_id in arcs {
            let Some(edge) = body.edges.get(edge_id).cloned() else { continue };
            let Some(curve) = body.curves3.get(edge.curve).cloned() else { continue };
            let (pcurve, prange) = arrangement::fitted_pcurve(other_surface, &curve, edge.range, tol.min(Tol::DEFAULT.value()) * 0.5);
            pending.entry(other).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(pcurve), prange, cut_only: false });
        }
        return Ok(());
    }
    if along_a.is_some() || along_b.is_some() {
        let edge_id = match (along_a, along_b) {
            (Some(existing), _) => if full_period { existing } else { boundary_subedge(body, fa, endpoints, middle, (tol, &mut *weld, &mut *splits), rec)? },
            (None, Some(existing)) => if full_period { existing } else { boundary_subedge(body, fb, endpoints, middle, (tol, &mut *weld, &mut *splits), rec)? },
            (None, None) => unreachable!("one operand runs along the segment"),
        };
        let reversed = if full_period {
            let tangent = body.edges.get(edge_id).and_then(|edge| body.curves3.get(edge.curve).and_then(|curve| curve.tangent(edge.range.0)));
            tangent.zip(ic.curve3.tangent(t0)).is_some_and(|(a, b)| a.dot(b) < 0.0)
        } else {
            oriented_prange(body, edge_id, endpoints, (t0, t1)).0 != t0
        };
        let orient = |(s0, s1): (f64, f64)| if reversed { (s1, s0) } else { (s0, s1) };
        if along_a.is_none() {
            let (curve, range) = pcurve_for_clip(sa, &ic.curve3, &ic.pcurve_a, (t0, t1), tol);
            let (curve, prange) = pcurve_on_edge(body, sa, edge_id, (curve, orient(range)), tol);
            pending_a.entry(fa).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(curve), prange, cut_only: false });
        }
        if along_b.is_none() {
            let (curve, range) = pcurve_for_clip(sb, &ic.curve3, &ic.pcurve_b, (t0, t1), tol);
            let (curve, prange) = pcurve_on_edge(body, sb, edge_id, (curve, orient(range)), tol);
            pending_b.entry(fb).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(curve), prange, cut_only: false });
        }
        return Ok(());
    }
    let marks = if full_period { touches.clone() } else { boundary_touch_parameters(body, ic, (fa, fb), (t0, t1), false, tol) };
    for (r0, r1, closed) in split_ranges((t0, t1), full_period, &marks) {
        let edge_id = build_imprint_edge(body, ic, (r0, r1), closed, (tol, &mut *weld), rec);
        minted.push(edge_id);
        let (curve_a, range_a) = pcurve_for_clip(sa, &ic.curve3, &ic.pcurve_a, (r0, r1), tol);
        let (curve_b, range_b) = pcurve_for_clip(sb, &ic.curve3, &ic.pcurve_b, (r0, r1), tol);
        pending_a.entry(fa).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(curve_a), prange: range_a, cut_only: false });
        pending_b.entry(fb).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(curve_b), prange: range_b, cut_only: false });
    }
    Ok(())
}

/// 🔀 Imprints one (face-of-A, face-of-B) pair at once by running every unit of its [`ImprintState`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
#[allow(clippy::too_many_arguments)]
pub fn imprint_face_pair(
    body: &mut Body,
    (fa, fb): (FaceId, FaceId),
    (sa, bb_a): (&Surface, &Aabb),
    tol: f64,
    weld: &mut Vec<(Pnt3, VertexId)>,
    (pending_a, pending_b): (&mut HashMap<FaceId, Vec<Pending>>, &mut HashMap<FaceId, Vec<Pending>>),
    rec: &mut OpRecorder,
) -> Result<(), KernelError> {
    let mut state = ImprintState::new(vec![fa], vec![fb], tol);
    state.row = Some((sa.clone(), bb_a.clone()));
    let mut target = ImprintTarget { body, weld, pending_a, pending_b, rec };
    while !state.advance(&mut target)? {}
    Ok(())
}

/// 🧭️ The sub-ranges a fresh imprint over `(t0, t1)` is built from when it must be cut at `marks`: an open run splits at every
/// interior mark; a closed one is re-anchored at its first mark and splits at the rest (a single mark leaves one closed edge
/// whose vertex sits on the boundary, none leaves the plain closed hole).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn split_ranges((t0, t1): (f64, f64), closed: bool, marks: &[f64]) -> Vec<(f64, f64, bool)> {
    let period = t1 - t0;
    let mut cuts: Vec<f64> = marks.iter().map(|&m| if closed { t0 + (m - t0).rem_euclid(period) } else { m }).filter(|&m| closed || (m > t0 + 1e-9 && m < t1 - 1e-9)).collect();
    cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    if closed {
        match cuts.len() {
            0 => vec![(t0, t1, true)],
            1 => vec![(cuts[0], cuts[0] + period, true)],
            n => (0..n).map(|i| (cuts[i], if i + 1 < n { cuts[i + 1] } else { cuts[0] + period }, false)).collect(),
        }
    } else {
        let mut bounds = vec![t0];
        bounds.extend(cuts);
        bounds.push(t1);
        bounds.windows(2).map(|w| (w[0], w[1], false)).collect()
    }
}
// #endregion 🔖️Imprint

/// ✂️ Whether `edge` is a seam of `face`: used by two of its coedges in opposite senses, so the face lies on both sides of it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn edge_is_seam_of(body: &Body, face: FaceId, edge: EdgeId) -> bool {
    let senses: Vec<bool> = body.face_coedges(face).into_iter().filter_map(|c| body.coedges.get(c)).filter(|c| c.edge == edge).map(|c| c.forward).collect();
    senses.len() >= 2 && senses.contains(&true) && senses.contains(&false)
}

/// ✂️ The p-curve of an EXISTING `edge` on `surface`, in the edge's own parameter: the candidate (built over the intersection curve's parameter, which differs from the edge's by a phase or a direction when the edge is another operand's boundary) is kept only when it lands on the edge curve at the same fractional parameter, otherwise it is refit against the edge itself so the same-parameter law holds.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn pcurve_on_edge(body: &Body, surface: &Surface, edge: EdgeId, (candidate, (p0, p1)): (Curve2, (f64, f64)), tol: f64) -> (Curve2, (f64, f64)) {
    let (Some(data), edge_tol) = (body.edges.get(edge), tol.min(Tol::DEFAULT.value()) * 0.5) else { return (candidate, (p0, p1)) };
    let Some(curve) = body.curves3.get(data.curve) else { return (candidate, (p0, p1)) };
    let lands = (0..=128).all(|i| {
        let fraction = i as f64 / 128.0;
        let uv = candidate.eval(p0 + (p1 - p0) * fraction);
        surface.eval(uv.x, uv.y).distance(curve.eval(data.range.0 + (data.range.1 - data.range.0) * fraction)) <= edge_tol
    });
    if lands {
        (candidate, (p0, p1))
    } else {
        arrangement::fitted_pcurve(surface, curve, data.range, edge_tol)
    }
}

/// 🧲 Whether the straight open run `ic[t0, t1]` shares a stretch with a boundary edge of `face`, whole or partial: at least two of its samples sit on one edge. A run that merely crosses the boundary touches it at one sample at most.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn run_overlaps_boundary(body: &Body, face: FaceId, ic: &IntCurve, (t0, t1): (f64, f64), tol: f64) -> bool {
    const SAMPLES: usize = 16;
    let linear = tol.max(1e-9);
    let samples: Vec<Pnt3> = (0..=SAMPLES).map(|i| ic.curve3.eval(t0 + (t1 - t0) * i as f64 / SAMPLES as f64)).collect();
    body.face_coedges(face).into_iter().filter_map(|c| body.coedges.get(c)).filter_map(|c| body.edges.get(c.edge)).any(|edge| {
        body.curves3.get(edge.curve).is_some_and(|curve| samples.iter().filter(|&&p| closest_parameter(curve, edge.range, p, linear).distance <= linear * 10.0).count() >= 2)
    })
}

/// ✂️ Splits every open run that lies along a boundary edge of either face at the boundary vertices it passes through, so each piece spans exactly one boundary edge: a run along a closed circle whose seam vertex sits inside it otherwise has no single edge to reuse and would bind to the complementary arc.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn split_coincident_runs_at_vertices(body: &Body, ic: &IntCurve, (fa, fb): (FaceId, FaceId), runs: Vec<(f64, f64, bool, Vec<f64>)>, tol: f64) -> Vec<(f64, f64, bool, Vec<f64>)> {
    let linear = tol.max(1e-9);
    let positions: Vec<Pnt3> = [fa, fb]
        .into_iter()
        .flat_map(|face| body.face_coedges(face))
        .filter_map(|c| body.coedge_endpoints(c))
        .filter_map(|(v, _)| body.vertices.get(v).map(|x| x.position))
        .collect();
    let mut out = Vec::with_capacity(runs.len());
    for (t0, t1, full_period, touches) in runs {
        if full_period || !(coincident_boundary_edge(body, fa, ic, (t0, t1), tol).is_some() || coincident_boundary_edge(body, fb, ic, (t0, t1), tol).is_some() || (matches!(ic.curve3, semio_framework_3d_brep_curve::Curve3::Line { .. }) && (run_overlaps_boundary(body, fa, ic, (t0, t1), tol) || run_overlaps_boundary(body, fb, ic, (t0, t1), tol)))) {
            out.push((t0, t1, full_period, touches));
            continue;
        }
        let span = t1 - t0;
        let mut cuts: Vec<f64> = positions
            .iter()
            .map(|&p| closest_parameter(&ic.curve3, (t0, t1), p, linear))
            .filter(|hit| hit.distance <= linear * 10.0 && hit.t > t0 + 1e-6 * span.abs() && hit.t < t1 - 1e-6 * span.abs())
            .map(|hit| hit.t)
            .collect();
        cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-9 * span.abs().max(1.0));
        let mut start = t0;
        for cut in cuts {
            out.push((start, cut, false, Vec::new()));
            start = cut;
        }
        out.push((start, t1, false, Vec::new()));
    }
    out
}

/// ✂️ Pulls a run's ends onto a vertex of either face that lies on the intersection curve a hair beyond the end: a clip that must stop where the trim test flips cannot reach a degenerate corner (a cone apex has no interior near it), so a ruling ending a few thousandths short of the apex would leave a dangling imprint instead of meeting the apex vertex.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn snap_runs_to_vertices(body: &Body, ic: &IntCurve, (fa, fb): (FaceId, FaceId), runs: Vec<(f64, f64, bool, Vec<f64>)>, tol: f64) -> Vec<(f64, f64, bool, Vec<f64>)> {
    let linear = tol.max(1e-9);
    let positions: Vec<Pnt3> = [fa, fb]
        .into_iter()
        .flat_map(|face| body.face_coedges(face))
        .filter_map(|c| body.coedge_endpoints(c))
        .filter_map(|(v, _)| body.vertices.get(v).map(|x| x.position))
        .collect();
    runs.into_iter()
        .map(|(mut t0, mut t1, full_period, touches)| {
            if !full_period {
                let reach = 5e-3 * (t1 - t0).abs();
                for position in &positions {
                    let hit = closest_parameter(&ic.curve3, (t0 - reach, t1 + reach), *position, linear);
                    if hit.distance > linear * 10.0 {
                        continue;
                    }
                    if hit.t < t0 && t0 - hit.t <= reach {
                        t0 = hit.t;
                    } else if hit.t > t1 && hit.t - t1 <= reach {
                        t1 = hit.t;
                    }
                }
            }
            (t0, t1, full_period, touches)
        })
        .collect()
}

/// ✂️ Splits imprint pieces where they cross one another on a face: two imprint curves that meet transversally (the two Steinmetz ellipses of equal crossing cylinders meet at two points) must share a vertex there, or the face's planar map has two edges crossing without a node. Each unit tests one pair of pieces queued on one face, or cuts one crossed edge at welded vertices; a freshly minted piece is replaced, on EVERY face that queued it, by its sub-pieces (their p-curve ranges are the matching fractions of the original), while an edge that already bounds a face is left alone. Faces and edges are walked in id order, so every run mints the same ids.
pub struct CrossState {
    faces: Vec<(bool, FaceId)>,
    tol: f64,
    used: Option<HashSet<EdgeId>>,
    face: usize,
    live: Vec<Pending>,
    first: usize,
    second: usize,
    cuts: BTreeMap<EdgeId, Vec<f64>>,
    minted: Vec<EdgeId>,
    done: bool,
    cancelled: bool,
}

impl CrossState {
    /// ✂️ Retains the faces that queued imprints; no geometry runs yet.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn new(pending_a: &HashMap<FaceId, Vec<Pending>>, pending_b: &HashMap<FaceId, Vec<Pending>>, tol: f64) -> Self {
        let mut faces: Vec<(bool, FaceId)> = pending_a.keys().map(|&face| (false, face)).chain(pending_b.keys().map(|&face| (true, face))).collect();
        faces.sort_unstable();
        Self { faces, tol, used: None, face: 0, live: Vec::new(), first: 0, second: 1, cuts: BTreeMap::new(), minted: Vec::new(), done: false, cancelled: false }
    }

    /// 🔍️ The sub-edges the last unit minted.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    #[allow(dead_code)]
    pub fn minted(&self) -> &[EdgeId] {
        &self.minted
    }

    /// ⏱️ Runs one unit and returns `true` once every crossing is cut. Advancing a cancelled split is an error.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn advance(&mut self, target: &mut ImprintTarget<'_>) -> Result<bool, KernelError> {
        if self.cancelled {
            return Err(KernelError::Operation("crossing split advanced after it was cancelled".into()));
        }
        self.minted.clear();
        if self.done {
            return Ok(true);
        }
        if self.used.is_none() {
            self.used = Some(target.body.coedges.iter().map(|(_, c)| c.edge).collect());
            self.load(target);
        } else if self.face < self.faces.len() {
            self.cross(target.body);
            self.second += 1;
        } else if let Some((edge, params)) = self.cuts.pop_first() {
            self.cut(target, edge, params);
        }
        self.settle(target);
        self.done = self.face >= self.faces.len() && self.cuts.is_empty();
        Ok(self.done)
    }

    /// 🚫️ Marks the split cancelled; nothing is allocated or released here.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }

    /// 🧹️ Cancels and releases one owned buffer per call; `true` once nothing is held.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn close(&mut self) -> bool {
        self.cancel();
        !(self.live.release() || self.faces.release() || self.used.take().is_some() || self.cuts.release() || self.minted.release())
    }

    /// 📥️ Collects the freshly minted pieces of the face under the cursor.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn load(&mut self, target: &ImprintTarget<'_>) {
        let used = self.used.as_ref();
        self.live = self
            .faces
            .get(self.face)
            .and_then(|&(behind, face)| if behind { target.pending_b.get(&face) } else { target.pending_a.get(&face) })
            .map(|pieces| pieces.iter().filter(|p| !p.cut_only && used.is_some_and(|used| !used.contains(&p.edge_id))).copied().collect())
            .unwrap_or_default();
        self.first = 0;
        self.second = 1;
    }

    /// 🧭️ Moves the cursor to the next pair of different edges on one face, or past the last face.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn settle(&mut self, target: &ImprintTarget<'_>) {
        while self.face < self.faces.len() {
            while self.first < self.live.len() {
                while self.second < self.live.len() {
                    if self.live[self.first].edge_id != self.live[self.second].edge_id {
                        return;
                    }
                    self.second += 1;
                }
                self.first += 1;
                self.second = self.first + 1;
            }
            self.face += 1;
            self.load(target);
        }
    }

    /// ✂️ Records where the pieces under the cursor cross inside their ranges.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn cross(&mut self, body: &Body) {
        let (p, q) = (self.live[self.first], self.live[self.second]);
        let (Some(ep), Some(eq)) = (body.edges.get(p.edge_id), body.edges.get(q.edge_id)) else { return };
        let (Some(cp), Some(cq)) = (body.curves3.get(ep.curve), body.curves3.get(eq.curve)) else { return };
        for (tp, tq) in crossings(cp, ep.range, cq, eq.range, self.tol.max(1e-9)) {
            let interior = |t: f64, (a, b): (f64, f64)| t > a.min(b) + 1e-7 * (b - a).abs() && t < a.max(b) - 1e-7 * (b - a).abs();
            if interior(tp, ep.range) {
                self.cuts.entry(p.edge_id).or_default().push(tp);
            }
            if interior(tq, eq.range) {
                self.cuts.entry(q.edge_id).or_default().push(tq);
            }
        }
    }

    /// ✂️ Cuts one crossed edge at its welded crossing vertices and re-queues its sub-edges on every face that held it.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn cut(&mut self, target: &mut ImprintTarget<'_>, edge_id: EdgeId, mut params: Vec<f64>) {
        let tol = self.tol;
        let (body, weld, pending_a, pending_b, rec) = (&mut *target.body, &mut *target.weld, &mut *target.pending_a, &mut *target.pending_b, &mut *target.rec);
        let Some(edge) = body.edges.get(edge_id).cloned() else { return };
        let Some(curve) = body.curves3.get(edge.curve).cloned() else { return };
        let (lo, hi) = edge.range;
        params.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        params.dedup_by(|a, b| (*a - *b).abs() < 1e-9 * (hi - lo).abs().max(1.0));
        let mut bounds = vec![lo];
        bounds.extend(params);
        bounds.push(hi);
        let tol_v = Tol::new(tol.min(Tol::DEFAULT.value()));
        let mut vertices = vec![edge.v0];
        for &t in &bounds[1..bounds.len() - 1] {
            vertices.push(welded_imprint_vertex(body, weld, curve.eval(t), tol_v, tol, rec));
        }
        vertices.push(edge.v1);
        let subs: Vec<(EdgeId, f64, f64)> = bounds
            .windows(2)
            .zip(vertices.windows(2))
            .map(|(w, v)| (make_edge(body, edge.curve, (w[0], w[1]), v[0], v[1], edge.tol, rec), (w[0] - lo) / (hi - lo), (w[1] - lo) / (hi - lo)))
            .collect();
        self.minted.extend(subs.iter().map(|&(sub, ..)| sub));
        for &(behind, face) in &self.faces {
            let pending = if behind { &mut *pending_b } else { &mut *pending_a };
            let Some(pieces) = pending.get_mut(&face) else { continue };
            if !pieces.iter().any(|piece| piece.edge_id == edge_id && !piece.cut_only) {
                continue;
            }
            let surface = body.faces.get(face).and_then(|f| body.surfaces.get(f.surface)).cloned();
            let mut replaced = Vec::with_capacity(pieces.len() + subs.len());
            for piece in pieces.iter() {
                if piece.edge_id != edge_id || piece.cut_only {
                    replaced.push(*piece);
                    continue;
                }
                let span = piece.prange.1 - piece.prange.0;
                let Some(pcurve) = body.curves2.get(piece.pcurve_id).cloned() else { continue };
                for &(sub, f0, f1) in &subs {
                    let candidate = (pcurve.clone(), (piece.prange.0 + span * f0, piece.prange.0 + span * f1));
                    let (curve, prange) = match &surface {
                        Some(surface) => pcurve_on_edge(body, surface, sub, candidate, tol),
                        None => candidate,
                    };
                    replaced.push(Pending { edge_id: sub, pcurve_id: body.curves2.insert(curve), prange, cut_only: false });
                }
            }
            *pieces = replaced;
        }
    }
}

/// ✂️ Cuts every crossing at once by running every unit of a [`CrossState`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn split_crossing_pieces(body: &mut Body, (pending_a, pending_b): (&mut HashMap<FaceId, Vec<Pending>>, &mut HashMap<FaceId, Vec<Pending>>), (tol, weld): (f64, &mut Vec<(Pnt3, VertexId)>), rec: &mut OpRecorder) {
    let mut state = CrossState::new(pending_a, pending_b, tol);
    let mut target = ImprintTarget { body, weld, pending_a, pending_b, rec };
    while let Ok(false) = state.advance(&mut target) {}
}

/// ✂️ The parameter pairs `(t, s)` at which `a` over `ra` crosses `b` over `rb` transversally: the sampled gap between the two curves is scanned for dips, and each dip is refined to the point where `b`'s closest point to `a(t)` closes the gap. Curves that run together over many samples (one carrier) yield nothing.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn crossings(a: &semio_framework_3d_brep_curve::Curve3, ra: (f64, f64), b: &semio_framework_3d_brep_curve::Curve3, rb: (f64, f64), tol: f64) -> Vec<(f64, f64)> {
    const N: usize = 96;
    let at = |i: usize| ra.0 + (ra.1 - ra.0) * i as f64 / N as f64;
    let gap = |t: f64| closest_parameter(b, rb, a.eval(t), tol).distance;
    let gaps: Vec<f64> = (0..=N).map(|i| gap(at(i))).collect();
    let extent = (0..=N).step_by(8).map(|i| a.eval(at(i)).distance(a.eval(ra.0))).fold(0.0f64, f64::max).max(1e-9);
    if gaps.iter().filter(|&&g| g <= tol * 10.0).count() > 3 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for i in 1..N {
        if !(gaps[i] <= gaps[i - 1] && gaps[i] < gaps[i + 1]) || gaps[i] > extent * 0.2 {
            continue;
        }
        let (mut lo, mut hi) = (at(i - 1), at(i + 1));
        for _ in 0..60 {
            let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if gap(m1) < gap(m2) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        let t = 0.5 * (lo + hi);
        let hit = closest_parameter(b, rb, a.eval(t), tol);
        if hit.distance <= tol * 10.0 {
            out.push((t, hit.t));
        }
    }
    out
}

/// 🧭️ Re-points every imprint piece still queued on an edge a face split has cut in two onto the two halves, p-curve range cut at the same fraction, so a piece queued on a shared boundary edge by another face's pair survives that edge being subdivided.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn repoint_pending(pending_a: &mut HashMap<FaceId, Vec<Pending>>, pending_b: &mut HashMap<FaceId, Vec<Pending>>, splits: &[EdgeSplit]) {
    for split in splits {
        for pending in [&mut *pending_a, &mut *pending_b] {
            for pieces in pending.values_mut() {
                if !pieces.iter().any(|piece| piece.edge_id == split.old) {
                    continue;
                }
                let mut replaced = Vec::with_capacity(pieces.len() + 1);
                for piece in pieces.iter() {
                    if piece.edge_id != split.old {
                        replaced.push(*piece);
                        continue;
                    }
                    let (p0, p1) = piece.prange;
                    let middle = p0 + (p1 - p0) * split.fraction;
                    replaced.push(Pending { edge_id: split.first, prange: (p0, middle), ..*piece });
                    replaced.push(Pending { edge_id: split.second, prange: (middle, p1), ..*piece });
                }
                *pieces = replaced;
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️stepped-imprint/🦀️.rs"]
mod stepped_imprint;

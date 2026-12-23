//! 🏷️ Classification and coincidence: the interior face point, the stepped face classification and keep rules and the coincident face detection. See [`super`].

use super::*;
use semio_framework_3d_brep_construction::staged::Rung;

// #region 🔖️Scoping
// #region 🔖️Classify
/// 🔪 Points inside `face`'s trim on scanlines halfway between neighbouring loop sample heights, widest stretch first. Every
/// trim with an area is hit, however thin, where a fixed grid over its bounding box misses slivers.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn scanline_interior_uv(body: &Body, face: FaceId, tol: f64) -> Vec<Pnt2> {
    let Some(face_data) = body.faces.get(face) else { return Vec::new() };
    let Some(surface) = body.surfaces.get(face_data.surface) else { return Vec::new() };
    let loops: Vec<Vec<Pnt2>> = face_data.outer.iter().chain(&face_data.inners).map(|&id| sample_loop_uv(body, id, surface, 12)).collect();
    let mut heights: Vec<f64> = loops.iter().flatten().map(|point| point.y).collect();
    heights.sort_by(f64::total_cmp);
    heights.dedup_by(|next, last| *next - *last <= tol);
    let mut found: Vec<(f64, Pnt2)> = Vec::new();
    for pair in heights.windows(2) {
        let v = 0.5 * (pair[0] + pair[1]);
        let mut crossings: Vec<f64> = loops
            .iter()
            .flat_map(|points| points.iter().zip(points.iter().cycle().skip(1)))
            .filter(|(from, to)| (from.y > v) != (to.y > v))
            .map(|(from, to)| from.x + (to.x - from.x) * (v - from.y) / (to.y - from.y))
            .collect();
        crossings.sort_by(f64::total_cmp);
        found.extend(crossings.chunks_exact(2).map(|span| ((span[1] - span[0]).min(pair[1] - pair[0]), Pnt2::new(0.5 * (span[0] + span[1]), v))));
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().map(|(_, point)| point).filter(|point| point_in_face_uv_periodic(body, face, *point, tol)).collect()
}

/// 🔀 A UV point inside `face`'s own trim (outer minus every hole), for use as a representative
/// 3D sample when classifying the whole piece: the outer loop's sampled centroid first, then the
/// widest scanline stretch, then a coarse grid scan of the loop's UV bounding box.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn interior_point_of_face(body: &Body, face: FaceId, tol: f64) -> Option<Pnt3> {
    let face_data = body.faces.get(face)?;
    let surface = body.surfaces.get(face_data.surface)?.clone();
    let outer = face_data.outer?;
    let pts = sample_loop_uv(body, outer, &surface, 12);
    if pts.is_empty() {
        return None;
    }
    let cx = pts.iter().map(|p| p.x).sum::<f64>() / pts.len() as f64;
    let cy = pts.iter().map(|p| p.y).sum::<f64>() / pts.len() as f64;
    let (mut umin, mut umax, mut vmin, mut vmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in &pts {
        umin = umin.min(p.x);
        umax = umax.max(p.x);
        vmin = vmin.min(p.y);
        vmax = vmax.max(p.y);
    }
    if point_in_face_uv_periodic(body, face, Pnt2::new(cx, cy), tol) {
        return Some(surface.eval(cx, cy));
    }
    if let Some(point) = scanline_interior_uv(body, face, tol).first() {
        return Some(surface.eval(point.x, point.y));
    }
    const STEPS: usize = 16;
    for i in 0..STEPS {
        for j in 0..STEPS {
            let u = umin + (umax - umin) * (i as f64 + 0.5) / STEPS as f64;
            let v = vmin + (vmax - vmin) * (j as f64 + 0.5) / STEPS as f64;
            if point_in_face_uv_periodic(body, face, Pnt2::new(u, v), tol) {
                return Some(surface.eval(u, v));
            }
        }
    }
    None
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn sample_loop_uv(body: &Body, loop_id: LoopId, surface: &Surface, per_edge: usize) -> Vec<Pnt2> {
    let mut pts = Vec::new();
    let mut prev_u: Option<f64> = None;
    let mut prev_v: Option<f64> = None;
    for cid in body.loop_coedges(loop_id) {
        let Some(co) = body.coedges.get(cid) else { continue };
        let Some(pc_id) = co.pcurve else { continue };
        let Some(pc) = body.curves2.get(pc_id) else { continue };
        let (t0, t1) = if co.forward { co.prange } else { (co.prange.1, co.prange.0) };
        for k in 0..per_edge {
            let s = k as f64 / per_edge as f64;
            let mut p = pc.eval(t0 + (t1 - t0) * s);
            if surface.is_u_periodic() {
                if let Some(pu) = prev_u.filter(|_| !pts.last().is_some_and(|last: &Pnt2| surface.is_degenerate_uv(last.x, last.y))) {
                    p.x = unwrap_to(pu, p.x);
                }
                prev_u = Some(p.x);
            }
            if surface.is_v_periodic() {
                if let Some(pv) = prev_v {
                    p.y = unwrap_to(pv, p.y);
                }
                prev_v = Some(p.y);
            }
            pts.push(p);
        }
    }
    pts
}

/// 🔀 Up to `count` UV points of `face`'s trim spread over its bounding box (the centroid first when it lies inside): a face that touches a solid along a stretch is on its boundary at every one of them, a face that only grazes it at one point is not.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn spread_interior_points(body: &Body, face: FaceId, tol: f64, count: usize) -> Vec<Pnt3> {
    let Some(face_data) = body.faces.get(face) else { return Vec::new() };
    let Some(surface) = body.surfaces.get(face_data.surface).cloned() else { return Vec::new() };
    let Some(outer) = face_data.outer else { return Vec::new() };
    let pts = sample_loop_uv(body, outer, &surface, 12);
    if pts.is_empty() {
        return Vec::new();
    }
    let (mut umin, mut umax, mut vmin, mut vmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in &pts {
        umin = umin.min(p.x);
        umax = umax.max(p.x);
        vmin = vmin.min(p.y);
        vmax = vmax.max(p.y);
    }
    const STEPS: usize = 7;
    let mut out = Vec::new();
    for i in 0..STEPS {
        for j in 0..STEPS {
            let u = umin + (umax - umin) * (i as f64 + 0.5) / STEPS as f64;
            let v = vmin + (vmax - vmin) * (j as f64 + 0.5) / STEPS as f64;
            if point_in_face_uv_periodic(body, face, Pnt2::new(u, v), tol) {
                out.push(surface.eval(u, v));
            }
        }
    }
    if out.is_empty() {
        out = scanline_interior_uv(body, face, tol).into_iter().map(|point| surface.eval(point.x, point.y)).collect();
    }
    let stride = (out.len() / count.max(1)).max(1);
    out.into_iter().step_by(stride).take(count).collect()
}

/// 🧭️ What the next unit of a [`FaceClassification`] does.
enum Sampling {
    Interior,
    Primary(PointProbe),
    Spread { points: Vec<Pnt3>, next: usize, probe: Option<PointProbe>, inside: usize, outside: usize },
}

/// 🏷️ The side of `other` a whole face piece lies on: one interior point decides unless it is on the boundary, then up to
/// six points spread over the trim vote.
pub struct FaceClassification {
    face: FaceId,
    other: SolidId,
    tol: f64,
    sampling: Sampling,
}

impl FaceClassification {
    /// 🎟️ Plans the classification of `face`; no test runs yet.
    pub fn new(face: FaceId, other: SolidId, tol: f64) -> Self {
        Self { face, other, tol, sampling: Sampling::Interior }
    }

    /// ⏱️ The interior sample, or one [`PointProbe`] unit.
    pub fn advance(&mut self, body: &Body) -> Option<Result<PointClassification, KernelError>> {
        let (face, other, tol) = (self.face, self.other, self.tol);
        match &mut self.sampling {
            Sampling::Interior => {
                let Some(point) = interior_point_of_face(body, face, tol) else { return Some(Err(no_interior_point(body, face))) };
                self.sampling = Sampling::Primary(PointProbe::new(body, other, point, tol));
                None
            }
            Sampling::Primary(probe) => match probe.advance(body)? {
                Ok(PointClassification::OnBoundary) => {
                    self.sampling = Sampling::Spread { points: spread_interior_points(body, face, tol, 6), next: 0, probe: None, inside: 0, outside: 0 };
                    None
                }
                verdict => Some(verdict),
            },
            Sampling::Spread { points, next, probe, inside, outside } => {
                if let Some(&point) = points.get(*next) {
                    let current = probe.get_or_insert_with(|| PointProbe::new(body, other, point, tol));
                    match current.advance(body)? {
                        Ok(PointClassification::Inside) => *inside += 1,
                        Ok(PointClassification::Outside) => *outside += 1,
                        Ok(PointClassification::OnBoundary) => {}
                        Err(error) => return Some(Err(error)),
                    }
                    *probe = None;
                    *next += 1;
                    if *next < points.len() {
                        return None;
                    }
                }
                Some(Ok(match (*inside, *outside) {
                    (0, 0) => PointClassification::OnBoundary,
                    (inside, outside) if inside >= outside => PointClassification::Inside,
                    _ => PointClassification::Outside,
                }))
            }
        }
    }

    /// 🪜️ Releases at most one buffer and returns `true` once a call finds none left.
    pub fn close(&mut self) -> bool {
        match &mut self.sampling {
            Sampling::Interior => true,
            Sampling::Primary(probe) => probe.close(),
            Sampling::Spread { points, probe, .. } => !(probe.as_mut().is_some_and(|probe| !probe.close()) || points.release()),
        }
    }
}

fn no_interior_point(body: &Body, face: FaceId) -> KernelError {
    let outline = body.faces.get(face).and_then(|f| f.outer.zip(body.surfaces.get(f.surface))).map(|(outer, surface)| sample_loop_uv(body, outer, surface, 4).iter().take(14).map(|p| format!("({:.3},{:.3})", p.x, p.y)).collect::<Vec<_>>().join(" ")).unwrap_or_default();
    KernelError::Boolean(BooleanError::ClassificationAmbiguous(format!("no interior UV sample found for face {face}: outer loop {outline}; holes {:?}", body.faces.get(face).zip(body.faces.get(face).and_then(|f| body.surfaces.get(f.surface))).map(|(f, surface)| f.inners.iter().map(|&l| sample_loop_uv(body, l, surface, 4).iter().take(5).map(|p| format!("({:.2},{:.2})", p.x, p.y)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>()))))
}

/// ♾️ [`FaceClassification`] driven to its verdict.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn classify_face_against_solid(body: &Body, face: FaceId, other: SolidId, tol: f64) -> Result<PointClassification, KernelError> {
    let mut classification = FaceClassification::new(face, other, tol);
    loop {
        if let Some(verdict) = classification.advance(body) {
            return verdict;
        }
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn keep_face(op: BooleanOp, from_a: bool, class: PointClassification) -> bool {
    match op {
        BooleanOp::Unite => matches!(class, PointClassification::Outside | PointClassification::OnBoundary),
        BooleanOp::Intersect => matches!(class, PointClassification::Inside | PointClassification::OnBoundary),
        BooleanOp::Cut => {
            if from_a {
                matches!(class, PointClassification::Outside | PointClassification::OnBoundary)
            } else {
                matches!(class, PointClassification::Inside)
            }
        }
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn flip_face(body: &mut Body, face: FaceId) {
    if let Some(f) = body.faces.get_mut(face) {
        f.flipped = !f.flipped;
    }
}
// #endregion 🔖️Classify

// #region 🔖️Coincident
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// ↔️ Selects the surviving operand boundary for a coincident face pair.
pub fn keep_coincident_boundary(op: BooleanOp, aligned: bool) -> bool {
    match op { BooleanOp::Unite | BooleanOp::Intersect => aligned, BooleanOp::Cut => !aligned }
}

/// 🧭️ Compares outward normals at the same boundary point on both analytic surfaces.
fn coincident_face_alignment(body: &Body, fa: FaceId, fb: FaceId, tol: f64) -> Option<bool> {
    let a = body.faces.get(fa)?;
    let b = body.faces.get(fb)?;
    let sa = body.surfaces.get(a.surface)?;
    let sb = body.surfaces.get(b.surface)?;
    body.face_coedges(fa).into_iter().find_map(|coedge| {
        let edge = body.edges.get(body.coedges.get(coedge)?.edge)?;
        let point = body.curves3.get(edge.curve)?.eval((edge.range.0 + edge.range.1) * 0.5);
        let ua = closest_uv(sa, sa.domain(), point, tol);
        let ub = closest_uv(sb, sb.domain(), point, tol);
        let na = sa.normal(ua.u, ua.v)? * if a.flipped { -1.0 } else { 1.0 };
        let nb = sb.normal(ub.u, ub.v)? * if b.flipped { -1.0 } else { 1.0 };
        Some(na.dot(nb) > 0.0)
    })
}

/// 🧷️ `Some(aligned)` when `fa` and `fb` bound the same region of the same surface.
fn coincident_pair(body: &Body, fa: FaceId, fb: FaceId, tol: f64) -> Option<bool> {
    let face_a = body.faces.get(fa)?;
    let face_b = body.faces.get(fb)?;
    let (outer_a, outer_b) = (face_a.outer?, face_b.outer?);
    let (sa, sb) = (body.surfaces.get(face_a.surface)?, body.surfaces.get(face_b.surface)?);
    if surfaces_equal(sa, sb, tol) && loops_coincide(body, outer_a, outer_b, tol) {
        coincident_face_alignment(body, fa, fb, tol)
    } else {
        None
    }
}

/// 🧮️ The coincidence search between two face lists, one (a, b) pair per unit.
pub struct PairCursor {
    faces_a: Vec<FaceId>,
    faces_b: Vec<FaceId>,
    next: usize,
    found: Vec<(FaceId, FaceId, bool)>,
}

impl PairCursor {
    /// 🎟️ Plans the search of `faces_a` against `faces_b`.
    pub fn new(faces_a: Vec<FaceId>, faces_b: Vec<FaceId>) -> Self {
        Self { faces_a, faces_b, next: 0, found: Vec::new() }
    }

    /// ⏱️ One (fa, fb) test. `Some`: every coincident pair with its alignment, in (a, b) order.
    pub fn advance(&mut self, body: &Body, tol: f64) -> Option<Vec<(FaceId, FaceId, bool)>> {
        let total = self.faces_a.len() * self.faces_b.len();
        if self.next < total {
            let (fa, fb) = (self.faces_a[self.next / self.faces_b.len()], self.faces_b[self.next % self.faces_b.len()]);
            if let Some(aligned) = coincident_pair(body, fa, fb, tol) {
                self.found.push((fa, fb, aligned));
            }
            self.next += 1;
        }
        (self.next >= total).then(|| std::mem::take(&mut self.found))
    }

    /// 📈 Pairs tested and pairs in all.
    pub fn progress(&self) -> (usize, usize) {
        (self.next, self.faces_a.len() * self.faces_b.len())
    }

    /// 🪜️ Releases at most one buffer and returns `true` once a call finds none left.
    pub fn close(&mut self) -> bool {
        !(self.faces_a.release() || self.faces_b.release() || self.found.release())
    }
}

/// ♾️ [`PairCursor`] driven over every pair.
pub fn find_coincident_face_pairs(body: &Body, faces_a: &[FaceId], faces_b: &[FaceId], tol: f64) -> Vec<(FaceId, FaceId, bool)> {
    let mut cursor = PairCursor::new(faces_a.to_vec(), faces_b.to_vec());
    loop {
        if let Some(found) = cursor.advance(body, tol) {
            return found;
        }
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn surfaces_equal(sa: &Surface, sb: &Surface, tol: f64) -> bool {
    match (sa, sb) {
        (Surface::Plane { frame: fa }, Surface::Plane { frame: fb }) => fa.z.dot(fb.z).abs() > 1.0 - 1e-9 && (fa.origin - fb.origin).dot(fa.z).abs() < tol,
        (Surface::Cylinder { frame: fa, radius: ra }, Surface::Cylinder { frame: fb, radius: rb }) => (ra - rb).abs() < tol && fa.z.cross(fb.z).norm() < 1e-9 && (fa.origin - fb.origin).cross(fa.z).norm() < tol,
        (Surface::Sphere { frame: fa, radius: ra }, Surface::Sphere { frame: fb, radius: rb }) => (ra - rb).abs() < tol && (fa.origin - fb.origin).norm() < tol,
        _ => false,
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn loop_positions(body: &Body, loop_id: LoopId) -> Vec<Pnt3> {
    body.loop_coedges(loop_id)
        .into_iter()
        .filter_map(|c| {
            let (start, _) = body.coedge_endpoints(c)?;
            let edge = body.edges.get(body.coedges.get(c)?.edge)?;
            let middle = body.curves3.get(edge.curve)?.eval(0.5 * (edge.range.0 + edge.range.1));
            Some([body.vertices.get(start)?.position, middle])
        })
        .flatten()
        .collect()
}

/// ↔️ Whether two outer loops bound the same region: every start vertex and every edge midpoint of one lies on the other, both ways, so two pieces that merely share their corner points (a lens and the crescent beside it) are told apart by their differing edges.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn loops_coincide(body: &Body, la: LoopId, lb: LoopId, tol: f64) -> bool {
    let pa = loop_positions(body, la);
    let pb = loop_positions(body, lb);
    if pa.is_empty() || pa.len() != pb.len() {
        return false;
    }
    pa.iter().all(|p| pb.iter().any(|q| p.distance(*q) <= tol)) && pb.iter().all(|q| pa.iter().any(|p| p.distance(*q) <= tol))
}
// #endregion 🔖️Coincident
// #endregion 🔖️ExactImprintEngine

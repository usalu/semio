//! 🌀 Exact revolve: per-edge classification against the rotation axis (line ∥axis → `Cylinder`,
//! line ⟂axis → planar annulus, line meeting the axis → `Cone`, line on the axis → no face; circle
//! in a plane containing the axis → `Torus`, `Sphere` when centred on it), a full-2π seam construction (mirrors `🧱️primitives::make_cylinder`'s
//! own single-seam pattern, generalized to N profile edges) and a partial-angle two-cap
//! construction (structurally the rotate-instead-of-translate mirror of `🧮️sweep-machinery::build_prism`,
//! with the profile edge itself playing the "rail" role and new rotation-arc edges playing the
//! "cap boundary" role). `Surface::Cylinder`/`Cone`/`Torus`/`Sphere` are angle-linear in `u`, so a
//! straight-line pcurve there is exact; `Surface::Plane` is Cartesian, so the annulus case's
//! rotation-arc pcurve is instead a genuine (angle-linear, exact) `Curve2::Circle` — see
//! `📓️w2c-sweeps.md` §revolve.
//!
//! Mounted as a submodule of `➡️sweep` in ticket 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME wave
//! W2-C via `#[path]` from `➡️sweep/🦀️.rs`.
use std::f64::consts::{PI, TAU};

use semio_framework_3d_brep_construction::euler::make_edge;
use semio_framework_3d_brep_construction::staged::{drive_solid, Plan, Rung, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_construction::transform::transform_face;
use semio_framework_3d_brep_representation::arena::{CoedgeId, Curve2Id, EdgeId, FaceId, SolidId, SurfaceId, VertexId};
use semio_framework_3d_brep_curve::{Curve2, Curve3};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::{Affine3, Frame3};
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};

use super::sweep_machinery::{build_face, finish_solid, LoopSpec};

const ON_AXIS_TOL: f64 = 1e-7;
const PLANE_TOL: f64 = 1e-6;

/// 🌀 How one profile edge's parameter maps onto its swept surface: an `AngleLinear` surface has `u` = turn angle
/// (negated when `mirror`) and `v = v0 + slope · t`; a `PlanarAnnulus` traces `base + dir · t` in the plane's own
/// coordinates and turns about their origin.
enum RevSurface {
    AngleLinear { surface: Surface, v0: f64, slope: f64, mirror: bool },
    PlanarAnnulus { surface: Surface, base: (f64, f64), dir: (f64, f64) },
}

/// 🌀 The four parameter curves of one lateral face: start seam, rail at the edge's near end, end seam, rail at its far end.
type LateralPcurves = [(Curve2Id, (f64, f64)); 4];

/// 🌀 Perpendicular distance from `p` to the infinite line `(origin, axis)` (`axis` unit).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dist_to_axis(p: Pnt3, origin: Pnt3, axis: Vec3) -> f64 {
    let v = p - origin;
    (v - axis * v.dot(axis)).norm()
}

/// 🌀 The curve, range and sense of one profile coedge.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn profile_edge(body: &Body, coedge: CoedgeId) -> Result<(&Curve3, (f64, f64), bool), KernelError> {
    let missing = || KernelError::MissingEntity("revolve: profile edge".into());
    let coedge = body.coedges.get(coedge).ok_or_else(missing)?;
    let edge = body.edges.get(coedge.edge).ok_or_else(missing)?;
    Ok((body.curves3.get(edge.curve).ok_or_else(missing)?, edge.range, coedge.forward))
}

/// 🌀 Points along an edge in parameter order, including the extrema of a circular arc along `toward`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn edge_points(curve: &Curve3, range: (f64, f64), toward: Vec3) -> Vec<Pnt3> {
    let (t0, t1) = range;
    if matches!(curve, Curve3::Line { .. }) {
        return vec![curve.eval(t0), curve.eval(t1)];
    }
    let mut params: Vec<f64> = (0..=32).map(|step| t0 + (t1 - t0) * f64::from(step) / 32.0).collect();
    if let Curve3::Circle { frame, .. } = curve {
        let peak = frame.y.dot(toward).atan2(frame.x.dot(toward));
        for turn in [peak, peak + PI] {
            let at = turn + TAU * ((t0.min(t1) - turn) / TAU).ceil();
            if at <= t0.max(t1) {
                params.push(at);
            }
        }
    }
    params.sort_by(f64::total_cmp);
    if t0 > t1 {
        params.reverse();
    }
    params.into_iter().map(|t| curve.eval(t)).collect()
}

/// 🌀 The exact surface one profile edge sweeps about the axis, `None` for an edge lying on it. `radial` is the unit
/// direction from the axis towards the side of the profile plane the profile lies on.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn classify(curve: &Curve3, range: (f64, f64), origin: Pnt3, axis: Vec3, radial: Vec3) -> Result<Option<RevSurface>, KernelError> {
    match curve {
        Curve3::Line { origin: lo, dir } => {
            if dist_to_axis(curve.eval(range.0), origin, axis) < ON_AXIS_TOL && dist_to_axis(curve.eval(range.1), origin, axis) < ON_AXIS_TOL {
                return Ok(None);
            }
            let (lo, dir) = (*lo, *dir);
            let dir_n = dir.normalized().ok_or_else(|| KernelError::InvalidInput("revolve: degenerate profile edge".into()))?;
            let foot = origin + axis * (lo - origin).dot(axis);
            if dir_n.cross(axis).norm() < 1e-9 {
                let frame = Frame3 { origin: foot, x: radial, y: axis.cross(radial), z: axis };
                let radius = (lo - origin).dot(radial);
                return Ok(Some(RevSurface::AngleLinear { surface: Surface::Cylinder { frame, radius }, v0: 0.0, slope: dir.dot(axis), mirror: false }));
            }
            if dir_n.dot(axis).abs() < 1e-9 {
                let frame = Frame3::from_normal(foot, axis).ok_or_else(|| KernelError::InvalidInput("revolve: degenerate axis".into()))?;
                let base = ((lo - foot).dot(frame.x), (lo - foot).dot(frame.y));
                let along = (dir.dot(frame.x), dir.dot(frame.y));
                return Ok(Some(RevSurface::PlanarAnnulus { surface: Surface::Plane { frame }, base, dir: along }));
            }
            let slant = dir_n.dot(axis);
            let from_origin = lo - origin;
            let apex = origin + axis * ((axis.dot(from_origin) - slant * dir_n.dot(from_origin)) / (1.0 - slant * slant));
            let middle = curve.eval(0.5 * (range.0 + range.1));
            let side = (middle - apex).dot(axis);
            let toward = if side >= 0.0 { axis } else { -axis };
            let half_angle = dist_to_axis(middle, apex, axis).atan2(side.abs());
            let frame = Frame3 { origin: apex, x: radial, y: toward.cross(radial), z: toward };
            Ok(Some(RevSurface::AngleLinear { surface: Surface::Cone { frame, half_angle }, v0: (lo - apex).dot(toward), slope: dir.dot(toward), mirror: side < 0.0 }))
        }
        Curve3::Circle { frame, radius } => {
            let radius = *radius;
            let offset = frame.origin - origin;
            let major = offset.dot(radial);
            let center = origin + axis * offset.dot(axis);
            let phase = frame.x.dot(axis).atan2(frame.x.dot(radial));
            let sense = if frame.y.dot(axis * phase.cos() - radial * phase.sin()) < 0.0 { -1.0 } else { 1.0 };
            let middle = phase + sense * 0.5 * (range.0 + range.1);
            let v0 = phase - TAU * (middle / TAU).round();
            let turned = Frame3 { origin: center, x: radial, y: axis.cross(radial), z: axis };
            let surface = if major.abs() <= ON_AXIS_TOL {
                Surface::Sphere { frame: turned, radius }
            } else if major <= radius + ON_AXIS_TOL {
                return Err(KernelError::Operation("revolve: the axis passes through the circle of a profile arc".into()));
            } else {
                Surface::Torus { frame: turned, major_radius: major, minor_radius: radius }
            };
            Ok(Some(RevSurface::AngleLinear { surface, v0, slope: sense, mirror: false }))
        }
        Curve3::Ellipse { .. } => Err(KernelError::Operation("revolve: elliptical profile edges are not yet supported".into())),
        Curve3::Nurbs { .. } => Err(KernelError::Operation("revolve: free-form (NURBS) profile edges are not yet supported (exact rational surface-of-revolution construction not implemented in this pass — see 📓️w2c-sweeps.md)".into())),
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn axis_orbit_edge(body: &mut Body, axis_origin: Pnt3, axis: Vec3, position: Pnt3, angle: f64, (va, vb): (VertexId, VertexId), rec: &mut OpRecorder) -> EdgeId {
    let foot = axis_origin + axis * (position - axis_origin).dot(axis);
    let radial = position - foot;
    let r = radial.norm();
    if r < ON_AXIS_TOL {
        let c = body.curves3.insert(Curve3::Line { origin: position, dir: Vec3::ZERO });
        make_edge(body, c, (0.0, angle), va, vb, Tol::DEFAULT, rec)
    } else {
        let frame = Frame3 { origin: foot, x: radial.normalized().unwrap(), y: axis.cross(radial.normalized().unwrap()), z: axis };
        let c = body.curves3.insert(Curve3::Circle { frame, radius: r });
        make_edge(body, c, (0.0, angle), va, vb, Tol::DEFAULT, rec)
    }
}

/// 🌀 Builds one lateral face's surface and its parameter curves; `(near, far)` are the edge parameters at the
/// profile coedge's start and end.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn lateral_pcurves(body: &mut Body, rev: RevSurface, range: (f64, f64), (near, far): (f64, f64), angle: f64) -> (SurfaceId, LateralPcurves) {
    match rev {
        RevSurface::AngleLinear { surface, v0, slope, mirror } => {
            let surface = body.surfaces.insert(surface);
            let sense = if mirror { -1.0 } else { 1.0 };
            let mut line = |u: f64, v: f64, du: f64, dv: f64| body.curves2.insert(Curve2::Line { origin: Pnt2::new(u, v), dir: Vec2::new(du, dv) });
            let start = line(0.0, v0, 0.0, slope);
            let near_rail = line(0.0, v0 + slope * near, sense, 0.0);
            let end = line(sense * angle, v0, 0.0, slope);
            let far_rail = line(0.0, v0 + slope * far, sense, 0.0);
            (surface, [(start, range), (near_rail, (0.0, angle)), (end, range), (far_rail, (0.0, angle))])
        }
        RevSurface::PlanarAnnulus { surface, base, dir } => {
            let surface = body.surfaces.insert(surface);
            let turn = |(x, y): (f64, f64)| (x * angle.cos() - y * angle.sin(), x * angle.sin() + y * angle.cos());
            let mut line = |(x, y): (f64, f64), (dx, dy): (f64, f64)| body.curves2.insert(Curve2::Line { origin: Pnt2::new(x, y), dir: Vec2::new(dx, dy) });
            let start = line(base, dir);
            let end = line(turn(base), turn(dir));
            let mut rail = |t: f64| {
                let (x, y) = (base.0 + dir.0 * t, base.1 + dir.1 * t);
                let from = y.atan2(x);
                (body.curves2.insert(Curve2::Circle { center: Pnt2::new(0.0, 0.0), radius: x.hypot(y) }), (from, from + angle))
            };
            let near_rail = rail(near);
            let far_rail = rail(far);
            (surface, [(start, range), near_rail, (end, range), far_rail])
        }
    }
}

/// 🌀 Resumable revolve of a planar profile lying in a plane through the axis, on one side of it. A partial angle
/// builds two planar caps — the profile and its turned copy, sharing the edges and vertices that lie on the axis —
/// plus one lateral face per profile edge off the axis, bounded by two rotation-arc "rails" (one per profile vertex,
/// shared between adjacent lateral faces): one setup unit, one unit per profile edge, one closing unit. A full turn
/// has no caps — one rotation-orbit circle (or degenerate on-axis edge) per profile vertex, and a copy of each
/// profile edge used twice as its own lateral face's seam (`u=0` and `u=2π`), the N-edge generalization of
/// `🧱️primitives::make_cylinder`'s single-seam pattern.
pub struct RevolveJob {
    profile: FaceId,
    axis_origin: Pnt3,
    axis: Vec3,
    angle: f64,
    full: bool,
    radial: Vec3,
    cap_flipped: bool,
    end_face: Option<FaceId>,
    items: Vec<(CoedgeId, Option<CoedgeId>, Vec3)>,
    rail_cache: Vec<(VertexId, EdgeId)>,
    laterals: Vec<FaceId>,
    plan: Plan,
}

impl RevolveJob {
    /// 🌀 Plans a revolve of `face` about `(axis_origin, axis_direction)` by `angle` radians
    /// (`|angle| ≥ 2π` clamps to a full closed revolve; a negative angle turns the other way). Refused before anything
    /// changes: a non-planar profile, an axis outside its plane, a profile on both sides of the axis, an arc whose
    /// circle the axis cuts, elliptical and free-form edges.
    pub fn new(body: &Body, face: FaceId, axis_origin: Pnt3, axis_direction: Vec3, angle: f64) -> Result<Self, KernelError> {
        let direction = axis_direction.normalized().ok_or_else(|| KernelError::InvalidInput("revolve axis is zero-length".into()))?;
        if !angle.is_finite() || angle.abs() <= 1e-12 {
            return Err(KernelError::InvalidInput("revolve angle must be non-zero".into()));
        }
        let axis = if angle < 0.0 { -direction } else { direction };
        let full = angle.abs() >= TAU - 1e-9;
        let angle = if full { TAU } else { angle.abs() };
        let profile = body.faces.get(face).ok_or_else(|| KernelError::MissingEntity(format!("face {face:?}")))?;
        let Some(Surface::Plane { frame }) = body.surfaces.get(profile.surface) else {
            return Err(KernelError::InvalidInput("revolve profile face must be planar".into()));
        };
        let normal = frame.x.cross(frame.y);
        if normal.dot(axis).abs() > PLANE_TOL || (axis_origin - frame.origin).dot(normal).abs() > PLANE_TOL {
            return Err(KernelError::InvalidInput("revolve: the axis does not lie in the profile plane".into()));
        }
        let across = normal.cross(axis).normalized().ok_or_else(|| KernelError::InvalidInput("revolve: the axis is normal to the profile plane".into()))?;
        let (mut low, mut high) = (0.0_f64, 0.0_f64);
        let mut items = Vec::new();
        for (index, loop_id) in body.face_loops(face).into_iter().enumerate() {
            let coedges = body.loop_coedges(loop_id);
            let mut outline = Vec::new();
            for &coedge in &coedges {
                let (curve, range, forward) = profile_edge(body, coedge)?;
                let mut run = edge_points(curve, range, across);
                for point in &run {
                    let side = (*point - axis_origin).dot(across);
                    low = low.min(side);
                    high = high.max(side);
                }
                if !forward {
                    run.reverse();
                }
                run.pop();
                outline.extend(run);
            }
            let area: f64 = outline.iter().zip(outline.iter().cycle().skip(1)).map(|(a, b)| {
                let (a, b) = (frame.to_local(*a), frame.to_local(*b));
                a.x * b.y - b.x * a.y
            }).sum();
            let turn = if (area < 0.0) != (index > 0) { -normal } else { normal };
            items.extend(coedges.into_iter().map(|coedge| (coedge, None, turn)));
        }
        if low < -ON_AXIS_TOL && high > ON_AXIS_TOL {
            return Err(KernelError::InvalidInput("revolve: the profile crosses the axis".into()));
        }
        let radial = if high > ON_AXIS_TOL { across } else { -across };
        for &(coedge, _, _) in &items {
            let (curve, range, _) = profile_edge(body, coedge)?;
            classify(curve, range, axis_origin, axis, radial)?;
        }
        let cap_flipped = normal.dot(axis.cross(radial)) > 0.0;
        let plan = Plan::new(&[("setup", usize::from(!full)), ("laterals", items.len()), ("close", 1)]);
        Ok(Self { profile: face, axis_origin, axis, angle, full, radial, cap_flipped, end_face: None, items, rail_cache: Vec::new(), laterals: Vec::new(), plan })
    }

    fn on_axis(&self, point: Pnt3) -> bool {
        dist_to_axis(point, self.axis_origin, self.axis) < ON_AXIS_TOL
    }

    /// 🌀 Turns the start cap away from the sweep, copies it to the end angle facing along it, joins the two caps where
    /// they lie on the axis and pairs every start coedge with its twin.
    fn setup_partial(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<(), KernelError> {
        let missing = || KernelError::Operation("revolve: internal cap entity is missing".into());
        let start_face = body.faces.get_mut(self.profile).ok_or_else(missing)?;
        if start_face.flipped != self.cap_flipped {
            start_face.flipped = self.cap_flipped;
            let label = start_face.label;
            rec.record_modified(label);
        }
        let map = Affine3::rotation_about(self.axis_origin, self.axis, self.angle);
        let end_face = transform_face(body, self.profile, &map, rec)?;
        body.faces.get_mut(end_face).ok_or_else(missing)?.flipped = !self.cap_flipped;
        let twins: Vec<CoedgeId> = body.face_loops(end_face).into_iter().flat_map(|lp| body.loop_coedges(lp)).collect();
        if twins.len() != self.items.len() {
            return Err(KernelError::Operation("revolve: internal loop-count mismatch after transform_face".into()));
        }
        let mut merged: Vec<(VertexId, VertexId)> = Vec::new();
        for (item, &twin) in self.items.iter().zip(&twins) {
            let (from, to) = body.coedge_endpoints(item.0).ok_or_else(missing)?;
            let (copy_from, copy_to) = body.coedge_endpoints(twin).ok_or_else(missing)?;
            for (kept, copy) in [(from, copy_from), (to, copy_to)] {
                let position = body.vertices.get(kept).ok_or_else(missing)?.position;
                if self.on_axis(position) && !merged.iter().any(|(seen, _)| *seen == copy) {
                    merged.push((copy, kept));
                }
            }
        }
        for (item, &twin) in self.items.iter_mut().zip(&twins) {
            let (curve, range, _) = profile_edge(body, item.0)?;
            let shared = matches!(curve, Curve3::Line { .. }) && [range.0, range.1].iter().all(|&t| dist_to_axis(curve.eval(t), self.axis_origin, self.axis) < ON_AXIS_TOL);
            let kept = body.coedges.get(item.0).ok_or_else(missing)?.edge;
            let copy = body.coedges.get(twin).ok_or_else(missing)?.edge;
            if shared {
                body.coedges.get_mut(twin).ok_or_else(missing)?.edge = kept;
                if let Some(edge) = body.edges.remove(copy) {
                    rec.record_deleted(edge.label);
                }
            } else {
                let edge = body.edges.get_mut(copy).ok_or_else(missing)?;
                for (from, to) in &merged {
                    if edge.v0 == *from {
                        edge.v0 = *to;
                    }
                    if edge.v1 == *from {
                        edge.v1 = *to;
                    }
                }
            }
            item.1 = Some(twin);
        }
        for (copy, _) in merged {
            if let Some(vertex) = body.vertices.remove(copy) {
                rec.record_deleted(vertex.label);
            }
        }
        self.end_face = Some(end_face);
        Ok(())
    }

    /// 🌀 The orbit of the profile vertex `from` to its end position `to`, built once.
    fn rail(&mut self, body: &mut Body, (from, to): (VertexId, VertexId), rec: &mut OpRecorder) -> Result<EdgeId, KernelError> {
        if let Some(&(_, edge)) = self.rail_cache.iter().find(|(vertex, _)| *vertex == from) {
            return Ok(edge);
        }
        let position = body.vertices.get(from).ok_or_else(|| KernelError::MissingEntity("revolve: profile vertex".into()))?.position;
        let edge = axis_orbit_edge(body, self.axis_origin, self.axis, position, self.angle, (from, to), rec);
        self.rail_cache.push((from, edge));
        Ok(edge)
    }

    /// 🌀 The lateral face of one profile coedge: `turn` is the normal about which its loop keeps the material on the
    /// left. The face normal points away from the material, and its loop uses the profile edge against the start cap.
    fn lateral(&mut self, body: &mut Body, rec: &mut OpRecorder, (start, end, turn): (CoedgeId, Option<CoedgeId>, Vec3)) -> Result<(), KernelError> {
        let missing = || KernelError::Operation("revolve: internal profile entity is missing".into());
        let (curve, range, forward) = {
            let (curve, range, forward) = profile_edge(body, start)?;
            (curve.clone(), range, forward)
        };
        let Some(rev) = classify(&curve, range, self.axis_origin, self.axis, self.radial)? else {
            return Ok(());
        };
        let edge_id = body.coedges.get(start).ok_or_else(missing)?.edge;
        let (from, to) = body.coedge_endpoints(start).ok_or_else(missing)?;
        let (end_from, end_to) = match end {
            Some(end) => body.coedge_endpoints(end).ok_or_else(missing)?,
            None => (from, to),
        };
        let middle = 0.5 * (range.0 + range.1);
        let annulus = matches!(&rev, RevSurface::PlanarAnnulus { .. });
        let normal = match &rev {
            RevSurface::AngleLinear { surface, v0, slope, .. } => surface.normal(0.0, v0 + slope * middle),
            RevSurface::PlanarAnnulus { .. } => Some(self.axis),
        };
        let normal = normal.ok_or_else(|| KernelError::Operation("revolve: degenerate lateral surface".into()))?;
        let tangent = curve.tangent(middle).ok_or_else(|| KernelError::InvalidInput("revolve: degenerate profile edge".into()))?;
        let travel = if forward { tangent } else { -tangent };
        let flipped = normal.dot(travel.cross(turn)) < 0.0;
        let ends = if forward { (range.0, range.1) } else { (range.1, range.0) };
        let (surface, [start_pc, near_pc, end_pc, far_pc]) = lateral_pcurves(body, rev, range, ends, self.angle);
        if self.full && annulus {
            let mut rims = Vec::with_capacity(2);
            for (vertex, pcurve) in [(from, near_pc), (to, far_pc)] {
                let position = body.vertices.get(vertex).ok_or_else(missing)?.position;
                let radius = dist_to_axis(position, self.axis_origin, self.axis);
                if radius >= ON_AXIS_TOL {
                    rims.push((radius, self.rail(body, (vertex, vertex), rec)?, pcurve));
                }
            }
            rims.sort_by(|a, b| b.0.total_cmp(&a.0));
            let loops: Vec<LoopSpec> = rims.into_iter().enumerate().map(|(index, (_, rail, pcurve))| LoopSpec { members: vec![(rail, index == 0)], pcurves: vec![pcurve] }).collect();
            self.laterals.push(build_face(body, surface, &loops, flipped, Tol::DEFAULT, rec));
            return Ok(());
        }
        let near_rail = self.rail(body, (from, end_from), rec)?;
        let far_rail = self.rail(body, (to, end_to), rec)?;
        let (seam, end_seam) = match end {
            Some(end) => (edge_id, body.coedges.get(end).ok_or_else(missing)?.edge),
            None => {
                let original = body.edges.get(edge_id).ok_or_else(missing)?.clone();
                let copy = make_edge(body, original.curve, original.range, original.v0, original.v1, original.tol, rec);
                (copy, copy)
            }
        };
        let lead = !(forward ^ self.cap_flipped ^ flipped);
        let (members, pcurves) = if lead != forward {
            (vec![(seam, lead), (near_rail, true), (end_seam, !lead), (far_rail, false)], vec![start_pc, near_pc, end_pc, far_pc])
        } else {
            (vec![(seam, lead), (far_rail, true), (end_seam, !lead), (near_rail, false)], vec![start_pc, far_pc, end_pc, near_pc])
        };
        self.laterals.push(build_face(body, surface, &[LoopSpec { members, pcurves }], flipped, Tol::DEFAULT, rec));
        Ok(())
    }
}

impl StagedOperation for RevolveJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(self.items.release() || self.rail_cache.release() || self.laterals.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("revolve job already finished".into()))?;
        match unit.phase {
            0 => self.setup_partial(body, rec)?,
            1 => {
                let item = self.items[unit.index];
                self.lateral(body, rec, item)?;
            }
            _ => {
                if self.full {
                    let profile_label = body.faces.get(self.profile).unwrap().label;
                    rec.record_deleted(profile_label);
                    return Ok(StageStep::Done(StageOutput::Solid(finish_solid(body, std::mem::take(&mut self.laterals), rec))));
                }
                let mut faces = vec![self.profile, self.end_face.expect("end cap built in setup")];
                faces.extend(std::mem::take(&mut self.laterals));
                return Ok(StageStep::Done(StageOutput::Solid(finish_solid(body, faces, rec))));
            }
        }
        Ok(StageStep::Working)
    }
}

/// 🌀 Revolves `face` about `(axis_origin, axis_direction)` by `angle` (radians; `|angle| ≥ 2π`
/// clamps to a full closed revolve) — [`RevolveJob`] driven to completion.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn revolve_face(body: &mut Body, face: FaceId, axis_origin: Pnt3, axis_direction: Vec3, angle: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut RevolveJob::new(body, face, axis_origin, axis_direction, angle)?, body, rec)
}

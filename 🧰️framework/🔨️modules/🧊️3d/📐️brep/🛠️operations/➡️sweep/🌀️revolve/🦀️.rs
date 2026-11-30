//! 🌀 Exact revolve: per-edge classification against the rotation axis (line ∥axis → `Cylinder`,
//! line ⟂axis → planar annulus, line crossing the axis → `Cone`; circle whose plane contains the
//! axis → `Torus`/`Sphere`), a full-2π seam construction (mirrors `🧱️primitives::make_cylinder`'s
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
/// 🌀 Lateral surface, four parameter curves with ranges, and orientation.
pub type LateralSurfaceCurves = (semio_framework_3d_brep_representation::arena::SurfaceId, [(semio_framework_3d_brep_representation::arena::Curve2Id, (f64, f64)); 4], bool);

use std::collections::HashMap;
use std::f64::consts::TAU;

use semio_framework_3d_brep_construction::euler::make_edge;
use semio_framework_3d_brep_construction::staged::{drive_solid, Plan, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_construction::transform::transform_face;
use semio_framework_3d_brep_representation::arena::{CoedgeId, EdgeId, FaceId, SolidId, VertexId};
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

/// 🌀 One profile-edge's exact lateral surface for a rotation about `(origin, axis)`.
/// `AngleLinear`: `u` = rotation angle (angle-linear by construction — `Cylinder`/`Cone`/`Torus`/
/// `Sphere`), `v_at(t)` gives the other coordinate. `PlanarAnnulus`: `Surface::Plane` whose (u,v)
/// are Cartesian in-plane coordinates centred at the axis's foot in this plane; `uv_at(t)` gives
/// the edge's own trace, and the rotation-arc rail is a genuine `Curve2::Circle` of `radius_at(t)`
/// centred at the surface's local origin (angle-linear in UV, exact for any sweep angle).
enum RevSurface {
    AngleLinear { surface: Surface, v_at: Box<dyn Fn(f64) -> f64>, flip: bool, mirror: bool },
    PlanarAnnulus { surface: Surface, uv_at: Box<dyn Fn(f64) -> (f64, f64)>, radius_at: Box<dyn Fn(f64) -> f64>, flip: bool },
}

/// 🌀 Perpendicular distance from `p` to the infinite line `(origin, axis)` (`axis` unit).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dist_to_axis(p: Pnt3, origin: Pnt3, axis: Vec3) -> f64 {
    let v = p - origin;
    (v - axis * v.dot(axis)).norm()
}

/// 🌀 Classifies `curve` against the rotation axis and builds its exact lateral surface. `Ellipse`
/// and any `Nurbs`/off-axis `Circle` are refused (documented gap, see `📓️w2c-sweeps.md`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn classify(curve: &Curve3, origin: Pnt3, axis: Vec3) -> Result<RevSurface, KernelError> {
    match curve {
        Curve3::Line { origin: lo, dir } => {
            let dir_n = dir.normalized().ok_or_else(|| KernelError::InvalidInput("revolve: degenerate profile edge".into()))?;
            let (lo, dir) = (*lo, *dir);
            if dir_n.cross(axis).norm() < 1e-9 {
                let foot = origin + axis * (lo - origin).dot(axis);
                let radial = lo - foot;
                let radius = radial.norm();
                if radius < ON_AXIS_TOL {
                    return Err(KernelError::Operation("revolve: profile edge lies on the axis (degenerate pole edges are not yet supported here)".into()));
                }
                let x_hat = radial.normalized().unwrap();
                let frame = Frame3 { origin: foot, x: x_hat, y: axis.cross(x_hat), z: axis };
                let speed = dir.dot(axis);
                let v0 = (lo - foot).dot(axis);
                let flip = speed < 0.0;
                return Ok(RevSurface::AngleLinear { surface: Surface::Cylinder { frame, radius }, v_at: Box::new(move |t| v0 + speed * t), flip, mirror: false });
            }
            if dir_n.dot(axis).abs() < 1e-9 {
                let foot = origin + axis * (lo - origin).dot(axis);
                let frame = Frame3::from_normal(foot, axis).ok_or_else(|| KernelError::InvalidInput("revolve: degenerate axis".into()))?;
                let ux0 = (lo - foot).dot(frame.x);
                let uy0 = (lo - foot).dot(frame.y);
                let dx = dir.dot(frame.x);
                let dy = dir.dot(frame.y);
                return Ok(RevSurface::PlanarAnnulus { surface: Surface::Plane { frame }, uv_at: Box::new(move |t| (ux0 + dx * t, uy0 + dy * t)), radius_at: Box::new(move |t| ((ux0 + dx * t).powi(2) + (uy0 + dy * t).powi(2)).sqrt()), flip: false });
            }
            let b = dir_n.dot(axis);
            let w0 = lo - origin;
            let d = dir_n.dot(w0);
            let e = axis.dot(w0);
            let denom = 1.0 - b * b;
            let tc = (e - b * d) / denom;
            let apex = origin + axis * tc;
            let sample_radial = dist_to_axis(lo, apex, axis);
            let sample_along = (lo - apex).dot(axis);
            let half_angle = sample_radial.atan2(sample_along.abs());
            let z_toward = if sample_along >= 0.0 { axis } else { -axis };
            let foot0 = origin + axis * (lo - origin).dot(axis);
            let radial0 = lo - foot0;
            let x_hat = radial0.normalized().ok_or_else(|| KernelError::InvalidInput("revolve: profile edge starts on the axis (apex-touching cone edges are not yet supported here)".into()))?;
            let frame = Frame3 { origin: apex, x: x_hat, y: z_toward.cross(x_hat), z: z_toward };
            let v0 = (lo - apex).dot(z_toward);
            let speed = dir.dot(z_toward);
            Ok(RevSurface::AngleLinear { surface: Surface::Cone { frame, half_angle }, v_at: Box::new(move |t| v0 + speed * t), flip: false, mirror: sample_along < 0.0 })
        }
        Curve3::Circle { frame, radius } => {
            if frame.z.dot(axis).abs() > 1e-6 || (origin - frame.origin).dot(frame.z).abs() > 1e-6 {
                return Err(KernelError::Operation("revolve: circle profile edge's plane does not contain the axis".into()));
            }
            let axis_foot = origin + axis * (frame.origin - origin).dot(axis);
            let major = dist_to_axis(frame.origin, origin, axis);
            if major < ON_AXIS_TOL {
                let x_hat = frame.x.normalized().unwrap_or(Vec3::X);
                return Ok(RevSurface::AngleLinear { surface: Surface::Sphere { frame: Frame3 { origin: axis_foot, x: x_hat, y: axis.cross(x_hat), z: axis }, radius: *radius }, v_at: Box::new(|t| t), flip: false, mirror: false });
            }
            let x_hat = (frame.origin - axis_foot).normalized().unwrap();
            let rframe = Frame3 { origin: axis_foot, x: x_hat, y: axis.cross(x_hat), z: axis };
            Ok(RevSurface::AngleLinear { surface: Surface::Torus { frame: rframe, major_radius: major, minor_radius: *radius }, v_at: Box::new(|t| t), flip: false, mirror: false })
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

/// 🌀 Builds one lateral face's surface + its 4 pcurves for `[start_edge(!f_i), left_rail(true),
/// end_edge(f_i), right_rail(false)]`, dispatching on [`RevSurface`]'s two conventions.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn lateral_pcurves(body: &mut Body, rev: RevSurface, range: (f64, f64), angle: f64, true_circles: bool) -> LateralSurfaceCurves {
    match rev {
        RevSurface::AngleLinear { surface, v_at, flip, mirror } => {
            let surf_id = body.surfaces.insert(surface);
            let (v0, v1) = (v_at(range.0), v_at(range.1));
            let slope = v_at(1.0) - v_at(0.0);
            let origin_v = v_at(0.0);
            let sense = if mirror { -1.0 } else { 1.0 };
            let start_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(0.0, origin_v), dir: Vec2::new(0.0, slope) });
            let end_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(sense * angle, origin_v), dir: Vec2::new(0.0, slope) });
            let left_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(0.0, v0), dir: Vec2::new(sense, 0.0) });
            let right_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(0.0, v1), dir: Vec2::new(sense, 0.0) });
            (surf_id, [(start_pc, range), (left_pc, (0.0, angle)), (end_pc, range), (right_pc, (0.0, angle))], flip)
        }
        RevSurface::PlanarAnnulus { surface, uv_at, radius_at, flip } => {
            let surf_id = body.surfaces.insert(surface);
            let (u0, v0) = uv_at(range.0);
            let (u1, v1) = uv_at(range.1);
            let (su0, sv0) = uv_at(0.0);
            let (su1, sv1) = uv_at(1.0);
            let start_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(su0, sv0), dir: Vec2::new(su1 - su0, sv1 - sv0) });
            let end_map = |u: f64, v: f64, a: f64| {
                let r = (u * u + v * v).sqrt();
                let base = v.atan2(u);
                (r * (base + a).cos(), r * (base + a).sin())
            };
            let (seu0, sev0) = end_map(su0, sv0, angle);
            let (seu1, sev1) = end_map(su1, sv1, angle);
            let end_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(seu0, sev0), dir: Vec2::new(seu1 - seu0, sev1 - sev0) });
            let left_pc = body.curves2.insert(Curve2::Circle { center: Pnt2::new(0.0, 0.0), radius: radius_at(range.0) });
            let right_pc = body.curves2.insert(Curve2::Circle { center: Pnt2::new(0.0, 0.0), radius: radius_at(range.1) });
            let base0 = v0.atan2(u0);
            let base1 = v1.atan2(u1);
            let (left_range, right_range) = if true_circles { ((base0, base0 + angle), (base1, base1 + angle)) } else { ((base0 + angle, base0), (base1 + angle, base1)) };
            (surf_id, [(start_pc, range), (left_pc, left_range), (end_pc, range), (right_pc, right_range)], flip)
        }
    }
}

/// 🌀 Resumable revolve. A partial angle (`|angle| < 2π - ε`) builds two planar caps — the profile
/// at the start and end angle, built exactly like `🧮️sweep-machinery::PrismBuilder`'s bottom/top — plus one
/// lateral face per profile edge, bounded by two new rotation-arc "rails" (one per profile vertex,
/// shared between adjacent lateral faces) instead of straight lines: one setup unit, one unit per
/// lateral, one closing unit. A full 2π revolve has no caps — one rotation-orbit circle (or
/// degenerate on-axis edge) per profile vertex, shared by its two adjacent lateral faces, and each
/// profile edge reused TWICE as its own lateral face's seam (`u=0` forward, `u=2π` reverse), the
/// direct N-edge generalization of `🧱️primitives::make_cylinder`'s own single-seam pattern — so it
/// is one unit per lateral and one closing unit.
pub struct RevolveJob {
    profile: FaceId,
    axis_origin: Pnt3,
    axis: Vec3,
    angle: f64,
    full: bool,
    end_face: Option<FaceId>,
    items: Vec<(CoedgeId, Option<CoedgeId>)>,
    rail_cache: HashMap<VertexId, EdgeId>,
    laterals: Vec<FaceId>,
    plan: Plan,
}

impl RevolveJob {
    /// 🌀 Plans a revolve of `face` about `(axis_origin, axis_direction)` by `angle` radians
    /// (`|angle| ≥ 2π` clamps to a full closed revolve).
    pub fn new(body: &Body, face: FaceId, axis_origin: Pnt3, axis_direction: Vec3, angle: f64) -> Result<Self, KernelError> {
        let axis = axis_direction.normalized().ok_or_else(|| KernelError::InvalidInput("revolve axis is zero-length".into()))?;
        if !angle.is_finite() || angle.abs() <= 1e-12 {
            return Err(KernelError::InvalidInput("revolve angle must be non-zero".into()));
        }
        let full = angle.abs() >= TAU - 1e-9;
        let profile_data = body.faces.get(face).ok_or_else(|| KernelError::MissingEntity(format!("face {face:?}")))?;
        if !full && !matches!(body.surfaces.get(profile_data.surface), Some(Surface::Plane { .. })) {
            return Err(KernelError::InvalidInput("revolve profile face must be planar".into()));
        }
        let items: Vec<(CoedgeId, Option<CoedgeId>)> = body.face_loops(face).into_iter().flat_map(|lp| body.loop_coedges(lp)).map(|coedge| (coedge, None)).collect();
        let plan = Plan::new(&[("setup", usize::from(!full)), ("laterals", items.len()), ("close", 1)]);
        Ok(Self { profile: face, axis_origin, axis, angle, full, end_face: None, items, rail_cache: HashMap::new(), laterals: Vec::new(), plan })
    }

    /// 🌀 Flips the start cap, copies it to the end angle and pairs every start coedge with its twin.
    fn setup_partial(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<(), KernelError> {
        let map = Affine3::rotation_about(self.axis_origin, self.axis, self.angle);
        let n0 = super::sweep_machinery::planar_outward_normal(body, self.profile)?;
        let start_frame = {
            let f = body.faces.get(self.profile).unwrap();
            match body.surfaces.get(f.surface).unwrap() {
                Surface::Plane { frame } => *frame,
                _ => return Err(KernelError::InvalidInput("revolve profile face must be planar".into())),
            }
        };
        let travel = map.apply_point(start_frame.origin) - start_frame.origin;
        let flip_start = n0.dot(travel) > 0.0;
        let start_label = body.faces.get(self.profile).unwrap().label;
        if flip_start {
            let f = body.faces.get_mut(self.profile).unwrap();
            f.flipped = !f.flipped;
            rec.record_modified(start_label);
        }
        let end_face = transform_face(body, self.profile, &map, rec)?;
        let start_loops = body.face_loops(self.profile);
        let end_loops = body.face_loops(end_face);
        if start_loops.len() != end_loops.len() {
            return Err(KernelError::Operation("revolve: internal loop-count mismatch after transform_face".into()));
        }
        self.items.clear();
        for (&sl, &el) in start_loops.iter().zip(&end_loops) {
            let sce = body.loop_coedges(sl);
            let ece = body.loop_coedges(el);
            self.items.extend((0..sce.len()).map(|k| (sce[k], Some(ece[k]))));
        }
        self.end_face = Some(end_face);
        Ok(())
    }

    /// 🌀 The lateral face of one partial-angle profile coedge.
    fn lateral_partial(&mut self, body: &mut Body, rec: &mut OpRecorder, (start, end): (CoedgeId, CoedgeId)) -> Result<(), KernelError> {
        let (edge_id, f_i) = {
            let c = body.coedges.get(start).unwrap();
            (c.edge, c.forward)
        };
        let (s_v0, s_v1) = body.coedge_endpoints(start).unwrap();
        let (e_v0, e_v1) = body.coedge_endpoints(end).unwrap();
        let curve = body.curves3.get(body.edges.get(edge_id).unwrap().curve).unwrap().clone();
        let range = body.edges.get(edge_id).unwrap().range;
        let rev = classify(&curve, self.axis_origin, self.axis)?;
        let (surf_id, [pc0, pc_left, pc1, pc_right], flip) = lateral_pcurves(body, rev, range, self.angle, false);
        let (axis_origin, axis, angle) = (self.axis_origin, self.axis, self.angle);
        let left_rail = *self.rail_cache.entry(s_v0).or_insert_with(|| {
            let p = body.vertices.get(s_v0).unwrap().position;
            axis_orbit_edge(body, axis_origin, axis, p, angle, (s_v0, e_v0), rec)
        });
        let right_rail = *self.rail_cache.entry(s_v1).or_insert_with(|| {
            let p = body.vertices.get(s_v1).unwrap().position;
            axis_orbit_edge(body, axis_origin, axis, p, angle, (s_v1, e_v1), rec)
        });
        let members = vec![(edge_id, !f_i), (left_rail, true), (edge_id, f_i), (right_rail, false)];
        let pcurves = vec![pc0, pc_left, pc1, pc_right];
        self.laterals.push(build_face(body, surf_id, &[LoopSpec { members, pcurves }], flip, Tol::DEFAULT, rec));
        Ok(())
    }

    /// 🌀 The lateral face of one full-turn profile coedge.
    fn lateral_full(&mut self, body: &mut Body, rec: &mut OpRecorder, coedge: CoedgeId) -> Result<(), KernelError> {
        let edge_id = body.coedges.get(coedge).unwrap().edge;
        let (v0, v1) = (body.edges.get(edge_id).unwrap().v0, body.edges.get(edge_id).unwrap().v1);
        let curve = body.curves3.get(body.edges.get(edge_id).unwrap().curve).unwrap().clone();
        let range = body.edges.get(edge_id).unwrap().range;
        let rev = classify(&curve, self.axis_origin, self.axis)?;
        let is_annulus = matches!(&rev, RevSurface::PlanarAnnulus { .. });
        let outward_annulus = matches!(&rev, RevSurface::PlanarAnnulus { radius_at, .. } if radius_at(range.1) > radius_at(range.0));
        let slope = match &rev {
            RevSurface::AngleLinear { v_at, mirror, .. } => (v_at(range.1) - v_at(range.0)) * if *mirror { -1.0 } else { 1.0 },
            RevSurface::PlanarAnnulus { .. } => 0.0,
        };
        let outward_flip = match &rev {
            RevSurface::AngleLinear { surface, .. } => {
                let (forward, profile) = (body.coedges.get(coedge).unwrap().forward, body.faces.get(self.profile).and_then(|f| body.surfaces.get(f.surface).map(|s| (s.clone(), f.flipped))));
                let middle = 0.5 * (range.0 + range.1);
                let (point, tangent) = (curve.eval(middle), curve.tangent(middle));
                let found = semio_framework_3d_brep_surface::surface_ops::closest_uv(surface, surface.domain(), point, 1e-9);
                match (profile, tangent, surface.normal(found.u, found.v)) {
                    (Some((Surface::Plane { frame }, flipped)), Some(tangent), Some(normal)) => {
                        let travel = tangent * if forward { 1.0 } else { -1.0 };
                        let outward = travel.cross(frame.z * if flipped { -1.0 } else { 1.0 });
                        Some(normal.dot(outward) < 0.0)
                    }
                    _ => None,
                }
            }
            RevSurface::PlanarAnnulus { .. } => None,
        };
        let (surf_id, [pc0, pc_left, pc1, pc_right], speed_flip) = lateral_pcurves(body, rev, range, TAU, true);
        let flip = outward_flip.unwrap_or(speed_flip);
        let reversed = if is_annulus { false } else { slope < 0.0 || (slope == 0.0 && speed_flip) };
        let (axis_origin, axis) = (self.axis_origin, self.axis);
        let c_start = *self.rail_cache.entry(v0).or_insert_with(|| {
            let p = body.vertices.get(v0).unwrap().position;
            axis_orbit_edge(body, axis_origin, axis, p, TAU, (v0, v0), rec)
        });
        let c_end = *self.rail_cache.entry(v1).or_insert_with(|| {
            let p = body.vertices.get(v1).unwrap().position;
            axis_orbit_edge(body, axis_origin, axis, p, TAU, (v1, v1), rec)
        });
        if is_annulus {
            let ((outer, outer_pcurve), (inner, inner_pcurve)) = if outward_annulus { ((c_end, pc_right), (c_start, pc_left)) } else { ((c_start, pc_left), (c_end, pc_right)) };
            let loops = [LoopSpec { members: vec![(outer, true)], pcurves: vec![outer_pcurve] }, LoopSpec { members: vec![(inner, false)], pcurves: vec![inner_pcurve] }];
            self.laterals.push(build_face(body, surf_id, &loops, outward_annulus, Tol::DEFAULT, rec));
            return Ok(());
        }
        let (members, pcurves) = if reversed {
            (vec![(c_end, true), (edge_id, false), (c_start, false), (edge_id, true)], vec![pc_right, (pc1.0, range), pc_left, (pc0.0, range)])
        } else {
            (vec![(c_start, true), (edge_id, true), (c_end, false), (edge_id, false)], vec![pc_left, (pc0.0, range), pc_right, (pc1.0, range)])
        };
        self.laterals.push(build_face(body, surf_id, &[LoopSpec { members, pcurves }], flip, Tol::DEFAULT, rec));
        Ok(())
    }
}

impl StagedOperation for RevolveJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("revolve job already finished".into()))?;
        match unit.phase {
            0 => self.setup_partial(body, rec)?,
            1 => {
                let (start, end) = self.items[unit.index];
                match end {
                    Some(end) => self.lateral_partial(body, rec, (start, end))?,
                    None => self.lateral_full(body, rec, start)?,
                }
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

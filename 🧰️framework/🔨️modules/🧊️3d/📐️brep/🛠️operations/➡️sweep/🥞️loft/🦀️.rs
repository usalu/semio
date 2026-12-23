//! 🥞 Exact loft: converts every profile's corresponding edge to its NURBS form (`to_nurbs`,
//! parameter-preserving — exact, not an approximation, for `Line`/`Nurbs`; degree-elevated to a
//! common degree for other kinds — see `📓️w2c-sweeps.md` §loft for the bounded harmonization
//! this pass implements), then skins each edge-position's control net by fitting one NURBS curve
//! per column (`ParamMethod::Uniform`, so every column shares the identical fitted `v_knots` —
//! `smooth=true` uses `min(3, sections-1)` for C² continuity on ≥4 sections, `smooth=false` uses
//! degree 1, an exact ruled ("ruled ⇒ piecewise-linear ⇒ control points ARE the section points")
//! ⚫ special case of the same fit). First/last profile's own edges are mutated in place to their
//! harmonized NURBS form (parameter-preserving, so their EXISTING pcurves stay valid unchanged)
//! and reused directly as the solid's two caps — the same "reuse, don't rebuild" trick
//! `🧮️sweep-machinery::build_prism` uses for extrude's caps. Interior profiles are fully consumed (deleted).
//! A closed loft ([`loft_ring`]) skins through the sections and back into the first with periodic column fits: the
//! first profile's edges are the seam of every lateral face, there are no caps and every profile face is consumed.
//!
//! Mounted as a submodule of `➡️sweep` in ticket 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME wave
//! W2-C via `#[path]` from `➡️sweep/🦀️.rs`.

use semio_framework_3d_brep_construction::staged::{drive_solid, Plan, Rung, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId, SolidId, VertexId};
use std::collections::HashMap;
use semio_framework_3d_brep_curve::bspline::{elevate_degree, KnotVector};
use semio_framework_3d_brep_curve::curve_ops::{interpolate_curve, ParamMethod};
use semio_framework_3d_brep_curve::{Curve2, Curve3, NurbsCurve3};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2};

use super::sweep_machinery::{build_face, finish_solid, LoopSpec};

/// 🥞 Converts `curve` over `range` to a homogeneous-weight-packed control net (`[x·w,y·w,z·w,w]`
/// per control), elevating to `target_degree` first if its own degree is lower.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn harmonized_nurbs(curve: &Curve3, range: (f64, f64), target_degree: usize) -> NurbsCurve3 {
    let nc = curve.to_nurbs(range);
    if nc.knots.degree >= target_degree {
        return nc;
    }
    let homog: Vec<Vec<f64>> = nc.controls.iter().zip(&nc.weights).map(|(p, &w)| vec![p.x * w, p.y * w, p.z * w, w]).collect();
    let (knots, elevated) = elevate_degree(&nc.knots, &homog, target_degree - nc.knots.degree);
    let controls: Vec<Pnt3> = elevated.iter().map(|c| Pnt3::new(c[0] / c[3], c[1] / c[3], c[2] / c[3])).collect();
    let weights: Vec<f64> = elevated.iter().map(|c| c[3]).collect();
    NurbsCurve3 { knots, controls, weights }
}

/// 🥞 Fits one NURBS curve through `points` (`ParamMethod::Uniform`, so its knot vector depends
/// only on `points.len()` and `degree` — identical across every control-net column of the same
/// edge position, the tensor-product-consistency property the whole skin relies on).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn fit_column(points: &[Pnt3], degree: usize, closed: bool) -> NurbsCurve3 {
    if points.len() == 1 {
        let knots = KnotVector::new(vec![0.0, 0.0, 1.0, 1.0], 1, 2).unwrap();
        return NurbsCurve3 { knots, controls: vec![points[0], points[0]], weights: vec![1.0, 1.0] };
    }
    interpolate_curve(points, degree, ParamMethod::Uniform, None, closed).expect("uniform interpolation of a non-empty column")
}

/// 🥞 Resumable loft: one unit builds the lateral skin of one profile-edge position (the harmonized
/// control net, its column fits and the two rail fits), one closing unit retires the interior
/// profiles, orients the caps and closes the shell. Profiles must have the same loop count and the
/// same edge count per loop.
pub struct LoftJob {
    profiles: Vec<FaceId>,
    degree_v: usize,
    closed: bool,
    loop_sets: Vec<Vec<semio_framework_3d_brep_representation::arena::LoopId>>,
    items: Vec<(usize, usize)>,
    laterals: Vec<FaceId>,
    travel_along_normal: f64,
    rails: HashMap<(VertexId, VertexId), EdgeId>,
    plan: Plan,
}

impl LoftJob {
    /// 🥞 Plans a loft through `profiles`; `smooth` skins with a cubic (C² on ≥4 sections) fit,
    /// otherwise ruled (degree 1, exact piecewise-linear).
    pub fn new(body: &Body, profiles: &[FaceId], smooth: bool) -> Result<Self, KernelError> {
        Self::planned(body, profiles, smooth, false)
    }

    /// 🍩️ Plans a closed loft through `profiles` (≥3) and back into the first one.
    pub fn ring(body: &Body, profiles: &[FaceId], smooth: bool) -> Result<Self, KernelError> {
        if profiles.len() < 3 {
            return Err(KernelError::InvalidInput("a closed loft requires at least three profiles".into()));
        }
        Self::planned(body, profiles, smooth, true)
    }

    fn planned(body: &Body, profiles: &[FaceId], smooth: bool, closed: bool) -> Result<Self, KernelError> {
        if profiles.len() < 2 {
            return Err(KernelError::InvalidInput("loft requires at least two profiles".into()));
        }
        for &profile in profiles {
            if body.faces.get(profile).is_none() {
                return Err(KernelError::MissingEntity(format!("face {profile:?}")));
            }
        }
        let n = profiles.len();
        let degree_v = if smooth { 3.min(n - 1).max(1) } else { 1 };
        let loop_sets: Vec<Vec<_>> = profiles.iter().map(|&f| body.face_loops(f)).collect();
        let loop_count = loop_sets[0].len();
        if loop_sets.iter().any(|ls| ls.len() != loop_count) {
            return Err(KernelError::InvalidInput("loft: profiles must all have the same number of loops".into()));
        }
        let mut items = Vec::new();
        for li in 0..loop_count {
            let coedge_sets: Vec<Vec<_>> = loop_sets.iter().map(|ls| body.loop_coedges(ls[li])).collect();
            let m = coedge_sets[0].len();
            if coedge_sets.iter().any(|cs| cs.len() != m) {
                return Err(KernelError::InvalidInput("loft: corresponding loops must have the same number of edges across all profiles".into()));
            }
            items.extend((0..m).map(|k| (li, k)));
        }
        let plan = Plan::new(&[("laterals", items.len()), ("close", 1)]);
        let frame_of = |face: FaceId| body.faces.get(face).and_then(|f| match body.surfaces.get(f.surface) {
            Some(Surface::Plane { frame }) => Some((frame.origin, frame.z)),
            _ => None,
        });
        let travel_along_normal = match (frame_of(profiles[0]), frame_of(profiles[if closed { 1 } else { n - 1 }])) {
            (Some((origin, z)), Some((top, _))) => (top - origin).dot(z),
            _ => 1.0,
        };
        Ok(Self { profiles: profiles.to_vec(), degree_v, closed, loop_sets, items, laterals: Vec::new(), travel_along_normal, rails: HashMap::new(), plan })
    }

    /// 🥞 Builds the lateral face of loop `li`, edge position `k`.
    fn lateral(&mut self, body: &mut Body, rec: &mut OpRecorder, (li, k): (usize, usize)) -> Result<(), KernelError> {
        let n = self.profiles.len();
        let degree_v = self.degree_v;
        let coedge_sets: Vec<Vec<_>> = self.loop_sets.iter().map(|ls| body.loop_coedges(ls[li])).collect();
        let (edge0, f0) = {
            let c = body.coedges.get(coedge_sets[0][k]).unwrap();
            (c.edge, c.forward)
        };
        let mut per_profile = Vec::with_capacity(n);
        let mut target_degree = 0usize;
        for cs in &coedge_sets {
            let eid = body.coedges.get(cs[k]).unwrap().edge;
            let r = body.edges.get(eid).unwrap().range;
            let curve = body.curves3.get(body.edges.get(eid).unwrap().curve).unwrap().clone();
            target_degree = target_degree.max(curve.to_nurbs(r).knots.degree);
            per_profile.push((eid, curve, r));
        }
        let harmonized: Vec<NurbsCurve3> = per_profile.iter().map(|(_, c, r)| harmonized_nurbs(c, *r, target_degree)).collect();
        let cc = harmonized[0].knots.control_point_count();
        if harmonized.iter().any(|h| h.knots.control_point_count() != cc) {
            return Err(KernelError::Operation("loft: profile edges are not knot-compatible after degree elevation (full knot-vector-union harmonization not implemented in this pass — see 📓️w2c-sweeps.md)".into()));
        }
        let mut u_controls: Vec<Vec<Pnt3>> = vec![Vec::with_capacity(n); cc];
        for h in &harmonized {
            for (i, &p) in h.controls.iter().enumerate() {
                u_controls[i].push(p);
            }
        }
        let mut v_knots: Option<KnotVector> = None;
        let mut grid = vec![Vec::with_capacity(n); cc];
        for i in 0..cc {
            let fit = fit_column(&u_controls[i], degree_v, self.closed);
            if v_knots.is_none() {
                v_knots = Some(fit.knots.clone());
            }
            grid[i] = fit.controls;
        }
        let weights: Vec<Vec<f64>> = harmonized[0].weights.iter().zip(&grid).map(|(&w, column)| vec![w; column.len()]).collect();
        let v_knots = v_knots.unwrap();
        let (vd0, vd1) = v_knots.domain();
        let surface = Surface::Nurbs { u_knots: harmonized[0].knots.clone(), v_knots, controls: grid, weights };
        let surf_id = body.surfaces.insert(surface);

        body.edges.get_mut(edge0).unwrap().curve = body.curves3.insert(Curve3::Nurbs { knots: harmonized[0].knots.clone(), controls: harmonized[0].controls.clone(), weights: harmonized[0].weights.clone() });
        let top = if self.closed { 0 } else { n - 1 };
        let last_edge = per_profile[top].0;
        body.edges.get_mut(last_edge).unwrap().curve = body.curves3.insert(Curve3::Nurbs { knots: harmonized[top].knots.clone(), controls: harmonized[top].controls.clone(), weights: harmonized[top].weights.clone() });

        let along: Vec<(_, _)> = (0..n)
            .map(|j| {
                let (a, b) = body.coedge_endpoints(coedge_sets[j][k]).unwrap();
                if body.coedges.get(coedge_sets[j][k]).unwrap().forward { (a, b) } else { (b, a) }
            })
            .collect();
        let (start_v0, start_v1) = along[0];
        let (end_v0, end_v1) = along[top];
        let left_positions: Vec<Pnt3> = along.iter().map(|&(a, _)| body.vertices.get(a).unwrap().position).collect();
        let right_positions: Vec<Pnt3> = along.iter().map(|&(_, b)| body.vertices.get(b).unwrap().position).collect();
        let left_fit = fit_column(&left_positions, degree_v, self.closed);
        let right_fit = fit_column(&right_positions, degree_v, self.closed);
        let mut rail = |body: &mut Body, rails: &mut HashMap<(VertexId, VertexId), EdgeId>, fit: &NurbsCurve3, (from, to): (VertexId, VertexId)| {
            *rails.entry((from, to)).or_insert_with(|| {
                let curve = body.curves3.insert(Curve3::Nurbs { knots: fit.knots.clone(), controls: fit.controls.clone(), weights: vec![1.0; fit.controls.len()] });
                semio_framework_3d_brep_construction::euler::make_edge(body, curve, fit.knots.domain(), from, to, Tol::DEFAULT, rec)
            })
        };
        let left_rail = rail(body, &mut self.rails, &left_fit, (start_v0, end_v0));
        let right_rail = rail(body, &mut self.rails, &right_fit, (start_v1, end_v1));

        let u0 = harmonized[0].knots.domain().0;
        let u1 = harmonized[0].knots.domain().1;
        let bottom_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u0, vd0), dir: Vec2::new(u1 - u0, 0.0) });
        let top_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u0, vd1), dir: Vec2::new(u1 - u0, 0.0) });
        let left_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u0, vd0), dir: Vec2::new(0.0, vd1 - vd0) });
        let right_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u1, vd0), dir: Vec2::new(0.0, vd1 - vd0) });

        let members = vec![(edge0, true), (right_rail, true), (last_edge, false), (left_rail, false)];
        let pcurves = [bottom_pc, right_pc, top_pc, left_pc].map(|pcurve| (pcurve, (0.0, 1.0))).to_vec();
        let flipped = f0 != (self.travel_along_normal > 0.0);
        let face = build_face(body, surf_id, &[LoopSpec { members, pcurves }], flipped, Tol::DEFAULT, rec);
        self.laterals.push(face);
        Ok(())
    }
}

impl StagedOperation for LoftJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(self.profiles.release() || self.loop_sets.release() || self.items.release() || self.laterals.release() || self.rails.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("loft job already finished".into()))?;
        if unit.phase == 0 {
            self.lateral(body, rec, self.items[unit.index])?;
            return Ok(StageStep::Working);
        }
        let n = self.profiles.len();
        let profiles = &self.profiles;
        if self.closed {
            for &f in profiles {
                let label = body.faces.get(f).unwrap().label;
                rec.record_deleted(label);
            }
            let faces = std::mem::take(&mut self.laterals);
            return Ok(StageStep::Done(StageOutput::Solid(finish_solid(body, faces, rec))));
        }
        for &f in &profiles[1..n - 1] {
            let label = body.faces.get(f).unwrap().label;
            rec.record_deleted(label);
        }
        let bottom = profiles[0];
        let top = profiles[n - 1];
        let n0 = super::sweep_machinery::planar_outward_normal(body, bottom).unwrap_or(semio_framework_3d_brep_vector::Vec3::Z);
        let bottom_origin = body
            .faces
            .get(bottom)
            .and_then(|f| match body.surfaces.get(f.surface) {
                Some(Surface::Plane { frame }) => Some(frame.origin),
                _ => None,
            })
            .unwrap_or(Pnt3::new(0.0, 0.0, 0.0));
        let top_origin = body
            .faces
            .get(top)
            .and_then(|f| match body.surfaces.get(f.surface) {
                Some(Surface::Plane { frame }) => Some(frame.origin),
                _ => None,
            })
            .unwrap_or(bottom_origin);
        let travel = top_origin - bottom_origin;
        if n0.dot(travel) > 0.0 {
            let label = body.faces.get(bottom).unwrap().label;
            let f = body.faces.get_mut(bottom).unwrap();
            f.flipped = !f.flipped;
            rec.record_modified(label);
        } else {
            let label = body.faces.get(top).unwrap().label;
            let f = body.faces.get_mut(top).unwrap();
            f.flipped = !f.flipped;
            rec.record_modified(label);
        }
        let mut faces = vec![bottom, top];
        faces.extend(std::mem::take(&mut self.laterals));
        Ok(StageStep::Done(StageOutput::Solid(finish_solid(body, faces, rec))))
    }
}

/// 🥞 Lofts `profiles` (≥2 faces with the same loop count and same edge count per loop) into one
/// solid — [`LoftJob`] driven to completion.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn loft_profiles(body: &mut Body, profiles: &[FaceId], smooth: bool, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut LoftJob::new(body, profiles, smooth)?, body, rec)
}

/// 🍩️ [`loft_profiles`] closed back into its first profile: a ring solid without caps.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn loft_ring(body: &mut Body, profiles: &[FaceId], smooth: bool, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut LoftJob::ring(body, profiles, smooth)?, body, rec)
}

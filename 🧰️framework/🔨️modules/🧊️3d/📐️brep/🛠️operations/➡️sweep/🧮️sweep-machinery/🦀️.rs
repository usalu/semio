//! 🧮 Shared exact-sweep machinery: the multi-loop face builder, the validated "reuse the bottom
//! face, transform-copy the top face, build one analytic-or-NURBS lateral face per profile edge"
//! prism pattern (proved by hand against `🧱️primitives`' own `make_box`/`make_cylinder` coedge
//! conventions — see `📓️w2c-sweeps.md` §orientation), and the rail-edge cache it needs. Reused by
//! `extrude`/`revolve`(partial)/the general sweep-path chain so the coedge-orientation derivation
//! only has to be gotten right once.
//!
//! Moved into a submodule of `➡️sweep` in ticket 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME wave
//! W2-C, mounted via `#[path]` from `➡️sweep/🦀️.rs`.

use std::collections::HashMap;
use semio_framework_3d_brep_construction::staged::Rung;

use {semio_framework_3d_brep_construction::euler::{add_face, add_shell, add_solid, make_vertex}, semio_framework_3d_brep_representation::topology::make_loop};
use semio_framework_3d_brep_construction::primitives::{line_edge, planar_pcurve};
use semio_framework_3d_brep_construction::transform::transform_face;
use semio_framework_3d_brep_representation::arena::{ArenaId, CoedgeId, Curve2Id, EdgeId, FaceId, SolidId, SurfaceId, VertexId};
use semio_framework_3d_brep_curve::{Curve2, Curve3};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::{Affine3, Frame3};
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};

// #region 🔖️Face

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn placeholder_face() -> FaceId {
    ArenaId::from_raw(0, 0)
}

/// 🧮 One loop's member edges plus the p-curve `(Curve2Id, prange)` for each, in the same order.
pub(super) struct LoopSpec {
    pub members: Vec<(EdgeId, bool)>,
    pub pcurves: Vec<(Curve2Id, (f64, f64))>,
}

/// 🧮 Builds a face with an outer loop plus zero or more inner (hole) loops, stamping every
/// coedge's p-curve from the matching `LoopSpec` in the same walk order `make_loop` produces.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn build_face(body: &mut Body, surface: SurfaceId, loops: &[LoopSpec], flipped: bool, tol: Tol, rec: &mut OpRecorder) -> FaceId {
    let loop_ids: Vec<_> = loops.iter().map(|l| make_loop(body, placeholder_face(), &l.members)).collect();
    let outer = loop_ids.first().copied();
    let inners = loop_ids.get(1..).map(|s| s.to_vec()).unwrap_or_default();
    let face = add_face(body, surface, outer, inners, flipped, tol, rec);
    for &lid in &loop_ids {
        body.loops.get_mut(lid).unwrap().face = face;
    }
    for (spec, &lid) in loops.iter().zip(&loop_ids) {
        let coedges = body.loop_coedges(lid);
        for (&cid, &(pc, pr)) in coedges.iter().zip(&spec.pcurves) {
            let coedge = body.coedges.get_mut(cid).unwrap();
            coedge.pcurve = Some(pc);
            coedge.prange = pr;
        }
    }
    face
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn finish_solid(body: &mut Body, faces: Vec<FaceId>, rec: &mut OpRecorder) -> SolidId {
    let shell = add_shell(body, faces, rec);
    add_solid(body, shell, vec![], rec)
}

// #endregion 🔖️Face

// #region 🔖️Placement

/// 🧮 The kind of rigid placement a prism segment's "bottom → top" map represents — determines
/// which analytic lateral-surface recognizers may safely apply (see `📓️w2c-sweeps.md` §pcurve).
pub(super) enum Placement {
    /// 🧮 A pure translation: a line profile edge always sweeps a [`Surface::Plane`]; a circle
    /// edge whose plane normal is parallel to the direction sweeps a [`Surface::Cylinder`].
    Translate { offset: Vec3 },
    /// 🧮 An arbitrary rigid placement (rotation-minimizing-frame sweep station, or a partial
    /// revolve's own bottom→top rotation supplied pre-composed by the caller): only line and
    /// already-rational-free-form (`Curve3::Nurbs`) profile edges have a certified pcurve here —
    /// see `📓️w2c-sweeps.md` §pcurve for why circle/ellipse profile edges are refused instead of
    /// silently mis-parametrized.
    General { map: Affine3 },
}

impl Placement {
    pub(super) fn affine(&self) -> Affine3 {
        match self {
            Placement::Translate { offset } => Affine3::translation(*offset),
            Placement::General { map } => *map,
        }
    }
}

/// 🧮 The current outward-facing unit normal of a planar face, honouring `flipped`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn planar_outward_normal(body: &Body, face: FaceId) -> Result<Vec3, KernelError> {
    let f = body.faces.get(face).ok_or_else(|| KernelError::MissingEntity(format!("face {face:?}")))?;
    let Surface::Plane { frame } = body.surfaces.get(f.surface).ok_or_else(|| KernelError::MissingEntity("surface".into()))? else {
        return Err(KernelError::InvalidInput("sweep profile face must be planar".into()));
    };
    Ok(if f.flipped { -frame.z } else { frame.z })
}

/// 🧮 The rigid map taking the identity frame's own axes to `frame` (columns = `frame.x/y/z`,
/// translation = `frame.origin`) — the standard "local→world" change-of-basis for a planar face's
/// own frame, used to compose consecutive sweep-station placements.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn frame_to_affine(frame: &Frame3) -> Affine3 {
    Affine3 { linear: semio_framework_3d_brep_vector::matrix::Mat3::from_columns(frame.x, frame.y, frame.z), translation: frame.origin.to_vec() }
}

// #endregion 🔖️Placement

// #region 🔖️Profile

/// 🧮 Replaces every circle and ellipse edge of a privately owned planar `face` by the exact rational
/// B-spline of the same trim, so one parametrisation serves the edge, its p-curve and the swept surface.
pub(super) fn rationalize_conics(body: &mut Body, face: FaceId) -> Result<(), KernelError> {
    let plane = body.faces.get(face).and_then(|face| body.surfaces.get(face.surface));
    let Some(Surface::Plane { frame }) = plane else {
        return Err(KernelError::InvalidInput("sweep profile face must be planar".into()));
    };
    let frame = *frame;
    for coedge in body.face_coedges(face) {
        let edge_id = body.coedges.get(coedge).ok_or_else(|| KernelError::MissingEntity("profile coedge".into()))?.edge;
        let edge = body.edges.get(edge_id).ok_or_else(|| KernelError::MissingEntity("profile edge".into()))?;
        let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("profile curve".into()))?;
        if !matches!(curve, Curve3::Circle { .. } | Curve3::Ellipse { .. }) {
            continue;
        }
        let spline = curve.to_nurbs(edge.range);
        let range = spline.knots.domain();
        let spline = Curve3::Nurbs { knots: spline.knots, controls: spline.controls, weights: spline.weights };
        let pcurve = body.curves2.insert(planar_pcurve(&spline, frame));
        let spline = body.curves3.insert(spline);
        let edge = body.edges.get_mut(edge_id).expect("profile edge read above");
        edge.curve = spline;
        edge.range = range;
        let coedge = body.coedges.get_mut(coedge).expect("profile coedge read above");
        coedge.pcurve = Some(pcurve);
        coedge.prange = range;
    }
    Ok(())
}

// #endregion 🔖️Profile

// #region 🔖️LateralSurface

/// 🧮 One profile-edge's exact side surface plus its bottom/top-boundary u-domain (`= edge.range`
/// exactly, so `p = t` — see `📓️w2c-sweeps.md` §pcurve) and its "v" coordinate at the bottom/top
/// rail (so the caller can build straight/circular rail p-curves consistently).
pub(super) struct LateralSurface {
    pub surface: Surface,
    pub u_domain: (f64, f64),
    pub v_bottom: f64,
    pub v_top: f64,
}

/// 🧮 Classifies one profile edge under a [`Placement::Translate`] and builds its exact lateral
/// surface. `Curve3::Ellipse` and any `Curve3::Circle` not axis-parallel are refused (not silently
/// approximated) — see `📓️w2c-sweeps.md` §pcurve for why.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn translate_lateral(curve: &Curve3, range: (f64, f64), offset: Vec3) -> Result<LateralSurface, KernelError> {
    match curve {
        Curve3::Line { origin, dir } => {
            let p0 = *origin + *dir * range.0;
            let dir_hat = dir.normalized().ok_or_else(|| KernelError::InvalidInput("extrude: degenerate (zero-length) profile edge".into()))?;
            let normal = dir_hat.cross(offset).normalized();
            let frame = normal.and_then(|n| Frame3::from_x_z(p0, dir_hat, n)).ok_or_else(|| KernelError::InvalidInput("extrude: profile edge is parallel to the extrude direction".into()))?;
            let u1 = dir.norm() * (range.1 - range.0);
            Ok(LateralSurface { surface: Surface::Plane { frame }, u_domain: (0.0, u1), v_bottom: 0.0, v_top: offset.dot(frame.y) })
        }
        Curve3::Circle { frame, radius } => {
            let dir = offset.normalized().ok_or_else(|| KernelError::InvalidInput("extrude direction is zero".into()))?;
            if dir.cross(frame.z).norm() > 1e-6 {
                return Err(KernelError::Operation("extrude: circle profile edge axis is not parallel to the extrude direction (unsupported non-axis-aligned circular extrusion pcurve)".into()));
            }
            let height = offset.dot(frame.z);
            let cyl_frame = if height >= 0.0 { *frame } else { Frame3 { origin: frame.origin, x: frame.x, y: frame.y, z: -frame.z } };
            Ok(LateralSurface { surface: Surface::Cylinder { frame: cyl_frame, radius: *radius }, u_domain: range, v_bottom: 0.0, v_top: height.abs() })
        }
        Curve3::Ellipse { .. } => Err(KernelError::Operation("extrude: elliptical profile edges are not yet supported (certified angle-to-NURBS-parameter pcurve inversion not implemented)".into())),
        Curve3::Nurbs { .. } => {
            let nc = curve.to_nurbs(range);
            let top: Vec<Pnt3> = nc.controls.iter().map(|&p| p + offset).collect();
            let surface = Surface::Nurbs {
                u_knots: nc.knots.clone(),
                v_knots: semio_framework_3d_brep_curve::bspline::KnotVector::new(vec![0.0, 0.0, 1.0, 1.0], 1, 2).unwrap(),
                controls: nc.controls.iter().copied().zip(top).map(|(a, b)| vec![a, b]).collect(),
                weights: nc.weights.iter().map(|&w| vec![w, w]).collect(),
            };
            Ok(LateralSurface { surface, u_domain: range, v_bottom: 0.0, v_top: 1.0 })
        }
    }
}

// #endregion 🔖️LateralSurface

// #region 🔖️Prism

/// 🧮 One built prism segment: the new top face plus every lateral face, ready to be appended to
/// a solid's face list (or the top face reused as the next segment's bottom).
pub(super) struct Prism {
    pub top: FaceId,
    pub laterals: Vec<FaceId>,
}

/// 🧮 A prism segment built one lateral face at a time: [`PrismBuilder::begin`] flips `bottom` in
/// place to face away from the travel (recorded modified) and transform-copies it to the top (its
/// `flipped` toggled so the two caps face opposite ways), then [`PrismBuilder::lateral`] builds the
/// side face of one profile coedge (so holes get their own tube faces) and
/// [`PrismBuilder::finish`] hands back the [`Prism`].
///
/// # Lateral orientation
///
/// Two independent invariants fix every lateral face, and both are derived — never patched per
/// face or per surface kind (`📓️w2c-sweeps.md` §orientation, `📓️sweep-kernel-2026-09-09.md`):
///
/// * **Its loop is written in its own surface's natural `(u, v)` sense.** Every lateral surface
///   this file builds has `u` increasing along the profile edge's own curve direction and `v`
///   increasing along the travel, so the counter-clockwise circuit is unconditionally
///   `[(profile edge, forward), (rail at the edge's END vertex, forward), (top edge, reversed),
///   (rail at the edge's START vertex, reversed)]` — independent of how the CAP happens to
///   traverse that edge. Keying the circuit off the cap's `forward` instead (the previous
///   `[(b_edge, !f_i), …]` form) wound the loop CLOCKWISE in `(u, v)` for every profile edge the
///   cap traverses forward, which is the region's complement.
/// * **Its `flipped` states whether `du × dv` is the outward normal**, and follows from the
///   profile's winding and the sweep direction alone: the profile loop is counter-clockwise about
///   its own surface frame `Z_b`, so the material-outward in-plane direction at a profile edge is
///   `d × Z_b` for the cap's traversal direction `d = ±dir`, while `du × dv = dir × travel` and
///   `Z_b = ±travel` by the cap correction above. Both signs collapse to
///   `flipped = f_i != bottom.flipped`. It reproduces `🧱️primitives::make_box`'s hand-verified
///   side-face convention exactly, and it is what keeps `forward XOR flipped` opposite on every
///   shared cap edge and rail, so `validate_body` sees a coherent shell.
///
/// Compensating a mass-property sign with `flipped` (the previous `flipped = matches!(Plane)`)
/// inverted every extruded side wall's shading normal and tessellated winding instead, which is
/// what made a watertight prism measure `−V/3` as a triangle soup.
pub(super) struct PrismBuilder {
    placement: Placement,
    bottom_flipped: bool,
    top: FaceId,
    pairs: Vec<(CoedgeId, CoedgeId)>,
    rail_cache: HashMap<VertexId, EdgeId>,
    laterals: Vec<FaceId>,
}

impl Rung for PrismBuilder {
    fn release(&mut self) -> bool {
        self.pairs.release() || self.rail_cache.release() || self.laterals.release()
    }
}

impl PrismBuilder {
    /// 🧮 How many lateral faces a prism over `face` has: one per coedge of every loop.
    pub(super) fn lateral_count(body: &Body, face: FaceId) -> usize {
        body.face_loops(face).into_iter().map(|lp| body.loop_coedges(lp).len()).sum()
    }

    /// 🧮 Flips `bottom` as needed, copies it to the top and pairs every bottom coedge with its twin.
    pub(super) fn begin(body: &mut Body, bottom: FaceId, placement: Placement, rec: &mut OpRecorder) -> Result<Self, KernelError> {
        let map = placement.affine();
        let n0 = planar_outward_normal(body, bottom)?;
        let travel = match &placement {
            Placement::Translate { offset } => *offset,
            Placement::General { .. } => {
                let bfd = body
                    .faces
                    .get(bottom)
                    .and_then(|f| match body.surfaces.get(f.surface) {
                        Some(Surface::Plane { frame }) => Some(*frame),
                        _ => None,
                    })
                    .ok_or_else(|| KernelError::InvalidInput("sweep profile face must be planar".into()))?;
                map.apply_point(bfd.origin) - bfd.origin
            }
        };
        let want_flip_bottom = n0.dot(travel) > 0.0;
        let bottom_label = body.faces.get(bottom).unwrap().label;
        if want_flip_bottom {
            let f = body.faces.get_mut(bottom).unwrap();
            f.flipped = !f.flipped;
            rec.record_modified(bottom_label);
        }
        let bottom_flipped = body.faces.get(bottom).unwrap().flipped;
        let top = transform_face(body, bottom, &map, rec)?;
        {
            let t = body.faces.get_mut(top).unwrap();
            t.flipped = !t.flipped;
        }
        let bottom_loops = body.face_loops(bottom);
        let top_loops = body.face_loops(top);
        if bottom_loops.len() != top_loops.len() {
            return Err(KernelError::Operation("sweep: internal loop-count mismatch after transform_face".into()));
        }
        let mut pairs = Vec::new();
        for (&bl, &tl) in bottom_loops.iter().zip(&top_loops) {
            let bce = body.loop_coedges(bl);
            let tce = body.loop_coedges(tl);
            pairs.extend((0..bce.len()).map(|k| (bce[k], tce[k])));
        }
        Ok(Self { placement, bottom_flipped, top, pairs, rail_cache: HashMap::new(), laterals: Vec::new() })
    }

    /// 🧮 Builds the lateral face of the `index`-th profile coedge.
    pub(super) fn lateral(&mut self, body: &mut Body, rec: &mut OpRecorder, index: usize) -> Result<(), KernelError> {
        let (bottom_coedge, top_coedge) = self.pairs[index];
        let (b_edge, f_i) = {
            let c = body.coedges.get(bottom_coedge).unwrap();
            (c.edge, c.forward)
        };
        let t_edge = body.coedges.get(top_coedge).unwrap().edge;
        let (s_bot, e_bot) = body.coedge_endpoints(bottom_coedge).unwrap();
        let (s_top, e_top) = body.coedge_endpoints(top_coedge).unwrap();
        let (start_bot, start_top, end_bot, end_top) = if f_i { (s_bot, s_top, e_bot, e_top) } else { (e_bot, e_top, s_bot, s_top) };
        let start_rail = *self.rail_cache.entry(start_bot).or_insert_with(|| {
            let (a, b) = (body.vertices.get(start_bot).unwrap().position, body.vertices.get(start_top).unwrap().position);
            line_edge(body, a, b, start_bot, start_top, Tol::DEFAULT, rec)
        });
        let end_rail = *self.rail_cache.entry(end_bot).or_insert_with(|| {
            let (a, b) = (body.vertices.get(end_bot).unwrap().position, body.vertices.get(end_top).unwrap().position);
            line_edge(body, a, b, end_bot, end_top, Tol::DEFAULT, rec)
        });
        let curve = body.curves3.get(body.edges.get(b_edge).unwrap().curve).unwrap().clone();
        let range = body.edges.get(b_edge).unwrap().range;
        let lat = match &self.placement {
            Placement::Translate { offset } => translate_lateral(&curve, range, *offset)?,
            Placement::General { map } => general_lateral(&curve, range, map)?,
        };
        let lateral_flipped = f_i != self.bottom_flipped;
        let surf_id = body.surfaces.insert(lat.surface);
        let u0 = lat.u_domain.0;
        let u1 = lat.u_domain.1;
        let u_slope = (u1 - u0) / (range.1 - range.0);
        let u_origin = u0 - u_slope * range.0;
        let v_slope = lat.v_top - lat.v_bottom;
        let bottom_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u_origin, lat.v_bottom), dir: Vec2::new(u_slope, 0.0) });
        let top_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u_origin, lat.v_top), dir: Vec2::new(u_slope, 0.0) });
        let start_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u0, lat.v_bottom), dir: Vec2::new(0.0, v_slope) });
        let end_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u1, lat.v_bottom), dir: Vec2::new(0.0, v_slope) });
        let members = vec![(b_edge, true), (end_rail, true), (t_edge, false), (start_rail, false)];
        let pcurves = vec![(bottom_pc, range), (end_pc, (0.0, 1.0)), (top_pc, range), (start_pc, (0.0, 1.0))];
        let face = build_face(body, surf_id, &[LoopSpec { members, pcurves }], lateral_flipped, Tol::DEFAULT, rec);
        self.laterals.push(face);
        Ok(())
    }

    /// 🧮 The finished segment.
    pub(super) fn finish(self) -> Prism {
        Prism { top: self.top, laterals: self.laterals }
    }
}

/// 🧮 Line/`Curve3::Nurbs` lateral surface under an arbitrary rigid placement — the only two
/// kinds with a certified pcurve outside `Translate`/`Rotate` (see `📓️w2c-sweeps.md` §pcurve).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn general_lateral(curve: &Curve3, range: (f64, f64), map: &Affine3) -> Result<LateralSurface, KernelError> {
    match curve {
        Curve3::Line { .. } | Curve3::Nurbs { .. } => {
            let nc = curve.to_nurbs(range);
            let top: Vec<Pnt3> = nc.controls.iter().map(|&p| map.apply_point(p)).collect();
            let surface = Surface::Nurbs {
                u_knots: nc.knots.clone(),
                v_knots: semio_framework_3d_brep_curve::bspline::KnotVector::new(vec![0.0, 0.0, 1.0, 1.0], 1, 2).unwrap(),
                controls: nc.controls.iter().copied().zip(top).map(|(a, b)| vec![a, b]).collect(),
                weights: nc.weights.iter().map(|&w| vec![w, w]).collect(),
            };
            Ok(LateralSurface { surface, u_domain: range, v_bottom: 0.0, v_top: 1.0 })
        }
        _ => Err(KernelError::Operation("sweep: only line and free-form (already-NURBS) profile edges have a certified pcurve along a general path station (circle/ellipse profile edges are refused, not mis-parametrized)".into())),
    }
}

// #endregion 🔖️Prism

// #region 🔖️Sheet

/// 🧮 The open shell an edge chain sweeps along `offset`: one exact lateral face per member, neighbours sharing their
/// rail. A circle or ellipse the offset is not parallel to is first restated as its exact rational B-spline.
pub(super) fn extrude_edges(body: &mut Body, members: &[(EdgeId, bool)], offset: Vec3, rec: &mut OpRecorder) -> Result<semio_framework_3d_brep_representation::arena::ShellId, KernelError> {
    require_positive("extrude distance", offset.norm())?;
    let map = Affine3::translation(offset);
    let mut tops: HashMap<VertexId, VertexId> = HashMap::new();
    let mut rails: HashMap<VertexId, EdgeId> = HashMap::new();
    let mut faces = Vec::with_capacity(members.len());
    for &(edge, forward) in members {
        let (v0, v1, curve, range) = {
            let e = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity(format!("edge {edge:?}")))?;
            (e.v0, e.v1, body.curves3.get(e.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?.clone(), e.range)
        };
        let (curve, range, lat) = match translate_lateral(&curve, range, offset) {
            Ok(lat) => (curve, range, lat),
            Err(_) if matches!(curve, Curve3::Circle { .. } | Curve3::Ellipse { .. }) => {
                let nurbs = curve.to_nurbs(range);
                let range = nurbs.knots.domain();
                let curve = Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights };
                let curve_id = body.curves3.insert(curve.clone());
                if let Some(e) = body.edges.get_mut(edge) {
                    e.curve = curve_id;
                    e.range = range;
                }
                let lat = translate_lateral(&curve, range, offset)?;
                (curve, range, lat)
            }
            Err(error) => return Err(error),
        };
        let mut lifted = |body: &mut Body, rec: &mut OpRecorder, vertex: VertexId| {
            let top = *tops.entry(vertex).or_insert_with(|| {
                let position = body.vertices.get(vertex).expect("edge vertex").position;
                make_vertex(body, position + offset, Tol::DEFAULT, rec)
            });
            let rail = *rails.entry(vertex).or_insert_with(|| {
                let (a, b) = (body.vertices.get(vertex).expect("edge vertex").position, body.vertices.get(top).expect("lifted vertex").position);
                line_edge(body, a, b, vertex, top, Tol::DEFAULT, rec)
            });
            (top, rail)
        };
        let (start_top, start_rail) = lifted(body, rec, v0);
        let (end_top, end_rail) = lifted(body, rec, v1);
        let top_curve = body.curves3.insert(curve.transformed(&map));
        let top_edge = semio_framework_3d_brep_construction::euler::make_edge(body, top_curve, range, start_top, end_top, Tol::DEFAULT, rec);
        let surf_id = body.surfaces.insert(lat.surface);
        let (u0, u1) = lat.u_domain;
        let u_slope = (u1 - u0) / (range.1 - range.0);
        let u_origin = u0 - u_slope * range.0;
        let v_slope = lat.v_top - lat.v_bottom;
        let bottom_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u_origin, lat.v_bottom), dir: Vec2::new(u_slope, 0.0) });
        let top_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u_origin, lat.v_top), dir: Vec2::new(u_slope, 0.0) });
        let start_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u0, lat.v_bottom), dir: Vec2::new(0.0, v_slope) });
        let end_pc = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u1, lat.v_bottom), dir: Vec2::new(0.0, v_slope) });
        let ring = vec![(edge, true), (end_rail, true), (top_edge, false), (start_rail, false)];
        let pcurves = vec![(bottom_pc, range), (end_pc, (0.0, 1.0)), (top_pc, range), (start_pc, (0.0, 1.0))];
        faces.push(build_face(body, surf_id, &[LoopSpec { members: ring, pcurves }], !forward, Tol::DEFAULT, rec));
    }
    Ok(add_shell(body, faces, rec))
}

// #endregion 🔖️Sheet

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn require_positive(name: &str, value: f64) -> Result<(), KernelError> {
    if value <= Tol::DEFAULT.value() {
        Err(KernelError::InvalidInput(format!("{name} must be positive, got {value}")))
    } else {
        Ok(())
    }
}

#[allow(dead_code)]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn make_seed_vertex(body: &mut Body, p: Pnt3, rec: &mut OpRecorder) -> VertexId {
    make_vertex(body, p, Tol::DEFAULT, rec)
}

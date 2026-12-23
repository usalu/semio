//! ↔️ Exact offset surfaces, offset solids (Sharp/Round corners), thicken, shell, and draft.
//!
//! Every operation routes through analytic offset formulas (plane→plane, cylinder r→r±d, cone
//! same-apex-line shifted along the normal, sphere r±d, torus minor r±d) or a control-point NURBS
//! offset refined by knot insertion until the sampled deviation from the true offset is within
//! tolerance. `offset_solid` recomputes every edge as the exact intersection of its two adjacent
//! offset surfaces ([`intersect_surface_surface`], W2-A) and every vertex from the averaged
//! surface normal at that vertex — no tessellate/hull/soup anywhere on this path.
//!
//! Ticket `26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME` wave W2-D — see `📓️w2d-blends-offsets-draft.md`.

use std::collections::{HashMap, HashSet};

use {semio_framework_3d_brep_construction::euler::{add_shell, add_solid, make_vertex, retire_solid_scaffold}, semio_framework_3d_brep_representation::topology::make_loop};
use semio_framework_3d_brep_intersect::{intersect_surface_surface, IntCurve};
use semio_framework_3d_brep_offset_blend::exact_pcurve;
use semio_framework_3d_brep_construction::primitives::{attach_face, finish_solid, line_edge};
use semio_framework_3d_brep_construction::staged::{drive_face, drive_solid};
use semio_framework_3d_brep_representation::arena::{CoedgeId, EdgeId, FaceId, LoopId, SolidId, VertexId};
use semio_framework_3d_brep_curve::bspline::KnotVector;
use semio_framework_3d_brep_curve::curve_ops::{closest_parameter, reverse_nurbs, split_nurbs};
use semio_framework_3d_brep_curve::Curve2;
use semio_framework_3d_brep_curve::{Curve3, NurbsCurve3};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_surface::{IsoDirection, Surface};
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::{Affine3, Frame3, Mat3};
use semio_framework_3d_brep_vector::{Pnt2, Vec2};
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

/// ↔️ Default working tolerance for offset topology surgery (edge/vertex recomputation and NURBS
/// offset refinement).
const OFFSET_TOL: f64 = 1e-6;

// #region 🔖️Corner

/// ↔️ Corner treatment for [`offset_solid`]. `Round` applies to outward (positive) offsets only; an
/// inward offset always trims sharp. `Sharp` recomputes every edge/vertex as an exact
/// intersection of the adjacent offset surfaces (correct for planar-only solids and for the
/// concave-trim case, since the SSI naturally produces the trimmed corner). `Round` runs `Sharp`
/// first, then inserts a rolling-ball [`fillet_edges`] strip of radius `|distance|` at every edge
/// — the standard "offset = Minkowski sum with a ball" construction for a convex positive offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetCorner {
    Sharp,
    Round,
}

// #endregion 🔖️Corner

// #region 🔖️SurfaceOffset

/// ↔️ The exact (or, for NURBS, error-bounded) offset of `surface` by `distance` along its own
/// `du × dv` normal convention (independent of any face's `flipped` bit — callers negate
/// `distance` themselves when the face is flipped, matching [`offset_face`]'s existing
/// plane-only convention). Plane/Cylinder/Sphere/Torus/Cone are closed-form; `Nurbs` offsets each
/// control point along the surface normal at its Greville abscissa, then refines by inserting
/// knots (Boehm's algorithm on the homogeneous coordinates, [`KnotVector`]) until the sampled
/// deviation from the true point-wise offset is within `tol`, or errors after a bounded number of
/// refinement rounds rather than silently returning an under-converged surface.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn offset_surface(surface: &Surface, distance: f64, tol: f64) -> Result<Surface, KernelError> {
    if !distance.is_finite() {
        return Err(KernelError::InvalidInput("offset distance must be finite".into()));
    }
    match surface {
        Surface::Plane { frame } => Ok(Surface::Plane { frame: Frame3 { origin: frame.origin + frame.z * distance, x: frame.x, y: frame.y, z: frame.z } }),
        Surface::Cylinder { frame, radius } => {
            let r = radius + distance;
            if r <= tol {
                return Err(OffsetRefusal::RadiusCollapses.into());
            }
            Ok(Surface::Cylinder { frame: *frame, radius: r })
        }
        Surface::Sphere { frame, radius } => {
            let r = radius + distance;
            if r <= tol {
                return Err(OffsetRefusal::RadiusCollapses.into());
            }
            Ok(Surface::Sphere { frame: *frame, radius: r })
        }
        Surface::Torus { frame, major_radius, minor_radius } => {
            let r = minor_radius + distance;
            if r <= tol {
                return Err(OffsetRefusal::RadiusCollapses.into());
            }
            if r >= major_radius - tol {
                return Err(OffsetRefusal::TorusSelfIntersects.into());
            }
            Ok(Surface::Torus { frame: *frame, major_radius: *major_radius, minor_radius: r })
        }
        Surface::Cone { frame, half_angle } => {
            let sin_a = half_angle.sin();
            if sin_a.abs() <= 1e-12 {
                return Err(KernelError::Operation("cone offset undefined at zero half-angle".into()));
            }
            let shift = distance / sin_a;
            Ok(Surface::Cone { frame: Frame3 { origin: frame.origin - frame.z * shift, x: frame.x, y: frame.y, z: frame.z }, half_angle: *half_angle })
        }
        Surface::Nurbs { u_knots, v_knots, controls, weights } => offset_nurbs_surface(u_knots, v_knots, controls, weights, distance, tol),
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn greville(knots: &KnotVector, i: usize) -> f64 {
    let p = knots.degree;
    let sum: f64 = (i + 1..=i + p).map(|k| knots.knots[k]).sum();
    sum / p as f64
}

/// ↔️ Offsets a NURBS control net along the normal evaluated at each control point's Greville
/// abscissa, refining (inserting a knot at the widest interior span, both directions, per round)
/// until an `8×8` sample grid's deviation from the true point-wise offset is within `tol`, or
/// erroring after 6 rounds rather than returning a silently under-converged surface.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn offset_nurbs_surface(u_knots: &KnotVector, v_knots: &KnotVector, controls: &[Vec<Pnt3>], weights: &[Vec<f64>], distance: f64, tol: f64) -> Result<Surface, KernelError> {
    let mut u_knots = u_knots.clone();
    let mut v_knots = v_knots.clone();
    let mut controls = controls.to_vec();
    let mut weights = weights.to_vec();
    for _round in 0..8 {
        let original = Surface::Nurbs { u_knots: u_knots.clone(), v_knots: v_knots.clone(), controls: controls.clone(), weights: weights.clone() };
        let mut offset_controls = controls.clone();
        for (i, row) in controls.iter().enumerate() {
            let u = greville(&u_knots, i).clamp(u_knots.domain().0, u_knots.domain().1);
            for (j, &p) in row.iter().enumerate() {
                let v = greville(&v_knots, j).clamp(v_knots.domain().0, v_knots.domain().1);
                let n = original.normal(u, v).ok_or_else(|| KernelError::from(OffsetRefusal::NurbsNormalUndefined))?;
                offset_controls[i][j] = p + n * distance;
            }
        }
        let candidate = Surface::Nurbs { u_knots: u_knots.clone(), v_knots: v_knots.clone(), controls: offset_controls.clone(), weights: weights.clone() };
        let max_err = max_offset_deviation(&original, &candidate, distance, 8)?;
        if max_err <= tol {
            return Ok(candidate);
        }
        for um in all_span_midpoints(&u_knots) {
            let (nu, c1, w1) = insert_u_knot_surface(&u_knots, &controls, &weights, um);
            u_knots = nu;
            controls = c1;
            weights = w1;
        }
        for vm in all_span_midpoints(&v_knots) {
            let (nv, c2, w2) = insert_v_knot_surface(&v_knots, &controls, &weights, vm);
            v_knots = nv;
            controls = c2;
            weights = w2;
        }
    }
    Err(KernelError::Operation("nurbs offset did not converge within tolerance".into()))
}

/// ↔️ Every interior knot span's midpoint (collected up front, from the UNREFINED knot vector) —
/// [`offset_nurbs_surface`]'s per-round uniform refinement target set.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn all_span_midpoints(knots: &KnotVector) -> Vec<f64> {
    knots.knots.windows(2).filter(|w| w[1] - w[0] > 1e-12).map(|w| 0.5 * (w[0] + w[1])).collect()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn max_offset_deviation(original: &Surface, candidate: &Surface, distance: f64, samples: usize) -> Result<f64, KernelError> {
    let (u0, u1) = original.domain().0;
    let (v0, v1) = original.domain().1;
    let mut max_err = 0.0f64;
    for i in 0..samples {
        for j in 0..samples {
            let u = u0 + (u1 - u0) * (i as f64 + 0.5) / samples as f64;
            let v = v0 + (v1 - v0) * (j as f64 + 0.5) / samples as f64;
            let n = original.normal(u, v).ok_or_else(|| KernelError::from(OffsetRefusal::NurbsNormalUndefined))?;
            let truth = original.eval(u, v) + n * distance;
            let got = candidate.eval(u, v);
            max_err = max_err.max(truth.distance(got));
        }
    }
    Ok(max_err)
}

/// ↔️ Inserts one `u`-knot across every `v`-row of a control/weight grid via Boehm's algorithm
/// applied to the homogeneous (weighted) coordinates — the standard "insert per channel, divide
/// by the refined weight" technique ([`semio_framework_3d_brep_curve::bspline::insert_knot`]'s own docstring).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn insert_u_knot_surface(u_knots: &KnotVector, controls: &[Vec<Pnt3>], weights: &[Vec<f64>], t: f64) -> (KnotVector, Vec<Vec<Pnt3>>, Vec<Vec<f64>>) {
    use semio_framework_3d_brep_curve::bspline::insert_knot;
    let rows = controls.len();
    let cols = if rows > 0 { controls[0].len() } else { 0 };
    let mut new_knots = u_knots.clone();
    let mut new_controls: Vec<Vec<Pnt3>> = Vec::new();
    let mut new_weights: Vec<Vec<f64>> = Vec::new();
    for _ in 0..(rows + 1) {
        new_controls.push(Vec::with_capacity(cols));
        new_weights.push(Vec::with_capacity(cols));
    }
    for j in 0..cols {
        let wx: Vec<f64> = (0..rows).map(|i| controls[i][j].x * weights[i][j]).collect();
        let wy: Vec<f64> = (0..rows).map(|i| controls[i][j].y * weights[i][j]).collect();
        let wz: Vec<f64> = (0..rows).map(|i| controls[i][j].z * weights[i][j]).collect();
        let ww: Vec<f64> = (0..rows).map(|i| weights[i][j]).collect();
        let (kn, nwx) = insert_knot(u_knots, &wx, t);
        let (_, nwy) = insert_knot(u_knots, &wy, t);
        let (_, nwz) = insert_knot(u_knots, &wz, t);
        let (_, nww) = insert_knot(u_knots, &ww, t);
        new_knots = kn;
        for i in 0..nww.len() {
            let w = if nww[i].abs() > 1e-300 { nww[i] } else { 1.0 };
            new_controls[i].push(Pnt3::new(nwx[i] / w, nwy[i] / w, nwz[i] / w));
            new_weights[i].push(nww[i]);
        }
    }
    (new_knots, new_controls, new_weights)
}

/// ↔️ [`insert_u_knot_surface`]'s `v`-direction twin (transposes, reuses the same per-row logic).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn insert_v_knot_surface(v_knots: &KnotVector, controls: &[Vec<Pnt3>], weights: &[Vec<f64>], t: f64) -> (KnotVector, Vec<Vec<Pnt3>>, Vec<Vec<f64>>) {
    let rows = controls.len();
    let t_controls: Vec<Vec<Pnt3>> = if rows == 0 { Vec::new() } else { (0..controls[0].len()).map(|j| (0..rows).map(|i| controls[i][j]).collect()).collect() };
    let t_weights: Vec<Vec<f64>> = if rows == 0 { Vec::new() } else { (0..weights[0].len()).map(|j| (0..rows).map(|i| weights[i][j]).collect()).collect() };
    let (new_knots, new_t_controls, new_t_weights) = insert_u_knot_surface(v_knots, &t_controls, &t_weights, t);
    let new_cols = new_t_controls.len();
    let new_rows = if new_cols > 0 { new_t_controls[0].len() } else { 0 };
    let controls = (0..new_rows).map(|i| (0..new_cols).map(|j| new_t_controls[j][i]).collect()).collect();
    let weights = (0..new_rows).map(|i| (0..new_cols).map(|j| new_t_weights[j][i]).collect()).collect();
    (new_knots, controls, weights)
}

// #endregion 🔖️SurfaceOffset

// #region 🔖️Face

/// ↔️ Offsets `face`'s surface by `distance` along its outward normal (accounting for
/// [`semio_framework_3d_brep_representation::topology::Face::flipped`]) and rebuilds the SAME loop/p-curve topology on the new
/// surface — exact for every analytic kind since the offset surface shares the original's frame
/// and `(u, v)` domain; for `Nurbs` the trim curves are kept in the same parameter domain
/// (documented approximation — the boundary no longer lies exactly on the offset surface beyond
/// [`offset_surface`]'s own certified deviation bound).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn offset_face(body: &mut Body, face: FaceId, distance: f64, rec: &mut OpRecorder) -> Result<FaceId, KernelError> {
    drive_face(&mut OffsetFaceJob::new(body, face, distance)?, body, rec)
}

/// 🧭️ `-1` for a radial surface whose frame a reflection made left-handed: its `du × dv` then points
/// toward the axis or centre, while [`offset_surface`] changes radii radially.
fn radial_handedness(surface: &Surface) -> f64 {
    match surface {
        Surface::Cylinder { frame, .. } | Surface::Cone { frame, .. } | Surface::Sphere { frame, .. } | Surface::Torus { frame, .. } if frame.x.cross(frame.y).dot(frame.z) < 0.0 => -1.0,
        _ => 1.0,
    }
}

/// 📏️ The [`offset_surface`] distance that moves a face outward by `distance`.
pub(crate) fn outward_distance(surface: &Surface, flipped: bool, distance: f64) -> f64 {
    if flipped {
        -distance * radial_handedness(surface)
    } else {
        distance * radial_handedness(surface)
    }
}

/// ↔️ The point map that carries a surface onto its own offset, when that map is a genuine affine
/// one — which it is for every analytic support this kernel builds:
///
/// * `Plane` — a translation along the normal;
/// * `Sphere` — a uniform scale about the centre (`(r + d) / r`);
/// * `Cylinder` — a scale about the AXIS: `(r + d) / r` across it, identity along it, which is
///   affine but not a similarity;
/// * `Cone` — a translation of the apex along the axis (the half-angle is unchanged).
///
/// A `Torus`'s tube offset is not affine (the map depends on the meridian angle) and neither is a
/// general `Nurbs` offset, so those return `None` and [`offset_face`] reports rather than guessing:
/// the whole point of rebuilding the boundary is that it lands exactly on the offset surface.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn offset_point_map(old: &Surface, new: &Surface) -> Option<Affine3> {
    let scale_about = |origin: Pnt3, linear: Mat3| Affine3 { linear, translation: origin.to_vec() - linear.transform(origin.to_vec()) };
    match (old, new) {
        (Surface::Plane { frame: a }, Surface::Plane { frame: b }) => Some(Affine3 { linear: Mat3::IDENTITY, translation: b.origin - a.origin }),
        (Surface::Cone { frame: a, .. }, Surface::Cone { frame: b, .. }) => Some(Affine3 { linear: Mat3::IDENTITY, translation: b.origin - a.origin }),
        (Surface::Sphere { frame: a, radius: ra }, Surface::Sphere { radius: rb, .. }) if ra.abs() > 1e-15 => Some(scale_about(a.origin, Mat3::IDENTITY.scaled(rb / ra))),
        (Surface::Cylinder { frame: a, radius: ra }, Surface::Cylinder { radius: rb, .. }) if ra.abs() > 1e-15 => {
            let k = rb / ra;
            let rotation = Mat3::from_columns(a.x, a.y, a.z);
            let linear = rotation.mul(&Mat3::from_diagonal(Vec3::new(k, k, 1.0))).mul(&rotation.transpose());
            Some(scale_about(a.origin, linear))
        }
        _ => None,
    }
}

/// ↔️ Sets `pcurve`/`prange` on every coedge of `face`'s loops from `edge_geom` (keyed by the
/// coedge's *own* edge — one 3D curve/range shared by every coedge that uses it) by fitting via
/// [`Surface::project_curve`] (exact shortcut for Plane/Line/Circle, certified fit otherwise).
pub(crate) fn set_face_pcurves(body: &mut Body, face: FaceId, surface: &Surface, edge_geom: &HashMap<EdgeId, (Curve3, (f64, f64))>, tol: f64) {
    let face_data = body.faces.get(face).unwrap();
    let mut loops = Vec::new();
    if let Some(o) = face_data.outer {
        loops.push(o);
    }
    loops.extend(face_data.inners.iter().copied());
    for lp in loops {
        for cid in body.loop_coedges(lp) {
            let edge = body.coedges.get(cid).unwrap().edge;
            let Some((curve, range)) = edge_geom.get(&edge) else { continue };
            let pcurve = exact_pcurve(surface, curve, *range).unwrap_or_else(|| surface.project_curve(curve, *range, tol));
            let pcurve_id = body.curves2.insert(pcurve);
            let c = body.coedges.get_mut(cid).unwrap();
            c.pcurve = Some(pcurve_id);
            c.prange = *range;
        }
    }
}

// #endregion 🔖️Face

// #region 🔖️Topology

/// ↔️ Result of rebuilding a solid's boundary against a per-face surface substitution: original
/// face/edge/vertex ids mapped to their newly-built counterparts (only for entities that actually
/// needed rebuilding — see [`rebuild_topology`]).
struct RebuiltTopology {
    face_new: HashMap<FaceId, FaceId>,
    edge_new: HashMap<EdgeId, (EdgeId, Curve3, (f64, f64))>,
    vertex_new: HashMap<VertexId, VertexId>,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn solid_edges(body: &Body, solid_faces: &HashSet<FaceId>) -> HashSet<EdgeId> {
    let mut edges = HashSet::new();
    for &f in solid_faces {
        for cid in body.face_coedges(f) {
            if let Some(c) = body.coedges.get(cid) {
                edges.insert(c.edge);
            }
        }
    }
    edges
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn solid_vertices(body: &Body, edges: &HashSet<EdgeId>) -> HashSet<VertexId> {
    let mut verts = HashSet::new();
    for &e in edges {
        if let Some(edge) = body.edges.get(e) {
            verts.insert(edge.v0);
            verts.insert(edge.v1);
        }
    }
    verts
}

/// ↔️ Unique faces (within `solid_faces`) touching `edge` — length 1 for a self-adjacent seam
/// edge (both coedges land on the same face), length 2 for a real dihedral edge.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn edge_unique_faces(body: &Body, solid_faces: &HashSet<FaceId>, edge: EdgeId) -> Vec<FaceId> {
    let mut faces = Vec::new();
    for cid in body.edge_coedges(edge) {
        if let Some(c) = body.coedges.get(cid) {
            if let Some(lp) = body.loops.get(c.loop_id) {
                if solid_faces.contains(&lp.face) && !faces.contains(&lp.face) {
                    faces.push(lp.face);
                }
            }
        }
    }
    faces
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn coedge_on_face(body: &Body, edge: EdgeId, face: FaceId) -> Option<CoedgeId> {
    body.edge_coedges(edge).into_iter().find(|&cid| body.coedges.get(cid).and_then(|c| body.loops.get(c.loop_id)).map(|lp| lp.face) == Some(face))
}

/// ↔️ Original surface normal at `face`, evaluated at whichever end of `coedge`'s pcurve names
/// `vertex` (`prange.0` if `vertex == edge.v0`, else `prange.1` — the p-curve convention never
/// reverses for `forward`), or at the pcurve's midpoint when `vertex` is `None` (edge-midpoint
/// anchor use). Accounts for [`semio_framework_3d_brep_representation::topology::Face::flipped`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn face_normal_at(body: &Body, face: FaceId, coedge: CoedgeId, vertex: Option<VertexId>) -> Result<Vec3, KernelError> {
    let c = body.coedges.get(coedge).ok_or_else(|| KernelError::MissingEntity("coedge".into()))?;
    let e = body.edges.get(c.edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
    let face_data = body.faces.get(face).ok_or_else(|| KernelError::MissingEntity("face".into()))?;
    let surf = body.surfaces.get(face_data.surface).ok_or_else(|| KernelError::MissingEntity("surface".into()))?;
    let mut n = if let Surface::Plane { frame } = surf {
        frame.z
    } else if let Some(pid) = c.pcurve {
        let param = match vertex {
            Some(v) if v == e.v0 => c.prange.0,
            Some(v) if v == e.v1 => c.prange.1,
            _ => 0.5 * (c.prange.0 + c.prange.1),
        };
        let pc = body.curves2.get(pid).ok_or_else(|| KernelError::MissingEntity("pcurve".into()))?;
        let uv = pc.eval(param);
        normal_with_pole_fallback(surf, uv.x, uv.y)?
    } else {
        let t_param = match vertex {
            Some(v) if v == e.v0 => e.range.0,
            Some(v) if v == e.v1 => e.range.1,
            _ => 0.5 * (e.range.0 + e.range.1),
        };
        let curve = body.curves3.get(e.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
        let point = curve.eval(t_param);
        let cu = semio_framework_3d_brep_surface::surface_ops::closest_uv(surf, surf.domain(), point, OFFSET_TOL);
        normal_with_pole_fallback(surf, cu.u, cu.v)?
    };
    if face_data.flipped {
        n = -n;
    }
    Ok(n)
}

/// ↔️ [`Surface::normal`] degenerates (`du × dv = 0`) exactly at a pole/apex singularity (e.g. a
/// sphere's `v = ±π/2`); nudges `v` toward the domain interior by a small epsilon and retries once
/// rather than failing outright on a station that legitimately sits at the singularity.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn normal_with_pole_fallback(surf: &Surface, u: f64, v: f64) -> Result<Vec3, KernelError> {
    if let Some(n) = surf.normal(u, v) {
        return Ok(n);
    }
    let (v0, v1) = surf.domain().1;
    let eps = 1e-6 * (v1 - v0).abs().max(1.0);
    let v_try = if (v - v0).abs() < (v1 - v).abs() { v + eps } else { v - eps };
    surf.normal(u, v_try).ok_or_else(|| KernelError::Operation("degenerate surface normal".into()))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn average_normal(normals: &[Vec3]) -> Result<Vec3, KernelError> {
    let mut sum = Vec3::ZERO;
    for &n in normals {
        sum = sum + n;
    }
    sum.normalized().ok_or_else(|| KernelError::Operation("averaged normal is degenerate".into()))
}

/// ↔️ The smallest displacement `Δ` satisfying `n · Δ = c` for every `(unit normal, signed distance)`
/// constraint, by successive orthogonalization; `None` when the constraints contradict each other,
/// i.e. the faces at a corner no longer meet in one point.
fn solve_displacement(constraints: &[(Vec3, f64)]) -> Option<Vec3> {
    let delta = independent_displacement(constraints);
    let scale = constraints.iter().fold(1.0_f64, |max, &(_, distance)| max.max(distance.abs()));
    constraints.iter().all(|&(normal, distance)| (normal.dot(delta) - distance).abs() <= 1e-6 * scale).then_some(delta)
}

/// ↔️ The smallest displacement meeting every constraint that is independent of the earlier ones.
fn independent_displacement(constraints: &[(Vec3, f64)]) -> Vec3 {
    let mut basis: Vec<Vec3> = Vec::with_capacity(3);
    let mut delta = Vec3::ZERO;
    for &(normal, distance) in constraints {
        let free = basis.iter().fold(normal, |rest, &axis| rest - axis * rest.dot(axis));
        if basis.len() < 3 && free.norm() > 1e-7 {
            let axis = free * (1.0 / free.norm());
            delta = delta + axis * ((distance - normal.dot(delta)) / normal.dot(axis));
            basis.push(axis);
        }
    }
    delta
}

/// ↔️ Reparametrizes an isocurve `curve3(s) = surface.eval(const, s)` (or `eval(s, const)`) so it
/// is directly evaluable at the *original* edge parameter `t` where `s = offset + scale·t` —
/// exact for `Line`/`Circle`/`Ellipse` when `scale` is `±1` (the unit-speed convention every
/// primitive in this kernel uses for its own seam p-curves, W1-E); `Nurbs` and any non-unit-speed
/// input pass through unreparametrized (documented limitation).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn face_surface(body: &Body, f: FaceId, new_surface_map: &HashMap<FaceId, Surface>) -> Result<Surface, KernelError> {
    if let Some(s) = new_surface_map.get(&f) {
        return Ok(s.clone());
    }
    let fd = body.faces.get(f).ok_or_else(|| KernelError::MissingEntity("face".into()))?;
    Ok(body.surfaces.get(fd.surface).ok_or_else(|| KernelError::MissingEntity("surface".into()))?.clone())
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn make_edge_entry(body: &mut Body, curve: semio_framework_3d_brep_representation::arena::Curve3Id, range: (f64, f64), v0: VertexId, v1: VertexId, tol: Tol, rec: &mut OpRecorder) -> EdgeId {
    semio_framework_3d_brep_construction::euler::make_edge(body, curve, range, v0, v1, tol, rec)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn is_planar_only(body: &Body, solid: SolidId) -> bool {
    body.solid_faces(solid).iter().all(|&f| body.faces.get(f).and_then(|fd| body.surfaces.get(fd.surface)).is_some_and(|s| matches!(s, Surface::Plane { .. })))
}

// #endregion 🔖️Topology

// #region 🔖️OffsetSolid

/// ↔️ Uniform solid offset (positive expands, negative shrinks) with an explicit corner policy —
/// see [`OffsetCorner`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn offset_solid_with_corner(body: &mut Body, solid: SolidId, distance: f64, corner: OffsetCorner, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut OffsetSolidJob::new(body, solid, distance, corner)?, body, rec)
}

/// ↔️ [`offset_solid_with_corner`] with the default corner policy: `Sharp` for a planar-only solid
/// (a box), `Round` otherwise (a rolling-ball offset for solids that already carry curved faces).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn offset_solid(body: &mut Body, solid: SolidId, distance: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut OffsetSolidJob::with_default_corner(body, solid, distance)?, body, rec)
}

// #endregion 🔖️OffsetSolid

// #region 🔖️Thicken

/// ↔️ Builds a ruled surface between exact directed curve trims on a common unit parameter domain.
/// Fits both to NURBS, preserving reversed endpoints, and lofts a degree-1 `v`-direction between
/// compatible control nets. Different degrees, knot spacing or control counts refuse construction.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn ruled_surface_from_curves(c0: &Curve3, r0: (f64, f64), c1: &Curve3, r1: (f64, f64)) -> Result<Surface, KernelError> {
    let n0 = ruling_nurbs(c0, r0)?;
    let n1 = ruling_nurbs(c1, r1)?;
    if n0.controls.len() != n1.controls.len() || n0.knots.degree != n1.knots.degree || n0.knots.knots.len() != n1.knots.knots.len() || n0.knots.knots.iter().zip(&n1.knots.knots).any(|(a, b)| (a - b).abs() > 1e-12) {
        return Err(KernelError::Operation("thicken/shell: ruling curves are not control-point compatible".into()));
    }
    let v_knots = KnotVector { knots: vec![0.0, 0.0, 1.0, 1.0], degree: 1 };
    let mut controls = Vec::with_capacity(n0.controls.len());
    let mut weights = Vec::with_capacity(n0.controls.len());
    for i in 0..n0.controls.len() {
        controls.push(vec![n0.controls[i], n1.controls[i]]);
        weights.push(vec![n0.weights[i], n1.weights[i]]);
    }
    Ok(Surface::Nurbs { u_knots: n0.knots, v_knots, controls, weights })
}

/// 🪡️ Preserves directed trim endpoints while aligning exact ruling curves to one unit domain.
fn ruling_nurbs(curve: &Curve3, range: (f64, f64)) -> Result<NurbsCurve3, KernelError> {
    if !range.0.is_finite() || !range.1.is_finite() || range.0 == range.1 { return Err(KernelError::InvalidInput("Ruling curve requires a finite nonempty parameter range".into())); }
    let bounds = (range.0.min(range.1), range.0.max(range.1));
    let mut nurbs = curve.to_nurbs(bounds);
    if matches!(curve, Curve3::Nurbs { .. }) {
        let domain = nurbs.knots.domain();
        if bounds.0 < domain.0 || bounds.1 > domain.1 { return Err(KernelError::InvalidInput("Ruling trim exceeds its curve domain".into())); }
        if bounds.0 > domain.0 { nurbs = split_nurbs(&nurbs, bounds.0).1; }
        if bounds.1 < domain.1 { nurbs = split_nurbs(&nurbs, bounds.1).0; }
    }
    if range.0 > range.1 { nurbs = reverse_nurbs(&nurbs); }
    let domain = nurbs.knots.domain();
    let width = domain.1 - domain.0;
    if !width.is_finite() || width <= 0.0 { return Err(KernelError::InvalidInput("Ruling curve has an invalid knot domain".into())); }
    for knot in &mut nurbs.knots.knots { *knot = (*knot - domain.0) / width; }
    Ok(nurbs)
}

/// ↔️ Thickens a face into a solid of thickness `distance` — every surface kind, planar included,
/// builds an [`offset_face`] cap plus ruled side faces ([`build_ruled_sides`]) between the two
/// caps' boundaries (exact for a plane: the offset cap is a rigid translation and each ruled side
/// is a true planar quad between two parallel line edges, equivalent to a prism but staying on
/// this file's own analytic-offset machinery rather than the sweep module's shared prism builder).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn thicken_face(body: &mut Body, face: FaceId, distance: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut ThickenJob::new(body, face, distance)?, body, rec)
}

// #endregion 🔖️Thicken

// #region 🔖️Shell

/// ↔️ Hollow shell of `solid` with wall thickness `thickness` (fully closed — no open faces): the
/// outer shell reuses the original faces, the inner shell is `offset_solid`'s `-thickness` result
/// with every face's orientation flipped, and the two nest as `outer`/`inners` on one [`semio_framework_3d_brep_representation::topology::Solid`]
/// — exact, no boolean cut.
///
/// The `-thickness` offset is only ever a SCAFFOLD here: `offset_solid_with_corner` wraps its
/// faces in a solid of its own, and those faces are then flipped to face into the cavity. Left in
/// the body that wrapper is a solid whose outer shell integrates to −V, which
/// `validate_body`
/// reports as `shell-orientation-inward` forever after — and since `Brep::validate_gate_sync`
/// validates the whole body, it refused EVERY preview taken from that kernel, not only the shelled
/// solid (ticket `26/09/09/PROCEDURAL-3D-END-TO-END`, `🐚️box-shell-preview`: the served preview
/// reported `-4.096`, exactly the flipped inner `1.6³`, while the shelled solid itself measured the
/// correct `+3.904`). [`euler::retire_solid_scaffold`] hands the faces over and drops the wrapper.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn shell_solid(body: &mut Body, solid: SolidId, thickness: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut ShellJob::new(body, solid, thickness, &[])?, body, rec)
}

/// ↔️ Shells `solid` and leaves `open_faces` open: every non-open face gets its exact `-thickness`
/// offset counterpart (kept faces materialize detached outer and inner copies; `open_faces`
/// materialize neither, but their offset surface still trims the neighbouring inner faces exactly
/// like a full shell would); a ruled rim face closes the gap between each open face's original
/// boundary edge and its neighbour's inner offset edge. One connected shell, no boolean cut, no
/// convex hull, `Err` on any construction failure (no silent `continue`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn shell_solid_with_open_faces(body: &mut Body, solid: SolidId, thickness: f64, open_faces: &[FaceId], rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut ShellJob::new(body, solid, thickness, open_faces)?, body, rec)
}

// #endregion 🔖️Shell

// #region 🔖️Draft

/// 📐️ Rotates a planar face about the line where it meets the neutral plane, or turns a cylinder
/// whose axis is the neutral normal into the cone through the same circle on that plane, so that for
/// a positive `angle` the face moves into the material along `pull` (the mould-release taper) and out
/// of it against `pull`.
fn draft_one_surface(surface: &Surface, flipped: bool, (origin, normal): (Pnt3, Vec3), pull: Vec3, angle: f64) -> Result<Surface, KernelError> {
    let frame = match surface {
        Surface::Plane { frame } => frame,
        Surface::Cylinder { frame, radius } => {
            let along = frame.z.dot(pull);
            if frame.z.cross(normal).norm() > 1e-9 || along.abs() <= 1e-9 {
                return Err(OffsetRefusal::DraftPullDoesNotTaper.into());
            }
            let axis = frame.z * along.signum();
            let foot = frame.origin + frame.z * ((origin - frame.origin).dot(normal) / frame.z.dot(normal));
            let slope = angle.tan() * outward_distance(surface, flipped, 1.0).signum();
            let apex = foot + axis * (radius / slope);
            return Ok(Surface::Cone { frame: Frame3 { origin: apex, x: frame.x, y: frame.y, z: axis * -slope.signum() }, half_angle: angle.abs() });
        }
        _ => return Err(OffsetRefusal::DraftPullDoesNotTaper.into()),
    };
    let outward = if flipped { -frame.z } else { frame.z };
    let line = outward.cross(normal);
    if line.norm() <= 1e-9 {
        return Err(OffsetRefusal::DraftFaceParallelToNeutral.into());
    }
    let axis = line * (1.0 / line.norm());
    let sense = axis.dot(outward.cross(pull));
    if sense.abs() <= 1e-9 {
        return Err(OffsetRefusal::DraftPullDoesNotTaper.into());
    }
    let onto = solve_displacement(&[(normal, 0.0), (outward, outward.dot(frame.origin - origin))]).ok_or_else(|| KernelError::from(OffsetRefusal::DraftFaceParallelToNeutral))?;
    Ok(surface.transformed(&Affine3::rotation_about(origin + onto, axis * sense.signum(), angle)))
}

/// ↔️ Applies `angle` of draft to `faces` of `solid` about the plane through `neutral_origin` with
/// normal `neutral_normal` (per-face rotated about that plane's own intersection with the face —
/// [`draft_one_surface`]), then recomputes every adjacent edge/vertex as the exact intersection of
/// the (possibly drafted-on-both-sides) neighbouring surfaces, propagating through any chain of
/// adjacent drafted faces automatically (both surfaces of a shared edge are looked up from the
/// same substitution map).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn draft_angle(body: &mut Body, solid: SolidId, faces: &[FaceId], pull_dir: Vec3, neutral: (Pnt3, Vec3), angle_rad: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut DraftJob::new(body, solid, faces, pull_dir, neutral, angle_rad)?, body, rec)
}

// #endregion 🔖️Draft

// #region 🔖️Jobs

/// 🎨️ Fillet and chamfer, the lower crate of this one.
pub use semio_framework_3d_brep_offset_blend as blend;

#[path = "🚫️refusal/🦀️.rs"]
mod refusal;
pub use refusal::{OffsetAdjustment, OffsetRefusal};

#[path = "🧭️supports/🦀️.rs"]
mod supports;
use supports::{carried_pcurve, has_sharp_edge, line_or_circle, meet, tangent_at};

#[path = "🔷️convex/🦀️.rs"]
mod convex;
use convex::{planar_solid, ConvexPlanes};

#[path = "⏱️jobs/🦀️.rs"]
mod jobs;
pub use jobs::{ClosedShellJob, DraftJob, OffsetFaceJob, OffsetSolidJob, OpenShellJob, ReshapedShellJob, ShellJob, ThickenJob};

// #endregion 🔖️Jobs

// #region 🔖️Tests

#[cfg(test)]
pub(crate) use semio_framework_3d_testing_support as test_support;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/⚖️law/🦀️.rs"]
mod law_tests;

// #endregion 🔖️Tests

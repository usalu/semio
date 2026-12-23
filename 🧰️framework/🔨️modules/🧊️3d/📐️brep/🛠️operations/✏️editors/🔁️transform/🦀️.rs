//! 🔁 Exact affine transformation of B-Rep topology: `transform_solid`/`transform_face`/
//! `transform_wire` deep-copy the reachable topology graph into fresh entities (new
//! [`semio_framework_3d_brep_representation::topology::history::PersistentLabel`]s, recorded generated), transforming every
//! geometric support ([`Curve3`]/[`Surface`]) via [`Affine3`]. A p-curve ([`Curve2`]) lives in the face's own parameter space
//! and stays unchanged, except on a plane whose mapped axes are no longer orthonormal: persistence keeps only a plane's
//! origin and normal, so the frame is made orthonormal again and the plane's p-curves are mapped into it. `transform_solid_in_place`
//! is the same map applied destructively to the existing entities instead, recording them modified.
//! `copy_solid` is `transform_solid` with [`Affine3::IDENTITY`] — a duplicate with a fresh identity.
//!
//! Lane W1-B of ticket 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME, replacing the former
//! tessellate→translate-mesh-vertices→`solid_from_triangle_soup` round trip (audit §6.2) with an
//! exact topology-preserving transform: face count, edge count, and analytic surface kind are all
//! preserved (or, under a non-similarity map, converted once to the equivalent exact NURBS by
//! `Curve3`/`Surface::transformed` themselves — never by resampling this module's own topology
//! walk).

use std::collections::HashMap;
use crate::staged::Rung;

use {crate::euler::{add_face, add_shell, add_solid, make_edge, make_vertex}, semio_framework_3d_brep_representation::topology::make_loop};
use semio_framework_3d_brep_representation::topology::Wire;
use semio_framework_3d_brep_representation::arena::{ArenaId, Curve2Id, Curve3Id, EdgeId, FaceId, LoopId, ShellId, SolidId, SurfaceId, VertexId};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_curve::{Curve2, Curve3};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::{Affine3, Frame3};
use semio_framework_3d_brep_vector::{Pnt2, Vec2};

// #region 🔖️Validate

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn require_solid(body: &Body, solid: SolidId) -> Result<(), KernelError> {
    if body.solids.get(solid).is_some() {
        Ok(())
    } else {
        Err(KernelError::MissingEntity(format!("solid {solid}")))
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn require_face(body: &Body, face: FaceId) -> Result<(), KernelError> {
    if body.faces.get(face).is_some() {
        Ok(())
    } else {
        Err(KernelError::MissingEntity(format!("face {face}")))
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn placeholder_face() -> FaceId {
    ArenaId::from_raw(0, 0)
}

// #endregion 🔖️Validate

// #region 🔖️Refusal
#[path = "🚫️refusal/🦀️.rs"]
mod refusal;
pub use refusal::TransformRefusal;

/// 🧭️ Refuses a circle or ellipse whose non-similarity image has no rational conic recipe.
pub fn require_representable_curve(curve: &Curve3, map: &Affine3) -> Result<(), KernelError> {
    let conic = matches!(curve, Curve3::Circle { .. } | Curve3::Ellipse { .. });
    if conic && map.is_similarity().is_none() && curve.affine_conic_recipe(*map).is_none() {
        return Err(TransformRefusal::UnrepresentableScale.into());
    }
    Ok(())
}

/// 🧭️ Refuses, before anything is built, the edges a non-similarity map could not convert.
fn require_representable(body: &Body, faces: &[FaceId], wire_edges: &[EdgeId], map: &Affine3) -> Result<(), KernelError> {
    if map.is_similarity().is_some() {
        return Ok(());
    }
    let mut edges = wire_edges.to_vec();
    for &face in faces {
        edges.extend(body.face_coedges(face).into_iter().filter_map(|coedge| body.coedges.get(coedge)).map(|coedge| coedge.edge));
    }
    for edge in edges {
        if let Some(curve) = body.edges.get(edge).and_then(|edge| body.curves3.get(edge.curve)) {
            require_representable_curve(curve, map)?;
        }
    }
    Ok(())
}

/// 📏️ Twice the largest axial parameter the trims of the cylinder and cone faces among `faces` reach.
fn axial_extent(body: &Body, faces: &[FaceId]) -> f64 {
    let mut extent: f64 = 0.0;
    for &face in faces {
        let Some(Surface::Cylinder { frame, .. } | Surface::Cone { frame, .. }) = body.faces.get(face).and_then(|face| body.surfaces.get(face.surface)) else { continue };
        for edge in body.face_coedges(face).into_iter().filter_map(|coedge| body.coedges.get(coedge)).filter_map(|coedge| body.edges.get(coedge.edge)) {
            let Some(curve) = body.curves3.get(edge.curve) else { continue };
            for step in 0..=16 {
                let point = curve.eval(edge.range.0 + (edge.range.1 - edge.range.0) * f64::from(step) / 16.0);
                extent = extent.max(2.0 * ((point - frame.origin).dot(frame.z) / frame.z.norm_sq()).abs());
            }
        }
    }
    extent
}

// #endregion 🔖️Refusal

// #region 🔖️PlaneParameters

/// 🧷️ A linear map of a face's `(u, v)` parameters, by rows.
type ParameterMap = [[f64; 2]; 2];

/// 📐️ `surface` with an orthonormal frame where it is a plane whose axes a map has stretched or skewed, and the map that
/// takes its old `(u, v)` to the new ones.
fn orthonormal_plane(surface: Surface) -> (Surface, Option<ParameterMap>) {
    let Surface::Plane { frame } = surface else { return (surface, None) };
    let (x, y) = (frame.x, frame.y);
    if (x.dot(x) - 1.0).abs() <= 1e-12 && (y.dot(y) - 1.0).abs() <= 1e-12 && x.dot(y).abs() <= 1e-12 {
        return (Surface::Plane { frame }, None);
    }
    let (Some(u), Some(normal)) = (x.normalized(), x.cross(y).normalized()) else { return (Surface::Plane { frame }, None) };
    let v = normal.cross(u);
    (Surface::Plane { frame: Frame3 { origin: frame.origin, x: u, y: v, z: normal } }, Some([[x.dot(u), y.dot(u)], [x.dot(v), y.dot(v)]]))
}

/// 🌀️ The exact image of a p-curve under `map` (positive determinant) and the shift its parameter takes: a conic
/// `c + M (cos t, sin t)` is `c + R(α) diag(a, b) (cos(t + θ), sin(t + θ))` by the singular values of `M`.
fn mapped_curve2(curve: &Curve2, map: ParameterMap) -> (Curve2, f64) {
    let [[a, b], [c, d]] = map;
    let point = |p: Pnt2| Pnt2::new(a * p.x + b * p.y, c * p.x + d * p.y);
    let conic = |center: Pnt2, x: Vec2, major: f64, minor: f64| {
        let (first, second) = (x * major, x.perp() * minor);
        let (p, q, r, s) = (a * first.x + b * first.y, a * second.x + b * second.y, c * first.x + d * first.y, c * second.x + d * second.y);
        let (e, f, g, h) = ((p + s) * 0.5, (p - s) * 0.5, (r + q) * 0.5, (r - q) * 0.5);
        let (sum, difference) = (e.hypot(h), f.hypot(g));
        let (first_angle, second_angle) = (g.atan2(f), h.atan2(e));
        let (turn, shift) = ((second_angle + first_angle) * 0.5, (second_angle - first_angle) * 0.5);
        let (major, minor) = (sum + difference, sum - difference);
        if difference <= 1e-12 * sum {
            (Curve2::Circle { center: point(center), radius: major }, turn + shift)
        } else {
            (Curve2::Ellipse { center: point(center), x_axis: Vec2::new(turn.cos(), turn.sin()), major_radius: major, minor_radius: minor }, shift)
        }
    };
    match curve {
        Curve2::Line { origin, dir } => (Curve2::Line { origin: point(*origin), dir: Vec2::new(a * dir.x + b * dir.y, c * dir.x + d * dir.y) }, 0.0),
        Curve2::Circle { center, radius } => conic(*center, Vec2::new(1.0, 0.0), *radius, *radius),
        Curve2::Ellipse { center, x_axis, major_radius, minor_radius } => conic(*center, x_axis.normalized().unwrap_or(Vec2::new(1.0, 0.0)), *major_radius, *minor_radius),
        Curve2::Nurbs { knots, controls, weights } => (Curve2::Nurbs { knots: knots.clone(), controls: controls.iter().map(|&p| point(p)).collect(), weights: weights.clone() }, 0.0),
    }
}

// #endregion 🔖️PlaneParameters

// #region 🔖️DeepCopy

/// 🔁 Every id-remap cache a deep copy walk threads through, so shared geometry (two edges built
/// from the same [`Curve3Id`], two faces sharing a [`Curve2Id`] — not possible today but harmless
/// to support) is transformed exactly once and every reference to it repoints consistently.
#[derive(Default)]
struct CopyCtx {
    vertices: HashMap<VertexId, VertexId>,
    curves3: HashMap<Curve3Id, Curve3Id>,
    curves2: HashMap<Curve2Id, (Curve2Id, f64)>,
    surfaces: HashMap<SurfaceId, (SurfaceId, Option<ParameterMap>)>,
    edges: HashMap<EdgeId, EdgeId>,
    axial_extent: f64,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_curve3(body: &mut Body, ctx: &mut CopyCtx, old: Curve3Id, map: &Affine3) -> Curve3Id {
    if let Some(&id) = ctx.curves3.get(&old) {
        return id;
    }
    let curve = body.curves3.get(old).expect("live curve3").clone();
    let id = body.curves3.insert(curve.transformed(map));
    ctx.curves3.insert(old, id);
    id
}

/// 🔁 A fresh copy of a p-curve, mapped by its plane's `parameters` when the plane was made orthonormal again, and the
/// shift of its parameter.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_curve2(body: &mut Body, ctx: &mut CopyCtx, old: Curve2Id, parameters: Option<ParameterMap>) -> (Curve2Id, f64) {
    if let Some(&copied) = ctx.curves2.get(&old) {
        return copied;
    }
    let curve = body.curves2.get(old).expect("live curve2");
    let (curve, shift) = parameters.map_or_else(|| (curve.clone(), 0.0), |parameters| mapped_curve2(curve, parameters));
    let copied = (body.curves2.insert(curve), shift);
    ctx.curves2.insert(old, copied);
    copied
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_surface(body: &mut Body, ctx: &mut CopyCtx, old: SurfaceId, map: &Affine3) -> (SurfaceId, Option<ParameterMap>) {
    if let Some(&copied) = ctx.surfaces.get(&old) {
        return copied;
    }
    let (surface, parameters) = orthonormal_plane(body.surfaces.get(old).expect("live surface").transformed_over(map, ctx.axial_extent));
    let copied = (body.surfaces.insert(surface), parameters);
    ctx.surfaces.insert(old, copied);
    copied
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_vertex(body: &mut Body, ctx: &mut CopyCtx, old: VertexId, map: &Affine3, tol_scale: f64, rec: &mut OpRecorder) -> VertexId {
    if let Some(&id) = ctx.vertices.get(&old) {
        return id;
    }
    let v = body.vertices.get(old).expect("live vertex").clone();
    let id = make_vertex(body, map.apply_point(v.position), v.tol.scaled(tol_scale), rec);
    ctx.vertices.insert(old, id);
    id
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_edge(body: &mut Body, ctx: &mut CopyCtx, old: EdgeId, map: &Affine3, tol_scale: f64, rec: &mut OpRecorder) -> EdgeId {
    if let Some(&id) = ctx.edges.get(&old) {
        return id;
    }
    let e = body.edges.get(old).expect("live edge").clone();
    let curve = copy_curve3(body, ctx, e.curve, map);
    let v0 = copy_vertex(body, ctx, e.v0, map, tol_scale, rec);
    let v1 = copy_vertex(body, ctx, e.v1, map, tol_scale, rec);
    let id = make_edge(body, curve, e.range, v0, v1, e.tol.scaled(tol_scale), rec);
    ctx.edges.insert(old, id);
    id
}

/// 🔁 Deep-copies one loop's coedge ring, transforming its edges/p-curves via [`copy_edge`]/
/// [`copy_curve2`] and preserving each coedge's own `forward`/`prange`. [`make_loop`] doesn't
/// accept p-curve data, so this builds the ring first and patches `pcurve`/`prange` back onto the
/// coedges it returns — safe because `make_loop` inserts coedges in `members` order, and
/// [`Body::loop_coedges`] walks the ring starting from that same first coedge.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_loop(body: &mut Body, ctx: &mut CopyCtx, old_loop: LoopId, map: &Affine3, parameters: Option<ParameterMap>, tol_scale: f64, rec: &mut OpRecorder) -> LoopId {
    let old_coedges = body.loop_coedges(old_loop);
    let mut members = Vec::with_capacity(old_coedges.len());
    let mut pcurves = Vec::with_capacity(old_coedges.len());
    for &cid in &old_coedges {
        let c = body.coedges.get(cid).expect("live coedge").clone();
        let edge = copy_edge(body, ctx, c.edge, map, tol_scale, rec);
        members.push((edge, c.forward));
        let copied = c.pcurve.map(|pc| copy_curve2(body, ctx, pc, parameters));
        let shift = copied.map_or(0.0, |(_, shift)| shift);
        pcurves.push((copied.map(|(id, _)| id), (c.prange.0 + shift, c.prange.1 + shift)));
    }
    let new_loop = make_loop(body, placeholder_face(), &members);
    let new_coedges = body.loop_coedges(new_loop);
    for (&cid, (pcurve, prange)) in new_coedges.iter().zip(pcurves) {
        if let Some(coedge) = body.coedges.get_mut(cid) {
            coedge.pcurve = pcurve;
            coedge.prange = prange;
        }
    }
    new_loop
}

/// 🔁 Deep-copies one face: surface, outer/inner loops, and (per this module's header) flips
/// `flipped` under a reflection (`det(map) < 0`) — a reflected surface's `x × y` handedness flips
/// (see `Surface::transformed`/`Frame3::transformed`), so keeping the SAME outward-normal side of
/// the solid requires this compensating flip at the topology level.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_face(body: &mut Body, ctx: &mut CopyCtx, old_face: FaceId, map: &Affine3, tol_scale: f64, rec: &mut OpRecorder) -> FaceId {
    let f = body.faces.get(old_face).expect("live face").clone();
    let (surface, parameters) = copy_surface(body, ctx, f.surface, map);
    let outer = f.outer.map(|l| copy_loop(body, ctx, l, map, parameters, tol_scale, rec));
    let inners: Vec<LoopId> = f.inners.iter().map(|&l| copy_loop(body, ctx, l, map, parameters, tol_scale, rec)).collect();
    let flipped = if map.determinant() < 0.0 { !f.flipped } else { f.flipped };
    let new_face = add_face(body, surface, outer, inners.clone(), flipped, f.tol.scaled(tol_scale), rec);
    if let Some(o) = outer {
        body.loops.get_mut(o).expect("just inserted").face = new_face;
    }
    for l in inners {
        body.loops.get_mut(l).expect("just inserted").face = new_face;
    }
    new_face
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_shell(body: &mut Body, ctx: &mut CopyCtx, old_shell: ShellId, map: &Affine3, tol_scale: f64, rec: &mut OpRecorder) -> ShellId {
    let s = body.shells.get(old_shell).expect("live shell").clone();
    let faces: Vec<FaceId> = s.faces.iter().map(|&f| copy_face(body, ctx, f, map, tol_scale, rec)).collect();
    add_shell(body, faces, rec)
}

// #endregion 🔖️DeepCopy

// #region 🔖️Api

/// 🔁 Produces a NEW solid: every reachable vertex/edge/coedge/p-curve/loop/face/shell is deep
/// copied into fresh entities (fresh `PersistentLabel`s, all recorded generated in `rec`'s
/// [`semio_framework_3d_brep_representation::topology::history::OpDelta`]), with every geometric support transformed by `map`
/// and every tolerance scaled by `map.max_singular_value()`. Face count and edge count are exactly
/// preserved; each face's surface stays its own analytic kind under a similarity `map`, else
/// converts once to the exact equivalent NURBS ([`Surface::transformed`]). The original solid is
/// untouched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn transform_solid(body: &mut Body, solid: SolidId, map: &Affine3, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    require_solid(body, solid)?;
    require_representable(body, &body.solid_faces(solid), &[], map)?;
    let tol_scale = map.max_singular_value();
    let mut ctx = CopyCtx { axial_extent: axial_extent(body, &body.solid_faces(solid)), ..CopyCtx::default() };
    let s = body.solids.get(solid).expect("live solid").clone();
    let outer = copy_shell(body, &mut ctx, s.outer, map, tol_scale, rec);
    let inners: Vec<ShellId> = s.inners.iter().map(|&sh| copy_shell(body, &mut ctx, sh, map, tol_scale, rec)).collect();
    Ok(add_solid(body, outer, inners, rec))
}

/// 🐚️ Copies and transforms an open or closed shell while preserving its shared topology.
pub fn transform_shell(body: &mut Body, shell: ShellId, map: &Affine3, rec: &mut OpRecorder) -> Result<ShellId, KernelError> {
    if body.shells.get(shell).is_none() { return Err(KernelError::MissingEntity(format!("shell {shell}"))); }
    require_representable(body, &body.shell_faces(shell), &[], map)?;
    let mut ctx = CopyCtx { axial_extent: axial_extent(body, &body.shell_faces(shell)), ..CopyCtx::default() };
    Ok(copy_shell(body, &mut ctx, shell, map, map.max_singular_value(), rec))
}

/// 🔁 A duplicate of `solid` with independent identity — [`transform_solid`] under
/// [`Affine3::IDENTITY`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn copy_solid(body: &mut Body, solid: SolidId, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    transform_solid(body, solid, &Affine3::IDENTITY, rec)
}

impl Rung for FaceCopier {
    fn release(&mut self) -> bool {
        let ctx = &mut self.ctx;
        ctx.vertices.release() || ctx.curves3.release() || ctx.curves2.release() || ctx.surfaces.release() || ctx.edges.release() || self.faces.release()
    }
}

/// 🧩️ Copies faces one at a time while sharing copied edges and vertices between adjacent faces — a
/// detached copy of kept faces whose adjacent copies stay stitched together.
#[derive(Default)]
pub struct FaceCopier {
    ctx: CopyCtx,
    faces: Vec<FaceId>,
}

impl FaceCopier {
    /// 🧩️ Copies `face` as the next member of the shared copy.
    pub fn copy(&mut self, body: &mut Body, face: FaceId, rec: &mut OpRecorder) -> Result<(), KernelError> {
        require_face(body, face)?;
        self.faces.push(copy_face(body, &mut self.ctx, face, &Affine3::IDENTITY, 1.0, rec));
        Ok(())
    }

    /// 🧩️ The copies made so far, in copy order.
    pub fn faces(&self) -> &[FaceId] {
        &self.faces
    }

    /// 🪪️ The copy of source `edge`, if a copied face used it.
    pub fn edge(&self, edge: EdgeId) -> Option<EdgeId> {
        self.ctx.edges.get(&edge).copied()
    }

    /// 🪪️ The copy of source `vertex`, if a copied face used it.
    pub fn vertex(&self, vertex: VertexId) -> Option<VertexId> {
        self.ctx.vertices.get(&vertex).copied()
    }
}

/// 🔁 Produces a NEW, detached face (not attached to any shell/solid) — the same deep-copy-and-
/// transform as one face inside [`transform_solid`], usable standalone for a bare
/// [`semio_framework_3d_brep_representation::topology::Face`] handle.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn transform_face(body: &mut Body, face: FaceId, map: &Affine3, rec: &mut OpRecorder) -> Result<FaceId, KernelError> {
    require_face(body, face)?;
    require_representable(body, &[face], &[], map)?;
    let tol_scale = map.max_singular_value();
    let mut ctx = CopyCtx { axial_extent: axial_extent(body, &[face]), ..CopyCtx::default() };
    Ok(copy_face(body, &mut ctx, face, map, tol_scale, rec))
}

/// 🔁 [`copy_edge`] for an edge no face uses: a conic under a map that is no similarity is restated over its own trim, so
/// the edge's range stays the new curve's domain even where the arc runs past a whole turn or starts below zero.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn copy_wire_edge(body: &mut Body, ctx: &mut CopyCtx, old: EdgeId, map: &Affine3, tol_scale: f64, rec: &mut OpRecorder) -> EdgeId {
    let e = body.edges.get(old).expect("live edge").clone();
    let curve = body.curves3.get(e.curve).expect("live curve3");
    if !matches!(curve, Curve3::Circle { .. } | Curve3::Ellipse { .. }) || map.is_similarity().is_some() {
        return copy_edge(body, ctx, old, map, tol_scale, rec);
    }
    let nurbs = curve.to_nurbs(e.range);
    let range = nurbs.knots.domain();
    let image = Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights }.transformed(map);
    let curve = body.curves3.insert(image);
    let v0 = copy_vertex(body, ctx, e.v0, map, tol_scale, rec);
    let v1 = copy_vertex(body, ctx, e.v1, map, tol_scale, rec);
    let id = make_edge(body, curve, range, v0, v1, e.tol.scaled(tol_scale), rec);
    ctx.edges.insert(old, id);
    id
}

/// 🔁 Produces a NEW [`Wire`]: every member edge (and its endpoint vertices) deep copied and
/// transformed, preserving orientation and open/closed-ness. Wires are ephemeral (engine-level,
/// not yet bound to a face), so unlike [`transform_face`] there is no p-curve to carry.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn transform_wire(body: &mut Body, wire: &Wire, map: &Affine3, rec: &mut OpRecorder) -> Result<Wire, KernelError> {
    let edges: Vec<EdgeId> = wire.members.iter().map(|&(edge, _)| edge).collect();
    require_representable(body, &[], &edges, map)?;
    let tol_scale = map.max_singular_value();
    let mut ctx = CopyCtx::default();
    let members: Vec<(EdgeId, bool)> = wire.members.iter().map(|&(e, forward)| (copy_wire_edge(body, &mut ctx, e, map, tol_scale, rec), forward)).collect();
    let vertices: Vec<VertexId> = wire.vertices.iter().map(|&v| copy_vertex(body, &mut ctx, v, map, tol_scale, rec)).collect();
    Ok(Wire { members, vertices, closed: wire.closed })
}

/// 🔁 The same affine transform as [`transform_solid`], applied DESTRUCTIVELY to `solid`'s
/// existing vertices/curves/surfaces/tolerances instead of copying — every touched entity is
/// recorded modified (never generated) in `rec`. Topology (which vertex/edge/face/shell an id
/// refers to) is unchanged; only geometry and tolerance move.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn transform_solid_in_place(body: &mut Body, solid: SolidId, map: &Affine3, rec: &mut OpRecorder) -> Result<(), KernelError> {
    require_solid(body, solid)?;
    require_representable(body, &body.solid_faces(solid), &[], map)?;
    let tol_scale = map.max_singular_value();
    let reflecting = map.determinant() < 0.0;
    let solid_faces = body.solid_faces(solid);
    let extent = axial_extent(body, &solid_faces);
    let mut seen_vertices = std::collections::HashSet::new();
    let mut seen_curves3 = std::collections::HashSet::new();
    let mut surfaces = HashMap::new();
    let mut seen_curves2 = HashMap::new();
    for face_id in solid_faces {
        let (surface_id, label) = {
            let f = body.faces.get(face_id).expect("live face");
            (f.surface, f.label)
        };
        let parameters = *surfaces.entry(surface_id).or_insert_with(|| {
            let (surface, parameters) = orthonormal_plane(body.surfaces.get(surface_id).expect("live surface").transformed_over(map, extent));
            *body.surfaces.get_mut(surface_id).expect("live surface") = surface;
            parameters
        });
        if reflecting {
            let f = body.faces.get_mut(face_id).expect("live face");
            f.flipped = !f.flipped;
        }
        {
            let f = body.faces.get_mut(face_id).expect("live face");
            f.tol = f.tol.scaled(tol_scale);
        }
        rec.record_modified(label);
        for coedge_id in body.face_coedges(face_id) {
            let (edge_id, pcurve) = body.coedges.get(coedge_id).map(|coedge| (coedge.edge, coedge.pcurve)).expect("live coedge");
            if let (Some(parameters), Some(pcurve)) = (parameters, pcurve) {
                let shift = *seen_curves2.entry(pcurve).or_insert_with(|| {
                    let (curve, shift) = mapped_curve2(body.curves2.get(pcurve).expect("live curve2"), parameters);
                    *body.curves2.get_mut(pcurve).expect("live curve2") = curve;
                    shift
                });
                let coedge = body.coedges.get_mut(coedge_id).expect("live coedge");
                coedge.prange = (coedge.prange.0 + shift, coedge.prange.1 + shift);
            }
            let e = body.edges.get(edge_id).expect("live edge").clone();
            if seen_curves3.insert(e.curve) {
                let curve = body.curves3.get(e.curve).expect("live curve3").clone();
                *body.curves3.get_mut(e.curve).expect("live curve3") = curve.transformed(map);
            }
            {
                let edge = body.edges.get_mut(edge_id).expect("live edge");
                edge.tol = edge.tol.scaled(tol_scale);
            }
            rec.record_modified(e.label);
            for &vertex_id in &[e.v0, e.v1] {
                if seen_vertices.insert(vertex_id) {
                    let (position, label, tol) = {
                        let v = body.vertices.get(vertex_id).expect("live vertex");
                        (v.position, v.label, v.tol)
                    };
                    let v = body.vertices.get_mut(vertex_id).expect("live vertex");
                    v.position = map.apply_point(position);
                    v.tol = tol.scaled(tol_scale);
                    rec.record_modified(label);
                }
            }
        }
    }
    Ok(())
}

// #endregion 🔖️Api

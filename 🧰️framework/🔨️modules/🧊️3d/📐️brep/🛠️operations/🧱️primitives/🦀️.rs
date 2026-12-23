//! 🧱 Analytic solid primitives: box/sphere/cylinder/cone/torus + wires/planar faces/convex hull.
//!
//! Builds closed [`Body`](semio_framework_3d_brep_representation::topology::Body) solids exclusively through
//! [`crate::euler`] editors, attaching shared [`Curve3`](semio_framework_3d_brep_curve::Curve3) /
//! [`Surface`](semio_framework_3d_brep_surface::Surface) geometry from the body's pools, with a stored [`Curve2`] p-curve on
//! every coedge. Topology: box (V=8 E=12 F=6), sphere/cylinder/cone/torus as exact analytic
//! surfaces with seam/degenerate edges (no faceting, no `segments`), convex hull as
//! coplanar-merged polygon faces (Quickhull + boundary-walk merge).
//!
//! Moved from `🧰️framework/🔨️modules/🧊️3d/📐️brep/🧱️primitives` in ticket
//! 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS wave PEEL3. Rewritten to
//! exact analytic primitives (no `segments`, no triangle-soup topology) in ticket
//! 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME wave W1-E.
//!

use semio_framework_3d_brep_representation::contract::SphericalShellBoundary;
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_PI_2, TAU};

use {crate::euler::{add_face, add_shell, add_solid, make_edge, make_vertex}, semio_framework_3d_brep_representation::topology::make_loop};
use crate::staged::{drive_face, drive_solid, Plan, Rung, StageDetail, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_representation::arena::{ArenaId, Curve2Id, EdgeId, FaceId, LoopId, SolidId, VertexId};
use semio_framework_3d_brep_curve::bspline::KnotVector;
use semio_framework_3d_brep_curve::{Curve2, Curve3};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::{Body, Wire};
#[cfg(any(test, feature = "testkit"))]
use semio_framework_3d_brep_representation::topology::Edge;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};

/// ⬡️ The most sides a regular polygon wire may have.
pub const MAXIMUM_POLYGON_SIDES: usize = 65_536;

/// ⬡️ The sides a regular polygon wire is built with: more than [`MAXIMUM_POLYGON_SIDES`] are capped there. The first step of
/// every polygon constructor.
pub fn fit_polygon_sides(sides: usize) -> (usize, Option<PrimitiveAdjustment>) {
    let used = sides.min(MAXIMUM_POLYGON_SIDES);
    (used, (used < sides).then_some(PrimitiveAdjustment::PolygonSidesCapped { sides: used }))
}

/// 🌀️ The turns a helix is built with: without pitch it overlaps itself after one turn, so one full turn is built. The first
/// step of every helix constructor.
pub fn fit_helix_turns(pitch: f64, turns: f64) -> (f64, Option<PrimitiveAdjustment>) {
    if pitch.abs() <= Tol::DEFAULT.value() && turns.abs() > 1.0 + 1e-12 {
        (turns.signum(), Some(PrimitiveAdjustment::FlatHelixSingleTurn))
    } else {
        (turns, None)
    }
}

/// ⭕️ The direction of a flat helix of exactly one turn, which is a circle and is published as one; `turns` is the fitted count.
pub fn flat_helix_circle(pitch: f64, turns: f64) -> Option<f64> {
    (pitch.abs() <= Tol::DEFAULT.value() && (turns.abs() - 1.0).abs() <= 1e-12).then(|| turns.signum())
}

/// 🪡️ Which points of a polyline become its corners, decided one point at a time so a retained job can yield between any two:
/// a point repeating the previous corner is left out, and a closed line also drops trailing corners that repeat the first.
#[derive(Clone, Copy, Debug, Default)]
pub struct PointRun {
    first: Option<[f64; 3]>,
    last: Option<[f64; 3]>,
    seen: usize,
    kept: usize,
    near_first: usize,
}

impl PointRun {
    /// ➕️ Takes the next point and says whether it is a new corner.
    pub fn push(&mut self, point: [f64; 3]) -> bool {
        let same = |other: [f64; 3]| Pnt3::new(other[0], other[1], other[2]).distance(Pnt3::new(point[0], point[1], point[2])) <= Tol::DEFAULT.value();
        self.seen += 1;
        if self.last.is_some_and(same) {
            return false;
        }
        match self.first {
            None => self.first = Some(point),
            Some(first) if same(first) => self.near_first += 1,
            Some(_) => self.near_first = 0,
        }
        self.last = Some(point);
        self.kept += 1;
        true
    }

    /// 🔢️ The corners of the line through every point taken so far.
    pub fn corners(&self, closed: bool) -> usize {
        self.kept - if closed { self.near_first } else { 0 }
    }

    /// 🔧️ How many points were left out, if any.
    pub fn adjustment(&self, closed: bool) -> Option<PrimitiveAdjustment> {
        let count = self.seen - self.corners(closed);
        (count > 0).then_some(PrimitiveAdjustment::RepeatedPointsMerged { count })
    }
}

/// 🔺 Coplanar triangles grouped by quantized plane coordinates.
pub type PlaneClusters = HashMap<(i64, i64, i64, i64), (Vec3, Vec<[usize; 3]>)>;

// #region 🔖️Helpers

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn placeholder_face() -> FaceId {
    ArenaId::from_raw(0, 0)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn require_positive(name: &str, value: f64) -> Result<(), KernelError> {
    if value <= Tol::DEFAULT.value() {
        Err(KernelError::InvalidInput(format!("{name} must be positive, got {value}")))
    } else {
        Ok(())
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn attach_face(body: &mut Body, surface_id: semio_framework_3d_brep_representation::arena::SurfaceId, members: &[(EdgeId, bool)], flipped: bool, tol: Tol, rec: &mut OpRecorder) -> FaceId {
    let outer = make_loop(body, placeholder_face(), members);
    let face = add_face(body, surface_id, Some(outer), vec![], flipped, tol, rec);
    body.loops.get_mut(outer).unwrap().face = face;
    face
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn line_edge(body: &mut Body, a: Pnt3, b: Pnt3, va: VertexId, vb: VertexId, tol: Tol, rec: &mut OpRecorder) -> EdgeId {
    let curve = body.curves3.insert(Curve3::Line { origin: a, dir: b - a });
    make_edge(body, curve, (0.0, 1.0), va, vb, tol, rec)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn plane_at(origin: Pnt3, normal: Vec3) -> Surface {
    Surface::Plane { frame: Frame3::from_normal(origin, normal).expect("plane frame") }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn finish_solid(body: &mut Body, faces: Vec<FaceId>, rec: &mut OpRecorder) -> SolidId {
    let shell = add_shell(body, faces, rec);
    add_solid(body, shell, vec![], rec)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn newell_normal(points: &[Pnt3]) -> Option<Vec3> {
    if points.len() < 3 {
        return None;
    }
    let mut n = Vec3::ZERO;
    for i in 0..points.len() {
        let p = points[i];
        let q = points[(i + 1) % points.len()];
        n.x += (p.y - q.y) * (p.z + q.z);
        n.y += (p.z - q.z) * (p.x + q.x);
        n.z += (p.x - q.x) * (p.y + q.y);
    }
    n.normalized()
}

/// 🧱 Inserts a `Curve2::Line` p-curve (`origin + dir·t`) — the common shape for every straight

/// 🧱 Inserts a `Curve2::Circle` p-curve — used where a 3D circle edge lands on a *planar* cap

/// 🧭️ Projects a planar edge curve into face coordinates while preserving its parameters.
pub fn planar_pcurve(curve: &Curve3, plane: Frame3) -> Curve2 {
    let point = |p| {
        let local = plane.to_local(p);
        Pnt2::new(local.x, local.y)
    };
    let vector = |v| {
        let local = plane.to_local_vector(v);
        Vec2::new(local.x, local.y)
    };
    let ellipse = |frame: Frame3, major_radius, minor_radius: f64| Curve2::Ellipse {
        center: point(frame.origin),
        x_axis: vector(frame.x),
        major_radius,
        minor_radius: minor_radius.copysign(plane.z.dot(frame.z)),
    };
    match curve {
        Curve3::Line { origin, dir } => Curve2::Line { origin: point(*origin), dir: vector(*dir) },
        Curve3::Circle { frame, radius } => ellipse(*frame, *radius, *radius),
        Curve3::Ellipse { frame, major_radius, minor_radius } => ellipse(*frame, *major_radius, *minor_radius),
        Curve3::Nurbs { knots, controls, weights } => Curve2::Nurbs {
            knots: knots.clone(),
            controls: controls.iter().copied().map(point).collect(),
            weights: weights.clone(),
        },
    }
}

/// 📎️ Gives each planar coedge its exact trim in the edge's original parameter range.
fn attach_planar_face_pcurves(body: &mut Body, face: FaceId, frame: Frame3, members: &[(EdgeId, bool)]) {
    let pcurves: Vec<(Curve2Id, (f64, f64))> = members
        .iter()
        .map(|&(id, _)| {
            let edge = body.edges.get(id).expect("member edge exists");
            let curve = body.curves3.get(edge.curve).expect("edge curve exists");
            (body.curves2.insert(planar_pcurve(curve, frame)), edge.range)
        })
        .collect();
    set_outer_pcurves(body, face, &pcurves);
}

/// 🧱 Stamps `pcurves` (one `(curve2, prange)` pair per coedge, in `attach_face`'s own `members`
/// order) onto `face`'s outer loop. `prange` always shares its interpolating parameter `s` with
/// the coedge's underlying [`Edge::range`] — i.e. it is *never* reversed to account for
/// `Coedge::forward` (see [`semio_framework_3d_brep_validation::check_same_parameter`], which samples both ranges with
/// the same `s`) — only reparametrized (phase/sign/offset) when the p-curve targets a different
/// surface frame than the edge's own curve.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn set_outer_pcurves(body: &mut Body, face: FaceId, pcurves: &[(Curve2Id, (f64, f64))]) {
    let outer = body.faces.get(face).and_then(|f| f.outer).expect("face has an outer loop");
    let coedges = body.loop_coedges(outer);
    debug_assert_eq!(coedges.len(), pcurves.len(), "one p-curve per coedge, in member order");
    for (&coedge_id, &(pcurve, prange)) in coedges.iter().zip(pcurves) {
        let coedge = body.coedges.get_mut(coedge_id).expect("just-created coedge");
        coedge.pcurve = Some(pcurve);
        coedge.prange = prange;
    }
}

/// 🧱 A "degenerate" edge (OCCT convention): both endpoints are the same vertex *and* the 3D
/// curve is a zero-length line — the standard closing device for a pole where the whole `u`
/// range of a periodic surface collapses to one point. Used by the Euler-characteristic tests
/// below to exclude poles from the edge count (see `w1e-primitives.md` §sphere for why the naive
/// `V−E+F` would otherwise read 0, not 2, for the sphere).
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
#[cfg(any(test, feature = "testkit"))]
pub fn is_degenerate_edge(edge: &Edge, curve: &Curve3) -> bool {
    edge.v0 == edge.v1 && matches!(curve, Curve3::Line { dir, .. } if dir.norm() < 1e-12)
}

// #endregion 🔖️Helpers

#[path = "🚫️refusal/🦀️.rs"]
mod refusal;
pub use refusal::{PrimitiveAdjustment, PrimitiveRefusal};

#[path = "🧊️analytic-solids/🦀️.rs"]
mod analytic_solids;
pub use analytic_solids::{BoxSectionDraft, SectionPolygon, PrimitiveEdge, PrimitiveTrim, SolidPrimitive};
pub(crate) use analytic_solids::make_analytic_solid;

// #region 🔖️Solids

/// 📐 The oriented analytic boundary shared by the synchronous and retained Box constructors.
pub struct BoxGeometry;

impl BoxGeometry {
    pub const EDGES: [[usize; 2]; 12] = [
        [0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6], [6, 7], [7, 4], [0, 4], [1, 5], [2, 6], [3, 7],
    ];
    pub const FACES: [[(usize, bool); 4]; 6] = [
        [(0, false), (3, false), (2, false), (1, false)],
        [(4, true), (5, true), (6, true), (7, true)],
        [(0, true), (9, true), (4, false), (8, false)],
        [(2, true), (11, true), (6, false), (10, false)],
        [(3, true), (8, true), (7, false), (11, false)],
        [(1, true), (10, true), (5, false), (9, false)],
    ];

    pub fn corners(w: f64, d: f64, h: f64) -> [Pnt3; 8] {
        [
            Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(w, 0.0, 0.0), Pnt3::new(w, d, 0.0), Pnt3::new(0.0, d, 0.0),
            Pnt3::new(0.0, 0.0, h), Pnt3::new(w, 0.0, h), Pnt3::new(w, d, h), Pnt3::new(0.0, d, h),
        ]
    }

    pub fn frame(corners: &[Pnt3; 8], face: usize) -> Frame3 {
        let (origin, normal) = [(0, -Vec3::Z), (4, Vec3::Z), (0, -Vec3::Y), (3, Vec3::Y), (0, -Vec3::X), (1, Vec3::X)][face];
        Frame3::from_normal(corners[origin], normal).expect("box face normal is an axis")
    }
}

/// 🧱 Axis-aligned box from the origin to `(w, d, h)` with six planar faces (V=8, E=12, F=6).
/// Threads the caller-owned `rec` through every euler call so the whole box's [`semio_framework_3d_brep_representation::topology::history::OpDelta`]
/// is observable after this call returns, instead of being discarded at the function boundary.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_box(body: &mut Body, w: f64, d: f64, h: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    make_analytic_solid(body, SolidPrimitive::axis_box(w, d, h), rec)
}

/// 🧱 Sphere centered at the origin: ONE analytic [`Surface::Sphere`] face, bounded by a single
/// seam edge (the u=0 half-meridian great circle from south to north pole, curve domain
/// `[-π/2, π/2]`) used twice — once at u=0, once at u=2π — plus two degenerate edges (3D curve
/// collapsed to the pole point, equal endpoint ids and a zero-length line) that close the (u,v) parameter
/// rectangle along `v=±π/2`. This is the standard OCCT-style sphere topology (chosen over the old
/// two-hemisphere-plus-equator split so there is exactly one seam, matching cylinder/cone/torus'
/// own single-seam convention) — see `w1e-primitives.md` for the coordinate-with-W1-F note.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_sphere(body: &mut Body, radius: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    make_analytic_solid(body, SolidPrimitive::sphere(radius), rec)
}

/// 🧱 Cylinder along +Z from `z=0` to `z=height`: one analytic [`Surface::Cylinder`] lateral face
/// (single seam at u=0) plus two planar caps, all four faces' coedges carrying exact p-curves.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_cylinder(body: &mut Body, radius: f64, height: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    make_analytic_solid(body, SolidPrimitive::cylinder(radius, height), rec)
}

/// 🧱 Pointed cone with base radius at `z=0` and apex at `(0,0,height)`: one analytic
/// [`Surface::Cone`] lateral face plus a planar base cap. No separate degenerate apex edge — the
/// single seam edge (base→apex) is used TWICE in the lateral loop (up, then down), both
/// traversals terminating at the shared apex vertex. This is the standard representation for a
/// full (untrimmed) cone: since the whole `u` range already collapses to the apex point at v=0
/// (radius `v·tan(half_angle)` → 0), an extra explicit degenerate edge there would just duplicate
/// what the seam's own two endpoints already express — unlike the sphere, whose TWO poles are not
/// both endpoints of the same seam edge and so each needs its own degenerate closer.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_cone(body: &mut Body, radius: f64, height: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    make_analytic_solid(body, SolidPrimitive::cone(radius, height), rec)
}

/// 🧱 Torus in the XY plane: ONE analytic [`Surface::Torus`] face, the classic "fundamental
/// polygon" identification of a torus as a square with opposite sides glued — two full-circle
/// seam edges (the u=0 meridian and the v=0 equatorial circle), each used TWICE (once per glued
/// side pair), all four coedges meeting at the single vertex `(u,v)=(0,0)`. No degenerate edges:
/// genus 1 ⇒ χ = V−E+F = 1−2+1 = 0 (the existing test's own expectation, unlike the χ=2 solids).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_torus(body: &mut Body, major: f64, minor: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    make_analytic_solid(body, SolidPrimitive::torus(major, minor), rec)
}

/// 🧱 Builds a (possibly non-convex) solid from a triangle soup — used ONLY for mesh import and
/// as [`make_convex_hull`]'s last-resort fallback (see [`merge_coplanar_triangles`], which is
/// preferred whenever the hull's planar clusters walk to a clean boundary).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn solid_from_triangle_soup(body: &mut Body, triangles: &[[Pnt3; 3]], rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    if triangles.is_empty() {
        return Err(KernelError::InvalidInput("triangle soup is empty".into()));
    }
    let tol = Tol::DEFAULT;
    let quant = |v: f64| -> i64 { (v * 1e6).round() as i64 };
    let mut key_to_idx: HashMap<(i64, i64, i64), usize> = HashMap::new();
    let mut positions: Vec<Pnt3> = Vec::new();
    let mut verts: Vec<VertexId> = Vec::new();
    for tri in triangles {
        for &p in tri {
            let key = (quant(p.x), quant(p.y), quant(p.z));
            if key_to_idx.contains_key(&key) {
                continue;
            }
            key_to_idx.insert(key, positions.len());
            positions.push(p);
            verts.push(make_vertex(body, p, tol, rec));
        }
    }
    let mut edge_map: HashMap<(usize, usize), EdgeId> = HashMap::new();
    let mut faces = Vec::with_capacity(triangles.len());
    for tri in triangles {
        let idxs = [
            *key_to_idx.get(&(quant(tri[0].x), quant(tri[0].y), quant(tri[0].z))).unwrap(),
            *key_to_idx.get(&(quant(tri[1].x), quant(tri[1].y), quant(tri[1].z))).unwrap(),
            *key_to_idx.get(&(quant(tri[2].x), quant(tri[2].y), quant(tri[2].z))).unwrap(),
        ];
        let mut members = Vec::with_capacity(3);
        for (ia, ib) in [(idxs[0], idxs[1]), (idxs[1], idxs[2]), (idxs[2], idxs[0])] {
            let key = (ia.min(ib), ia.max(ib));
            let (eid, forward) = if let Some(&existing) = edge_map.get(&key) {
                let edge = body.edges.get(existing).unwrap();
                (existing, edge.v0 == verts[ia])
            } else {
                let eid = line_edge(body, positions[ia], positions[ib], verts[ia], verts[ib], tol, rec);
                edge_map.insert(key, eid);
                (eid, true)
            };
            members.push((eid, forward));
        }
        let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalized().unwrap_or(Vec3::Z);
        let surface = body.surfaces.insert(plane_at(tri[0], normal));
        faces.push(attach_face(body, surface, &members, false, tol, rec));
    }
    Ok(finish_solid(body, faces, rec))
}

/// 🧱 Phase indices of a [`MergeCoplanarJob`] plan.
const COPLANAR_ADMIT: usize = 0;
const COPLANAR_FACES: usize = 1;
const COPLANAR_ADJACENCY: usize = 2;
const COPLANAR_ROOTS: usize = 3;
const COPLANAR_GROUPS: usize = 4;
const COPLANAR_BUILD: usize = 5;

/// 🧱 Resumable [`merge_coplanar_planar_faces`]: one unit admits the solid, one per face reads its polygon, one per face joins
/// it with its coplanar neighbours, one collects the groups, one per group walks its boundary, one per merged outline builds
/// its face and one closes the solid. Its result is the merged solid, or the input solid itself when the solid is not of that
/// kind or nothing merges.
pub struct MergeCoplanarJob {
    solid: SolidId,
    tol: f64,
    faces: Vec<FaceId>,
    polygons: Vec<Vec<VertexId>>,
    frames: Vec<Frame3>,
    extent: f64,
    owner: HashMap<(VertexId, VertexId), usize>,
    group: Vec<usize>,
    roots: Vec<usize>,
    group_roots: Vec<usize>,
    members: Vec<Vec<usize>>,
    merged_any: bool,
    outlines: Vec<(Vec<Vec<VertexId>>, usize)>,
    vertex_ids: HashMap<VertexId, VertexId>,
    edge_map: HashMap<(VertexId, VertexId), EdgeId>,
    built: Vec<FaceId>,
    detail: StageDetail,
    plan: Plan,
}

/// 🧱 The root of `i`'s group, halving the path on the way.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn group_root(group: &mut [usize], mut i: usize) -> usize {
    while group[i] != i {
        group[i] = group[group[i]];
        i = group[i];
    }
    i
}

impl MergeCoplanarJob {
    /// 🧱 Plans the merge of `solid`'s coplanar faces; nothing is read before the first unit.
    pub fn new(solid: SolidId, tol: f64) -> Self {
        let plan = Plan::new(&[("merge-admit", 1), ("merge-faces", 0), ("merge-adjacency", 0), ("merge-roots", 1), ("merge-groups", 0), ("merge-build", 0), ("merge-close", 1)]);
        Self { solid, tol, faces: Vec::new(), polygons: Vec::new(), frames: Vec::new(), extent: 1.0, owner: HashMap::new(), group: Vec::new(), roots: Vec::new(), group_roots: Vec::new(), members: Vec::new(), merged_any: false, outlines: Vec::new(), vertex_ids: HashMap::new(), edge_map: HashMap::new(), built: Vec::new(), detail: StageDetail::default(), plan }
    }

    /// 🏁️ Ends the job with the input solid: there is nothing to merge.
    fn unchanged(&mut self) -> StageStep {
        self.plan.settle();
        StageStep::Done(StageOutput::Solid(self.solid))
    }

    /// 🧱 Reads the polygon of one face; `false` when the face is not a hole-free plane face with straight edges wound about its normal.
    fn outline(&mut self, body: &Body, face: FaceId) -> bool {
        let Some(data) = body.faces.get(face) else { return false };
        let (Some(outer), true, false) = (data.outer, data.inners.is_empty(), data.flipped) else { return false };
        let Some(Surface::Plane { frame }) = body.surfaces.get(data.surface).cloned() else { return false };
        let mut polygon = Vec::new();
        for coedge in body.loop_coedges(outer) {
            let Some(edge) = body.coedges.get(coedge).and_then(|c| body.edges.get(c.edge)) else { return false };
            if !matches!(body.curves3.get(edge.curve), Some(Curve3::Line { .. })) {
                return false;
            }
            let Some((start, _)) = body.coedge_endpoints(coedge) else { return false };
            polygon.push(start);
        }
        let points: Option<Vec<Pnt3>> = polygon.iter().map(|&v| body.vertices.get(v).map(|vertex| vertex.position)).collect();
        let Some(normal) = points.and_then(|points| newell_normal(&points)) else { return false };
        if normal.dot(frame.z) <= 0.0 {
            return false;
        }
        let index = self.polygons.len();
        for i in 0..polygon.len() {
            self.owner.insert((polygon[i], polygon[(i + 1) % polygon.len()]), index);
        }
        self.extent = polygon.iter().filter_map(|&v| body.vertices.get(v)).map(|vertex| vertex.position.to_vec().norm()).fold(self.extent, f64::max);
        self.polygons.push(polygon);
        self.frames.push(frame);
        true
    }

    /// 🧱 Joins face `index` with every coplanar face across one of its edges.
    fn join(&mut self, index: usize) {
        let offset_tol = self.tol.max(1e-7 * self.extent);
        let polygon = &self.polygons[index];
        for i in 0..polygon.len() {
            let Some(&other) = self.owner.get(&(polygon[(i + 1) % polygon.len()], polygon[i])) else { continue };
            if other != index && self.frames[index].z.dot(self.frames[other].z) > 1.0 - 1e-9 && (self.frames[other].origin - self.frames[index].origin).dot(self.frames[index].z).abs() <= offset_tol {
                let (a, b) = (group_root(&mut self.group, index), group_root(&mut self.group, other));
                self.group[a.max(b)] = a.min(b);
            }
        }
    }

    /// 🧱 Turns the group rooted at `root` into one outline, or keeps its faces as they are.
    fn outline_group(&mut self, body: &Body, root: usize) {
        let members = std::mem::take(&mut self.members[root]);
        if members.len() > 1 {
            let mut next: HashMap<VertexId, VertexId> = HashMap::new();
            let mut boundary_edges = 0usize;
            for &member in &members {
                let polygon = &self.polygons[member];
                for i in 0..polygon.len() {
                    let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
                    if self.owner.get(&(b, a)).is_some_and(|other| self.roots[*other] == root) {
                        continue;
                    }
                    boundary_edges += 1;
                    next.insert(a, b);
                }
            }
            if let Some(loops) = boundary_loops(body, &next, boundary_edges, self.frames[members[0]].z) {
                self.merged_any = true;
                self.outlines.push((loops, members[0]));
                return;
            }
        }
        self.outlines.extend(members.into_iter().map(|member| (vec![self.polygons[member].clone()], member)));
    }

    /// 🧱 Builds the face of outline `index`, sharing the vertices and edges of the faces built before it.
    fn build(&mut self, body: &mut Body, index: usize, rec: &mut OpRecorder) -> Result<(), KernelError> {
        let tolerance = Tol::DEFAULT;
        let (loops, representative) = &self.outlines[index];
        let mut loop_members: Vec<Vec<(EdgeId, bool)>> = Vec::with_capacity(loops.len());
        let mut origin = None;
        for outline in loops {
            let mut points = Vec::with_capacity(outline.len());
            for &v in outline {
                points.push(body.vertices.get(v).map(|vertex| vertex.position).ok_or_else(|| KernelError::MissingEntity(format!("vertex {v}")))?);
            }
            origin.get_or_insert(points[0]);
            let mut news = Vec::with_capacity(outline.len());
            for (&old, &point) in outline.iter().zip(&points) {
                news.push(*self.vertex_ids.entry(old).or_insert_with(|| make_vertex(body, point, tolerance, rec)));
            }
            let mut members = Vec::with_capacity(outline.len());
            for i in 0..outline.len() {
                let j = (i + 1) % outline.len();
                let key = (outline[i].min(outline[j]), outline[i].max(outline[j]));
                members.push(match self.edge_map.get(&key) {
                    Some(&existing) => (existing, body.edges.get(existing).is_some_and(|edge| edge.v0 == news[i])),
                    None => {
                        let edge = line_edge(body, points[i], points[j], news[i], news[j], tolerance, rec);
                        self.edge_map.insert(key, edge);
                        self.detail.edges.push(edge);
                        (edge, true)
                    }
                });
            }
            loop_members.push(members);
        }
        let frame = Frame3::from_normal(origin.expect("a merged face has an outer loop"), self.frames[*representative].z).ok_or_else(|| KernelError::InvalidInput("merged face has no plane frame".into()))?;
        let surface = body.surfaces.insert(Surface::Plane { frame });
        let outer = make_loop(body, placeholder_face(), &loop_members[0]);
        let inners: Vec<LoopId> = loop_members[1..].iter().map(|members| make_loop(body, placeholder_face(), members)).collect();
        let face = add_face(body, surface, Some(outer), inners.clone(), false, tolerance, rec);
        for &loop_id in std::iter::once(&outer).chain(&inners) {
            body.loops.get_mut(loop_id).expect("loop just created").face = face;
        }
        for (loop_id, members) in std::iter::once(&outer).chain(&inners).zip(&loop_members) {
            attach_loop_pcurves(body, *loop_id, frame, members);
        }
        self.built.push(face);
        Ok(())
    }
}

impl StagedOperation for MergeCoplanarJob {
    fn progress(&self) -> StageProgress {
        StageProgress { detail: Some(self.detail.clone()), ..self.plan.progress() }
    }

    fn close(&mut self) -> bool {
        !(self.faces.release() || self.polygons.release() || self.frames.release() || self.owner.release() || self.group.release() || self.roots.release() || self.group_roots.release() || self.members.release() || self.outlines.release() || self.vertex_ids.release() || self.edge_map.release() || self.built.release() || self.detail.edges.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("coplanar merge job already finished".into()))?;
        self.detail.edges.clear();
        match unit.phase {
            COPLANAR_ADMIT => {
                if body.solids.get(self.solid).is_none_or(|data| !data.inners.is_empty()) {
                    return Ok(self.unchanged());
                }
                self.faces = body.solid_faces(self.solid);
                self.group = (0..self.faces.len()).collect();
                self.detail.faces_total = self.faces.len();
                self.plan.grow(COPLANAR_FACES, self.faces.len());
                self.plan.grow(COPLANAR_ADJACENCY, self.faces.len());
            }
            COPLANAR_FACES => {
                self.detail.face = unit.index;
                if !self.outline(body, self.faces[unit.index]) {
                    return Ok(self.unchanged());
                }
            }
            COPLANAR_ADJACENCY => {
                self.detail.face = unit.index;
                self.join(unit.index);
            }
            COPLANAR_ROOTS => {
                let count = self.polygons.len();
                self.roots = (0..count).map(|i| group_root(&mut self.group, i)).collect();
                self.group_roots = (0..count).filter(|&i| self.roots[i] == i).collect();
                if self.group_roots.is_empty() {
                    return Ok(self.unchanged());
                }
                self.members = vec![Vec::new(); count];
                for i in 0..count {
                    self.members[self.roots[i]].push(i);
                }
                self.plan.grow(COPLANAR_GROUPS, self.group_roots.len());
            }
            COPLANAR_GROUPS => {
                let root = self.group_roots[unit.index];
                self.detail.face = root;
                self.outline_group(body, root);
                if unit.index + 1 == self.group_roots.len() {
                    if !self.merged_any {
                        return Ok(self.unchanged());
                    }
                    self.detail.faces_total = self.outlines.len();
                    self.plan.grow(COPLANAR_BUILD, self.outlines.len());
                }
            }
            COPLANAR_BUILD => {
                self.detail.face = unit.index;
                self.build(body, unit.index, rec)?;
            }
            _ => return Ok(StageStep::Done(StageOutput::Solid(finish_solid(body, std::mem::take(&mut self.built), rec)))),
        }
        Ok(StageStep::Working)
    }
}

/// 🧱 Rebuilds a solid bounded only by planar, straight-edged, hole-free faces with every group of edge-adjacent coplanar faces
/// merged into one polygon face — an OBJ or STL box imports as 12 triangles and comes back as its 6 quads, so a boolean never
/// has to imprint a diagonal that is not part of the shape. A merged face keeps the group's holes as inner loops (the union
/// of four overlapping blocks around an uncovered centre has one top face with one hole). A group whose boundary pinches at
/// a vertex or has no single outer loop keeps its faces unmerged. `None` when the solid is not of that kind or nothing merges; the input solid is never touched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn merge_coplanar_planar_faces(body: &mut Body, solid: SolidId, tol: f64, rec: &mut OpRecorder) -> Result<Option<SolidId>, KernelError> {
    Ok(Some(drive_solid(&mut MergeCoplanarJob::new(solid, tol), body, rec)?).filter(|&merged| merged != solid))
}

/// 🧱 The closed loops of a merged group's boundary: each directed boundary edge follows the one starting at its end, and the
/// group's one outer loop turns counter-clockwise about `normal` while every hole turns clockwise. `None` when the boundary
/// pinches at a vertex, has no single outer loop or a loop shorter than a triangle.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn boundary_loops(body: &Body, next: &HashMap<VertexId, VertexId>, boundary_edges: usize, normal: Vec3) -> Option<Vec<Vec<VertexId>>> {
    if next.len() != boundary_edges {
        return None;
    }
    let mut starts: Vec<VertexId> = next.keys().copied().collect();
    starts.sort_by_key(|v| v.raw_index());
    let mut seen: HashSet<VertexId> = HashSet::new();
    let (mut outer, mut holes): (Vec<Vec<VertexId>>, Vec<Vec<VertexId>>) = (Vec::new(), Vec::new());
    for start in starts {
        if seen.contains(&start) {
            continue;
        }
        let mut cycle = Vec::new();
        let mut current = start;
        loop {
            if !seen.insert(current) {
                return None;
            }
            cycle.push(current);
            current = *next.get(&current)?;
            if current == start {
                break;
            }
        }
        let points: Vec<Pnt3> = cycle.iter().map(|&v| body.vertices.get(v).map(|vertex| vertex.position)).collect::<Option<_>>()?;
        if points.len() < 3 {
            return None;
        }
        let mut area = Vec3::ZERO;
        for i in 0..points.len() {
            let (p, q) = (points[i], points[(i + 1) % points.len()]);
            area = area + Vec3::new((p.y - q.y) * (p.z + q.z), (p.z - q.z) * (p.x + q.x), (p.x - q.x) * (p.y + q.y));
        }
        if area.dot(normal) > 0.0 { outer.push(cycle) } else { holes.push(cycle) }
    }
    if outer.len() != 1 {
        return None;
    }
    outer.extend(holes);
    Some(outer)
}

/// 🧱 Stamps the planar p-curves of one loop's coedges, `members` being the loop's edges in order.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn attach_loop_pcurves(body: &mut Body, loop_id: LoopId, frame: Frame3, members: &[(EdgeId, bool)]) {
    let coedges = body.loop_coedges(loop_id);
    for (&coedge_id, &(edge_id, _)) in coedges.iter().zip(members) {
        let edge = body.edges.get(edge_id).expect("member edge exists");
        let range = edge.range;
        let pcurve = body.curves2.insert(planar_pcurve(body.curves3.get(edge.curve).expect("edge curve exists"), frame));
        let coedge = body.coedges.get_mut(coedge_id).expect("just-created coedge");
        coedge.pcurve = Some(pcurve);
        coedge.prange = range;
    }
}

/// 🧱 Convex hull of a point cloud as a closed solid whose faces are the coplanar-MERGED polygons
/// of the underlying Quickhull triangulation (e.g. 8 box corners → 6 quad faces, not 12
/// triangles) — see [`merge_coplanar_triangles`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_convex_hull(body: &mut Body, points: &[Pnt3], rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut ConvexHullJob::new(points)?, body, rec)
}

// #endregion 🔖️Solids

// #region 🔖️WiresFaces

/// 🧱 Open or closed polyline wire through `points` (closed requires ≥ 3 points).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_polyline_wire(body: &mut Body, points: &[Pnt3], closed: bool, rec: &mut OpRecorder) -> Result<Wire, KernelError> {
    if points.len() < 2 {
        return Err(KernelError::InvalidInput("polyline needs at least 2 points".into()));
    }
    if closed && points.len() < 3 {
        return Err(KernelError::InvalidInput("closed polyline needs at least 3 points".into()));
    }
    let tol = Tol::DEFAULT;
    require_finite_points(points)?;
    let n_edges = if closed { points.len() } else { points.len() - 1 };
    require_distinct_corners(points, n_edges)?;
    let vertices: Vec<VertexId> = points.iter().map(|&p| make_vertex(body, p, tol, rec)).collect();
    let mut members = Vec::new();
    for i in 0..n_edges {
        let j = (i + 1) % points.len();
        let eid = line_edge(body, points[i], points[j], vertices[i], vertices[j], tol, rec);
        members.push((eid, true));
    }
    Ok(Wire { members, vertices, closed })
}

/// 🧱 Axis-aligned rectangle wire in the XY plane from the origin to `(width, height)`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_rectangle_wire(body: &mut Body, width: f64, height: f64, rec: &mut OpRecorder) -> Result<Wire, KernelError> {
    require_positive("rectangle width", width)?;
    require_positive("rectangle height", height)?;
    make_polyline_wire(body, &[Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(width, 0.0, 0.0), Pnt3::new(width, height, 0.0), Pnt3::new(0.0, height, 0.0)], true, rec)
}

/// 🧱 Regular `sides`-gon wire of given `radius` in the XY plane, centered at the origin.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_regular_polygon_wire(body: &mut Body, radius: f64, sides: usize, rec: &mut OpRecorder) -> Result<Wire, KernelError> {
    require_positive("polygon radius", radius)?;
    if !(3..=MAXIMUM_POLYGON_SIDES).contains(&sides) {
        return Err(PrimitiveRefusal::PolygonSides.into());
    }
    let points: Vec<Pnt3> = (0..sides)
        .map(|i| {
            let a = TAU * i as f64 / sides as f64;
            Pnt3::new(radius * a.cos(), radius * a.sin(), 0.0)
        })
        .collect();
    make_polyline_wire(body, &points, true, rec)
}

/// 🧱 [`make_planar_face_from_points_fit`] without the report of what was adjusted.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_planar_face_from_points(body: &mut Body, points: &[Pnt3], rec: &mut OpRecorder) -> Result<FaceId, KernelError> {
    make_planar_face_from_points_fit(body, points, rec).map(|(face, _)| face)
}

/// 🫓️ The largest distance, relative to the loop's extent, up to which points off their best-fit plane are moved onto it.
pub const PLANE_SNAP: f64 = 1e-4;

/// 🧱 Face from a closed point loop; a repeated closing point is dropped. Points in one plane give a plane face, points within
/// [`PLANE_SNAP`] of their best-fit plane are moved onto it, and four points farther off span a bilinear face through them.
/// Collinear points, and five or more points farther off, are refused.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_planar_face_from_points_fit(body: &mut Body, points: &[Pnt3], rec: &mut OpRecorder) -> Result<(FaceId, Option<PrimitiveAdjustment>), KernelError> {
    let mut job = PlanarFaceFitJob::new(points.to_vec());
    let face = drive_face(&mut job, body, rec)?;
    Ok((face, job.adjustment()))
}

/// 🪨️ The most corners one [`PlanarFaceFitJob`] unit builds vertices or edges for.
const PLANAR_FACE_UNIT_CORNERS: usize = 64;

/// 🫓️ [`make_planar_face_from_points_fit`] as a resumable operation: one unit decides what the points span, then the
/// vertices and the edges are built [`PLANAR_FACE_UNIT_CORNERS`] at a time, then one unit attaches the face.
pub struct PlanarFaceFitJob {
    points: Vec<Pnt3>,
    normal: Vec3,
    bilinear: bool,
    adjustment: Option<PrimitiveAdjustment>,
    vertices: Vec<VertexId>,
    members: Vec<(EdgeId, bool)>,
    fitted: bool,
    done: usize,
}

impl PlanarFaceFitJob {
    /// 🫓️ Admits the points; nothing is checked or built before the first unit.
    pub fn new(points: Vec<Pnt3>) -> Self {
        Self { points, normal: Vec3::ZERO, bilinear: false, adjustment: None, vertices: Vec::new(), members: Vec::new(), fitted: false, done: 0 }
    }

    /// 🔧️ What was adjusted for points that leave their plane.
    pub fn adjustment(&self) -> Option<PrimitiveAdjustment> {
        self.adjustment
    }

    /// 🧮️ Replaces the points by the corners of the face, flattened where they are close to a plane.
    fn fit(&mut self) -> Result<(), KernelError> {
        if self.points.len() < 3 {
            return Err(KernelError::InvalidInput("planar face needs at least 3 points".into()));
        }
        require_finite_points(&self.points)?;
        let closed = self.points.len() > 3 && self.points[0].distance(self.points[self.points.len() - 1]) <= Tol::DEFAULT.value();
        self.points.truncate(self.points.len() - usize::from(closed));
        let points = &mut self.points;
        self.normal = newell_normal(points).ok_or(PrimitiveRefusal::FaceDegenerate)?;
        let normal = self.normal;
        if require_coplanar(points, normal).is_err() {
            let sum = points.iter().fold(Vec3::ZERO, |sum, &point| sum + (point - points[0]));
            let centre = points[0] + sum * (1.0 / points.len() as f64);
            let extent = points.iter().map(|&point| point.distance(centre)).fold(0.0_f64, f64::max);
            let deviation = points.iter().map(|&point| (point - centre).dot(normal).abs()).fold(0.0_f64, f64::max);
            if deviation <= PLANE_SNAP * extent {
                for corner in points.iter_mut() {
                    let height = (*corner - centre).dot(normal);
                    *corner = *corner - normal * height;
                }
                self.adjustment = Some(PrimitiveAdjustment::PointsFlattened { deviation });
            } else if points.len() == 4 {
                self.bilinear = true;
                self.adjustment = Some(PrimitiveAdjustment::FaceBilinear { deviation });
                return Ok(());
            } else {
                return Err(PrimitiveRefusal::FaceNotPlanar.into());
            }
        }
        if self.points.len() < 3 {
            return Err(KernelError::InvalidInput("closed polyline needs at least 3 points".into()));
        }
        require_distinct_corners(&self.points, self.points.len())
    }
}

impl StagedOperation for PlanarFaceFitJob {
    fn progress(&self) -> StageProgress {
        let corners = self.points.len();
        let total = 2 + 2 * corners.div_ceil(PLANAR_FACE_UNIT_CORNERS);
        let phase = if !self.fitted { "planar-face-fit" } else if self.vertices.len() < corners { "planar-face-vertices" } else if self.members.len() < corners { "planar-face-edges" } else { "planar-face" };
        StageProgress { done: self.done.min(total), total, phase, detail: None }
    }

    fn close(&mut self) -> bool {
        !(self.points.release() || self.vertices.release() || self.members.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        self.done += 1;
        if !self.fitted {
            self.fit()?;
            self.fitted = true;
            return Ok(StageStep::Working);
        }
        if self.bilinear {
            let face = make_bilinear_face(body, &self.points, rec)?;
            self.done = self.progress().total;
            return Ok(StageStep::Done(StageOutput::Face(face)));
        }
        let corners = self.points.len();
        if self.vertices.len() < corners {
            let end = corners.min(self.vertices.len() + PLANAR_FACE_UNIT_CORNERS);
            for index in self.vertices.len()..end {
                self.vertices.push(make_vertex(body, self.points[index], Tol::DEFAULT, rec));
            }
            return Ok(StageStep::Working);
        }
        if self.members.len() < corners {
            let end = corners.min(self.members.len() + PLANAR_FACE_UNIT_CORNERS);
            for i in self.members.len()..end {
                let j = (i + 1) % corners;
                let edge = line_edge(body, self.points[i], self.points[j], self.vertices[i], self.vertices[j], Tol::DEFAULT, rec);
                self.members.push((edge, true));
            }
            return Ok(StageStep::Working);
        }
        let wire = Wire { members: std::mem::take(&mut self.members), vertices: std::mem::take(&mut self.vertices), closed: true };
        let face = make_planar_face_from_wire(body, &wire, self.points[0], self.normal, rec)?;
        Ok(StageStep::Done(StageOutput::Face(face)))
    }

    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.adjustment.map(|adjustment| adjustment.notice()).into_iter().collect()
    }
}

/// 🚧️ Refuses a polyline whose consecutive corners coincide.
fn require_distinct_corners(points: &[Pnt3], edges: usize) -> Result<(), KernelError> {
    if (0..edges).any(|i| points[i].distance(points[(i + 1) % points.len()]) <= Tol::DEFAULT.value()) {
        return Err(PrimitiveRefusal::PointsCoincide.into());
    }
    Ok(())
}

/// 🪁️ The bilinear patch through four corners in loop order, bounded by the straight edges between them.
fn make_bilinear_face(body: &mut Body, corners: &[Pnt3], rec: &mut OpRecorder) -> Result<FaceId, KernelError> {
    let wire = make_polyline_wire(body, corners, true, rec)?;
    let knots = KnotVector::clamped_uniform(2, 1);
    let surface = body.surfaces.insert(Surface::Nurbs {
        u_knots: knots.clone(),
        v_knots: knots,
        controls: vec![vec![corners[0], corners[3]], vec![corners[1], corners[2]]],
        weights: vec![vec![1.0; 2]; 2],
    });
    let face = attach_face(body, surface, &wire.members, false, Tol::DEFAULT, rec);
    let sides = [((0.0, 0.0), (1.0, 0.0)), ((1.0, 0.0), (0.0, 1.0)), ((1.0, 1.0), (-1.0, 0.0)), ((0.0, 1.0), (0.0, -1.0))];
    let pcurves: Vec<(Curve2Id, (f64, f64))> = sides
        .iter()
        .map(|&((u, v), (du, dv))| (body.curves2.insert(Curve2::Line { origin: Pnt2::new(u, v), dir: Vec2::new(du, dv) }), (0.0, 1.0)))
        .collect();
    set_outer_pcurves(body, face, &pcurves);
    Ok(face)
}

/// 🧵️ Builds a one-edge wire over a curve's natural domain, with a single seam vertex when closed.
pub fn make_curve_wire(body: &mut Body, curve: Curve3, rec: &mut OpRecorder) -> Result<Wire, KernelError> {
    let range = match &curve {
        Curve3::Line { .. } => (0.0, 1.0),
        Curve3::Circle { .. } | Curve3::Ellipse { .. } => (0.0, TAU),
        Curve3::Nurbs { knots, .. } => knots.domain(),
    };
    let (first, last) = (curve.eval(range.0), curve.eval(range.1));
    if ![first.x, first.y, first.z, last.x, last.y, last.z].iter().all(|coordinate| coordinate.is_finite()) {
        return Err(KernelError::InvalidInput("curve wire requires finite endpoints".into()));
    }
    let closed = matches!(curve, Curve3::Circle { .. } | Curve3::Ellipse { .. }) || first.distance(last) <= 1e-9;
    let curve = body.curves3.insert(curve);
    let start = make_vertex(body, first, Tol::DEFAULT, rec);
    let end = if closed { start } else { make_vertex(body, last, Tol::DEFAULT, rec) };
    let edge = make_edge(body, curve, range, start, end, Tol::DEFAULT, rec);
    Ok(Wire { members: vec![(edge, true)], vertices: if closed { vec![start] } else { vec![start, end] }, closed })
}

/// 📐️ Infers a closed wire's winding plane from its oriented curve samples.
pub fn planar_wire_support(body: &Body, wire: &Wire) -> Result<(Pnt3, Vec3), KernelError> {
    if !wire.closed {
        return Err(KernelError::InvalidInput("profile boundary must be closed".into()));
    }
    let mut points = Vec::with_capacity(wire.members.len());
    for &(id, forward) in &wire.members {
        let edge = body.edges.get(id).ok_or_else(|| KernelError::MissingEntity(format!("edge {id:?}")))?;
        let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity(format!("curve {:?}", edge.curve)))?;
        let (from, to) = if forward { edge.range } else { (edge.range.1, edge.range.0) };
        let samples = if matches!(curve, Curve3::Line { .. }) { 1 } else { 32 };
        points.extend((0..samples).map(|step| curve.eval(from + (to - from) * step as f64 / samples as f64)));
    }
    let normal = newell_normal(&points)
        .filter(|normal| normal.norm().is_finite() && normal.norm() > 0.0)
        .ok_or(PrimitiveRefusal::FaceDegenerate)?;
    require_coplanar(&points, normal)?;
    Ok((points[0], normal))
}

/// 📐️ Refuses points farther from the plane through the first one than the kernel tolerance scaled by their extent.
fn require_coplanar(points: &[Pnt3], normal: Vec3) -> Result<(), KernelError> {
    let origin = points[0];
    let extent = points.iter().map(|&point| point.distance(origin)).fold(1.0_f64, f64::max);
    if points.iter().any(|&point| (point - origin).dot(normal).abs() > Tol::DEFAULT.value() * extent) {
        return Err(PrimitiveRefusal::FaceNotPlanar.into());
    }
    Ok(())
}

/// 🔢️ Refuses a point with a coordinate that is not finite.
fn require_finite_points(points: &[Pnt3]) -> Result<(), KernelError> {
    if points.iter().any(|point| ![point.x, point.y, point.z].iter().all(|coordinate| coordinate.is_finite())) {
        return Err(PrimitiveRefusal::PointNotFinite.into());
    }
    Ok(())
}

/// 🧱 Planar face whose outer loop is an existing closed [`Wire`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn make_planar_face_from_wire(body: &mut Body, wire: &Wire, origin: Pnt3, normal: Vec3, rec: &mut OpRecorder) -> Result<FaceId, KernelError> {
    if !wire.closed {
        return Err(KernelError::InvalidInput("planar face requires a closed wire".into()));
    }
    if wire.members.is_empty() {
        return Err(KernelError::InvalidInput("planar face wire is empty".into()));
    }
    for &(id, _) in &wire.members {
        let edge = body.edges.get(id).ok_or_else(|| KernelError::MissingEntity(format!("edge {id:?}")))?;
        body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity(format!("curve {:?}", edge.curve)))?;
    }
    let frame = Frame3::from_normal(origin, normal).ok_or(PrimitiveRefusal::FaceDegenerate)?;
    let surface = body.surfaces.insert(Surface::Plane { frame });
    let face = attach_face(body, surface, &wire.members, false, Tol::DEFAULT, rec);
    attach_planar_face_pcurves(body, face, frame, &wire.members);
    Ok(face)
}

// #endregion 🔖️WiresFaces

// #region 🔖️ConvexHull

#[derive(Clone)]
struct HullFace {
    verts: [usize; 3],
    normal: Vec3,
    d: f64,
    alive: bool,
}

struct ConvexHull {
    vertices: Vec<Pnt3>,
    faces: Vec<[usize; 3]>,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn face_normal(pts: &[Pnt3], a: usize, b: usize, c: usize) -> Vec3 {
    (pts[b] - pts[a]).cross(pts[c] - pts[a]).normalized().unwrap_or(Vec3::Z)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn signed_distance(face: &HullFace, p: Pnt3) -> f64 {
    face.normal.dot(p.to_vec()) + face.d
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn find_initial_tetrahedron(pts: &[Pnt3]) -> Option<[usize; 4]> {
    let mut i0 = 0usize;
    for (i, p) in pts.iter().enumerate() {
        if p.x < pts[i0].x {
            i0 = i;
        }
    }
    let mut i1 = None;
    let mut best = 0.0;
    for (i, p) in pts.iter().enumerate() {
        if i == i0 {
            continue;
        }
        let dist = p.distance(pts[i0]);
        if dist > best {
            best = dist;
            i1 = Some(i);
        }
    }
    let i1 = i1?;
    let mut i2 = None;
    best = 0.0;
    let edge = pts[i1] - pts[i0];
    for (i, p) in pts.iter().enumerate() {
        if i == i0 || i == i1 {
            continue;
        }
        let area = edge.cross(*p - pts[i0]).norm();
        if area > best {
            best = area;
            i2 = Some(i);
        }
    }
    let i2 = i2?;
    if best <= 1e-12 {
        return None;
    }
    let n = face_normal(pts, i0, i1, i2);
    let mut i3 = None;
    best = 0.0;
    for (i, p) in pts.iter().enumerate() {
        if i == i0 || i == i1 || i == i2 {
            continue;
        }
        let dist = n.dot(*p - pts[i0]).abs();
        if dist > best {
            best = dist;
            i3 = Some(i);
        }
    }
    let i3 = i3?;
    if best <= 1e-12 {
        return None;
    }
    Some([i0, i1, i2, i3])
}

/// 🧱 Phase indices of a [`ConvexHullJob`] plan.
const DEDUPE: usize = 0;
const SEED: usize = 1;
const INSERT: usize = 2;
const VERTICES: usize = 3;
const MERGE: usize = 4;
const FACES: usize = 5;

/// 🧱 Resumable [`make_convex_hull`]: Quickhull one point per unit. One unit per input point
/// de-duplicates it, one seeds the initial tetrahedron, one per remaining point inserts it (finding
/// its visible faces and re-capping the horizon), one per hull point mints its vertex, one merges
/// coplanar triangles into polygons, one per polygon builds its face, one closes the solid. The
/// insertion, vertex and face phases are sized once de-duplication has fixed the point count.
pub struct ConvexHullJob {
    input: Vec<Pnt3>,
    pts: Vec<Pnt3>,
    faces: Vec<HullFace>,
    centroid: Pnt3,
    order: Vec<usize>,
    vertex_ids: Vec<VertexId>,
    groups: Vec<FaceGroup>,
    edge_map: HashMap<(usize, usize), EdgeId>,
    solid_faces: Vec<FaceId>,
    plan: Plan,
}

impl ConvexHullJob {
    const TOL: f64 = 1e-10;

    /// 🧱 Plans the convex hull of `points` (at least four, not all coplanar).
    pub fn new(points: &[Pnt3]) -> Result<Self, KernelError> {
        if points.len() < 4 {
            return Err(KernelError::InvalidInput("points are coplanar or degenerate — cannot form a 3D convex hull".into()));
        }
        let plan = Plan::new(&[("dedupe", points.len()), ("seed", 1), ("insert", 0), ("vertices", 0), ("merge", 1), ("faces", 0), ("close", 1)]);
        Ok(Self { input: points.to_vec(), pts: Vec::new(), faces: Vec::new(), centroid: Pnt3::new(0.0, 0.0, 0.0), order: Vec::new(), vertex_ids: Vec::new(), groups: Vec::new(), edge_map: HashMap::new(), solid_faces: Vec::new(), plan })
    }

    /// 🧱 Seeds the four faces of the initial tetrahedron, wound outward.
    fn seed(&mut self) -> Result<(), KernelError> {
        let degenerate = || KernelError::InvalidInput("points are coplanar or degenerate — cannot form a 3D convex hull".into());
        if self.pts.len() < 4 {
            return Err(degenerate());
        }
        let tet = find_initial_tetrahedron(&self.pts).ok_or_else(degenerate)?;
        let pts = &self.pts;
        let tet_faces = [[tet[0], tet[1], tet[2]], [tet[0], tet[2], tet[3]], [tet[0], tet[3], tet[1]], [tet[1], tet[3], tet[2]]];
        for &[a, b, c] in &tet_faces {
            let normal = face_normal(pts, a, b, c);
            let d = -normal.dot(pts[a].to_vec());
            self.faces.push(HullFace { verts: [a, b, c], normal, d, alive: true });
        }
        self.centroid = Pnt3::new((pts[tet[0]].x + pts[tet[1]].x + pts[tet[2]].x + pts[tet[3]].x) / 4.0, (pts[tet[0]].y + pts[tet[1]].y + pts[tet[2]].y + pts[tet[3]].y) / 4.0, (pts[tet[0]].z + pts[tet[1]].z + pts[tet[2]].z + pts[tet[3]].z) / 4.0);
        let centroid = self.centroid;
        for face in &mut self.faces {
            if signed_distance(face, centroid) > 0.0 {
                face.normal = -face.normal;
                face.d = -face.d;
                face.verts.swap(1, 2);
            }
        }
        self.order = (0..pts.len()).filter(|index| !tet.contains(index)).collect();
        self.plan.grow(INSERT, self.order.len());
        self.plan.grow(VERTICES, pts.len());
        Ok(())
    }

    /// 🧱 Inserts point `pi`: removes the faces it sees and caps the horizon with new faces.
    fn insert(&mut self, pi: usize) {
        let point = self.pts[pi];
        let faces = &mut self.faces;
        let visible: Vec<usize> = faces.iter().enumerate().filter(|(_, f)| f.alive && signed_distance(f, point) > Self::TOL).map(|(i, _)| i).collect();
        if visible.is_empty() {
            return;
        }
        let mut horizon: Vec<[usize; 2]> = Vec::new();
        for &fi in &visible {
            let verts = faces[fi].verts;
            for edge_idx in 0..3 {
                let e = [verts[edge_idx], verts[(edge_idx + 1) % 3]];
                let twin_visible = visible.iter().any(|&fj| {
                    fj != fi && {
                        let w = faces[fj].verts;
                        (0..3).any(|k| w[k] == e[1] && w[(k + 1) % 3] == e[0])
                    }
                });
                if !twin_visible {
                    horizon.push(e);
                }
            }
        }
        for &fi in &visible {
            faces[fi].alive = false;
        }
        for edge in horizon {
            let a = edge[0];
            let b = edge[1];
            let normal = face_normal(&self.pts, a, b, pi);
            let d = -normal.dot(self.pts[a].to_vec());
            let mut face = HullFace { verts: [a, b, pi], normal, d, alive: true };
            if signed_distance(&face, self.centroid) > 0.0 {
                face.normal = -face.normal;
                face.d = -face.d;
                face.verts.swap(1, 2);
            }
            faces.push(face);
        }
    }
}

impl StagedOperation for ConvexHullJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(self.input.release() || self.pts.release() || self.faces.release() || self.order.release() || self.vertex_ids.release() || self.groups.release() || self.edge_map.release() || self.solid_faces.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("convex hull job already finished".into()))?;
        match unit.phase {
            DEDUPE => {
                let p = self.input[unit.index];
                if self.pts.iter().all(|q| q.distance(p) >= Self::TOL) {
                    self.pts.push(p);
                }
            }
            SEED => self.seed()?,
            INSERT => self.insert(self.order[unit.index]),
            VERTICES => {
                if unit.index == 0 && self.faces.iter().filter(|f| f.alive).count() < 4 {
                    return Err(KernelError::InvalidInput("points are coplanar or degenerate — cannot form a 3D convex hull".into()));
                }
                self.vertex_ids.push(make_vertex(body, self.pts[unit.index], Tol::DEFAULT, rec));
            }
            MERGE => {
                let hull = ConvexHull { vertices: std::mem::take(&mut self.pts), faces: self.faces.iter().filter(|f| f.alive).map(|f| f.verts).collect() };
                self.groups = merge_coplanar_triangles(&hull);
                self.pts = hull.vertices;
                self.plan.grow(FACES, self.groups.len());
            }
            FACES => {
                let tol = Tol::DEFAULT;
                let boundary = &self.groups[unit.index].boundary;
                let mut members = Vec::with_capacity(boundary.len());
                for i in 0..boundary.len() {
                    let ia = boundary[i];
                    let ib = boundary[(i + 1) % boundary.len()];
                    let key = (ia.min(ib), ia.max(ib));
                    let (eid, forward) = if let Some(&existing) = self.edge_map.get(&key) {
                        let edge = body.edges.get(existing).unwrap();
                        (existing, edge.v0 == self.vertex_ids[ia])
                    } else {
                        let eid = line_edge(body, self.pts[ia], self.pts[ib], self.vertex_ids[ia], self.vertex_ids[ib], tol, rec);
                        self.edge_map.insert(key, eid);
                        (eid, true)
                    };
                    members.push((eid, forward));
                }
                let frame = Frame3::from_normal(self.pts[boundary[0]], self.groups[unit.index].normal).expect("plane frame");
                let surface = body.surfaces.insert(Surface::Plane { frame });
                let face = attach_face(body, surface, &members, false, tol, rec);
                attach_planar_face_pcurves(body, face, frame, &members);
                self.solid_faces.push(face);
            }
            _ => return Ok(StageStep::Done(StageOutput::Solid(finish_solid(body, std::mem::take(&mut self.solid_faces), rec)))),
        }
        Ok(StageStep::Working)
    }
}

// #endregion 🔖️ConvexHull

// #region 🔖️CoplanarMerge

/// 🧱 One merged planar face of a convex hull: all Quickhull triangles sharing (within tolerance)
/// the same supporting plane, reduced to their outer boundary loop.
struct FaceGroup {
    normal: Vec3,
    boundary: Vec<usize>,
}

/// 🧱 Quantizes a plane `(normal, d)` into a hashable bucket key — Quickhull triangles that are
/// genuinely coplanar (same supporting plane of the convex body) compute bit-close normal/offset
/// values from their own 3 vertices, so a `1e-7`-scale round is enough to bucket them together
/// without merging two triangles that merely happen to be nearly-but-not-exactly coplanar.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn plane_key(normal: Vec3, d: f64) -> (i64, i64, i64, i64) {
    let q = |x: f64| (x * 1e7).round() as i64;
    (q(normal.x), q(normal.y), q(normal.z), q(d))
}

/// 🧱 Groups `hull`'s triangles by supporting plane, then reduces each group to its outer
/// boundary loop by cancelling every directed edge against its opposite-direction twin (present
/// exactly when two triangles in the group share that edge — the standard consistent-winding
/// invariant a convex-hull triangulation maintains) and walking what remains. A singleton group
/// (no coplanar neighbor) degenerates to its one triangle's own three edges, so non-merged faces
/// (e.g. every face of a tetrahedron) round-trip unchanged.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn merge_coplanar_triangles(hull: &ConvexHull) -> Vec<FaceGroup> {
    let mut clusters: PlaneClusters = HashMap::new();
    for &[a, b, c] in &hull.faces {
        let normal = face_normal(&hull.vertices, a, b, c);
        let d = -normal.dot(hull.vertices[a].to_vec());
        let key = plane_key(normal, d);
        clusters.entry(key).or_insert_with(|| (normal, Vec::new())).1.push([a, b, c]);
    }
    let mut ordered: Vec<_> = clusters.into_iter().collect();
    ordered.sort_unstable_by_key(|(key, _)| *key);
    let mut groups = Vec::with_capacity(ordered.len());
    for (normal, tris) in ordered.into_iter().map(|(_, cluster)| cluster) {
        let mut directed: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
        for tri in &tris {
            for i in 0..3 {
                directed.insert((tri[i], tri[(i + 1) % 3]));
            }
        }
        let mut next: HashMap<usize, usize> = HashMap::new();
        for &(a, b) in &directed {
            if !directed.contains(&(b, a)) {
                next.insert(a, b);
            }
        }
        let Some(&start) = next.keys().min() else { continue };
        let mut boundary = vec![start];
        let mut current = start;
        while let Some(&n) = next.get(&current) {
            if n == start {
                break;
            }
            boundary.push(n);
            current = n;
            if boundary.len() > next.len() {
                break;
            }
        }
        groups.push(FaceGroup { normal, boundary });
    }
    groups
}

// #endregion 🔖️CoplanarMerge


impl From<SphericalShellBoundary> for SolidPrimitive {
    fn from(source:SphericalShellBoundary)->Self {
        match source {
            SphericalShellBoundary::Sphere{frame,radius}=>Self::Sphere{frame,radius},
            SphericalShellBoundary::Box{origin,size:[width,depth,height]}=>Self::Box{origin,width,depth,height},
        }
    }
}

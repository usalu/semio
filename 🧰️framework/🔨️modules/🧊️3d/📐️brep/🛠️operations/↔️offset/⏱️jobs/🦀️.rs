//! ⏱️ Resumable offset family: [`OffsetFaceJob`], [`OffsetSolidJob`], [`ThickenJob`], [`ShellJob`] and
//! [`DraftJob`]. Every one is a [`StagedOperation`] whose units are the algorithm's own loops — one
//! offset surface per face, one rebuilt vertex, edge or face per unit of the shared [`Rebuild`]
//! pass, one ruled side per boundary edge — and the one-shot functions of this module are
//! [`drive`] over them, so there is exactly one implementation of each operation (ticket
//! `26/09/09/PROCEDURAL-3D-END-TO-END`, lane J).

use super::*;
use crate::blend::BlendJob;
use semio_framework_3d_brep_construction::staged::{release_job, ChildLedger, Plan, Rung, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_construction::primitives::{make_cone, make_sphere, make_torus};
use semio_framework_3d_brep_construction::transform::{transform_solid_in_place, FaceCopier};
use semio_framework_3d_brep_representation::topology::Face;

// #region 🔖️Rebuild

/// 🧮️ How a [`Rebuild`] decides where a touched vertex and edge land and whether rebuilt faces flip.
enum Policy {
    /// ↔️ Uniform normal offset by `distance`.
    Offset { distance: f64 },
    /// 🐚️ Inward offset by `distance` (negative) with `open` faces keeping their own plane.
    Shell { distance: f64, open: HashSet<FaceId> },
    /// 📐️ Corners solved from the drafted planes themselves.
    Draft,
}

impl Policy {
    fn flips_new_faces(&self) -> bool {
        matches!(self, Policy::Shell { .. })
    }

    /// 🎯️ The anchor an edge's intersection branch is chosen nearest to.
    fn edge_target(&self, body: &Body, edge: EdgeId, normal: Vec3) -> Pnt3 {
        let ent = body.edges.get(edge).unwrap();
        let mid = body.curves3.get(ent.curve).unwrap().eval(0.5 * (ent.range.0 + ent.range.1));
        match self {
            Policy::Offset { distance } | Policy::Shell { distance, .. } => mid + normal * *distance,
            Policy::Draft => mid,
        }
    }
}

/// ↔️ Rebuilds a solid's boundary against a per-face surface substitution one vertex, edge and face
/// per unit: a face present in `surfaces` gets that new surface, a face absent keeps its own; every
/// edge touching a changed face — or ending at a moved vertex — is recomputed as the exact
/// intersection of its two adjacent (possibly one unchanged) surfaces, a self-adjacent seam as the
/// changed face's own isocurve trimmed to the repositioned vertices, a degenerate pole edge by
/// re-evaluating its relocated vertex. Only faces in `materialize` are rebuilt into new faces.
struct Rebuild {
    tol: f64,
    policy: Policy,
    surfaces: HashMap<FaceId, Surface>,
    solid_faces: HashSet<FaceId>,
    edge_set: HashSet<EdgeId>,
    vertex_list: Vec<VertexId>,
    edge_list: Vec<EdgeId>,
    face_list: Vec<FaceId>,
    vertex_pos: HashMap<VertexId, Pnt3>,
    turned: HashSet<FaceId>,
    out: RebuiltTopology,
}

impl Rebuild {
    fn new(body: &Body, solid: SolidId, policy: Policy, materialize: HashSet<FaceId>, tol: f64) -> Self {
        let solid_faces: HashSet<FaceId> = body.solid_faces(solid).into_iter().collect();
        let edge_set = solid_edges(body, &solid_faces);
        let mut vertex_list: Vec<VertexId> = solid_vertices(body, &edge_set).into_iter().collect();
        vertex_list.sort_unstable();
        let mut edge_list: Vec<EdgeId> = edge_set.iter().copied().collect();
        edge_list.sort_unstable();
        let mut face_list: Vec<FaceId> = solid_faces.iter().copied().filter(|face| materialize.contains(face)).collect();
        face_list.sort_unstable();
        Self { tol, policy, surfaces: HashMap::new(), solid_faces, edge_set, vertex_list, edge_list, face_list, vertex_pos: HashMap::new(), turned: HashSet::new(), out: RebuiltTopology { face_new: HashMap::new(), edge_new: HashMap::new(), vertex_new: HashMap::new() } }
    }

    /// 🧮️ Units per pass: vertices, edges, materialized faces.
    fn counts(&self) -> [usize; 3] {
        [self.vertex_list.len(), self.edge_list.len(), self.face_list.len()]
    }

    /// 🧱️ The surfaces a boundary shared by `faces` has to lie on. An open shell face that continues
    /// a kept face without a crease does not bound the cavity: the kept face moves along its normal.
    fn supports(&self, body: &Body, faces: &[FaceId], at: Pnt3) -> Result<Vec<Surface>, KernelError> {
        let continues = |face: FaceId| match &self.policy {
            Policy::Shell { open, .. } => open.contains(&face) && faces.iter().any(|&other| !open.contains(&other) && tangent_at(body, face, other, at)),
            Policy::Offset { .. } | Policy::Draft => false,
        };
        faces.iter().filter(|&&face| !continues(face)).map(|&face| face_surface(body, face, &self.surfaces)).collect()
    }

    /// 📍️ Pass 1: the new position of one vertex touching a changed face.
    fn vertex(&mut self, body: &mut Body, rec: &mut OpRecorder, index: usize) -> Result<(), KernelError> {
        let v = self.vertex_list[index];
        let mut touched = false;
        let mut touched_faces: Vec<FaceId> = Vec::new();
        for e in body.vertex_edges(v) {
            if !self.edge_set.contains(&e) {
                continue;
            }
            for f in edge_unique_faces(body, &self.solid_faces, e) {
                if self.surfaces.contains_key(&f) {
                    touched = true;
                }
                if !touched_faces.contains(&f) {
                    touched_faces.push(f);
                }
            }
        }
        if !touched {
            return Ok(());
        }
        let (base, tol_v) = body.vertices.get(v).map(|vertex| (vertex.position, vertex.tol)).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?;
        let position = meet(base, &self.supports(body, &touched_faces, base)?, None).ok_or_else(|| KernelError::from(OffsetRefusal::CornerSplits))?;
        self.vertex_pos.insert(v, position);
        self.out.vertex_new.insert(v, make_vertex(body, position, tol_v, rec));
        Ok(())
    }

    /// 📏️ Pass 2: one edge touching a changed face or ending at a moved vertex.
    fn edge(&mut self, body: &mut Body, rec: &mut OpRecorder, index: usize) -> Result<(), KernelError> {
        let e = self.edge_list[index];
        let faces_here = edge_unique_faces(body, &self.solid_faces, e);
        let edge_ent = body.edges.get(e).ok_or_else(|| KernelError::MissingEntity("edge".into()))?.clone();
        if !faces_here.iter().any(|f| self.surfaces.contains_key(f)) && !(self.out.vertex_new.contains_key(&edge_ent.v0) || self.out.vertex_new.contains_key(&edge_ent.v1)) {
            return Ok(());
        }
        let orig_curve = body.curves3.get(edge_ent.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?.clone();
        let is_degenerate = edge_ent.v0 == edge_ent.v1 && matches!(&orig_curve, Curve3::Line { dir, .. } if dir.norm() < 1e-12);
        let nv0 = self.out.vertex_new.get(&edge_ent.v0).copied().unwrap_or(edge_ent.v0);
        let nv1 = self.out.vertex_new.get(&edge_ent.v1).copied().unwrap_or(edge_ent.v1);

        if edge_ent.v0 != edge_ent.v1 && matches!(orig_curve, Curve3::Line { .. }) {
            let old0 = body.vertices.get(edge_ent.v0).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position;
            let old1 = body.vertices.get(edge_ent.v1).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position;
            let new0 = self.vertex_pos.get(&edge_ent.v0).copied().unwrap_or(old0);
            let new1 = self.vertex_pos.get(&edge_ent.v1).copied().unwrap_or(old1);
            if (new1 - new0).dot(old1 - old0) <= self.tol * (old1 - old0).norm() {
                return Err(OffsetRefusal::EdgeCollapses.into());
            }
        }

        if is_degenerate {
            let pos = self.vertex_pos.get(&edge_ent.v0).copied().unwrap_or(body.vertices.get(edge_ent.v0).unwrap().position);
            let new_curve = Curve3::Line { origin: pos, dir: Vec3::ZERO };
            let cid = body.curves3.insert(new_curve.clone());
            let ne = make_edge_entry(body, cid, edge_ent.range, nv0, nv0, edge_ent.tol, rec);
            self.out.edge_new.insert(e, (ne, new_curve, edge_ent.range));
            return Ok(());
        }

        let position = |vertex: VertexId| self.vertex_pos.get(&vertex).copied().or_else(|| body.vertices.get(vertex).map(|entity| entity.position)).ok_or_else(|| KernelError::MissingEntity("vertex".into()));
        let ends = [position(edge_ent.v0)?, position(edge_ent.v1)?];
        let supports = self.supports(body, &faces_here, orig_curve.eval(0.5 * (edge_ent.range.0 + edge_ent.range.1)))?;
        if let Some((new_curve, range)) = line_or_circle(&orig_curve, edge_ent.range, ends, edge_ent.v0 == edge_ent.v1, &supports)? {
            let cid = body.curves3.insert(new_curve.clone());
            let ne = make_edge_entry(body, cid, range, nv0, nv1, edge_ent.tol, rec);
            self.out.edge_new.insert(e, (ne, new_curve, range));
            return Ok(());
        }

        if faces_here.len() == 1 {
            let f = faces_here[0];
            let ns = face_surface(body, f, &self.surfaces)?;
            let cid_coedge = coedge_on_face(body, e, f).ok_or_else(|| KernelError::Operation("seam edge missing coedge".into()))?;
            let pid = body.coedges.get(cid_coedge).unwrap().pcurve.ok_or_else(|| KernelError::Operation("seam edge missing pcurve".into()))?;
            let pc = body.curves2.get(pid).ok_or_else(|| KernelError::MissingEntity("pcurve".into()))?.clone();
            let (dir, konst) = match pc {
                Curve2::Line { origin, dir } if dir.x.abs() < 1e-9 => (IsoDirection::U, origin.x),
                Curve2::Line { origin, dir } if dir.y.abs() < 1e-9 => (IsoDirection::V, origin.y),
                _ => return Err(KernelError::Operation("seam edge pcurve is not axis-aligned".into())),
            };
            let iso = ns.isocurve(dir, konst);
            let v0_target = self.vertex_pos.get(&edge_ent.v0).copied().unwrap_or(body.vertices.get(edge_ent.v0).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position);
            let v1_target = self.vertex_pos.get(&edge_ent.v1).copied().unwrap_or(body.vertices.get(edge_ent.v1).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position);
            let search_domain = if matches!(iso, Curve3::Line { .. }) { (-1.0e6, 1.0e6) } else { iso.domain() };
            let t0 = closest_parameter(&iso, search_domain, v0_target, self.tol).t;
            let t1 = closest_parameter(&iso, search_domain, v1_target, self.tol).t;
            let new_curve = iso;
            let cid = body.curves3.insert(new_curve.clone());
            let ne = make_edge_entry(body, cid, (t0, t1), nv0, nv1, edge_ent.tol, rec);
            self.out.edge_new.insert(e, (ne, new_curve, (t0, t1)));
            return Ok(());
        }

        if faces_here.len() != 2 {
            return Err(KernelError::Operation("offset/draft edge has an unexpected number of adjacent faces".into()));
        }
        let (fa, fb) = (faces_here[0], faces_here[1]);
        let sa = face_surface(body, fa, &self.surfaces)?;
        let sb = face_surface(body, fb, &self.surfaces)?;
        let candidates: Vec<IntCurve> = intersect_surface_surface(&sa, &sb, self.tol)?;
        if candidates.is_empty() {
            return Err(KernelError::Operation("offset/draft: adjacent offset surfaces do not intersect".into()));
        }
        let mut mid_normals = Vec::new();
        for f in [fa, fb] {
            if let Some(cid) = coedge_on_face(body, e, f) {
                mid_normals.push(face_normal_at(body, f, cid, None)?);
            }
        }
        let mid_n = average_normal(&mid_normals).unwrap_or(Vec3::Z);
        let anchor = self.policy.edge_target(body, e, mid_n);
        let mut best: Option<(&IntCurve, f64)> = None;
        for cand in &candidates {
            let cp = closest_parameter(&cand.curve3, (cand.domain.min, cand.domain.max), anchor, self.tol);
            if best.as_ref().is_none_or(|(_, d)| cp.distance < *d) {
                best = Some((cand, cp.distance));
            }
        }
        let (chosen, _) = best.unwrap();
        let new_curve = chosen.curve3.clone();
        let domain = (chosen.domain.min, chosen.domain.max);
        let (t0, t1) = if edge_ent.v0 == edge_ent.v1 {
            let v0_target = self.vertex_pos.get(&edge_ent.v0).copied().unwrap_or(body.vertices.get(edge_ent.v0).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position);
            let t0 = closest_parameter(&new_curve, domain, v0_target, self.tol).t;
            (t0, t0 + (domain.1 - domain.0))
        } else {
            let v0_target = self.vertex_pos.get(&edge_ent.v0).copied().unwrap_or(body.vertices.get(edge_ent.v0).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position);
            let v1_target = self.vertex_pos.get(&edge_ent.v1).copied().unwrap_or(body.vertices.get(edge_ent.v1).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position);
            (closest_parameter(&new_curve, domain, v0_target, self.tol).t, closest_parameter(&new_curve, domain, v1_target, self.tol).t)
        };
        let cid = body.curves3.insert(new_curve.clone());
        let ne = make_edge_entry(body, cid, (t0, t1), nv0, nv1, edge_ent.tol, rec);
        self.out.edge_new.insert(e, (ne, new_curve, (t0, t1)));
        Ok(())
    }

    /// 🧱️ Pass 3: one materialized face on its new surface and rebuilt boundary.
    fn face(&mut self, body: &mut Body, rec: &mut OpRecorder, index: usize) -> Result<(), KernelError> {
        let f = self.face_list[index];
        let face_data = body.faces.get(f).ok_or_else(|| KernelError::MissingEntity("face".into()))?.clone();
        let ns = face_surface(body, f, &self.surfaces)?;
        let ns_id = body.surfaces.insert(ns.clone());
        let mut loops = Vec::new();
        if let Some(o) = face_data.outer {
            loops.push(o);
        }
        loops.extend(face_data.inners.iter().copied());
        if loops.is_empty() {
            return Err(KernelError::Operation("face has no loops".into()));
        }
        let sources: Vec<Vec<CoedgeId>> = loops.iter().map(|lp| body.loop_coedges(*lp)).collect();
        let mut member_lists: Vec<Vec<(EdgeId, bool)>> = Vec::new();
        for lp in &loops {
            let mut members = Vec::new();
            for cid in body.loop_coedges(*lp) {
                let c = body.coedges.get(cid).unwrap();
                let new_edge = self.out.edge_new.get(&c.edge).map_or(c.edge, |(ne, _, _)| *ne);
                members.push((new_edge, c.forward));
            }
            member_lists.push(members);
        }
        let flipped = (face_data.flipped != self.policy.flips_new_faces()) != self.turned.contains(&f);
        let new_face = attach_face(body, ns_id, &member_lists[0], flipped, face_data.tol, rec);
        for members in &member_lists[1..] {
            let lp = make_loop(body, new_face, members);
            body.faces.get_mut(new_face).unwrap().inners.push(lp);
        }
        let mut edge_geom: HashMap<EdgeId, (Curve3, (f64, f64))> = HashMap::new();
        for lp in &loops {
            for cid in body.loop_coedges(*lp) {
                let c = body.coedges.get(cid).unwrap();
                if let Some((ne, curve, range)) = self.out.edge_new.get(&c.edge) {
                    edge_geom.insert(*ne, (curve.clone(), *range));
                } else {
                    let e = body.edges.get(c.edge).unwrap();
                    let curve = body.curves3.get(e.curve).unwrap().clone();
                    edge_geom.insert(c.edge, (curve, e.range));
                }
            }
        }
        let attached = body.faces.get(new_face).ok_or_else(|| KernelError::MissingEntity("face".into()))?;
        let targets: Vec<LoopId> = attached.outer.into_iter().chain(attached.inners.iter().copied()).collect();
        for (target, source) in targets.into_iter().zip(&sources) {
            for (cid, &old) in body.loop_coedges(target).into_iter().zip(source) {
                let edge = body.coedges.get(cid).ok_or_else(|| KernelError::MissingEntity("coedge".into()))?.edge;
                let Some((curve, range)) = edge_geom.get(&edge) else { continue };
                let carried = body.coedges.get(old).and_then(|old| carried_pcurve(&ns, body.curves2.get(old.pcurve?)?, old.prange, curve, *range));
                let pcurve = carried.or_else(|| exact_pcurve(&ns, curve, *range)).unwrap_or_else(|| ns.project_curve(curve, *range, self.tol));
                let pcurve_id = body.curves2.insert(pcurve);
                let coedge = body.coedges.get_mut(cid).ok_or_else(|| KernelError::MissingEntity("coedge".into()))?;
                coedge.pcurve = Some(pcurve_id);
                coedge.prange = *range;
            }
        }
        self.out.face_new.insert(f, new_face);
        Ok(())
    }
}

/// 🧮️ Phase indices of the rebuild passes inside a wrapper job's plan, offset by `base`.
const VERTICES: usize = 1;
const EDGES: usize = 2;
const FACES: usize = 3;

impl Rung for Rebuild {
    fn release(&mut self) -> bool {
        let open = match &mut self.policy {
            Policy::Shell { open, .. } => open.release(),
            Policy::Offset { .. } | Policy::Draft => false,
        };
        open || self.surfaces.release() || self.solid_faces.release() || self.edge_set.release() || self.vertex_list.release() || self.edge_list.release() || self.face_list.release() || self.vertex_pos.release() || self.turned.release() || self.out.face_new.release() || self.out.edge_new.release() || self.out.vertex_new.release()
    }
}

// #endregion 🔖️Rebuild

// #region 🔖️OffsetFace

/// ↔️ Resumable [`offset_face`]: one unit offsets the surface, one rebuilds each boundary edge on it,
/// one attaches the new face, one fits its p-curves.
pub struct OffsetFaceJob {
    face_data: Face,
    distance: f64,
    loops: Vec<LoopId>,
    boundary: Vec<CoedgeId>,
    surface: Option<(Surface, semio_framework_3d_brep_representation::arena::SurfaceId, Affine3)>,
    moved_vertices: HashMap<VertexId, VertexId>,
    moved_edges: HashMap<EdgeId, EdgeId>,
    new_face: Option<FaceId>,
    plan: Plan,
}

impl OffsetFaceJob {
    /// ↔️ Plans the offset of `face` by `distance` along its outward normal.
    pub fn new(body: &Body, face: FaceId, distance: f64) -> Result<Self, KernelError> {
        if !distance.is_finite() {
            return Err(KernelError::InvalidInput("offset distance must be finite".into()));
        }
        let face_data = body.faces.get(face).ok_or_else(|| KernelError::MissingEntity(format!("face {face}")))?.clone();
        let mut loops: Vec<LoopId> = Vec::new();
        if let Some(o) = face_data.outer {
            loops.push(o);
        }
        loops.extend(face_data.inners.iter().copied());
        if loops.is_empty() {
            return Err(KernelError::InvalidInput("face has no loops".into()));
        }
        let boundary: Vec<CoedgeId> = loops.iter().flat_map(|lp| body.loop_coedges(*lp)).collect();
        let plan = Plan::new(&[("surface", 1), ("boundary", boundary.len()), ("face", 1), ("pcurves", 1)]);
        Ok(Self { face_data, distance, loops, boundary, surface: None, moved_vertices: HashMap::new(), moved_edges: HashMap::new(), new_face: None, plan })
    }
}

impl StagedOperation for OffsetFaceJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(self.face_data.inners.release() || self.loops.release() || self.boundary.release() || self.surface.take().is_some() || self.moved_vertices.release() || self.moved_edges.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("offset face job already finished".into()))?;
        match unit.phase {
            0 => {
                let surface = body.surfaces.get(self.face_data.surface).ok_or_else(|| KernelError::MissingEntity(format!("surface {}", self.face_data.surface)))?.clone();
                let new_surface = offset_surface(&surface, outward_distance(&surface, self.face_data.flipped, self.distance), OFFSET_TOL)?;
                let new_surface_id = body.surfaces.insert(new_surface.clone());
                let map = offset_point_map(&surface, &new_surface).ok_or_else(|| KernelError::Operation(format!("offset_face: no exact boundary map from {surface:?} to its offset")))?;
                self.surface = Some((new_surface, new_surface_id, map));
            }
            1 => {
                let (_, _, map) = self.surface.as_ref().expect("surface offset before boundary");
                let cid = self.boundary[unit.index];
                let coedge = body.coedges.get(cid).ok_or_else(|| KernelError::MissingEntity(format!("coedge {cid:?}")))?.clone();
                if !self.moved_edges.contains_key(&coedge.edge) {
                    let edge = body.edges.get(coedge.edge).ok_or_else(|| KernelError::MissingEntity(format!("edge {:?}", coedge.edge)))?.clone();
                    let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity(format!("curve {:?}", edge.curve)))?.clone();
                    let moved = curve.transformed(map);
                    for vertex in [edge.v0, edge.v1] {
                        if !self.moved_vertices.contains_key(&vertex) {
                            let source = body.vertices.get(vertex).ok_or_else(|| KernelError::MissingEntity(format!("vertex {vertex}")))?;
                            let (position, tol_v) = (map.apply_point(source.position), source.tol);
                            let created = make_vertex(body, position, tol_v, rec);
                            self.moved_vertices.insert(vertex, created);
                        }
                    }
                    let curve_id = body.curves3.insert(moved);
                    let created = make_edge_entry(body, curve_id, edge.range, self.moved_vertices[&edge.v0], self.moved_vertices[&edge.v1], edge.tol, rec);
                    self.moved_edges.insert(coedge.edge, created);
                }
            }
            2 => {
                let (_, new_surface_id, _) = self.surface.as_ref().expect("surface offset before face");
                let mut member_lists: Vec<Vec<(EdgeId, bool)>> = Vec::new();
                for lp in &self.loops {
                    let mut members = Vec::new();
                    for cid in body.loop_coedges(*lp) {
                        let c = body.coedges.get(cid).ok_or_else(|| KernelError::MissingEntity(format!("coedge {cid:?}")))?;
                        members.push((self.moved_edges[&c.edge], c.forward));
                    }
                    member_lists.push(members);
                }
                let new_face = attach_face(body, *new_surface_id, &member_lists[0], self.face_data.flipped, self.face_data.tol, rec);
                for members in &member_lists[1..] {
                    let lp = make_loop(body, new_face, members);
                    body.faces.get_mut(new_face).unwrap().inners.push(lp);
                }
                self.new_face = Some(new_face);
            }
            _ => {
                let (new_surface, _, _) = self.surface.as_ref().expect("surface offset before p-curves");
                let new_face = self.new_face.expect("face attached before p-curves");
                let mut edge_geom: HashMap<EdgeId, (Curve3, (f64, f64))> = HashMap::new();
                for &moved in self.moved_edges.values() {
                    let e = body.edges.get(moved).ok_or_else(|| KernelError::MissingEntity(format!("edge {moved:?}")))?;
                    let curve = body.curves3.get(e.curve).ok_or_else(|| KernelError::MissingEntity(format!("curve {:?}", e.curve)))?.clone();
                    edge_geom.insert(moved, (curve, e.range));
                }
                set_face_pcurves(body, new_face, new_surface, &edge_geom, OFFSET_TOL);
                return Ok(StageStep::Done(StageOutput::Face(new_face)));
            }
        }
        Ok(StageStep::Working)
    }
}

// #endregion 🔖️OffsetFace

// #region 🔖️OffsetSolid

/// 🐚️ The face count of every boundary shell of `solid`, the outer one first, in the order of its faces.
fn shell_sizes(body: &Body, solid: SolidId) -> Vec<usize> {
    body.solid_shells(solid).into_iter().map(|shell| body.shell_faces(shell).len()).collect()
}

/// 🫧️ The solid over `faces` with the shell structure `sizes`, so that cavities stay cavities.
fn close_shells(body: &mut Body, faces: &[FaceId], sizes: &[usize], rec: &mut OpRecorder) -> SolidId {
    let mut rest = faces;
    let mut shells: Vec<_> = sizes
        .iter()
        .map(|&size| {
            let (shell, later) = rest.split_at(size);
            rest = later;
            add_shell(body, shell.to_vec(), rec)
        })
        .collect();
    let outer = shells.remove(0);
    add_solid(body, outer, shells, rec)
}

/// 🔮️ A closed analytic solid without any corner to blend (or, for the pointed cone, with sharp
/// corners only), whose exact offset is the same primitive with new sizes in the same placement.
#[derive(Clone, Copy)]
enum SmoothSolid {
    Sphere { place: Frame3, radius: f64 },
    Torus { place: Frame3, major: f64, minor: f64 },
    Cone { place: Frame3, radius: f64, height: f64 },
}

impl SmoothSolid {
    /// 🔎️ Recognizes `solid` as a complete outward sphere, torus or pointed cone with its base cap.
    fn recognize(body: &Body, faces: &[FaceId]) -> Option<Self> {
        fn outward(body: &Body, face: FaceId) -> Option<(&Face, &Surface)> {
            let data = body.faces.get(face)?;
            let surface = body.surfaces.get(data.surface)?;
            (data.inners.is_empty() && outward_distance(surface, data.flipped, 1.0) > 0.0).then_some((data, surface))
        }
        match *faces {
            [only] => match outward(body, only)?.1 {
                Surface::Sphere { frame, radius } => Some(Self::Sphere { place: *frame, radius: *radius }),
                Surface::Torus { frame, major_radius, minor_radius } => Some(Self::Torus { place: *frame, major: *major_radius, minor: *minor_radius }),
                _ => None,
            },
            [first, second] => {
                let (first, second) = (outward(body, first)?, outward(body, second)?);
                let ((_, cone), (cap, plane)) = if matches!(first.1, Surface::Cone { .. }) { (first, second) } else { (second, first) };
                let (Surface::Cone { frame, half_angle }, Surface::Plane { frame: base }) = (cone, plane) else { return None };
                let mut rim = body.loop_coedges(cap.outer?).into_iter();
                let (Some(coedge), None) = (rim.next(), rim.next()) else { return None };
                let edge = body.edges.get(body.coedges.get(coedge)?.edge)?;
                let Curve3::Circle { frame: circle, radius } = body.curves3.get(edge.curve)? else { return None };
                let height = (circle.origin - frame.origin).dot(frame.z);
                let cap_normal = if cap.flipped { -base.z } else { base.z };
                let coaxial = (circle.origin - frame.origin - frame.z * height).norm() <= 1e-6;
                (coaxial && (frame.z.norm() - 1.0).abs() <= 1e-9 && cap_normal.dot(frame.z) > 1.0 - 1e-9 && height > 0.0 && (height * half_angle.tan() - radius).abs() <= 1e-6)
                    .then(|| Some(Self::Cone { place: Frame3::from_normal(circle.origin, -frame.z)?, radius: *radius, height }))?
            }
            _ => None,
        }
    }

    /// 📏️ The sharp offset by `distance`, placed where the original sits.
    fn offset(self, distance: f64, tol: f64) -> Result<Self, KernelError> {
        match self {
            Self::Sphere { place, radius } => {
                if radius + distance <= tol {
                    return Err(OffsetRefusal::RadiusCollapses.into());
                }
                Ok(Self::Sphere { place, radius: radius + distance })
            }
            Self::Torus { place, major, minor } => {
                if minor + distance <= tol {
                    return Err(OffsetRefusal::RadiusCollapses.into());
                }
                Ok(Self::Torus { place, major, minor: minor + distance })
            }
            Self::Cone { place, radius, height } => {
                let half_angle = radius.atan2(height);
                let grown = height + distance / half_angle.sin() + distance;
                if grown <= tol {
                    return Err(OffsetRefusal::RadiusCollapses.into());
                }
                Ok(Self::Cone { place: Frame3 { origin: place.origin - place.z * distance, ..place }, radius: grown * half_angle.tan(), height: grown })
            }
        }
    }

    /// 🧱️ Builds the certified primitive and moves it into its placement.
    fn build(self, body: &mut Body, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
        let (solid, place) = match self {
            Self::Sphere { place, radius } => (make_sphere(body, radius, rec)?, place),
            Self::Torus { place, major, minor } if minor >= major - OFFSET_TOL => (make_spindle_torus(body, major, minor, rec)?, place),
            Self::Torus { place, major, minor } => (make_torus(body, major, minor, rec)?, place),
            Self::Cone { place, radius, height } => (make_cone(body, radius, height, rec)?, place),
        };
        let map = Affine3 { linear: Mat3::from_columns(place.x, place.y, place.z), translation: place.origin.to_vec() };
        transform_solid_in_place(body, solid, &map, rec)?;
        Ok(solid)
    }
}

/// 🍎️ The solid swept by a tube wider than its ring: the torus surface trimmed where it meets the
/// axis, which leaves one face between two poles and no hole.
fn make_spindle_torus(body: &mut Body, major: f64, minor: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    let reach = (-major / minor).clamp(-1.0, 1.0).acos();
    let pole = |v: f64| Pnt3::new(0.0, 0.0, minor * v.sin());
    let (south, north) = (make_vertex(body, pole(-reach), Tol::DEFAULT, rec), make_vertex(body, pole(reach), Tol::DEFAULT, rec));
    let meridian = Frame3 { origin: Pnt3::new(major, 0.0, 0.0), x: Vec3::X, y: Vec3::Z, z: -Vec3::Y };
    let turn = (0.0, std::f64::consts::TAU);
    let mut edge = |body: &mut Body, curve: Curve3, range: (f64, f64), from: VertexId, to: VertexId| {
        let curve = body.curves3.insert(curve);
        make_edge_entry(body, curve, range, from, to, Tol::DEFAULT, rec)
    };
    let seam = edge(body, Curve3::Circle { frame: meridian, radius: minor }, (-reach, reach), south, north);
    let low = edge(body, Curve3::Line { origin: pole(-reach), dir: Vec3::ZERO }, turn, south, south);
    let high = edge(body, Curve3::Line { origin: pole(reach), dir: Vec3::ZERO }, turn, north, north);
    let surface = body.surfaces.insert(Surface::Torus { frame: Frame3::WORLD, major_radius: major, minor_radius: minor });
    let face = attach_face(body, surface, &[(low, true), (seam, true), (high, false), (seam, false)], false, Tol::DEFAULT, rec);
    let trims = [
        ((0.0, -reach), (1.0, 0.0), turn),
        ((std::f64::consts::TAU, 0.0), (0.0, 1.0), (-reach, reach)),
        ((0.0, reach), (1.0, 0.0), turn),
        ((0.0, 0.0), (0.0, 1.0), (-reach, reach)),
    ];
    let outer = body.faces.get(face).and_then(|data| data.outer).ok_or_else(|| KernelError::MissingEntity("loop".into()))?;
    for (coedge, ((u, v), (du, dv), range)) in body.loop_coedges(outer).into_iter().zip(trims) {
        let pcurve = body.curves2.insert(Curve2::Line { origin: Pnt2::new(u, v), dir: Vec2::new(du, dv) });
        let coedge = body.coedges.get_mut(coedge).ok_or_else(|| KernelError::MissingEntity("coedge".into()))?;
        coedge.pcurve = Some(pcurve);
        coedge.prange = range;
    }
    Ok(finish_solid(body, vec![face], rec))
}

/// ↔️ The offset support of one face. A torus patch that stays clear of the axis may have a tube wider
/// than its ring, which the whole surface could not.
fn offset_support(body: &Body, face: FaceId, distance: f64) -> Result<Surface, KernelError> {
    let data = body.faces.get(face).ok_or_else(|| KernelError::MissingEntity("face".into()))?;
    let surface = body.surfaces.get(data.surface).ok_or_else(|| KernelError::MissingEntity("surface".into()))?;
    let outward = outward_distance(surface, data.flipped, distance);
    if let Surface::Torus { frame, major_radius, minor_radius } = surface {
        let minor = minor_radius + outward;
        let mut trims = body.face_coedges(face).into_iter().filter_map(|id| body.coedges.get(id)).peekable();
        let clear = trims.peek().is_some()
            && trims.all(|coedge| {
                coedge.pcurve.and_then(|id| body.curves2.get(id)).is_some_and(|pcurve| [0.0, 0.5, 1.0].into_iter().all(|at| major_radius + minor * pcurve.eval(coedge.prange.0 + (coedge.prange.1 - coedge.prange.0) * at).y.cos() > OFFSET_TOL))
            });
        if minor >= major_radius - OFFSET_TOL && clear {
            return Ok(Surface::Torus { frame: *frame, major_radius: *major_radius, minor_radius: minor });
        }
    }
    offset_surface(surface, outward, OFFSET_TOL)
}

/// ↔️ Resumable [`offset_solid_with_corner`]: one unit offsets one face's surface, the shared
/// [`Rebuild`] passes run one vertex, edge and face per unit, one unit closes the sharp solid, and a
/// `Round` corner then hands over to a nested [`BlendJob`] whose units are its own.
pub struct OffsetSolidJob {
    distance: f64,
    round: bool,
    smooth: Option<SmoothSolid>,
    reshaped: Option<(ConvexPlanes, Vec<Vec<Pnt3>>)>,
    adjustments: Vec<OffsetAdjustment>,
    unchanged: Option<Box<ReshapedShellJob>>,
    shells: Vec<usize>,
    faces: Vec<FaceId>,
    rebuild: Rebuild,
    sharp: Option<SolidId>,
    blend: Option<BlendJob>,
    ledger: ChildLedger,
    plan: Plan,
}

impl OffsetSolidJob {
    /// ↔️ Plans a uniform offset of `solid` by `distance` with an explicit corner policy.
    pub fn new(body: &Body, solid: SolidId, distance: f64, corner: OffsetCorner) -> Result<Self, KernelError> {
        if !distance.is_finite() {
            return Err(KernelError::InvalidInput("offset distance must be finite".into()));
        }
        if body.solids.get(solid).is_none() {
            return Err(KernelError::MissingEntity(format!("solid {solid}")));
        }
        let faces = body.solid_faces(solid);
        let smooth = SmoothSolid::recognize(body, &faces).map(|smooth| smooth.offset(distance, OFFSET_TOL)).transpose()?;
        let rebuild = Rebuild::new(body, solid, Policy::Offset { distance }, faces.iter().copied().collect(), OFFSET_TOL);
        let [vertices, edges, rebuilt_faces] = rebuild.counts();
        let reshaped = ConvexPlanes::recognize(body, solid).filter(|convex| !convex.survives(&vec![distance; convex.face_count()])).or_else(|| ConvexPlanes::without_collapsed(body, solid, distance)).map(|convex| (convex, Vec::new()));
        let creased = corner == OffsetCorner::Round && distance > 0.0 && has_sharp_edge(body, &faces);
        let round = creased && smooth.is_none() && reshaped.is_none() && faces.iter().all(|&f| body.faces.get(f).and_then(|fd| body.surfaces.get(fd.surface)).is_some_and(|s| matches!(s, Surface::Plane { .. } | Surface::Cylinder { .. })));
        let mut adjustments = Vec::new();
        if creased && !round {
            adjustments.push(OffsetAdjustment::CornerKeptSharp);
        }
        if matches!(smooth, Some(SmoothSolid::Torus { major, minor, .. }) if minor >= major - OFFSET_TOL) {
            adjustments.push(OffsetAdjustment::SelfIntersectionTrimmed);
        }
        let unchanged = (distance.abs() <= 1e-15).then(|| Box::new(ReshapedShellJob::unchanged(body, solid, OffsetAdjustment::AmountZero)));
        let plan = match (smooth, &reshaped) {
            (Some(_), _) => Plan::new(&[("solid", 1)]),
            (None, Some((convex, _))) => Plan::new(&[("surfaces", convex.face_count()), ("close", 1)]),
            (None, None) => Plan::new(&[("surfaces", faces.len()), ("vertices", vertices), ("edges", edges), ("faces", rebuilt_faces), ("close", 1), ("blend", usize::from(round))]),
        };
        Ok(Self { distance, round, smooth, reshaped, adjustments, unchanged, shells: shell_sizes(body, solid), faces, rebuild, sharp: None, blend: None, ledger: ChildLedger::default(), plan })
    }

    /// 🔧️ What the offset changed beyond the request; complete once the job is done.
    pub fn adjustments(&self) -> &[OffsetAdjustment] {
        self.unchanged.as_ref().map_or(&self.adjustments, |job| &job.adjustments)
    }

    /// ↔️ Plans an offset with the default corner policy of [`offset_solid`].
    pub fn with_default_corner(body: &Body, solid: SolidId, distance: f64) -> Result<Self, KernelError> {
        let corner = if distance < 0.0 || is_planar_only(body, solid) { OffsetCorner::Sharp } else { OffsetCorner::Round };
        Self::new(body, solid, distance, corner)
    }
}

impl StagedOperation for OffsetSolidJob {
    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.adjustments().iter().map(|adjustment| adjustment.notice()).collect()
    }

    fn progress(&self) -> StageProgress {
        self.unchanged.as_ref().map_or_else(|| self.plan.progress(), |job| job.progress())
    }

    fn close(&mut self) -> bool {
        !(release_job(&mut self.unchanged) || release_job(&mut self.blend) || self.reshaped.release() || self.adjustments.release() || self.shells.release() || self.faces.release() || self.rebuild.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        if let Some(job) = &mut self.unchanged {
            return job.advance(body, rec);
        }
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("offset solid job already finished".into()))?;
        if let Some(smooth) = self.smooth {
            return Ok(StageStep::Done(StageOutput::Solid(smooth.build(body, rec)?)));
        }
        if let Some((convex, polygons)) = &mut self.reshaped {
            if unit.phase == 0 {
                polygons.push(convex.polygon(unit.index, &vec![self.distance; convex.face_count()]));
                return Ok(StageStep::Working);
            }
            let built = planar_solid(body, polygons, rec).ok_or_else(|| KernelError::from(OffsetRefusal::SolidVanishes))?;
            self.adjustments.extend(convex.changes(&built));
            return Ok(StageStep::Done(StageOutput::Solid(built.solid)));
        }
        match unit.phase {
            0 => {
                let f = self.faces[unit.index];
                self.rebuild.surfaces.insert(f, offset_support(body, f, self.distance)?);
            }
            VERTICES => self.rebuild.vertex(body, rec, unit.index)?,
            EDGES => self.rebuild.edge(body, rec, unit.index)?,
            FACES => self.rebuild.face(body, rec, unit.index)?,
            4 => {
                let mut faces: Vec<FaceId> = Vec::with_capacity(self.faces.len());
                for f in &self.faces {
                    faces.push(*self.rebuild.out.face_new.get(f).ok_or_else(|| KernelError::Operation("offset_solid: face was not rebuilt".into()))?);
                }
                let sharp = close_shells(body, &faces, &self.shells, rec);
                if !self.round {
                    return Ok(StageStep::Done(StageOutput::Solid(sharp)));
                }
                self.sharp = Some(sharp);
            }
            _ => {
                let sharp = self.sharp.expect("sharp solid closed before blending");
                if self.blend.is_none() {
                    let round_faces: HashSet<FaceId> = body.solid_faces(sharp).into_iter().collect();
                    let edges: Vec<EdgeId> = solid_edges(body, &round_faces).into_iter().filter(|&e| edge_unique_faces(body, &round_faces, e).len() == 2).collect();
                    if edges.is_empty() {
                        return Ok(StageStep::Done(StageOutput::Solid(sharp)));
                    }
                    let Ok(job) = BlendJob::fillet(body, sharp, &edges, self.distance.abs()) else {
                        self.adjustments.push(OffsetAdjustment::CornerKeptSharp);
                        return Ok(StageStep::Done(StageOutput::Solid(sharp)));
                    };
                    self.ledger.admit(&mut self.plan, 5, &job);
                    self.blend = Some(job);
                }
                let job = self.blend.as_mut().expect("blend admitted above");
                let step = job.advance(body, rec)?;
                self.ledger.follow(&mut self.plan, 5, job);
                return Ok(step);
            }
        }
        Ok(StageStep::Working)
    }
}

// #endregion 🔖️OffsetSolid

// #region 🔖️Thicken

/// ↔️ Resumable [`thicken_face`]: the cap is a nested [`OffsetFaceJob`], then one unit rules each side
/// between the two caps' corresponding boundary edges, then one unit closes the solid.
pub struct ThickenJob {
    face: FaceId,
    cap: OffsetFaceJob,
    cap_face: Option<FaceId>,
    pairs: Vec<(CoedgeId, CoedgeId)>,
    sides: Vec<FaceId>,
    outer_count: usize,
    plan: Plan,
}

impl ThickenJob {
    /// ↔️ Plans a thickening of `face` into a solid of thickness `distance`.
    pub fn new(body: &Body, face: FaceId, distance: f64) -> Result<Self, KernelError> {
        if !distance.is_finite() || distance.abs() <= 1e-15 {
            return Err(KernelError::InvalidInput("thicken distance must be non-zero".into()));
        }
        let cap = OffsetFaceJob::new(body, face, distance)?;
        let outer = body.faces.get(face).and_then(|f| f.outer).ok_or_else(|| KernelError::Operation("thicken: cap has no outer loop".into()))?;
        let outer_count = body.loop_coedges(outer).len();
        let plan = Plan::new(&[("cap", cap.progress().total), ("sides", outer_count), ("close", 1)]);
        Ok(Self { face, cap, cap_face: None, pairs: Vec::new(), sides: Vec::new(), outer_count, plan })
    }

    /// ↔️ Builds one ruled side face between the cap coedges `c0` and `c1`.
    fn ruled_side(body: &mut Body, (c0, c1): (CoedgeId, CoedgeId), tol: f64, rec: &mut OpRecorder) -> Result<FaceId, KernelError> {
        let c0 = body.coedges.get(c0).unwrap().clone();
        let c1 = body.coedges.get(c1).unwrap().clone();
        let e0 = body.edges.get(c0.edge).unwrap().clone();
        let e1 = body.edges.get(c1.edge).unwrap().clone();
        let curve0 = body.curves3.get(e0.curve).unwrap().clone();
        let curve1 = body.curves3.get(e1.curve).unwrap().clone();
        let ruled = ruled_surface_from_curves(&curve0, e0.range, &curve1, e1.range)?;
        let ruled_id = body.surfaces.insert(ruled.clone());
        let p00 = body.vertices.get(e0.v0).unwrap().position;
        let p01 = body.vertices.get(e0.v1).unwrap().position;
        let p10 = body.vertices.get(e1.v0).unwrap().position;
        let p11 = body.vertices.get(e1.v1).unwrap().position;
        let vert_a = line_edge(body, p00, p10, e0.v0, e1.v0, Tol::DEFAULT, rec);
        let vert_b = line_edge(body, p01, p11, e0.v1, e1.v1, Tol::DEFAULT, rec);
        let members = [(c0.edge, true), (vert_b, true), (c1.edge, false), (vert_a, false)];
        let face = attach_face(body, ruled_id, &members, false, Tol::DEFAULT, rec);
        let mut edge_geom: HashMap<EdgeId, (Curve3, (f64, f64))> = HashMap::new();
        edge_geom.insert(c0.edge, (curve0, e0.range));
        edge_geom.insert(c1.edge, (curve1, e1.range));
        edge_geom.insert(vert_a, (Curve3::Line { origin: p00, dir: p10 - p00 }, (0.0, 1.0)));
        edge_geom.insert(vert_b, (Curve3::Line { origin: p01, dir: p11 - p01 }, (0.0, 1.0)));
        set_face_pcurves(body, face, &ruled, &edge_geom, tol);
        Ok(face)
    }
}

impl StagedOperation for ThickenJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(!self.cap.close() || self.pairs.release() || self.sides.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("thicken job already finished".into()))?;
        match unit.phase {
            0 => {
                if let StageStep::Done(StageOutput::Face(cap)) = self.cap.advance(body, rec)? {
                    if let Some(fd) = body.faces.get_mut(self.face) {
                        fd.flipped = !fd.flipped;
                    }
                    let outer0 = body.faces.get(self.face).unwrap().outer.ok_or_else(|| KernelError::Operation("thicken: cap has no outer loop".into()))?;
                    let outer1 = body.faces.get(cap).unwrap().outer.ok_or_else(|| KernelError::Operation("thicken: offset cap has no outer loop".into()))?;
                    let (ce0, ce1) = (body.loop_coedges(outer0), body.loop_coedges(outer1));
                    if ce0.len() != ce1.len() || ce0.len() != self.outer_count {
                        return Err(KernelError::Operation("thicken: cap loop structures diverged".into()));
                    }
                    self.pairs = ce0.into_iter().zip(ce1).collect();
                    self.cap_face = Some(cap);
                }
            }
            1 => {
                let side = Self::ruled_side(body, self.pairs[unit.index], OFFSET_TOL, rec)?;
                self.sides.push(side);
            }
            _ => {
                let mut faces = vec![self.face, self.cap_face.expect("cap built before closing")];
                faces.extend(std::mem::take(&mut self.sides));
                return Ok(StageStep::Done(StageOutput::Solid(finish_solid(body, faces, rec))));
            }
        }
        Ok(StageStep::Working)
    }
}

// #endregion 🔖️Thicken

// #region 🔖️Shell

/// 🐚️ Resumable closed [`shell_solid`]: the inner cavity is a nested [`OffsetSolidJob`] by
/// `-thickness`; the unit that finishes it also flips and nests it.
pub struct ClosedShellJob {
    outer_faces: Vec<FaceId>,
    inner: OffsetSolidJob,
}

impl StagedOperation for ClosedShellJob {
    fn progress(&self) -> StageProgress {
        self.inner.progress()
    }

    fn close(&mut self) -> bool {
        !(!self.inner.close() || self.outer_faces.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let StageStep::Done(StageOutput::Solid(inner_solid)) = self.inner.advance(body, rec)? else {
            return Ok(StageStep::Working);
        };
        Ok(StageStep::Done(StageOutput::Solid(nest_cavity(body, std::mem::take(&mut self.outer_faces), inner_solid, rec))))
    }
}

/// 🐚️ Resumable [`shell_solid_with_open_faces`]: offset surfaces, the shared [`Rebuild`] passes, one
/// copy per kept face, one ruled rim per open-face boundary coedge, then the closing unit.
pub struct OpenShellJob {
    kept: Vec<FaceId>,
    faces: Vec<FaceId>,
    open: Vec<FaceId>,
    rims: Vec<(FaceId, CoedgeId)>,
    distance: f64,
    rebuild: Rebuild,
    copier: FaceCopier,
    rim_connectors: HashMap<VertexId, EdgeId>,
    shell_faces: Vec<FaceId>,
    plan: Plan,
}

impl OpenShellJob {
    fn new(body: &Body, solid: SolidId, thickness: f64, open_faces: &[FaceId]) -> Result<Self, KernelError> {
        let distance = -thickness;
        let faces = body.solid_faces(solid);
        let solid_faces: HashSet<FaceId> = faces.iter().copied().collect();
        let open_set: HashSet<FaceId> = open_faces.iter().copied().collect();
        for f in &open_set {
            if !solid_faces.contains(f) {
                return Err(KernelError::MissingEntity("open face is not on the solid".into()));
            }
        }
        let mut open: Vec<FaceId> = open_set.iter().copied().collect();
        open.sort_unstable();
        let kept: Vec<FaceId> = faces.iter().copied().filter(|face| !open_set.contains(face)).collect();
        let mut rims = Vec::new();
        for &open_face in &open {
            let face_data = body.faces.get(open_face).unwrap();
            let mut loops = Vec::new();
            if let Some(o) = face_data.outer {
                loops.push(o);
            }
            loops.extend(face_data.inners.iter().copied());
            for lp in loops {
                rims.extend(body.loop_coedges(lp).into_iter().map(|cid| (open_face, cid)));
            }
        }
        if kept.is_empty() {
            return Err(OffsetRefusal::NoFaceKept.into());
        }
        let materialize: HashSet<FaceId> = solid_faces.difference(&open_set).copied().collect();
        let rebuild = Rebuild::new(body, solid, Policy::Shell { distance, open: open_set }, materialize, OFFSET_TOL);
        let [vertices, edges, rebuilt_faces] = rebuild.counts();
        let plan = Plan::new(&[("surfaces", faces.len()), ("vertices", vertices), ("edges", edges), ("faces", rebuilt_faces), ("copy", kept.len()), ("rims", rims.len()), ("close", 1)]);
        Ok(Self { kept, faces, open, rims, distance, rebuild, copier: FaceCopier::default(), rim_connectors: HashMap::new(), shell_faces: Vec::new(), plan })
    }
}

impl StagedOperation for OpenShellJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(self.kept.release() || self.faces.release() || self.open.release() || self.rims.release() || self.rebuild.release() || self.copier.release() || self.rim_connectors.release() || self.shell_faces.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("shell job already finished".into()))?;
        match unit.phase {
            0 => {
                let f = self.faces[unit.index];
                let surface = if self.open.binary_search(&f).is_ok() { face_surface(body, f, &self.rebuild.surfaces)? } else { offset_support(body, f, self.distance)? };
                self.rebuild.surfaces.insert(f, surface);
            }
            VERTICES => self.rebuild.vertex(body, rec, unit.index)?,
            EDGES => self.rebuild.edge(body, rec, unit.index)?,
            FACES => self.rebuild.face(body, rec, unit.index)?,
            4 => self.copier.copy(body, self.kept[unit.index], rec)?,
            5 => {
                let (open_f, cid) = self.rims[unit.index];
                let face_data = body.faces.get(open_f).unwrap().clone();
                let c = body.coedges.get(cid).unwrap().clone();
                let e = c.edge;
                let neighbours = edge_unique_faces(body, &self.rebuild.solid_faces, e);
                let Some(&neighbour) = neighbours.iter().find(|&&f| f != open_f) else {
                    let seam_or_pole = body.edge_coedges(e).len() >= 2 || body.edges.get(e).is_some_and(|edge| edge.v0 == edge.v1 && matches!(body.curves3.get(edge.curve), Some(Curve3::Line { dir, .. }) if dir.norm() < 1e-12));
                    return if seam_or_pole { Ok(StageStep::Working) } else { Err(OffsetRefusal::OpenBoundary.into()) };
                };
                if self.open.binary_search(&neighbour).is_ok() {
                    return Ok(StageStep::Working);
                }
                let (new_edge, new_curve, new_range) = self.rebuild.out.edge_new.get(&e).cloned().ok_or_else(|| KernelError::Operation("shell: rim edge was not built".into()))?;
                let orig_edge = body.edges.get(e).unwrap().clone();
                let orig_curve = body.curves3.get(orig_edge.curve).unwrap().clone();
                let outer_edge = self.copier.edge(e).ok_or_else(|| KernelError::Operation("shell: outer rim edge was not copied".into()))?;
                let outer_v0 = self.copier.vertex(orig_edge.v0).ok_or_else(|| KernelError::Operation("shell: outer rim vertex was not copied".into()))?;
                let outer_v1 = self.copier.vertex(orig_edge.v1).ok_or_else(|| KernelError::Operation("shell: outer rim vertex was not copied".into()))?;
                let directed = |range: (f64, f64)| if c.forward { range } else { (range.1, range.0) };
                let rim_surf = ruled_surface_from_curves(&orig_curve, directed(orig_edge.range), &new_curve, directed(new_range))?;
                let rim_id = body.surfaces.insert(rim_surf.clone());
                let nv0 = self.rebuild.out.vertex_new.get(&orig_edge.v0).copied().unwrap_or(orig_edge.v0);
                let nv1 = self.rebuild.out.vertex_new.get(&orig_edge.v1).copied().unwrap_or(orig_edge.v1);
                let p00 = body.vertices.get(orig_edge.v0).unwrap().position;
                let p01 = body.vertices.get(orig_edge.v1).unwrap().position;
                let p10 = body.vertices.get(nv0).unwrap().position;
                let p11 = body.vertices.get(nv1).unwrap().position;
                let vert_a = *self.rim_connectors.entry(orig_edge.v0).or_insert_with(|| line_edge(body, p00, p10, outer_v0, nv0, Tol::DEFAULT, rec));
                let vert_b = *self.rim_connectors.entry(orig_edge.v1).or_insert_with(|| line_edge(body, p01, p11, outer_v1, nv1, Tol::DEFAULT, rec));
                let members = if c.forward { [(outer_edge, true), (vert_b, true), (new_edge, false), (vert_a, false)] } else { [(outer_edge, false), (vert_a, true), (new_edge, true), (vert_b, false)] };
                let rim_face = attach_face(body, rim_id, &members, face_data.flipped, Tol::DEFAULT, rec);
                let mut edge_geom: HashMap<EdgeId, (Curve3, (f64, f64))> = HashMap::new();
                edge_geom.insert(outer_edge, (orig_curve, orig_edge.range));
                edge_geom.insert(new_edge, (new_curve, new_range));
                edge_geom.insert(vert_a, (Curve3::Line { origin: p00, dir: p10 - p00 }, (0.0, 1.0)));
                edge_geom.insert(vert_b, (Curve3::Line { origin: p01, dir: p11 - p01 }, (0.0, 1.0)));
                set_face_pcurves(body, rim_face, &rim_surf, &edge_geom, OFFSET_TOL);
                self.shell_faces.push(rim_face);
            }
            _ => {
                let mut shell_faces = self.copier.faces().to_vec();
                for &f in &self.faces {
                    if self.open.binary_search(&f).is_ok() {
                        continue;
                    }
                    shell_faces.push(*self.rebuild.out.face_new.get(&f).ok_or_else(|| KernelError::Operation("shell: inner face was not built".into()))?);
                }
                shell_faces.extend(std::mem::take(&mut self.shell_faces));
                return Ok(StageStep::Done(StageOutput::Solid(finish_solid(body, shell_faces, rec))));
            }
        }
        Ok(StageStep::Working)
    }
}

/// 📏️ Whether walls of `thickness` meet inside a complete sphere, torus, pointed cone or cylinder.
fn walls_fill_round_solid(body: &Body, faces: &[FaceId], thickness: f64) -> bool {
    if let Some(smooth) = SmoothSolid::recognize(body, faces) {
        return matches!(smooth.offset(-thickness, OFFSET_TOL), Err(error) if error == KernelError::from(OffsetRefusal::RadiusCollapses));
    }
    let surfaces: Vec<(&Face, &Surface)> = faces.iter().filter_map(|&face| body.faces.get(face).and_then(|data| Some((data, body.surfaces.get(data.surface)?)))).collect();
    let round = surfaces.iter().find_map(|&(data, surface)| match surface {
        Surface::Cylinder { frame, radius } if outward_distance(surface, data.flipped, 1.0) > 0.0 => Some((*frame, *radius)),
        _ => None,
    });
    let Some((axis, radius)) = round else { return false };
    let caps: Vec<f64> = surfaces
        .iter()
        .filter_map(|&(_, surface)| match surface {
            Surface::Plane { frame } if frame.z.cross(axis.z).norm() <= 1e-9 => Some((frame.origin - axis.origin).dot(axis.z)),
            _ => None,
        })
        .collect();
    faces.len() == 3 && caps.len() == 2 && (thickness >= radius - OFFSET_TOL || 2.0 * thickness >= (caps[1] - caps[0]).abs() - OFFSET_TOL)
}

/// 🐚️ Shell of a solid whose cavity changes shape or runs out: the faces of a convex cavity are cut
/// out one per unit; without any cavity left the solid is copied unchanged, one face per unit.
pub struct ReshapedShellJob {
    cavity: Option<(ConvexPlanes, Vec<f64>)>,
    open: bool,
    faces: Vec<FaceId>,
    polygons: Vec<Vec<Pnt3>>,
    inner: Option<SolidId>,
    copier: FaceCopier,
    shells: Vec<usize>,
    untouched: OffsetAdjustment,
    adjustments: Vec<OffsetAdjustment>,
    plan: Plan,
}

impl ReshapedShellJob {
    fn new(cavity: Option<(ConvexPlanes, Vec<f64>)>, open: bool, faces: Vec<FaceId>) -> Self {
        let clips = cavity.as_ref().map_or(0, |(convex, _)| convex.face_count());
        let plan = Plan::new(&[("surfaces", clips), ("copy", faces.len()), ("close", 1)]);
        let shells = vec![faces.len()];
        Self { cavity, open, faces, polygons: Vec::new(), inner: None, copier: FaceCopier::default(), shells, untouched: OffsetAdjustment::NoCavityLeft, adjustments: Vec::new(), plan }
    }

    /// 🫙️ The job that returns `solid` as it is and says why.
    fn unchanged(body: &Body, solid: SolidId, why: OffsetAdjustment) -> Self {
        Self { shells: shell_sizes(body, solid), untouched: why, ..Self::new(None, false, body.solid_faces(solid)) }
    }
}

impl StagedOperation for ReshapedShellJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(self.cavity.release() || self.faces.release() || self.polygons.release() || self.copier.release() || self.shells.release() || self.adjustments.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("shell job already finished".into()))?;
        match unit.phase {
            0 => {
                if let Some((convex, moves)) = &self.cavity {
                    self.polygons.push(convex.polygon(unit.index, moves));
                    if unit.index + 1 == convex.face_count() {
                        if let Some(built) = planar_solid(body, &self.polygons, rec) {
                            if self.open {
                                return Err(OffsetRefusal::EdgeCollapses.into());
                            }
                            self.adjustments = convex.changes(&built);
                            self.inner = Some(built.solid);
                        }
                    }
                }
            }
            1 => {
                if self.inner.is_none() {
                    self.copier.copy(body, self.faces[unit.index], rec)?;
                }
            }
            _ => {
                let Some(inner) = self.inner else {
                    self.adjustments = vec![self.untouched];
                    return Ok(StageStep::Done(StageOutput::Solid(close_shells(body, self.copier.faces(), &self.shells, rec))));
                };
                return Ok(StageStep::Done(StageOutput::Solid(nest_cavity(body, std::mem::take(&mut self.faces), inner, rec))));
            }
        }
        Ok(StageStep::Working)
    }
}

/// 🫧️ Turns the faces of `inner` into the cavity of a solid bounded by `outer`.
fn nest_cavity(body: &mut Body, outer: Vec<FaceId>, inner: SolidId, rec: &mut OpRecorder) -> SolidId {
    let inner_faces = body.solid_faces(inner);
    for &f in &inner_faces {
        if let Some(fd) = body.faces.get_mut(f) {
            fd.flipped = !fd.flipped;
        }
    }
    retire_solid_scaffold(body, inner, rec);
    let outer_shell = add_shell(body, outer, rec);
    let inner_shell = add_shell(body, inner_faces, rec);
    add_solid(body, outer_shell, vec![inner_shell], rec)
}

/// 🐚️ Resumable [`shell_solid_with_open_faces`]: closed when no face is open, otherwise
/// [`OpenShellJob`]; [`ReshapedShellJob`] when the walls change or swallow the cavity.
pub enum ShellJob {
    Closed(Box<ClosedShellJob>),
    Open(Box<OpenShellJob>),
    Reshaped(Box<ReshapedShellJob>),
}

impl ShellJob {
    /// 🐚️ Plans a shell of `solid` with wall `thickness` leaving `open_faces` open.
    pub fn new(body: &Body, solid: SolidId, thickness: f64, open_faces: &[FaceId]) -> Result<Self, KernelError> {
        if !thickness.is_finite() || thickness < 0.0 {
            return Err(KernelError::InvalidInput("shell thickness must not be negative".into()));
        }
        if body.solids.get(solid).is_none() {
            return Err(KernelError::MissingEntity(format!("solid {solid}")));
        }
        if thickness <= 1e-15 {
            return Ok(Self::Reshaped(Box::new(ReshapedShellJob::unchanged(body, solid, OffsetAdjustment::AmountZero))));
        }
        let faces = body.solid_faces(solid);
        let keeps_a_face = faces.iter().any(|face| !open_faces.contains(face)) && open_faces.iter().all(|face| faces.contains(face));
        if keeps_a_face && walls_fill_round_solid(body, &faces, thickness) {
            return Ok(Self::Reshaped(Box::new(ReshapedShellJob::new(None, !open_faces.is_empty(), faces))));
        }
        if let Some(convex) = ConvexPlanes::without_collapsed(body, solid, -thickness).filter(|_| open_faces.is_empty()) {
            let moves = vec![-thickness; convex.face_count()];
            return Ok(Self::Reshaped(Box::new(ReshapedShellJob::new(Some((convex, moves)), false, faces))));
        }
        if let Some(convex) = ConvexPlanes::recognize(body, solid) {
            if keeps_a_face {
                let moves: Vec<f64> = faces.iter().map(|face| if open_faces.contains(face) { 0.0 } else { -thickness }).collect();
                if !convex.survives(&moves) {
                    return Ok(Self::Reshaped(Box::new(ReshapedShellJob::new(Some((convex, moves)), !open_faces.is_empty(), faces))));
                }
            }
        }
        if !open_faces.is_empty() {
            return Ok(Self::Open(Box::new(OpenShellJob::new(body, solid, thickness, open_faces)?)));
        }
        let inner = OffsetSolidJob::new(body, solid, -thickness, OffsetCorner::Sharp)?;
        Ok(Self::Closed(Box::new(ClosedShellJob { outer_faces: body.solid_faces(solid), inner })))
    }

    /// 🔧️ What the shell changed beyond the request; complete once the job is done.
    pub fn adjustments(&self) -> &[OffsetAdjustment] {
        match self {
            Self::Closed(job) => job.inner.adjustments(),
            Self::Open(_) => &[],
            Self::Reshaped(job) => &job.adjustments,
        }
    }
}

impl StagedOperation for ShellJob {
    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.adjustments().iter().map(|adjustment| adjustment.notice()).collect()
    }

    fn progress(&self) -> StageProgress {
        match self {
            Self::Closed(job) => job.progress(),
            Self::Open(job) => job.progress(),
            Self::Reshaped(job) => job.progress(),
        }
    }

    fn close(&mut self) -> bool {
        match self {
            Self::Closed(job) => job.close(),
            Self::Open(job) => job.close(),
            Self::Reshaped(job) => job.close(),
        }
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        match self {
            Self::Closed(job) => job.advance(body, rec),
            Self::Open(job) => job.advance(body, rec),
            Self::Reshaped(job) => job.advance(body, rec),
        }
    }
}

// #endregion 🔖️Shell

// #region 🔖️Draft

/// 📐️ The faces a draft of `selected` moves, with what that changes: each selected plane or axial
/// cylinder together with every face it continues into without a crease, which has to taper with it.
/// A group reaching a face that cannot taper stays as it is.
fn draft_groups(body: &Body, solid_faces: &[FaceId], selected: &[FaceId], neutral: (Pnt3, Vec3), pull: Vec3, angle: f64) -> (Vec<FaceId>, Vec<OffsetAdjustment>) {
    let scope: HashSet<FaceId> = solid_faces.iter().copied().collect();
    let surface_of = |face: FaceId| body.faces.get(face).and_then(|data| Some((body.surfaces.get(data.surface)?, data.flipped)));
    let tapers = |face: FaceId| surface_of(face).is_some_and(|(surface, flipped)| draft_one_surface(surface, flipped, neutral, pull, angle).is_ok());
    let mut drafted: Vec<FaceId> = Vec::new();
    let mut seen: HashSet<FaceId> = HashSet::new();
    for &seed in selected {
        if seen.contains(&seed) {
            continue;
        }
        let mut group = vec![seed];
        let mut blocked = !(matches!(surface_of(seed), Some((Surface::Plane { .. }, _))) || tapers(seed));
        let mut next = 0;
        while next < group.len() && !blocked {
            let face = group[next];
            next += 1;
            for coedge in body.face_coedges(face) {
                let Some(edge) = body.coedges.get(coedge).map(|coedge| coedge.edge) else { continue };
                let Some((entity, curve)) = body.edges.get(edge).and_then(|entity| Some((entity, body.curves3.get(entity.curve)?))) else { continue };
                let middle = curve.eval(0.5 * (entity.range.0 + entity.range.1));
                for other in edge_unique_faces(body, &scope, edge) {
                    if other != face && !group.contains(&other) && tangent_at(body, face, other, middle) {
                        if tapers(other) {
                            group.push(other);
                        } else {
                            blocked = true;
                        }
                    }
                }
            }
        }
        seen.extend(group.iter().copied());
        if !blocked {
            drafted.extend(group);
        }
    }
    let requested: HashSet<FaceId> = selected.iter().copied().collect();
    let cones = drafted.iter().filter(|&&face| matches!(surface_of(face), Some((Surface::Cylinder { .. }, _)))).count();
    let followed = drafted.iter().filter(|face| !requested.contains(face)).count();
    let left = requested.iter().filter(|face| !drafted.contains(face)).count();
    let adjustments = [(cones, OffsetAdjustment::CylindersDraftedToCones { count: cones }), (followed, OffsetAdjustment::TangentFacesDrafted { count: followed }), (left, OffsetAdjustment::FacesLeftUndrafted { count: left })]
        .into_iter()
        .filter_map(|(count, adjustment)| (count > 0).then_some(adjustment))
        .collect();
    (drafted, adjustments)
}

/// 📐️ Resumable [`draft_angle`]: one unit drafts one face's surface, the shared [`Rebuild`] passes
/// recompute every adjacent vertex, edge and face, then one unit closes the solid.
pub struct DraftJob {
    drafted: Vec<FaceId>,
    solid_faces: Vec<FaceId>,
    shells: Vec<usize>,
    neutral: (Pnt3, Vec3),
    pull: Vec3,
    angle: f64,
    rebuild: Rebuild,
    adjustments: Vec<OffsetAdjustment>,
    plan: Plan,
}

impl DraftJob {
    /// 📐️ Plans `angle_rad` of draft on `faces` of `solid` about the neutral plane.
    pub fn new(body: &Body, solid: SolidId, faces: &[FaceId], pull_dir: Vec3, (neutral_origin, neutral_normal): (Pnt3, Vec3), angle_rad: f64) -> Result<Self, KernelError> {
        if body.solids.get(solid).is_none() {
            return Err(KernelError::MissingEntity(format!("solid {solid}")));
        }
        if !(angle_rad.abs() < std::f64::consts::FRAC_PI_2) {
            return Err(OffsetRefusal::DraftAngleRange.into());
        }
        if faces.is_empty() {
            return Err(KernelError::InvalidInput("draft requires at least one face".into()));
        }
        let pull = pull_dir.normalized().ok_or_else(|| KernelError::InvalidInput("pull direction must be non-zero".into()))?;
        let nn = neutral_normal.normalized().ok_or_else(|| KernelError::InvalidInput("neutral plane normal must be non-zero".into()))?;
        let solid_faces = body.solid_faces(solid);
        for f in faces {
            if !solid_faces.contains(f) {
                return Err(KernelError::MissingEntity("draft face is not on the solid".into()));
            }
        }
        let (drafted, adjustments) = if angle_rad.abs() > 1e-15 { draft_groups(body, &solid_faces, faces, (neutral_origin, nn), pull, angle_rad) } else { (Vec::new(), vec![OffsetAdjustment::AmountZero]) };
        let rebuild = Rebuild::new(body, solid, Policy::Draft, solid_faces.iter().copied().collect(), OFFSET_TOL);
        let [vertices, edges, rebuilt_faces] = rebuild.counts();
        let plan = Plan::new(&[("surfaces", drafted.len()), ("vertices", vertices), ("edges", edges), ("faces", rebuilt_faces), ("close", 1)]);
        Ok(Self { drafted, solid_faces, shells: shell_sizes(body, solid), neutral: (neutral_origin, nn), pull, angle: angle_rad, rebuild, adjustments, plan })
    }

    /// 🔧️ What the draft changes beyond the request.
    pub fn adjustments(&self) -> &[OffsetAdjustment] {
        &self.adjustments
    }
}

impl StagedOperation for DraftJob {
    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.adjustments().iter().map(|adjustment| adjustment.notice()).collect()
    }

    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(self.drafted.release() || self.solid_faces.release() || self.shells.release() || self.rebuild.release() || self.adjustments.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("draft job already finished".into()))?;
        match unit.phase {
            0 => {
                let f = self.drafted[unit.index];
                let fd = body.faces.get(f).unwrap();
                let surface = body.surfaces.get(fd.surface).unwrap().clone();
                let drafted = draft_one_surface(&surface, fd.flipped, self.neutral, self.pull, self.angle)?;
                if radial_handedness(&drafted) != radial_handedness(&surface) {
                    self.rebuild.turned.insert(f);
                }
                self.rebuild.surfaces.insert(f, drafted);
            }
            VERTICES => self.rebuild.vertex(body, rec, unit.index)?,
            EDGES => self.rebuild.edge(body, rec, unit.index)?,
            FACES => self.rebuild.face(body, rec, unit.index)?,
            _ => {
                let mut out_faces = Vec::with_capacity(self.solid_faces.len());
                for f in &self.solid_faces {
                    out_faces.push(*self.rebuild.out.face_new.get(f).ok_or_else(|| KernelError::Operation("draft: face was not rebuilt".into()))?);
                }
                return Ok(StageStep::Done(StageOutput::Solid(close_shells(body, &out_faces, &self.shells, rec))));
            }
        }
        Ok(StageStep::Working)
    }
}

// #endregion 🔖️Draft

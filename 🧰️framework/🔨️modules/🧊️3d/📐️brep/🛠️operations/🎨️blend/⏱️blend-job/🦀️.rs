//! ⏱️ Blend job: the member and minted records, the pcurve branch alignment, the phase indices and the resumable blend job with its staged operation. See [`super`].

use super::*;
use semio_framework_3d_brep_representation::arena::LoopId;

// #region 🔖️Surgery
/// 🎨️ One coedge of a face being built: the edge, its traversal sense, and the exact p-curve that
/// edge carries ON THIS face.
pub(super) struct Member {
    pub(super) edge: EdgeId,
    pub(super) forward: bool,
    pub(super) pcurve: Curve2,
    pub(super) prange: (f64, f64),
}

/// 🎨️ Everything the assembly mints, keyed so both faces of a shared edge reach the same entity.
/// Vertices and edges are welded by position, so faces a blend consumes leave no doubled or
/// zero-length entity behind; a flag says an edge runs against the curve that asked for it.
#[derive(Default)]
pub(super) struct Minted {
    vertices: Vec<(Pnt3, VertexId)>,
    welded: Vec<EdgeId>,
    pub(super) edges: BTreeMap<EdgeId, EdgeId>,
    pub(super) ranges: BTreeMap<EdgeId, (f64, f64)>,
    pub(super) tangency: BTreeMap<(EdgeId, usize), (EdgeId, bool)>,
    pub(super) ends: BTreeMap<(EdgeId, usize), Vec<(EdgeId, bool)>>,
    pub(super) rings: BTreeMap<VertexId, Vec<Vec<(EdgeId, bool)>>>,
    pub(super) splices: BTreeMap<VertexId, (EdgeId, bool)>,
}

/// 🎨️ A curve's midpoint and travel direction over `range`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn middle(curve: &Curve3, range: (f64, f64)) -> (Pnt3, Vec3) {
    let t = 0.5 * (range.0 + range.1);
    (curve.eval(t), curve.d1(t) * (range.1 - range.0).signum())
}

impl Minted {
    /// 🎨️ The result vertex at `point`, minted on first use.
    pub(super) fn vertex(&mut self, body: &mut Body, point: Pnt3, rec: &mut OpRecorder) -> VertexId {
        if let Some((_, id)) = self.vertices.iter().find(|(at, _)| at.distance(point) <= WELD) {
            return *id;
        }
        let id = make_vertex(body, point, Tol::DEFAULT, rec);
        self.vertices.push((point, id));
        id
    }

    /// 🧵️ The result edge of one stretch of a corner or patch end, flagged when it runs against it.
    pub(super) fn piece(&mut self, body: &mut Body, (curve, range, against): &Piece, rec: &mut OpRecorder) -> Option<(EdgeId, bool)> {
        let ends = [self.vertex(body, curve.eval(range.0), rec), self.vertex(body, curve.eval(range.1), rec)];
        self.edge(body, curve, None, *range, ends, rec).map(|(edge, reversed)| (edge, reversed != *against))
    }

    /// 🎨️ The result edge running over `range` of `curve`: `None` when it has vanished, the edge
    /// already there when one coincides with it.
    pub(super) fn edge(&mut self, body: &mut Body, curve: &Curve3, stored: Option<Curve3Id>, range: (f64, f64), [v0, v1]: [VertexId; 2], rec: &mut OpRecorder) -> Option<(EdgeId, bool)> {
        let (point, tangent) = middle(curve, range);
        if v0 == v1 && body.vertices.get(v0).is_some_and(|v| v.position.distance(point) <= WELD) {
            return None;
        }
        for &id in &self.welded {
            let Some(edge) = body.edges.get(id) else { continue };
            if (edge.v0, edge.v1) != (v0, v1) && (edge.v0, edge.v1) != (v1, v0) {
                continue;
            }
            let Some(other) = body.curves3.get(edge.curve) else { continue };
            let (there, along) = middle(other, edge.range);
            if there.distance(point) <= WELD {
                return Some((id, along.dot(tangent) < 0.0));
            }
        }
        let curve_id = match stored {
            Some(id) => id,
            None => body.curves3.insert(curve.clone()),
        };
        let id = make_edge(body, curve_id, range, v0, v1, Tol::DEFAULT, rec);
        self.welded.push(id);
        Some((id, false))
    }
}

/// 🎨️ Shifts each member's p-curve by whole periods so the ring is CONTINUOUS in the face's own
/// `(u, v)`, chaining every member's start onto its predecessor's end.
///
/// Each p-curve is derived independently, and an inversion on a periodic surface answers in
/// whichever branch its own `atan2` landed in — so a corner patch's three arcs could come back at
/// `u = 0`, `u = −π/2` and `u = 3π/2`, all three geometrically right and the polygon between them
/// three times too wide, winding backwards. A pole is exempt on purpose: two meridians meeting
/// there legitimately carry different `u`, and shifting one onto the other would collapse the lune
/// — the chain simply carries the arriving branch forward, which is what the departing arc's own
/// `u` is then measured against.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn align_pcurve_branches(surface: &Surface, members: &mut [Member]) {
    let (u_periodic, v_periodic) = (surface.is_u_periodic(), surface.is_v_periodic());
    if !u_periodic && !v_periodic {
        return;
    }
    let mut previous: Option<Pnt2> = None;
    for member in members.iter_mut() {
        let (start_at, end_at) = if member.forward { (member.prange.0, member.prange.1) } else { (member.prange.1, member.prange.0) };
        if let Some(previous) = previous {
            let start = member.pcurve.eval(start_at);
            let du = if u_periodic { ((previous.x - start.x) / TAU).round() * TAU } else { 0.0 };
            let dv = if v_periodic { ((previous.y - start.y) / TAU).round() * TAU } else { 0.0 };
            if du != 0.0 || dv != 0.0 {
                member.pcurve = member.pcurve.translated(Vec2::new(du, dv));
            }
        }
        previous = Some(member.pcurve.eval(end_at));
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn attach_with_pcurves(body: &mut Body, surface: SurfaceId, members: &mut [Member], holes: &mut [Vec<Member>], flipped: bool, rec: &mut OpRecorder) -> FaceId {
    let support = body.surfaces.get(surface).expect("face surface").clone();
    let outer = attach_ring(body, &support, members);
    let inners: Vec<LoopId> = holes.iter_mut().map(|ring| attach_ring(body, &support, ring)).collect();
    let face = add_face(body, surface, Some(outer), inners.clone(), flipped, Tol::DEFAULT, rec);
    for ring in inners.into_iter().chain([outer]) {
        body.loops.get_mut(ring).unwrap().face = face;
    }
    face
}

/// 🎨️ One boundary ring of a face being built, with its p-curves; the owning face is bound afterwards.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn attach_ring(body: &mut Body, support: &Surface, members: &mut [Member]) -> LoopId {
    align_pcurve_branches(support, members);
    let pairs: Vec<(EdgeId, bool)> = members.iter().map(|m| (m.edge, m.forward)).collect();
    let ring = make_loop(body, FaceId::from_raw(0, 0), &pairs);
    for (cid, member) in body.loop_coedges(ring).into_iter().zip(members) {
        let pcurve = body.curves2.insert(member.pcurve.clone());
        let coedge = body.coedges.get_mut(cid).unwrap();
        coedge.pcurve = Some(pcurve);
        coedge.prange = member.prange;
    }
    ring
}

/// 🎨️ Phase indices of a [`BlendJob`] plan, in execution order.
const PATCHES: usize = 0;

const CORNERS: usize = 1;

const FIT: usize = 2;

const TRIM: usize = 3;

const CORNER_VERTICES: usize = 4;

const CARRIED: usize = 5;

const SEAMS: usize = 6;

const FACES: usize = 7;

const PATCH_FACES: usize = 8;

const CORNER_FACES: usize = 9;

/// 📏️ The most times the amounts are rescaled while looking for the largest that fits.
const FIT_ROUNDS: usize = 4;

/// ⏱️ The blend engine as a resumable job: one unit builds one patch (per selected edge), classifies
/// one corner (per reached vertex), rebuilds one patch or corner while looking for the largest amount
/// that fits, trims one patch, mints one corner's vertices, carries one
/// unblended edge, mints one patch's seam edges, rebuilds one original face, assembles one patch
/// face or one corner face, and finally closes the shell. The input solid is never touched — every
/// entity of the result is freshly minted — so a job that is abandoned leaves only unreachable
/// garbage in the body it ran in.
pub struct BlendJob {
    pub(super) spec: BlendSpec,
    requested: [f64; 2],
    rounds: usize,
    pub(super) solid_faces: BTreeSet<FaceId>,
    selected: Vec<EdgeId>,
    pub(super) incident: Vec<(VertexId, Vec<EdgeId>)>,
    carried: Vec<EdgeId>,
    face_order: Vec<FaceId>,
    hole_edges: Vec<EdgeId>,
    pub(super) patches: BTreeMap<EdgeId, Patch>,
    pub(super) corners: BTreeMap<VertexId, Corner>,
    pub(super) minted: Minted,
    pub(super) faces: Vec<FaceId>,
    pub(super) plan: Plan,
    pub(super) adjustments: Vec<BlendAdjustment>,
    constant: BTreeSet<EdgeId>,
    balls: BTreeSet<EdgeId>,
    shared_corners: usize,
    unchanged: Option<SolidId>,
    pub(super) radii: BTreeMap<EdgeId, BlendSpec>,
    pub(super) staged: Option<Box<Staged>>,
    pub(super) prior: usize,
    cavity_of: BTreeMap<FaceId, usize>,
    cavities: Vec<Vec<FaceId>>,
}

impl BlendJob {
    /// 🎨️ Plans a constant-radius fillet of `edges` of `solid` after validating the request.
    pub fn fillet(body: &Body, solid: SolidId, edges: &[EdgeId], radius: f64) -> Result<Self, KernelError> {
        require_amounts(&[radius])?;
        validate_blend_request(body, solid, edges)?;
        if radius == 0.0 {
            return Ok(Self::keep(solid, BlendSpec::Fillet(radius), BlendAdjustment::ZeroAmount));
        }
        Self::plan(body, solid, edges, BlendSpec::Fillet(radius))
    }

    /// 🎨️ Plans a linearly varying fillet of every one of `edges` after validating the request. Edges
    /// sharing a vertex keep their radii where every shared vertex has a common ball ([`shares_ball`]);
    /// otherwise they take the smaller radius over their whole length, so that their corner exists.
    pub fn variable_fillet(body: &Body, solid: SolidId, edges: &[EdgeId], r0: f64, r1: f64) -> Result<Self, KernelError> {
        require_amounts(&[r0, r1])?;
        validate_blend_request(body, solid, edges)?;
        if r0 == 0.0 && r1 == 0.0 {
            return Ok(Self::keep(solid, BlendSpec::VariableFillet(r0, r1), BlendAdjustment::ZeroAmount));
        }
        if r0 == 0.0 || r1 == 0.0 {
            return Err(BlendRefusal::VariableZeroEnd.into());
        }
        let mut reached: BTreeMap<VertexId, Vec<EdgeId>> = BTreeMap::new();
        for &edge in edges.iter().collect::<BTreeSet<_>>() {
            let ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
            for vertex in BTreeSet::from([ent.v0, ent.v1]) {
                reached.entry(vertex).or_default().push(edge);
            }
        }
        reached.retain(|_, here| here.len() > 1);
        let mut job = Self::plan(body, solid, edges, BlendSpec::VariableFillet(r0, r1))?;
        job.shared_corners = reached.len();
        if r0 != r1 {
            let shared: BTreeSet<EdgeId> = reached.values().flatten().copied().collect();
            if job.hole_edges.is_empty() && reached.iter().all(|(&vertex, here)| shares_ball(body, &job.solid_faces, vertex, here, r0, r1)) {
                job.balls = shared;
            } else {
                job.take_smaller_radius(shared);
            }
        }
        Ok(job)
    }

    /// 📏️ Blends `shared`, the edges that meet at a corner, with the smaller radius and says so.
    fn take_smaller_radius(&mut self, shared: BTreeSet<EdgeId>) {
        if shared.is_empty() {
            return;
        }
        let [r0, r1] = self.requested;
        self.adjustments.push(BlendAdjustment::SharedCornerRadius { requested: [r0, r1], used: r0.min(r1), edges: shared.len(), corners: self.shared_corners });
        self.constant = shared;
    }

    /// 🎨️ Plans an asymmetric chamfer of `edges` of `solid` after validating the request.
    pub fn chamfer(body: &Body, solid: SolidId, edges: &[EdgeId], d1: f64, d2: f64) -> Result<Self, KernelError> {
        require_amounts(&[d1, d2])?;
        validate_blend_request(body, solid, edges)?;
        if d1 == 0.0 || d2 == 0.0 {
            return Ok(Self::keep(solid, BlendSpec::Chamfer(d1, d2), BlendAdjustment::ZeroAmount));
        }
        Self::plan(body, solid, edges, BlendSpec::Chamfer(d1, d2))
    }

    /// 🔗️ The job `plan` makes of `edges`, or, when `chain` is set, of their tangent chain
    /// ([`tangent_chain`]), saying how many edges that added.
    pub fn chained(body: &Body, solid: SolidId, edges: &[EdgeId], chain: bool, plan: impl FnOnce(&[EdgeId]) -> Result<Self, KernelError>) -> Result<Self, KernelError> {
        if !chain {
            return plan(edges);
        }
        validate_blend_request(body, solid, edges)?;
        let (selected, added) = tangent_chain(body, solid, edges)?;
        let mut job = plan(&selected)?;
        if added > 0 && job.unchanged.is_none() {
            job.adjustments.insert(0, BlendAdjustment::TangentChain { selected: selected.len(), added });
        }
        Ok(job)
    }

    pub(super) fn plan(body: &Body, solid: SolidId, edges: &[EdgeId], spec: BlendSpec) -> Result<Self, KernelError> {
        let record = body.solids.get(solid).ok_or_else(|| KernelError::MissingEntity("solid".into()))?;
        let solid_faces: BTreeSet<FaceId> = body.shell_faces(record.outer).into_iter().collect();
        let cavity_of: BTreeMap<FaceId, usize> = record.inners.iter().enumerate().flat_map(|(cavity, &shell)| body.shell_faces(shell).into_iter().map(move |face| (face, cavity))).collect();
        let cavities = vec![Vec::new(); record.inners.len()];
        let outer_edges: BTreeSet<EdgeId> = solid_faces.iter().flat_map(|&face| body.face_coedges(face)).filter_map(|c| body.coedges.get(c).map(|c| c.edge)).collect();
        let requested: BTreeSet<EdgeId> = edges.iter().copied().collect();
        let selected_set: BTreeSet<EdgeId> = requested.intersection(&outer_edges).copied().collect();
        let skipped = requested.len() - selected_set.len();
        if selected_set.is_empty() {
            return Ok(Self::keep(solid, spec, BlendAdjustment::CavityEdgesSkipped { edges: skipped }));
        }
        let mut adjustments = Vec::new();
        if skipped > 0 {
            adjustments.push(BlendAdjustment::CavityEdgesSkipped { edges: skipped });
        }
        if !cavities.is_empty() {
            adjustments.push(BlendAdjustment::CavitiesCarried { cavities: cavities.len() });
        }
        let mut incident: BTreeMap<VertexId, Vec<EdgeId>> = BTreeMap::new();
        for &edge in &selected_set {
            let ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
            incident.entry(ent.v0).or_default().push(edge);
            if ent.v1 != ent.v0 {
                incident.entry(ent.v1).or_default().push(edge);
            }
        }
        let carried: Vec<EdgeId> = solid_edge_set(body, solid).into_iter().filter(|edge| !selected_set.contains(edge)).collect();
        let mut hole_edges = hole_feature_edges(body, &solid_faces, &selected_set)?;
        for &face in cavity_of.keys() {
            let surface = body.faces.get(face).and_then(|f| body.surfaces.get(f.surface)).ok_or_else(|| KernelError::MissingEntity("surface".into()))?;
            if !matches!(surface, Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. }) {
                return Err(BlendRefusal::HoleSurface.into());
            }
        }
        hole_edges.extend(carried.iter().copied().filter(|edge| !outer_edges.contains(edge)));
        let selected: Vec<EdgeId> = selected_set.into_iter().collect();
        let face_order: Vec<FaceId> = solid_faces.iter().chain(cavity_of.keys()).copied().collect();
        let plan = Plan::new(&[
            ("patches", selected.len()),
            ("corners", incident.len()),
            ("fit", 0),
            ("trim", selected.len()),
            ("corner-vertices", incident.len()),
            ("carried-edges", carried.len()),
            ("seams", selected.len()),
            ("faces", face_order.len()),
            ("patch-faces", selected.len()),
            ("corner-faces", incident.len()),
            ("assemble", 1),
        ]);
        let minted = Minted::default();
        Ok(Self { spec, requested: spec.amounts(), rounds: 0, solid_faces, selected, incident: incident.into_iter().collect(), carried, face_order, hole_edges, patches: BTreeMap::new(), corners: BTreeMap::new(), minted, faces: Vec::new(), plan, adjustments, constant: BTreeSet::new(), balls: BTreeSet::new(), shared_corners: 0, unchanged: None, radii: BTreeMap::new(), staged: None, prior: 0, cavity_of, cavities })
    }

    /// 🎨️ A job whose one unit hands `solid` back as it is, saying why.
    pub(super) fn keep(solid: SolidId, spec: BlendSpec, adjustment: BlendAdjustment) -> Self {
        Self {
            spec,
            requested: spec.amounts(),
            rounds: 0,
            solid_faces: BTreeSet::new(),
            selected: Vec::new(),
            incident: Vec::new(),
            carried: Vec::new(),
            face_order: Vec::new(),
            hole_edges: Vec::new(),
            patches: BTreeMap::new(),
            corners: BTreeMap::new(),
            minted: Minted::default(),
            faces: Vec::new(),
            plan: Plan::new(&[("assemble", 1)]),
            adjustments: vec![adjustment],
            constant: BTreeSet::new(),
            balls: BTreeSet::new(),
            shared_corners: 0,
            unchanged: Some(solid),
            radii: BTreeMap::new(),
            staged: None,
            prior: 0,
            cavity_of: BTreeMap::new(),
            cavities: Vec::new(),
        }
    }

    /// 🔧️ What the job changed so far; final once it is done.
    pub fn adjustments(&self) -> &[BlendAdjustment] {
        &self.adjustments
    }

    /// 🎨️ What is built along `edge`: the request's blend, or the smaller constant radius where
    /// variable edges share a corner.
    fn spec_of(&self, edge: EdgeId) -> BlendSpec {
        if let Some(&spec) = self.radii.get(&edge) {
            return spec;
        }
        match self.spec {
            BlendSpec::VariableFillet(r0, r1) if self.constant.contains(&edge) => BlendSpec::Fillet(r0.min(r1)),
            spec => spec,
        }
    }

    /// 🎨️ Builds the patch of one selected edge.
    fn patch(&mut self, body: &Body, edge: EdgeId) -> Result<(), KernelError> {
        self.patches.insert(edge, build_patch(body, edge, &self.solid_faces, self.spec_of(edge))?);
        Ok(())
    }

    /// 🎨️ Classifies the corner at one reached vertex.
    fn corner(&mut self, body: &Body, index: usize) -> Result<(), KernelError> {
        let (vertex, here) = &self.incident[index];
        self.corners.insert(*vertex, build_corner(body, *vertex, here, &self.patches, &self.solid_faces, self.spec_of(here[0]))?);
        Ok(())
    }

    /// 📏️ The factor on the amounts at which the tightest straight edge just vanishes, when one is
    /// shorter than nothing: every length here is linear in the amounts.
    fn excess(&self, body: &Body) -> Result<Option<f64>, KernelError> {
        let position = |vertex: VertexId| body.vertices.get(vertex).map(|v| v.position).ok_or_else(|| KernelError::MissingEntity("vertex".into()));
        let mut lengths = Vec::new();
        for (&edge, patch) in self.patches.iter().filter(|(_, patch)| !patch.closed) {
            let [start, end] = patch.end_vertex;
            let along = position(end)? - position(start)?;
            for i in 0..2 {
                if let Curve3::Line { dir, .. } = patch.tangency(i) {
                    let at = |vertex: VertexId| self.corners[&vertex].runs[&(edge, patch.faces[i])];
                    lengths.push((along.norm(), (at(end) - at(start)) * dir.dot(along).signum() * dir.norm()));
                }
            }
        }
        for &edge in &self.carried {
            let ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
            let Some(Curve3::Line { dir, .. }) = body.curves3.get(ent.curve) else { continue };
            if !self.corners.contains_key(&ent.v0) && !self.corners.contains_key(&ent.v1) {
                continue;
            }
            let params = carried_params(body, edge, &self.corners, &self.solid_faces)?;
            let span = ent.range.1 - ent.range.0;
            lengths.push((span.abs() * dir.norm(), (params[1] - params[0]) * span.signum() * dir.norm()));
        }
        Ok(lengths.into_iter().filter(|(full, left)| *left < WELD && full - left > WELD).map(|(full, left)| full / (full - left)).reduce(f64::min))
    }

    /// 📏️ Starts the next round of the search for the largest amounts that fit, or records what was
    /// reduced once every edge and face fits. A round is one unit per patch and per corner. Corner balls
    /// that do not fit are given up for the smaller radius: their cones do not scale linearly.
    fn fit(&mut self, body: &Body) -> Result<(), KernelError> {
        let factor = if self.rounds < FIT_ROUNDS { self.excess(body)?.filter(|factor| (factor - 1.0).abs() > 1e-12) } else { None };
        if factor.is_some() && self.staged.is_some() {
            return Err(BlendRefusal::BlendsOverlap.into());
        }
        if let Some(factor) = factor {
            if !self.balls.is_empty() {
                let shared = std::mem::take(&mut self.balls);
                self.take_smaller_radius(shared);
                self.plan.grow(FIT, self.selected.len() + self.incident.len());
                return Ok(());
            }
            self.spec = self.spec.scaled(factor);
            self.rounds += 1;
            self.plan.grow(FIT, self.selected.len() + self.incident.len());
            return Ok(());
        }
        let (requested, used) = (self.requested, self.spec.amounts());
        if (0..2).any(|i| requested[i] - used[i] > 1e-6 * requested[i]) {
            self.adjustments.push(BlendAdjustment::AmountClamped { requested, used, edges: self.selected.len() });
        }
        Ok(())
    }
}

impl StagedOperation for BlendJob {
    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.adjustments.iter().map(|adjustment| adjustment.notice()).collect()
    }

    fn progress(&self) -> StageProgress {
        let here = self.plan.progress();
        StageProgress { done: self.prior + here.done, total: self.prior + here.total, ..here }
    }

    fn close(&mut self) -> bool {
        let minted = &mut self.minted;
        if minted.vertices.release() || minted.welded.release() || minted.edges.release() || minted.ranges.release() || minted.tangency.release() || minted.ends.release() || minted.rings.release() || minted.splices.release() {
            return false;
        }
        !(self.solid_faces.release() || self.selected.release() || self.incident.release() || self.carried.release() || self.face_order.release() || self.hole_edges.release() || self.patches.release() || self.corners.release() || self.faces.release() || self.adjustments.release() || self.constant.release() || self.balls.release() || self.radii.release() || self.staged.release() || self.cavity_of.release() || self.cavities.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        match self.step(body, rec) {
            Err(error) => self.recover(body, error).map(|()| StageStep::Working),
            done => done,
        }
    }
}

impl BlendJob {
    /// ⏱️ One unit of the current stage.
    fn step(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("blend job already finished".into()))?;
        if let Some(solid) = self.unchanged {
            return Ok(StageStep::Done(StageOutput::Solid(solid)));
        }
        match unit.phase {
            PATCHES => self.patch(body, self.selected[unit.index])?,
            CORNERS => {
                self.corner(body, unit.index)?;
                if unit.index + 1 == self.incident.len() {
                    self.fit(body)?;
                }
            }
            FIT => {
                let within = unit.index % (self.selected.len() + self.incident.len());
                match within.checked_sub(self.selected.len()) {
                    None => self.patch(body, self.selected[within])?,
                    Some(corner) => {
                        self.corner(body, corner)?;
                        if corner + 1 == self.incident.len() {
                            self.fit(body)?;
                        }
                    }
                }
            }
            TRIM => {
                let edge = self.selected[unit.index];
                let patch = self.patches.get_mut(&edge).expect("patch built before trimming");
                trim_patch(body, edge, patch, &self.corners)?;
                let reached: BTreeSet<VertexId> = self.incident.iter().map(|(vertex, _)| *vertex).collect();
                require_hole_clearance(body, patch, &self.hole_edges, &reached)?;
            }
            CORNER_VERTICES => {
                let corner = self.corners.get_mut(&self.incident[unit.index].0).expect("corner built before minting");
                let points: Vec<(FaceId, Pnt3)> = corner.points.iter().map(|(f, p)| (*f, *p)).collect();
                for (face, point) in points {
                    let id = self.minted.vertex(body, point, rec);
                    corner.verts.insert(face, id);
                }
                if let Some(compound) = &corner.compound {
                    let vertex = self.incident[unit.index].0;
                    let rings = compound.rings.iter().map(|(_, ring)| ring.iter().filter_map(|piece| self.minted.piece(body, piece, rec)).collect()).collect();
                    self.minted.rings.insert(vertex, rings);
                    if let Some(fresh) = compound.splice.as_ref().and_then(|(_, piece)| self.minted.piece(body, piece, rec)) {
                        self.minted.splices.insert(vertex, fresh);
                    }
                }
            }
            CARRIED => mint_carried_edge(body, self.carried[unit.index], &self.corners, &self.solid_faces, &mut self.minted, rec)?,
            SEAMS => {
                let edge = self.selected[unit.index];
                let patch = &self.patches[&edge];
                for i in 0..2 {
                    let tangency = patch.tangency(i);
                    let v0 = self.minted.vertex(body, tangency.eval(patch.run[i].0), rec);
                    let v1 = self.minted.vertex(body, tangency.eval(patch.run[i].1), rec);
                    if let Some(fresh) = self.minted.edge(body, &tangency, None, patch.run[i], [v0, v1], rec) {
                        self.minted.tangency.insert((edge, i), fresh);
                    }
                }
                for slot in 0..2 {
                    if patch.closed && slot == 1 {
                        if let Some(seam) = self.minted.ends.get(&(edge, 0)).cloned() {
                            self.minted.ends.insert((edge, 1), seam);
                        }
                        continue;
                    }
                    let fresh: Vec<(EdgeId, bool)> = patch.end_pieces(slot).iter().filter_map(|piece| self.minted.piece(body, piece, rec)).collect();
                    self.minted.ends.insert((edge, slot), fresh);
                }
            }
            FACES => {
                let face = self.face_order[unit.index];
                let rebuilt = rebuild_face(body, face, &self.patches, &self.corners, &self.minted, rec)?;
                match self.cavity_of.get(&face) {
                    Some(&cavity) => self.cavities[cavity].extend(rebuilt),
                    None => self.faces.extend(rebuilt),
                }
            }
            PATCH_FACES => {
                let edge = self.selected[unit.index];
                self.faces.extend(build_patch_face(body, edge, &self.patches[&edge], &self.minted, rec)?);
            }
            CORNER_FACES => {
                let vertex = self.incident[unit.index].0;
                if let Some(compound) = &self.corners[&vertex].compound {
                    for ((surface, _), ring) in compound.rings.iter().zip(&self.minted.rings[&vertex]) {
                        self.faces.push(build_ring_face(body, surface, ring, rec)?);
                    }
                } else if self.corners[&vertex].corner_surface.is_some() {
                    self.faces.push(build_corner_face(body, vertex, &self.corners[&vertex], &self.patches, &self.minted, rec)?);
                }
            }
            _ => {
                let shell = add_shell(body, std::mem::take(&mut self.faces), rec);
                let inners = std::mem::take(&mut self.cavities).into_iter().map(|faces| add_shell(body, faces, rec)).collect();
                let solid = add_solid(body, shell, inners, rec);
                if let Some(staged) = self.staged.as_ref().filter(|staged| !staged.rest.is_empty()) {
                    let staged = Staged { original: staged.original, edges: staged.edges.clone(), rest: staged.rest.clone() };
                    *self = self.follow(body, solid, staged)?;
                    return Ok(StageStep::Working);
                }
                let tolerance = self.patches.values().map(|patch| patch.tolerance).fold(0.0, f64::max);
                if tolerance > 0.0 {
                    self.adjustments.push(BlendAdjustment::RadiusRamp { tolerance, edges: self.patches.values().filter(|patch| patch.tolerance > 0.0).count() });
                }
                return Ok(StageStep::Done(StageOutput::Solid(solid)));
            }
        }
        Ok(StageStep::Working)
    }
}
// #endregion 🔖️Surgery

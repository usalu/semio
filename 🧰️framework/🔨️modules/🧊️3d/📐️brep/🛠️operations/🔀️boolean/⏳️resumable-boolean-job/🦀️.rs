//! ⏳️ Resumable boolean job: the boolean phases, progress, steps and admission, the boolean job with its stepping and the job constructor. See [`super`].

use super::*;

// #region ⏱️ResumableBoolean
/// ⏱️ What a [`BooleanJob`] is currently doing. Phases run in declaration order; `Complete` and
/// `Cancelled` are terminal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BooleanPhase {
    /// ✂️ Imprinting one (face-of-A, face-of-B) pair per unit.
    #[default]
    Imprint,
    /// 🧩 Applying A's queued imprints, one face per unit.
    ApplyA,
    /// 🧩 Applying B's queued imprints, one face per unit.
    ApplyB,
    /// 🎯 Classifying one piece of A against B per unit.
    ClassifyA,
    /// 🎯 Classifying one piece of B against A per unit.
    ClassifyB,
    /// 🧵 Stitching the selected faces into shells/solids and retiring the operands.
    Stitch,
    /// 🩺 Validating the result, one [`BodyValidationJob`] unit per unit.
    Validate,
    Complete,
    Cancelled,
}

impl BooleanPhase {
    /// 🏷️ The stable wire tag every host/extension/UI layer names this phase by.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Imprint => "imprint",
            Self::ApplyA => "applyA",
            Self::ApplyB => "applyB",
            Self::ClassifyA => "classifyA",
            Self::ClassifyB => "classifyB",
            Self::Stitch => "stitch",
            Self::Validate => "validate",
            Self::Complete => "complete",
            Self::Cancelled => "cancelled",
        }
    }
}

/// 📈 Progress of one resumable boolean. `units_done` never decreases. `units_total` is the plan
/// known SO FAR and is revised upward exactly once — when the stitch lands and the result's
/// validation plan (how many entities there are to check) can finally be read; nothing about the
/// post-stitch body is knowable before the stitch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BooleanProgress {
    pub units_done: usize,
    pub units_total: usize,
    pub faces_done: usize,
    pub faces_total: usize,
    pub phase: BooleanPhase,
}

/// ⏱️ Outcome of one budgeted [`BooleanJob::step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanStep {
    /// 🔁 Budget spent, work remains — call `step` again.
    Working(BooleanProgress),
    /// ✅ Terminal: the result solid is live in the body.
    Done(SolidId),
    /// 🛑 Terminal: [`BooleanJob::cancel`] retired the job; no solid is produced.
    Cancelled(BooleanProgress),
}

/// 🔀 What [`boolean_job`] admitted: either a fast path already answered (microseconds, nothing to
/// resume), or the general engine owes a resumable job.
pub enum BooleanAdmission {
    /// ⚡️ A trivial/box fast path answered exactly, in place.
    Answered(SolidId),
    /// ⏱️ The general exact engine, as a budgetable job.
    Job(BooleanJob),
}

/// ⏱️ The general exact imprint→classify→select→stitch→validate pipeline split into budgetable
/// units, so a host can run it inside an interactive step ceiling across many turns, report
/// progress, and cancel it — the boolean twin of
/// [`semio_framework_3d_brep_tessellation::TessellationJob`].
///
/// One unit is one face PAIR (imprint), one face (apply/classify) or one
/// [`BodyValidationJob`] unit (validate). Measured on `🍩️sphere-cut-with-torus` in a native debug
/// build the whole operation costs 4.5 s, of which the stitch is 1.5 s and the validation 3.0 s —
/// so the validation's per-face units are the ones that actually make this preemptible, and the
/// stitch (one unit, group + signed-volume probe + containment) is the coarsest step this design
/// admits (ticket `26/09/09/PROCEDURAL-3D-END-TO-END`).
///
/// 🚧️ A cancelled or failed job leaves the imprints it already applied in the body. Those imprints
/// live on the job's OWN working copies of the operands ([`BooleanJob::new`]), never on the
/// operands themselves, so a cancelled boolean leaves its inputs byte-identical and leaves behind
/// only unreachable garbage the next compaction reclaims; nothing is rolled back, because the
/// kernel has no transaction.
pub struct BooleanJob {
    pub(super) a: SolidId,
    pub(super) b: SolidId,
    pub(super) op: BooleanOp,
    pub(super) tol: f64,
    /// 🍃️ `a` is an open sheet: only its pieces are selected and they are never closed into a solid.
    sheet: bool,
    pub(super) pre_existing_solids: HashSet<SolidId>,
    /// ♻️ Every edge/vertex that already existed when this job was planned. the orphan sweep of [`super::stitch_and_cleanup`]
    /// may free only what the job itself minted: a bare wire's edges carry no coedge at all, so a
    /// whole-arena orphan sweep would eat every live `Wire` handle's geometry as collateral.
    pub(super) protected_edges: HashSet<EdgeId>,
    pub(super) protected_vertices: HashSet<VertexId>,
    coincident_a: HashMap<FaceId, bool>,
    /// 🧱 Pieces of B found coincident with a piece of A AFTER imprinting (a tool face lying within a
    /// stock face — the flush notch), dropped in `ClassifyB` the way a whole coincident B face is
    /// dropped up front; their A twins join `coincident_a`.
    coincident_b: HashSet<FaceId>,
    pub(super) faces_a: Vec<FaceId>,
    pub(super) faces_b: Vec<FaceId>,
    /// 🔗 Per-face-of-A support cache: the surface and AABB the whole `fb` row is tested against,
    /// read once per row instead of once per pair.
    row: Option<(Surface, semio_framework_3d_brep_representation::contract::Aabb)>,
    pub(super) weld: Vec<(Pnt3, VertexId)>,
    pub(super) pending_a: HashMap<FaceId, Vec<Pending>>,
    pub(super) pending_b: HashMap<FaceId, Vec<Pending>>,
    pieces_a: Vec<FaceId>,
    pieces_b: Vec<FaceId>,
    pub(super) selected: Vec<FaceId>,
    pub(super) result: Option<SolidId>,
    validation: Option<BodyValidationJob>,
    /// 🎯 What the result solid reaches: the result's validation visits these entities alone, so its units follow the result and not the session's arena.
    reach: Option<semio_framework_3d_brep_representation::topology::ReachSet>,
    cursor_a: usize,
    cursor_b: usize,
    apply_a: usize,
    apply_b: usize,
    classify_a: usize,
    classify_b: usize,
    pub(super) units_done: usize,
    pub(super) units_total: usize,
    pub(super) phase: BooleanPhase,
}

semio_framework_value::artifact_retire_leaf!(BooleanPhase);
semio_framework_value::artifact_retire_struct!(BooleanJob {a,b,op,tol,sheet,result,cursor_a,cursor_b,apply_a,apply_b,classify_a,classify_b,units_done,units_total,phase,pre_existing_solids,protected_edges,protected_vertices,coincident_a,coincident_b,faces_a,faces_b,row,weld,pending_a,pending_b,pieces_a,pieces_b,selected,validation,reach});

/// 🧱 The job's private working copy of `solid`, with every group of edge-adjacent coplanar planar facets (the triangles an
/// OBJ or STL box imports as) merged into one polygon face ([`merge_coplanar_planar_faces`]), so no facet diagonal is imprinted.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn merged_operand(body: &mut Body, solid: SolidId, tol: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    let copy = copy_solid(body, solid, rec)?;
    match merge_coplanar_planar_faces(body, copy, tol, rec)? {
        Some(merged) => {
            remove_solid_and_orphans(body, copy, &HashSet::new(), rec);
            Ok(merged)
        }
        None => Ok(copy),
    }
}

impl BooleanJob {
    /// 🎟️ Runs the existing result-validation producer on its actual supplied caller turn.
    pub fn step(&mut self, body:&mut Body, _rec:&mut OpRecorder, cx:&mut semio_framework_job::StepContext<'_>)->Result<BooleanStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::{ValueError,ValueRefusalKind};
        if self.phase!=BooleanPhase::Validate{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original boolean phase has no funded producer yet").into())}
        let validation=self.validation.as_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original boolean result lost its validation producer"))?;
        let grant=cx.retained_grant();let demand=validation.funded_demands_for(body,self.reach.as_ref())?;
        if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(BooleanStep::Working(self.progress()))}
        let Some((outcome,performed))=cx.with_original_effect(grant,|_,effect|validation.step_funded_for(body,self.reach.as_ref(),1,effect))?else{return Ok(BooleanStep::Working(self.progress()))};
        let mut units=0;
        semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result:outcome.map(|(receipt,step_units)|{units=step_units;semio_framework_value::retained_clone::RetainedCloneStep::Progress(receipt)}),work:performed.max(1)})?;
        self.units_done+=units;self.units_total=self.units_total.max(self.units_done.saturating_add(validation.progress().units_total.saturating_sub(validation.progress().units_done)));
        Ok(BooleanStep::Working(self.progress()))
    }

    /// 🔀 Plans the general exact boolean of `a` and `b`. Every plan input (which faces exist,
    /// which pairs are coincident, the weld table) is read ONCE here, so the walk below is a pure
    /// cursor advance.
    ///
    /// 🐛 The engine imprints DESTRUCTIVELY (it splits the faces it classifies) and the stitch then
    /// drops whatever the selection did not keep, so the plan runs on deep copies of both operands
    /// ([`copy_solid`]) and the operands themselves are never touched. Without that, one
    /// `brep.bool.fuse`/`brep.bool.cut` freed the arena entities of BOTH its inputs, and since the
    /// evaluator serves an unchanged input node from cache, the next evaluation of the same graph
    /// answered `missing handle: <digest>` for a node whose own parameters never moved
    /// (`📓️brep-boolean-input-lifetime-2026-09-15.md`).
    pub fn new(body: &mut Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<Self, KernelError> {
        Self::plan(body, (a, b), op, tol, false, rec)
    }

    /// 🍃️ [`BooleanJob::new`] for an open sheet `a` (its faces wrapped as a solid): [`BooleanOp::Intersect`] keeps the parts
    /// inside or on the solid `b`, [`BooleanOp::Cut`] the parts outside it. The result wraps exactly the kept faces, unclosed.
    pub(super) fn sheet(body: &mut Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<Self, KernelError> {
        for face in body.solid_faces(a) {
            if let Some(surface) = body.faces.get(face).and_then(|face| body.surfaces.get(face.surface)).cloned() {
                arrangement::ensure_boundary_pcurves(body, face, &surface, tol)?;
            }
        }
        Self::plan(body, (a, b), op, tol, true, rec)
    }

    fn plan(body: &mut Body, (a, b): (SolidId, SolidId), op: BooleanOp, tol: f64, sheet: bool, rec: &mut OpRecorder) -> Result<Self, KernelError> {
        let pre_existing_solids: HashSet<SolidId> = body.solids.iter().map(|(id, _)| id).collect();
        let protected_edges: HashSet<EdgeId> = body.edges.iter().map(|(id, _)| id).collect();
        let protected_vertices: HashSet<VertexId> = body.vertices.iter().map(|(id, _)| id).collect();
        let a = if sheet { copy_solid(body, a, rec)? } else { merged_operand(body, a, tol, rec)? };
        let b = merged_operand(body, b, tol, rec)?;
        let faces_a_all = body.solid_faces(a);
        let faces_b_all = body.solid_faces(b);
        let coincident = find_coincident_face_pairs(body, &faces_a_all, &faces_b_all, tol);
        let coincident_b: HashSet<FaceId> = coincident.iter().map(|&(_, fb, _)| fb).collect();
        let coincident_a: HashMap<FaceId, bool> = coincident.iter().map(|&(fa, _, aligned)| (fa, aligned)).collect();
        let faces_b: Vec<FaceId> = faces_b_all.iter().copied().filter(|f| !coincident_b.contains(f)).collect();
        let faces_a: Vec<FaceId> = faces_a_all;
        let mut weld: Vec<(Pnt3, VertexId)> = Vec::new();
        for &face in faces_a.iter().chain(faces_b_all.iter()) {
            for coedge_id in body.face_coedges(face) {
                let Some((vertex_id, _)) = body.coedge_endpoints(coedge_id) else { continue };
                let Some(vertex) = body.vertices.get(vertex_id) else { continue };
                if !weld.iter().any(|&(_, existing)| existing == vertex_id) {
                    weld.push((vertex.position, vertex_id));
                }
            }
        }
        let units_total = faces_a.len() * faces_b.len() + 2 * (faces_a.len() + faces_b.len()) + 1;
        Ok(Self {
            a,
            b,
            op,
            tol,
            sheet,
            pre_existing_solids,
            protected_edges,
            protected_vertices,
            coincident_a,
            coincident_b: HashSet::new(),
            faces_a,
            faces_b,
            row: None,
            weld,
            pending_a: HashMap::new(),
            pending_b: HashMap::new(),
            pieces_a: Vec::new(),
            pieces_b: Vec::new(),
            selected: Vec::new(),
            result: None,
            validation: None,
            reach: None,
            cursor_a: 0,
            cursor_b: 0,
            apply_a: 0,
            apply_b: 0,
            classify_a: 0,
            classify_b: 0,
            units_done: 0,
            units_total,
            phase: BooleanPhase::Imprint,
        })
    }

    /// 📈 This job's progress right now — safe to read between steps and after termination.
    pub fn progress(&self) -> BooleanProgress {
        BooleanProgress {
            units_done: self.units_done,
            units_total: self.units_total.max(self.units_done),
            faces_done: self.apply_a + self.apply_b + self.classify_a + self.classify_b,
            faces_total: 2 * (self.faces_a.len() + self.faces_b.len()),
            phase: self.phase,
        }
    }

    /// 🛑 Retires this job at the next observable boundary. A completed job is never cancelled —
    /// supersession may only retire work still in flight, never destroy a result already paid for
    /// (the same law `TessellationJob::cancel` states).
    pub fn cancel(&mut self) {
        if matches!(self.phase, BooleanPhase::Complete) {
            return;
        }
        self.phase = BooleanPhase::Cancelled;
        self.pending_a.clear();
        self.pending_b.clear();
        self.weld.clear();
        self.validation = None;
    }

    /// ✅ True once the job reached a terminal phase.
    pub fn is_terminal(&self) -> bool {
        matches!(self.phase, BooleanPhase::Complete | BooleanPhase::Cancelled)
    }

    /// 🧪️ True while the funded validation producer still owns the next unit, so the caller pays it through [`BooleanJob::step`] and every other phase through [`BooleanJob::step_budgeted`].
    pub fn is_funded_validation(&self) -> bool {
        self.phase == BooleanPhase::Validate && self.validation.as_ref().is_some_and(|validation| !validation.is_complete())
    }

    /// ♾️ Runs every remaining unit in one call — the unbudgeted façade [`boolean_solid`] is.
    pub fn run_to_completion(mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
        loop {
            match self.step_budgeted(body, rec, usize::MAX)? {
                BooleanStep::Done(id) => return Ok(id),
                BooleanStep::Cancelled(_) => return Err(KernelError::Boolean(BooleanError::InvalidResult("boolean cancelled".into()))),
                BooleanStep::Working(_) => continue,
            }
        }
    }

    /// ⏱️ Advances by at most `budget` units. A `budget` of zero is a legal progress probe that
    /// performs no work.
    pub fn step_budgeted(&mut self, body: &mut Body, rec: &mut OpRecorder, budget: usize) -> Result<BooleanStep, KernelError> {
        match self.phase {
            BooleanPhase::Complete => return Ok(BooleanStep::Done(self.result.ok_or_else(|| KernelError::Boolean(BooleanError::InvalidResult("completed boolean carries no solid".into())))?)),
            BooleanPhase::Cancelled => return Ok(BooleanStep::Cancelled(self.progress())),
            _ => {}
        }
        let mut spent = 0usize;
        while spent < budget {
            match self.phase {
                BooleanPhase::Imprint => {
                    if self.cursor_a >= self.faces_a.len() {
                        split_crossing_pieces(body, (&mut self.pending_a, &mut self.pending_b), (self.tol, &mut self.weld), rec);
                        self.phase = BooleanPhase::ApplyA;
                        continue;
                    }
                    let fa = self.faces_a[self.cursor_a];
                    if self.coincident_a.contains_key(&fa) || self.faces_b.is_empty() {
                        self.cursor_a += 1;
                        self.cursor_b = 0;
                        self.row = None;
                        continue;
                    }
                    if self.row.is_none() {
                        let Some(face_a) = body.faces.get(fa).cloned() else {
                            self.cursor_a += 1;
                            self.cursor_b = 0;
                            continue;
                        };
                        let Some(sa) = body.surfaces.get(face_a.surface).cloned() else {
                            self.cursor_a += 1;
                            self.cursor_b = 0;
                            continue;
                        };
                        let Ok(bb_a) = face_aabb(body, fa) else {
                            self.cursor_a += 1;
                            self.cursor_b = 0;
                            continue;
                        };
                        self.row = Some((sa, bb_a));
                    }
                    if self.cursor_b >= self.faces_b.len() {
                        self.cursor_a += 1;
                        self.cursor_b = 0;
                        self.row = None;
                        continue;
                    }
                    let fb = self.faces_b[self.cursor_b];
                    let (sa, bb_a) = self.row.take().expect("row cached above");
                    let outcome = imprint_face_pair(body, (fa, fb), (&sa, &bb_a), self.tol, &mut self.weld, (&mut self.pending_a, &mut self.pending_b), rec);
                    self.row = Some((sa, bb_a));
                    outcome?;
                    self.cursor_b += 1;
                }
                BooleanPhase::ApplyA => {
                    if self.apply_a >= self.faces_a.len() {
                        self.phase = BooleanPhase::ApplyB;
                        continue;
                    }
                    let fa = self.faces_a[self.apply_a];
                    if self.coincident_a.contains_key(&fa) {
                        self.pieces_a.push(fa);
                    } else {
                        match self.pending_a.remove(&fa) {
                            Some(list) => {
                                let mut splits = Vec::new();
                                let pieces = arrangement::split_face(body, fa, &list, self.tol, rec, &mut splits)?;
                                imprint_face_pairs::repoint_pending(&mut self.pending_a, &mut self.pending_b, &splits);
                                self.pieces_a.extend(pieces);
                            }
                            None => self.pieces_a.push(fa),
                        }
                    }
                    self.apply_a += 1;
                }
                BooleanPhase::ApplyB => {
                    if self.apply_b >= self.faces_b.len() {
                        self.phase = BooleanPhase::ClassifyA;
                        continue;
                    }
                    let fb = self.faces_b[self.apply_b];
                    match self.pending_b.remove(&fb) {
                        Some(list) => {
                            let mut splits = Vec::new();
                            let pieces = arrangement::split_face(body, fb, &list, self.tol, rec, &mut splits)?;
                            imprint_face_pairs::repoint_pending(&mut self.pending_a, &mut self.pending_b, &splits);
                            self.pieces_b.extend(pieces);
                        }
                        None => self.pieces_b.push(fb),
                    }
                    self.apply_b += 1;
                }
                BooleanPhase::ClassifyA => {
                    if self.classify_a == 0 {
                        for (fa, fb, aligned) in find_coincident_face_pairs(body, &self.pieces_a, &self.pieces_b, self.tol) {
                            self.coincident_a.insert(fa, aligned);
                            self.coincident_b.insert(fb);
                        }
                    }
                    if self.classify_a >= self.pieces_a.len() {
                        self.phase = if self.sheet { BooleanPhase::Stitch } else { BooleanPhase::ClassifyB };
                        continue;
                    }
                    let f = self.pieces_a[self.classify_a];
                    if let Some(&aligned) = self.coincident_a.get(&f) {
                        if if self.sheet { self.op == BooleanOp::Intersect } else { keep_coincident_boundary(self.op, aligned) } {
                            self.selected.push(f);
                        }
                    } else {
                        let class = classify_face_against_solid(body, f, self.b, self.tol)?;
                        if keep_face(self.op, true, class) && !(self.sheet && self.op == BooleanOp::Cut && class == PointClassification::OnBoundary) {
                            self.selected.push(f);
                        }
                    }
                    self.classify_a += 1;
                }
                BooleanPhase::ClassifyB => {
                    if self.classify_b >= self.pieces_b.len() {
                        self.phase = BooleanPhase::Stitch;
                        continue;
                    }
                    let f = self.pieces_b[self.classify_b];
                    if self.coincident_b.contains(&f) {
                        self.classify_b += 1;
                        continue;
                    }
                    let class = classify_face_against_solid(body, f, self.a, self.tol)?;
                    if keep_face(self.op, false, class) {
                        if matches!(self.op, BooleanOp::Cut) {
                            flip_face(body, f);
                        }
                        self.selected.push(f);
                    }
                    self.classify_b += 1;
                }
                BooleanPhase::Stitch => {
                    if self.selected.is_empty() {
                        let outcome = match self.op {
                            BooleanOp::Cut | BooleanOp::Intersect => BooleanError::EmptyResult,
                            BooleanOp::Unite => BooleanError::InvalidResult("exact boolean union kept no faces".into()),
                        };
                        return Err(KernelError::Boolean(outcome));
                    }
                    let input = StitchInput { selected: self.selected.clone(), operands: [self.a, self.b], protected_edges: std::mem::take(&mut self.protected_edges), protected_vertices: std::mem::take(&mut self.protected_vertices), tol: self.tol, sheet: self.sheet };
                    let result = stitch(body, input, rec)?;
                    self.result = Some(result);
                    if self.sheet {
                        self.phase = BooleanPhase::Complete;
                        self.units_done += 1;
                        spent += 1;
                        continue;
                    }
                    let reach = body.reachable_from(&[semio_framework_3d_brep_representation::topology::EntityRef::Solid(result)]);
                    let validation = BodyValidationJob::new(body);
                    self.reach = Some(reach);
                    self.units_total = self.units_done + 1 + validation.progress().units_total;
                    self.validation = Some(validation);
                    self.phase = BooleanPhase::Validate;
                    self.units_done += 1;
                    spent += 1;
                    continue;
                }
                BooleanPhase::Validate => {
                    let Some(validation) = self.validation.as_mut() else {
                        self.phase = BooleanPhase::Complete;
                        continue;
                    };
                    if validation.is_complete() {
                        let issues = issues_scoped_to_new_solids(body, &self.pre_existing_solids, self.validation.take().expect("checked above").into_issues());
                        if !issues.is_empty() {
                            let listed: Vec<String> = issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect();
                            return Err(KernelError::Boolean(BooleanError::InvalidResult(format!("exact boolean result failed validation: {} issue(s): {}", issues.len(), listed.join(" | ")))));
                        }
                        self.phase = BooleanPhase::Complete;
                        continue;
                    }
                    let before = validation.progress().units_done;
                    let after = validation.step_scoped(body, budget - spent, self.reach.as_ref()).units_done;
                    let advanced = after.saturating_sub(before).max(1);
                    self.units_done += advanced;
                    self.units_total = self.units_total.max(self.units_done.saturating_add(validation.progress().units_total.saturating_sub(after)));
                    spent += advanced;
                    continue;
                }
                BooleanPhase::Complete => return Ok(BooleanStep::Done(self.result.ok_or_else(|| KernelError::Boolean(BooleanError::InvalidResult("completed boolean carries no solid".into())))?)),
                BooleanPhase::Cancelled => return Ok(BooleanStep::Cancelled(self.progress())),
            }
            self.units_done += 1;
            spent += 1;
        }
        match self.phase {
            BooleanPhase::Complete => Ok(BooleanStep::Done(self.result.ok_or_else(|| KernelError::Boolean(BooleanError::InvalidResult("completed boolean carries no solid".into())))?)),
            BooleanPhase::Cancelled => Ok(BooleanStep::Cancelled(self.progress())),
            _ => Ok(BooleanStep::Working(self.progress())),
        }
    }
}

/// 🔀 Admits a boolean: drives the stepped screening ([`screen`]) in place and, when
/// neither applies, hands back the general engine as a resumable [`BooleanJob`]. This is the
/// entry point an interactive host drives; [`boolean_solid`] is the unbudgeted façade over it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn boolean_job(body: &mut Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<BooleanAdmission, KernelError> {
    require_tol(tol)?;
    require_solid(body, a)?;
    require_solid(body, b)?;
    if a == b {
        return Err(KernelError::InvalidInput("boolean operands must be distinct solids".into()));
    }
    if let Some(id) = screen(body, a, b, op, tol, rec)? {
        return Ok(BooleanAdmission::Answered(id));
    }
    Ok(BooleanAdmission::Job(BooleanJob::new(body, a, b, op, tol, rec)?))
}
// #endregion ⏱️ResumableBoolean


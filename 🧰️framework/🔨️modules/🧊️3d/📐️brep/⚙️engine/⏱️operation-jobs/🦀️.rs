//! ⏱️ Resumable, cancellable B-Rep operation jobs (ticket `26/09/09/PROCEDURAL-3D-END-TO-END`, lane J).
//!
//! Every expensive kernel operation — the blends, shell, draft, offsets, thicken, defeature, the
//! sweeps, revolve, loft, section, split, compound cut, the three patterns and the convex hull — is a
//! [`BrepOperation`] that [`Brep::operation_job_sync`] admits and [`Brep::step_operation_job_sync`]
//! advances in budgeted units, reporting monotone [`BrepOperationProgress`] and honouring
//! [`BrepOperationJob::cancel`]. The twin of [`Brep::boolean_job_sync`] for everything that is not a
//! set operation.
//!
//! 🔒️ Isolation: a job runs inside a private working copy of exactly the entities its inputs reach
//! ([`Body::extract`]). The session's topology is not touched until the job is `Ready`, when the
//! result alone is appended ([`Body::absorb`]) and registered — so a cancelled or failed job leaves
//! the session byte-identical to before admission, with no orphaned entities and no consumed or
//! flipped inputs. Every existing one-shot `*_sync` operation is [`Brep::run_operation_sync`]: the
//! job driven to completion, so there is exactly one implementation of each operation.

use super::*;
use semio_framework_3d_brep_offset::blend::BlendJob;
use semio_framework_3d_brep_boolean::{boolean_solid, model_tolerance, BooleanAdjustment, BooleanFoldJob, BooleanOp, BooleanRefusal, BooleanStage, MemberSplitJob, SectionJob, SetJob, SheetJob, SplitJob};
use semio_framework_3d_brep_offset::{DraftJob, OffsetFaceJob, OffsetSolidJob, ShellJob, ThickenJob};
use semio_framework_3d_brep_construction::primitives::{make_curve_wire, make_planar_face_from_points, planar_wire_support, ConvexHullJob};
use semio_framework_3d_brep_construction::sew::DefeatureJob;
use semio_framework_3d_brep_construction::staged::{ChildLedger, Piece, Plan, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_sweep::{ExtrudeJob, ExtrudeWireJob, LoftJob, RevolveJob, SweepJob};
use semio_framework_3d_brep_representation::topology::{EntityRef, MergeMap};

#[path = "🕳️holes/🦀️.rs"]
mod holes;
use holes::{plan_holes, HoleRequest};

#[path = "🪜️staged/🦀️.rs"]
mod staged;
pub use staged::{BrepStagedOperation, BrepStagedStep};

/// 🧮️ Largest pattern instance count admitted before any transform is built; larger requests are typed refusals.
const PATTERN_INSTANCE_LIMIT: usize = 4096;
fn pattern_instances(count: usize) -> Result<usize, BrepError> {
    if count == 0 || count > PATTERN_INSTANCE_LIMIT { return Err(BrepError::InvalidInput(BooleanRefusal::PatternCount.to_string())); }
    Ok(count)
}

// #region 🔖️Job

/// 📈️ Progress of one [`BrepOperationJob`]: `done` never decreases and a finished job has
/// `done == total`. `total` is the plan known so far — it grows when a nested job (a boolean inside a
/// pattern, a fillet inside a round offset) reveals its own size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrepOperationProgress {
    pub done: usize,
    pub total: usize,
    pub phase: &'static str,
}

impl From<StageProgress> for BrepOperationProgress {
    fn from(progress: StageProgress) -> Self {
        Self { done: progress.done, total: progress.total, phase: progress.phase }
    }
}

/// 🔀️ What [`Brep::operation_job_sync`] admitted.
pub enum BrepOperationAdmission {
    /// ⚡️ The operation needs no work: these handles answer it, nothing to resume.
    Answered(Vec<GeometryHandle>),
    /// ⏱️ The operation as a budgetable job.
    Job(BrepOperationJob),
}

/// ⏱️ Outcome of one [`Brep::step_operation_job_sync`].
pub enum BrepOperationStep {
    /// 🔁 Budget spent, work remains.
    Working(BrepOperationProgress),
    /// ✅️ Terminal: the result handles, in the operation's own order (`split`: positive then negative side).
    Ready(Vec<GeometryHandle>),
    /// 🛑️ Terminal: the job was cancelled; the session was never touched.
    Cancelled(BrepOperationProgress),
}

/// 🔒️ What a working job owns: its private copy of the inputs and the staged operation over it.
struct Running {
    scratch: Body,
    rec: OpRecorder,
    stage: Box<dyn StagedOperation>,
    base: u64,
    compound: bool,
}

/// 🏁 How a job ended, if it has.
enum Outcome {
    Pending,
    Ready(Vec<GeometryHandle>),
    Cancelled,
    Failed(BrepError),
}

/// ⏱️ A retained resumable operation. It borrows nothing, so a host may keep it across turns and
/// re-present the kernel on every [`Brep::step_operation_job_sync`].
pub struct BrepOperationJob {
    running: Option<Running>,
    outcome: Outcome,
    last: BrepOperationProgress,
    notices: Vec<semio_framework_diagnostic::notice::Notice>,
}

impl BrepOperationJob {
    /// 📣️ What the finished operation adjusted; empty until it is ready.
    pub fn notices(&self) -> &[semio_framework_diagnostic::notice::Notice] {
        &self.notices
    }

    /// 🧮️ Operands a working fold has united so far, such as the finished instances of a pattern.
    pub fn folded(&self) -> usize {
        self.running.as_ref().map_or(0, |running| running.stage.folded())
    }

    /// 📈️ Progress right now — safe to read between steps and after termination.
    pub fn progress(&self) -> BrepOperationProgress {
        self.running.as_ref().map_or(self.last, |running| running.stage.progress().into())
    }

    /// 🛑️ Retires the job at the next observable boundary and frees its working copy. A finished job
    /// is never cancelled — supersession may only retire work still in flight.
    pub fn cancel(&mut self) {
        if matches!(self.outcome, Outcome::Pending) {
            self.last = self.progress();
            self.running = None;
            self.outcome = Outcome::Cancelled;
        }
    }

    /// ✅️ True once the job reached a terminal state (ready, cancelled or failed).
    pub fn is_terminal(&self) -> bool {
        !matches!(self.outcome, Outcome::Pending)
    }
}

// #endregion 🔖️Job

// #region 🔖️Extraction

/// 🔒️ The private working copy of a job's inputs and the translation from session ids into it.
struct Extraction {
    body: Body,
    map: MergeMap,
    base: u64,
}

impl Extraction {
    fn boundary(&mut self, source: &Entity) -> Result<Wire, BrepError> {
        match source {
            Entity::Wire(wire, _) => self.wire(wire),
            Entity::Curve(curve, _) => kernel(make_curve_wire(&mut self.body, curve.clone(), &mut OpRecorder::new())),
            Entity::Edge(id) => {
                let id = Self::translate(&self.map.edges, *id)?;
                let edge = self.body.edges.get(id).ok_or_else(|| BrepError::MissingHandle(id.to_string()))?;
                let closed = edge.v0 == edge.v1;
                let vertices = if closed { vec![edge.v0] } else { vec![edge.v0, edge.v1] };
                Ok(Wire { members: vec![(id, true)], vertices, closed })
            }
            _ => Err(BrepError::InvalidInput("profile boundary requires a wire, curve, or edge".into())),
        }
    }

    fn translate<K: Copy + Eq + std::hash::Hash + std::fmt::Display>(map: &HashMap<K, K>, id: K) -> Result<K, BrepError> {
        map.get(&id).copied().ok_or_else(|| BrepError::MissingHandle(id.to_string()))
    }

    fn solid(&self, id: SolidId) -> Result<SolidId, BrepError> {
        Self::translate(&self.map.solids, id)
    }

    fn face(&self, id: FaceId) -> Result<FaceId, BrepError> {
        Self::translate(&self.map.faces, id)
    }

    fn faces(&self, ids: &[FaceId]) -> Result<Vec<FaceId>, BrepError> {
        ids.iter().map(|&id| self.face(id)).collect()
    }

    fn edges(&self, ids: &[EdgeId]) -> Result<Vec<EdgeId>, BrepError> {
        ids.iter().map(|&id| Self::translate(&self.map.edges, id)).collect()
    }

    fn wire(&self, wire: &Wire) -> Result<Wire, BrepError> {
        let members = wire.members.iter().map(|&(edge, forward)| Ok((Self::translate(&self.map.edges, edge)?, forward))).collect::<Result<Vec<_>, BrepError>>()?;
        let vertices = wire.vertices.iter().map(|&vertex| Self::translate(&self.map.vertices, vertex)).collect::<Result<Vec<_>, BrepError>>()?;
        Ok(Wire { members, vertices, closed: wire.closed })
    }
}

impl Brep {
    /// 🧺️ The working copy a staged admission already made, else a copy of what `handles` reach.
    fn working(&self, prepared: &mut Option<Extraction>, handles: &[&GeometryHandle]) -> Result<Extraction, BrepError> {
        prepared.take().map_or_else(|| self.extraction(handles), Ok)
    }

    /// 🔒️ Copies exactly what `handles` reach into a private working body.
    fn extraction(&self, handles: &[&GeometryHandle]) -> Result<Extraction, BrepError> {
        let mut roots = Vec::new();
        for handle in handles {
            roots.extend(entity_roots(self.native.entity(handle)?));
        }
        let base = self.native.body.labels.next();
        let (body, map) = self.native.body.extract(&roots);
        Ok(Extraction { body, map, base })
    }

    /// 🖼️ Builds a face without modifying the boundary or publishing a partial result.
    pub(super) fn boundary_face_sync(&mut self, handle: &GeometryHandle, xy_only: bool) -> Result<GeometryHandle, BrepError> {
        let mut x = self.extraction(&[handle])?;
        let wire = x.boundary(self.native.entity(handle)?)?;
        let (origin, normal) = kernel(planar_wire_support(&x.body, &wire))?;
        if xy_only && normal.z.abs() < 1.0 - 1e-9 {
            return Err(BrepError::InvalidInput("profile boundary must lie in a plane parallel to XY".into()));
        }
        let face = kernel(make_planar_face_from_wire(&mut x.body, &wire, origin, normal, &mut OpRecorder::new()))?;
        let map = self.native.body.absorb(&x.body, &[EntityRef::Face(face)], x.base);
        Ok(self.native.register_face(map.faces[&face]))
    }

    /// 🔒️ An empty working body for an operation without input shapes.
    fn empty_extraction(&self) -> Extraction {
        let base = self.native.body.labels.next();
        let (body, map) = self.native.body.extract(&[]);
        Extraction { body, map, base }
    }

    /// 🎯️ Face ids of `handles`, each resolved through the session.
    fn face_ids(&self, handles: &[GeometryHandle]) -> Result<Vec<FaceId>, BrepError> {
        handles.iter().map(|handle| self.native.face_id(handle)).collect()
    }
}

// #endregion 🔖️Extraction

// #region 🔖️Admission

/// 🔂️ A one-instance pattern: the working copy of the source already is the only instance.
struct SingleInstance {
    solid: SolidId,
    plan: Plan,
}

impl StagedOperation for SingleInstance {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        true
    }

    fn advance(&mut self, _: &mut Body, _: &mut OpRecorder) -> Result<StageStep, KernelError> {
        self.plan.take().ok_or_else(|| KernelError::Operation("pattern job already finished".into()))?;
        Ok(StageStep::Done(StageOutput::Solid(self.solid)))
    }
}

/// 🧭️ A planned operation: its working copy and the staged job over it.
struct Planned {
    extraction: Extraction,
    stage: Box<dyn StagedOperation>,
}

/// 🔂️ Whether the operation answers its one solid as a compound: a pattern of fewer than two instances.
fn answers_compound(operation: &BrepOperation) -> bool {
    match operation {
        BrepOperation::LinearPattern { count, .. } | BrepOperation::CircularPattern { count, .. } => *count <= 1,
        BrepOperation::GridPattern { count_x, count_y, .. } => (*count_x).max(1).saturating_mul((*count_y).max(1)) <= 1,
        _ => false,
    }
}

/// 🧭️ Wraps a staged job's constructor error the way the one-shot operations always reported it.
fn kernel<T>(result: Result<T, KernelError>) -> Result<T, BrepError> {
    result.map_err(|error| map_err(&error))
}

impl Brep {
    /// 🧭️ Resolves handles, validates the request and plans the staged job; nothing in the session changes.
    fn plan_operation(&self, operation: &BrepOperation, prepared: &mut Option<Extraction>) -> Result<Planned, BrepError> {
        match operation {
            BrepOperation::Fillet { shape, radius } => {
                let solid = self.native.solid_id(shape)?;
                let x = self.working(prepared, &[shape])?;
                let solid = x.solid(solid)?;
                let edges = all_edges(&x.body, solid);
                let stage = kernel(BlendJob::fillet(&x.body, solid, &edges, *radius))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::FilletVariable { shape, edges, radius_start, radius_end } => {
                let solid = self.native.solid_id(shape)?;
                let selected = self.scoped_solid_edges(solid, edges)?;
                let x = self.extraction(&[shape])?;
                let stage = kernel(BlendJob::variable_fillet(&x.body, x.solid(solid)?, &x.edges(&selected)?, *radius_start, *radius_end))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::FilletEdges { shape, edges, radius, tangent_chain, radii } => {
                let solid = self.native.solid_id(shape)?;
                let selected = self.scoped_solid_edges(solid, edges)?;
                let x = self.working(prepared, &[shape])?;
                let scope = x.solid(solid)?;
                let ids = x.edges(&selected)?;
                let stage = if radii.is_empty() {
                    kernel(BlendJob::chained(&x.body, scope, &ids, *tangent_chain, |edges| BlendJob::fillet(&x.body, scope, edges, *radius)))?
                } else if radii.len() == edges.len() && !*tangent_chain {
                    let mut pairs: Vec<_> = Vec::with_capacity(edges.len());
                    for (handle, &radius) in edges.iter().zip(radii) {
                        let id = x.edges(&self.scoped_solid_edges(solid, std::slice::from_ref(handle))?)?[0];
                        if pairs.iter().any(|&(other, taken)| other == id && taken != radius) {
                            return Err(BrepError::InvalidInput("an edge was given two different radii / eine Kante erhielt zwei verschiedene Radien".into()));
                        }
                        pairs.push((id, radius));
                    }
                    kernel(BlendJob::fillet_radii(&x.body, scope, &pairs))?
                } else {
                    return Err(BrepError::InvalidInput("one radius per edge is needed, without a tangent chain / je Kante wird ein Radius gebraucht, ohne Tangentenkette".into()));
                };
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Chamfer { shape, distance } => self.plan_chamfer_all(shape, *distance, *distance, prepared),
            BrepOperation::ChamferAsymmetric { shape, first, second } => self.plan_chamfer_all(shape, *first, *second, prepared),
            BrepOperation::ChamferEdges { shape, edges, distance, tangent_chain } => {
                let solid = self.native.solid_id(shape)?;
                let selected = self.scoped_solid_edges(solid, edges)?;
                let x = self.working(prepared, &[shape])?;
                let scope = x.solid(solid)?;
                let stage = kernel(BlendJob::chained(&x.body, scope, &x.edges(&selected)?, *tangent_chain, |edges| BlendJob::chamfer(&x.body, scope, edges, *distance, *distance)))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Shell { shape, thickness, open_faces } => {
                let solid = self.native.solid_id(shape)?;
                let scope: std::collections::BTreeSet<_> = self.native.body.solid_faces(solid).into_iter().collect();
                let mut open_ids = std::collections::BTreeSet::new();
                for handle in open_faces {
                    let face = self.native.face_id(handle)?;
                    if !scope.contains(&face) {
                        return Err(BrepError::InvalidInput("Open face is not part of the selected solid".into()));
                    }
                    open_ids.insert(face);
                }
                if !open_ids.is_empty() && open_ids.len() == scope.len() {
                    return Err(BrepError::InvalidInput("Keep at least one face when shelling a solid".into()));
                }
                let x = self.working(prepared, &[shape])?;
                let open: Vec<FaceId> = x.faces(&open_ids.into_iter().collect::<Vec<_>>())?;
                let stage = kernel(ShellJob::new(&x.body, x.solid(solid)?, *thickness, &open))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Draft { shape, faces, pull_direction, neutral_point, angle } => {
                let solid = self.native.solid_id(shape)?;
                let selected = self.face_ids(faces)?;
                let mut handles = vec![shape];
                handles.extend(faces.iter());
                let x = self.working(prepared, &handles)?;
                let solid = x.solid(solid)?;
                let faces = x.faces(&selected)?;
                let stage = kernel(DraftJob::new(&x.body, solid, &faces, vec3(*pull_direction), (pnt(*neutral_point), vec3(*pull_direction)), *angle))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::OffsetSolid { shape, distance } => {
                let solid = self.native.solid_id(shape)?;
                let x = self.working(prepared, &[shape])?;
                let stage = kernel(OffsetSolidJob::with_default_corner(&x.body, x.solid(solid)?, *distance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::OffsetFace { face, distance } => {
                let id = self.native.face_id(face)?;
                let x = self.extraction(&[face])?;
                let stage = kernel(OffsetFaceJob::new(&x.body, x.face(id)?, *distance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::ThickenFace { face, thickness } => {
                let id = self.native.face_id(face)?;
                let x = self.extraction(&[face])?;
                let stage = kernel(ThickenJob::new(&x.body, x.face(id)?, *thickness))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Defeature { shape, faces } => {
                let selected = faces.iter().take(Self::DEFEATURE_FACE_COUNT + 1).map(GeometryHandle::as_str).collect::<Vec<_>>();
                let stock = self.native.defeature_imported_stock(shape.as_str(), &selected).map_err(|error| BrepError::InvalidInput(error.to_string()))?;
                let stage = kernel(DefeatureJob::restoring_stock(stock))?;
                Ok(Planned { extraction: self.empty_extraction(), stage: Box::new(stage) })
            }
            BrepOperation::Extrude { face, direction, distance } => {
                let id = self.native.face_id(face)?;
                let x = self.extraction(&[face])?;
                let stage = kernel(ExtrudeJob::new(&x.body, x.face(id)?, vec3(*direction), *distance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::ExtrudeWire { wire, vector } => {
                let distance = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
                let direction = if distance > 1e-15 { [vector[0] / distance, vector[1] / distance, vector[2] / distance] } else { [0.0, 0.0, 1.0] };
                let mut x = self.extraction(&[wire])?;
                let boundary = x.boundary(self.native.entity(wire)?)?;
                let stage = kernel(ExtrudeWireJob::new(&x.body, &boundary, vec3(direction), distance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Revolve { face, axis_origin, axis_direction, angle } => {
                let id = self.native.face_id(face)?;
                let x = self.extraction(&[face])?;
                let stage = kernel(RevolveJob::new(&x.body, x.face(id)?, pnt(*axis_origin), vec3(*axis_direction), *angle))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Sweep { profile, path } => self.plan_pipe(profile, path, None),
            BrepOperation::Pipe { profile, path, guide } => self.plan_pipe(profile, path, guide.as_ref()),
            BrepOperation::HelicalSweep { profile, axis_origin, axis_direction, radius, pitch, turns } => {
                let id = self.native.face_id(profile)?;
                let x = self.extraction(&[profile])?;
                let stage = kernel(SweepJob::helical(&x.body, x.face(id)?, (pnt(*axis_origin), vec3(*axis_direction)), *radius, *pitch, *turns))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Loft { profiles, smooth } => {
                let ids = self.face_ids(profiles)?;
                let x = self.extraction(&profiles.iter().collect::<Vec<_>>())?;
                let stage = kernel(LoftJob::new(&x.body, &x.faces(&ids)?, *smooth))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Section { solid, plane_origin, plane_normal } => {
                let id = self.native.solid_id(solid)?;
                let x = self.working(prepared, &[solid])?;
                let operand = x.solid(id)?;
                let tolerance = kernel(model_tolerance(&x.body, &[operand]))?;
                let stage = kernel(SectionJob::new(&x.body, operand, pnt(*plane_origin), vec3(*plane_normal), tolerance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Fuse { a, b } => self.plan_boolean(a, b, BooleanOp::Unite, prepared),
            BrepOperation::Cut { a, b } => self.plan_boolean(a, b, BooleanOp::Cut, prepared),
            BrepOperation::Intersect { a, b } => self.plan_boolean(a, b, BooleanOp::Intersect, prepared),
            BrepOperation::Split { solid, plane_origin, plane_normal } => {
                if let Some(faces) = self.sheet_faces(solid)? {
                    let mut x = self.working(prepared, &[solid])?;
                    let faces = x.faces(&faces)?;
                    let stage = kernel(SheetJob::split(&mut x.body, faces, pnt(*plane_origin), vec3(*plane_normal), &mut OpRecorder::new()))?;
                    return Ok(Planned { extraction: x, stage: Box::new(stage) });
                }
                if matches!(self.native.entity(solid)?, Entity::Compound(members, _) if !members.is_empty()) {
                    let x = self.working(prepared, &[solid])?;
                    let members = self.operand_members(solid)?.into_iter().map(|member| x.solid(member)).collect::<Result<Vec<_>, _>>()?;
                    let tolerance = kernel(model_tolerance(&x.body, &members))?;
                    let stage = kernel(MemberSplitJob::new(&x.body, members, pnt(*plane_origin), vec3(*plane_normal), tolerance))?;
                    return Ok(Planned { extraction: x, stage: Box::new(stage) });
                }
                let id = self.native.solid_id(solid)?;
                let x = self.working(prepared, &[solid])?;
                let operand = x.solid(id)?;
                let tolerance = kernel(model_tolerance(&x.body, &[operand]))?;
                let stage = kernel(SplitJob::new(&x.body, operand, pnt(*plane_origin), vec3(*plane_normal), tolerance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::CompoundCut { target, tools } => self.plan_compound_cut(target, tools, prepared),
            BrepOperation::LinearPattern { shape, direction, spacing, count } => {
                let direction = if *count == 1 { [0.0; 3] } else { require_direction("linear pattern direction", *direction).map(|()| *direction)? };
                let mut transforms = Vec::with_capacity(pattern_instances(*count)? - 1);
                for i in 1..*count {
                    let offset = [direction[0] * spacing * i as f64, direction[1] * spacing * i as f64, direction[2] * spacing * i as f64];
                    require_finite_vector("translate offset", offset)?;
                    transforms.push(Affine3::translation(vec3(offset)));
                }
                self.plan_pattern(shape, transforms)
            }
            BrepOperation::CircularPattern { shape, axis, count } => {
                require_direction("rotate axis", *axis)?;
                let n = pattern_instances(*count)?;
                let mut transforms = Vec::with_capacity(n - 1);
                for i in 1..n {
                    let angle = std::f64::consts::TAU * i as f64 / n as f64;
                    require_finite_scalar("rotate angle", angle)?;
                    transforms.push(Affine3::rotation_axis_angle(vec3(*axis), angle));
                }
                self.plan_pattern(shape, transforms)
            }
            BrepOperation::GridPattern { shape, dir_x, dir_y, spacing_x, spacing_y, count_x, count_y } => {
                let dir_x = if *count_x == 1 { [0.0; 3] } else { require_direction("grid pattern direction x", *dir_x).map(|()| *dir_x)? };
                let dir_y = if *count_y == 1 { [0.0; 3] } else { require_direction("grid pattern direction y", *dir_y).map(|()| *dir_y)? };
                pattern_instances(count_x.checked_mul(*count_y).unwrap_or(usize::MAX))?;
                let mut transforms = Vec::new();
                for i in 0..*count_x {
                    for j in 0..*count_y {
                        if i == 0 && j == 0 {
                            continue;
                        }
                        let (fi, fj) = (i as f64, j as f64);
                        let offset = [dir_x[0] * spacing_x * fi + dir_y[0] * spacing_y * fj, dir_x[1] * spacing_x * fi + dir_y[1] * spacing_y * fj, dir_x[2] * spacing_x * fi + dir_y[2] * spacing_y * fj];
                        require_finite_vector("translate offset", offset)?;
                        transforms.push(Affine3::translation(vec3(offset)));
                    }
                }
                self.plan_pattern(shape, transforms)
            }
            BrepOperation::Holes { shape, face, points, direction, diameter, depth, tip_angle, head } => {
                let face = self.native.face_id(face)?;
                if !self.operand_members(shape)?.into_iter().any(|member| self.native.body.solid_faces(member).contains(&face)) {
                    return Err(BrepError::InvalidInput("the hole face is not part of the solid / die Lochfläche gehört nicht zum Körper".into()));
                }
                let support = self.native.body.faces.get(face).ok_or_else(|| BrepError::MissingHandle(face.to_string()))?;
                let surface = self.native.body.surfaces.get(support.surface).ok_or_else(|| BrepError::MissingHandle(face.to_string()))?;
                let mut x = self.extraction(&[shape])?;
                let solid = self.united_operand(&mut x, shape)?;
                let request = HoleRequest { points, direction: *direction, diameter: *diameter, depth: *depth, tip_angle: *tip_angle, head: *head };
                let stage = plan_holes(&x.body, solid, surface, support.flipped, request)?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::ConvexHull { points } => {
                let pts: Vec<Pnt3> = points.iter().copied().map(pnt).collect();
                let x = self.empty_extraction();
                let stage = kernel(ConvexHullJob::new(&pts))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
        }
    }

    /// 🍃️ The faces of an open operand (a face or a shell); `None` for every other shape.
    fn sheet_faces(&self, shape: &GeometryHandle) -> Result<Option<Vec<FaceId>>, BrepError> {
        Ok(match self.native.entity(shape)? {
            Entity::Face(face) => Some(vec![*face]),
            Entity::Shell(shell) => Some(self.native.body.shell_faces(*shell)),
            _ => None,
        })
    }

    /// 🔀️ Plans `a op b`: two solids or compounds by the exact boolean, a sheet against a solid as a trim.
    fn plan_boolean(&self, a: &GeometryHandle, b: &GeometryHandle, op: BooleanOp, prepared: &mut Option<Extraction>) -> Result<Planned, BrepError> {
        if self.is_empty_group(a) || self.is_empty_group(b) {
            let kept = match op {
                BooleanOp::Unite => [a, b].into_iter().find(|shape| !self.is_empty_group(shape)),
                BooleanOp::Cut => Some(a).filter(|shape| !self.is_empty_group(shape)),
                BooleanOp::Intersect => None,
            };
            let mut x = self.working(prepared, &[a, b])?;
            let solid = kept.map(|shape| self.united_operand(&mut x, shape)).transpose()?;
            let tolerance = kernel(model_tolerance(&x.body, solid.as_slice()))?;
            return Ok(Planned { extraction: x, stage: Box::new(SetJob::answered(solid, tolerance)) });
        }
        let (sheet, tool) = match (self.sheet_faces(a)?, self.sheet_faces(b)?) {
            (None, None) => (None, None),
            (Some(faces), None) if op != BooleanOp::Unite => (Some(faces), Some(b)),
            (None, Some(faces)) if op == BooleanOp::Intersect => (Some(faces), Some(a)),
            _ => return kernel(Err(BooleanRefusal::SheetOperand.into())),
        };
        let mut x = self.working(prepared, &[a, b])?;
        let stage: Box<dyn StagedOperation> = match (sheet, tool) {
            (Some(faces), Some(tool)) => {
                let faces = x.faces(&faces)?;
                let tool = self.united_operand(&mut x, tool)?;
                Box::new(kernel(SheetJob::trim(&mut x.body, faces, tool, op, &mut OpRecorder::new()))?)
            }
            _ => {
                let left = self.united_operand(&mut x, a)?;
                let right = self.united_operand(&mut x, b)?;
                let tolerance = kernel(model_tolerance(&x.body, &[left, right]))?;
                let stage = BooleanStage::new(&mut x.body, left, right, op, tolerance, &mut OpRecorder::new());
                Box::new(kernel(SetJob::new(stage, tolerance))?)
            }
        };
        Ok(Planned { extraction: x, stage })
    }

    /// 🕳️ Whether the shape is the empty group an operation without a result publishes.
    fn is_empty_group(&self, shape: &GeometryHandle) -> bool {
        matches!(self.native.entity(shape), Ok(Entity::Compound(members, _)) if members.is_empty())
    }

    /// 🔪️ Plans the successive cut of every solid of `tools` from `target`; an empty target or no tool material needs no boolean.
    fn plan_compound_cut(&self, target: &GeometryHandle, tools: &[GeometryHandle], prepared: &mut Option<Extraction>) -> Result<Planned, BrepError> {
        let handles: Vec<&GeometryHandle> = std::iter::once(target).chain(tools).collect();
        let mut x = self.working(prepared, &handles)?;
        let target = if self.is_empty_group(target) { None } else { Some(self.united_operand(&mut x, target)?) };
        let mut tool_ids = Vec::new();
        for tool in tools.iter().filter(|tool| !self.is_empty_group(tool)) {
            for member in self.operand_members(tool)? {
                tool_ids.push(x.solid(member)?);
            }
        }
        let operands: Vec<SolidId> = target.into_iter().chain(tool_ids.iter().copied()).collect();
        let tolerance = kernel(model_tolerance(&x.body, &operands))?;
        let stage: Box<dyn StagedOperation> = match target {
            Some(target) if tools.is_empty() || !tool_ids.is_empty() => Box::new(kernel(SetJob::new(BooleanFoldJob::compound_cut(&x.body, target, &tool_ids, tolerance), tolerance))?),
            target => Box::new(SetJob::answered(target, tolerance)),
        };
        Ok(Planned { extraction: x, stage })
    }

    /// 🎨️ Plans a chamfer of every edge of `shape` with the two face distances.
    fn plan_chamfer_all(&self, shape: &GeometryHandle, first: f64, second: f64, prepared: &mut Option<Extraction>) -> Result<Planned, BrepError> {
        let solid = self.native.solid_id(shape)?;
        let x = self.working(prepared, &[shape])?;
        let solid = x.solid(solid)?;
        let edges = all_edges(&x.body, solid);
        let stage = kernel(BlendJob::chamfer(&x.body, solid, &edges, first, second))?;
        Ok(Planned { extraction: x, stage: Box::new(stage) })
    }

    /// ➡️ Plans a sweep of `profile` along `path` with an optional `guide`.
    fn plan_pipe(&self, profile: &GeometryHandle, path: &GeometryHandle, guide: Option<&GeometryHandle>) -> Result<Planned, BrepError> {
        let face = self.native.face_id(profile)?;
        let mut handles = vec![profile, path];
        handles.extend(guide);
        let mut x = self.extraction(&handles)?;
        let path_wire = x.boundary(self.native.entity(path)?)?;
        let guide_wire = guide.map(|handle| x.boundary(self.native.entity(handle)?)).transpose()?;
        let stage = kernel(SweepJob::pipe(&x.body, x.face(face)?, &path_wire, guide_wire.as_ref()))?;
        Ok(Planned { extraction: x, stage: Box::new(stage) })
    }

    /// 🔗️ The solids an operand stands for: a solid itself, or every member of a compound.
    fn operand_members(&self, shape: &GeometryHandle) -> Result<Vec<SolidId>, BrepError> {
        match self.native.entity(shape)? {
            Entity::Solid(id, _) => Ok(vec![*id]),
            Entity::Compound(members, _) if !members.is_empty() => Ok(members.clone()),
            _ => Err(BrepError::InvalidInput(format!("{} is not a solid or a compound of solids", shape.as_str()))),
        }
    }

    /// 🔗️ One working solid for an operand: a compound's members are united inside the private copy.
    fn united_operand(&self, x: &mut Extraction, shape: &GeometryHandle) -> Result<SolidId, BrepError> {
        let mut members = self.operand_members(shape)?.into_iter();
        let mut fused = x.solid(members.next().ok_or_else(|| BrepError::InvalidInput(format!("{} is an empty compound", shape.as_str())))?)?;
        let mut rec = OpRecorder::new();
        for member in members {
            let member = x.solid(member)?;
            let tolerance = kernel(model_tolerance(&x.body, &[fused, member]))?;
            fused = kernel(boolean_solid(&mut x.body, fused, member, BooleanOp::Unite, tolerance, &mut rec))?;
        }
        Ok(fused)
    }

    /// 🔂️ Plans a pattern of `shape` (a solid, or a compound united first) under `transforms`; no transform means one new instance.
    fn plan_pattern(&self, shape: &GeometryHandle, transforms: Vec<Affine3>) -> Result<Planned, BrepError> {
        let mut x = self.extraction(&[shape])?;
        let solid = self.united_operand(&mut x, shape)?;
        let stage: Box<dyn StagedOperation> = if transforms.is_empty() {
            Box::new(SingleInstance { solid, plan: Plan::new(&[("instance", 1)]) })
        } else {
            Box::new(kernel(BooleanFoldJob::pattern(&x.body, solid, transforms, kernel(model_tolerance(&x.body, &[solid]))?))?)
        };
        Ok(Planned { extraction: x, stage })
    }

    /// ⏱️ Admits `operation`: resolves its handles, validates it and returns it as a budgetable job.
    /// Nothing in the session changes, whatever happens to the job afterwards. A pattern of fewer than
    /// two instances answers a new one-member compound, and zero instances are refused.
    pub fn operation_job_sync(&self, operation: BrepOperation) -> Result<BrepOperationAdmission, BrepError> {
        let compound = answers_compound(&operation);
        Ok(BrepOperationAdmission::Job(Self::admit(self.plan_operation(&operation, &mut None)?, compound)))
    }

    /// 🎫️ Retains a planned operation as a job.
    fn admit(Planned { extraction, stage }: Planned, compound: bool) -> BrepOperationJob {
        let last = stage.progress().into();
        BrepOperationJob { running: Some(Running { scratch: extraction.body, rec: OpRecorder::new(), stage, base: extraction.base, compound }), outcome: Outcome::Pending, last, notices: Vec::new() }
    }
}

// #endregion 🔖️Admission

// #region 🔖️Stepping

/// 🌳️ The entities of the working body an operation's result consists of.
fn output_roots(output: &StageOutput) -> Vec<EntityRef> {
    match output {
        StageOutput::Solid(solid) => vec![EntityRef::Solid(*solid)],
        StageOutput::Face(face) => vec![EntityRef::Face(*face)],
        StageOutput::Faces(faces) => faces.iter().map(|face| EntityRef::Face(*face)).collect(),
        StageOutput::Sides(sides) => sides.iter().flatten().map(|solid| EntityRef::Solid(*solid)).collect(),
        StageOutput::Pieces(pieces) => pieces
            .iter()
            .flat_map(|piece| match piece {
                Piece::Solids(solids) => solids.iter().map(|solid| EntityRef::Solid(*solid)).collect(),
                Piece::Face(face) => vec![EntityRef::Face(*face)],
                Piece::Shell(shell) => vec![EntityRef::Shell(*shell)],
            })
            .collect(),
    }
}

impl Brep {
    /// 📥️ Appends the finished result of `running` to the session and registers its handles.
    fn commit_operation(&mut self, running: Running, output: StageOutput) -> Vec<GeometryHandle> {
        let map = self.native.body.absorb(&running.scratch, &output_roots(&output), running.base);
        self.register_output(output, &map, running.compound)
    }

    /// 🎫️ Registers the handles of an appended result, in the operation's own order.
    fn register_output(&mut self, output: StageOutput, map: &MergeMap, compound: bool) -> Vec<GeometryHandle> {
        match output {
            StageOutput::Solid(solid) if compound => vec![self.native.register_compound(vec![map.solids[&solid]])],
            StageOutput::Solid(solid) => vec![self.native.register_solid(map.solids[&solid])],
            StageOutput::Face(face) => vec![self.native.register_face(map.faces[&face])],
            StageOutput::Faces(faces) => faces.into_iter().map(|face| self.native.register_face(map.faces[&face])).collect(),
            StageOutput::Pieces(pieces) => pieces
                .into_iter()
                .map(|piece| match piece {
                    Piece::Solids(solids) => self.native.register_compound(solids.iter().map(|solid| map.solids[solid]).collect()),
                    Piece::Face(face) => self.native.register_face(map.faces[&face]),
                    Piece::Shell(shell) => self.native.register_shell(map.shells[&shell]),
                })
                .collect(),
            StageOutput::Sides(sides) => sides
                .into_iter()
                .map(|side| match side {
                    Some(solid) => self.native.register_solid(map.solids[&solid]),
                    None => self.native.register_compound(Vec::new()),
                })
                .collect(),
        }
    }

    /// ⏱️ Advances `job` by at most `budget` units against its own working copy. The job borrows
    /// nothing, so a host may retain it across turns and re-present the kernel on every step. The
    /// session changes exactly once, in the step that returns [`BrepOperationStep::Ready`].
    pub fn step_operation_job_sync(&mut self, job: &mut BrepOperationJob, budget: usize) -> Result<BrepOperationStep, BrepError> {
        match &job.outcome {
            Outcome::Ready(handles) => return Ok(BrepOperationStep::Ready(handles.clone())),
            Outcome::Cancelled => return Ok(BrepOperationStep::Cancelled(job.last)),
            Outcome::Failed(error) => return Err(error.clone()),
            Outcome::Pending => {}
        }
        let running = job.running.as_mut().expect("a pending job owns its working copy");
        let mut finished = None;
        for _ in 0..budget {
            match running.stage.advance(&mut running.scratch, &mut running.rec) {
                Ok(StageStep::Working) => {}
                Ok(StageStep::Done(output)) => {
                    finished = Some(Ok(output));
                    break;
                }
                Err(error) => {
                    finished = Some(Err(map_err(&error)));
                    break;
                }
            }
        }
        job.last = running.stage.progress().into();
        match finished {
            None => Ok(BrepOperationStep::Working(job.last)),
            Some(Err(error)) => {
                job.running = None;
                job.outcome = Outcome::Failed(error.clone());
                Err(error)
            }
            Some(Ok(output)) => {
                let running = job.running.take().expect("a pending job owns its working copy");
                job.notices = running.stage.notices();
                let handles = self.commit_operation(running, output);
                job.outcome = Outcome::Ready(handles.clone());
                Ok(BrepOperationStep::Ready(handles))
            }
        }
    }

    /// ♾️ Admits `operation` and drives it to completion — the one-shot form of every operation here.
    pub fn run_operation_sync(&mut self, operation: BrepOperation) -> Result<Vec<GeometryHandle>, BrepError> {
        match self.operation_job_sync(operation)? {
            BrepOperationAdmission::Answered(handles) => Ok(handles),
            BrepOperationAdmission::Job(job) => self.finish_operation_job_sync(job),
        }
    }

    /// ♾️ [`Brep::run_operation_sync`] together with what the operation adjusted.
    pub fn run_operation_noticed_sync(&mut self, operation: BrepOperation) -> Result<semio_framework_diagnostic::notice::Noticed<Vec<GeometryHandle>>, BrepError> {
        let mut job = match self.operation_job_sync(operation)? {
            BrepOperationAdmission::Answered(handles) => return Ok(semio_framework_diagnostic::notice::Noticed::plain(handles)),
            BrepOperationAdmission::Job(job) => job,
        };
        loop {
            match self.step_operation_job_sync(&mut job, usize::MAX)? {
                BrepOperationStep::Ready(handles) => return Ok(semio_framework_diagnostic::notice::Noticed { value: handles, notices: job.notices }),
                BrepOperationStep::Cancelled(_) => return Err(BrepError::Operation("operation cancelled".to_string())),
                BrepOperationStep::Working(_) => continue,
            }
        }
    }

    /// ♾️ Drives an admitted job to completion.
    fn finish_operation_job_sync(&mut self, mut job: BrepOperationJob) -> Result<Vec<GeometryHandle>, BrepError> {
        loop {
            match self.step_operation_job_sync(&mut job, usize::MAX)? {
                BrepOperationStep::Ready(handles) => return Ok(handles),
                BrepOperationStep::Cancelled(_) => return Err(BrepError::Operation("operation cancelled".to_string())),
                BrepOperationStep::Working(_) => continue,
            }
        }
    }

    /// ♾️ [`Brep::run_operation_sync`] for an operation with exactly one result.
    fn run_single(&mut self, operation: BrepOperation) -> Result<GeometryHandle, BrepError> {
        self.run_operation_sync(operation)?.into_iter().next().ok_or_else(|| BrepError::Operation("operation produced no result".into()))
    }
}

// #endregion 🔖️Stepping

// #region 🔖️OneShot

impl Brep {
    pub fn convex_hull_sync(&mut self, points: &[EVec3]) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::ConvexHull { points: points.to_vec() })
    }
    pub fn offset_face_sync(&mut self, face: &GeometryHandle, distance: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::OffsetFace { face: face.clone(), distance })
    }
    pub fn thicken_face_sync(&mut self, face: &GeometryHandle, thickness: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::ThickenFace { face: face.clone(), thickness })
    }
    pub fn extrude_wire_sync(&mut self, wire: &GeometryHandle, vector: EVec3) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::ExtrudeWire { wire: wire.clone(), vector })
    }
    pub fn extrude_sync(&mut self, face: &GeometryHandle, direction: EVec3, distance: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Extrude { face: face.clone(), direction, distance })
    }
    pub fn revolve_sync(&mut self, face: &GeometryHandle, axis_origin: EVec3, axis_direction: EVec3, angle: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Revolve { face: face.clone(), axis_origin, axis_direction, angle })
    }
    pub fn loft_sync(&mut self, profiles: &[GeometryHandle], smooth: bool) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Loft { profiles: profiles.to_vec(), smooth })
    }
    pub fn sweep_sync(&mut self, profile: &GeometryHandle, path: &GeometryHandle) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Sweep { profile: profile.clone(), path: path.clone() })
    }
    pub fn pipe_sync(&mut self, profile: &GeometryHandle, path: &GeometryHandle, guide: Option<&GeometryHandle>) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Pipe { profile: profile.clone(), path: path.clone(), guide: guide.cloned() })
    }
    pub fn helical_sweep_sync(&mut self, profile: &GeometryHandle, axis_origin: EVec3, axis_direction: EVec3, radius: f64, pitch: f64, turns: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::HelicalSweep { profile: profile.clone(), axis_origin, axis_direction, radius, pitch, turns })
    }
    pub fn compound_cut_sync(&mut self, target: &GeometryHandle, tools: &[GeometryHandle]) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::CompoundCut { target: target.clone(), tools: tools.to_vec() })
    }
    pub fn linear_pattern_sync(&mut self, shape: &GeometryHandle, direction: EVec3, spacing: f64, count: usize) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::LinearPattern { shape: shape.clone(), direction, spacing, count })
    }
    pub fn circular_pattern_sync(&mut self, shape: &GeometryHandle, axis: EVec3, count: usize) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::CircularPattern { shape: shape.clone(), axis, count })
    }
    pub fn grid_pattern_sync(&mut self, shape: &GeometryHandle, dir_x: EVec3, dir_y: EVec3, (spacing_x, spacing_y): (f64, f64), count_x: usize, count_y: usize) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::GridPattern { shape: shape.clone(), dir_x, dir_y, spacing_x, spacing_y, count_x, count_y })
    }
    pub fn fillet_sync(&mut self, shape: &GeometryHandle, radius: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Fillet { shape: shape.clone(), radius })
    }
    pub fn fillet_variable_sync(&mut self, shape: &GeometryHandle, edges: &[GeometryHandle], radius_start: f64, radius_end: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::FilletVariable { shape: shape.clone(), edges: edges.to_vec(), radius_start, radius_end })
    }
    pub fn fillet_edges_sync(&mut self, shape: &GeometryHandle, edges: &[GeometryHandle], radius: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::FilletEdges { shape: shape.clone(), edges: edges.to_vec(), radius, tangent_chain: false, radii: Vec::new() })
    }
    pub fn chamfer_sync(&mut self, shape: &GeometryHandle, distance: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Chamfer { shape: shape.clone(), distance })
    }
    pub fn chamfer_asymmetric_sync(&mut self, shape: &GeometryHandle, d1: f64, d2: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::ChamferAsymmetric { shape: shape.clone(), first: d1, second: d2 })
    }
    pub fn chamfer_edges_sync(&mut self, shape: &GeometryHandle, edges: &[GeometryHandle], distance: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::ChamferEdges { shape: shape.clone(), edges: edges.to_vec(), distance, tangent_chain: false })
    }
    pub fn shell_sync(&mut self, shape: &GeometryHandle, thickness: f64, open_faces: &[GeometryHandle]) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Shell { shape: shape.clone(), thickness, open_faces: open_faces.to_vec() })
    }
    pub fn draft_sync(&mut self, shape: &GeometryHandle, faces: &[GeometryHandle], pull_direction: EVec3, neutral_point: EVec3, angle: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Draft { shape: shape.clone(), faces: faces.to_vec(), pull_direction, neutral_point, angle })
    }
    pub fn offset_solid_sync(&mut self, shape: &GeometryHandle, distance: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::OffsetSolid { shape: shape.clone(), distance })
    }
    pub fn defeature_sync(&mut self, shape: &GeometryHandle, faces: &[GeometryHandle]) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::Defeature { shape: shape.clone(), faces: faces.to_vec() })
    }
    pub fn section_sync(&mut self, solid: &GeometryHandle, plane_origin: EVec3, plane_normal: EVec3) -> Result<Vec<GeometryHandle>, BrepError> {
        self.run_operation_sync(BrepOperation::Section { solid: solid.clone(), plane_origin, plane_normal })
    }
    pub fn split_sync(&mut self, solid: &GeometryHandle, plane_origin: EVec3, plane_normal: EVec3) -> Result<(GeometryHandle, GeometryHandle), BrepError> {
        let mut sides = self.run_operation_sync(BrepOperation::Split { solid: solid.clone(), plane_origin, plane_normal })?.into_iter();
        match (sides.next(), sides.next()) {
            (Some(positive), Some(negative)) => Ok((positive, negative)),
            _ => Err(BrepError::Operation("split produced fewer than two sides".into())),
        }
    }
    /// ✂️ [`Brep::split_sync`] together with what was adjusted: a side the plane leaves empty is an empty compound.
    pub fn split_fit_sync(&mut self, solid: &GeometryHandle, plane_origin: EVec3, plane_normal: EVec3) -> Result<(GeometryHandle, GeometryHandle, Option<BooleanAdjustment>), BrepError> {
        let (positive, negative) = self.split_sync(solid, plane_origin, plane_normal)?;
        let empty = |side: &GeometryHandle| matches!(self.native.entity(side), Ok(Entity::Compound(members, _)) if members.is_empty());
        let adjustment = (empty(&positive) || empty(&negative)).then_some(BooleanAdjustment::PlaneBesideSolid);
        Ok((positive, negative, adjustment))
    }
    /// ✂️ [`Brep::section_sync`] together with what was adjusted: a plane beside the solid has an empty section.
    pub fn section_fit_sync(&mut self, solid: &GeometryHandle, plane_origin: EVec3, plane_normal: EVec3) -> Result<(Vec<GeometryHandle>, Option<BooleanAdjustment>), BrepError> {
        let faces = self.section_sync(solid, plane_origin, plane_normal)?;
        let adjustment = faces.is_empty().then_some(BooleanAdjustment::PlaneBesideSolid);
        Ok((faces, adjustment))
    }
}

// #endregion 🔖️OneShot

#[cfg(test)]
#[path = "../🧪️tests/⚖️corner-three-radii/🦀️.rs"]
mod corner_three_radii_tests;
#[cfg(test)]
#[path = "../🧪️tests/⚖️corner-canal/🦀️.rs"]
mod corner_canal_tests;
#[cfg(test)]
#[path = "../🧪️tests/⚖️corner-radii/🦀️.rs"]
mod corner_radii_tests;
#[cfg(test)]
#[path = "../🧪️tests/⚖️variable-corner/🦀️.rs"]
mod variable_corner_tests;
#[cfg(test)]
#[path = "../🧪️tests/⚖️tangent-chain/🦀️.rs"]
mod tangent_chain_tests;
#[cfg(test)]
#[path = "🧪️tests/⚖️blend-law/🦀️.rs"]
mod blend_law_tests;
#[cfg(test)]
#[path = "🧪️tests/🕳️hole-contacts/🦀️.rs"]
mod hole_contacts_tests;
#[cfg(test)]
#[path = "🧪️tests/🕳️holes/🦀️.rs"]
mod holes_tests;
#[cfg(test)]
#[path = "🧪️tests/🍃️sheets/🦀️.rs"]
mod sheets_tests;

//! ⏱️ Resumable, cancellable B-Rep operation jobs (ticket `26/09/09/PROCEDURAL-3D-END-TO-END`, lane J).
//!
//! Every expensive kernel operation — the blends, shell, draft, offsets, thicken, defeature, the
//! sweeps, revolve, loft, section, split, compound cut, the three patterns and the convex hull — is a
//! [`BrepOperation`] that [`BrepRegistry::operation_job_sync`] admits and [`BrepRegistry::step_operation_job_sync`]
//! advances in budgeted units, reporting monotone [`BrepOperationProgress`] and honouring
//! [`BrepOperationJob::cancel`]. The twin of [`BrepRegistry::boolean_job_sync`] for everything that is not a
//! set operation.
//!
//! 🔒️ Isolation: a job runs inside a private working copy of exactly the entities its inputs reach
//! ([`Body::extract`]). The session's topology is not touched until the job is `Ready`, when the
//! result alone is appended ([`Body::absorb`]) and registered — so a cancelled or failed job leaves
//! the session byte-identical to before admission, with no orphaned entities and no consumed or
//! flipped inputs. Every existing one-shot `*_sync` operation is [`BrepRegistry::run_operation_sync`]: the
//! job driven to completion, so there is exactly one implementation of each operation.

use super::{BrepError, BrepRegistry, EdgeId, Entity, FaceId, GeometryHandle, SolidId, entity_roots, pnt, require_direction, require_finite_scalar, require_finite_vector, require_positive_size, vec3};
use semio_framework_3d_brep_kernel_contract::{BrepOperation, map_err};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_representation::topology::{Body, Wire};
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_vector::Pnt3;
use std::collections::HashMap;
use semio_framework_3d_brep_offset::blend::BlendJob;
use semio_framework_3d_brep_boolean::{boolean_solid, model_tolerance, BooleanFoldJob, BooleanOp, BooleanRefusal, SectionJob, SplitJob};
use semio_framework_3d_brep_offset::{DraftJob, OffsetFaceJob, OffsetSolidJob, ShellJob, ThickenJob};
use semio_framework_3d_brep_construction::primitives::{make_curve_wire, make_planar_face_from_wire, planar_wire_support, ConvexHullJob};
use semio_framework_3d_brep_construction::sew::DefeatureJob;
use semio_framework_3d_brep_construction::staged::{Plan, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_sweep::{ExtrudeJob, ExtrudeWireJob, LoftJob, RevolveJob, SweepJob};
use semio_framework_3d_brep_representation::topology::{EntityRef, MergeMap};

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

/// 🔀️ What [`BrepRegistry::operation_job_sync`] admitted.
pub enum BrepOperationAdmission {
    /// ⚡️ The operation needs no work: these handles answer it, nothing to resume.
    Answered(Vec<GeometryHandle>),
    /// ⏱️ The operation as a budgetable job.
    Job(BrepOperationJob),
}

/// ⏱️ Outcome of one [`BrepRegistry::step_operation_job_sync`].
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
/// re-present the kernel on every [`BrepRegistry::step_operation_job_sync`].
pub struct BrepOperationJob {
    running: Option<Running>,
    outcome: Outcome,
    last: BrepOperationProgress,
}

impl BrepOperationJob {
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

fn all_edges(body: &Body, solid: SolidId) -> Vec<EdgeId> {
    let mut set = std::collections::BTreeSet::new();
    for face in body.solid_faces(solid) {
        for cid in body.face_coedges(face) {
            if let Some(c) = body.coedges.get(cid) {
                set.insert(c.edge);
            }
        }
    }
    set.into_iter().collect()
}

impl BrepRegistry {
    /// 🔒️ Resolves unique selected edges only within the chosen solid's topology.
    fn scoped_solid_edges(&self, solid: SolidId, edges: &[GeometryHandle]) -> Result<Vec<EdgeId>, BrepError> {
        if edges.is_empty() { return Err(BrepError::InvalidInput("Select at least one edge".into())); }
        let scope = all_edges(&self.body, solid);
        let mut selected = std::collections::BTreeSet::new();
        for handle in edges {
            let edge = self.edge_id(handle)?;
            if scope.binary_search(&edge).is_err() { return Err(BrepError::InvalidInput("Edge is not part of the selected solid".into())); }
            selected.insert(edge);
        }
        Ok(selected.into_iter().collect())
    }

    /// 🔒️ Copies exactly what `handles` reach into a private working body.
    fn extraction(&self, handles: &[&GeometryHandle]) -> Result<Extraction, BrepError> {
        let mut roots = Vec::new();
        for handle in handles {
            roots.extend(entity_roots(self.entity(handle)?));
        }
        let base = self.body.labels.next();
        let (body, map) = self.body.extract(&roots);
        Ok(Extraction { body, map, base })
    }

    /// 🖼️ Builds a face without modifying the boundary or publishing a partial result.
    pub fn boundary_face_sync(&mut self, handle: &GeometryHandle, xy_only: bool) -> Result<GeometryHandle, BrepError> {
        let mut x = self.extraction(&[handle])?;
        let wire = x.boundary(self.entity(handle)?)?;
        let (origin, normal) = kernel(planar_wire_support(&x.body, &wire))?;
        if xy_only && normal.z.abs() < 1.0 - 1e-9 {
            return Err(BrepError::InvalidInput("profile boundary must lie in a plane parallel to XY".into()));
        }
        let face = kernel(make_planar_face_from_wire(&mut x.body, &wire, origin, normal, &mut OpRecorder::new()))?;
        let map = self.body.absorb(&x.body, &[EntityRef::Face(face)], x.base);
        Ok(self.register_face(map.faces[&face]))
    }

    /// 🔒️ An empty working body for an operation without input shapes.
    fn empty_extraction(&self) -> Extraction {
        let base = self.body.labels.next();
        let (body, map) = self.body.extract(&[]);
        Extraction { body, map, base }
    }

    /// 🎯️ Face ids of `handles`, each resolved through the session.
    fn face_ids(&self, handles: &[GeometryHandle]) -> Result<Vec<FaceId>, BrepError> {
        handles.iter().map(|handle| self.face_id(handle)).collect()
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

/// 🧭️ Wraps a staged job's constructor error the way the one-shot operations always reported it.
fn kernel<T>(result: Result<T, KernelError>) -> Result<T, BrepError> {
    result.map_err(|error| map_err(&error))
}

impl BrepRegistry {
    /// 🧭️ Resolves handles, validates the request and plans the staged job; nothing in the session changes.
    fn plan_operation(&self, operation: &BrepOperation) -> Result<Planned, BrepError> {
        match operation {
            BrepOperation::Fillet { shape, radius } => {
                let solid = self.solid_id(shape)?;
                let x = self.extraction(&[shape])?;
                let solid = x.solid(solid)?;
                let edges = all_edges(&x.body, solid);
                let stage = kernel(BlendJob::fillet(&x.body, solid, &edges, *radius))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::FilletVariable { shape, edges, radius_start, radius_end } => {
                let solid = self.solid_id(shape)?;
                let selected = self.scoped_solid_edges(solid, edges)?;
                let x = self.extraction(&[shape])?;
                let stage = kernel(BlendJob::variable_fillet(&x.body, x.solid(solid)?, &x.edges(&selected)?, *radius_start, *radius_end))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::FilletEdges { shape, edges, radius, tangent_chain, radii } => {
                let solid = self.solid_id(shape)?;
                let selected = self.scoped_solid_edges(solid, edges)?;
                let x = self.extraction(&[shape])?;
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
            BrepOperation::Chamfer { shape, distance } => self.plan_chamfer_all(shape, *distance, *distance),
            BrepOperation::ChamferAsymmetric { shape, first, second } => self.plan_chamfer_all(shape, *first, *second),
            BrepOperation::ChamferEdges { shape, edges, distance, tangent_chain } => {
                let solid = self.solid_id(shape)?;
                let selected = self.scoped_solid_edges(solid, edges)?;
                let x = self.extraction(&[shape])?;
                let scope = x.solid(solid)?;
                let stage = kernel(BlendJob::chained(&x.body, scope, &x.edges(&selected)?, *tangent_chain, |edges| BlendJob::chamfer(&x.body, scope, edges, *distance, *distance)))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Shell { shape, thickness, open_faces } => {
                let solid = self.solid_id(shape)?;
                let scope: std::collections::BTreeSet<_> = self.body.solid_faces(solid).into_iter().collect();
                let mut open_ids = std::collections::BTreeSet::new();
                for handle in open_faces {
                    let face = self.face_id(handle)?;
                    if !scope.contains(&face) {
                        return Err(BrepError::InvalidInput("Open face is not part of the selected solid".into()));
                    }
                    open_ids.insert(face);
                }
                if !open_ids.is_empty() && open_ids.len() == scope.len() {
                    return Err(BrepError::InvalidInput("Keep at least one face when shelling a solid".into()));
                }
                let x = self.extraction(&[shape])?;
                let open: Vec<FaceId> = x.faces(&open_ids.into_iter().collect::<Vec<_>>())?;
                let stage = kernel(ShellJob::new(&x.body, x.solid(solid)?, *thickness, &open))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Draft { shape, faces, pull_direction, neutral_point, angle } => {
                let solid = self.solid_id(shape)?;
                let selected = self.face_ids(faces)?;
                let mut handles = vec![shape];
                handles.extend(faces.iter());
                let x = self.extraction(&handles)?;
                let solid = x.solid(solid)?;
                let faces = x.faces(&selected)?;
                let stage = kernel(DraftJob::new(&x.body, solid, &faces, vec3(*pull_direction), (pnt(*neutral_point), vec3(*pull_direction)), *angle))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::OffsetSolid { shape, distance } => {
                let solid = self.solid_id(shape)?;
                let x = self.extraction(&[shape])?;
                let stage = kernel(OffsetSolidJob::with_default_corner(&x.body, x.solid(solid)?, *distance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::OffsetFace { face, distance } => {
                let id = self.face_id(face)?;
                let x = self.extraction(&[face])?;
                let stage = kernel(OffsetFaceJob::new(&x.body, x.face(id)?, *distance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::ThickenFace { face, thickness } => {
                let id = self.face_id(face)?;
                let x = self.extraction(&[face])?;
                let stage = kernel(ThickenJob::new(&x.body, x.face(id)?, *thickness))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Defeature { shape, faces } => {
                let selected = faces.iter().take(Self::DEFEATURE_FACE_COUNT + 1).map(GeometryHandle::as_str).collect::<Vec<_>>();
                let stock = self.defeature_imported_stock(shape.as_str(), &selected).map_err(|error| BrepError::InvalidInput(error.to_string()))?;
                let stage = kernel(DefeatureJob::restoring_stock(stock))?;
                Ok(Planned { extraction: self.empty_extraction(), stage: Box::new(stage) })
            }
            BrepOperation::Extrude { face, direction, distance } => {
                let id = self.face_id(face)?;
                let x = self.extraction(&[face])?;
                let stage = kernel(ExtrudeJob::new(&x.body, x.face(id)?, vec3(*direction), *distance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::ExtrudeWire { wire, vector } => {
                let distance = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
                let direction = if distance > 1e-15 { [vector[0] / distance, vector[1] / distance, vector[2] / distance] } else { [0.0, 0.0, 1.0] };
                let mut x = self.extraction(&[wire])?;
                let boundary = x.boundary(self.entity(wire)?)?;
                let stage = kernel(ExtrudeWireJob::new(&x.body, &boundary, vec3(direction), distance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Revolve { face, axis_origin, axis_direction, angle } => {
                let id = self.face_id(face)?;
                let x = self.extraction(&[face])?;
                let stage = kernel(RevolveJob::new(&x.body, x.face(id)?, pnt(*axis_origin), vec3(*axis_direction), *angle))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Sweep { profile, path } => self.plan_pipe(profile, path, None),
            BrepOperation::Pipe { profile, path, guide } => self.plan_pipe(profile, path, guide.as_ref()),
            BrepOperation::HelicalSweep { profile, axis_origin, axis_direction, radius, pitch, turns } => {
                let id = self.face_id(profile)?;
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
                let id = self.solid_id(solid)?;
                let x = self.extraction(&[solid])?;
                let operand = x.solid(id)?;
                let tolerance = kernel(model_tolerance(&x.body, &[operand]))?;
                let stage = kernel(SectionJob::new(&x.body, operand, pnt(*plane_origin), vec3(*plane_normal), tolerance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::Split { solid, plane_origin, plane_normal } => {
                let id = self.solid_id(solid)?;
                let x = self.extraction(&[solid])?;
                let operand = x.solid(id)?;
                let tolerance = kernel(model_tolerance(&x.body, &[operand]))?;
                let stage = kernel(SplitJob::new(&x.body, operand, pnt(*plane_origin), vec3(*plane_normal), tolerance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::CompoundCut { target, tools } => {
                let mut handles = vec![target];
                handles.extend(tools.iter());
                let mut x = self.extraction(&handles)?;
                let target = self.united_operand(&mut x, target)?;
                let mut tool_ids = Vec::new();
                for tool in tools {
                    for member in self.operand_members(tool)? {
                        tool_ids.push(x.solid(member)?);
                    }
                }
                let mut operands = vec![target];
                operands.extend(&tool_ids);
                let tolerance = kernel(model_tolerance(&x.body, &operands))?;
                let stage = kernel(BooleanFoldJob::compound_cut(&x.body, target, &tool_ids, tolerance))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
            BrepOperation::LinearPattern { shape, direction, spacing, count } => {
                require_direction("linear pattern direction", *direction)?;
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
                require_direction("grid pattern direction x", *dir_x)?;
                require_direction("grid pattern direction y", *dir_y)?;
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
            BrepOperation::ConvexHull { points } => {
                let pts: Vec<Pnt3> = points.iter().copied().map(pnt).collect();
                let x = self.empty_extraction();
                let stage = kernel(ConvexHullJob::new(&pts))?;
                Ok(Planned { extraction: x, stage: Box::new(stage) })
            }
        }
    }

    /// 🎨️ Plans a chamfer of every edge of `shape` with the two face distances.
    fn plan_chamfer_all(&self, shape: &GeometryHandle, first: f64, second: f64) -> Result<Planned, BrepError> {
        let solid = self.solid_id(shape)?;
        let x = self.extraction(&[shape])?;
        let solid = x.solid(solid)?;
        let edges = all_edges(&x.body, solid);
        let stage = kernel(BlendJob::chamfer(&x.body, solid, &edges, first, second))?;
        Ok(Planned { extraction: x, stage: Box::new(stage) })
    }

    /// ➡️ Plans a sweep of `profile` along `path` with an optional `guide`.
    fn plan_pipe(&self, profile: &GeometryHandle, path: &GeometryHandle, guide: Option<&GeometryHandle>) -> Result<Planned, BrepError> {
        let face = self.face_id(profile)?;
        let mut handles = vec![profile, path];
        handles.extend(guide);
        let mut x = self.extraction(&handles)?;
        let path_wire = x.boundary(self.entity(path)?)?;
        let guide_wire = guide.map(|handle| x.boundary(self.entity(handle)?)).transpose()?;
        let stage = kernel(SweepJob::pipe(&x.body, x.face(face)?, &path_wire, guide_wire.as_ref()))?;
        Ok(Planned { extraction: x, stage: Box::new(stage) })
    }

    /// 🔗️ The solids an operand stands for: a solid itself, or every member of a compound.
    fn operand_members(&self, shape: &GeometryHandle) -> Result<Vec<SolidId>, BrepError> {
        match self.entity(shape)? {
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
        let compound = match &operation {
            BrepOperation::LinearPattern { count, .. } | BrepOperation::CircularPattern { count, .. } => *count <= 1,
            BrepOperation::GridPattern { count_x, count_y, .. } => (*count_x).max(1).saturating_mul((*count_y).max(1)) <= 1,
            _ => false,
        };
        Ok(BrepOperationAdmission::Job(Self::admit(self.plan_operation(&operation)?, compound)))
    }

    /// 🎫️ Retains a planned operation as a job.
    fn admit(Planned { extraction, stage }: Planned, compound: bool) -> BrepOperationJob {
        let last = stage.progress().into();
        BrepOperationJob { running: Some(Running { scratch: extraction.body, rec: OpRecorder::new(), stage, base: extraction.base, compound }), outcome: Outcome::Pending, last }
    }
}

// #endregion 🔖️Admission

// #region 🔖️Stepping

impl BrepRegistry {
    /// 📥️ Appends the finished result of `running` to the session and registers its handles.
    fn commit_operation(&mut self, running: Running, output: StageOutput) -> Vec<GeometryHandle> {
        let roots: Vec<EntityRef> = match &output {
            StageOutput::Solid(solid) => vec![EntityRef::Solid(*solid)],
            StageOutput::Face(face) => vec![EntityRef::Face(*face)],
            StageOutput::Faces(faces) => faces.iter().map(|face| EntityRef::Face(*face)).collect(),
            StageOutput::Solids(solids) => solids.iter().map(|solid| EntityRef::Solid(*solid)).collect(),
        };
        let map = self.body.absorb(&running.scratch, &roots, running.base);
        match output {
            StageOutput::Solid(solid) if running.compound => vec![self.register_compound(vec![map.solids[&solid]])],
            StageOutput::Solid(solid) => vec![self.register_solid(map.solids[&solid])],
            StageOutput::Face(face) => vec![self.register_face(map.faces[&face])],
            StageOutput::Faces(faces) => faces.into_iter().map(|face| self.register_face(map.faces[&face])).collect(),
            StageOutput::Solids(solids) => solids.into_iter().map(|solid| self.register_solid(map.solids[&solid])).collect(),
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
            BrepOperationAdmission::Job(mut job) => loop {
                match self.step_operation_job_sync(&mut job, usize::MAX)? {
                    BrepOperationStep::Ready(handles) => return Ok(handles),
                    BrepOperationStep::Cancelled(_) => return Err(BrepError::Operation("operation cancelled".to_string())),
                    BrepOperationStep::Working(_) => continue,
                }
            },
        }
    }

}

// #endregion 🔖️Stepping


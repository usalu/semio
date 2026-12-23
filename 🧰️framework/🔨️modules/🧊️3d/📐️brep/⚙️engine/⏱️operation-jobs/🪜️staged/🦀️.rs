//! 🪜️ A [`BrepOperationJob`] whose input copy and publication are counted steps too, for hosts that admit memory step by
//! step. Same operations, results, labels and notices as [`Brep::operation_job_sync`].

use super::*;
use semio_framework_3d_brep_construction::primitives::PlanarFaceFitJob;
use semio_framework_3d_brep_representation::topology::BodyTransfer;

/// 🔂️ Where a staged operation stands.
enum Phase {
    Copying { operation: Box<BrepOperation>, transfer: Box<BodyTransfer>, body: Box<Body> },
    Planning { operation: Box<BrepOperation>, extraction: Box<Extraction> },
    Running(Box<Running>),
    Publishing { running: Box<Running>, output: StageOutput, transfer: Box<BodyTransfer> },
}

/// 🪜️ A retained operation. Release it with [`Brep::close_staged_operation_sync`] when it is abandoned.
pub struct BrepStagedOperation {
    phase: Option<Phase>,
    notices: Vec<semio_framework_diagnostic::notice::Notice>,
}

impl BrepStagedOperation {
    /// 📣️ What the finished operation adjusted; empty until it is ready.
    pub fn notices(&self) -> &[semio_framework_diagnostic::notice::Notice] {
        &self.notices
    }
}

/// ⏱️ Outcome of one [`Brep::step_staged_operation_sync`].
pub enum BrepStagedStep {
    /// 🔁️ Work remains; the phase the step belonged to.
    Working(&'static str),
    /// ✅️ Terminal: the result handles.
    Ready(Vec<GeometryHandle>),
}

/// 🧺️ The session entities an operation with a stepped input copy reaches; `None` for operations that copy at planning.
fn copied_handles(operation: &BrepOperation) -> Option<Vec<&GeometryHandle>> {
    match operation {
        BrepOperation::Fillet { shape, .. } | BrepOperation::Chamfer { shape, .. } | BrepOperation::ChamferAsymmetric { shape, .. } | BrepOperation::FilletEdges { shape, .. } | BrepOperation::ChamferEdges { shape, .. } | BrepOperation::Shell { shape, .. } | BrepOperation::OffsetSolid { shape, .. } => Some(vec![shape]),
        BrepOperation::Fuse { a, b } | BrepOperation::Cut { a, b } | BrepOperation::Intersect { a, b } => Some(vec![a, b]),
        BrepOperation::Draft { shape, faces, .. } => Some(std::iter::once(shape).chain(faces).collect()),
        BrepOperation::Section { solid, .. } | BrepOperation::Split { solid, .. } => Some(vec![solid]),
        BrepOperation::CompoundCut { target, tools } => Some(std::iter::once(target).chain(tools).collect()),
        _ => None,
    }
}

impl Brep {
    /// ⏱️ Admits `operation` without copying its input yet.
    pub fn staged_operation_sync(&self, operation: BrepOperation) -> Result<BrepStagedOperation, BrepError> {
        let phase = match copied_handles(&operation) {
            Some(handles) => {
                let mut roots = Vec::new();
                for handle in handles {
                    roots.extend(entity_roots(self.native.entity(handle)?));
                }
                Phase::Copying { operation: Box::new(operation), transfer: Box::new(BodyTransfer::extract(roots)), body: Box::new(Body::new()) }
            }
            None => {
                let compound = answers_compound(&operation);
                let Planned { extraction, stage } = self.plan_operation(&operation, &mut None)?;
                Phase::Running(Box::new(Running { scratch: extraction.body, rec: OpRecorder::new(), stage, base: extraction.base, compound }))
            }
        };
        Ok(BrepStagedOperation { phase: Some(phase), notices: Vec::new() })
    }

    /// ⏱️ [`Brep::planar_face_from_points_fit_sync`] as a staged operation: the face is built aside and published in steps.
    pub fn staged_planar_face_sync(&self, points: &[EVec3]) -> BrepStagedOperation {
        let Extraction { body, base, .. } = self.empty_extraction();
        let stage = Box::new(PlanarFaceFitJob::new(points.iter().copied().map(pnt).collect()));
        BrepStagedOperation { phase: Some(Phase::Running(Box::new(Running { scratch: body, rec: OpRecorder::new(), stage, base, compound: false }))), notices: Vec::new() }
    }

    /// ⏱️ One step: at most `budget` units of a copy, or one unit of planning or of the algorithm.
    pub fn step_staged_operation_sync(&mut self, job: &mut BrepStagedOperation, budget: usize) -> Result<BrepStagedStep, BrepError> {
        let phase = job.phase.take().ok_or_else(|| BrepError::Operation("the operation is already terminal".into()))?;
        let (next, label) = match phase {
            Phase::Copying { operation, mut transfer, mut body } => {
                let mut complete = false;
                for _ in 0..budget {
                    complete = transfer.step(&self.native.body, &mut body).map_err(|error| BrepError::Operation(error.to_string()))?;
                    if complete {
                        break;
                    }
                }
                let next = if complete {
                    let base = body.labels.next();
                    Phase::Planning { operation, extraction: Box::new(Extraction { body: *body, map: transfer.finish(), base }) }
                } else {
                    Phase::Copying { operation, transfer, body }
                };
                (next, "operand-copy")
            }
            Phase::Planning { operation, extraction } => {
                let Planned { extraction, stage } = self.plan_operation(&operation, &mut Some(*extraction))?;
                let label = stage.progress().phase;
                (Phase::Running(Box::new(Running { scratch: extraction.body, rec: OpRecorder::new(), stage, base: extraction.base, compound: false })), label)
            }
            Phase::Running(mut running) => {
                let step = running.stage.advance(&mut running.scratch, &mut running.rec).map_err(|error| map_err(&error))?;
                let label = running.stage.progress().phase;
                let next = match step {
                    StageStep::Working => Phase::Running(running),
                    StageStep::Done(output) => {
                        let transfer = Box::new(BodyTransfer::absorb(output_roots(&output), running.base));
                        self.native.unpublished_topology += 1;
                        Phase::Publishing { running, output, transfer }
                    }
                };
                (next, label)
            }
            Phase::Publishing { running, output, mut transfer } => {
                for _ in 0..budget {
                    match transfer.step(&running.scratch, &mut self.native.body) {
                        Ok(false) => {}
                        Ok(true) => {
                            self.native.unpublished_topology -= 1;
                            job.notices = running.stage.notices();
                            let handles = self.register_output(output, &transfer.finish(), running.compound);
                            return Ok(BrepStagedStep::Ready(handles));
                        }
                        Err(error) => {
                            self.native.unpublished_topology -= 1;
                            return Err(BrepError::Operation(error.to_string()));
                        }
                    }
                }
                (Phase::Publishing { running, output, transfer }, "result-publication")
            }
        };
        job.phase = Some(next);
        Ok(BrepStagedStep::Working(label))
    }

    /// ♻️ Abandons an operation. Entities of a partly published result stay unreferenced until the next retention sweep.
    pub fn close_staged_operation_sync(&mut self, job: &mut BrepStagedOperation) {
        if matches!(job.phase.take(), Some(Phase::Publishing { .. })) {
            self.native.unpublished_topology -= 1;
        }
    }
}

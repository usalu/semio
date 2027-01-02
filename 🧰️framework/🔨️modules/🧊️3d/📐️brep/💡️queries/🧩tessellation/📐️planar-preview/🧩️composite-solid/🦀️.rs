//! 🧩️ Funded composition of planar caps and cylindrical walls from original topology.
use crate::{CompositeFaceProducer, CompositeFaceProducerStep};
use semio_framework_3d_brep_axial_face_preview::{CompositeFaceEvent, CompositeFaceKind, CompositeFaceWalk};
use semio_framework_3d_brep_representation::{arena::{FaceId, SolidId}, topology::Body};
use semio_framework_mesh_engine::{MeshData, PreviewChannelFlatten, PreviewPartStage};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress as Progress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;
const MAX_PARTS: usize = 256;
#[derive(Clone, Copy)]
enum Turn { Stage, Walk, Producer, Sample, BoxPart, AdmitPart, Flatten, Done, Failed }
semio_framework_value::artifact_retire_leaf!(Turn);
/// 🧩️ Retains every producer and source part until the enclosing funded retirement.
pub struct CompositeSolidPreview {
    solid: SolidId, revision: u64, deflection: f64, walk: CompositeFaceWalk, turn: Turn,
    face: Option<FaceId>, axial: bool, producer: Option<Box<CompositeFaceProducer>>,
    producers: [Option<Box<CompositeFaceProducer>>; MAX_PARTS], count: usize,
    part: Option<MeshData>, boxed_part: Option<Box<MeshData>>, stage: Option<Box<PreviewPartStage>>,
    flatten: Option<PreviewChannelFlatten>,
}
semio_framework_value::artifact_retire_struct!(CompositeSolidPreview { solid, revision, deflection, walk, turn, face, axial, producer, producers, count, part, boxed_part, stage, flatten });
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "composite preview source is unsupported") }
fn limit() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "composite preview exceeds its part limit") }
impl CompositeSolidPreview {
    /// 🌱️ Admits a revision-bound solid without visiting or allocating its topology.
    pub fn new(solid: SolidId, revision: u64, deflection: f64) -> Result<Self, ValueError> {
        if !deflection.is_finite() || deflection <= 0.0 { return Err(invalid()); }
        Ok(Self { solid, revision, deflection, walk: CompositeFaceWalk::new(solid, revision), turn: Turn::Stage,
            face: None, axial: false, producer: None, producers: std::array::from_fn(|_| None), count: 0,
            part: None, boxed_part: None, stage: None, flatten: None })
    }
    /// 🏁️ Reports that the composed mesh has been transferred.
    pub fn is_done(&self) -> bool { matches!(self.turn, Turn::Done) }
    fn check(&self, solid: SolidId, revision: u64) -> Result<(), ValueError> {
        if self.solid != solid || self.revision != revision { return Err(ValueError::invariant("composite solid source changed")); }
        Ok(())
    }
    /// 📏️ Quotes the next bounded source, producer, staging, or assembly event.
    pub fn demand(&self, body: &Body, solid: SolidId, revision: u64) -> Result<RetirementDemand, ValueError> {
        self.check(solid, revision)?;
        let fixed = |bytes| RetirementDemand { copy_bytes: bytes, capacity_bytes: bytes, depth: 1, ..Default::default() };
        match self.turn {
            Turn::Stage => Ok(fixed(size_of::<PreviewPartStage>())),
            Turn::Walk => self.walk.demand(body),
            Turn::Producer => Ok(fixed(size_of::<CompositeFaceProducer>())),
            Turn::Sample => { let mut d = self.producer.as_ref().ok_or_else(invalid)?.demand(body, self.face.ok_or_else(invalid)?, revision)?; d.copy_bytes += size_of::<MeshData>(); Ok(d) },
            Turn::BoxPart => Ok(fixed(size_of::<MeshData>())),
            Turn::AdmitPart => { let mut d = self.stage.as_ref().ok_or_else(invalid)?.admission_demand(); d.copy_bytes += 2 * size_of::<Option<Box<CompositeFaceProducer>>>(); Ok(d) },
            Turn::Flatten => {
                let stage = self.stage.as_ref().ok_or_else(invalid)?;
                match &self.flatten {
                    None => Ok(RetirementDemand { copy_bytes: size_of::<PreviewChannelFlatten>(), depth: 1, ..Default::default() }),
                    Some(flatten) if flatten.complete() => flatten.output_demand(),
                    Some(flatten) => flatten.demand(stage, revision),
                }
            },
            Turn::Done => Ok(RetirementDemand::default()),
            Turn::Failed => Err(invalid()),
        }
    }
    /// ⏱️ Advances one admitted topology, producer, allocation, or output event.
    pub fn step(&mut self, body: &Body, solid: SolidId, revision: u64, grant: RetainedCloneGrant) -> Result<(Option<MeshData>, Progress), ValueError> {
        self.check(solid, revision)?;
        if self.is_done() { return Ok((None, Progress::default())); }
        let demand = self.demand(body, solid, revision)?;
        if !retained_clone_grant_admits(grant, demand) { return Ok((None, Progress::default())); }
        let mut receipt = Progress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match self.turn {
            Turn::Stage => { self.stage = Some(Box::new(PreviewPartStage::new(revision))); receipt.retained_capacity_bytes = size_of::<PreviewPartStage>(); self.turn = Turn::Walk; },
            Turn::Walk => {
                let (event, progress) = self.walk.step(body, solid, revision, grant)?; receipt = progress;
                match event {
                    CompositeFaceEvent::Pending => {},
                    CompositeFaceEvent::Face(face, kind) => { self.face = Some(face); self.axial = matches!(kind, CompositeFaceKind::Axial); self.turn = Turn::Producer; },
                    CompositeFaceEvent::End => self.turn = Turn::Flatten,
                    CompositeFaceEvent::Unsupported(_) => { self.turn = Turn::Failed; return Err(invalid().with_retained_progress(receipt)); },
                }
            },
            Turn::Producer => {
                if self.count == MAX_PARTS { self.turn = Turn::Failed; return Err(limit().with_retained_progress(receipt)); }
                let kind = if self.axial { CompositeFaceKind::Axial } else { CompositeFaceKind::Planar };
                self.producer = Some(Box::new(CompositeFaceProducer::new(self.face.ok_or_else(invalid)?, kind, revision, self.deflection)?));
                receipt.retained_capacity_bytes = size_of::<CompositeFaceProducer>(); self.turn = Turn::Sample;
            },
            Turn::Sample => {
                let (event, progress) = self.producer.as_mut().ok_or_else(invalid)?.step(body, self.face.ok_or_else(invalid)?, revision, grant)?; receipt = progress;
                match event {
                    CompositeFaceProducerStep::Working => {},
                    CompositeFaceProducerStep::Unsupported => { self.turn = Turn::Failed; return Err(invalid().with_retained_progress(receipt)); },
                    CompositeFaceProducerStep::Ready(mesh) => { receipt.copied_bytes += size_of::<MeshData>(); self.part = Some(mesh); self.turn = Turn::BoxPart; },
                }
            },
            Turn::BoxPart => { self.boxed_part = Some(Box::new(self.part.take().ok_or_else(invalid)?)); receipt.retained_capacity_bytes = size_of::<MeshData>(); self.turn = Turn::AdmitPart; },
            Turn::AdmitPart => {
                let stage = self.stage.as_mut().ok_or_else(invalid)?;
                let part = self.boxed_part.take().ok_or_else(invalid)?;
                match stage.admit(part, revision, grant) {
                    Ok((None, progress)) => { receipt = progress; receipt.copied_bytes += 2 * size_of::<Option<Box<CompositeFaceProducer>>>(); self.producers[self.count] = self.producer.take(); self.count += 1; self.face = None; self.turn = Turn::Walk; },
                    Ok((Some(part), progress)) => { self.boxed_part = Some(part); receipt = progress; },
                    Err((error, part)) => { self.boxed_part = Some(part); self.turn = Turn::Failed; return Err(error); },
                }
            },
            Turn::Flatten => {
                let stage = self.stage.as_ref().ok_or_else(invalid)?;
                if let Some(flatten) = &mut self.flatten {
                    if flatten.complete() {
                        let (output, progress) = flatten.take_output(grant)?; receipt = progress;
                        if let Some((channels, component_references)) = output {
                            self.turn = Turn::Done;
                            return Ok((Some(MeshData { positions: channels.positions, normals: channels.normals, indices: channels.indices,
                                vertex_ids: channels.vertex_ids, face_ids: channels.face_ids, edge_positions: channels.edge_positions,
                                edge_ids: channels.edge_ids, component_references, ..Default::default() }), receipt));
                        }
                    } else { receipt = flatten.step(stage, revision, grant)?; }
                } else { self.flatten = Some(PreviewChannelFlatten::new(stage, revision)?); }
            },
            Turn::Done | Turn::Failed => return Err(invalid()),
        }
        Ok((None, receipt))
    }
}

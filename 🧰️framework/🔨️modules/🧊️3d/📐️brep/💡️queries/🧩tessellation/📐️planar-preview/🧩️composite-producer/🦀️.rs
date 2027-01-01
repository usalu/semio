//! 🧩️ One funded face producer for a composite topology preview.

use crate::{PlanarPreview, PlanarPreviewRoot, PlanarPreviewStep};
use semio_framework_3d_brep_axial_face_preview::{AxialFacePreview, AxialFacePreviewStep, CompositeFaceKind};
use semio_framework_3d_brep_representation::{arena::FaceId, topology::Body};
use semio_framework_mesh_engine::MeshData;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};

/// 📬️ One face producer event, retaining its original work until retirement.
pub enum CompositeFaceProducerStep { Working, Unsupported, Ready(MeshData) }

/// 🧩️ Owns one planar or cylindrical producer and its stable topology identity.
pub struct CompositeFaceProducer {
    face: FaceId,
    revision: u64,
    planar: Option<PlanarPreview>,
    axial: Option<AxialFacePreview>,
    done: bool,
}
semio_framework_value::artifact_retire_struct!(CompositeFaceProducer { face, revision, planar, axial, done });

impl CompositeFaceProducer {
    /// 🌱️ Selects a producer without allocating or reading source topology.
    pub fn new(face: FaceId, kind: CompositeFaceKind, revision: u64, deflection: f64) -> Result<Self, ValueError> {
        if !deflection.is_finite() || deflection <= 0.0 { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "composite preview requires a positive finite deflection")); }
        Ok(Self {
            face, revision,
            planar: matches!(kind, CompositeFaceKind::Planar).then(|| PlanarPreview::new(PlanarPreviewRoot::Face(face), revision, deflection)),
            axial: matches!(kind, CompositeFaceKind::Axial).then(|| AxialFacePreview::new(face, revision, deflection)),
            done: false,
        })
    }

    fn check(&self, face: FaceId, revision: u64) -> Result<(), ValueError> {
        if self.face != face || self.revision != revision { return Err(ValueError::invariant("composite face source changed")); }
        Ok(())
    }

    /// 📏️ Quotes the next source read, allocation, or geometry event.
    pub fn demand(&self, body: &Body, face: FaceId, revision: u64) -> Result<RetirementDemand, ValueError> {
        self.check(face, revision)?;
        if self.done { return Ok(RetirementDemand::default()); }
        if let Some(planar) = &self.planar { planar.demand(body, None) }
        else if let Some(axial) = &self.axial { axial.demand(body, face, revision) }
        else { Err(ValueError::invariant("composite face producer is absent")) }
    }

    /// ⏱️ Advances exactly one funded producer event against the original face.
    pub fn step(&mut self, body: &Body, face: FaceId, revision: u64, grant: RetainedCloneGrant) -> Result<(CompositeFaceProducerStep, RetainedCloneProgress), ValueError> {
        self.check(face, revision)?;
        if self.done { return Ok((CompositeFaceProducerStep::Working, Default::default())); }
        if let Some(planar) = &mut self.planar {
            let (step, receipt) = planar.advance(body, PlanarPreviewRoot::Face(face), None, revision, grant)?;
            let step = match step {
                PlanarPreviewStep::Pending => CompositeFaceProducerStep::Working,
                PlanarPreviewStep::Unsupported => { self.done = true; CompositeFaceProducerStep::Unsupported },
                PlanarPreviewStep::Ready(mesh) => { self.done = true; CompositeFaceProducerStep::Ready(mesh) },
            };
            Ok((step, receipt))
        } else if let Some(axial) = &mut self.axial {
            let (step, receipt) = axial.step(body, face, revision, grant)?;
            let step = match step {
                AxialFacePreviewStep::Working => CompositeFaceProducerStep::Working,
                AxialFacePreviewStep::Unsupported => { self.done = true; CompositeFaceProducerStep::Unsupported },
                AxialFacePreviewStep::Ready(mesh) => { self.done = true; CompositeFaceProducerStep::Ready(mesh) },
            };
            Ok((step, receipt))
        } else { Err(ValueError::invariant("composite face producer is absent")) }
    }
}

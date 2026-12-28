//! 🚪️ Drawing to Encapsulated PostScript 3.0: bytes come from the owned job-driven export (`DocumentVectorJob` then `EpsWriteJob`), driven to completion here for the borrowed route; the bounding box is the artboard and every node keeps its own matrix.

use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

pub const EPS_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.eps", standard: StandardId("3.0"), subset: SubsetId::ANY };

pub struct DrawingIntoEps;

impl Serializer<DrawingSnapshot> for DrawingIntoEps {
    const INTO: Dialect = EPS_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    const OWNED_FACTORY: Option<semio_os_kernel::io::io_mechanism::OwnedSerializerFactory> = Some(crate::owned::EPS_FACTORY);
    async fn serialize(from: &DrawingSnapshot, _: &ArchiveChildren, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        crate::owned::export_inline(from, "eps", control)
    }
}

#[path="🧵️write/🦀️.rs"]
pub mod write;

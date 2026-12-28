//! 🚪️ Drawing to GIF: bytes come from the owned job-driven raster export (`DocumentRasterJob` then `RasterCodec`), driven to completion here for the borrowed route.

use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

pub const GIF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.gif", standard: StandardId("89a"), subset: SubsetId::ANY };

pub struct DrawingIntoGif;

impl Serializer<DrawingSnapshot> for DrawingIntoGif {
    const INTO: Dialect = GIF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    const OWNED_FACTORY: Option<semio_os_kernel::io::io_mechanism::OwnedSerializerFactory> = Some(crate::owned::GIF_FACTORY);
    async fn serialize(from: &DrawingSnapshot, _: &ArchiveChildren, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        crate::owned::export_inline(from, "gif", control)
    }
}

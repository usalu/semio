//! 📤️ bitmap → `svg` — the solved output as one filled rectangle per run of equal pixels.

use crate::standards::v1::subsets::any::io::raster;
use crate::BitmapSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 📄️ `drawing` as svg file bytes.
pub fn bytes(drawing: &SemioDrawingSnapshot) -> Result<Vec<u8>, String> {
    semio_s_artifact_stdio_semio_drawing_export::encode_drawing(drawing, semio_s_artifact_stdio_semio_drawing_export::SemioDrawingFormat::Svg)
}

/// 📤️ The registered svg route out of a bitmap document.
pub struct BitmapIntoSvg;

impl Serializer<BitmapSnapshot> for BitmapIntoSvg {
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId::ANY };
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &BitmapSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        raster::export_route(from, "svg")
    }
}

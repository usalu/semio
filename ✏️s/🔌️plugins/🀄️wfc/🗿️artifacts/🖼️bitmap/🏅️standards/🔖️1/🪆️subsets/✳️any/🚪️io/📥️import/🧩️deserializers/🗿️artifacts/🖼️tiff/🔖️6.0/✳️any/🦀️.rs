//! 📥️ bitmap ← `tiff` — the picture becomes the sample, quantised to the artifact's palette.

use crate::standards::v1::subsets::any::io::raster;
use crate::BitmapSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_image_import::deserializers::artifacts::tiff::v6_0::any::SemioImageFromTiff;

/// 🖼️ The decoded picture of tiff `bytes`.
pub fn image(bytes: &[u8]) -> Result<SemioImageSnapshot, String> {
    let source = semio_s_artifact_stdio_tiff::standards::v6_0::subsets::document::io::decode_tiff(bytes)?;
    semio_framework_async::poll::resolve_ready(SemioImageFromTiff::deserialize(&source)).map_err(|error| format!("{error:?}"))
}

/// 📥️ The registered tiff route into a bitmap document.
pub struct TiffIntoBitmap;

impl Deserializer<BitmapSnapshot> for TiffIntoBitmap {
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.tiff", standard: StandardId("6.0"), subset: SubsetId::ANY };
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<BitmapSnapshot> {
        raster::import_route(payload, image)
    }
}

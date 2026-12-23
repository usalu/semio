//! 📥️ bitmap ← `png` — the picture becomes the sample, quantised to the artifact's palette.

use crate::standards::v1::subsets::any::io::raster;
use crate::BitmapSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_image_import::deserializers::artifacts::png::v1_2::any::SemioImageFromPng;

/// 🖼️ The decoded picture of png `bytes`.
pub fn image(bytes: &[u8]) -> Result<SemioImageSnapshot, String> {
    let source = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(bytes)?;
    semio_framework_async::poll::resolve_ready(SemioImageFromPng::deserialize(&source)).map_err(|error| format!("{error:?}"))
}

/// 📥️ The registered png route into a bitmap document.
pub struct PngIntoBitmap;

impl Deserializer<BitmapSnapshot> for PngIntoBitmap {
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<BitmapSnapshot> {
        raster::import_route(payload, image)
    }
}

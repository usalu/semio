//! 📥️ bitmap ← `jpg` — the picture becomes the sample, quantised to the artifact's palette.

use crate::standards::v1::subsets::any::io::raster;
use crate::BitmapSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_image_import::deserializers::artifacts::jpg::v_jfif_1_01::any::SemioImageFromJpg;

/// 🖼️ The decoded picture of jpg `bytes`.
pub fn image(bytes: &[u8]) -> Result<SemioImageSnapshot, String> {
    let source = semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::decode_jpg(bytes).map_err(|error| error.to_string())?;
    semio_framework_async::poll::resolve_ready(SemioImageFromJpg::deserialize(&source)).map_err(|error| format!("{error:?}"))
}

/// 📥️ The registered jpg route into a bitmap document.
pub struct JpgIntoBitmap;

impl Deserializer<BitmapSnapshot> for JpgIntoBitmap {
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.jpg", standard: StandardId("jfif-1.01"), subset: SubsetId::ANY };
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<BitmapSnapshot> {
        raster::import_route(payload, image)
    }
}

//! 📥️ bitmap ← `gif` — the picture becomes the sample, quantised to the artifact's palette.

use crate::standards::v1::subsets::any::io::raster;
use crate::BitmapSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_image_import::deserializers::artifacts::gif::v89a::any::SemioImageFromGif;

/// 🖼️ The decoded picture of gif `bytes`.
pub fn image(bytes: &[u8]) -> Result<SemioImageSnapshot, String> {
    let source = semio_s_artifact_stdio_gif::standards::v89a::subsets::any::io::decode_gif(bytes)?;
    semio_framework_async::poll::resolve_ready(SemioImageFromGif::deserialize(&source)).map_err(|error| format!("{error:?}"))
}

/// 📥️ The registered gif route into a bitmap document.
pub struct GifIntoBitmap;

impl Deserializer<BitmapSnapshot> for GifIntoBitmap {
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.gif", standard: StandardId("89a"), subset: SubsetId::ANY };
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<BitmapSnapshot> {
        raster::import_route(payload, image)
    }
}

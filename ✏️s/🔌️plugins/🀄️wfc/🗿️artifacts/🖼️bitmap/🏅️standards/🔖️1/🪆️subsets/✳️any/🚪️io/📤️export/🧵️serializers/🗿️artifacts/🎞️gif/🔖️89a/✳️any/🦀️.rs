//! 📤️ bitmap → `gif` — the solved output bitmap.

use crate::standards::v1::subsets::any::io::raster;
use crate::BitmapSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_image_export::serializers::artifacts::gif::v89a::any::SemioImageToGif;

/// 📄️ `picture` as gif file bytes.
pub fn bytes(picture: &SemioImageSnapshot) -> Result<Vec<u8>, String> {
    let target = semio_framework_async::poll::resolve_ready(SemioImageToGif::serialize(picture)).map_err(|error| format!("{error:?}"))?;
    semio_s_artifact_stdio_gif::standards::v89a::subsets::any::io::encode_gif(&target)
}

/// 📤️ The registered gif route out of a bitmap document.
pub struct BitmapIntoGif;

impl Serializer<BitmapSnapshot> for BitmapIntoGif {
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.gif", standard: StandardId("89a"), subset: SubsetId::ANY };
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &BitmapSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        raster::export_route(from, "gif")
    }
}

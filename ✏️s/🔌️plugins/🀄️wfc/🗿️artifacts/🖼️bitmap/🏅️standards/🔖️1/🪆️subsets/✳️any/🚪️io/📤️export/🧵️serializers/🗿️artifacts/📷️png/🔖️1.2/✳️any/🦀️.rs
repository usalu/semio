//! 📤️ bitmap → `png` — the solved output bitmap.

use crate::standards::v1::subsets::any::io::raster;
use crate::BitmapSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_image_export::serializers::artifacts::png::v1_2::any::SemioImageToPng;

/// 📄️ `picture` as png file bytes.
pub fn bytes(picture: &SemioImageSnapshot) -> Result<Vec<u8>, String> {
    let target = semio_framework_async::poll::resolve_ready(SemioImageToPng::serialize(picture)).map_err(|error| format!("{error:?}"))?;
    semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&target)
}

/// 📤️ The registered png route out of a bitmap document.
pub struct BitmapIntoPng;

impl Serializer<BitmapSnapshot> for BitmapIntoPng {
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &BitmapSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        raster::export_route(from, "png")
    }
}

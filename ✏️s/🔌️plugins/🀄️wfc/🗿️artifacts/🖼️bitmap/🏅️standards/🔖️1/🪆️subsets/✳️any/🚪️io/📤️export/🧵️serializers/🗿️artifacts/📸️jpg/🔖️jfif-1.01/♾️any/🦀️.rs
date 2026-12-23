//! 📤️ bitmap → `jpg` — the solved output bitmap.

use crate::standards::v1::subsets::any::io::raster;
use crate::BitmapSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_image_export::serializers::artifacts::jpg::v_jfif_1_01::any::SemioImageToJpg;

/// 📄️ `picture` as jpg file bytes.
pub fn bytes(picture: &SemioImageSnapshot) -> Result<Vec<u8>, String> {
    let target = semio_framework_async::poll::resolve_ready(SemioImageToJpg::serialize(picture)).map_err(|error| format!("{error:?}"))?;
    semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::encode_jpg(&target, &Default::default()).map_err(|error| error.to_string())
}

/// 📤️ The registered jpg route out of a bitmap document.
pub struct BitmapIntoJpg;

impl Serializer<BitmapSnapshot> for BitmapIntoJpg {
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.jpg", standard: StandardId("jfif-1.01"), subset: SubsetId::ANY };
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &BitmapSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        raster::export_route(from, "jpg")
    }
}

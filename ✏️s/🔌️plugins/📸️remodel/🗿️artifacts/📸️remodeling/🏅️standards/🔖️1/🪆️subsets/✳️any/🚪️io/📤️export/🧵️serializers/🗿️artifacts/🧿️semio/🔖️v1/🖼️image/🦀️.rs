use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io as io_root;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

/// 🎯️ The hub dialect this leaf writes.
pub const IMAGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };

/// 🧵️ `s.remodel.remodeling@1/*` → `s.stdio.semio@v1/image`: the source frames ([`io_root::scene_frames_image`]), with one
/// diagnostic per kind of information left behind.
pub struct RemodelingIntoSemioImage;

impl Serializer<RemodelingSnapshot> for RemodelingIntoSemioImage {
    const INTO: Dialect = IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &RemodelingSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut checkpoint = || control.checkpoint().map_err(|error| error.to_string());
        let (image, diagnostics) = io_root::scene_frames_image(from, &mut checkpoint).map_err(|reason| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("remodeling→semio/image: {reason}"))))?;
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&image)), diagnostics })
    }
}

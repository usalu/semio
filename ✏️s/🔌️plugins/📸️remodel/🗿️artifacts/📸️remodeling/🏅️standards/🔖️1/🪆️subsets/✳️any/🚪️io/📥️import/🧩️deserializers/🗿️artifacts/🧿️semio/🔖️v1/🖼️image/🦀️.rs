use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io as io_root;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

/// 🎯️ The hub dialect this leaf reads.
pub const IMAGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };

/// 🧩️ `s.stdio.semio@v1/image` → `s.remodel.remodeling@1/*`: every frame becomes a source frame of one image sequence.
pub struct SemioImageIntoRemodeling;

impl Deserializer<RemodelingSnapshot> for SemioImageIntoRemodeling {
    const FROM: Dialect = IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<RemodelingSnapshot> {
        let refuse = |reason: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("semio/image→remodeling: {reason}")));
        let IoPayload::Binary(bytes) = payload else {
            return Err(refuse("expected a binary snapshot pack".to_string()));
        };
        let semio = <SemioImageSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refuse(error.to_string()))?;
        let mut checkpoint = || control.checkpoint().map_err(|error| error.to_string());
        let (scene, diagnostics) = io_root::scene_from_hub_image(&semio, &mut checkpoint).map_err(refuse)?;
        Ok(IoOutcome { value: scene, diagnostics })
    }
}

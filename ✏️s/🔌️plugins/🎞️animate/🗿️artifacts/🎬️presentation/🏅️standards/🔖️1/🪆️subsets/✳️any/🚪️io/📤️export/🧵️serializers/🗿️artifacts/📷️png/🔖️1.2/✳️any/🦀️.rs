//! 📤️ presentation -> png: the overview picture of the source; every slide picture is `exchange::slide_pictures`. Losses travel as warnings.

use crate::standards::v1::subsets::any::io::exchange::{export_presentation, warnings, FileKind};
use crate::PresentationSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

pub const PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };

pub struct PresentationIntoPng;

impl Serializer<PresentationSnapshot> for PresentationIntoPng {
    const INTO: Dialect = PNG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &PresentationSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let refused = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("PresentationIntoPng: {message}")));
        let exported = export_presentation(from, FileKind::Png, None).map_err(refused)?;
        let diagnostics = warnings(&exported.notices);
        let file = exported.files.into_iter().next().ok_or_else(|| refused("nothing to write".into()))?;
        Ok(IoOutcome { value: IoPayload::Binary(file.bytes), diagnostics })
    }
}

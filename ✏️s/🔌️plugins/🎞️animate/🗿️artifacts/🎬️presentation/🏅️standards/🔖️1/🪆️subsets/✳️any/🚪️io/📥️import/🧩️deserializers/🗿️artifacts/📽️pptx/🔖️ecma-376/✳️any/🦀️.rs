//! 📥️ presentation <- pptx: the stdio deck exchange reads the slides; a slide holding one titled box is a tile cropped to it.

use crate::standards::v1::subsets::any::io::exchange::{import_presentation, presentation_of, warnings};
use crate::PresentationSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

pub const PPTX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pptx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

pub struct PptxIntoPresentation;

impl Deserializer<PresentationSnapshot> for PptxIntoPresentation {
    const FROM: Dialect = PPTX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<PresentationSnapshot> {
        let refused = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("PptxIntoPresentation: {message}")));
        let bytes = match payload {
            IoPayload::Binary(bytes) => bytes.as_slice(),
            IoPayload::Text(text) => text.as_bytes(),
        };
        let imported = import_presentation("deck.pptx", bytes).map_err(refused)?;
        let diagnostics = warnings(&imported.notices);
        Ok(IoOutcome { value: presentation_of(imported), diagnostics })
    }
}

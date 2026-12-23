//! 🧵️ `s.bim.model@1/*` → `s.stdio.pdf@1.7/*`: the registered serializer leaf over the writer of the parent module.

use super::*;

/// 📖️ The PDF 1.7 serializer of the sheet set of the BIM model: one page per sheet in print order, English headings.
pub struct ModelIntoSheetsPdf;

impl Serializer<ModelSnapshot> for ModelIntoSheetsPdf {
    const INTO: Dialect = PDF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let bytes = instance::probe::<{ kinds::SHEETS | kinds::VIEWS }, _>(None, from, |inferred| sheets_pdf(from, inferred, None, &TitleLabels::english()))
            .map_err(|error| error.to_string())
            .and_then(|written| written)
            .map_err(|message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("ModelIntoSheetsPdf: {message}"))))?;
        Ok(IoOutcome::clean(IoPayload::Binary(bytes)))
    }
}

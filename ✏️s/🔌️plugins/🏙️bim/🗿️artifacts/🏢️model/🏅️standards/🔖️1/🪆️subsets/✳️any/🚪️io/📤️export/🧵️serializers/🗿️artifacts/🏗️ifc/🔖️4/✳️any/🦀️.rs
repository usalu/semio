//! 🧵️ `s.bim.model@1/*` → `s.stdio.ifc@4/*`: the registered serializer leaf over the writer of the parent module.

use super::*;

/// 🏗️ The IFC4 serializer of the BIM model.
pub struct ModelIntoIfc4;

impl Serializer<ModelSnapshot> for ModelIntoIfc4 {
    const INTO: Dialect = IFC4_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (bytes, notes) = export_ifc4(from).map_err(|message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("ModelIntoIfc4: {message}"))))?;
        let diagnostics = notes
            .into_iter()
            .map(|note| semio_framework_diagnostic::Diagnostic { code: semio_framework_diagnostic::FaultCode::new("bim.ifc.export.skipped"), severity: semio_framework_diagnostic::Severity::Warning, span: Default::default(), message: semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::bilingual(&note), expected: None, scope: Default::default() })
            .collect();
        Ok(IoOutcome { value: IoPayload::Binary(bytes), diagnostics })
    }
}

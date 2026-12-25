//! 🧵️ `s.bim.model@1/*` → `s.stdio.gltf@2.0/*`: the registered serializer leaf over the writer of the parent module.

use super::*;

/// 🧊️ The glTF serializer of the BIM model.
pub struct ModelIntoGlb;

impl Serializer<ModelSnapshot> for ModelIntoGlb {
    const INTO: Dialect = GLTF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (bytes, notes) = export_glb(from).map_err(|message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("ModelIntoGlb: {message}"))))?;
        if bytes.len() > u32::MAX as usize {
            return Err(IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "ModelIntoGlb: the scene exceeds the 4 GiB limit of a binary glTF")));
        }
        let diagnostics = notes
            .into_iter()
            .map(|note| semio_framework_diagnostic::Diagnostic { code: semio_framework_diagnostic::FaultCode::new("bim.gltf.export.skipped"), severity: semio_framework_diagnostic::Severity::Warning, span: Default::default(), message: semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::bilingual(&note), expected: None, scope: Default::default() })
            .collect();
        Ok(IoOutcome { value: IoPayload::Binary(bytes), diagnostics })
    }
}

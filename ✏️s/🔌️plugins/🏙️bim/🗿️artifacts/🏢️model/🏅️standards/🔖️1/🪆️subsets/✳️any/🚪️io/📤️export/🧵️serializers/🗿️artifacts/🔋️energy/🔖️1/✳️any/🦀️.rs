//! 🧵️ `s.bim.model@1/*` → `s.energy.model@1/*`: the registered serializer leaf over the builder of the parent module.

use super::*;

/// 🔋️ The energy model serializer of the BIM model.
pub struct ModelIntoEnergy;

impl Serializer<ModelSnapshot> for ModelIntoEnergy {
    const INTO: Dialect = ENERGY_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (text, notes) = export_energy(from).map_err(|message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("ModelIntoEnergy: {message}"))))?;
        Ok(IoOutcome { value: IoPayload::Text(text), diagnostics: notes.into_iter().map(warning).collect() })
    }
}

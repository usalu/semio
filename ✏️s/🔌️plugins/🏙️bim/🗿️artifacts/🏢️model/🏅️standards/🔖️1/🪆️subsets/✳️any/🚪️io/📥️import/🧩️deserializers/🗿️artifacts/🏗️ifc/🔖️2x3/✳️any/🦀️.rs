//! 🧩️ `s.stdio.ifc@2x3/*` → `s.bim.model@1/*`: the registered deserializer leaf over the reader of the parent module.

use super::*;

/// 🏗️ The IFC 2x3 deserializer of the BIM model.
pub struct Ifc2x3IntoModel;

impl Deserializer<ModelSnapshot> for Ifc2x3IntoModel {
    const FROM: Dialect = IFC_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;

    async fn sniff(payload: &IoPayload) -> Confidence {
        let head = head_of(payload);
        if head.starts_with("ISO-10303-21") && head.contains("IFC2X3") {
            Confidence::High
        } else {
            Confidence::None
        }
    }

    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<ModelSnapshot> {
        let _ = control;
        let (model, notes) = import_ifc2x3(bytes_of(payload)).map_err(|message| refused("Ifc2x3IntoModel", message))?;
        Ok(IoOutcome { value: model, diagnostics: diagnostics_of(notes) })
    }
}

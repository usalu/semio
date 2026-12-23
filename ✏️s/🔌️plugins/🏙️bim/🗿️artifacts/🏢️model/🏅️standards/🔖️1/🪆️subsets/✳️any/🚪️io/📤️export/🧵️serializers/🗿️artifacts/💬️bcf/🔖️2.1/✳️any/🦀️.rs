//! 🧵️ `s.bim.model@1/*` → `s.stdio.bcf@2.1/*`: the registered serializer leaf over the writer of the parent module.

use super::*;

/// 💬️ The BCF 2.1 serializer of the issues of the BIM model.
pub struct ModelIntoBcf;

impl Serializer<ModelSnapshot> for ModelIntoBcf {
    const INTO: Dialect = BCF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let bytes = export_bcf(from).map_err(|message| refused("ModelIntoBcf", message))?;
        Ok(IoOutcome::clean(IoPayload::Binary(bytes)))
    }
}

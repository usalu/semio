//! 🧩️ `s.stdio.bcf@2.1/*` → `s.bim.model@1/*`: the registered deserializer leaf over the reader of the parent module.

use super::*;

/// 💬️ The BCF 2.1 deserializer into the BIM model: a model that holds only the issues and comments of the container (elements cannot be resolved without a model, so the references are dropped and counted).
pub struct BcfIntoModel;

impl Deserializer<ModelSnapshot> for BcfIntoModel {
    const FROM: Dialect = BCF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn sniff(payload: &IoPayload) -> Confidence {
        match payload {
            IoPayload::Binary(bytes) if bytes.starts_with(b"PK") && read_document(bytes).is_ok() => Confidence::High,
            _ => Confidence::None,
        }
    }

    async fn deserialize(payload: &IoPayload, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<ModelSnapshot> {
        let IoPayload::Binary(bytes) = payload else { return Err(refused("BcfIntoModel", "a BCF container is binary")) };
        import_standalone(bytes)
    }
}

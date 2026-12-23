//! 🧵️ `s.bim.model@1/*` → `s.stdio.csv@rfc4180/*`: the registered serializer leaf over the writer of the parent module.

use super::*;

/// 📊️ The CSV serializer of the BIM model: the report of its schedules and diagnostics.
pub struct ModelIntoCsv;

impl Serializer<ModelSnapshot> for ModelIntoCsv {
    const INTO: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let report = crate::standards::v1::subsets::any::io::with_inferred("ModelIntoCsv", from, |inferred| report_csv(from, inferred))?;
        Ok(IoOutcome::clean(IoPayload::Text(report)))
    }
}

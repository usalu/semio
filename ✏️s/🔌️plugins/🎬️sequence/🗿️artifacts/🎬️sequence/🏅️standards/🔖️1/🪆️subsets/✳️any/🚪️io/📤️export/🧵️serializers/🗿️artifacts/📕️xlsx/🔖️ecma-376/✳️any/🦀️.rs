//! 🚪️ sequence -> xlsx. One step table row per step through the stdio xlsx snapshot; anything it cannot hold is a warning.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, xlsx_of};
use crate::SequenceSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;

pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

pub struct SequenceIntoXlsx;

impl Serializer<SequenceSnapshot> for SequenceIntoXlsx {
    const INTO: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &SequenceSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let fixture = from.try_to_host_snapshot().map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::UnsupportedOwner, format!("SequenceIntoXlsx: {error}"))))?;
        let (table, losses) = xlsx_of(&fixture).map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("SequenceIntoXlsx: {error}"))))?;
        let mut outcome = IoOutcome::clean(IoPayload::Binary(<XlsxSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&table)));
        outcome.diagnostics = diagnostics(&losses);
        Ok(outcome)
    }
}

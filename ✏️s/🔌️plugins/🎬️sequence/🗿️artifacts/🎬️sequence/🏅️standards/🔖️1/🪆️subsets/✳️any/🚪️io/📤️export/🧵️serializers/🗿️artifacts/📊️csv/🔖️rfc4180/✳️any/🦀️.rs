//! 🚪️ sequence -> csv. One step table row per step through the stdio csv snapshot; anything it cannot hold is a warning.

use crate::SequenceSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_framework_value::{ValueError, ValueRefusalKind};
use crate::standards::v1::subsets::any::io::exchange::{csv_of, diagnostics};
use semio_s_artifact_stdio_csv::CsvSnapshot;

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

pub struct SequenceIntoCsv;

impl Serializer<SequenceSnapshot> for SequenceIntoCsv {
    const INTO: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &SequenceSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let fixture = from.try_to_host_snapshot().map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::UnsupportedOwner, format!("SequenceIntoCsv: {error}"))))?;
        let (csv, losses) = csv_of(&fixture);
        let mut outcome = IoOutcome::clean(IoPayload::Binary(<CsvSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&csv)));
        outcome.diagnostics = diagnostics(&losses);
        Ok(outcome)
    }
}

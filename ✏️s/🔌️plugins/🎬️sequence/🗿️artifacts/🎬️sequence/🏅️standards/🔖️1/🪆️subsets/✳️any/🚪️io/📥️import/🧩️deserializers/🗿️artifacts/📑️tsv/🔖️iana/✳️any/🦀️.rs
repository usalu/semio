//! 🚪️ sequence <- tsv. Reads the step table through the stdio tsv snapshot; anything it cannot hold is a warning.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, host_of_tsv};
use crate::SequenceSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_tsv::TsvSnapshot;

pub const TSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };

pub struct TsvIntoSequence;

impl Deserializer<SequenceSnapshot> for TsvIntoSequence {
    const FROM: Dialect = TSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<SequenceSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, "TsvIntoSequence: expected a binary tsv payload".to_string())));
        };
        let table = <TsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| IoError::from_value_error(match error.into_value_error() { Ok(error) => error.under("TsvIntoSequence"), Err(error) => ValueError::new(ValueRefusalKind::InvariantViolated, format!("TsvIntoSequence: in-memory decode reported a transport failure: {error}")) }))?;
        let (host, losses) = host_of_tsv(&table).map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("TsvIntoSequence: {error}"))))?;
        let mut outcome = IoOutcome::clean(SequenceSnapshot::from_host_snapshot(host));
        outcome.diagnostics = diagnostics(&losses);
        Ok(outcome)
    }
}

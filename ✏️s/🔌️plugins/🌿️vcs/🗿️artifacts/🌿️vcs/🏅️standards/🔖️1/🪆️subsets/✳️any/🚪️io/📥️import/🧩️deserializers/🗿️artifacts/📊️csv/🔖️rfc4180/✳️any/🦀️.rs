//! 🌿️ vcs ← csv — the record table by header name, any column order; see [`merge_vcs_table`].

use crate::standards::v1::subsets::any::io::table::{merge_vcs_table, vcs_table_diagnostic};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{Deserializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with;
use semio_s_artifact_stdio_csv::CsvSnapshot;

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

fn record_rows(csv: CsvSnapshot) -> Vec<Vec<String>> {
    csv.records.into_iter().map(|record| record.fields.into_iter().map(|field| field.value).collect()).collect()
}

/// 📖️ The rows of a csv file.
pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    record_rows(decode_csv_with(text, true))
}

pub struct CsvIntoVcs;

impl Deserializer<VcsSnapshot> for CsvIntoVcs {
    const FROM: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<VcsSnapshot> {
        let error = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("CsvIntoVcs: {message}")));
        let IoPayload::Binary(bytes) = payload else {
            return Err(error("expected a binary csv payload".into()));
        };
        let rows = record_rows(<CsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|e| error(e.to_string()))?);
        let (value, issues) = merge_vcs_table(&VcsSnapshot::default(), &rows).map_err(|e| error(e.to_string()))?;
        Ok(IoOutcome { value, diagnostics: issues.iter().map(vcs_table_diagnostic).collect() })
    }
}

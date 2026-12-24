//! 📊️ curation → csv — the curated table (RFC 4180, header row 1). The stock catalogue is not held and is reported.
use crate::standards::v1::subsets::any::io::tables::{catalogue_left_out, curated_table, TableIssue};
use crate::CurationSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_csv::schema::snapshot::{CsvField, CsvRecord};
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv;
use semio_s_artifact_stdio_csv::CsvSnapshot;

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

/// 📤️ The csv text of the curated table and what it leaves out.
pub fn serialize(snapshot: &CurationSnapshot) -> (String, Vec<TableIssue>) {
    let records = curated_table(snapshot).into_iter().map(|row| CsvRecord { fields: row.into_iter().map(|value| CsvField { value, quoted: false }).collect() }).collect();
    (encode_csv(&CsvSnapshot { records, ..CsvSnapshot::default() }), catalogue_left_out(snapshot).into_iter().collect())
}

pub struct CurationIntoCsv;

impl Serializer<CurationSnapshot> for CurationIntoCsv {
    const INTO: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &CurationSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (text, issues) = serialize(from);
        Ok(IoOutcome { value: IoPayload::Text(text), diagnostics: issues.iter().map(TableIssue::diagnostic).collect() })
    }
}

//! 🌿️ vcs → csv — the record table, written by stdio's csv codec.

use crate::standards::v1::subsets::any::io::table::{vcs_table, vcs_table_diagnostic};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_csv::schema::snapshot::{CsvField, CsvRecord};
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv;
use semio_s_artifact_stdio_csv::{CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

fn csv_snapshot(rows: &[Vec<String>]) -> CsvSnapshot {
    let records = rows.iter().map(|row| CsvRecord { fields: row.iter().map(|value| CsvField { value: value.clone(), quoted: false }).collect() }).collect();
    CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: true, records }
}

/// ✍️ The csv file of the rows.
pub fn csv_text(rows: &[Vec<String>]) -> String {
    encode_csv(&csv_snapshot(rows))
}

pub struct VcsIntoCsv;

impl Serializer<VcsSnapshot> for VcsIntoCsv {
    const INTO: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &VcsSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (rows, issues) = vcs_table(from);
        let value = IoPayload::Binary(<CsvSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&csv_snapshot(&rows)));
        Ok(IoOutcome { value, diagnostics: issues.iter().map(vcs_table_diagnostic).collect() })
    }
}

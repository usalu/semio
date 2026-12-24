//! 📑️ curation → tsv — the curated table (IANA TSV, header row 1). Tabs and line breaks in a cell and the left-out stock are reported.
use crate::standards::v1::subsets::any::io::tables::{catalogue_left_out, curated_table, unquoted_table, TableIssue};
use crate::CurationSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::{decode_tsv, encode_tsv};

pub const TSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };

/// 📤️ The tsv text of the curated table and what it changes or leaves out.
pub fn serialize(snapshot: &CurationSnapshot) -> (String, Vec<TableIssue>) {
    let (records, mut issues) = unquoted_table(curated_table(snapshot));
    issues.extend(catalogue_left_out(snapshot));
    let mut grid = decode_tsv("");
    grid.records = records;
    grid.trailing_newline = true;
    (encode_tsv(&grid), issues)
}

pub struct CurationIntoTsv;

impl Serializer<CurationSnapshot> for CurationIntoTsv {
    const INTO: Dialect = TSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &CurationSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (text, issues) = serialize(from);
        Ok(IoOutcome { value: IoPayload::Text(text), diagnostics: issues.iter().map(TableIssue::diagnostic).collect() })
    }
}

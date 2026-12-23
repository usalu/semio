//! 🌿️ vcs → tsv — the record table, written by stdio's tsv codec; tabs and line breaks, which tsv cannot hold, become spaces and are reported.

use crate::standards::v1::subsets::any::io::table::{vcs_table, vcs_table_diagnostic};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use crate::standards::v1::subsets::any::io::table::{VcsTableIssue, VCS_RECORD_COLUMNS};
use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::encode_tsv;
use semio_s_artifact_stdio_tsv::TsvSnapshot;

pub const TSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };

fn tsv_snapshot(rows: &[Vec<String>]) -> (TsvSnapshot, Vec<VcsTableIssue>) {
    let mut issues = Vec::new();
    let records = rows
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(at, value)| {
                    if value.contains(['\t', '\n', '\r']) {
                        issues.push(VcsTableIssue::ControlCharacter { column: VCS_RECORD_COLUMNS[at].into() });
                    }
                    value.replace("\r\n", " ").replace(['\t', '\n', '\r'], " ")
                })
                .collect()
        })
        .collect();
    (TsvSnapshot { records, trailing_newline: true, ..Default::default() }, issues)
}

/// ✍️ The tsv file of the rows, with the cells that had to be changed.
pub fn tsv_text(rows: &[Vec<String>]) -> (String, Vec<VcsTableIssue>) {
    let (snapshot, issues) = tsv_snapshot(rows);
    (encode_tsv(&snapshot), issues)
}

pub struct VcsIntoTsv;

impl Serializer<VcsSnapshot> for VcsIntoTsv {
    const INTO: Dialect = TSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &VcsSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (rows, mut issues) = vcs_table(from);
        let (snapshot, replaced) = tsv_snapshot(&rows);
        issues.extend(replaced);
        let value = IoPayload::Binary(<TsvSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snapshot));
        Ok(IoOutcome { value, diagnostics: issues.iter().map(vcs_table_diagnostic).collect() })
    }
}

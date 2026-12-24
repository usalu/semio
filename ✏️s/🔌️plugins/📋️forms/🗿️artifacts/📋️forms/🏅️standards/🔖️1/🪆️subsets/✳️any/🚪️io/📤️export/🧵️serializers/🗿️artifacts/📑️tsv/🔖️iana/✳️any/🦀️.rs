//! 📋️ forms -> tsv — the definition table (`tables::definition_rows`); tabs and line breaks inside a cell become spaces, each
//! reported as a warning (`IoFidelity::Lossy`).
use semio_s_artifact_forms_forms_snapshot::FormsSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use crate::standards::v1::subsets::any::io::tables::{self, definition_rows};
use semio_s_artifact_stdio_tsv::TsvSnapshot;

pub const TSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };

pub struct FormsIntoTsv;

impl Serializer<FormsSnapshot> for FormsIntoTsv {
    const INTO: Dialect = TSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &FormsSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut diagnostics = Vec::new();
        let records = definition_rows(from)
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                row.into_iter()
                    .map(|cell| {
                        if !cell.contains(['\t', '\n', '\r']) {
                            return cell;
                        }
                        diagnostics.push(tables::warning(format!("row {}: tsv cannot hold tabs or line breaks; they became spaces", index + 1)));
                        cell.replace(['\t', '\n', '\r'], " ")
                    })
                    .collect()
            })
            .collect();
        let tsv = TsvSnapshot { records, trailing_newline: true, ..TsvSnapshot::default() };
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&tsv)), diagnostics })
    }
}

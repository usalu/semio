//! 📑 curation ← tsv — a curated table read by header name. The file holds no stock, so the rebuilt document has none; the editor merges the rows into its own stock.
use crate::standards::v1::subsets::any::io::tables::{snapshot_of, CurationTables, TableIssue};
use crate::CurationSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::decode_tsv;

pub const TSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };

/// 📥️ The tables of a tsv file.
pub fn tables(text: &str) -> CurationTables {
    CurationTables { curated: decode_tsv(text).records, stock: None, issues: Vec::new() }
}

pub struct TsvIntoCuration;

impl Deserializer<CurationSnapshot> for TsvIntoCuration {
    const FROM: Dialect = TSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<CurationSnapshot> {
        let IoPayload::Text(text) = payload else {
            return Err(IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "TsvIntoCuration: expected a text tsv payload".to_string())));
        };
        let (value, issues) = snapshot_of(&tables(text));
        Ok(IoOutcome { value, diagnostics: issues.iter().map(TableIssue::diagnostic).collect() })
    }
}

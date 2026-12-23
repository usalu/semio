//! 🌿️ vcs ← tsv — the record table by header name, any column order; see [`merge_vcs_table`].

use crate::standards::v1::subsets::any::io::table::{merge_vcs_table, vcs_table_diagnostic};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{Deserializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::decode_tsv;
use semio_s_artifact_stdio_tsv::TsvSnapshot;

pub const TSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };

/// 📖️ The rows of a tsv file.
pub fn tsv_rows(text: &str) -> Vec<Vec<String>> {
    decode_tsv(text).records
}

pub struct TsvIntoVcs;

impl Deserializer<VcsSnapshot> for TsvIntoVcs {
    const FROM: Dialect = TSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<VcsSnapshot> {
        let error = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("TsvIntoVcs: {message}")));
        let IoPayload::Binary(bytes) = payload else {
            return Err(error("expected a binary tsv payload".into()));
        };
        let rows = <TsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|e| error(e.to_string()))?.records;
        let (value, issues) = merge_vcs_table(&VcsSnapshot::default(), &rows).map_err(|e| error(e.to_string()))?;
        Ok(IoOutcome { value, diagnostics: issues.iter().map(vcs_table_diagnostic).collect() })
    }
}

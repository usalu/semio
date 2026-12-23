//! 🌿️ vcs ← xlsx — the first worksheet as the record table; see [`merge_vcs_table`].

use crate::standards::v1::subsets::any::io::table::{merge_vcs_table, vcs_table_diagnostic};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{Deserializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::text_sheets;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;

pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

/// 📖️ The rows of the first worksheet.
pub fn xlsx_rows(xlsx: &XlsxSnapshot) -> Result<Vec<Vec<String>>, String> {
    let workbook = xlsx.project_workbook().map_err(|e| e.to_string())?;
    text_sheets(&workbook).into_iter().next().map(|sheet| sheet.rows).ok_or_else(|| "the workbook has no worksheet".to_string())
}

pub struct XlsxIntoVcs;

impl Deserializer<VcsSnapshot> for XlsxIntoVcs {
    const FROM: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<VcsSnapshot> {
        let error = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("XlsxIntoVcs: {message}")));
        let IoPayload::Binary(bytes) = payload else {
            return Err(error("expected a binary xlsx payload".into()));
        };
        let xlsx = <XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|e| error(e.to_string()))?;
        let rows = xlsx_rows(&xlsx).map_err(error)?;
        let (value, issues) = merge_vcs_table(&VcsSnapshot::default(), &rows).map_err(|e| error(e.to_string()))?;
        Ok(IoOutcome { value, diagnostics: issues.iter().map(vcs_table_diagnostic).collect() })
    }
}

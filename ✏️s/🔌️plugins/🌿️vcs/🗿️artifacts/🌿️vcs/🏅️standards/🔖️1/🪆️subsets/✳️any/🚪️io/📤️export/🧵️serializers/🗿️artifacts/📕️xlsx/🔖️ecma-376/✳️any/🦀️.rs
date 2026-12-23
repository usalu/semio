//! 🌿️ vcs → xlsx — the record table on a `Vcs` worksheet, built by stdio's text workbook.

use crate::standards::v1::subsets::any::io::table::{vcs_table, vcs_table_diagnostic};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::{build_text_xlsx, XlsxTextSheet};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;

pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

/// ✍️ The workbook of the rows.
pub fn xlsx_workbook(rows: Vec<Vec<String>>) -> XlsxSnapshot {
    build_text_xlsx(&[XlsxTextSheet { name: "Vcs".into(), rows }])
}

pub struct VcsIntoXlsx;

impl Serializer<VcsSnapshot> for VcsIntoXlsx {
    const INTO: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &VcsSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (rows, issues) = vcs_table(from);
        let value = IoPayload::Binary(<XlsxSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&xlsx_workbook(rows)));
        Ok(IoOutcome { value, diagnostics: issues.iter().map(vcs_table_diagnostic).collect() })
    }
}

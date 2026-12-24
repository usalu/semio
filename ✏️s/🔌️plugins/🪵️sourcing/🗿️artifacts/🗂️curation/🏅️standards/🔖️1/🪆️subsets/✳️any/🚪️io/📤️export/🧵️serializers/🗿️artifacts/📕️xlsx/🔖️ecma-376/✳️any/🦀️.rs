//! 📕️ curation → xlsx — the worksheets `curated` and `stock`. Only free-form mesh geometry is not held; it is reported.
use crate::standards::v1::subsets::any::io::tables::{curated_table, stock_table, TableIssue, CURATED_SHEET, STOCK_SHEET};
use crate::CurationSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::{build_text_xlsx, XlsxTextSheet};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;

pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

/// 📤️ The two-sheet workbook and what it cannot hold.
pub fn serialize(snapshot: &CurationSnapshot) -> (XlsxSnapshot, Vec<TableIssue>) {
    let (stock, issues) = stock_table(snapshot);
    (build_text_xlsx(&[XlsxTextSheet { name: CURATED_SHEET.into(), rows: curated_table(snapshot) }, XlsxTextSheet { name: STOCK_SHEET.into(), rows: stock }]), issues)
}

/// 📦️ The real `.xlsx` package bytes.
pub fn serialize_raw_bytes(snapshot: &CurationSnapshot) -> Result<(Vec<u8>, Vec<TableIssue>), semio_framework_value::ValueError> {
    let (workbook, issues) = serialize(snapshot);
    let bytes = encode_xlsx(&workbook).map_err(|error| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("curation->xlsx: {error}")))?;
    Ok((bytes, issues))
}

pub struct CurationIntoXlsx;

impl Serializer<CurationSnapshot> for CurationIntoXlsx {
    const INTO: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &CurationSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (workbook, issues) = serialize(from);
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&workbook)), diagnostics: issues.iter().map(TableIssue::diagnostic).collect() })
    }
}

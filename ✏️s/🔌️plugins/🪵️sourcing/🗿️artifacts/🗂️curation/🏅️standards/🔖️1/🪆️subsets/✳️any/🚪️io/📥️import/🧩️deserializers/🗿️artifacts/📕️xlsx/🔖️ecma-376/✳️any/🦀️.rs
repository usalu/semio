//! 📕️ curation ← xlsx — the worksheet `curated` (else the first one) and, when present, `stock`; other worksheets are reported.
use crate::standards::v1::subsets::any::io::tables::{snapshot_of, CurationTables, TableIssue, TableProblem, CURATED_SHEET, STOCK_SHEET};
use crate::CurationSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::text_sheets;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;

pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

fn refused(message: impl std::fmt::Display) -> semio_framework_value::ValueError {
    semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("curation<-xlsx: {message}"))
}

/// 📖️ The tables of a projected workbook.
pub fn workbook_tables(workbook: &XlsxSnapshot) -> Result<CurationTables, semio_framework_value::ValueError> {
    let sheets = text_sheets(&workbook.project_workbook().map_err(refused)?);
    let named = |name: &str| sheets.iter().position(|sheet| sheet.name.eq_ignore_ascii_case(name));
    let stock = named(STOCK_SHEET);
    let curated = named(CURATED_SHEET).or_else(|| (0..sheets.len()).find(|index| Some(*index) != stock)).ok_or_else(|| refused("the workbook has no worksheet for the curation"))?;
    let issues = sheets.iter().enumerate().filter(|(index, _)| *index != curated && Some(*index) != stock).map(|(_, sheet)| TableIssue { sheet: CURATED_SHEET, row: None, problem: TableProblem::IgnoredSheet(sheet.name.clone()) }).collect();
    Ok(CurationTables { curated: sheets[curated].rows.clone(), stock: stock.map(|index| sheets[index].rows.clone()), issues })
}

/// 📥️ The tables of real `.xlsx` package bytes.
pub fn tables(bytes: &[u8]) -> Result<CurationTables, semio_framework_value::ValueError> {
    workbook_tables(&decode_xlsx(bytes).map_err(refused)?)
}

pub struct XlsxIntoCuration;

impl Deserializer<CurationSnapshot> for XlsxIntoCuration {
    const FROM: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<CurationSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(IoError::from_value_error(refused("expected a binary xlsx payload")));
        };
        let workbook = <XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| IoError::from_value_error(refused(error)))?;
        let (value, issues) = snapshot_of(&workbook_tables(&workbook).map_err(IoError::from_value_error)?);
        Ok(IoOutcome { value, diagnostics: issues.iter().map(TableIssue::diagnostic).collect() })
    }
}

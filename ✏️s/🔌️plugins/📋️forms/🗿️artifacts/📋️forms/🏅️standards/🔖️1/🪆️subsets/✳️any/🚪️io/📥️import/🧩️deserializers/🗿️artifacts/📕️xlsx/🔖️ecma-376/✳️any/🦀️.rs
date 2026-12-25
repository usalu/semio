//! 📋️ forms <- xlsx — the Questions and Responses sheets (`tables::merge_grids` into an empty form); what the file cannot carry is reported as
//! warnings (`IoFidelity::Lossy`).
use crate::standards::v1::subsets::any::io::tables;
use semio_s_artifact_forms_forms_snapshot::FormsSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::text_sheets;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

pub struct XlsxIntoForms;

impl Deserializer<FormsSnapshot> for XlsxIntoForms {
    const FROM: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<FormsSnapshot> {
        let invalid = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message));
        let IoPayload::Binary(bytes) = payload else {
            return Err(invalid("XlsxIntoForms: expected a binary xlsx payload".to_string()));
        };
        let workbook = <semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(error.to_string()))?;
        let workbook = workbook.project_workbook().map_err(|error| invalid(error.to_string()))?;
        let grids: Vec<_> = text_sheets(&workbook).into_iter().map(|sheet| (sheet.name, sheet.rows)).collect();
        tables::imported_snapshot(tables::merge_grids(&FormsSnapshot::default(), &grids))
    }
}

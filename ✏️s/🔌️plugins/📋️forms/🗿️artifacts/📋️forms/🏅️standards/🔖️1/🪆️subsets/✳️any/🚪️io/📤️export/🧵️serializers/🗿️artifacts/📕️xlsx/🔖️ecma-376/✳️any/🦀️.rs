//! 📋️ forms -> xlsx — the definition and responses tables as the `Questions` and `Responses` sheets of inline-string cells; stdio's
//! text workbook builder turns them into the authoritative OPC XML parts and stdio's xlsx codec writes them.
//!
//! 🔖 `IoFidelity::Lossy`: the form title and the label and kind each submission was answered under have no column.
use semio_s_artifact_forms_forms_snapshot::FormsSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use crate::standards::v1::subsets::any::io::tables::{definition_rows, response_table, DEFINITION_SHEET, RESPONSES_SHEET};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::{build_text_xlsx, XlsxTextSheet};

pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

pub struct FormsIntoXlsx;

impl Serializer<FormsSnapshot> for FormsIntoXlsx {
    const INTO: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &FormsSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let sheets = [XlsxTextSheet { name: DEFINITION_SHEET.into(), rows: definition_rows(from) }, XlsxTextSheet { name: RESPONSES_SHEET.into(), rows: response_table(from).0 }];
        Ok(IoOutcome::clean(IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&build_text_xlsx(&sheets)))))
    }
}

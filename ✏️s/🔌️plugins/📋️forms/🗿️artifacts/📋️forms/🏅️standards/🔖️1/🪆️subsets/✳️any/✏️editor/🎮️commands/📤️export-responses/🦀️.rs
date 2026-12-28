//! 📤️ Download immutable submissions as JSON, CSV or an XLSX workbook.
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::standards::v1::subsets::any::io::text::snapshot::response::export::{ResponseExport, ResponseExportOutput};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-responses")]
pub struct ExportResponses { pub format: String }

pub fn handle(payload: &ExportResponses, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let mut export = ResponseExport::new(&payload.format, &doc.snapshot.definition).map_err(Fault::from)?;
    loop {
        if let Some(output) = export.advance(&doc.snapshot.responses) { return download(payload, doc.snapshot, output); }
    }
}

/// 📕️ One worksheet of inline-string cells: nothing in it is stored as a formula.
pub fn workbook(rows: &[Vec<String>]) -> Result<Vec<u8>, Fault> {
    let cells = rows.iter().enumerate().flat_map(|(row, values)| values.iter().enumerate().filter(|(_, value)| !value.is_empty()).map(move |(col, value)| XlsxCell { row: row as u32 + 1, col: col as u32, value: XlsxCellValue::InlineString(value.clone()) })).collect();
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Responses".into(), cells }], shared_strings: Vec::new() });
    semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&snapshot).map_err(|_| Fault::from("forms-export-xlsx-failed"))
}

pub fn download(payload: &ExportResponses, snapshot: &FormsSnapshot, output: ResponseExportOutput) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let (mime, data, encoding) = match (payload.format.as_str(), output) {
        ("json", ResponseExportOutput::Text(data)) => ("application/json", data, None),
        ("csv", ResponseExportOutput::Text(data)) => ("text/csv;charset=utf-8", data, None),
        ("xlsx", ResponseExportOutput::Table(rows)) => ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", semio_framework_io_base64::base64_standard_encode(&workbook(&rows)?), Some(semio_plugin::kernel::MEDIA_EXPORT_BASE64_ENCODING.to_string())),
        _ => return Err(Fault::from("forms-export-format-invalid")),
    };
    Ok(Emit::effect(Effect::DownloadMediaExport { filename: format!("{}.responses.{}", snapshot.id, payload.format), mime_type: mime.into(), data, encoding }))
}

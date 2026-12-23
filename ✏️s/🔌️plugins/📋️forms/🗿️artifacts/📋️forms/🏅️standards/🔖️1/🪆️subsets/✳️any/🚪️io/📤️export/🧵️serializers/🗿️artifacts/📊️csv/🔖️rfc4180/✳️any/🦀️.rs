//! 📋️ forms -> csv — the question grid: a header row, then one row per question
//! (`id`/`stepId`/`label`/`kind`/`required`/`options`/`rows`) in step order, written by stdio's own RFC 4180 codec.
//! An option list reads `value=label|label`; `\\` escapes `|`, `=` and itself. Cells a spreadsheet would run as a formula
//! are prefixed with an apostrophe.
//!
//! 🔖 `IoFidelity::Lossy`: step titles, logic, rules and results have no column — the document itself travels as json,
//! txt or zip.

use semio_s_artifact_forms_forms_definition::standards::v1::subsets::any::io::text::snapshot::response::export::safe_cell;
use semio_s_artifact_forms_forms_snapshot::FormsSnapshot;
use semio_s_artifact_forms_forms_snapshot::{forms_steps, FormQuestionOption};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_csv::{CsvField, CsvRecord, CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

fn field(value: String) -> CsvField {
    CsvField { value, quoted: false }
}

/// 🏷️ The question grid columns, in order.
pub const QUESTION_COLUMNS: [&str; 7] = ["id", "stepId", "label", "kind", "required", "options", "rows"];

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('|', "\\|").replace('=', "\\=")
}

fn option_cell(options: Option<Vec<FormQuestionOption>>) -> String {
    options.into_iter().flatten().map(|option| if option.value == option.label { escape(&option.label) } else { format!("{}={}", escape(&option.value), escape(&option.label)) }).collect::<Vec<_>>().join("|")
}

/// 📋️ The question grid rows, header first — shared by the csv and xlsx exports.
pub fn question_grid(from: &FormsSnapshot) -> Vec<Vec<String>> {
    let mut rows = vec![QUESTION_COLUMNS.into_iter().map(String::from).collect()];
    for step in forms_steps(from) {
        for block in &step.blocks {
            rows.push(vec![block.id.clone(), step.id.clone(), block.label.clone(), block.kind.clone(), block.required.map(|value| value.to_string()).unwrap_or_default(), option_cell(block.options.clone()), option_cell(block.rows.clone())]);
        }
    }
    rows
}

pub struct FormsIntoCsv;

impl Serializer<FormsSnapshot> for FormsIntoCsv {
    const INTO: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &FormsSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let records = question_grid(from).into_iter().map(|row| CsvRecord { fields: row.into_iter().map(safe_cell).map(field).collect() }).collect();
        let csv = CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: true, records };
        Ok(IoOutcome::clean(IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&csv))))
    }
}



//! 📑️ Programme brief: the program as a semio `document`. Export only; prose cannot be read back into registers.

use super::{warning, word};
use crate::standards::v1::subsets::any::schema::kernel::QuantitySpec;
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_stdio_semio_document_snapshot::schema::snapshot::{DocBlock, DocRun, DocTableCell, DocTableRow, SemioDocumentSnapshot};

struct Labels {
    brief: &'static str,
    rooms: &'static str,
    adjacencies: &'static str,
    room_columns: [&'static str; 5],
    adjacency_columns: [&'static str; 4],
    register_columns: [&'static str; 4],
}

const EN: Labels = Labels {
    brief: "Project",
    rooms: "Rooms and areas",
    adjacencies: "Adjacencies",
    room_columns: ["Code", "Name", "Kind", "Level", "Area"],
    adjacency_columns: ["Name", "From", "To", "Kind"],
    register_columns: ["Name", "Status", "Priority", "Description"],
};
const DE: Labels = Labels {
    brief: "Projekt",
    rooms: "Räume und Flächen",
    adjacencies: "Nachbarschaften",
    room_columns: ["Kennung", "Name", "Art", "Geschoss", "Fläche"],
    adjacency_columns: ["Name", "Von", "Nach", "Art"],
    register_columns: ["Name", "Status", "Priorität", "Beschreibung"],
};

fn heading(level: u8, text: &str) -> DocBlock {
    DocBlock::Heading { level, style_id: None, runs: vec![DocRun::plain(text)] }
}

fn table<const N: usize>(columns: [&str; N], rows: impl IntoIterator<Item = [String; N]>) -> DocBlock {
    let row = |cells: [String; N]| DocTableRow { cells: cells.into_iter().map(|cell| DocTableCell { blocks: vec![DocBlock::paragraph(cell)] }).collect() };
    DocBlock::Table { rows: std::iter::once(row(columns.map(String::from))).chain(rows.into_iter().map(row)).collect() }
}

fn area(quantity: &QuantitySpec) -> String {
    let bands = [("min", quantity.min), ("target", quantity.target), ("max", quantity.max)];
    let written = bands.iter().filter_map(|(band, number)| number.map(|number| format!("{band} {number} {}", quantity.unit).trim_end().to_string())).collect::<Vec<_>>();
    written.join(", ")
}

fn field<'a>(value: &'a DslValue, name: &str) -> Option<&'a DslValue> {
    let DslValue::Object(fields) = value else { return None };
    fields.iter().find(|(key, _)| key == name).map(|(_, value)| value)
}

fn text_of(value: Option<&DslValue>) -> String {
    match value {
        Some(DslValue::String(text)) => text.clone(),
        Some(value) => match field(value, "text") {
            Some(DslValue::String(text)) => text.clone(),
            _ => String::new(),
        },
        None => String::new(),
    }
}

/// 📤️ The project texts, the room schedule, the adjacencies and the name, status, priority and description of every other register row.
pub fn export(program: &ProgramSnapshot) -> (SemioDocumentSnapshot, Vec<Diagnostic>) {
    let labels = if program.meta.locale.starts_with("de") { &DE } else { &EN };
    let mut blocks = Vec::new();
    if !program.meta.title.is_empty() {
        blocks.push(heading(1, &program.meta.title));
    }
    blocks.push(heading(2, labels.brief));
    let project = &program.project;
    let texts = [&project.brief_summary.text, &project.problem_statement.text, &project.vision.text, &project.mission.text];
    blocks.extend(texts.into_iter().filter(|text| !text.is_empty()).map(|text| DocBlock::paragraph(text.clone())));
    if !program.elements.is_empty() {
        blocks.push(heading(2, labels.rooms));
        blocks.push(table(labels.room_columns, program.elements.iter().map(|element| [element.code.clone(), element.header.name.clone(), word(&element.kind), element.level.clone().unwrap_or_default(), area(&element.area)])));
    }
    let name_of = |id: &str| program.elements.iter().find(|element| element.header.id.0 == id).map_or_else(|| id.to_string(), |element| element.header.name.clone());
    if !program.adjacencies.is_empty() {
        blocks.push(heading(2, labels.adjacencies));
        blocks.push(table(labels.adjacency_columns, program.adjacencies.iter().map(|adjacency| [adjacency.header.name.clone(), name_of(&adjacency.element_a_id.0), name_of(&adjacency.element_b_id.0), word(&adjacency.kind)])));
    }
    if let DslValue::Object(fields) = program.to_value() {
        for (register, value) in fields {
            let DslValue::Array(rows) = value else { continue };
            if rows.is_empty() || matches!(register.as_str(), "elements" | "adjacencies") {
                continue;
            }
            blocks.push(heading(2, &register));
            blocks.push(table(
                labels.register_columns,
                rows.iter().map(|row| {
                    let header = field(row, "header").unwrap_or(row);
                    ["name", "status", "priority", "description"].map(|name| text_of(field(header, name)))
                }),
            ));
        }
    }
    let diagnostics = vec![warning("architect.program.document.fields-dropped", "the brief carries project texts, rooms, adjacencies and each register row's name, status, priority and description; every other field is not carried")];
    (SemioDocumentSnapshot { blocks, ..SemioDocumentSnapshot::default() }, diagnostics)
}

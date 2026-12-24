//! 🕸️ Typed conversion edges of `s.architect.program@1/*`: the semio hubs `table` (room and area schedule), `document`
//! (programme brief), `graph` (adjacencies) and `model` (spaces), plus the file formats the program writes and reads.
//! Areas, volumes, heights and occupancies travel as the numbers and unit strings the program holds; nothing is converted.

#[path = "📑️document/🦀️.rs"]
pub mod document;
#[path = "🕸️graph/🦀️.rs"]
pub mod graph;
#[path = "🏛️model/🦀️.rs"]
pub mod model;
#[path = "📊️table/🦀️.rs"]
pub mod table;

use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
use crate::standards::v1::subsets::any::schema::kernel::{EntityHeader, EntityId, QuantitySpec};
use crate::standards::v1::subsets::any::schema::registers::{ProgramElement, ProgramElementKind};
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserialize_dsl_txt, deserializer_entry, serialize_dsl_txt, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use std::sync::OnceLock;

/// 🏛️ The program's own dialect.
pub const PROGRAM_DIALECT: Dialect = Dialect { artifact_kind: "s.architect.program", standard: StandardId("1"), subset: SubsetId("*") };

const fn format_dialect(artifact_kind: &'static str, standard: &'static str) -> Dialect {
    Dialect { artifact_kind, standard: StandardId(standard), subset: SubsetId("*") }
}

const fn hub_dialect(subset: &'static str) -> Dialect {
    Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId(subset) }
}

fn refused(message: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("s.architect.program io: {message}")))
}

fn warning(code: &'static str, message: impl Into<String>) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), message);
    diagnostic.severity = Severity::Warning;
    diagnostic
}

/// 📇️ Every non-empty part of `program` a projection does not carry, one diagnostic each.
fn dropped_parts(program: &ProgramSnapshot, carried: &[&str], code: &'static str) -> Vec<Diagnostic> {
    let DslValue::Object(fields) = program.to_value() else { return Vec::new() };
    fields
        .into_iter()
        .filter(|(name, _)| !carried.contains(&name.as_str()) && !matches!(name.as_str(), "schema" | "knowledge" | "benchmarks"))
        .filter_map(|(name, value)| match value {
            DslValue::Array(rows) if rows.is_empty() => None,
            DslValue::Array(rows) => Some(warning(code, format!("{name}: {} rows not carried", rows.len()))),
            _ => Some(warning(code, format!("{name}: not carried"))),
        })
        .collect()
}

/// 🔤️ The wire name of a unit enum value.
fn word<T: ToValue>(value: &T) -> String {
    match value.to_value() {
        DslValue::String(word) => word,
        other => format!("{other:?}"),
    }
}

fn parse_word<T: FromValue>(word: &str) -> Option<T> {
    T::from_value(DslValue::String(word.to_string())).ok()
}

/// 🚪️ A program element holding only an identity, a name and a kind.
fn blank_element(id: &str, name: &str, kind: ProgramElementKind) -> ProgramElement {
    ProgramElement {
        header: EntityHeader::new(EntityId(id.to_string()), name),
        code: String::new(),
        kind,
        parent_id: None,
        level: None,
        area: QuantitySpec::default(),
        volume: QuantitySpec::default(),
        height: QuantitySpec::default(),
        occupancy: QuantitySpec::default(),
        function_ids: Vec::new(),
        activity_ids: Vec::new(),
        user_profile_ids: Vec::new(),
        adjacency_ids: Vec::new(),
        quantity_ids: Vec::new(),
        requirement_ids: Vec::new(),
        location_hint: None,
        orientation: None,
        daylight_requirement: None,
        acoustic_class: None,
        security_zone: None,
        flexibility_notes: Vec::new(),
        growth_allocation: None,
        circulation_role: None,
        visibility_level: None,
        adjacency_preferences: Vec::new(),
        environmental_zone: None,
    }
}

fn pack<T: pack::snapshot::ArtifactPack>(value: &T, diagnostics: Vec<Diagnostic>) -> IoResult<IoPayload> {
    Ok(IoOutcome { value: IoPayload::Binary(value.encode_pack()), diagnostics })
}

fn unpack<T: pack::snapshot::ArtifactPack>(payload: &IoPayload) -> Result<T, IoError> {
    let IoPayload::Binary(bytes) = payload else { return Err(refused("expected a binary snapshot payload")) };
    T::decode_pack(bytes).map_err(|error| refused(format!("{error:?}")))
}

fn text_of(payload: &IoPayload) -> Result<&str, IoError> {
    match payload {
        IoPayload::Text(text) => Ok(text),
        IoPayload::Binary(bytes) => std::str::from_utf8(bytes).map_err(refused),
    }
}

macro_rules! serializer {
    ($name:ident, $into:expr, $fidelity:ident, |$program:ident| $body:expr) => {
        pub struct $name;
        impl Serializer<ProgramSnapshot> for $name {
            const INTO: Dialect = $into;
            const FIDELITY: IoFidelity = IoFidelity::$fidelity;
            async fn serialize($program: &ProgramSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
                control.checkpoint().map_err(IoError::from_value_error)?;
                $body
            }
        }
    };
}

macro_rules! deserializer {
    ($name:ident, $from:expr, $fidelity:ident, |$payload:ident| $body:expr) => {
        pub struct $name;
        impl Deserializer<ProgramSnapshot> for $name {
            const FROM: Dialect = $from;
            const FIDELITY: IoFidelity = IoFidelity::$fidelity;
            async fn deserialize($payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ProgramSnapshot> {
                control.checkpoint().map_err(IoError::from_value_error)?;
                $body
            }
        }
    };
}

const JSON: Dialect = format_dialect("s.stdio.json", "rfc8259");
const TXT: Dialect = format_dialect("s.stdio.txt", "utf-8");
const CSV: Dialect = format_dialect("s.stdio.csv", "rfc4180");
const TSV: Dialect = format_dialect("s.stdio.tsv", "iana");
const ZIP: Dialect = format_dialect("s.stdio.zip", "2.0");
const XLSX: Dialect = format_dialect("s.stdio.xlsx", "ecma-376");

const REGISTER_ROWS_LOSS: &str = "the register table carries id, name, status, priority, tags and source of each row; every other field is not carried";

serializer!(ProgramIntoTable, hub_dialect("table"), Lossy, |program| {
    let (table, diagnostics) = table::export(program);
    pack(&table, diagnostics)
});
deserializer!(TableIntoProgram, hub_dialect("table"), Lossy, |payload| table::import(&unpack(payload)?));
serializer!(ProgramIntoDocument, hub_dialect("document"), Lossy, |program| {
    let (document, diagnostics) = document::export(program);
    pack(&document, diagnostics)
});
serializer!(ProgramIntoGraph, hub_dialect("graph"), Lossy, |program| {
    let (graph, diagnostics) = graph::export(program);
    pack(&graph, diagnostics)
});
deserializer!(GraphIntoProgram, hub_dialect("graph"), Lossy, |payload| graph::import(&unpack(payload)?));
serializer!(ProgramIntoModel, hub_dialect("model"), Lossy, |program| {
    let (model, diagnostics) = model::export(program);
    pack(&model, diagnostics)
});
deserializer!(ModelIntoProgram, hub_dialect("model"), Lossy, |payload| model::import(&unpack(payload)?));

serializer!(ProgramIntoJson, JSON, Exact, |program| {
    let bytes = export::json::v_rfc8259::any::serialize_bytes(program).map_err(refused)?;
    Ok(IoOutcome::clean(IoPayload::Text(String::from_utf8(bytes).map_err(refused)?)))
});
deserializer!(JsonIntoProgram, JSON, Exact, |payload| import::json::v_rfc8259::any::deserialize_bytes(text_of(payload)?.as_bytes()).map(IoOutcome::clean).map_err(refused));
serializer!(ProgramIntoTxt, TXT, Exact, |program| serialize_dsl_txt(program));
deserializer!(TxtIntoProgram, TXT, Exact, |payload| deserialize_dsl_txt(payload));
serializer!(ProgramIntoCsv, CSV, Lossy, |program| {
    let bytes = export::csv::v_rfc4180::any::serialize_bytes(program).map_err(refused)?;
    Ok(IoOutcome { value: IoPayload::Text(String::from_utf8(bytes).map_err(refused)?), diagnostics: vec![warning("architect.program.csv.fields-dropped", REGISTER_ROWS_LOSS)] })
});
deserializer!(CsvIntoProgram, CSV, Lossy, |payload| {
    let program = import::csv::v_rfc4180::any::deserialize_bytes(text_of(payload)?.as_bytes()).map_err(refused)?;
    Ok(IoOutcome { value: program, diagnostics: vec![warning("architect.program.csv.fields-missing", REGISTER_ROWS_LOSS)] })
});
serializer!(ProgramIntoTsv, TSV, Lossy, |program| {
    let text = String::from_utf8(export::tsv::v_iana::any::serialize_bytes(program).map_err(refused)?).map_err(refused)?;
    Ok(IoOutcome { value: IoPayload::Text(text), diagnostics: vec![warning("architect.program.tsv.fields-dropped", REGISTER_ROWS_LOSS)] })
});
deserializer!(TsvIntoProgram, TSV, Lossy, |payload| {
    let program = import::tsv::v_iana::any::deserialize_bytes(text_of(payload)?.as_bytes()).map_err(refused)?;
    Ok(IoOutcome { value: program, diagnostics: vec![warning("architect.program.tsv.fields-missing", REGISTER_ROWS_LOSS)] })
});
deserializer!(ZipIntoProgram, ZIP, Semantic, |payload| {
    let IoPayload::Binary(bytes) = payload else { return Err(refused("expected a zip archive")) };
    import::zip::v2_0::any::deserialize_bytes(bytes).map(IoOutcome::clean).map_err(refused)
});
deserializer!(XlsxIntoProgram, XLSX, Lossy, |payload| {
    let IoPayload::Binary(bytes) = payload else { return Err(refused("expected a workbook")) };
    import::xlsx::v_ecma_376::any::deserialize_bytes(bytes).map(IoOutcome::clean).map_err(refused)
});
serializer!(ProgramIntoZip, ZIP, Semantic, |program| Ok(IoOutcome::clean(IoPayload::Binary(export::zip::v2_0::any::serialize_bytes(program).map_err(refused)?))));
serializer!(ProgramIntoXlsx, XLSX, Lossy, |program| {
    let bytes = export::xlsx::v_ecma_376::any::serialize_bytes(program).map_err(refused)?;
    Ok(IoOutcome { value: IoPayload::Binary(bytes), diagnostics: vec![warning("architect.program.xlsx.types-flattened", "nested values are written as JSON text cells and numbers as binary64 cells")] })
});

/// 🧾️ Every conversion edge of the program, in descriptor order.
pub fn entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES
        .get_or_init(|| {
            vec![
                serializer_entry::<ProgramSnapshot, ProgramIntoTable>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, TableIntoProgram>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoDocument>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoGraph>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, GraphIntoProgram>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoModel>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, ModelIntoProgram>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoJson>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, JsonIntoProgram>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoTxt>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, TxtIntoProgram>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoCsv>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, CsvIntoProgram>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoTsv>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, TsvIntoProgram>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoZip>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, ZipIntoProgram>(PROGRAM_DIALECT),
                serializer_entry::<ProgramSnapshot, ProgramIntoXlsx>(PROGRAM_DIALECT),
                deserializer_entry::<ProgramSnapshot, XlsxIntoProgram>(PROGRAM_DIALECT),
            ]
        })
        .as_slice()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

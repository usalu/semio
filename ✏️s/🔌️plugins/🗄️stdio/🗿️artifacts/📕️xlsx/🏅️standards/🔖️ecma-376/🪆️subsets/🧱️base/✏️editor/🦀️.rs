//! 📕️ Xlsx editor (ecma-376/🧱️base) — the first authored `ArtifactEditor` surface for
//! `s.stdio.xlsx@ecma-376/*`. This subset has zero pre-existing document apps, so this is authored
//! fresh against `XlsxSnapshot`'s canonical OPC/XML authority. `🪟️main` renders one windowed A1
//! grid per worksheet, including revision-bound vacancies that insert cells without rebuilding XML.

use crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit;
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::remove_cell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_target_revision;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_vacancy_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::create_array_formula::CreateArrayFormula;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::insert_cell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::edit_rules;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::{xlsx_append_recalculated_caches, xlsx_apply_array_creation, xlsx_with_recalculated_caches};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::set_cell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::update_array_formula::UpdateArrayFormula;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxWorkbook};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::STDIO_XLSX_DOCUMENT_SCHEMA;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::array_formula::{array_formula_bounds, ArrayFormulaGroup};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::array_formula_groups;
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_ui_locale::AppLabels;
use semio_ui_locale::Locale;
use semio_ui_locale::Terminology;

//#region 🔖️Dialect
/// 🪪️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1: the canonical surface-id
/// coordinate for this subset — `s.stdio.xlsx@ecma-376/*`. Duplicated (not imported) from the
/// sibling schema facet's own coordinate: that facet is owned by a different, live peer ticket
/// (26/08/16/FULL-STDIO-ARTIFACT-STANDARDS-CODECS-INFERENCES-AND-MUTATIONS) and, unlike the
/// `🔒️strict`/`🌉️transitional` subsets, `🧱️base`'s own schema module exposes no standalone `pub const
/// DIALECT` to import (only an associated const on its `XlsxAnalyzer` impl) — this ticket's own
/// contract hands the value directly, so it is restated here rather than reached for across the
/// scope boundary.
pub const XLSX_CONTROLLER_ID: &str = "s.stdio.xlsx@ecma-376/*#editor";
pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId("*") };
//#endregion 🔖️Dialect

#[path = "📋️clipboard/🦀️.rs"]
pub mod clipboard;

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete multilingual label set of the XLSX editor surface; the grid axis names and the unknown-body fallback resolve here instead of being picked by locale match.
    pub struct XlsxEditorLabels {
        row: native_en "Row", native_de "Zeile", reuse_en "Row", reuse_de "Zeile";
        column: native_en "Column", native_de "Spalte", reuse_en "Column", reuse_de "Spalte";
        sheets: native_en "Sheets", native_de "Tabellenblätter", reuse_en "Sheets", reuse_de "Tabellenblätter";
        unknown_body: native_en "Unknown body: {body}", native_de "Unbekannter Bereich: {body}", reuse_en "Unknown body: {body}", reuse_de "Unbekannter Bereich: {body}";
    }
}

/// 🗣️ Resolves the editor label set for the session locale in the native terminology.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xlsx_editor_labels(locale: Locale) -> &'static XlsxEditorLabels {
    XlsxEditorLabels::labels(locale, Terminology::Native)
}
//#endregion 🔖️Labels

//#region 🔖️TableProjection
/// 🔢️ The decimal separator a session locale types and reads; `None` is the canonical invariant OOXML spelling used by agents and stored values.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn xlsx_decimal_separator(locale: Option<Locale>) -> char {
    match locale {
        Some(Locale::De) => ',',
        Some(Locale::En) | None => '.',
    }
}

/// 🔢️ Displays one number with the locale's decimal separator; the stored canonical value is never touched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn format_xlsx_number(number: f64, locale: Option<Locale>) -> String {
    format!("{number}").replace('.', &xlsx_decimal_separator(locale).to_string())
}

/// 🔢️ Parses one typed number: only the locale's decimal separator is a decimal mark, so `1,5` is 1.5 in German and plain text in English, while the other locale's separator never silently regroups digits.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn parse_xlsx_number(text: &str, locale: Option<Locale>) -> Option<f64> {
    let separator = xlsx_decimal_separator(locale);
    let foreign = if separator == '.' { ',' } else { '.' };
    if text.contains(foreign) || text.matches(separator).count() > 1 {
        return None;
    }
    let canonical = text.replace(separator, ".");
    canonical.parse::<f64>().ok().filter(|number| number.is_finite())
}

/// 🔤️ Spells literal text so that [`parse_xlsx_cell_value`] reads it back as the same text: text the parser would take for a number, boolean, formula, empty draft or apostrophe literal keeps a leading apostrophe.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn spell_xlsx_text(text: &str, locale: Option<Locale>) -> String {
    match parse_xlsx_cell_value(text, locale) {
        XlsxCellValue::InlineString(literal) if literal == text => text.to_string(),
        _ => format!("'{text}"),
    }
}

/// 🔎 Renders one cell value to display text. `SharedString` resolves against this document's own
/// `workbook.shared_strings` (the typed semantic view's own index-keyed table — never `opc`'s raw
/// XML, see the snapshot module's own doc comment on why the two must stay distinct); an
/// out-of-range index degrades to `"#<index>"` rather than panicking. `Formula` shows its editable
/// `=expr`; its optional computed cache remains separately editable in Details. Numbers use the
/// locale's decimal separator (`None` is the canonical invariant spelling).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn render_xlsx_cell_value(value: &XlsxCellValue, shared_strings: &[String], locale: Option<Locale>) -> String {
    match value {
        XlsxCellValue::Number(n) => format_xlsx_number(*n, locale),
        XlsxCellValue::SharedString(index) => shared_strings.get(*index).map_or_else(|| format!("#{index}"), |text| spell_xlsx_text(text, locale)),
        XlsxCellValue::InlineString(text) => spell_xlsx_text(text, locale),
        XlsxCellValue::Boolean(flag) => flag.to_string(),
        XlsxCellValue::Error(error) => error.clone(),
        XlsxCellValue::Formula { expr, .. } => format!("={expr}"),
        XlsxCellValue::Empty => String::new(),
    }
}

/// ✍️ Parses one spreadsheet cell draft without losing its common value kind. Empty text clears the
/// cell, `=expression` creates a formula, an apostrophe forces literal text, exact booleans retain
/// their type, and only finite complete numbers in the locale's notation become numeric cells
/// (stored canonically, whatever the locale). Shared-string indexing and a formula cache remain
/// available through Details because neither has an unambiguous text spelling.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn parse_xlsx_cell_value(text: &str, locale: Option<Locale>) -> XlsxCellValue {
    if text.is_empty() {
        return XlsxCellValue::Empty;
    }
    if let Some(literal) = text.strip_prefix("'") {
        return XlsxCellValue::InlineString(literal.to_string());
    }
    if let Some(expr) = text.strip_prefix('=') {
        return XlsxCellValue::Formula { expr: expr.to_string(), cached: None };
    }
    if let Some(flag) = parse_xlsx_boolean(text, locale) {
        return XlsxCellValue::Boolean(flag);
    }
    match parse_xlsx_number(text, locale) {
        Some(number) => XlsxCellValue::Number(number),
        None => XlsxCellValue::InlineString(text.to_string()),
    }
}

/// 🔘️ Reads a boolean literal the way Excel does: `TRUE`/`FALSE` in any letter case in every locale, plus the German `WAHR`/`FALSCH` when the input language is German.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_xlsx_boolean(text: &str, locale: Option<Locale>) -> Option<bool> {
    let (truthy, falsy) = if locale == Some(Locale::De) { ("WAHR", "FALSCH") } else { ("TRUE", "FALSE") };
    match () {
        _ if text.eq_ignore_ascii_case("true") || text.eq_ignore_ascii_case(truthy) => Some(true),
        _ if text.eq_ignore_ascii_case("false") || text.eq_ignore_ascii_case(falsy) => Some(false),
        _ => None,
    }
}

/// 🌐️ Rewrites one typed cell draft into the canonical invariant spelling the edit command carries, because the bounded native reducer has no session locale: a number in the input language's notation becomes its invariant number text, and text that only the invariant notation would read as a number stays literal text behind an apostrophe, so `1,5` is 1.5 in German, `1.5` is text in German and `1,5` is text in English whatever path reduces the command.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xlsx_canonical_cell_text(text: &str, locale: &str) -> String {
    let Some(locale) = Locale::parse(locale) else {
        return text.to_string();
    };
    match parse_xlsx_cell_value(text, Some(locale)) {
        XlsxCellValue::Number(number) => format_xlsx_number(number, None),
        XlsxCellValue::Boolean(flag) => if flag { "TRUE" } else { "FALSE" }.to_string(),
        XlsxCellValue::InlineString(literal) if literal == text && parse_xlsx_number(text, None).is_some() => format!("'{text}"),
        _ => text.to_string(),
    }
}

/// 🔐️ Binds a draft to its typed value and the text of its addressed shared-string entry.
pub(crate) fn xlsx_cell_revision(value: &XlsxCellValue, shared_strings: &[String]) -> String {
    use semio_plugin::app::DocumentWindowKit;
    let typed = DocumentWindowKit::text_revision(&semio_s_artifact_stdio_contract::editing::snapshot_edit_source(value));
    match value {
        XlsxCellValue::SharedString(index) => match shared_strings.get(*index) {
            Some(text) => format!("{typed}:{}", DocumentWindowKit::text_revision(text)),
            None => format!("{typed}:missing"),
        },
        _ => typed,
    }
}
//#endregion 🔖️TableProjection

/// 📄️ Creates the blank worksheet opened by a new XLSX editor session.
pub fn new_xlsx_editor_workbook() -> XlsxWorkbook {
    XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() }
}

//#region 🔖️Command
/// ✏️ Revision-bound ordinary cell and array formula commands from the editor grid.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum XlsxEditorCommand {
    SetCell { sheet_name: String, row: u32, column: u32, revision: String, value: String },
    SetArrayFormula { sheet_name: String, row: u32, column: u32, revision: String, value: String, range: String },
    CreateArrayFormula { sheet_name: String, range: String, value: String },
}

impl XlsxEditorCommand {
    pub fn action_id(&self) -> &'static str {
        match self {
            Self::SetCell { .. } => "set-cell",
            Self::SetArrayFormula { .. } => "set-array-formula",
            Self::CreateArrayFormula { .. } => "create-array-formula",
        }
    }
}

pub fn xlsx_cell_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<XlsxEditorCommand, Fault> {
    use semio_s_artifact_stdio_contract::window_kit_required_text_argument as text;
    if action == "create-array-formula" {
        return Ok(XlsxEditorCommand::CreateArrayFormula { sheet_name: text(args, "sheetName")?, range: text(args, "range")?, value: text(args, "value")? });
    }
    let edit = semio_s_artifact_stdio_contract::window_kit_stable_cell_edit(args)?;
    let value = xlsx_canonical_cell_text(&edit.value, &edit.locale);
    let (sheet_name, row, column, revision) = (edit.sheet_name, edit.row, edit.column, edit.revision);
    if action == "set-array-formula" {
        let range = text(args, "range")?;
        Ok(XlsxEditorCommand::SetArrayFormula { sheet_name, row, column, revision, value, range })
    } else {
        Ok(XlsxEditorCommand::SetCell { sheet_name, row, column, revision, value })
    }
}

//#region 🔖️OpBinaryCodec
/// 🎯️ Encodes the shared bounded edit payload with distinct cell and array command kinds.
impl protocol::OpBinary for XlsxEditorCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        fn write_text(out: &mut Vec<u8>, value: &str) {
            store::pack_rt::write_varint_u64(out, value.len() as u64);
            out.extend_from_slice(value.as_bytes());
        }
        let mut out = vec![store::pack_rt::OP_BINARY_FORMAT];
        match self {
            Self::SetCell { sheet_name, row, column, revision, value } | Self::SetArrayFormula { sheet_name, row, column, revision, value, .. } => {
                let range = match self { Self::SetArrayFormula { range, .. } => Some(range), _ => None };
                out.push(u8::from(range.is_some()));
                write_text(&mut out, sheet_name);
                store::pack_rt::write_varint_u64(&mut out, *row as u64);
                store::pack_rt::write_varint_u64(&mut out, *column as u64);
                write_text(&mut out, revision);
                write_text(&mut out, value);
                if let Some(range) = range { write_text(&mut out, range); }
            }
            Self::CreateArrayFormula { sheet_name, range, value } => {
                out.push(2);
                for text in [sheet_name, range, value] { write_text(&mut out, text); }
            }
        }
        Ok(out)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let mut reader = store::ByteReader::new(bytes);
        let malformed = |what: &'static str, offset: usize, detail: String| protocol::ProtocolError::Malformed { what, offset: offset as u64, detail };
        let format = reader.read_u8().map_err(|e| malformed("op format", 0, e.to_string()))?;
        if format != store::pack_rt::OP_BINARY_FORMAT {
            return Err(malformed("op format", 0, format!("unsupported format {format}")));
        }
        let read_number = |reader: &mut store::ByteReader<'_>, what| {
            let value = reader.read_varint_u64().map_err(|error| malformed(what, reader.position(), error.to_string()))?;
            u32::try_from(value).map_err(|error| malformed(what, reader.position(), error.to_string()))
        };
        let read_text = |reader: &mut store::ByteReader<'_>, what| {
            let size = reader.read_varint_u64().map_err(|error| malformed(what, reader.position(), error.to_string()))?;
            let size = usize::try_from(size).map_err(|error| malformed(what, reader.position(), error.to_string()))?;
            let bytes = reader.read_bytes(size).map_err(|error| malformed(what, reader.position(), error.to_string()))?;
            String::from_utf8(bytes.to_vec()).map_err(|error| malformed(what, reader.position(), error.to_string()))
        };
        let kind = reader.read_u8().map_err(|error| malformed("command kind", reader.position(), error.to_string()))?;
        if kind > 2 { return Err(malformed("command kind", 1, format!("unsupported kind {kind}"))); }
        let sheet_name = read_text(&mut reader, "op worksheet")?;
        let command = if kind == 2 {
            Self::CreateArrayFormula { sheet_name, range: read_text(&mut reader, "op array range")?, value: read_text(&mut reader, "op value")? }
        } else {
            let row = read_number(&mut reader, "op row")?;
            let column = read_number(&mut reader, "op column")?;
            let revision = read_text(&mut reader, "op revision")?;
            let value = read_text(&mut reader, "op value")?;
            if kind == 0 { Self::SetCell { sheet_name, row, column, revision, value } }
            else { Self::SetArrayFormula { sheet_name, row, column, revision, value, range: read_text(&mut reader, "op array range")? } }
        };
        if reader.position() != bytes.len() { return Err(malformed("op payload", reader.position(), "trailing data".into())); }
        Ok(command)
    }
}
semio_s_artifact_stdio_contract::snapshot_editing_command_roster!(XlsxEditorCommand, ["set-cell", "set-array-formula", "create-array-formula"]);
//#endregion 🔖️OpBinaryCodec
//#endregion 🔖️Command

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct XlsxEditor;

impl ArtifactEditor for XlsxEditor {
    type Snapshot = XlsxSnapshot;
    type Mutation = XlsxMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<XlsxEditorCommand>;

    const DIALECT: Dialect = XLSX_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_XLSX_DOCUMENT_SCHEMA;

    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        edit_rules::xlsx_edit_fault_notices()
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = XlsxMutation::install_original_history_wire(owners.operation_wire);
            (owners, progress)
        }))
    }

    /// 📂️ Opening a natural file or a document pack is the whole-document LOAD (genesis path), never a history mutation.
    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    const SINGLE_TURN_NATURAL_DECODE: bool = true;

    const PAGED_NATURAL_SOURCE_MAXIMUM_BYTES: u32 = crate::standards::v_ecma_376::subsets::base::io::import::controlled::XLSX_PAGED_NATURAL_SOURCE_MAXIMUM_BYTES;

    fn build_natural_file_decode_owner(bytes: Vec<u8>, contract: semio_plugin::ToolExecutionContract) -> Result<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>, semio_plugin::MediaError> {
        crate::standards::v_ecma_376::subsets::base::io::import::controlled::build_xlsx_natural_decode(bytes, contract, crate::standards::v_ecma_376::subsets::base::io::import::controlled::accept_every_workbook)
    }

    fn admit_natural_file_decode_owner(
        bytes: &mut Option<Vec<u8>>, contract: semio_plugin::ToolExecutionContract,
        owner: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, context: &mut semio_plugin::StepContext<'_>,
    ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        crate::standards::v_ecma_376::subsets::base::io::import::controlled::admit_xlsx_natural_decode(bytes, contract, crate::standards::v_ecma_376::subsets::base::io::import::controlled::accept_every_workbook, owner, context)
    }

    fn admit_paged_natural_file_decode_owner(
        source: &mut Option<semio_plugin::NaturalFilePagedSource>, contract: semio_plugin::ToolExecutionContract,
        owner: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, context: &mut semio_plugin::StepContext<'_>,
    ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        crate::standards::v_ecma_376::subsets::base::io::import::controlled::admit_xlsx_paged_natural_decode(source, contract, crate::standards::v_ecma_376::subsets::base::io::import::controlled::accept_every_workbook, owner, context)
    }

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec {
            format_kind: "s.stdio.xlsx@ecma-376",
            extension: ".xlsx",
            media_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            binary: true,
        })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        crate::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(snapshot)
            .map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes)
            .map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
    }

    semio_s_artifact_stdio_contract::snapshot_details_editor_support! {
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs",
        controller: "s.stdio.xlsx@ecma-376/*#editor",
        artifact_schema: "stdio.xlsx",
        preparation: "stdio-xlsx-base-snapshot-edit",
        bounded_native: true
    }

    fn command_id(command: &Self::Command) -> &'static str {
        semio_s_artifact_stdio_contract::editing::snapshot_editing_command_id(command, XlsxEditorCommand::action_id)
    }

    fn agent_target_revision(_action: &str, args: &semio_framework_value::DslValue, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Option<String>, Fault> {
        xlsx_agent_target_revision(doc.snapshot, args)
    }
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        semio_s_artifact_stdio_contract::editing::snapshot_editing_command_from_action(action, args, |action, args| match action {
            "set-cell" | "set-array-formula" | "create-array-formula" => xlsx_cell_command_from_action(action, args),
            other => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.xlsx.unhandled-action"), format!("unknown xlsx editor action '{other}'"))),
        })
    }

    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some(clipboard::media_type())
    }

    fn clipboard_accepts() -> Vec<semio_plugin::MediaType> {
        clipboard::accepts()
    }

    fn copy_fragment(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        clipboard::copy(doc.snapshot, &interaction.selection(clipboard::CELLS_DOMAIN).ids, XLSX_CONTROLLER_ID)
    }

    fn cut_operations(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Vec<Self::Mutation> {
        clipboard::cut(doc.snapshot, &interaction.selection(clipboard::CELLS_DOMAIN).ids, "stdio.xlsx")
    }

    fn paste_placement(doc: &ArtifactView<'_, Self::Snapshot>, interaction: &semio_plugin::app::InteractionView<'_>, placement: semio_plugin::kernel::PastePlacement) -> semio_plugin::kernel::PastePlacement {
        clipboard::placement(doc.snapshot, &interaction.selection(clipboard::CELLS_DOMAIN).ids, placement)
    }

    fn paste_operations(doc: &ArtifactView<'_, Self::Snapshot>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Vec<Self::Mutation>, semio_plugin::kernel::ClipboardError> {
        clipboard::paste(doc.snapshot, fragment, placement, "stdio.xlsx")
    }

    fn reference_birth() -> Option<fn() -> Result<XlsxSnapshot, Fault>> {
        Some(|| Ok(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(new_xlsx_editor_workbook())))
    }

    /// ✏️ Resolves the rendered worksheet/row/column identity and optimistic revision, then emits
    /// one `XlsxMutation::SetCell`. Stale addresses and revisions return a fault without mutation.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(command) = command else {
            let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) = command else { unreachable!() };
            return <Self as semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot);
        };
        xlsx_set_cell_emit(doc.snapshot, command, None)
    }

    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope { main::operation_progress_scope() }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => {
                let publication_revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
                main::render(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY), publication_revision).and_then(|node| main::with_operation_progress(node, doc.operations(), XLSX_CONTROLLER_ID, view_state.locale)).map(semio_plugin::built_to_component_tree)
            }
            semio_s_artifact_stdio_contract::editing::ARTIFACT_TREE_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.xlsx@ecma-376/*#editor").map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_snapshot_details(
                doc,
                view_state.locale,
                "s.stdio.xlsx@ecma-376/*#editor",
                &semio_plugin::TreeWindows::for_body(view_state, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY),
            )
            .map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(xlsx_editor_labels(view_state.locale).unknown_body.fill(&[("body", body_key)])),
        }
    }
}

/// 🔐️ The token an agent's omitted `set-cell` revision is admitted against: the addressed cell's own token, as its rendered
/// binding carries it; a stale address is refused exactly as the edit itself would refuse it.
pub fn xlsx_agent_target_revision(snapshot: &XlsxSnapshot, args: &semio_framework_value::DslValue) -> Result<Option<String>, Fault> {
    let sheet_name = semio_s_artifact_stdio_contract::window_kit_required_text_argument(Some(args), "sheetName")?;
    let row = semio_s_artifact_stdio_contract::window_kit_required_index_argument(Some(args), "row")?;
    let column = semio_s_artifact_stdio_contract::window_kit_required_index_argument(Some(args), "column")?;
    xlsx_cell_target_revision(snapshot, &sheet_name, row, column).map(Some).map_err(|message| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.xlsx.cell-stale"), message))
}

fn xlsx_set_cell_emit(snapshot: &XlsxSnapshot, command: &XlsxEditorCommand, locale: Option<Locale>) -> Result<Emit<XlsxMutation>, Fault> {
    xlsx_set_cell_command_emit(snapshot, command, locale, "stdio.xlsx")
}

/// 🎨️ Whether the addressed cell element carries a style, so that clearing its content keeps its formatting instead of removing the cell.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn xlsx_cell_is_styled(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellAddress) -> bool {
    cell_address::resolve_xlsx_cell_address(snapshot, address).is_ok_and(|resolved| matches!(resolved.node, semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { attrs, .. } if attrs.iter().any(|attr| attr.name == "s")))
}

pub(crate) fn xlsx_array_groups_in_part(snapshot: &XlsxSnapshot, part_path: &str) -> Result<Vec<ArrayFormulaGroup>, String> {
    let root = snapshot.xml_part(part_path).and_then(|part| part.document.root.as_ref()).ok_or_else(|| format!("worksheet part '{part_path}' has no root"))?;
    array_formula_groups(root)
}

fn xlsx_partial_array_fault(locale: Option<Locale>) -> Fault {
    let message = if locale == Some(Locale::De) { edit_rules::ARRAY_RANGE_REQUIRED_DE } else { edit_rules::ARRAY_RANGE_REQUIRED_EN };
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(edit_rules::ARRAY_RANGE_REQUIRED), message)
}

pub(crate) fn xlsx_array_range(group: &ArrayFormulaGroup) -> String {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
    let first = format!("{}{}", column_letter(group.first_col), group.first_row);
    if group.is_single() { first } else { format!("{first}:{}{}", column_letter(group.last_col), group.last_row) }
}

fn xlsx_array_create_fault(locale: Option<Locale>, code: &'static str, en: &'static str, de: &'static str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), if locale == Some(Locale::De) { de } else { en })
}

/// 🧮️ Validates array authoring fields before worksheet resolution.
pub fn xlsx_array_create_fields<'a>(range: &str, value: &'a str, locale: Option<Locale>) -> Result<((u32, u32, u32, u32), &'a str), Fault> {
    let bounds = array_formula_bounds(range.trim())
        .ok_or_else(|| xlsx_array_create_fault(locale, "stdio.xlsx.array-create-range", "Enter a valid array range such as B2:B4.", "Geben Sie einen gültigen Matrixbereich wie B2:B4 ein."))?;
    let formula = value.strip_prefix('=').filter(|expression| !expression.trim().is_empty())
        .ok_or_else(|| xlsx_array_create_fault(locale, "stdio.xlsx.array-create-formula", "Enter a formula beginning with =.", "Geben Sie eine Formel ein, die mit = beginnt."))?;
    Ok((bounds, formula))
}

/// 🧮️ Finishes array creation using an already resolved worksheet address.
pub fn xlsx_array_create_finish(snapshot: &XlsxSnapshot, worksheet: cell_address::XlsxWorksheetAddress, bounds: (u32, u32, u32, u32), formula: &str, locale: Option<Locale>) -> Result<Emit<XlsxMutation>, Fault> {
    let (first_row, first_col, last_row, last_col) = bounds;
    let creation = CreateArrayFormula { worksheet, first_row, first_col, last_row, last_col, formula: formula.into() };
    let next = xlsx_apply_array_creation(snapshot, &creation)
        .map_err(|_| xlsx_array_create_fault(locale, "stdio.xlsx.array-create-unavailable", "Choose a range of vacant, unmerged cells outside any existing array.", "Wählen Sie freie, nicht verbundene Zellen außerhalb vorhandener Matrixbereiche."))?;
    Ok(Emit { artifact_mutations: xlsx_append_recalculated_caches(snapshot, next, vec![XlsxMutation::CreateArrayFormula(creation)]), ..Default::default() })
}

/// 🧮️ Applies a normal cell draft or a self-contained complete-array command.
pub fn xlsx_set_cell_command_emit(snapshot: &XlsxSnapshot, command: &XlsxEditorCommand, locale: Option<Locale>, fault_prefix: &'static str) -> Result<Emit<XlsxMutation>, Fault> {
    match command {
        XlsxEditorCommand::SetCell { sheet_name, row, column, revision, value } => xlsx_set_cell_emit_fields(snapshot, sheet_name, *row, *column, revision, value, locale, fault_prefix),
        XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value } => {
            let (bounds, formula) = xlsx_array_create_fields(range, value, locale)?;
            let worksheet = cell_address::xlsx_worksheet_address(snapshot, sheet_name)
                .map_err(|_| xlsx_array_create_fault(locale, "stdio.xlsx.array-create-sheet", "Enter the name of an existing worksheet.", "Geben Sie den Namen eines vorhandenen Arbeitsblatts ein."))?;
            xlsx_array_create_finish(snapshot, worksheet, bounds, formula, locale)
        }
        XlsxEditorCommand::SetArrayFormula { sheet_name, row, column, revision, value, range } => {
            let plan = xlsx_set_cell_plan(snapshot, sheet_name, *row, *column, revision, value, locale, fault_prefix)?;
            let address = xlsx_cell_address(snapshot, sheet_name, *row, *column).map_err(Fault::from)?;
            let groups = xlsx_array_groups_in_part(snapshot, &address.part_path).map_err(Fault::from)?;
            let group = groups.iter().find(|group| group.anchor_path == address.node_path && xlsx_array_range(group) == *range).ok_or_else(|| xlsx_partial_array_fault(locale))?;
            if !group.contains(*row, *column) { return Err(xlsx_partial_array_fault(locale)); }
            let XlsxCellValue::Formula { expr, .. } = parse_xlsx_cell_value(value, locale) else { return Err(xlsx_partial_array_fault(locale)); };
            if plan.is_empty() { return Ok(Emit::default()); }
            let mutation = XlsxMutation::UpdateArrayFormula(UpdateArrayFormula { address, formula: Some(expr), cache: None, restore: None });
            Ok(Emit { artifact_mutations: xlsx_with_recalculated_caches(snapshot, vec![mutation]), ..Default::default() })
        }
    }
}

pub fn xlsx_set_cell_emit_fields(snapshot: &XlsxSnapshot, sheet_name: &str, row: u32, column: u32, revision: &str, value: &str, locale: Option<Locale>, fault_prefix: &'static str) -> Result<Emit<XlsxMutation>, Fault> {
    let plan = xlsx_set_cell_plan(snapshot, sheet_name, row, column, revision, value, locale, fault_prefix)?;
    if plan.is_empty() { return Ok(Emit::default()); }
    let part_path = match &plan[0] {
        XlsxMutation::SetCell(edit) => Some(&edit.address.part_path),
        XlsxMutation::RemoveCell(edit) => Some(&edit.address.part_path),
        XlsxMutation::InsertCell(edit) => Some(&edit.address.worksheet.part_path),
        _ => None,
    };
    if let Some(part_path) = part_path {
        if xlsx_array_groups_in_part(snapshot, part_path).map_err(Fault::from)?.iter().any(|group| !group.is_single() && group.contains(row, column)) {
            return Err(xlsx_partial_array_fault(locale));
        }
    }
    Ok(Emit { artifact_mutations: xlsx_with_recalculated_caches(snapshot, plan), ..Default::default() })
}

/// ✏️ The mutations one typed cell entry needs before any formula cache is recalculated: none when the entry changes nothing, a vacancy insert, a cell set, or the removal of a cleared unstyled cell.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xlsx_set_cell_plan(snapshot: &XlsxSnapshot, sheet_name: &str, row: u32, column: u32, revision: &str, value: &str, locale: Option<Locale>, fault_prefix: &'static str) -> Result<Vec<XlsxMutation>, Fault> {
    let fault = |suffix: &'static str, message: String| {
        Fault::new(
            semio_plugin::FaultOrigin::App,
            semio_plugin::FaultCode::new(match (fault_prefix, suffix) {
                ("stdio.xlsx.strict", "projection-invalid") => "stdio.xlsx.strict.projection-invalid",
                ("stdio.xlsx.strict", "sheet-stale") => "stdio.xlsx.strict.sheet-stale",
                ("stdio.xlsx.strict", "cell-stale") => "stdio.xlsx.strict.cell-stale",
                ("stdio.xlsx.strict", "cell-conflict") => "stdio.xlsx.strict.cell-conflict",
                ("stdio.xlsx.transitional", "projection-invalid") => "stdio.xlsx.transitional.projection-invalid",
                ("stdio.xlsx.transitional", "sheet-stale") => "stdio.xlsx.transitional.sheet-stale",
                ("stdio.xlsx.transitional", "cell-stale") => "stdio.xlsx.transitional.cell-stale",
                ("stdio.xlsx.transitional", "cell-conflict") => "stdio.xlsx.transitional.cell-conflict",
                (_, "projection-invalid") => "stdio.xlsx.projection-invalid",
                (_, "sheet-stale") => "stdio.xlsx.sheet-stale",
                (_, "cell-conflict") => "stdio.xlsx.cell-conflict",
                _ => "stdio.xlsx.cell-stale",
            }),
            message,
        )
    };
    let workbook = snapshot.project_workbook().map_err(|error| fault("projection-invalid", error.to_string()))?;
    let sheet = workbook.sheets.iter().find(|sheet| sheet.name == sheet_name).ok_or_else(|| fault("sheet-stale", format!("worksheet '{sheet_name}' no longer exists")))?;
    if let Some(cell) = sheet.cells.iter().find(|cell| cell.row == row && cell.col == column) {
        let address = xlsx_cell_address(snapshot, sheet_name, row, column).map_err(|message| fault("cell-stale", message))?;
        if address.revision != revision {
            return Err(fault("cell-conflict", format!("cell {sheet_name}!{row},{column} changed before this draft was applied")));
        }
        let parsed = parse_xlsx_cell_value(value, locale);
        let unchanged = match (&cell.value, &parsed) {
            (XlsxCellValue::SharedString(index), XlsxCellValue::InlineString(text)) => workbook.shared_strings.get(*index) == Some(text),
            (current, parsed) => current == parsed || render_xlsx_cell_value(current, &workbook.shared_strings, locale) == value,
        };
        if unchanged {
            return Ok(Vec::new());
        }
        let mutation = match parsed {
            XlsxCellValue::Empty if !xlsx_cell_is_styled(snapshot, &address) => XlsxMutation::RemoveCell(remove_cell::RemoveCell { address, keep_row: false }),
            parsed => XlsxMutation::SetCell(set_cell::SetCell { address, value: parsed, node: None }),
        };
        return Ok(vec![mutation]);
    }
    let address = xlsx_cell_vacancy_address(snapshot, sheet_name, row, column).map_err(|message| fault("cell-stale", message))?;
    if address.worksheet.revision != revision {
        return Err(fault("cell-conflict", format!("cell vacancy {sheet_name}!{row},{column} changed before this draft was applied")));
    }
    if value.is_empty() {
        return Ok(Vec::new());
    }
    Ok(vec![XlsxMutation::InsertCell(insert_cell::InsertCell { address, value: parse_xlsx_cell_value(value, locale), node: None })])
}

impl semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor for XlsxEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&semio_s_artifact_stdio_contract::editing::SnapshotEditEvent> {
        match command {
            semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) => Some(event),
            _ => None,
        }
    }

    fn snapshot_edit_rules() -> &'static semio_s_artifact_stdio_contract::editing::EditRules {
        &edit_rules::EDIT_RULES
    }

    fn snapshot_edit_special(event: &semio_s_artifact_stdio_contract::editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        edit_rules::special(event, snapshot).map_err(semio_s_artifact_stdio_contract::editing::snapshot_edit_fault)
    }
}

semio_s_artifact_stdio_contract::bounded_native_editing_editor! {
    editor: XlsxEditor,
    tools: ["set-cell", "set-array-formula", "create-array-formula"],
    payload_schema: "semio.stdio.xlsx-cell-edit-command.v2",
    reduce: |command, snapshot| {
        let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(command) = command else {
            return Err(Fault::from("stdio-xlsx-native-edit-command-mismatch"));
        };
        xlsx_set_cell_emit(snapshot, command, None)
    },
}
//#endregion 🔖️Editor

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_xlsx_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(XLSX_DIALECT)
        .document(["stdio", "xlsx"])
        .icon_id("table")
        .mode_def(edit::definition())
        .default_mode_id(edit::XLSX_EDIT_MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_details_window_definition())
        .default_layout(semio_s_artifact_stdio_contract::editing::snapshot_details_split_layout(main::WINDOW_KIND_ID));
    let mut definition = semio_s_artifact_stdio_contract::editing::snapshot_edit_commands_with(builder).build_definition();
    clipboard::install_interaction(&mut definition, main::WINDOW_KIND_ID);
    definition
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_xlsx_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::XlsxEditor>(&definition, &(<super::XlsxEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}

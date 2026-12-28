//! 📕️ Xlsx editor (ecma-376/🧱️base) — the first authored `ArtifactEditor` surface for
//! `s.stdio.xlsx@ecma-376/*`. This subset has zero pre-existing document apps, so this is authored
//! fresh against `XlsxSnapshot`'s canonical OPC/XML authority. `🪟️main` renders one windowed A1
//! grid per worksheet, including revision-bound vacancies that insert cells without rebuilding XML.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::{covered_merge_anchor, worksheet_merge_ranges};
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit;
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::remove_cell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_target_revision;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_vacancy_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::create_array_formula::CreateArrayFormula;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::insert_cell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::{xlsx_append_recalculated_caches, xlsx_apply_array_creation, xlsx_with_recalculated_caches};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::set_cell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::update_array_formula::UpdateArrayFormula;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{PreparedWorksheet, prepare_selected_worksheet, project_worksheet_index};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxWorkbook};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::STDIO_XLSX_DOCUMENT_SCHEMA;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::array_formula::ArrayFormulaGroup;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::array_formula_groups;
use semio_framework_2d_compute::EngineHandles;
pub use semio_s_artifact_stdio_xlsx_base_store_preparation::{admit_xlsx_document_store_owners, xlsx_document_store_owners_demand};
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

use semio_s_artifact_stdio_xlsx_base_commands::array_creation_wire;
pub use semio_s_artifact_stdio_xlsx_base_reference_work::array_anchor_revision;

pub use semio_s_artifact_stdio_xlsx_base_number_format as number_format;

#[path = "automatic-spill.rs"]
mod automatic_spill;
#[path = "array-command-job.rs"]
pub mod array_command_job;

#[path = "array-creation-work.rs"]
pub mod array_creation_work;

#[path = "array-creation-publication.rs"]
pub mod array_creation_publication;

#[path = "array-anchor-work.rs"]
pub mod array_anchor_work;

#[path = "🧭️edit-rules/🦀️.rs"]
pub mod edit_rules;

#[path = "📶️activity/🦀️.rs"]
pub mod activity;

#[path = "📋️clipboard/🦀️.rs"]
pub mod clipboard;

#[path = "🖌️fill/🦀️.rs"]
mod fill;

#[path = "📚️worksheet-name/🦀️.rs"]
pub mod worksheet_name;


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
pub fn render_xlsx_cell_value(value: &XlsxCellValue, shared_strings: &[String], locale: Option<Locale>) -> String {
    match value {
        XlsxCellValue::Number(n) => format_xlsx_number(*n, locale),
        XlsxCellValue::SharedString(index) => shared_strings.get(*index).map_or_else(|| format!("#{index}"), |text| spell_xlsx_text(text, locale)),
        XlsxCellValue::InlineString(text) => spell_xlsx_text(text, locale),
        XlsxCellValue::IsoDate(text) => text.clone(),
        XlsxCellValue::Boolean(flag) => flag.to_string(),
        XlsxCellValue::Error(error) => error.clone(),
        XlsxCellValue::Formula { .. } => number_format::render_xlsx_cell_value(value, shared_strings, locale),
        XlsxCellValue::Empty => String::new(),
    }
}

/// 🖼️ Renders the worksheet value or cached formula result as it appears outside the editor.
pub fn render_xlsx_cell_presentation(value: &XlsxCellValue, shared_strings: &[String], format: Option<&number_format::XlsxCellNumberFormat>, locale: Option<Locale>) -> Option<String> {
    number_format::render_xlsx_cell_presentation(value, shared_strings, format, locale)
}

/// ✍️ Parses one spreadsheet cell draft without losing its common value kind. Empty text clears the
/// cell, `=expression` creates a formula, an apostrophe forces literal text, exact booleans retain
/// their type, and only finite complete numbers in the locale's notation become numeric cells
/// (stored canonically, whatever the locale). Shared-string indexing and a formula cache remain
/// available through Details because neither has an unambiguous text spelling.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_xlsx_cell_value(text: &str, locale: Option<Locale>) -> XlsxCellValue {
    if text.is_empty() {
        return XlsxCellValue::Empty;
    }
    if let Some(literal) = text.strip_prefix("'") {
        return XlsxCellValue::InlineString(literal.to_string());
    }
    if text.starts_with('=') {
        return number_format::parse_xlsx_cell_value(text, locale);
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
        XlsxCellValue::Formula { expr, .. } => format!("={expr}"),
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
    XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() }
}

//#region 🔖️Command
#[path = "🔎️find/🦀️.rs"]
pub mod find;
pub use semio_s_artifact_stdio_xlsx_base_commands::{XlsxEditorCommand, xlsx_native_edit_encoded_size, xlsx_native_edit_work_items};
use semio_s_artifact_stdio_xlsx_base_commands::array_input;
#[path = "🎮️commands/workbook.rs"]
pub mod workbook_commands;

pub fn xlsx_cell_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<XlsxEditorCommand, Fault> {
    use semio_s_artifact_stdio_contract::window_kit_required_text_argument as text;
    if action == "create-array-formula" {
        let value = text(args, "value")?;
        let locale = semio_s_artifact_stdio_contract::window_kit_text_argument(args, &["locale"], "");
        return Ok(XlsxEditorCommand::CreateArrayFormula { sheet_name: text(args, "sheetName")?, range: text(args, "range")?, value: xlsx_canonical_cell_text(&value, &locale) });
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

//#endregion 🔖️Command

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct XlsxEditor;


#[path = "🔍️draft-reference.rs"]
mod draft_reference;

/// 🔍️ Writes a revision-bound literal preview into caller-owned storage.
pub fn draft_preview_query(_snapshot: &XlsxSnapshot, revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
    use semio_s_artifact_stdio_xlsx_base_calculation::{write_draft_answer_with_batch, XLSX_DRAFT_PREVIEW_CAPABILITY};
    if capability != XLSX_DRAFT_PREVIEW_CAPABILITY || !admit(48_000) { return None; }
    let admit = std::cell::RefCell::new(admit);
    write_draft_answer_with_batch(payload, revision, output, &|sheet, references, row, col, values| draft_reference::numeric_cells(_snapshot, sheet, references, row, col, values, &mut || (admit.borrow_mut())(0)))
}

impl ArtifactEditor for XlsxEditor {
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }

    fn empty_example_birth() -> Option<fn() -> Result<XlsxSnapshot, Fault>> {
        Self::reference_birth()
    }

    fn document_query(snapshot: &Self::Snapshot, revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        draft_preview_query(snapshot, revision, capability, payload, output, admit)
    }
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
        xlsx_document_store_owners_demand()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(admit_xlsx_document_store_owners(grant))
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
        bounded_native: true,
        native: {
            factory_name: "WorksheetPinFactory",
            factory_type: crate::worksheet_pin::control::WorksheetPinFactory<semio_plugin::EditorApp<Self>>,
            contract: crate::worksheet_pin::control::contract(),
            build: crate::worksheet_pin::control::build,
            tools: ["set-worksheet-pin"]
        },
        native: {
            factory_name: "CellNavigationFactory",
            factory_type: crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::CellNavigationFactory<semio_plugin::EditorApp<Self>>,
            contract: crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::contract(),
            build: crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::build,
            tools: ["find-cells", "go-to-cell"]
        }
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
            crate::worksheet_pin::control::ACTION => crate::worksheet_pin::control::parse(args).map(|pin| XlsxEditorCommand::SetWorksheetPin { relationship_id: pin.relationship_id }),
            crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::ACTION => crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::parse(args),
            crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::GOTO_ACTION => crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::job::parse_goto(args),
            "set-cell" | "set-array-formula" | "create-array-formula" => xlsx_cell_command_from_action(action, args),
            "add-worksheet" | "rename-worksheet" | "move-worksheet" | "remove-worksheet" | "freeze-top-row" | "unfreeze-panes" => workbook_commands::from_action(action, args),
            other => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.xlsx.unhandled-action"), format!("unknown xlsx editor action '{other}'"))),
        })
    }

    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some(clipboard::media_type())
    }

    fn clipboard_accepts() -> Vec<semio_plugin::MediaType> {
        clipboard::accepts()
    }

    fn copy_fragment(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        clipboard::copy_active(doc.snapshot, crate::worksheet_pin::config::current(cfg), interaction, XLSX_CONTROLLER_ID)
    }

    fn cut_operations(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Vec<Self::Mutation> {
        clipboard::cut_active(doc.snapshot, crate::worksheet_pin::config::current(cfg), interaction, "stdio.xlsx")
    }

    fn paste_placement(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>, placement: semio_plugin::kernel::PastePlacement) -> Result<semio_plugin::kernel::PastePlacement, semio_plugin::kernel::ClipboardError> {
        clipboard::placement_active(doc.snapshot, crate::worksheet_pin::config::current(cfg), interaction, placement)
    }

    fn paste_operations(doc: &ArtifactView<'_, Self::Snapshot>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Vec<Self::Mutation>, semio_plugin::kernel::ClipboardError> {
        clipboard::paste(doc.snapshot, fragment, placement, "stdio.xlsx", None)
    }

    fn paste_emit_into(
        doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>,
        fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement,
    ) -> Result<semio_plugin::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::kernel::ClipboardError> {
        clipboard::paste_active(doc.snapshot, crate::worksheet_pin::config::current(_cfg), interaction, fragment, placement, "stdio.xlsx").map(semio_plugin::Emit::mutations)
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
        let emit = match command {
            semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(command) => xlsx_set_cell_emit(doc.snapshot, command, None)?,
            semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) => <Self as semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot)?,
        };
        if emit.artifact_mutations.iter().any(|mutation| matches!(mutation, XlsxMutation::InsertSheet(_))) {
            <Self as semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor>::finalize_edit_emission(emit, doc.snapshot, doc.operation()?)
        } else {
            Ok(emit)
        }
    }

    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope { activity::progress_scope() }

    fn interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_plugin::kernel::UiDirtyScope> {
        main::worksheet_interaction_scope(verb, domains)
    }

    fn window_engagements_with_request_context(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &semio_plugin::ViewModel, _transient: &semio_plugin::TransientView<'_, Self::Transient>, interaction: &semio_plugin::app::InteractionView<'_>) -> std::collections::HashMap<String, semio_plugin::WindowEngagement> {
        main::engagements(doc.snapshot, cfg, view, interaction, "s.stdio.xlsx@ecma-376/*#editor")
    }

    fn window_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &semio_plugin::ViewModel) -> std::collections::HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        crate::worksheet_pin::control::measures(doc.snapshot, cfg, view, "s.stdio.xlsx@ecma-376/*#editor")
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<crate::worksheet_pin::config::WorksheetPinOwner>()
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        let worksheets = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(doc.snapshot).map_err(|_| semio_framework_value::ValueError::invariant("xlsx worksheet index failed"))?;
        Ok(crate::worksheet_pin::windows::sheet_topology(&worksheets))
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered = match body_key {
            crate::worksheet_pin::windows::NAVIGATOR_BODY_KEY => crate::worksheet_pin::windows::render_editor_navigator(doc.snapshot, &semio_plugin::TreeWindows::for_body(view_state, crate::worksheet_pin::windows::NAVIGATOR_BODY_KEY), "s.stdio.xlsx@ecma-376/*#editor", xlsx_editor_labels(view_state.locale).sheets.as_str(), view_state.locale, semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc).ok()).map(semio_plugin::built_to_component_tree),
            crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::BODY_KEY => (|| { let worksheets = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(doc.snapshot).map_err(|error| semio_plugin::PluginAssemblyError::new("xlsx.projection", error.to_string()))?; let selected = crate::worksheet_pin::displayed_index(doc.snapshot, &worksheets, crate::worksheet_pin::config::current(cfg), interaction); let revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
                crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::render_indexed(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::BODY_KEY), "s.stdio.xlsx@ecma-376/*#editor", revision, &worksheets, selected, Some(interaction)).map(semio_plugin::built_to_component_tree) })(),
            _ => Self::render(body_key, doc, cfg, view_state),
        };
        rendered.map(Some).map_err(Into::into)
    }


    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            crate::worksheet_pin::windows::NAVIGATOR_BODY_KEY => crate::worksheet_pin::windows::render_editor_navigator(doc.snapshot, &semio_plugin::TreeWindows::for_body(view_state, crate::worksheet_pin::windows::NAVIGATOR_BODY_KEY), "s.stdio.xlsx@ecma-376/*#editor", xlsx_editor_labels(view_state.locale).sheets.as_str(), view_state.locale, semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc).ok()).map(semio_plugin::built_to_component_tree),
            activity::BODY_KEY => activity::render(doc.operations(), XLSX_CONTROLLER_ID, view_state.locale),
            main::BODY_KEY => {
                let publication_revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
                main::render(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY), publication_revision).map(semio_plugin::built_to_component_tree)
            }
            semio_s_artifact_stdio_contract::editing::ARTIFACT_TREE_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.xlsx@ecma-376/*#editor").map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_snapshot_details(
                doc,
                view_state.locale,
                "s.stdio.xlsx@ecma-376/*#editor",
                &semio_plugin::TreeWindows::for_body(view_state, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY),
            )
            .map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_BODY_KEY => {
                let rendered = match semio_plugin::WindowResourceRequests::scene(view_state, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_BODY_KEY) {
                    Some(requests) => semio_s_artifact_stdio_contract::editing::render_snapshot_source_with_resources(doc, view_state.locale, &requests),
                    None => semio_s_artifact_stdio_contract::editing::render_snapshot_source(doc, view_state.locale),
                };
                rendered.map(semio_plugin::built_to_component_tree)
            },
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
    xlsx_array_fault(locale, (edit_rules::ARRAY_RANGE_REQUIRED, edit_rules::ARRAY_RANGE_REQUIRED_EN, edit_rules::ARRAY_RANGE_REQUIRED_DE))
}

fn xlsx_merged_cell_fault(locale: Option<Locale>) -> Fault {
    xlsx_array_fault(locale, edit_rules::MERGED_CELL_ANCHOR)
}

pub(crate) fn xlsx_array_range(group: &ArrayFormulaGroup) -> String {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
    let first = format!("{}{}", column_letter(group.first_col), group.first_row);
    if group.is_single() { first } else { format!("{first}:{}{}", column_letter(group.last_col), group.last_row) }
}

fn xlsx_array_fault(locale: Option<Locale>, (code, en, de): (&'static str, &'static str, &'static str)) -> Fault {
    let message = match locale {
        Some(Locale::En) => en,
        Some(Locale::De) => de,
        None => code,
    };
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message)
}

/// 🧮️ Validates array authoring fields before worksheet resolution.
pub fn xlsx_array_create_fields<'a>(range: &str, value: &'a str, locale: Option<Locale>) -> Result<((u32, u32, u32, u32), &'a str), Fault> {
    use array_input::{ArrayFieldStatus, ArrayFieldValidation};
    match ArrayFieldValidation::new(range, value).advance(range, value, usize::MAX).1 {
        ArrayFieldStatus::Ready(bounds) => Ok((bounds, &value[1..])),
        ArrayFieldStatus::InvalidRange => Err(xlsx_array_fault(locale, edit_rules::ARRAY_CREATE_RANGE)),
        ArrayFieldStatus::InvalidFormula => Err(xlsx_array_fault(locale, edit_rules::ARRAY_CREATE_FORMULA)),
        _ => unreachable!("complete validation of unchanged input"),
    }
}

/// 🧮️ Finishes array creation using an already resolved worksheet address.
pub fn xlsx_array_create_finish(snapshot: &XlsxSnapshot, worksheet: cell_address::XlsxWorksheetAddress, bounds: (u32, u32, u32, u32), formula: &str, locale: Option<Locale>) -> Result<Emit<XlsxMutation>, Fault> {
    let (first_row, first_col, last_row, last_col) = bounds;
    worksheet_edit_guard(snapshot, &worksheet.part_path, worksheet_rectangle(bounds), locale)?;
    let creation = CreateArrayFormula { worksheet, first_row, first_col, last_row, last_col, dynamic: false, formula: formula.into() };
    let next = xlsx_apply_array_creation(snapshot, &creation)
        .map_err(|_| xlsx_array_fault(locale, edit_rules::ARRAY_CREATE_UNAVAILABLE))?;
    Ok(Emit { artifact_mutations: xlsx_append_recalculated_caches(snapshot, next, vec![XlsxMutation::CreateArrayFormula(creation)]), ..Default::default() })
}

/// 🧮️ Applies a normal cell draft or a self-contained complete-array command.
pub fn xlsx_set_cell_command_emit(snapshot: &XlsxSnapshot, command: &XlsxEditorCommand, locale: Option<Locale>, fault_prefix: &'static str) -> Result<Emit<XlsxMutation>, Fault> {
    match command {
        XlsxEditorCommand::SetWorksheetPin { .. } => Err(Fault::from("a worksheet pin requires the addressed window job")),
        XlsxEditorCommand::Find { .. } | XlsxEditorCommand::GoTo { .. } => Err(Fault::from("worksheet navigation requires its retained job")),
        XlsxEditorCommand::SetCell { sheet_name, row, column, revision, value } => xlsx_set_cell_emit_fields(snapshot, sheet_name, *row, *column, revision, value, locale, fault_prefix),
        XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value } => {
            let (bounds, formula) = xlsx_array_create_fields(range, value, locale)?;
            let worksheet = cell_address::xlsx_worksheet_address(snapshot, sheet_name)
                .map_err(|_| xlsx_array_fault(locale, edit_rules::ARRAY_CREATE_SHEET))?;
            xlsx_array_create_finish(snapshot, worksheet, bounds, formula, locale)
        }
        XlsxEditorCommand::AddWorksheet { .. } => {
            let artifact_mutations = workbook_commands::plan(snapshot, command, locale)?;
            let [XlsxMutation::InsertSheet(insert)] = artifact_mutations.as_slice() else {
                return Err(Fault::from("add worksheet did not produce one sheet insertion"));
            };
            let slot = insert.slot.as_ref().ok_or_else(|| Fault::from("worksheet insertion has no minted slot"))?;
            let select = semio_plugin::InteractionWrite::replace(
                crate::worksheet_pin::SHEETS_DOMAIN,
                crate::worksheet_pin::windows::SHEET_GRANULARITY,
                [slot.relationship.id.clone()],
            );
            Ok(Emit { artifact_mutations, interaction_writes: vec![select], ..Default::default() })
        }
        XlsxEditorCommand::RenameWorksheet { .. } | XlsxEditorCommand::MoveWorksheet { .. } | XlsxEditorCommand::RemoveWorksheet { .. } | XlsxEditorCommand::SetWorksheetPane { .. } =>
            Ok(Emit { artifact_mutations: workbook_commands::plan(snapshot, command, locale)?, ..Default::default() }),
        XlsxEditorCommand::SetArrayFormula { sheet_name, row, column, revision, value, range } => {
            let plan = xlsx_set_cell_plan(snapshot, sheet_name, *row, *column, revision, value, locale, fault_prefix)?;
            let address = xlsx_cell_address(snapshot, sheet_name, *row, *column).map_err(Fault::from)?;
            let groups = xlsx_array_groups_in_part(snapshot, &address.part_path).map_err(Fault::from)?;
            let group = groups.iter().find(|group| group.anchor_path == address.node_path && xlsx_array_range(group) == *range).ok_or_else(|| xlsx_partial_array_fault(locale))?;
            if !group.contains(*row, *column) { return Err(xlsx_partial_array_fault(locale)); }
            let bounds = (group.first_row, group.first_col, group.last_row, group.last_col);
            let XlsxCellValue::Formula { expr, .. } = parse_xlsx_cell_value(value, locale) else { return Err(xlsx_partial_array_fault(locale)); };
            if plan.is_empty() { return Ok(Emit::default()); }
            worksheet_edit_guard(snapshot, &address.part_path, worksheet_rectangle(bounds), locale)?;
            let mutation = XlsxMutation::UpdateArrayFormula(UpdateArrayFormula { address, formula: Some(expr), cache: None, restore: None });
            Ok(Emit { artifact_mutations: xlsx_with_recalculated_caches(snapshot, vec![mutation]), ..Default::default() })
        }
    }
}

pub fn xlsx_set_cell_emit_fields(snapshot: &XlsxSnapshot, sheet_name: &str, row: u32, column: u32, revision: &str, value: &str, locale: Option<Locale>, fault_prefix: &'static str) -> Result<Emit<XlsxMutation>, Fault> {
    let plan = xlsx_set_cell_plan(snapshot, sheet_name, row, column, revision, value, locale, fault_prefix)?;
    if plan.is_empty() { return Ok(Emit::default()); }
    if let Some(emit) = automatic_spill::route(snapshot, sheet_name, row, column, value, locale, plan.clone())? { return Ok(emit); }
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
    let sheet = xlsx_prepare_edited_worksheet(snapshot, sheet_name, fault_prefix)?;
    let merges = worksheet_merge_ranges(sheet.source().1)
        .map_err(|detail| xlsx_cell_edit_fault(fault_prefix, "projection-invalid", detail.into()))?;
    if covered_merge_anchor(&merges, row, column).is_some() {
        return Err(xlsx_merged_cell_fault(locale));
    }
    let column_index = column as usize;
    let current = sheet.project_window(row.saturating_sub(1) as usize..row as usize, column_index..column_index.saturating_add(1))
        .map_err(|error| xlsx_cell_edit_fault(fault_prefix, "projection-invalid", error.to_string()))?;
    let entry = CellEntry { sheet_name, row, column, value: CellEntryValue::Draft(value, locale), revision: Some(revision) };
    Ok(xlsx_plan_cell_entry(snapshot, entry, current.first().map(|cell| &cell.value), &sheet.shared_strings, fault_prefix)?.into_iter().collect())
}

fn xlsx_prepare_edited_worksheet<'a>(snapshot: &'a XlsxSnapshot, sheet_name: &str, fault_prefix: &'static str) -> Result<PreparedWorksheet<'a>, Fault> {
    let invalid = |error: semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::refusal::XlsxError| xlsx_cell_edit_fault(fault_prefix, "projection-invalid", error.to_string());
    let index = project_worksheet_index(snapshot).map_err(invalid)?;
    let (relationship, _) = index.iter().find(|(_, name)| name == sheet_name)
        .ok_or_else(|| xlsx_cell_edit_fault(fault_prefix, "sheet-stale", format!("worksheet '{sheet_name}' no longer exists")))?;
    prepare_selected_worksheet(snapshot, relationship).map_err(invalid)
}

struct CellEntry<'a> {
    sheet_name: &'a str,
    row: u32,
    column: u32,
    value: CellEntryValue<'a>,
    revision: Option<&'a str>,
}

enum CellEntryValue<'a> {
    Draft(&'a str, Option<Locale>),
    Exact(XlsxCellValue),
}

fn xlsx_cell_edit_fault(fault_prefix: &'static str, suffix: &'static str, message: String) -> Fault {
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
}

pub(super) fn worksheet_edit_guard(
    snapshot: &XlsxSnapshot, path: &str, coordinates: impl IntoIterator<Item = (u32, u32)>, locale: Option<Locale>,
) -> Result<(), Fault> {
    let root = snapshot.xml_part(path).and_then(|part| part.document.root.as_ref())
        .ok_or_else(|| Fault::from("worksheet part has no root"))?;
    let locked = semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::number_format::first_locked_worksheet_cell(snapshot, root, coordinates)
        .map_err(Fault::from)?;
    if locked.is_none() { return Ok(()); }
    let (code, en, de) = edit_rules::LOCKED_WORKSHEET_CELL;
    let message = match locale { Some(Locale::En) => en, Some(Locale::De) => de, None => code };
    Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message))
}

pub(super) fn worksheet_rectangle(bounds: (u32, u32, u32, u32)) -> impl Iterator<Item = (u32, u32)> {
    let (top, left, bottom, right) = bounds;
    (top..=bottom).flat_map(move |row| (left..=right).map(move |column| (row, column)))
}

fn xlsx_plan_cell_entry(snapshot: &XlsxSnapshot, entry: CellEntry<'_>, current: Option<&XlsxCellValue>, shared_strings: &[String], fault_prefix: &'static str) -> Result<Option<XlsxMutation>, Fault> {
    let CellEntry { sheet_name, row, column, value, revision } = entry;
    let (parsed, draft) = match value {
        CellEntryValue::Draft(text, locale) => (parse_xlsx_cell_value(text, locale), Some((text, locale))),
        CellEntryValue::Exact(value) => (value, None),
    };
    let fault = |suffix, message| xlsx_cell_edit_fault(fault_prefix, suffix, message);
    if let Some(current) = current {
        let unchanged = match (current, &parsed) {
            (XlsxCellValue::SharedString(index), XlsxCellValue::InlineString(text)) => shared_strings.get(*index) == Some(text),
            (XlsxCellValue::Formula { expr: current, .. }, XlsxCellValue::Formula { expr: next, .. }) => current == next,
            (current, parsed) => current == parsed || draft.is_some_and(|(text, locale)| render_xlsx_cell_value(current, shared_strings, locale) == text),
        };
        if unchanged && revision.is_none() { return Ok(None); }
        let address = xlsx_cell_address(snapshot, sheet_name, row, column).map_err(|message| fault("cell-stale", message))?;
        if revision.is_some_and(|expected| address.revision != expected) {
            return Err(fault("cell-conflict", format!("cell {sheet_name}!{row},{column} changed before this draft was applied")));
        }
        if unchanged {
            return Ok(None);
        }
        if revision.is_some() { worksheet_edit_guard(snapshot, &address.part_path, [(row, column)], draft.and_then(|(_, locale)| locale))?; }
        let mutation = match parsed {
            XlsxCellValue::Empty if !xlsx_cell_is_styled(snapshot, &address) => XlsxMutation::RemoveCell(remove_cell::RemoveCell { address, keep_row: false }),
            parsed => XlsxMutation::SetCell(set_cell::SetCell { address, value: parsed, node: None }),
        };
        return Ok(Some(mutation));
    }
    if matches!(parsed, XlsxCellValue::Empty) && revision.is_none() { return Ok(None); }
    let address = xlsx_cell_vacancy_address(snapshot, sheet_name, row, column).map_err(|message| fault("cell-stale", message))?;
    if revision.is_some_and(|expected| address.worksheet.revision != expected) {
        return Err(fault("cell-conflict", format!("cell vacancy {sheet_name}!{row},{column} changed before this draft was applied")));
    }
    if matches!(parsed, XlsxCellValue::Empty) {
        return Ok(None);
    }
    if revision.is_some() { worksheet_edit_guard(snapshot, &address.worksheet.part_path, [(row, column)], draft.and_then(|(_, locale)| locale))?; }
    Ok(Some(XlsxMutation::InsertCell(insert_cell::InsertCell { address, value: parsed, node: None })))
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

    fn finalize_edit_emission(emit: semio_plugin::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, snapshot: &Self::Snapshot, operation: &semio_plugin::AppOperationContext) -> Result<semio_plugin::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        crate::editor::xlsx::standards::v_ecma_376::subsets::base::edit_rules::finalize_sheet_identities(emit, snapshot, operation)
    }

    fn snapshot_edit_special(event: &semio_s_artifact_stdio_contract::editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        edit_rules::special(event, snapshot).map_err(semio_s_artifact_stdio_contract::editing::snapshot_edit_fault)
    }
}

semio_s_artifact_stdio_contract::bounded_native_editing_editor! {
    editor: XlsxEditor,
    tools: ["set-cell", "set-array-formula", "create-array-formula", "rename-worksheet", "move-worksheet", "remove-worksheet"],
    payload_schema: "semio.stdio.xlsx-cell-edit-command.v2",
    reduce: |command, snapshot| {
        let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(command) = command else {
            return Err(Fault::from("stdio-xlsx-native-edit-command-mismatch"));
        };
        xlsx_set_cell_emit(snapshot, command, None)
    },
    encoded_size: xlsx_native_edit_encoded_size,
    work_items: xlsx_native_edit_work_items,
    artifact_interaction_tools: ["add-worksheet"],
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
        .window_kind_def(crate::worksheet_pin::control::definition(main::definition()))
        .window_kind_def(crate::worksheet_pin::windows::navigator_definition())
        .window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_details_window_definition()).window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_source_window_definition())
        .panel_tab_def(activity::panel())
        .panel_slot(activity::BODY_KEY, activity::SLOT)
        .default_layout(crate::worksheet_pin::windows::layout(&[semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID]));
    let builder = edit::install(workbook_commands::with_commands(builder));
    let mut definition = semio_s_artifact_stdio_contract::editing::snapshot_edit_commands_with(builder).build_definition();
    find::view::install_shortcut(&mut definition, main::WINDOW_KIND_ID);
    clipboard::install_interaction(&mut definition, main::WINDOW_KIND_ID);
    crate::worksheet_pin::windows::install_sheet_interaction(&mut definition, main::WINDOW_KIND_ID, crate::worksheet_pin::windows::NAVIGATOR_KIND_ID);
    definition
}
//#endregion 🔖️Manifest

#[cfg(test)]
mod artifact_tree_contract {
    #[test]
    fn draft_query_uses_the_committed_revision_without_editing() {
        let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(super::new_xlsx_editor_workbook());
        let payload = br#"{"owner":"a","window":"w","revision":"7","sequence":1,"sheet":"Sheet1","row":1,"column":0,"formula":"=1+2"}"#;
        let mut output = [0u8; 2048];
        assert!(super::draft_preview_query(&snapshot, 7, "xlsx.formula-preview.v1", payload, &mut output, &mut |_| false).is_none());
        let used = super::draft_preview_query(&snapshot, 7, "xlsx.formula-preview.v1", payload, &mut output, &mut |_| true).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&output[..used]).unwrap();
        assert_eq!(value["status"], "value");
        assert_eq!(value["value"], "3");
        let used = super::draft_preview_query(&snapshot, 8, "xlsx.formula-preview.v1", payload, &mut output, &mut |_| true).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&output[..used]).unwrap();
        assert_eq!(value["status"], "unsupported");
        let reference = std::str::from_utf8(payload).unwrap().replace("=1+2", "=A1+1");
        let used = super::draft_preview_query(&snapshot, 7, "xlsx.formula-preview.v1", reference.as_bytes(), &mut output, &mut |_| true).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&output[..used]).unwrap();
        assert_eq!(value["status"], "unsupported");
    }

    #[test]
    fn draft_query_reads_explicit_numeric_cell_without_editing() {
        let mut workbook = super::new_xlsx_editor_workbook();
        workbook.sheets[0].cells.push(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell { row: 1, col: 0, value: super::XlsxCellValue::Number(4.0) });
        let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(workbook);
        let payload = br#"{"owner":"a","window":"w","revision":"7","sequence":1,"sheet":"Sheet1","row":1,"column":1,"formula":"=A1+2"}"#;
        let mut output = [0u8; 2048];
        let used = super::draft_preview_query(&snapshot, 7, "xlsx.formula-preview.v1", payload, &mut output, &mut |_| true).unwrap();
        let answer: serde_json::Value = serde_json::from_slice(&output[..used]).unwrap();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🧮️draft-preview/🔣️.json")).unwrap();
        assert_eq!(answer["value"], fixture["referenceCases"][0]["expected"].as_i64().unwrap().to_string());
        let wrong_sheet = std::str::from_utf8(payload).unwrap().replace("Sheet1", "Other");
        let used = super::draft_preview_query(&snapshot, 7, "xlsx.formula-preview.v1", wrong_sheet.as_bytes(), &mut output, &mut |_| true).unwrap();
        let answer: serde_json::Value = serde_json::from_slice(&output[..used]).unwrap();
        assert_eq!(answer["status"], "unsupported");
    }

    #[test]
    fn draft_query_ranges_respect_blanks_bounds_and_self_reference() {
        use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
        let mut workbook = super::new_xlsx_editor_workbook();
        for (row, value) in [(1, 2.0), (3, 4.0)] { workbook.sheets[0].cells.push(XlsxCell { row, col: 0, value: super::XlsxCellValue::Number(value) }); }
        let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(workbook);
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🧮️draft-preview/🔣️.json")).unwrap();
        for case in fixture["rangeCases"].as_array().unwrap() {
            let payload = format!(r#"{{"owner":"a","window":"w","revision":"7","sequence":1,"sheet":"Sheet1","row":1,"column":1,"formula":"{}"}}"#, case["formula"].as_str().unwrap());
            let mut output = [0u8; 2048];
            let used = super::draft_preview_query(&snapshot, 7, "xlsx.formula-preview.v1", payload.as_bytes(), &mut output, &mut |_| true).unwrap();
            let answer: serde_json::Value = serde_json::from_slice(&output[..used]).unwrap();
            if let Some(expected) = case["expected"].as_i64() { assert_eq!(answer["value"], expected.to_string(), "{}", case["formula"]); }
            else if let Some(error) = case["expectedError"].as_str() { assert_eq!(answer["value"], error); }
            else { assert_eq!(answer["status"], "unsupported", "{}", case["formula"]); }
        }
    }

    #[test]
    fn draft_query_ranges_refuse_cached_formula_values() {
        use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
        let mut workbook = super::new_xlsx_editor_workbook();
        workbook.sheets[0].cells.push(XlsxCell { row: 3, col: 0, value: super::XlsxCellValue::Formula { expr: "1+1".into(), cached: Some(Box::new(super::XlsxCellValue::Number(99.0))) } });
        let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(workbook);
        let payload = br#"{"owner":"a","window":"w","revision":"7","sequence":1,"sheet":"Sheet1","row":1,"column":1,"formula":"=SUM(A1:A5)"}"#;
        let mut output = [0u8; 2048];
        let used = super::draft_preview_query(&snapshot, 7, "xlsx.formula-preview.v1", payload, &mut output, &mut |_| true).unwrap();
        let answer: serde_json::Value = serde_json::from_slice(&output[..used]).unwrap();
        assert_eq!(answer["status"], "unsupported");
    }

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

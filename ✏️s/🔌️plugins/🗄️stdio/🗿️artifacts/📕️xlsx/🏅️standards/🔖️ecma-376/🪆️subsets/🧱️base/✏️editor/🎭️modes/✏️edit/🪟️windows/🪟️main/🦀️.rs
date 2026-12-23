//! 📊️ Windowed per-worksheet spreadsheet grids with revision-bound occupied and vacant cells.

use crate::editor::xlsx::standards::v_ecma_376::subsets::base::{number_format, render_xlsx_cell_presentation, render_xlsx_cell_value, xlsx_editor_labels};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxVisibleCellCollector;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XLSX_MAX_COLUMN;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XLSX_MAX_ROW;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, PreparedWorksheet};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::{CELLS_DOMAIN, CELL_GRANULARITY};
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::ARRAY_FORMULA_TOOL_ID;
use semio_plugin::app::{editable_table_window_row_picking, EditorBuilder, TablePicks, TableWindowKit, WindowKit, WindowedEditableTableCell};
use semio_plugin::{ActionArgDef, ActionKind, CommandDefinition, InteractiveJobClassification};
use semio_s_artifact_stdio_contract::stable_addressed_cell_args;
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_plugin::{Buildable, BuiltNode, PluginAssemblyError, TreeWindows, UiLabel, UiMapBuilder, UiText, UiValue, WindowKindDefinition};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::BTreeMap;

pub use crate::worksheet_pin::windows::{BODY_KEY, WINDOW_KIND_ID};
use crate::worksheet_pin::windows::NAVIGATOR_BODY_KEY;
pub const BASE_CONTROLLER_ID: &str = "s.stdio.xlsx@ecma-376/*#editor";

pub const SET_CELL: &str = "set-cell";
pub const SET_ARRAY_FORMULA: &str = "set-array-formula";
pub const CREATE_ARRAY_FORMULA: &str = "create-array-formula";

/// 🪟️ The worksheet grid declares no actions of its own: every cell edit is an app command, bound from the cell that was edited.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition { label: LocalizedLabel::native("Worksheet", "Arbeitsblatt"), icon_id: "table-2".into(), ..TableWindowKit::window_kind() }
}

/// ✏️ Declares the cell edits as app commands outside the palette: each changes the workbook every window shows, and a grid cell or the array input names it.
pub fn with_cell_commands(builder: EditorBuilder) -> EditorBuilder {
    let range = || ActionArgDef::text("range", LocalizedLabel::native("Array range", "Matrixbereich")).required();
    let command = |id: &str, en: &str, de: &str, args: Vec<ActionArgDef>| CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args).with_in_palette(false);
    let mut array_cell = stable_addressed_cell_args();
    array_cell.push(range());
    let create = [
        ActionArgDef::text("sheetName", LocalizedLabel::native("Worksheet", "Arbeitsblatt")).required(),
        range(),
        ActionArgDef::text("value", LocalizedLabel::native("Formula", "Formel")).required(),
    ];
    [
        command(SET_CELL, "Set cell", "Zelle setzen", stable_addressed_cell_args()).describe(LocalizedLabel::native("Writes a value or formula into one cell that is addressed by its worksheet and stable cell position.", "Schreibt einen Wert oder eine Formel in eine Zelle, die über ihr Arbeitsblatt und ihre feste Zellposition angesprochen wird.")),
        command(SET_ARRAY_FORMULA, "Edit array formula", "Matrixformel bearbeiten", array_cell).describe(LocalizedLabel::native("Replaces the formula of an existing array formula range that starts at the addressed cell.", "Ersetzt die Formel eines vorhandenen Matrixformelbereichs, der an der angesprochenen Zelle beginnt.")),
        command(CREATE_ARRAY_FORMULA, "Create array formula", "Matrixformel erstellen", create.into()).describe(LocalizedLabel::native("Creates a new array formula over a rectangular cell range, so that one formula fills every cell of the range.", "Legt eine neue Matrixformel über einen rechteckigen Zellbereich an, sodass eine Formel alle Zellen des Bereichs füllt.")),
    ].into_iter().fold(builder, |builder, command| {
        let id = command.id.clone();
        builder.command(command).action_interactive_job(id, InteractiveJobClassification::Migrated)
    })
}

/// 📐️ Vacant rows and columns stay reachable past the used range by a bounded margin, so the grid grows as edits land further out while every turn renders within its budgets.
const GRID_ROW_MARGIN: u32 = 50;
const GRID_COLUMN_MARGIN: u32 = 10;

fn grid_extent(sheet: &PreparedWorksheet<'_>) -> (usize, usize) {
    let (max_row, max_column) = sheet.used_extent();
    let rows = max_row.saturating_add(GRID_ROW_MARGIN).min(XLSX_MAX_ROW);
    let columns = max_column.saturating_add(GRID_COLUMN_MARGIN).min(XLSX_MAX_COLUMN) as usize + 1;
    (rows as usize, columns)
}

fn cell_arguments(sheet_name: &str, row: u32, column: u32, revision: &str, locale: Locale, array_range: Option<&str>) -> semio_plugin::UiAssemblyResult<UiValue> {
    let mut arguments = UiMapBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("xlsx.cell-arguments", "cell argument map capacity"))?;
    arguments
        .try_insert("sheetName".into(), UiValue::Text(UiText::try_from_str(sheet_name).ok_or_else(|| PluginAssemblyError::new("xlsx.sheet-name", "worksheet name exceeds the UI text bound"))?))
        .map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "worksheet argument capacity"))?;
    arguments.try_insert("row".into(), UiValue::Number(row as f64)).map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "row argument capacity"))?;
    arguments.try_insert("column".into(), UiValue::Number(column as f64)).map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "column argument capacity"))?;
    arguments
        .try_insert("revision".into(), UiValue::Text(UiText::try_from_str(revision).ok_or_else(|| PluginAssemblyError::new("xlsx.cell-revision", "cell revision exceeds the UI text bound"))?))
        .map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "revision argument capacity"))?;
    arguments
        .try_insert("locale".into(), UiValue::Text(UiText::try_from_str(locale.as_str()).ok_or_else(|| PluginAssemblyError::new("xlsx.cell-locale", "input locale exceeds the UI text bound"))?))
        .map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "locale argument capacity"))?;
    if let Some(range) = array_range {
        arguments.try_insert("range".into(), UiValue::Text(UiText::try_from_str(range).ok_or_else(|| PluginAssemblyError::new("xlsx.array-range", "array range exceeds the UI text bound"))?))
            .map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "array range argument capacity"))?;
    }
    Ok(UiValue::Map(arguments.finish()))
}

fn render_sheet_grid(
    document: &XlsxSnapshot,
    sheet: &PreparedWorksheet<'_>,
    sheet_ordinal: usize,
    sheet_id: &str,
    locale: Locale,
    windows: &TreeWindows<'_>,
    controller_id: &str,
    publication_revision: semio_plugin::UiPublicationRevision,
) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let worksheet = xlsx_worksheet_address(document, &sheet.name).map_err(|error| PluginAssemblyError::new("xlsx.worksheet-address", error))?;
    let collector = XlsxVisibleCellCollector::new(document, &worksheet, sheet).map_err(|error| PluginAssemblyError::new("xlsx.worksheet-address", error))?;
    let array_anchors: BTreeMap<_, _> = crate::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_array_groups_in_part(document, &worksheet.part_path)
        .map_err(|error| PluginAssemblyError::new("xlsx.array-groups", error))?.into_iter().filter(|group| !group.is_single())
        .map(|group| ((group.first_row, group.first_col), crate::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_array_range(&group))).collect();
    let (row_total, column_total) = grid_extent(sheet);
    let table_id = format!("xlsx-sheet-{sheet_ordinal}-grid");
    let labels = xlsx_editor_labels(locale);
    let picks = TablePicks { controller_id, domain: CELLS_DOMAIN, granularity: CELL_GRANULARITY };
    let grid = TableWindowKit::render_indexed_matrix_picking_prepared_with_id(
        windows,
        &table_id,
        &sheet.name,
        labels.row.as_str(),
        labels.column.as_str(),
        column_total,
        |column| UiLabel::try_from(column_letter(column as u32)).map_err(|_| PluginAssemblyError::new("xlsx.column-label", "column label exceeds the UI label bound")),
        None,
        row_total,
        |rows, columns| {
            let mut visible = BTreeMap::new();
            let mut address_error = None;
            sheet.visit_window(rows, columns, |cell, path| {
                if address_error.is_none() { match collector.cell(path) {
                    Ok(address) => { visible.insert((cell.row, cell.col), (cell, address)); }
                    Err(error) => address_error = Some(error),
                }}
            }).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            if let Some(error) = address_error { return Err(PluginAssemblyError::new("xlsx.cell-address", error)); }
            let formats = (!visible.is_empty()).then(|| number_format::prepare_number_formats(document).ok()).flatten();
            Ok((visible, formats))
        },
        |row_ordinal, columns, (visible, formats)| {
            let row = row_ordinal as u32 + 1;
            let mut projected = Vec::with_capacity(columns.len());
            let mut cell_ids = Vec::with_capacity(columns.len());
            for column_ordinal in columns.clone() {
                let column = column_ordinal as u32;
                let cell = visible.get(&(row, column));
                let (value, revision, format) = match cell {
                    Some((cell, address)) => {
                        let format = formats.as_ref().zip(address.style_index.as_ref().ok())
                            .and_then(|(formats, index)| formats.get(*index).ok());
                        (render_xlsx_cell_value(&cell.value, &sheet.shared_strings, Some(locale)), address.revision.as_str(), format)
                    }
                    None => (String::new(), worksheet.revision.as_str(), None),
                };
                let label = format!("{}{}", column_letter(column), row);
                cell_ids.push(format!("{sheet_id}!{label}"));
                let range = array_anchors.get(&(row, column)).map(String::as_str);
                let (action, label) = match range {
                    Some(range) => (SET_ARRAY_FORMULA, match locale { Locale::En => format!("{label} array formula {range}"), Locale::De => format!("{label} Matrixformel {range}") }),
                    None => (SET_CELL, label),
                };
                let presentation = cell.and_then(|(cell, _)| render_xlsx_cell_presentation(&cell.value, &sheet.shared_strings, format, Some(locale)))
                    .filter(|presentation| presentation != &value)
                    .map(|presentation| {
                        if presentation.len() > UiText::default().capacity() {
                            UiText::clipped(&presentation).as_str().to_owned()
                        } else {
                            presentation
                        }
                    });
                let mut projected_cell = WindowedEditableTableCell::new(value, label, action, cell_arguments(&sheet.name, row, column, revision, locale, range)?).publication_revision(publication_revision).completion(match locale { Locale::En => "xlsx-formula-en", Locale::De => "xlsx-formula-de" });
                if let Some(presentation) = presentation {
                    projected_cell = projected_cell.presentation(presentation);
                }
                projected.push(projected_cell);
            }
            editable_table_window_row_picking(&format!("xlsx-sheet-{sheet_ordinal}-row-{row}"), controller_id, locale, columns.start, projected, Vec::new(), None, &cell_ids)
        },
        Some(&picks),
    )?;
    Ok(grid)
}

/// ⌨️ Offers the array formula line in the grid window while the `arrayFormula` tool is active; it targets the cells picked in the sheet that window displays.
pub fn engagements<C>(document: &XlsxSnapshot, cfg: &semio_plugin::ConfigView<'_, C>, view: &semio_plugin::ViewModel, interaction: &semio_plugin::app::InteractionView<'_>, controller: &str) -> std::collections::HashMap<String, semio_plugin::WindowEngagement> {
    let Some(window) = view.window_id.as_ref().and_then(|id| view.window_instances.iter().find(|window| &window.id == id && window.window_kind_id == WINDOW_KIND_ID)) else { return Default::default() };
    let Ok(sheets) = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(document) else { return Default::default() };
    let Some((id, name)) = crate::worksheet_pin::displayed_index(&sheets, crate::worksheet_pin::config::current(cfg), interaction).and_then(|index| sheets.get(index)) else { return Default::default() };
    let range = crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::selected_range(id, &interaction.selection(CELLS_DOMAIN).ids);
    array_engagement(view.active_tool_id.as_deref(), &window.id, id, name, range.as_deref(), view.locale, controller).map(|engagement| std::collections::HashMap::from([(window.id.clone(), engagement)])).unwrap_or_default()
}

/// 🧮️ The array line for the picked `range` while the `arrayFormula` tool is `active_tool`: only the formula is typed; without a pick it asks for one, and under any other tool there is none.
fn array_engagement(active_tool: Option<&str>, window: &str, id: &str, name: &str, range: Option<&str>, locale: Locale, controller: &str) -> Option<semio_plugin::WindowEngagement> {
    if active_tool != Some(ARRAY_FORMULA_TOOL_ID) { return None; }
    let Some(range) = range else {
        let text = match locale { Locale::En => "Select a cell range first.", Locale::De => "Wählen Sie zuerst einen Zellbereich aus." };
        return Some(semio_plugin::WindowEngagement {
            session_active: Some(false), options: None, input: None, control: None, controls: None,
            status: Some(vec![semio_plugin::WindowEngagementStatus { id: format!("xlsx-array/{window}/{id}/select-range"), text: text.into() }]),
            possible_engagements: None, requested_utility: None,
        });
    };
    let placeholder = match locale { Locale::En => format!("Array formula for {range} (e.g. =A2:A4*2)"), Locale::De => format!("Matrixformel für {range} (z. B. =A2:A4*2)") };
    let action = semio_plugin::ActionDescriptor { controller_id: controller.into(), action: CREATE_ARRAY_FORMULA.into(), args: Some(semio_plugin::DslValue::object([("sheetName".into(), semio_plugin::DslValue::String(name.into())), ("range".into(), semio_plugin::DslValue::String(range.into()))])) };
    Some(semio_plugin::WindowEngagement {
        session_active: Some(false), options: None,
        input: Some(semio_plugin::WindowEngagementInput { id: Some(format!("xlsx-array/{window}/{id}")), value: None, placeholder: Some(placeholder), disabled: None, on_change: None, on_submit: Some(action), on_repeat_last: None, on_abort: None }),
        control: None, controls: None, status: None, possible_engagements: None, requested_utility: None,
    })
}

/// 🧭️ Refreshes the array line when the cell pick changes, and the grid and its line when the navigator changes the displayed sheet.
pub fn worksheet_interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_plugin::kernel::UiDirtyScope> {
    if !matches!(verb, semio_plugin::InteractionVerb::Select | semio_plugin::InteractionVerb::ClearSelection | semio_plugin::InteractionVerb::SelectAll) { return None; }
    let partial = |window_bodies: Vec<String>| semio_plugin::kernel::UiDirtyScope::Partial { window_bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: true, measures: false, labels: false };
    if domains.contains(&crate::worksheet_pin::SHEETS_DOMAIN) {
        if domains.iter().any(|domain| *domain != crate::worksheet_pin::SHEETS_DOMAIN) { return Some(semio_plugin::kernel::UiDirtyScope::Full); }
        return Some(partial(vec![BODY_KEY.into(), NAVIGATOR_BODY_KEY.into()]));
    }
    domains.contains(&CELLS_DOMAIN).then(|| partial(Vec::new()))
}

pub fn render_indexed(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, controller_id: &str, publication_revision: semio_plugin::UiPublicationRevision, index: &[(String, String)], selected: Option<usize>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let ordinal = selected.filter(|ordinal| *ordinal < index.len()).unwrap_or(0);
    match index.get(ordinal) {
        Some((id, _)) => {
            let sheet = prepare_selected_worksheet(document, id).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            render_sheet_grid(document, &sheet, ordinal, id, locale, windows, controller_id, publication_revision)
        }
        None => semio_plugin::built_text_node(semio_ui_locale::Label::data(xlsx_editor_labels(locale).sheets.as_str())).map_err(|_| PluginAssemblyError::new("xlsx.empty", "empty worksheet label exceeds the UI bound")),
    }
}

pub fn render_selected(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, controller_id: &str, publication_revision: semio_plugin::UiPublicationRevision, selected: Option<&str>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let index = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(document).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
    let ordinal = selected.and_then(|name| index.iter().position(|(_, sheet_name)| sheet_name == name));
    render_indexed(document, locale, windows, controller_id, publication_revision, &index, ordinal)
}

pub fn render_for_controller(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, controller_id: &str, publication_revision: semio_plugin::UiPublicationRevision) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_selected(document, locale, windows, controller_id, publication_revision, None)
}

pub fn render(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, publication_revision: semio_plugin::UiPublicationRevision) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_for_controller(document, locale, windows, BASE_CONTROLLER_ID, publication_revision)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

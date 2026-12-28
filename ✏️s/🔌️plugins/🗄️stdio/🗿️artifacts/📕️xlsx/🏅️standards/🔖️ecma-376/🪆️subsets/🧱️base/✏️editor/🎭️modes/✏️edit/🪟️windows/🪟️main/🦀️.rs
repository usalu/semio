//! 📊️ Windowed per-worksheet spreadsheet grids with revision-bound occupied and vacant cells.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::{covered_merge_anchor, worksheet_merge_ranges};
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::{number_format, render_xlsx_cell_presentation, render_xlsx_cell_value, xlsx_editor_labels};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxVisibleCellCollector;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_pane::WorksheetPaneCursor;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XLSX_MAX_COLUMN;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XLSX_MAX_ROW;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{project_worksheet_catalogue, PreparedWorksheet, WorksheetAxisBands, WorksheetCatalogue, WorksheetVisibility, worksheet_visibility};
#[cfg(test)]
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::prepare_selected_worksheet;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::{CELLS_DOMAIN, CELL_GRANULARITY};
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::ARRAY_FORMULA_TOOL_ID;
use semio_plugin::app::{editable_table_window_row_picking_indexed, EditorBuilder, TablePicks, TableWindowKit, WindowKit, WindowedEditableTableCell, TABLE_COLUMN_WINDOW_MAX, TABLE_FROZEN_BAND_MAX};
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
        ActionArgDef::text("locale", LocalizedLabel::native("Input language", "Eingabesprache")),
    ];
    [
        command(SET_CELL, "Set cell", "Zelle setzen", stable_addressed_cell_args()).describe(LocalizedLabel::native("Writes a value or formula into one cell that is addressed by its worksheet and stable cell position.", "Schreibt einen Wert oder eine Formel in eine Zelle, die über ihr Arbeitsblatt und ihre feste Zellposition angesprochen wird.")),
        command(SET_ARRAY_FORMULA, "Edit array formula", "Matrixformel bearbeiten", array_cell).describe(LocalizedLabel::native("Replaces the formula of an existing array formula range that starts at the addressed cell.", "Ersetzt die Formel eines vorhandenen Matrixformelbereichs, der an der angesprochenen Zelle beginnt.")),
        command(CREATE_ARRAY_FORMULA, "Create array formula", "Matrixformel erstellen", create.into()).describe(LocalizedLabel::native("Creates a new array formula over a rectangular cell range, so that one formula fills every cell of the range.", "Legt eine neue Matrixformel über einen rechteckigen Zellbereich an, sodass eine Formel alle Zellen des Bereichs füllt.")),
    ].into_iter().fold(builder, |builder, command| {
        let id = command.id.clone();
        builder.command(command).action_interactive_job(id, InteractiveJobClassification::Migrated)
    }).command(CommandDefinition::bounded_catalog("find-cells", LocalizedLabel::native("Find cells", "Zellen suchen"), "view", ActionKind::View)
        .with_args([
            ActionArgDef::text("sheetId", LocalizedLabel::native("Worksheet ID", "Arbeitsblattkennung")).required(),
            ActionArgDef::text("sheetName", LocalizedLabel::native("Worksheet", "Arbeitsblatt")).required(),
            ActionArgDef::text("value", LocalizedLabel::native("Search text", "Suchtext")).required(),
        ]).with_in_palette(false))
        .action_interactive_job("find-cells", InteractiveJobClassification::Migrated)
        .command(CommandDefinition::bounded_catalog("go-to-cell", LocalizedLabel::native("Go to cell", "Gehe zu Zelle"), "view", ActionKind::View)
            .with_args([
                ActionArgDef::text("sheetId", LocalizedLabel::native("Worksheet ID", "Arbeitsblattkennung")).required(),
                ActionArgDef::text("sheetName", LocalizedLabel::native("Worksheet", "Arbeitsblatt")).required(),
                ActionArgDef::text("value", LocalizedLabel::native("Cell address", "Zelladresse")).required(),
                ActionArgDef::text("locale", LocalizedLabel::native("Input language", "Eingabesprache")).required(),
            ]).with_in_palette(false))
        .action_interactive_job("go-to-cell", InteractiveJobClassification::Migrated)
}

/// 📐️ Vacant rows and columns stay reachable past the used range by a bounded margin, so the grid grows as edits land further out while every turn renders within its budgets.
const GRID_ROW_MARGIN: u32 = 50;
const GRID_COLUMN_MARGIN: u32 = 10;

fn grid_extent((used_row, used_column): (u32, u32), target: Option<(u32, u32)>) -> (usize, usize) {
    let (row, column) = target.unwrap_or((0, 0));
    let (max_row, max_column) = (used_row.max(row), used_column.max(column));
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
    sheet_id: &str,
    locale: Locale,
    windows: &TreeWindows<'_>,
    controller_id: &str,
    publication_revision: semio_plugin::UiPublicationRevision,
    target: Option<(u32, u32)>,
) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let worksheet = xlsx_worksheet_address(document, &sheet.name).map_err(|error| PluginAssemblyError::new("xlsx.worksheet-address", error))?;
    let collector = XlsxVisibleCellCollector::new(document, &worksheet, sheet).map_err(|error| PluginAssemblyError::new("xlsx.worksheet-address", error))?;
    let array_anchors: BTreeMap<_, _> = crate::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_array_groups_in_part(document, &worksheet.part_path)
        .map_err(|error| PluginAssemblyError::new("xlsx.array-groups", error))?.into_iter().filter(|group| !group.is_single())
        .map(|group| ((group.first_row, group.first_col), crate::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_array_range(&group))).collect();
    let merges = worksheet_merge_ranges(sheet.source().1).map_err(|error| PluginAssemblyError::new("xlsx.merges", error))?;
    let used = merges.iter().fold(sheet.used_extent(), |(row, column), &(_, _, bottom, right)| (row.max(bottom), column.max(right)));
    let (row_total, column_total) = grid_extent(used, target);
    let table_id = crate::worksheet_pin::windows::editor_grid_key(sheet_id);
    let labels = xlsx_editor_labels(locale);
    let picks = TablePicks { controller_id, domain: CELLS_DOMAIN, granularity: CELL_GRANULARITY };
    let frozen = WorksheetPaneCursor::bounded_frozen_viewport(sheet.source().1, [0; 32], 0, 4096).ok().flatten()
        .filter(|view| view.grid.rows <= TABLE_FROZEN_BAND_MAX && view.grid.columns <= TABLE_FROZEN_BAND_MAX && view.grid.columns < TABLE_COLUMN_WINDOW_MAX);
    let (frozen_rows, frozen_columns, initial) = frozen.map_or((0, 0, (0, 0)), |view| (view.grid.rows, view.grid.columns, (view.row, view.column)));
    let row_total = row_total.max((frozen_rows + usize::from(frozen_rows > 0)).max(initial.0 + 1).min(XLSX_MAX_ROW as usize));
    let column_total = column_total.max((frozen_columns + usize::from(frozen_columns > 0)).max(initial.1 + 1).min(XLSX_MAX_COLUMN as usize + 1));
    let (visible_rows, visible_columns) = worksheet_visibility(sheet.source().1, row_total as u32, column_total as u32)
        .map_err(|detail| PluginAssemblyError::new("xlsx.visibility", detail))?;
    let compact = visible_rows.visible_count() as usize != row_total || visible_columns.visible_count() as usize != column_total;
    let frozen_rows = visible_rows.visible_before(frozen_rows as u32) as usize;
    let frozen_columns = visible_columns.visible_before(frozen_columns as u32) as usize;
    let initial = (visible_rows.visible_before(initial.0 as u32) as usize, visible_columns.visible_before(initial.1 as u32) as usize);
    let row_total = visible_rows.visible_count() as usize;
    let column_total = visible_columns.visible_count() as usize;
    let physical = |axis: &WorksheetVisibility, ordinal: usize| axis.physical_at(ordinal as u32)
        .map(|index| index as usize).ok_or_else(|| PluginAssemblyError::new("xlsx.visibility", "visible worksheet coordinate is missing"));
    let mut grid = TableWindowKit::render_frozen_matrix_picking_prepared_initial_with_id(
        windows,
        &table_id,
        &sheet.name,
        labels.row.as_str(),
        labels.column.as_str(),
        column_total,
        |column| UiLabel::try_from(column_letter(physical(&visible_columns, column)? as u32)).map_err(|_| PluginAssemblyError::new("xlsx.column-label", "column label exceeds the UI label bound")),
        None,
        row_total,
        frozen_rows,
        frozen_columns,
        initial,
        |rows, columns| {
            let mut visible = BTreeMap::new();
            let mut address_error = None;
            let root = sheet.source().1;
            let projected_columns = columns.indices().map(|column| physical(&visible_columns, column)).collect::<semio_plugin::UiAssemblyResult<Vec<_>>>()?;
            let inherited_columns = if compact {
                number_format::inherited_style::selected_columns(root, &projected_columns)
            } else {
                let mut defaults = number_format::inherited_style::columns(root, columns.fixed.clone());
                defaults.extend(number_format::inherited_style::columns(root, columns.scroll.clone()));
                defaults
            };
            let visit = |cell: semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell, path| {
                if address_error.is_none() && covered_merge_anchor(&merges, cell.row, cell.col).is_none() { match collector.cell(path) {
                    Ok(address) => {
                        let style = number_format::inherited_style::cell(root, path, cell.col, &inherited_columns).ok();
                        visible.insert((cell.row, cell.col), (cell, address, style));
                    }
                    Err(error) => address_error = Some(error),
                }}
            };
            let capacity = rows.len().saturating_mul(columns.len());
            let result = if compact {
                let projected_rows = rows.indices().map(|row| physical(&visible_rows, row)).collect::<semio_plugin::UiAssemblyResult<Vec<_>>>()?;
                sheet.visit_coordinates(&projected_rows, &projected_columns, capacity, visit)
            } else {
                let axis = |axis: &semio_plugin::app::FrozenAxis| WorksheetAxisBands { fixed_end: axis.fixed.end, scroll_start: axis.scroll.start, scroll_end: axis.scroll.end };
                sheet.visit_bands(axis(rows), axis(columns), capacity, visit)
            };
            result.map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            if let Some(error) = address_error { return Err(PluginAssemblyError::new("xlsx.cell-address", error)); }
            let formats = (!visible.is_empty()).then(|| number_format::prepare_number_formats_for(document, visible.values().filter_map(|(_, _, style)| *style)).ok()).flatten();
            Ok((visible, formats, projected_columns))
        },
        |row_ordinal, columns, (visible, formats, projected_columns)| {
            let row = physical(&visible_rows, row_ordinal)? as u32 + 1;
            let mut projected = Vec::with_capacity(columns.len());
            let mut cell_ids = Vec::with_capacity(columns.len());
            for &column in projected_columns.iter() {
                let column = column as u32;
                let label = format!("{}{}", column_letter(column), row);
                cell_ids.push(format!("{sheet_id}!{label}"));
                if let Some(anchor) = covered_merge_anchor(&merges, row, column) {
                    let label = crate::worksheet_pin::windows::covered_cell_label(&label, anchor, locale);
                    projected.push(WindowedEditableTableCell::read_only(String::new(), label));
                    continue;
                }
                let cell = visible.get(&(row, column));
                let (value, revision, format) = match cell {
                    Some((cell, address, style)) => {
                        let format = formats.as_ref().zip(*style)
                            .and_then(|(formats, index)| formats.get(index).ok());
                        (render_xlsx_cell_value(&cell.value, &sheet.shared_strings, Some(locale)), address.revision.as_str(), format)
                    }
                    None => (String::new(), worksheet.revision.as_str(), None),
                };
                let range = array_anchors.get(&(row, column)).map(String::as_str);
                let (action, label) = match range {
                    Some(range) => (SET_ARRAY_FORMULA, match locale { Locale::En => format!("{label} array formula {range}"), Locale::De => format!("{label} Matrixformel {range}") }),
                    None => (SET_CELL, label),
                };
                let presentation = cell.and_then(|(cell, _, _)| render_xlsx_cell_presentation(&cell.value, &sheet.shared_strings, format, Some(locale)))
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
            let built = editable_table_window_row_picking_indexed(&format!("{table_id}-row-{row}"), controller_id, locale, columns, projected, Vec::new(), None, &cell_ids)?;
            TableWindowKit::with_row_header(built, &row.to_string())
        },
        Some(&picks),
    )?;
    grid = TableWindowKit::with_row_headers(grid)?;
    if let ui::Component::Table(props) = &mut grid.component {
        if row_total > 0 && column_total > 0 {
            props.keyboard_end = Some(ui::TableCellCoordinate {
                row: visible_rows.visible_before(used.0).saturating_sub(1),
                column: visible_columns.visible_before(used.1.saturating_add(1)).saturating_sub(1),
            });
        }
    }
    Ok(grid)
}

/// ⌨️ Offers the array formula line in the grid window while the `arrayFormula` tool is active; it targets the cells picked in the sheet that window displays.
pub fn engagements<C>(document: &XlsxSnapshot, cfg: &semio_plugin::ConfigView<'_, C>, view: &semio_plugin::ViewModel, interaction: &semio_plugin::app::InteractionView<'_>, controller: &str) -> std::collections::HashMap<String, semio_plugin::WindowEngagement> {
    use crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::view as find_view;
    let Some(tool) = view.active_tool_id.as_deref() else { return Default::default() };
    if !matches!(tool, ARRAY_FORMULA_TOOL_ID | find_view::TOOL_ID | find_view::GOTO_TOOL_ID) { return Default::default(); }
    let Some(window) = view.window_id.as_ref().and_then(|id| view.window_instances.iter().find(|window| &window.id == id && window.window_kind_id == WINDOW_KIND_ID)) else { return Default::default() };
    let Ok(sheets) = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(document) else { return Default::default() };
    let Some((id, name)) = crate::worksheet_pin::displayed_index(document, &sheets, crate::worksheet_pin::config::current(cfg), interaction).and_then(|index| sheets.get(index)) else { return Default::default() };
    let engagement = if tool == ARRAY_FORMULA_TOOL_ID {
        let range = prepare_selected_worksheet(document, id).ok().and_then(|sheet| {
            let ids = crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::visible_selection_ids(sheet.source().1, id, &interaction.selection(CELLS_DOMAIN).ids).ok()?;
            crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::selected_range(id, &ids)
        });
        array_engagement(Some(tool), &window.id, id, name, range.as_deref(), view.locale, controller)
    } else {
        find_view::engagement(Some(tool), &window.id, id, name, view.locale, controller)
    };
    engagement.map(|entry| std::collections::HashMap::from([(window.id.clone(), entry)])).unwrap_or_default()
}

/// 🧮️ The array line for the picked `range` while the `arrayFormula` tool is `active_tool`: only the formula is typed; without a pick it asks for one, and under any other tool there is none.
fn array_engagement(active_tool: Option<&str>, window: &str, id: &str, name: &str, range: Option<&str>, locale: Locale, controller: &str) -> Option<semio_plugin::WindowEngagement> {
    if active_tool != Some(ARRAY_FORMULA_TOOL_ID) { return None; }
    let Some(range) = range else {
        let text = match locale { Locale::En => "Select a contiguous cell range.", Locale::De => "Wählen Sie einen zusammenhängenden Zellbereich aus." };
        return Some(semio_plugin::WindowEngagement {
            session_active: Some(false), options: None, input: None, control: None, controls: None,
            status: Some(vec![semio_plugin::WindowEngagementStatus { id: format!("xlsx-array/{window}/{id}/select-range"), text: text.into() }]),
            possible_engagements: None, requested_utility: None,
        });
    };
    let placeholder = match locale { Locale::En => format!("Array formula for {range} (e.g. =A2:A4*2)"), Locale::De => format!("Matrixformel für {range} (z. B. =A2:A4*2)") };
    let action = semio_plugin::ActionDescriptor { controller_id: controller.into(), action: CREATE_ARRAY_FORMULA.into(), args: Some(semio_plugin::DslValue::object([("sheetName".into(), semio_plugin::DslValue::String(name.into())), ("range".into(), semio_plugin::DslValue::String(range.into())), ("locale".into(), semio_plugin::DslValue::String(locale.as_str().into()))])) };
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

pub fn render_indexed(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, controller_id: &str, publication_revision: semio_plugin::UiPublicationRevision, index: &[(String, String)], selected: Option<usize>, interaction: Option<&semio_plugin::app::InteractionView<'_>>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let ordinal = selected.filter(|ordinal| *ordinal < index.len()).unwrap_or(0);
    let catalogue = catalogue(document)?;
    render_catalogued(document, locale, windows, controller_id, publication_revision, &catalogue, index.get(ordinal), interaction)
}

/// 🧷 Renders the active editor window from its committed worksheet catalogue.
pub fn render_committed<C>(
    doc: &semio_plugin::ArtifactView<'_, XlsxSnapshot>, cfg: &semio_plugin::ConfigView<'_, C>,
    view: &semio_plugin::ViewModel, interaction: &semio_plugin::app::InteractionView<'_>, controller: &str,
) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let catalogue = catalogue(doc.snapshot)?;
    let selection = interaction.selection(crate::worksheet_pin::SHEETS_DOMAIN);
    let selected = crate::worksheet_pin::resolve(&catalogue.sheets, crate::worksheet_pin::config::current(cfg), selection.ids.first().map(String::as_str), catalogue.initial);
    let revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
    let windows = TreeWindows::for_body(view, BODY_KEY);
    render_catalogued(doc.snapshot, view.locale, &windows, controller, revision, &catalogue, catalogue.sheets.get(selected.unwrap_or(0)), Some(interaction))
}

fn catalogue(document: &XlsxSnapshot) -> semio_plugin::UiAssemblyResult<WorksheetCatalogue<'_>> {
    project_worksheet_catalogue(document).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))
}

fn render_catalogued(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, controller_id: &str, publication_revision: semio_plugin::UiPublicationRevision, catalogue: &WorksheetCatalogue<'_>, selected: Option<&(String, String)>, interaction: Option<&semio_plugin::app::InteractionView<'_>>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    match selected {
        Some((id, _)) => {
            let sheet = catalogue.prepare(id).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            let target = interaction.and_then(|interaction| {
                let selected = interaction.selection(CELLS_DOMAIN);
                let id_or_pick = selected.anchor_id.as_ref().or_else(|| selected.ids.first())?;
                let pick = semio_plugin::app::TableCellPick::parse(id_or_pick);
                if pick.is_some_and(|pick| pick.table != crate::worksheet_pin::windows::editor_grid_key(id)) { return None; }
                let scope = pick.map_or(id_or_pick.as_str(), |pick|pick.scope);
                let (owner, row, column) = crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::parse_id(scope)?;
                (owner == id.as_str()).then_some((row, column))
            });
            render_sheet_grid(document, &sheet, id, locale, windows, controller_id, publication_revision, target)
        }
        None => semio_plugin::built_text_node(semio_ui_locale::Label::data(xlsx_editor_labels(locale).sheets.as_str())).map_err(|_| PluginAssemblyError::new("xlsx.empty", "empty worksheet label exceeds the UI bound")),
    }
}

pub fn render_selected(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, controller_id: &str, publication_revision: semio_plugin::UiPublicationRevision, selected: Option<&str>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let catalogue = catalogue(document)?;
    let ordinal = selected.and_then(|name| catalogue.sheets.iter().position(|(_, sheet_name)| sheet_name == name)).unwrap_or(0);
    render_catalogued(document, locale, windows, controller_id, publication_revision, &catalogue, catalogue.sheets.get(ordinal), None)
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

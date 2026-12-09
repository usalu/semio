//! 📋️ The xlsx cell-range clipboard: a copied rectangle travels as tab-separated displayed values (the `text/plain` lane every spreadsheet reads) and as a native packet keeping formulas as formulas; a paste writes each cell through the typed set-cell path, so recalculation, undo and history behave exactly as for typed entry.

use super::{format_xlsx_number, parse_xlsx_cell_value, render_xlsx_cell_value, xlsx_array_groups_in_part, xlsx_partial_array_fault, xlsx_set_cell_plan};
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PasteAnchor, PastePlacement, CLIPBOARD_TEXT_MAX_BYTES};
use semio_plugin::{Fault, MediaClass, MediaForm, MediaType};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{column_index, column_letter};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{xlsx_cell_target_revision, xlsx_worksheet_address, XLSX_MAX_COLUMN, XLSX_MAX_ROW};
use super::edit_rules::{ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::{apply_checked, xlsx_append_recalculated_caches, xlsx_apply_array_creation_into};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{create_array_formula::CreateArrayFormula, replace_array_cells::{ArrayCellValue, ReplaceArrayCells}, XlsxMutation};
use semio_ui_locale::LocalizedLabel;
use std::collections::BTreeMap;

pub mod shift {
    pub use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::shared_formula::translate_formula as shift_formula;
}

/// 🕹️ The framework interaction domain a worksheet cell is picked in; an id is `rId1!B2`, using the workbook relationship ID.
pub const CELLS_DOMAIN: &str = "cells";
pub const CELL_GRANULARITY: &str = "cell";
use crate::worksheet_pin::{WorksheetPin, displayed_index};
pub const SCHEMA: &str = "stdio.xlsx.clipboard.range";
pub const MAX_CELLS: usize = 16_384;

pub fn media_type() -> MediaType {
    MediaType { class: MediaClass::Data, form: MediaForm::Value }
}

/// 🙆️ The native packet and plain spreadsheet text a paste takes.
pub fn accepts() -> Vec<MediaType> {
    vec![media_type(), MediaType { class: MediaClass::Text, form: MediaForm::Document }]
}

/// 🕹️ Declares the `cells` domain, owned by the app-wide `selectCells` Tool whose pick every grid on the same sheet shares (cell ids carry the relationship id), and binds the worksheet grid window kind to it. `broadcast: true` only mirrors the pick to peers as presence.
pub fn install_interaction(definition: &mut semio_plugin::AppDefinition, window_kind_id: &str) {
    definition.interactions.push(semio_plugin::InteractionDefinition {
        id: CELLS_DOMAIN.into(),
        label: LocalizedLabel::native("Cells", "Zellen"),
        granularities: vec![semio_plugin::GranularityDefinition { id: CELL_GRANULARITY.into(), label: LocalizedLabel::native("Cell", "Zelle"), icon_id: "table".into() }],
        hierarchy: semio_plugin::HierarchyProvider::Flat,
        hover: semio_plugin::HoverSpec::default(),
        selection: semio_plugin::SelectionSpec {
            modes: vec![semio_plugin::SelectionMode::Multiple, semio_plugin::SelectionMode::Single],
            methods: vec![semio_plugin::SelectionMethod::Pick],
            merges: vec![semio_plugin::MergeMode::Replace, semio_plugin::MergeMode::Additive, semio_plugin::MergeMode::Subtractive, semio_plugin::MergeMode::Invertive],
            transitive: false,
            broadcast: true,
        },
    });
    definition.scopes.interaction_owners.push(semio_plugin::InteractionOwnerDefinition { interaction_id: CELLS_DOMAIN.into(), owner: semio_plugin::InteractionOwner::Tool(crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::SELECT_CELLS_TOOL_ID.into()) });
    for window in definition.window_kinds.iter_mut().filter(|window| window.id == window_kind_id) {
        window.interactions.push(semio_plugin::InteractionRef::new(CELLS_DOMAIN));
    }
}

/// 🧭️ Resolves the selected relationship in the current workbook, falling back when it no longer exists.
pub fn cell_id(relationship_id: &str, row: u32, column: u32) -> String {
    format!("{relationship_id}!{}{row}", column_letter(column))
}

fn invalid(message: impl std::fmt::Display) -> ClipboardError {
    ClipboardError::ParseFailed(message.to_string())
}

pub fn parse_id(id: &str) -> Option<(&str, u32, u32)> {
    let (sheet, reference) = id.rsplit_once('!')?;
    let (letters, digits) = reference.split_at(reference.find(|character: char| character.is_ascii_digit())?);
    let column = column_index(letters)?;
    let row: u32 = digits.parse().ok()?;
    ((1..=XLSX_MAX_ROW).contains(&row) && column <= XLSX_MAX_COLUMN).then_some((sheet, row, column))
}

#[derive(Clone)]
struct ArrayPacket {
    top: u32,
    left: u32,
    bottom: u32,
    right: u32,
    formula: String,
}

struct Range<'a> {
    sheet: &'a str,
    top: u32,
    left: u32,
    bottom: u32,
    right: u32,
}

impl Range<'_> {
    fn contains(&self, row: u32, column: u32) -> bool {
        (self.top..=self.bottom).contains(&row) && (self.left..=self.right).contains(&column)
    }
}

fn range(ids: &[String]) -> Result<Range<'_>, ClipboardError> {
    let mut cells = ids.iter().map(|id| parse_id(id).ok_or_else(|| invalid(format!("'{id}' is not a worksheet cell"))));
    let (sheet, row, column) = cells.next().ok_or(ClipboardError::EmptySelection)??;
    let mut range = Range { sheet, top: row, left: column, bottom: row, right: column };
    for cell in cells {
        let (other, row, column) = cell?;
        if other != sheet {
            return Err(invalid("the selection spans more than one worksheet"));
        }
        (range.top, range.bottom, range.left, range.right) = (range.top.min(row), range.bottom.max(row), range.left.min(column), range.right.max(column));
    }
    if (range.bottom - range.top + 1) as usize * (range.right - range.left + 1) as usize > MAX_CELLS {
        return Err(invalid(format!("the selection exceeds {MAX_CELLS} cells")));
    }
    Ok(range)
}

/// 🔲️ The A1 rectangle that bounds the `ids` picked in the worksheet `sheet_id` (`B2:B4`, one cell alone `B2`); none while that worksheet holds no pick or the pick is too large to author as one array.
pub fn selected_range(sheet_id: &str, ids: &[String]) -> Option<String> {
    let picked: Vec<String> = ids.iter().filter(|id| parse_id(id).is_some_and(|(sheet, _, _)| sheet == sheet_id)).cloned().collect();
    let bounds = range(&picked).ok()?;
    let corner = |column, row| format!("{}{row}", column_letter(column));
    let (first, last) = (corner(bounds.left, bounds.top), corner(bounds.right, bounds.bottom));
    Some(if first == last { first } else { format!("{first}:{last}") })
}

fn source_text(value: &XlsxCellValue, shared: &[String]) -> String {
    render_xlsx_cell_value(value, shared, None)
}

fn displayed_text(value: &XlsxCellValue, shared: &[String]) -> String {
    match value {
        XlsxCellValue::Number(number) => format_xlsx_number(*number, None),
        XlsxCellValue::SharedString(index) => shared.get(*index).cloned().unwrap_or_else(|| format!("#{index}")),
        XlsxCellValue::InlineString(text) | XlsxCellValue::Error(text) => text.clone(),
        XlsxCellValue::Boolean(flag) => if *flag { "TRUE" } else { "FALSE" }.into(),
        XlsxCellValue::Formula { cached, .. } => cached.as_deref().map(|cached| displayed_text(cached, shared)).unwrap_or_default(),
        XlsxCellValue::Empty => String::new(),
    }
}

pub fn tab_separated(rows: &[Vec<String>]) -> String {
    let field = |text: &String| if text.contains(['\t', '\n', '\r', '"']) { format!("\"{}\"", text.replace('"', "\"\"")) } else { text.clone() };
    let record = |row: &Vec<String>| match row.as_slice() {
        [text] if text.is_empty() => "\"\"".to_string(),
        _ => row.iter().map(field).collect::<Vec<_>>().join("\t"),
    };
    rows.iter().map(record).collect::<Vec<_>>().join("\n")
}

pub fn parse_tab_separated(text: &str) -> Result<Vec<Vec<String>>, ClipboardError> {
    let (mut rows, mut row, mut field, mut quoted, mut pending) = (Vec::new(), Vec::new(), String::new(), false, false);
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match (quoted, character) {
            (true, '"') if characters.peek() == Some(&'"') => {
                field.push('"');
                characters.next();
            }
            (true, '"') => quoted = false,
            (true, other) => field.push(other),
            (false, '"') if field.is_empty() => {
                quoted = true;
                pending = true;
            }
            (false, '\t') => {
                row.push(std::mem::take(&mut field));
                pending = true;
            }
            (false, '\r') => {}
            (false, '\n') => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                pending = false;
            }
            (false, other) => {
                field.push(other);
                pending = true;
            }
        }
    }
    if quoted {
        return Err(invalid("unterminated quoted field"));
    }
    if pending {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

/// 📋️ Copies the bounding rectangle of the selected cells of one worksheet: the packet keeps formulas as `=expr` source and literal text spelled for re-entry, the text lane carries displayed values.
pub fn copy(snapshot: &XlsxSnapshot, ids: &[String], source: &str) -> Result<ClipboardFragment, ClipboardError> {
    let range = range(ids)?;
    let (sheet, shared_strings) = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_selected_worksheet(snapshot, range.sheet).map_err(invalid)?;
    let sheet_name = &sheet.name;
    let cells: BTreeMap<(u32, u32), &XlsxCellValue> = sheet.cells.iter().filter(|cell| range.contains(cell.row, cell.col)).map(|cell| ((cell.row, cell.col), &cell.value)).collect();
    let project = |text: fn(&XlsxCellValue, &[String]) -> String| -> Vec<Vec<String>> {
        (range.top..=range.bottom).map(|row| (range.left..=range.right).map(|column| cells.get(&(row, column)).map(|value| text(value, &shared_strings)).unwrap_or_default()).collect()).collect()
    };
    let worksheet = xlsx_worksheet_address(snapshot, sheet_name).map_err(invalid)?;
    let mut arrays = Vec::new();
    for group in xlsx_array_groups_in_part(snapshot, &worksheet.part_path).map_err(invalid)? {
        if range.top > group.last_row || range.bottom < group.first_row || range.left > group.last_col || range.right < group.first_col { continue; }
        if !range.contains(group.first_row, group.first_col) || !range.contains(group.last_row, group.last_col) {
            return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN)));
        }
        let Some(XlsxCellValue::Formula { expr, .. }) = cells.get(&(group.first_row, group.first_col)).copied() else { return Err(invalid("array formula anchor is missing")); };
        arrays.push(serde_json::json!({ "top": group.first_row - range.top, "left": group.first_col - range.left, "bottom": group.last_row - range.top, "right": group.last_col - range.left, "formula": expr }));
    }
    let packet = serde_json::json!({ "sheet": sheet_name, "row": range.top, "column": range.left, "cells": project(source_text), "arrays": arrays });
    let pack_bytes = serde_json::to_vec(&packet).map_err(invalid)?;
    let text = tab_separated(&project(displayed_text));
    if pack_bytes.len() > CLIPBOARD_TEXT_MAX_BYTES || text.len() > CLIPBOARD_TEXT_MAX_BYTES {
        return Err(invalid("the selection exceeds the clipboard capacity"));
    }
    let label = format!("{}!{}{}:{}{}", sheet_name, column_letter(range.left), range.top, column_letter(range.right), range.bottom);
    Ok(ClipboardFragment { schema: SCHEMA.into(), media_type: media_type(), dsl_text: text, pack_bytes: Some(pack_bytes), source_app: source.into(), label })
}

fn write(snapshot: &XlsxSnapshot, sheet: &str, entries: impl IntoIterator<Item = (u32, u32, String)>, clear_selection: Option<&Range<'_>>, arrays: Vec<ArrayPacket>, fault_prefix: &'static str) -> Result<Vec<XlsxMutation>, Fault> {
    let worksheet = xlsx_worksheet_address(snapshot, sheet).map_err(Fault::from)?;
    let groups = xlsx_array_groups_in_part(snapshot, &worksheet.part_path).map_err(Fault::from)?;
    let mut entries: BTreeMap<_, _> = entries.into_iter().map(|(row, column, text)| ((row, column), text)).collect();
    let mut working = snapshot.clone();
    let mut planned = Vec::new();
    for array in arrays {
        let worksheet = xlsx_worksheet_address(&working, sheet).map_err(Fault::from)?;
        let creation = CreateArrayFormula { worksheet, first_row: array.top, first_col: array.left, last_row: array.bottom, last_col: array.right, formula: array.formula };
        xlsx_apply_array_creation_into(&mut working, &creation).map_err(Fault::from)?;
        for row in creation.first_row..=creation.last_row {
            for column in creation.first_col..=creation.last_col { entries.remove(&(row, column)); }
        }
        planned.push(XlsxMutation::CreateArrayFormula(creation));
    }
    for group in groups.into_iter().filter(|group| !group.is_single()) {
        let (first_row, first_col, last_row, last_col) = (group.first_row, group.first_col, group.last_row, group.last_col);
        let area = u64::from(last_row - first_row + 1) * u64::from(last_col - first_col + 1);
        let covered = if let Some(selection) = clear_selection {
            if selection.top > last_row || selection.bottom < first_row || selection.left > last_col || selection.right < first_col {
                continue;
            }
            selection.contains(first_row, first_col) && selection.contains(last_row, last_col)
        } else {
            let count = entries.range((first_row, 0)..=(last_row, XLSX_MAX_COLUMN)).filter(|&(&(row, column), _)| group.contains(row, column)).count() as u64;
            if count == 0 { continue; }
            count == area
        };
        if !covered { return Err(xlsx_partial_array_fault(None)); }
        let mut cells = Vec::with_capacity(area as usize);
        for row in first_row..=last_row {
            for column in first_col..=last_col {
                let text = entries.remove(&(row, column)).unwrap_or_default();
                cells.push(ArrayCellValue { row, column, value: parse_xlsx_cell_value(&text, None) });
            }
        }
        let worksheet = xlsx_worksheet_address(&working, sheet).map_err(Fault::from)?;
        let mutation = XlsxMutation::ReplaceArrayCells(ReplaceArrayCells { worksheet, first_row, first_col, last_row, last_col, cells, restore: None });
        apply_checked(&mut working, &mutation).ok_or_else(|| Fault::from(format!("{fault_prefix}.clipboard-refused")))?;
        planned.push(mutation);
    }
    for ((row, column), text) in entries {
        let revision = xlsx_cell_target_revision(&working, sheet, row, column).map_err(Fault::from)?;
        for mutation in xlsx_set_cell_plan(&working, sheet, row, column, &revision, &text, None, fault_prefix)? {
            apply_checked(&mut working, &mutation).ok_or_else(|| Fault::from(format!("{fault_prefix}.clipboard-refused")))?;
            planned.push(mutation);
        }
    }
    Ok(if planned.is_empty() { planned } else { xlsx_append_recalculated_caches(snapshot, working, planned) })
}

/// ✂️ Clears every occupied selected cell exactly as an emptied typed entry would: unstyled cells are removed, styled cells keep their formatting.
pub fn cut(snapshot: &XlsxSnapshot, ids: &[String], fault_prefix: &'static str) -> Vec<XlsxMutation> {
    let Ok(range) = range(ids) else { return Vec::new() };
    let Ok(index) = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(snapshot) else { return Vec::new() };
    let Some((_, name)) = index.iter().find(|(id, _)| id.as_str() == range.sheet) else { return Vec::new() };
    let Ok(workbook) = snapshot.project_workbook() else { return Vec::new() };
    let Some(sheet) = workbook.sheets.iter().find(|sheet| &sheet.name == name) else { return Vec::new() };
    let entries = sheet.cells.iter().filter(|cell| range.contains(cell.row, cell.col)).map(|cell| (cell.row, cell.col, String::new()));
    write(snapshot, name, entries, Some(&range), Vec::new(), fault_prefix).unwrap_or_default()
}

fn active_cells(snapshot: &XlsxSnapshot, pin: Option<&WorksheetPin>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<(usize, Vec<String>), ClipboardError> {
    let index = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(snapshot).map_err(invalid)?;
    let ordinal = displayed_index(&index, pin, interaction).ok_or(ClipboardError::EmptySelection)?;
    let id = &index[ordinal].0;
    let cells = interaction.selection(CELLS_DOMAIN).ids.iter().filter(|cell| parse_id(cell).is_some_and(|(sheet, _, _)| sheet == id.as_str())).cloned().collect();
    Ok((ordinal, cells))
}

/// 📋️ Copies only cells belonging to the currently displayed worksheet.
pub fn copy_active(snapshot: &XlsxSnapshot, pin: Option<&WorksheetPin>, interaction: &semio_plugin::app::InteractionView<'_>, source: &str) -> Result<ClipboardFragment, ClipboardError> {
    let (_, cells) = active_cells(snapshot, pin, interaction)?;
    copy(snapshot, &cells, source)
}

/// ✂️ Cuts only cells belonging to the currently displayed worksheet.
pub fn cut_active(snapshot: &XlsxSnapshot, pin: Option<&WorksheetPin>, interaction: &semio_plugin::app::InteractionView<'_>, fault_prefix: &'static str) -> Vec<XlsxMutation> {
    let Ok((_, cells)) = active_cells(snapshot, pin, interaction) else { return Vec::new() };
    cut(snapshot, &cells, fault_prefix)
}

/// 🎯️ Resolves implicit paste placement against the displayed worksheet and its selected cells.
pub fn placement_active(snapshot: &XlsxSnapshot, pin: Option<&WorksheetPin>, interaction: &semio_plugin::app::InteractionView<'_>, requested: PastePlacement) -> PastePlacement {
    if requested.position.is_some() { return requested; }
    let Ok((ordinal, cells)) = active_cells(snapshot, pin, interaction) else { return requested };
    if let Ok(range) = range(&cells) {
        return PastePlacement { position: Some([f64::from(range.left), f64::from(range.top), ordinal as f64]), ..requested };
    }
    PastePlacement { anchor: PasteAnchor::TopLeft, position: Some([0.0, 1.0, ordinal as f64]), ..requested }
}

/// 🎯️ Anchors a paste that names no position at the top-left cell of the selected rectangle as `[column, row, worksheet ordinal]`.
pub fn placement(snapshot: &XlsxSnapshot, ids: &[String], requested: PastePlacement) -> PastePlacement {
    if requested.position.is_some() {
        return requested;
    }
    let Ok(range) = range(ids) else { return requested };
    let Ok(index) = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(snapshot) else { return requested };
    let Some(ordinal) = index.iter().position(|(id, _)| id.as_str() == range.sheet) else { return requested };
    PastePlacement { position: Some([f64::from(range.left), f64::from(range.top), ordinal as f64]), ..requested }
}

fn decode(fragment: &ClipboardFragment) -> Result<(Vec<Vec<String>>, Option<(u32, u32)>, Vec<ArrayPacket>), ClipboardError> {
    let mut origin = None;
    let mut arrays: Vec<ArrayPacket> = Vec::new();
    let rows = if fragment.schema == SCHEMA {
        let bytes = fragment.pack_bytes.as_deref().filter(|bytes| bytes.len() <= CLIPBOARD_TEXT_MAX_BYTES).ok_or_else(|| invalid("missing worksheet clipboard packet"))?;
        let packet: serde_json::Value = serde_json::from_slice(bytes).map_err(invalid)?;
        if !packet.as_object().is_some_and(|fields| fields.len() == 5 && packet["sheet"].is_string()) {
            return Err(invalid("malformed worksheet clipboard packet"));
        }
        let coordinate = |key: &str| packet[key].as_u64().and_then(|number| u32::try_from(number).ok());
        origin = Some(coordinate("row").filter(|row| *row > 0 && *row <= XLSX_MAX_ROW).zip(coordinate("column").filter(|column| *column <= XLSX_MAX_COLUMN)).ok_or_else(|| invalid("malformed worksheet clipboard origin"))?);
        for value in packet["arrays"].as_array().ok_or_else(|| invalid("malformed worksheet clipboard arrays"))? {
            if !value.as_object().is_some_and(|fields| fields.len() == 5) { return Err(invalid("malformed worksheet clipboard array")); }
            let coord = |key: &str| value[key].as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| invalid("malformed worksheet clipboard array"));
            let array = ArrayPacket { top: coord("top")?, left: coord("left")?, bottom: coord("bottom")?, right: coord("right")?, formula: value["formula"].as_str().filter(|s| !s.trim().is_empty()).ok_or_else(|| invalid("malformed worksheet clipboard array formula"))?.into() };
            if array.top > array.bottom || array.left > array.right || arrays.iter().any(|other| array.top <= other.bottom && other.top <= array.bottom && array.left <= other.right && other.left <= array.right) { return Err(invalid("overlapping or invalid worksheet clipboard arrays")); }
            arrays.push(array);
        }
        let text = |value: &serde_json::Value| -> Result<String, ClipboardError> { value.as_str().map(str::to_string).ok_or_else(|| invalid("malformed worksheet clipboard packet")) };
        let malformed = || invalid("malformed worksheet clipboard packet");
        let row = |row: &serde_json::Value| -> Result<Vec<String>, ClipboardError> { row.as_array().ok_or_else(malformed)?.iter().map(text).collect() };
        packet["cells"].as_array().ok_or_else(malformed)?.iter().map(row).collect::<Result<Vec<Vec<String>>, ClipboardError>>()?
    } else {
        if fragment.dsl_text.len() > CLIPBOARD_TEXT_MAX_BYTES {
            return Err(invalid("the clipboard text exceeds the clipboard capacity"));
        }
        parse_tab_separated(&fragment.dsl_text)?
    };
    if !(1..=MAX_CELLS).contains(&rows.iter().map(Vec::len).sum::<usize>()) {
        return Err(invalid("the clipboard holds no cells or more than the paste capacity"));
    }
    if arrays.iter().any(|array| array.bottom as usize >= rows.len() || (array.top..=array.bottom).any(|row| array.right as usize >= rows[row as usize].len())) {
        return Err(invalid("worksheet clipboard array leaves the copied rectangle"));
    }
    Ok((rows, origin, arrays))
}

/// 📥️ Pastes a copied packet or plain tab-separated text with its top-left cell at the placement (`[column, row, worksheet ordinal]`, default A1 of the first worksheet); each cell is entered like typed text, so numbers, booleans, `=formulas` and `'literals` infer identically and an empty field clears its target.
pub fn paste(snapshot: &XlsxSnapshot, fragment: &ClipboardFragment, placement: &PastePlacement, fault_prefix: &'static str) -> Result<Vec<XlsxMutation>, ClipboardError> {
    let (rows, origin, arrays) = decode(fragment)?;
    let (height, width) = (rows.len() as f64, rows.iter().map(Vec::len).max().unwrap_or(0) as f64);
    let [column, row, ordinal] = placement.position.unwrap_or([0.0, 1.0, 0.0]);
    let (shift_x, shift_y) = match placement.anchor {
        PasteAnchor::Original | PasteAnchor::TopLeft => (0.0, 0.0),
        PasteAnchor::TopRight => (width - 1.0, 0.0),
        PasteAnchor::BottomLeft => (0.0, height - 1.0),
        PasteAnchor::BottomRight => (width - 1.0, height - 1.0),
        PasteAnchor::Middle | PasteAnchor::Centroid => ((width - 1.0).div_euclid(2.0), (height - 1.0).div_euclid(2.0)),
    };
    let (left, top) = (column - shift_x, row - shift_y);
    let whole = |value: f64| value.is_finite() && value >= 0.0 && value.fract() == 0.0;
    if !(whole(left) && whole(ordinal) && top >= 1.0 && top.fract() == 0.0 && left + width - 1.0 <= f64::from(XLSX_MAX_COLUMN) && top + height - 1.0 <= f64::from(XLSX_MAX_ROW)) {
        return Err(invalid("the paste would leave the worksheet grid"));
    }
    let workbook = snapshot.project_workbook().map_err(invalid)?;
    let sheet = workbook.sheets.get(ordinal as usize).ok_or_else(|| invalid("the paste target worksheet does not exist"))?;
    let offset = origin.map(|(source_row, source_column)| (i64::from(top as u32) - i64::from(source_row), i64::from(left as u32) - i64::from(source_column)));
    let relocate = move |text: String| match offset {
        Some((rows, columns)) if text.starts_with('=') => format!("={}", shift::shift_formula(&text[1..], rows, columns)),
        _ => text,
    };
    let entries = rows.into_iter().enumerate().flat_map(|(y, cells)| cells.into_iter().enumerate().map(move |(x, text)| (top as u32 + y as u32, left as u32 + x as u32, relocate(text))));
    let arrays = arrays.into_iter().map(|array| ArrayPacket {
        top: top as u32 + array.top, left: left as u32 + array.left, bottom: top as u32 + array.bottom, right: left as u32 + array.right,
        formula: match offset { Some((rows, columns)) => shift::shift_formula(&array.formula, rows, columns), None => array.formula },
    }).collect();
    write(snapshot, &sheet.name, entries, None, arrays, fault_prefix).map_err(ClipboardError::Refused)
}

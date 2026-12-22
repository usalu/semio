//! 📋️ Copies a cell rectangle as tab-separated values and a typed native packet with source formulas.

use super::{parse_xlsx_cell_value, render_xlsx_cell_presentation, xlsx_array_groups_in_part, xlsx_partial_array_fault, xlsx_plan_cell_entry, xlsx_prepare_edited_worksheet, CellEntry, CellEntryValue};
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PasteAnchor, PastePlacement, CLIPBOARD_TEXT_MAX_BYTES};
use semio_plugin::{Fault, MediaClass, MediaForm, MediaType};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{PreparedWorksheet, prepare_selected_worksheet, project_worksheet_index};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{column_index, column_letter};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{xlsx_cell_address, xlsx_worksheet_address, xlsx_worksheet_part_path, XLSX_MAX_COLUMN, XLSX_MAX_ROW};
use super::edit_rules::{ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN, CLIPBOARD_DISJOINT_SELECTION, CLIPBOARD_DISJOINT_SELECTION_EN};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::array_formula_groups;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::{apply_checked, xlsx_append_recalculated_caches, xlsx_apply_array_creation_into};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{create_array_formula::CreateArrayFormula, replace_array_cells::{ArrayCellValue, ReplaceArrayCells}, update_array_formula::UpdateArrayFormula, XlsxMutation};
use semio_ui_locale::LocalizedLabel;
use std::{borrow::Cow, collections::{BTreeMap, HashSet}};

pub mod shift {
    pub use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::shared_formula::translate_formula as shift_formula;
}

/// 🕹️ The framework interaction domain a worksheet cell is picked in; an id is `rId1!B2`, using the workbook relationship ID.
pub const CELLS_DOMAIN: &str = "cells";
pub const CELL_GRANULARITY: &str = "cell";
use crate::worksheet_pin::{WorksheetPin, displayed_index};
pub const SCHEMA: &str = "stdio.xlsx.clipboard.typed-range";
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

impl ArrayPacket {
    fn bounds(&self) -> [u32; 4] {
        [self.top, self.left, self.bottom, self.right]
    }
}

struct Range<'a> {
    sheet: &'a str,
    top: u32,
    left: u32,
    bottom: u32,
    right: u32,
}

impl Range<'_> {
    fn area(&self) -> u64 {
        u64::from(self.bottom - self.top + 1) * u64::from(self.right - self.left + 1)
    }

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
    if range.area() > MAX_CELLS as u64 {
        return Err(invalid(format!("the selection exceeds {MAX_CELLS} cells")));
    }
    Ok(range)
}

fn clipboard_rectangle(ids: &[String]) -> Result<Range<'_>, ClipboardError> {
    let bounds = range(ids)?;
    let picked = ids.iter().filter_map(|id| parse_id(id).map(|(_, row, column)| (row, column))).collect::<HashSet<_>>();
    if picked.len() as u64 != bounds.area() {
        return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, CLIPBOARD_DISJOINT_SELECTION, CLIPBOARD_DISJOINT_SELECTION_EN)));
    }
    Ok(bounds)
}

/// 🔲️ The A1 rectangle that bounds the `ids` picked in the worksheet `sheet_id` (`B2:B4`, one cell alone `B2`); none while that worksheet holds no pick or the pick is too large to author as one array.
pub fn selected_range(sheet_id: &str, ids: &[String]) -> Option<String> {
    let picked: Vec<String> = ids.iter().filter(|id| parse_id(id).is_some_and(|(sheet, _, _)| sheet == sheet_id)).cloned().collect();
    let bounds = range(&picked).ok()?;
    let corner = |column, row| format!("{}{row}", column_letter(column));
    let (first, last) = (corner(bounds.left, bounds.top), corner(bounds.right, bounds.bottom));
    Some(if first == last { first } else { format!("{first}:{last}") })
}

fn packet_cell(value: &XlsxCellValue, shared: &[String]) -> Result<serde_json::Value, ClipboardError> {
    use serde_json::Value as Json;
    Ok(match value {
        XlsxCellValue::Empty => Json::Null,
        XlsxCellValue::Boolean(flag) => Json::Bool(*flag),
        XlsxCellValue::Number(number) => Json::Number(serde_json::Number::from_f64(*number).ok_or_else(|| invalid("invalid clipboard number"))?),
        XlsxCellValue::SharedString(index) => Json::String(shared.get(*index).cloned().ok_or_else(|| invalid("invalid clipboard shared string"))?),
        XlsxCellValue::InlineString(text) => Json::String(text.clone()),
        XlsxCellValue::Error(error) => serde_json::json!({ "error": error }),
        XlsxCellValue::Formula { expr, .. } => serde_json::json!({ "formula": expr }),
    })
}

fn decode_packet_cell(value: &serde_json::Value) -> Result<XlsxCellValue, ClipboardError> {
    use serde_json::Value as Json;
    let malformed = || invalid("malformed worksheet clipboard cell");
    match value {
        Json::Null => Ok(XlsxCellValue::Empty),
        Json::Bool(value) => Ok(XlsxCellValue::Boolean(*value)),
        Json::Number(value) => value.as_f64().filter(|value| value.is_finite()).map(XlsxCellValue::Number).ok_or_else(malformed),
        Json::String(value) => Ok(XlsxCellValue::InlineString(value.clone())),
        Json::Object(fields) if fields.len() == 1 => {
            if let Some(expr) = fields.get("formula").and_then(Json::as_str) {
                return Ok(XlsxCellValue::Formula { expr: expr.into(), cached: None });
            }
            fields.get("error").and_then(Json::as_str).map(|value| XlsxCellValue::Error(value.into())).ok_or_else(malformed)
        }
        _ => Err(malformed()),
    }
}

fn displayed_text(value: &XlsxCellValue, shared: &[String]) -> String {
    render_xlsx_cell_presentation(value, shared, None, None).unwrap_or_default()
}

fn append_tab_separated_field(out: &mut String, text: &str, single_column: bool, limit: usize) -> bool {
    let quoted = single_column && text.is_empty() || text.contains(['\t', '\n', '\r', '"']);
    let escaping = if quoted { 2 + text.bytes().filter(|byte| *byte == b'"').count() } else { 0 };
    if out.len().saturating_add(text.len()).saturating_add(escaping) > limit {
        return false;
    }
    if quoted {
        out.push('"');
        for part in text.split_inclusive('"') {
            out.push_str(part);
            if part.ends_with('"') { out.push('"'); }
        }
        out.push('"');
    } else {
        out.push_str(text);
    }
    true
}

pub fn tab_separated(rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for (row_index, row) in rows.iter().enumerate() {
        if row_index != 0 { out.push('\n'); }
        for (column_index, text) in row.iter().enumerate() {
            if column_index != 0 { out.push('\t'); }
            append_tab_separated_field(&mut out, text, row.len() == 1, usize::MAX);
        }
    }
    out
}

pub fn parse_tab_separated(text: &str) -> Result<Vec<Vec<String>>, ClipboardError> {
    let (mut rows, mut row, mut field, mut quoted, mut pending) = (Vec::new(), Vec::new(), String::new(), false, false);
    let mut remaining = MAX_CELLS;
    let mut finish_field = |row: &mut Vec<String>, field: &mut String| -> Result<(), ClipboardError> {
        remaining = remaining.checked_sub(1).ok_or_else(|| invalid("the clipboard holds more than the paste capacity"))?;
        row.push(std::mem::take(field));
        Ok(())
    };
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
                finish_field(&mut row, &mut field)?;
                pending = true;
            }
            (false, '\r' | '\n') => {
                if character == '\r' && characters.peek() == Some(&'\n') {
                    characters.next();
                }
                finish_field(&mut row, &mut field)?;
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
        finish_field(&mut row, &mut field)?;
        rows.push(row);
    }
    Ok(rows)
}

fn project_clipboard_selection<'a>(snapshot: &'a XlsxSnapshot, range: &Range<'_>) -> Result<(PreparedWorksheet<'a>, Vec<XlsxCell>), ClipboardError> {
    let sheet = prepare_selected_worksheet(snapshot, range.sheet).map_err(invalid)?;
    let rows = (range.top - 1) as usize..range.bottom as usize;
    let columns = range.left as usize..range.right as usize + 1;
    let cells = sheet.project_window(rows, columns).map_err(invalid)?;
    Ok((sheet, cells))
}

/// 📋️ Copies a rectangle as exact worksheet values and portable tab-separated text.
pub fn copy(snapshot: &XlsxSnapshot, ids: &[String], source: &str) -> Result<ClipboardFragment, ClipboardError> {
    use serde_json::Value as Json;
    let range = clipboard_rectangle(ids)?;
    let (sheet, selection) = project_clipboard_selection(snapshot, &range)?;
    let sheet_name = &sheet.name;
    let cells: BTreeMap<_, _> = selection.iter().map(|cell| ((cell.row, cell.col), &cell.value)).collect();
    let mut arrays = Vec::new();
    for group in array_formula_groups(sheet.source().1).map_err(invalid)? {
        if range.top > group.last_row || range.bottom < group.first_row || range.left > group.last_col || range.right < group.first_col { continue; }
        if !range.contains(group.first_row, group.first_col) || !range.contains(group.last_row, group.last_col) {
            return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN)));
        }
        let Some(XlsxCellValue::Formula { expr, .. }) = cells.get(&(group.first_row, group.first_col)).copied() else { return Err(invalid("array formula anchor is missing")); };
        arrays.push(serde_json::json!({ "top": group.first_row - range.top, "left": group.first_col - range.left, "bottom": group.last_row - range.top, "right": group.last_col - range.left, "formula": expr }));
    }
    let empty = XlsxCellValue::Empty;
    let rows = (range.bottom - range.top + 1) as usize;
    let columns = (range.right - range.left + 1) as usize;
    let mut packet_rows = Vec::with_capacity(rows);
    let mut text = String::new();
    for row in range.top..=range.bottom {
        let mut packet = Vec::with_capacity(columns);
        if row != range.top { text.push('\n'); }
        for column in range.left..=range.right {
            if column != range.left { text.push('\t'); }
            let value = cells.get(&(row, column)).copied().unwrap_or(&empty);
            if !append_tab_separated_field(&mut text, &displayed_text(value, &sheet.shared_strings), columns == 1, CLIPBOARD_TEXT_MAX_BYTES) {
                return Err(invalid("the selection exceeds the clipboard capacity"));
            }
            packet.push(packet_cell(value, &sheet.shared_strings)?);
        }
        packet_rows.push(Json::Array(packet));
    }
    let packet = Json::Object(serde_json::Map::from_iter([
        ("sheet".into(), Json::String(sheet_name.clone())),
        ("row".into(), Json::from(range.top)),
        ("column".into(), Json::from(range.left)),
        ("cells".into(), Json::Array(packet_rows)),
        ("arrays".into(), Json::Array(arrays)),
    ]));
    let pack_bytes = serde_json::to_vec(&packet).map_err(invalid)?;
    if pack_bytes.len() > CLIPBOARD_TEXT_MAX_BYTES {
        return Err(invalid("the selection exceeds the clipboard capacity"));
    }
    let label = format!("{}!{}{}:{}{}", sheet_name, column_letter(range.left), range.top, column_letter(range.right), range.bottom);
    Ok(ClipboardFragment { schema: SCHEMA.into(), media_type: media_type(), dsl_text: text, pack_bytes: Some(pack_bytes), source_app: source.into(), label })
}

fn write(snapshot: &XlsxSnapshot, sheet: &str, part_path: &str, entries: impl IntoIterator<Item = (u32, u32, XlsxCellValue)>, clear_selection: Option<&Range<'_>>, arrays: Vec<ArrayPacket>, fault_prefix: &'static str) -> Result<Vec<XlsxMutation>, Fault> {
    let groups = xlsx_array_groups_in_part(snapshot, part_path).map_err(Fault::from)?;
    let anchors: HashSet<_> = if arrays.is_empty() {
        HashSet::new()
    } else {
        let existing: HashSet<_> = groups.iter().map(|group| [group.first_row, group.first_col, group.last_row, group.last_col]).collect();
        arrays.iter().filter(|array| existing.contains(&array.bounds())).map(|array| (array.top, array.left)).collect()
    };
    let mut existing_formulas = BTreeMap::new();
    if !anchors.is_empty() {
        let target = xlsx_prepare_edited_worksheet(snapshot, sheet, fault_prefix)?;
        let rows: HashSet<_> = anchors.iter().map(|&(row, _)| row).collect();
        let cells = target.project_matching(|row| rows.contains(&row), |row, column| anchors.contains(&(row, column))).map_err(|error| Fault::from(error.to_string()))?;
        for cell in cells {
            let XlsxCellValue::Formula { expr, .. } = cell.value else { return Err(Fault::from(format!("{fault_prefix}.clipboard-refused"))) };
            existing_formulas.insert((cell.row, cell.col), expr);
        }
    }
    let mut entries: BTreeMap<_, _> = entries.into_iter().map(|(row, column, value)| ((row, column), value)).collect();
    let mut working = Cow::Borrowed(snapshot);
    let mut planned = Vec::new();
    for array in arrays {
        if let Some(current) = existing_formulas.get(&(array.top, array.left)) {
            if current != &array.formula {
                let address = xlsx_cell_address(&working, sheet, array.top, array.left).map_err(Fault::from)?;
                let update = XlsxMutation::UpdateArrayFormula(UpdateArrayFormula { address, formula: Some(array.formula), cache: None, restore: None });
                apply_checked(working.to_mut(), &update).ok_or_else(|| Fault::from(format!("{fault_prefix}.clipboard-refused")))?;
                planned.push(update);
            }
        } else {
            let worksheet = xlsx_worksheet_address(&working, sheet).map_err(Fault::from)?;
            let creation = CreateArrayFormula { worksheet, first_row: array.top, first_col: array.left, last_row: array.bottom, last_col: array.right, dynamic: false, formula: array.formula };
            xlsx_apply_array_creation_into(working.to_mut(), &creation).map_err(Fault::from)?;
            planned.push(XlsxMutation::CreateArrayFormula(creation));
        }
        for row in array.top..=array.bottom {
            for column in array.left..=array.right { entries.remove(&(row, column)); }
        }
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
                let value = entries.remove(&(row, column)).unwrap_or_default();
                cells.push(ArrayCellValue { row, column, value });
            }
        }
        let worksheet = xlsx_worksheet_address(&working, sheet).map_err(Fault::from)?;
        let mutation = XlsxMutation::ReplaceArrayCells(ReplaceArrayCells { worksheet, first_row, first_col, last_row, last_col, cells, restore: None });
        apply_checked(working.to_mut(), &mutation).ok_or_else(|| Fault::from(format!("{fault_prefix}.clipboard-refused")))?;
        planned.push(mutation);
    }
    if !entries.is_empty() {
        let target = xlsx_prepare_edited_worksheet(&working, sheet, fault_prefix)?;
        let rows: HashSet<_> = entries.keys().map(|&(row, _)| row).collect();
        let current: BTreeMap<_, _> = target.project_matching(|row| rows.contains(&row), |row, column| entries.contains_key(&(row, column))).map_err(|error| Fault::from(error.to_string()))?
            .into_iter().map(|cell| ((cell.row, cell.col), cell.value)).collect();
        let shared_strings = target.shared_strings;
        for ((row, column), value) in entries {
            let entry = CellEntry { sheet_name: sheet, row, column, value: CellEntryValue::Exact(value), revision: None };
            if let Some(mutation) = xlsx_plan_cell_entry(&working, entry, current.get(&(row, column)), &shared_strings, fault_prefix)? {
                apply_checked(working.to_mut(), &mutation).ok_or_else(|| Fault::from(format!("{fault_prefix}.clipboard-refused")))?;
                planned.push(mutation);
            }
        }
    }
    Ok(if planned.is_empty() { planned } else { xlsx_append_recalculated_caches(snapshot, working.into_owned(), planned) })
}

/// ✂️ Clears every occupied selected cell exactly as an emptied typed entry would: unstyled cells are removed, styled cells keep their formatting.
pub fn cut(snapshot: &XlsxSnapshot, ids: &[String], fault_prefix: &'static str) -> Vec<XlsxMutation> {
    let Ok(range) = clipboard_rectangle(ids) else { return Vec::new() };
    let Ok((sheet, cells)) = project_clipboard_selection(snapshot, &range) else { return Vec::new() };
    let Ok(part_path) = xlsx_worksheet_part_path(snapshot, &sheet.name) else { return Vec::new() };
    if part_path != sheet.source().0 { return Vec::new(); }
    let entries = cells.into_iter().map(|cell| (cell.row, cell.col, XlsxCellValue::Empty));
    write(snapshot, &sheet.name, &part_path, entries, Some(&range), Vec::new(), fault_prefix).unwrap_or_default()
}

fn active_cells(snapshot: &XlsxSnapshot, pin: Option<&WorksheetPin>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<(usize, Vec<String>), ClipboardError> {
    let index = project_worksheet_index(snapshot).map_err(invalid)?;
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
    let Ok(index) = project_worksheet_index(snapshot) else { return requested };
    let Some(ordinal) = index.iter().position(|(id, _)| id.as_str() == range.sheet) else { return requested };
    PastePlacement { position: Some([f64::from(range.left), f64::from(range.top), ordinal as f64]), ..requested }
}

fn decode(fragment: &ClipboardFragment) -> Result<(Vec<Vec<XlsxCellValue>>, Option<(u32, u32)>, Vec<ArrayPacket>), ClipboardError> {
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
            if array.top > array.bottom || array.left > array.right { return Err(invalid("invalid worksheet clipboard array bounds")); }
            arrays.push(array);
        }
        let malformed = || invalid("malformed worksheet clipboard packet");
        let row = |row: &serde_json::Value| -> Result<Vec<XlsxCellValue>, ClipboardError> { row.as_array().ok_or_else(malformed)?.iter().map(decode_packet_cell).collect() };
        packet["cells"].as_array().ok_or_else(malformed)?.iter().map(row).collect::<Result<Vec<_>, _>>()?
    } else {
        if fragment.dsl_text.len() > CLIPBOARD_TEXT_MAX_BYTES {
            return Err(invalid("the clipboard text exceeds the clipboard capacity"));
        }
        parse_tab_separated(&fragment.dsl_text)?.into_iter().map(|row| row.into_iter().map(|text| parse_xlsx_cell_value(&text, None)).collect()).collect()
    };
    if !(1..=MAX_CELLS).contains(&rows.iter().map(Vec::len).sum::<usize>()) {
        return Err(invalid("the clipboard holds no cells or more than the paste capacity"));
    }
    let mut array_cells = HashSet::new();
    for array in &arrays {
        if array.bottom as usize >= rows.len() {
            return Err(invalid("worksheet clipboard array leaves the copied rectangle"));
        }
        for row in array.top..=array.bottom {
            if array.right as usize >= rows[row as usize].len() {
                return Err(invalid("worksheet clipboard array leaves the copied rectangle"));
            }
            for column in array.left..=array.right {
                if !array_cells.insert((row, column)) {
                    return Err(invalid("overlapping worksheet clipboard arrays"));
                }
            }
        }
    }
    Ok((rows, origin, arrays))
}

/// 📥️ Pastes native values or infers typed values from tab-separated text at the grid placement.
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
    let sheets = project_worksheet_index(snapshot).map_err(invalid)?;
    let ordinal = ordinal as usize;
    let (_, sheet_name) = sheets.get(ordinal).ok_or_else(|| invalid("the paste target worksheet does not exist"))?;
    if sheets[..ordinal].iter().any(|(_, name)| name == sheet_name) {
        return Err(invalid("worksheet part identity mismatch"));
    }
    let part_path = xlsx_worksheet_part_path(snapshot, sheet_name).map_err(Fault::from).map_err(ClipboardError::Refused)?;
    let offset = origin.map(|(source_row, source_column)| (i64::from(top as u32) - i64::from(source_row), i64::from(left as u32) - i64::from(source_column)));
    let relocate = move |value| match (offset, value) {
        (Some((rows, columns)), XlsxCellValue::Formula { expr, .. }) => XlsxCellValue::Formula { expr: shift::shift_formula(&expr, rows, columns), cached: None },
        (_, value) => value,
    };
    let entries = rows.into_iter().enumerate().flat_map(|(y, cells)| cells.into_iter().enumerate().map(move |(x, value)| (top as u32 + y as u32, left as u32 + x as u32, relocate(value))));
    let arrays = arrays.into_iter().map(|array| ArrayPacket {
        top: top as u32 + array.top, left: left as u32 + array.left, bottom: top as u32 + array.bottom, right: left as u32 + array.right,
        formula: match offset { Some((rows, columns)) => shift::shift_formula(&array.formula, rows, columns), None => array.formula },
    }).collect();
    write(snapshot, sheet_name, &part_path, entries, None, arrays, fault_prefix).map_err(ClipboardError::Refused)
}

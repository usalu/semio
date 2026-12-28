//! 🧮️ Recalculation of formula caches after an edit — the one shared helper every cell-editing path (typed draft, details pane) appends to its user mutations, so a single command carries the edit and the caches it makes stale.

use super::*;
pub use super::canonical_edit::{ArrayAnchorPlacement, ArrayCreationPreview};
use semio_s_artifact_stdio_xlsx_base_calculation::{affected_array_formula_evaluations, recalculate_after_edit_with_refreshed_arrays, XlsxArrayFormulaRange};
use xlsx_inferences::cell_address::{array_groups::array_formula_groups, xlsx_worksheet_root_for_cell};
use xlsx_model::snapshot::XlsxWorkbook;
use xlsx_model::inferences::workbook::project_defined_names;
use xlsx_model::shared_formula::{rewrite_moved_sheet_references, rewrite_sheet_references};
use std::borrow::Cow;

/// 🧮️ Appends one `SetCell` per formula whose cache the `mutations` make stale, each addressed in the state its predecessors leave behind; a sequence that cannot be applied or projected is returned unchanged.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xlsx_with_recalculated_caches(snapshot: &XlsxSnapshot, mutations: Vec<XlsxMutation>) -> Vec<XlsxMutation> {
    match apply_sequence(snapshot, &mutations) {
        Some(next) => append_recalculated_caches(snapshot, next, mutations),
        None => mutations,
    }
}

/// 📥️ Appends cache edits using the preview produced by applying exactly the provided mutations to the base.
pub fn xlsx_append_recalculated_caches(snapshot: &XlsxSnapshot, next: XlsxSnapshot, mutations: Vec<XlsxMutation>) -> Vec<XlsxMutation> {
    append_recalculated_caches(snapshot, Cow::Owned(next), mutations)
}

fn append_recalculated_caches(snapshot: &XlsxSnapshot, mut next: Cow<'_, XlsxSnapshot>, mut mutations: Vec<XlsxMutation>) -> Vec<XlsxMutation> {
    if let Some(follow_ups) = recalculated_from(snapshot, &mut next, None) { mutations.extend(follow_ups); }
    mutations
}

/// 🧮️ Plans and applies one array creation to the current editing preview.
pub fn xlsx_apply_array_creation(snapshot: &XlsxSnapshot, creation: &create_array_formula::CreateArrayFormula) -> Result<XlsxSnapshot, String> {
    let plan = canonical_edit::create_array_formula_plan(snapshot, creation, canonical_edit::ArrayCreationPlanMode::Forward)?;
    protocol::apply_diff_cold(&plan.diff, snapshot).map_err(|error| error.to_string())
}

/// 📥️ Applies array creation to an existing unpublished editing preview.
pub fn xlsx_apply_array_creation_into(snapshot: &mut XlsxSnapshot, creation: &create_array_formula::CreateArrayFormula) -> Result<(), String> {
    let plan = canonical_edit::create_array_formula_plan(snapshot, creation, canonical_edit::ArrayCreationPlanMode::Forward)?;
    protocol::apply_diff_cold_into(&plan.diff, snapshot).map_err(|error| error.to_string())
}

fn apply_sequence<'a>(snapshot: &'a XlsxSnapshot, mutations: &[XlsxMutation]) -> Option<Cow<'a, XlsxSnapshot>> {
    let Some((first, rest)) = mutations.split_first() else { return Some(Cow::Borrowed(snapshot)) };
    let mut next = apply_to(snapshot, first)?;
    for mutation in rest { apply_checked(&mut next, mutation)?; }
    Some(Cow::Owned(next))
}

/// 📏️ Admits a snapshot for bounded, synchronous array gesture planning.
pub fn xlsx_bounded_array_edit(snapshot: &XlsxSnapshot) -> bool {
    if snapshot.xml_parts.len() > 64 || snapshot.opc.parts.len() > 64 || snapshot.opc.relationships.owner_count() > 64 { return false; }
    if snapshot.opc.parts.iter().any(|part| part.path.len() > 512 || part.bytes.len() > 131072) { return false; }
    let mut bytes = snapshot.opc.parts.iter().fold(snapshot.schema.len().saturating_add(snapshot.opc.comment.len()), |total, part| total.saturating_add(part.path.len()).saturating_add(part.content_type.len()).saturating_add(part.bytes.len()));
    let content_types = &snapshot.opc.content_types;
    if content_types.defaults.len().saturating_add(content_types.overrides.len()) > 128 { return false; }
    for (name, value) in content_types.defaults.iter().chain(&content_types.overrides) { bytes = bytes.saturating_add(name.len()).saturating_add(value.len()); }
    let mut relationships = 0usize;
    for (owner, entries) in snapshot.opc.relationships.groups() {
        bytes = bytes.saturating_add(owner.len());
        relationships = relationships.saturating_add(entries.len());
        for entry in entries { bytes = bytes.saturating_add(entry.id.len()).saturating_add(entry.rel_type.len()).saturating_add(entry.target.len()); }
    }
    if bytes > 131072 || relationships > 128 { return false; }
    let mut remaining = 2048usize;
    let mut stack = Vec::new();
    for part in &snapshot.xml_parts {
        bytes = bytes.saturating_add(part.path.len()).saturating_add(part.content_type.len());
        if part.document.doctype.is_some() { return false; }
        if let Some(declaration) = &part.document.declaration { bytes = bytes.saturating_add(declaration.version.len()).saturating_add(declaration.encoding.as_ref().map_or(0, String::len)); }
        if let Some(root) = part.document.root.as_ref() { stack.push((root, 0usize)); }
        stack.extend(part.document.prolog.iter().chain(&part.document.epilog).map(|node| (node, 0usize)));
    }
    if bytes > 131072 { return false; }
    while let Some((node, depth)) = stack.pop() {
        if depth > 64 { return false; }
        let Some(next) = remaining.checked_sub(1) else { return false; };
        remaining = next;
        match node {
            XmlNode::Element { name, attrs, children } => {
                if name.len() > 512 || attrs.len() > 64 || children.len() > remaining || attrs.iter().any(|attr| attr.name.len() > 512 || attr.value.len() > 4096) { return false; }
                bytes = attrs.iter().fold(bytes.saturating_add(name.len()), |total, attr| total.saturating_add(attr.name.len()).saturating_add(attr.value.len()));
                if bytes > 131072 { return false; }
                if name.rsplit(':').next() == Some("mergeCells") { return false; }
                stack.extend(children.iter().map(|child| (child, depth + 1)));
            }
            XmlNode::Text { text } | XmlNode::CData { text } if text.len() <= 4096 => { bytes = bytes.saturating_add(text.len()); if bytes > 131072 { return false; } },
            _ => return false,
        }
    }
    true
}

fn resized_spill(snapshot: &XlsxSnapshot, workbook: &XlsxWorkbook, names: &[xlsx_model::inferences::workbook::XlsxDefinedName], group: &XlsxArrayFormulaRange) -> Option<(XlsxSnapshot, Vec<XlsxMutation>, u32, u32)> {
    use semio_s_artifact_stdio_xlsx_base_calculation::{plan_existing_spill, XlsxSpillPlan};
    if !group.dynamic || !xlsx_bounded_array_edit(snapshot) { return None; }
    let old_cells = u64::from(group.last_row - group.first_row + 1) * u64::from(group.last_col - group.first_col + 1);
    if old_cells > 64 { return None; }
    let sheet = workbook.sheets.iter().find(|sheet| sheet.name == group.sheet)?;
    let owner = sheet.cells.iter().find(|cell| cell.row == group.first_row && cell.col == group.first_col)?;
    let XlsxCellValue::Formula { expr, .. } = &owner.value else { return None };
    let XlsxSpillPlan::Ready { rows, cols, values } = plan_existing_spill(workbook, names, group, expr) else { return None };
    let (last_row, last_col) = (group.first_row + rows - 1, group.first_col + cols - 1);
    if values.len() > 64 || (last_row, last_col) == (group.last_row, group.last_col) { return None; }
    let worksheet = cell_address::xlsx_worksheet_address(snapshot, &group.sheet).ok()?;
    let cells = (group.first_row..=group.last_row).flat_map(|row| (group.first_col..=group.last_col).map(move |column| replace_array_cells::ArrayCellValue { row, column, value: XlsxCellValue::Empty })).collect();
    let remove = XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet, first_row: group.first_row, first_col: group.first_col, last_row: group.last_row, last_col: group.last_col, cells, restore: None });
    let mut next = apply_to(snapshot, &remove)?;
    let worksheet = cell_address::xlsx_worksheet_address(&next, &group.sheet).ok()?;
    let create = create_array_formula::CreateArrayFormula { worksheet, first_row: group.first_row, first_col: group.first_col, last_row, last_col, dynamic: true, formula: expr.clone() };
    xlsx_apply_array_creation_into(&mut next, &create).ok()?;
    let address = cell_address::xlsx_cell_address(&next, &group.sheet, group.first_row, group.first_col).ok()?;
    let refresh = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address, formula: None, cache: Some(values), restore: None });
    apply_checked(&mut next, &refresh)?;
    Some((next, vec![remove, XlsxMutation::CreateArrayFormula(create), refresh], last_row, last_col))
}

struct SheetCacheEdits<'a> {
    combined: &'a mut XlsxDiff,
    inverse_groups: &'a mut Vec<Vec<XlsxMutation>>,
}

enum CacheEditError {
    Apply,
    Inverse,
}

fn apply_recalculation(
    next: &mut Cow<'_, XlsxSnapshot>,
    mutation: &XlsxMutation,
    capture: Option<&mut SheetCacheEdits<'_>>,
    capture_unchanged: bool,
) -> Result<bool, CacheEditError> {
    let protocol::MutationAdmission::Admitted(outcome) = ::semio_os_kernel::ColdMutation::diff(mutation, next.as_ref()).admit() else { return Err(CacheEditError::Apply) };
    let (diff, _) = outcome.into_parts();
    let changed = diff != XlsxDiff::default();
    let capture = capture.filter(|_| changed || capture_unchanged);
    let inverse = capture.as_ref().map(|_| protocol::ColdMutation::inverse(mutation, next.as_ref())).transpose().map_err(|_| CacheEditError::Inverse)?;
    if changed {
        protocol::apply_diff_cold_into(&diff, next.to_mut()).map_err(|_| CacheEditError::Apply)?;
    } else {
        next.validate_authority().map_err(|_| CacheEditError::Apply)?;
    }
    if let Some((capture, undo)) = capture.zip(inverse) {
        protocol::ColdMutationDiff::absorb(capture.combined, diff);
        if !undo.is_empty() { capture.inverse_groups.push(undo); }
    }
    Ok(changed)
}

fn recalculated_from(
    snapshot: &XlsxSnapshot,
    next: &mut Cow<'_, XlsxSnapshot>,
    mut capture: Option<SheetCacheEdits<'_>>,
) -> Option<Vec<XlsxMutation>> {
    let mut follow_ups = Vec::new();
    let mut arrays_changed = false;
    let before = snapshot.project_workbook().ok()?;
    let mut workbook = next.project_workbook().ok()?;
    let old_groups = array_ranges(snapshot, &before)?;
    let mut groups = array_ranges(next.as_ref(), &workbook)?;
    mark_existing_array_ranges(&old_groups, &mut groups);
    let old_names = project_defined_names(snapshot).ok()?;
    let names = project_defined_names(next.as_ref()).ok()?;
    let affected = affected_array_formula_evaluations(&before, &workbook, &old_names, &names, &groups);
    let mut refreshed = Vec::new();
    let mut resized = None;
    for (index, cache) in affected {
        let group = &groups[index];
        if cache.is_none() && groups.len() == 1 {
            if let Some((staged, mutations, last_row, last_col)) = resized_spill(next.as_ref(), &workbook, &names, group) {
                if let Some(capture) = capture.as_mut() {
                    for mutation in &mutations { apply_recalculation(next, mutation, Some(&mut *capture), true).ok()?; }
                } else {
                    *next = Cow::Owned(staged);
                    follow_ups.extend(mutations);
                }
                arrays_changed = true;
                refreshed.push(index);
                resized = Some((index, last_row, last_col));
                continue;
            }
        }
        let evaluated = cache.is_some();
        let address = cell_address::xlsx_cell_address(next.as_ref(), &group.sheet, group.first_row, group.first_col).ok()?;
        let mut mutation = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula {
            address: address.clone(), formula: None, cache,
            restore: None,
        });
        let changed = match apply_recalculation(next, &mutation, capture.as_mut(), false) {
            Ok(changed) => {
                if evaluated { refreshed.push(index); }
                changed
            }
            Err(CacheEditError::Apply) => {
                mutation = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address, formula: None, cache: None, restore: None });
                apply_recalculation(next, &mutation, capture.as_mut(), false).ok()?
            }
            Err(CacheEditError::Inverse) => return None,
        };
        arrays_changed |= changed;
        if changed && capture.is_none() { follow_ups.push(mutation); }
    }
    if let Some((index, last_row, last_col)) = resized {
        let group = &mut groups[index];
        group.last_row = last_row;
        group.last_col = last_col;
        group.unchanged = false;
    }
    if arrays_changed {
        workbook = next.project_workbook().ok()?;
    }
    let (cells, remaining, scalar_incomplete) = recalculate_after_edit_with_refreshed_arrays(&before, &workbook, &old_names, &names, &groups, &refreshed, Some((snapshot, next.as_ref())));
    let arrays_invalidated = !remaining.is_empty();
    let incomplete = scalar_incomplete || arrays_invalidated;
    for cell in cells {
        let mutation = XlsxMutation::SetCell(set_cell::SetCell {
            address: cell_address::xlsx_cell_address(next.as_ref(), &cell.sheet, cell.row, cell.col).ok()?,
            value: XlsxCellValue::Formula { expr: cell.expr, cached: cell.cached.map(Box::new) },
            node: None,
        });
        apply_recalculation(next, &mutation, capture.as_mut(), true).ok()?;
        if capture.is_none() { follow_ups.push(mutation); }
    }
    if incomplete {
        let plan = if arrays_invalidated { super::calculation_properties::plan_array_calculation_on_load(next.as_ref()) } else { super::calculation_properties::plan_full_calculation_on_load(next.as_ref()) };
        if let Some(mutation) = plan.ok()? {
            apply_recalculation(next, &mutation, capture.as_mut(), true).ok()?;
            if capture.is_none() { follow_ups.push(mutation); }
        }
    }
    Some(follow_ups)
}

fn mark_existing_array_ranges(before: &[XlsxArrayFormulaRange], after: &mut [XlsxArrayFormulaRange]) {
    fn key(group: &XlsxArrayFormulaRange) -> (&str, u32, u32, u32, u32, bool) {
        (group.sheet.as_str(), group.first_row, group.first_col, group.last_row, group.last_col, group.dynamic)
    }
    let previous: std::collections::BTreeSet<_> = before.iter().map(key).collect();
    for group in after { group.unchanged = previous.contains(&key(group)); }
}

/// 🪪 Checks whether a validated worksheet array anchor owns dynamic-array metadata.
pub fn xlsx_array_anchor_is_dynamic(snapshot: &XlsxSnapshot, anchor: &XmlNode) -> Result<bool, String> {
    let XmlNode::Element { name, attrs, .. } = anchor else { return Err("array anchor is not an element".into()); };
    if name.rsplit(':').next() != Some("c") { return Err("array anchor is not a cell".into()); }
    let mut metadata = attrs.iter().filter(|attribute| attribute.name == "cm");
    let Some(attribute) = metadata.next() else { return Ok(false); };
    if metadata.next().is_some() { return Err("duplicate array anchor metadata index".into()); }
    let index = attribute.value.parse::<usize>().map_err(|_| "invalid array anchor metadata index")?;
    if index == 0 { return Err("invalid array anchor metadata index".into()); }
    canonical_edit::dynamic_array_metadata::dynamic_cell_index(snapshot, index)
}

/// 🌊 Projects existing array rectangles for a draft evaluated against this unchanged snapshot.
pub fn xlsx_draft_array_ranges(snapshot: &XlsxSnapshot, workbook: &XlsxWorkbook) -> Option<Vec<XlsxArrayFormulaRange>> {
    let mut ranges = array_ranges(snapshot, workbook)?;
    for range in &mut ranges { range.unchanged = true; }
    Some(ranges)
}

fn array_ranges(snapshot: &XlsxSnapshot, workbook: &XlsxWorkbook) -> Option<Vec<XlsxArrayFormulaRange>> {
    let mut result = Vec::new();
    let mut dynamic_indices = std::collections::BTreeMap::new();
    for sheet in &workbook.sheets {
        let Some(cell) = sheet.cells.first() else { continue };
        let root = xlsx_worksheet_root_for_cell(snapshot, &sheet.name, cell.row, cell.col).ok()?;
        for group in array_formula_groups(root).ok()? {
            let (anchor, _) = cell_address::scoped_node_at_path(root, &group.anchor_path).ok()?;
            let XmlNode::Element { attrs, .. } = anchor else { return None };
            let metadata = attrs.iter().find(|attr| attr.name == "cm").and_then(|attr| attr.value.parse::<usize>().ok());
            let dynamic = metadata.is_some_and(|index| *dynamic_indices.entry(index).or_insert_with(|| canonical_edit::dynamic_array_metadata::dynamic_cell_index(snapshot, index).unwrap_or(false)));
            result.push(XlsxArrayFormulaRange { sheet: sheet.name.clone(), first_row: group.first_row, first_col: group.first_col, last_row: group.last_row, last_col: group.last_col, unchanged: false, dynamic });
        }
    }
    Some(result)
}

/// ▶️ Applies one mutation to `snapshot` only when it is admitted, so a planner can address its next mutation in the state its predecessors leave behind.
pub fn apply_checked(snapshot: &mut XlsxSnapshot, mutation: &XlsxMutation) -> Option<()> {
    apply_checked_changed(snapshot, mutation).map(|_| ())
}

fn apply_checked_changed(snapshot: &mut XlsxSnapshot, mutation: &XlsxMutation) -> Option<bool> {
    let protocol::MutationAdmission::Admitted(outcome) = ::semio_os_kernel::ColdMutation::diff(mutation, snapshot).admit() else { return None };
    let changed = *outcome.diff() != XlsxDiff::default();
    protocol::apply_diff_cold_into(outcome.diff(), snapshot).ok()?;
    Some(changed)
}

fn apply_to(snapshot: &XlsxSnapshot, mutation: &XlsxMutation) -> Option<XlsxSnapshot> {
    let protocol::MutationAdmission::Admitted(outcome) = ::semio_os_kernel::ColdMutation::diff(mutation, snapshot).admit() else { return None };
    protocol::apply_diff_cold(outcome.diff(), snapshot).ok()
}

//#region 🔖️SheetReferences
/// 🏷️ Applies each worksheet formula rewrite once to the evolving diff and preview.
fn append_reference_rewrites(
    next: &mut XlsxSnapshot,
    diff: &mut XlsxDiff,
    inverse_groups: &mut Vec<Vec<XlsxMutation>>,
    rewrite: impl Fn(&str) -> String,
) -> Result<(), String> {
    let refusal = || "the workbook formulas cannot be re-pointed".to_string();
    let workbook = next.project_workbook().map_err(|_| refusal())?;
    let groups = array_ranges(next, &workbook).ok_or_else(refusal)?;
    for sheet in workbook.sheets {
        for cell in &sheet.cells {
            let XlsxCellValue::Formula { expr, cached } = &cell.value else { continue };
            let rewritten = rewrite(expr);
            if rewritten == *expr {
                continue;
            }
            let address = cell_address::xlsx_cell_address(next, &sheet.name, cell.row, cell.col).map_err(|_| refusal())?;
            let is_array = groups.iter().any(|group| group.sheet == sheet.name && group.first_row == cell.row && group.first_col == cell.col);
            let mutation = if is_array {
                XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address, formula: Some(rewritten), cache: None, restore: None })
            } else {
                XlsxMutation::SetCell(set_cell::SetCell { address, value: XlsxCellValue::Formula { expr: rewritten, cached: cached.clone() }, node: None })
            };
            append_sheet_followup(next, diff, inverse_groups, mutation)?;
        }
    }
    Ok(())
}

#[derive(Clone)]
pub(super) enum SheetChange {
    Insert { sheet: XlsxSheet, index: Option<usize>, slot: Option<insert_sheet::XlsxSheetSlot> },
    Move { name: String, index: usize },
    Rename { name: String, new_name: String },
    Remove { name: String },
}

struct SheetRun {
    diff: XlsxDiff,
    after: XlsxSnapshot,
    structural_inverse: Vec<XlsxMutation>,
    followup_inverse: Vec<XlsxMutation>,
}

fn append_sheet_followup(next: &mut XlsxSnapshot, combined: &mut XlsxDiff, inverse_groups: &mut Vec<Vec<XlsxMutation>>, mutation: XlsxMutation) -> Result<(), String> {
    let undo = protocol::ColdMutation::inverse(&mutation, next).map_err(|error| error.to_string())?;
    let outcome = ::semio_os_kernel::ColdMutation::diff(&mutation, next);
    let protocol::MutationAdmission::Admitted(outcome) = outcome.admit() else { return Err("sheet change follow-up was refused".into()) };
    let (diff, _) = outcome.into_parts();
    protocol::apply_diff_cold_into(&diff, next).map_err(|error| error.to_string())?;
    protocol::ColdMutationDiff::absorb(combined, diff);
    if !undo.is_empty() { inverse_groups.push(undo); }
    Ok(())
}

fn sheet_run(base: &XlsxSnapshot, change: &SheetChange, make_structural_inverse: bool) -> Result<SheetRun, String> {
    let plan = match change {
        SheetChange::Insert { sheet, index, slot } => canonical_edit::insert_sheet_plan(base, sheet, *index, slot.as_ref())?,
        SheetChange::Move { name, index } => canonical_edit::move_sheet_plan(base, name, *index)?,
        SheetChange::Rename { name, new_name } => canonical_edit::rename_sheet_plan(base, name, new_name)?,
        SheetChange::Remove { name } => canonical_edit::remove_sheet_plan(base, name, make_structural_inverse)?,
    };
    let mut diff = plan.diff;
    let structural_inverse = plan.inverse;
    let mut after = protocol::apply_diff_cold(&diff, base).map_err(|error| error.to_string())?;
    let mut inverse_groups = Vec::new();
    if diff != XlsxDiff::default() {
        match change {
            SheetChange::Rename { name, new_name } => {
                append_reference_rewrites(&mut after, &mut diff, &mut inverse_groups, |expr| rewrite_sheet_references(expr, name, Some(new_name), &[]))?;
            }
            SheetChange::Remove { .. } | SheetChange::Move { .. } => {
                let sheets = xlsx_inferences::inventory::workbook_sheets(base)?;
                let order: Vec<_> = sheets.entries.iter().map(|sheet| sheet.name.as_str()).collect();
                append_reference_rewrites(&mut after, &mut diff, &mut inverse_groups, |expr| match change {
                    SheetChange::Remove { name } => rewrite_sheet_references(expr, name, None, &order),
                    SheetChange::Move { name, index } => rewrite_moved_sheet_references(expr, name, *index, &order),
                    _ => unreachable!(),
                })?;
            }
            SheetChange::Insert { .. } => {}
        }
        let mut next = Cow::Owned(after);
        let capture = SheetCacheEdits { combined: &mut diff, inverse_groups: &mut inverse_groups };
        recalculated_from(base, &mut next, Some(capture)).ok_or_else(|| "the workbook caches cannot be recalculated".to_string())?;
        after = next.into_owned();
    }
    let followup_inverse = inverse_groups.into_iter().rev().flatten().collect();
    Ok(SheetRun { diff, after, structural_inverse, followup_inverse })
}

pub(super) fn sheet_plan(base: &XlsxSnapshot, change: SheetChange, make_inverse: bool) -> Result<XlsxPlan, String> {
    let run = sheet_run(base, &change, make_inverse)?;
    if !make_inverse { return Ok(XlsxPlan { diff: run.diff, inverse: Vec::new() }); }
    let mut inverse = run.followup_inverse;
    let mut intermediate = run.after;
    for mutation in &inverse { apply_checked(&mut intermediate, mutation).ok_or_else(|| "sheet change inverse cannot restore a follow-up".to_string())?; }
    let extra = match run.structural_inverse.as_slice() {
        [XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet, index, slot })] => sheet_run(&intermediate, &SheetChange::Insert { sheet: sheet.clone(), index: *index, slot: slot.clone() }, false)?.followup_inverse,
        [XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name })] => sheet_run(&intermediate, &SheetChange::Remove { name: name.clone() }, false)?.followup_inverse,
        [XlsxMutation::MoveSheet(move_sheet::MoveSheet { name, index })] => sheet_run(&intermediate, &SheetChange::Move { name: name.clone(), index: *index }, false)?.followup_inverse,
        [XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name, new_name })] => sheet_run(&intermediate, &SheetChange::Rename { name: name.clone(), new_name: new_name.clone() }, false)?.followup_inverse,
        _ => Vec::new(),
    };
    inverse.extend(run.structural_inverse);
    inverse.extend(extra);
    Ok(XlsxPlan { diff: run.diff, inverse })
}

/// 🏷️ Plans a sheet rename with reference and cache updates in one typed mutation.
pub fn xlsx_rename_sheet_mutations(snapshot: &XlsxSnapshot, name: &str, new_name: &str) -> Result<Vec<XlsxMutation>, String> {
    let rename = XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: name.into(), new_name: new_name.into() });
    let mut next = snapshot.clone();
    apply_checked(&mut next, &rename).ok_or_else(|| format!("worksheet {name:?} cannot be renamed to {new_name:?}"))?;
    Ok(vec![rename])
}

/// ➖️ Plans a sheet removal with reference and cache updates in one typed mutation.
pub fn xlsx_remove_sheet_mutations(snapshot: &XlsxSnapshot, name: &str) -> Result<Vec<XlsxMutation>, String> {
    let remove = XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: name.into() });
    let mut next = snapshot.clone();
    apply_checked(&mut next, &remove).ok_or_else(|| format!("worksheet {name:?} cannot be removed"))?;
    Ok(vec![remove])
}
//#endregion 🔖️SheetReferences

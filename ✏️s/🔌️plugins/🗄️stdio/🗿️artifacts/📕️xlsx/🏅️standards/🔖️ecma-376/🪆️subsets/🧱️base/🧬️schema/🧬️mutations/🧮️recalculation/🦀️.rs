//! 🧮️ Recalculation of formula caches after an edit — the one shared helper every cell-editing path (typed draft, details pane) appends to its user mutations, so a single command carries the edit and the caches it makes stale.

use super::*;
pub use super::canonical_edit::ArrayCreationPreview;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::calculation::{affected_array_formula_evaluations, recalculate_after_edit_with_refreshed_arrays, XlsxArrayFormulaRange};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{array_groups::array_formula_groups, xlsx_worksheet_root_for_cell};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_defined_names;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::shared_formula::rewrite_sheet_references;

/// 🧮️ Appends one `SetCell` per formula whose cache the `mutations` make stale, each addressed in the state its predecessors leave behind; a sequence that cannot be applied or projected is returned unchanged.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xlsx_with_recalculated_caches(snapshot: &XlsxSnapshot, mutations: Vec<XlsxMutation>) -> Vec<XlsxMutation> {
    match apply_sequence(snapshot, &mutations) {
        Some(next) => xlsx_append_recalculated_caches(snapshot, next, mutations),
        None => mutations,
    }
}

/// 📥️ Appends cache edits using the preview produced by applying exactly the provided mutations to the base.
pub fn xlsx_append_recalculated_caches(snapshot: &XlsxSnapshot, next: XlsxSnapshot, mut mutations: Vec<XlsxMutation>) -> Vec<XlsxMutation> {
    if let Some(follow_ups) = recalculated_from(snapshot, next) { mutations.extend(follow_ups); }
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

fn apply_sequence(snapshot: &XlsxSnapshot, mutations: &[XlsxMutation]) -> Option<XlsxSnapshot> {
    let Some((first, rest)) = mutations.split_first() else { return Some(snapshot.clone()) };
    let mut next = apply_to(snapshot, first)?;
    for mutation in rest { apply_checked(&mut next, mutation)?; }
    Some(next)
}

fn recalculated_from(snapshot: &XlsxSnapshot, mut next: XlsxSnapshot) -> Option<Vec<XlsxMutation>> {
    let mut follow_ups = Vec::new();
    let before = snapshot.project_workbook().ok()?;
    let mut workbook = next.project_workbook().ok()?;
    let old_groups = array_ranges(snapshot, &before)?;
    let mut groups = array_ranges(&next, &workbook)?;
    mark_existing_array_ranges(&old_groups, &mut groups);
    let old_names = project_defined_names(snapshot).ok()?;
    let names = project_defined_names(&next).ok()?;
    let affected = affected_array_formula_evaluations(&before, &workbook, &old_names, &names, &groups);
    let mut refreshed = Vec::new();
    for (index, cache) in affected {
        let group = &groups[index];
        let evaluated = cache.is_some();
        let address = cell_address::xlsx_cell_address(&next, &group.sheet, group.first_row, group.first_col).ok()?;
        let mut mutation = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula {
            address: address.clone(), formula: None, cache,
            restore: None,
        });
        let changed = match apply_checked_changed(&mut next, &mutation) {
            Some(changed) => {
                if evaluated { refreshed.push(index); }
                changed
            }
            None => {
                mutation = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address, formula: None, cache: None, restore: None });
                apply_checked_changed(&mut next, &mutation)?
            }
        };
        if changed { follow_ups.push(mutation); }
    }
    if !follow_ups.is_empty() {
        workbook = next.project_workbook().ok()?;
    }
    let (cells, remaining, scalar_incomplete) = recalculate_after_edit_with_refreshed_arrays(&before, &workbook, &old_names, &names, &groups, &refreshed);
    let arrays_invalidated = !remaining.is_empty();
    let incomplete = scalar_incomplete || arrays_invalidated;
    for cell in cells {
        let mutation = XlsxMutation::SetCell(set_cell::SetCell {
            address: cell_address::xlsx_cell_address(&next, &cell.sheet, cell.row, cell.col).ok()?,
            value: XlsxCellValue::Formula { expr: cell.expr, cached: cell.cached.map(Box::new) },
            node: None,
        });
        apply_checked(&mut next, &mutation)?;
        follow_ups.push(mutation);
    }
    if incomplete {
        let plan = if arrays_invalidated { super::calculation_properties::plan_array_calculation_on_load(&next) } else { super::calculation_properties::plan_full_calculation_on_load(&next) };
        if let Some(mutation) = plan.ok()? {
            apply_checked(&mut next, &mutation)?;
            follow_ups.push(mutation);
        }
    }
    Some(follow_ups)
}

fn mark_existing_array_ranges(before: &[XlsxArrayFormulaRange], after: &mut [XlsxArrayFormulaRange]) {
    fn key(group: &XlsxArrayFormulaRange) -> (&str, u32, u32, u32, u32) {
        (group.sheet.as_str(), group.first_row, group.first_col, group.last_row, group.last_col)
    }
    let previous: std::collections::BTreeSet<_> = before.iter().map(key).collect();
    for group in after { group.unchanged = previous.contains(&key(group)); }
}

fn array_ranges(snapshot: &XlsxSnapshot, workbook: &XlsxWorkbook) -> Option<Vec<XlsxArrayFormulaRange>> {
    let mut result = Vec::new();
    for sheet in &workbook.sheets {
        let Some(cell) = sheet.cells.first() else { continue };
        let root = xlsx_worksheet_root_for_cell(snapshot, &sheet.name, cell.row, cell.col).ok()?;
        for group in array_formula_groups(root).ok()? {
            result.push(XlsxArrayFormulaRange { sheet: sheet.name.clone(), first_row: group.first_row, first_col: group.first_col, last_row: group.last_row, last_col: group.last_col, unchanged: false });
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
/// 🏷️ Rewrites, one `SetCell` per changed formula and each addressed in the state its predecessors leave behind, every formula of `next` that names sheet `from`; formulas on `skip` are left alone.
fn reference_rewrites(next: &mut XlsxSnapshot, from: &str, to: Option<&str>, skip: Option<&str>) -> Option<Vec<XlsxMutation>> {
    let mut rewrites = Vec::new();
    let workbook = next.project_workbook().ok()?;
    let groups = array_ranges(next, &workbook)?;
    for sheet in workbook.sheets {
        if skip == Some(sheet.name.as_str()) {
            continue;
        }
        for cell in &sheet.cells {
            let XlsxCellValue::Formula { expr, cached } = &cell.value else { continue };
            let rewritten = rewrite_sheet_references(expr, from, to);
            if rewritten == *expr {
                continue;
            }
            let address = cell_address::xlsx_cell_address(next, &sheet.name, cell.row, cell.col).ok()?;
            let is_array = groups.iter().any(|group| group.sheet == sheet.name && group.first_row == cell.row && group.first_col == cell.col);
            let mutation = if is_array {
                XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address, formula: Some(rewritten), cache: None, restore: None })
            } else {
                XlsxMutation::SetCell(set_cell::SetCell { address, value: XlsxCellValue::Formula { expr: rewritten, cached: cached.clone() }, node: None })
            };
            apply_checked(next, &mutation)?;
            rewrites.push(mutation);
        }
    }
    Some(rewrites)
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

fn append_sheet_followup(next: &mut XlsxSnapshot, combined: &mut XlsxDiff, inverse: &mut Vec<XlsxMutation>, mutation: XlsxMutation) -> Result<(), String> {
    let undo = protocol::ColdMutation::inverse(&mutation, next).map_err(|error| error.to_string())?;
    let outcome = ::semio_os_kernel::ColdMutation::diff(&mutation, next);
    let protocol::MutationAdmission::Admitted(outcome) = outcome.admit() else { return Err("sheet change follow-up was refused".into()) };
    let diff = outcome.diff().clone();
    protocol::apply_diff_cold_into(&diff, next).map_err(|error| error.to_string())?;
    protocol::ColdMutationDiff::absorb(combined, diff);
    inverse.splice(0..0, undo);
    Ok(())
}

fn sheet_run(base: &XlsxSnapshot, change: &SheetChange) -> Result<SheetRun, String> {
    let plan = match change {
        SheetChange::Insert { sheet, index, slot } => canonical_edit::insert_sheet_plan(base, sheet, *index, slot.as_ref())?,
        SheetChange::Move { name, index } => canonical_edit::move_sheet_plan(base, name, *index)?,
        SheetChange::Rename { name, new_name } => canonical_edit::rename_sheet_plan(base, name, new_name)?,
        SheetChange::Remove { name } => canonical_edit::remove_sheet_plan(base, name)?,
    };
    let mut diff = plan.diff;
    let structural_inverse = plan.inverse;
    let mut after = protocol::apply_diff_cold(&diff, base).map_err(|error| error.to_string())?;
    let mut followup_inverse = Vec::new();
    if diff != XlsxDiff::default() {
        let mut projection = after.clone();
        let rewrites = match change {
            SheetChange::Rename { name, new_name } => reference_rewrites(&mut projection, name, Some(new_name), None),
            SheetChange::Remove { name } => reference_rewrites(&mut projection, name, None, None),
            SheetChange::Insert { .. } | SheetChange::Move { .. } => Some(Vec::new()),
        }.ok_or_else(|| "the workbook formulas cannot be re-pointed".to_string())?;
        for mutation in rewrites { append_sheet_followup(&mut after, &mut diff, &mut followup_inverse, mutation)?; }
        let recalculated = recalculated_from(base, after.clone()).ok_or_else(|| "the workbook caches cannot be recalculated".to_string())?;
        for mutation in recalculated { append_sheet_followup(&mut after, &mut diff, &mut followup_inverse, mutation)?; }
    }
    Ok(SheetRun { diff, after, structural_inverse, followup_inverse })
}

pub(super) fn sheet_plan(base: &XlsxSnapshot, change: SheetChange, make_inverse: bool) -> Result<XlsxPlan, String> {
    let run = sheet_run(base, &change)?;
    if !make_inverse { return Ok(XlsxPlan { diff: run.diff, inverse: Vec::new() }); }
    let mut inverse = run.followup_inverse;
    let mut intermediate = run.after;
    for mutation in &inverse { apply_checked(&mut intermediate, mutation).ok_or_else(|| "sheet change inverse cannot restore a follow-up".to_string())?; }
    let extra = match run.structural_inverse.as_slice() {
        [XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet, index, slot })] => sheet_run(&intermediate, &SheetChange::Insert { sheet: sheet.clone(), index: *index, slot: slot.clone() })?.followup_inverse,
        [XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name })] => sheet_run(&intermediate, &SheetChange::Remove { name: name.clone() })?.followup_inverse,
        [XlsxMutation::MoveSheet(move_sheet::MoveSheet { name, index })] => sheet_run(&intermediate, &SheetChange::Move { name: name.clone(), index: *index })?.followup_inverse,
        [XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name, new_name })] => sheet_run(&intermediate, &SheetChange::Rename { name: name.clone(), new_name: new_name.clone() })?.followup_inverse,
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

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

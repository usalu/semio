//! 🌊 Routes bounded ordinary array drafts through canonical array creation.

use super::*;
use semio_s_artifact_stdio_xlsx_base_calculation::{is_shaped_worksheet_function, plan_spill, XlsxSpillPlan};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::formula::{parse_formula, Expr};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::{xlsx_array_anchor_is_dynamic, xlsx_bounded_array_edit, xlsx_draft_array_ranges};

fn dynamic_expression(expression: &Expr, depth: usize) -> bool {
    if depth >= 128 { return true; }
    match expression {
        Expr::Call(name, _) if matches!(name.as_str(), "ARRAYTOTEXT" | "SUM" | "AVERAGE" | "PRODUCT" | "MAX" | "MIN" | "MODE" | "MODE.SNGL" | "COUNT" | "COUNTA" | "ROWS" | "COLUMNS") => false,
        Expr::Call(name, arguments) => is_shaped_worksheet_function(name) || arguments.iter().flatten().any(|argument| dynamic_expression(argument, depth + 1)),
        Expr::Neg(inner) | Expr::Percent(inner) => dynamic_expression(inner, depth + 1),
        Expr::Binary(_, left, right) | Expr::Compare(_, left, right) => dynamic_expression(left, depth + 1) || dynamic_expression(right, depth + 1),
        _ => false,
    }
}

fn admitted_rows(mutations: &[XlsxMutation], locale: Option<Locale>) -> Result<(), Fault> {
    use semio_plugin::plugin_app_close_prelude::store::os_store::one_item::ArtifactStoreOneItemFootprint;
    let unavailable = || xlsx_array_fault(locale, edit_rules::ARRAY_CREATE_UNAVAILABLE);
    let footprint = ArtifactStoreOneItemFootprint::for_gesture::<XlsxSnapshot, XlsxMutation>(mutations).map_err(|_| unavailable())?;
    if !footprint.is_admissible() || footprint.work_items > xlsx_native_edit_work_items("set-cell") { return Err(unavailable()); }
    Ok(())
}

pub(super) fn route(snapshot: &XlsxSnapshot, sheet: &str, row: u32, col: u32, value: &str, locale: Option<Locale>, plan: Vec<XlsxMutation>) -> Result<Option<Emit<XlsxMutation>>, Fault> {
    let XlsxCellValue::Formula { expr, .. } = parse_xlsx_cell_value(value, locale) else { return Ok(None); };
    let Some(parsed) = parse_formula(&expr) else { return Ok(None); };
    if !matches!(&parsed, Expr::Array { .. }) && !dynamic_expression(&parsed, 0) { return Ok(None); }
    let unavailable = || xlsx_array_fault(locale, edit_rules::ARRAY_CREATE_UNAVAILABLE);
    let shaped = matches!(&parsed, Expr::Array { .. }) || matches!(&parsed, Expr::Call(name, _) if is_shaped_worksheet_function(name));
    if !shaped || !xlsx_bounded_array_edit(snapshot) { return Err(unavailable()); }
    if plan.len() != 1 { return Err(unavailable()); }
    let (part_path, address) = match &plan[0] {
        XlsxMutation::InsertCell(insert) => (insert.address.worksheet.part_path.clone(), None),
        XlsxMutation::SetCell(edit) => (edit.address.part_path.clone(), Some(edit.address.clone())),
        _ => return Err(unavailable()),
    };
    let groups = xlsx_array_groups_in_part(snapshot, &part_path).map_err(|_| unavailable())?;
    let owner = groups.iter().find(|group| group.contains(row, col));
    let removal = if let Some(group) = owner {
        let address = address.as_ref().ok_or_else(|| xlsx_partial_array_fault(locale))?;
        if group.anchor_path != address.node_path { return Err(xlsx_partial_array_fault(locale)); }
        if !group.is_single() {
            let root = snapshot.xml_part(&part_path).and_then(|part| part.document.root.as_ref()).ok_or_else(|| unavailable())?;
            let (anchor, _) = cell_address::scoped_node_at_path(root, &group.anchor_path).map_err(|_| unavailable())?;
            let dynamic = xlsx_array_anchor_is_dynamic(snapshot, anchor).map_err(|_| unavailable())?;
            if !dynamic { return Err(xlsx_partial_array_fault(locale)); }
        }
        let area = u64::from(group.last_row - group.first_row + 1) * u64::from(group.last_col - group.first_col + 1);
        if area > 64 { return Err(unavailable()); }
        worksheet_edit_guard(snapshot, &part_path, worksheet_rectangle((group.first_row, group.first_col, group.last_row, group.last_col)), locale)?;
        let worksheet = cell_address::xlsx_worksheet_address(snapshot, sheet).map_err(|_| unavailable())?;
        let mut cells = Vec::with_capacity(area as usize);
        for cell_row in group.first_row..=group.last_row { for cell_col in group.first_col..=group.last_col {
            cells.push(semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::replace_array_cells::ArrayCellValue { row: cell_row, column: cell_col, value: XlsxCellValue::Empty });
        } }
        Some(XlsxMutation::ReplaceArrayCells(semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::replace_array_cells::ReplaceArrayCells { worksheet, first_row: group.first_row, first_col: group.first_col, last_row: group.last_row, last_col: group.last_col, cells, restore: None }))
    } else if let Some(address) = address {
        if xlsx_cell_is_styled(snapshot, &address) { return Err(unavailable()); }
        Some(XlsxMutation::RemoveCell(remove_cell::RemoveCell { address, keep_row: false }))
    } else { None };
    let mut staged = snapshot.clone();
    let mut prefix = Vec::new();
    if let Some(removal) = removal {
        semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::apply_checked(&mut staged, &removal).ok_or_else(|| unavailable())?;
        prefix.push(removal);
    }
    let workbook = staged.project_workbook().map_err(|_| unavailable())?;
    let names = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_defined_names(&staged).map_err(|_| unavailable())?;
    let arrays = xlsx_draft_array_ranges(&staged, &workbook).ok_or_else(|| unavailable())?;
    match plan_spill(&workbook, &names, &arrays, sheet, row, col, &expr) {
        XlsxSpillPlan::Ready { rows, cols, values } => {
            worksheet_edit_guard(snapshot, &part_path, worksheet_rectangle((row, col, row + rows - 1, col + cols - 1)), locale)?;
            let worksheet = cell_address::xlsx_worksheet_address(&staged, sheet).map_err(|_| unavailable())?;
            let creation = CreateArrayFormula { worksheet, first_row: row, first_col: col, last_row: row + rows - 1, last_col: col + cols - 1, dynamic: true, formula: expr };
            let next = xlsx_apply_array_creation(&staged, &creation).map_err(|_| unavailable())?;
            let anchor = xlsx_cell_address(&next, sheet, row, col).map_err(|_| unavailable())?;
            prefix.push(XlsxMutation::CreateArrayFormula(creation));
            let mutations = xlsx_append_recalculated_caches(snapshot, next, prefix);
            if !mutations.iter().any(|mutation| matches!(mutation, XlsxMutation::UpdateArrayFormula(update) if update.address == anchor && update.cache.as_ref() == Some(&values))) { return Err(unavailable()); }
            admitted_rows(&mutations, locale)?;
            Ok(Some(Emit { artifact_mutations: mutations, ..Default::default() }))
        }
        blocked @ (XlsxSpillPlan::Blocked { .. } | XlsxSpillPlan::Error(_)) => {
            if owner.is_some() { return Err(unavailable()); }
            let error = match blocked { XlsxSpillPlan::Blocked { .. } => "#SPILL!".to_owned(), XlsxSpillPlan::Error(error) => error, _ => unreachable!() };
            let mut mutations = xlsx_with_recalculated_caches(snapshot, plan);
            let cached = XlsxCellValue::Formula { expr, cached: Some(Box::new(XlsxCellValue::Error(error.clone()))) };
            match mutations.first_mut() { Some(XlsxMutation::InsertCell(insert)) => insert.value = cached, Some(XlsxMutation::SetCell(edit)) => edit.value = cached, _ => return Err(unavailable()) }
            let mut verified = snapshot.clone();
            for mutation in &mutations {
                semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::apply_checked(&mut verified, mutation).ok_or_else(|| unavailable())?;
            }
            let check = verified.project_workbook().map_err(|_| unavailable())?;
            let present = check.sheets.iter().find(|candidate| candidate.name == sheet).is_some_and(|candidate| candidate.cells.iter().any(|cell| cell.row == row && cell.col == col && matches!(&cell.value, XlsxCellValue::Formula { cached: Some(cached), .. } if **cached == XlsxCellValue::Error(error.clone()))));
            if !present { return Err(unavailable()); }
            admitted_rows(&mutations, locale)?;
            Ok(Some(Emit { artifact_mutations: mutations, ..Default::default() }))
        }
        XlsxSpillPlan::NotArray | XlsxSpillPlan::Unsupported => Err(unavailable()),
    }
}

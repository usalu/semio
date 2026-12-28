//! 🆔 Selects the unclaimed identity and package location for a newly authored worksheet.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetPartNameAllocator, sheet_id::{first_free_sheet_id, record_sheet_id, sheet_id_occupancy_words, sheet_id_search_limit}};

/// 🗂️ Returns the lowest available sheet ID together with the worksheet part and relationship target.
pub(super) fn sheet_slot_identity<'a>(workbook_path: &str, sheet_elements: usize, sheet_ids: impl Iterator<Item = u64>, part_count: usize, part_name: impl FnMut(usize) -> Option<&'a str>) -> Result<(u32, String, String), &'static str> {
    let limit = sheet_id_search_limit(sheet_elements);
    let mut occupied = vec![0; sheet_id_occupancy_words(limit)];
    for id in sheet_ids { record_sheet_id(&mut occupied, id); }
    let sheet_id = occupied.into_iter().enumerate().find_map(|(index, word)| first_free_sheet_id(index, word, limit)).ok_or("worksheet sheet IDs are exhausted")?;
    let workbook_path = workbook_path.trim_start_matches('/');
    let mut parts = WorksheetPartNameAllocator::default();
    let mut words = vec![0; WorksheetPartNameAllocator::required_words(part_count)?];
    parts.advance(workbook_path.as_bytes(), part_count, part_name, &mut words, usize::MAX)?;
    let relative = parts.relationship_target().ok_or("worksheet part names are exhausted")?;
    let parent_end = parts.parent_end().ok_or("worksheet package parent is missing")?;
    let prefix = workbook_path.get(..parent_end).ok_or("worksheet package parent is invalid")?;
    let target = relative.to_string();
    Ok((sheet_id, format!("{prefix}{target}"), target))
}

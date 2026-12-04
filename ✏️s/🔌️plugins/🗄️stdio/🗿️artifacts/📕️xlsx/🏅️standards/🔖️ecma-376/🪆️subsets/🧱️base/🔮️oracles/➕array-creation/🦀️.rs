//! ➕️ Test-only creation witness using rust_xlsxwriter and Calamine.

use super::*;
use calamine::{Reader, Xlsx};
use quick_xml::{events::Event, reader::Reader as XmlReader, Writer, XmlVersion};
use semio_s_plugin_stdio_document_test_oracle::ooxml::{read_parts, write_parts};

#[path = "anchor.rs"]
pub mod anchor;

fn formula_free(input: &[u8]) -> Result<(), String> {
    if !cell_address::workbook_requests_calculation(input)? { return Err("array creation witness requires an existing full-calculation-on-load flag".into()); }
    let mut workbook: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(input)).map_err(|error| error.to_string())?;
    for sheet in workbook.sheet_names() {
        let cells = workbook.worksheet_range(&sheet).map_err(|error| error.to_string())?;
        if cells.used_cells().any(|(_, _, value)| !matches!(value, calamine::Data::Int(_) | calamine::Data::Float(_) | calamine::Data::String(_) | calamine::Data::Bool(_) | calamine::Data::Empty)) { return Err("array creation witness cannot preserve this cell type".into()); }
        let formulas = workbook.worksheet_formula(&sheet).map_err(|error| error.to_string())?;
        if formulas.used_cells().next().is_some() { return Err("array creation witness cannot preserve existing formulas".into()); }
        let part = cell_address::worksheet_part(input, &sheet)?;
        if cell_address::worksheet_has_formulas(input, &part)? { return Err("array creation witness cannot preserve existing formula elements".into()); }
        if cell_address::worksheet_has_merges(input, &part)? { return Err("array creation witness cannot preserve merged cells".into()); }
    }
    Ok(())
}

fn coordinate(reference: &str) -> Option<(u32, u32)> {
    let split = reference.find(|character: char| !character.is_ascii_alphabetic())?;
    let col = reference[..split].bytes().try_fold(0u32, |value, byte| value.checked_mul(26)?.checked_add(u32::from(byte.to_ascii_uppercase().checked_sub(b'A')? + 1)))?;
    let row = reference[split..].parse::<u32>().ok()?;
    Some((row.checked_sub(1)?, col.checked_sub(1)?))
}

fn cell_position(start: &quick_xml::events::BytesStart) -> Result<(u32, u32), String> {
    for attribute in start.attributes() {
        let attribute = attribute.map_err(|error| error.to_string())?;
        if attribute.key.as_ref() == "r" {
            let reference = attribute.normalized_value(XmlVersion::Explicit1_0).map_err(|error| error.to_string())?.to_string();
            return coordinate(&reference).ok_or_else(|| "writer emitted invalid cell reference".into());
        }
    }
    Err("writer emitted a cell without a reference".into())
}

fn uncache_writer_array(xml: &[u8], bounds: (u32, u32, u32, u32)) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(xml).map_err(|error| error.to_string())?;
    let mut reader = XmlReader::from_str(text);
    let mut writer = Writer::new(Vec::new());
    let mut skip = 0usize;
    let mut anchor = false;
    let mut anchors = 0usize;
    let mut removed_values = 0usize;
    let mut removed_followers = 0usize;
    loop {
        let event = reader.read_event().map_err(|error| error.to_string())?;
        match &event {
            Event::Eof => break,
            Event::Start(_) if skip > 0 => { skip += 1; continue; }
            Event::End(_) if skip > 0 => { skip -= 1; continue; }
            _ if skip > 0 => continue,
            Event::Start(start) if start.name().as_ref() == "c" => {
                let (row, col) = cell_position(start)?;
                if (bounds.0..=bounds.2).contains(&row) && (bounds.1..=bounds.3).contains(&col) {
                    if (row, col) != (bounds.0, bounds.1) { skip = 1; removed_followers += 1; continue }
                    anchor = true;
                    anchors += 1;
                }
            }
            Event::Empty(start) if start.name().as_ref() == "c" => {
                let (row, col) = cell_position(start)?;
                if (bounds.0..=bounds.2).contains(&row) && (bounds.1..=bounds.3).contains(&col) { return Err("writer emitted an unexpected empty array cell".into()); }
            }
            Event::Start(start) if anchor && start.name().as_ref() == "v" => { skip = 1; removed_values += 1; continue; }
            Event::Empty(start) if anchor && start.name().as_ref() == "v" => { removed_values += 1; continue; }
            Event::End(end) if end.name().as_ref() == "c" && anchor => anchor = false,
            _ => {}
        }
        writer.write_event(event).map_err(|error| error.to_string())?;
    }
    let count = u64::from(bounds.2 - bounds.0 + 1) * u64::from(bounds.3 - bounds.1 + 1);
    if anchors != 1 || removed_values != 1 || removed_followers as u64 != count - 1 { return Err("writer array cache layout was unexpected".into()); }
    Ok(writer.into_inner())
}

/// 🔎️ Reads one array anchor formula through Calamine.
pub fn formula_at(input: &[u8], sheet: &str, row: u32, col: u32) -> Result<Option<String>, String> {
    let mut workbook: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(input)).map_err(|error| error.to_string())?;
    let formulas = workbook.worksheet_formula(sheet).map_err(|error| error.to_string())?;
    Ok(formulas.get_value((row, col)).filter(|formula| !formula.is_empty()).cloned())
}

fn formula_projection(input: &[u8]) -> Result<Vec<Json>, String> {
    let mut workbook: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(input)).map_err(|error| error.to_string())?;
    let mut result = Vec::new();
    for sheet in workbook.sheet_names() {
        let formulas = workbook.worksheet_formula(&sheet).map_err(|error| error.to_string())?;
        let (first_row, first_col) = formulas.start().unwrap_or((0, 0));
        for (row, col, formula) in formulas.used_cells() {
            result.push(Json::Object(vec![
                ("sheet".into(), Json::String(sheet.clone())),
                ("row".into(), Json::Number((first_row + row as u32) as f64)),
                ("col".into(), Json::Number((first_col + col as u32) as f64)),
                ("formula".into(), Json::String(formula.clone())),
            ]));
        }
    }
    Ok(result)
}

/// 🧮️ Projects both the resolved grid and independently read array-formula metadata.
pub fn projection(original: &[u8], current: &[u8], spec: &Json) -> Result<Json, String> {
    let params = mutation_params(spec);
    let worksheet = params.get("worksheet").ok_or("array creation needs a worksheet")?;
    let row = number(&params, "firstRow").ok_or("array creation needs firstRow")?;
    let col = number(&params, "firstCol").ok_or("array creation needs firstCol")?;
    let vacancy = Json::Object(vec![("worksheet".into(), worksheet.clone()), ("row".into(), Json::Number(row)), ("column".into(), Json::Number(col))]);
    let (sheet, _, _) = cell_address::addressed_vacancy(original, &vacancy)?;
    let grid = read_workbook_grid(current)?;
    if !grid.iter().any(|(name, _)| name == &sheet) { return Err("array target sheet is missing".into()); }
    let mut groups = Vec::new();
    for (name, _) in grid {
        let part = cell_address::worksheet_part(current, &name)?;
        for (r1, c1, r2, c2) in cell_address::array_groups(current, &part)? {
            let formula = formula_at(current, &name, r1, c1)?.ok_or("array anchor formula is missing")?;
            groups.push(Json::Object(vec![
                ("sheet".into(), Json::String(name.clone())),
                ("firstRow".into(), Json::Number(r1 as f64)), ("firstCol".into(), Json::Number(c1 as f64)),
                ("lastRow".into(), Json::Number(r2 as f64)), ("lastCol".into(), Json::Number(c2 as f64)),
                ("formula".into(), Json::String(formula)),
            ]));
        }
    }
    Ok(Json::Object(vec![("grid".into(), project_xlsx_workbook(current, 0)?), ("formulas".into(), Json::Array(formula_projection(current)?)), ("arrayGroups".into(), Json::Array(groups)), ("fullCalcOnLoad".into(), Json::Bool(cell_address::workbook_requests_calculation(current)?))]))
}

/// ↩️ Removes a created array group only when its metadata and resolved grid still match.
pub fn undo(original: &[u8], mutated: &[u8], params: &Json) -> Result<Vec<u8>, String> {
    formula_free(original)?;
    let worksheet = params.get("worksheet").ok_or("array creation needs a worksheet")?;
    let integer = |key| -> Result<u32, String> { match number(params, key) { Some(value) if value >= 0.0 && value.fract() == 0.0 && value <= u32::MAX as f64 => Ok(value as u32), _ => Err(format!("invalid {key}")) } };
    let (r1, c1, r2, c2) = (integer("firstRow")?, integer("firstCol")?, integer("lastRow")?, integer("lastCol")?);
    if r1 == 0 || r2 > 1_048_576 || c2 > 16_383 || r1 > r2 || c1 > c2 { return Err("invalid array rectangle".into()); }
    let vacancy = Json::Object(vec![("worksheet".into(), worksheet.clone()), ("row".into(), Json::Number(r1 as f64)), ("column".into(), Json::Number(c1 as f64))]);
    let (target, _, _) = cell_address::addressed_vacancy(original, &vacancy)?;
    let before = read_workbook_grid(original)?;
    if read_workbook_grid(mutated)? != before { return Err("array creation inverse cannot discard changed grid values".into()); }
    let index = before.iter().position(|(sheet, _)| sheet == &target).ok_or("array target sheet not found")?;
    let part = format!("xl/worksheets/sheet{}.xml", index + 1);
    let bounds = (r1 - 1, c1, r2 - 1, c2);
    if cell_address::array_groups(mutated, &part)? != vec![bounds] || formula_at(mutated, &target, bounds.0, bounds.1)?.as_deref() != Some(string(params, "formula").as_str()) { return Err("array creation inverse found changed formula metadata".into()); }
    write_workbook_grid(&before)
}

/// ➕️ Emits real array metadata while preserving the original resolved grid.
pub fn create(input: &[u8], params: &Json) -> Result<Vec<u8>, String> {
    let worksheet = params.get("worksheet").ok_or("array creation needs a worksheet")?;
    let integer = |key| -> Result<u32, String> { match number(params, key) { Some(value) if value >= 0.0 && value.fract() == 0.0 && value <= u32::MAX as f64 => Ok(value as u32), _ => Err(format!("invalid {key}")) } };
    let (r1, c1, r2, c2) = (integer("firstRow")?, integer("firstCol")?, integer("lastRow")?, integer("lastCol")?);
    let formula = string(params, "formula");
    if r1 == 0 || r2 > 1_048_576 || c2 > 16_383 || r1 > r2 || c1 > c2 || formula.trim().is_empty() || formula.trim() != formula || formula.starts_with('=') || formula.starts_with('{') { return Err("invalid or noncanonical array formula or rectangle".into()); }
    let bounds = (r1 - 1, c1, r2 - 1, c2);
    if u64::from(r2 - r1 + 1) * u64::from(c2 - c1 + 1) > 1024 { return Err("array creation witness is limited to 1024 cells".into()); }
    let vacancy = Json::Object(vec![("worksheet".into(), worksheet.clone()), ("row".into(), Json::Number(r1 as f64)), ("column".into(), Json::Number(c1 as f64))]);
    let (target, _, _) = cell_address::addressed_vacancy(input, &vacancy)?;
    cell_address::array_creation_vacant(input, &worksheet.str("partPath"), bounds)?;
    formula_free(input)?;
    let grid = read_workbook_grid(input)?;
    let mut workbook = rust_xlsxwriter::Workbook::new();
    let mut sheet_index = None;
    for (index, (name, cells)) in grid.iter().enumerate() {
        let sheet = workbook.add_worksheet();
        sheet.set_name(name).map_err(|error| error.to_string())?;
        for (row, col, value) in cells {
            let col = u16::try_from(*col).map_err(|error| error.to_string())?;
            match value {
                GridValue::Number(value) => { sheet.write_number(*row, col, *value).map_err(|error| error.to_string())?; }
                GridValue::Bool(value) => { sheet.write_boolean(*row, col, *value).map_err(|error| error.to_string())?; }
                GridValue::Text(value) => { sheet.write_string(*row, col, value.as_str()).map_err(|error| error.to_string())?; }
            }
        }
        if *name == target {
            sheet_index = Some(index);
            sheet.write_array_formula(bounds.0, bounds.1 as u16, bounds.2, bounds.3 as u16, formula.as_str()).map_err(|error| error.to_string())?;
        }
    }
    let index = sheet_index.ok_or("array target sheet not found")?;
    let bytes = workbook.save_to_buffer().map_err(|error| error.to_string())?;
    let mut parts = read_parts(&bytes)?;
    let part_path = format!("xl/worksheets/sheet{}.xml", index + 1);
    let part = parts.iter_mut().find(|(name, _)| *name == part_path).ok_or("writer omitted the target worksheet")?;
    part.1 = uncache_writer_array(&part.1, bounds)?;
    let output = write_parts(&parts)?;
    if read_workbook_grid(&output)? != grid { return Err("independent writer changed the resolved grid".into()); }
    if cell_address::array_groups(&output, &part_path)? != vec![bounds] || formula_at(&output, &target, bounds.0, bounds.1)?.as_deref() != Some(formula.as_str()) { return Err("independent writer changed the array formula metadata".into()); }
    Ok(output)
}

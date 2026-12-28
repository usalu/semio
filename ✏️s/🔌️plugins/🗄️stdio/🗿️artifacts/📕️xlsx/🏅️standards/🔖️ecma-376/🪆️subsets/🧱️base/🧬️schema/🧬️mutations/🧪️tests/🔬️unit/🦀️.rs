extern crate semio_os_kernel as protocol;

use protocol::{OpText, OpBinary};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::*;
use protocol::command::ColdDiffAlgebra;
use protocol::{ColdMutation, ColdMutationDiff};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxWorkbook};
#[cfg(test)] use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
#[cfg(test)] use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
#[cfg(test)] use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
#[cfg(test)] use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
#[cfg(test)] use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::XlsxDiff;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
#[path = "../🧰️helpers/🦀️.rs"]
mod helpers;
use helpers::{address, set_cell_at, remove_cell_at, workbook, formula_cells};

#[path = "../../🔢️set-numeric-cells/🧪️tests/🦀️.rs"]
mod numeric_batch;

#[path = "worksheet-insert-proof.rs"]
mod worksheet_insert_proof;

#[test]
fn frozen_bands_keep_absolute_cell_addresses() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{xlsx_cell_address, xlsx_worksheet_address, XlsxVisibleCellCollector};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index, WorksheetAxisBands};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../💡️inferences/📘️workbook/bands-fixture.json")).unwrap();
    let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![] }], shared_strings: vec![] };
    let mut snapshot = construction::build_minimal_xlsx(workbook);
    let worksheet = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    snapshot.xml_part_mut(&worksheet.part_path).unwrap().document = xml_document_from_text(fixture["worksheetXml"].as_str().unwrap()).unwrap();
    let worksheet = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    let relationship = &project_worksheet_index(&snapshot).unwrap()[0].0;
    let selected = prepare_selected_worksheet(&snapshot, relationship).unwrap();
    let collector = XlsxVisibleCellCollector::new(&snapshot, &worksheet, &selected).unwrap();
    let axis = |key: &str| WorksheetAxisBands { fixed_end: fixture[key]["fixedEnd"].as_u64().unwrap() as usize, scroll_start: fixture[key]["scrollStart"].as_u64().unwrap() as usize, scroll_end: fixture[key]["scrollEnd"].as_u64().unwrap() as usize };
    let mut actual = Vec::new();
    selected.visit_bands(axis("rows"), axis("columns"), 9, |cell, path| {
        let address = collector.cell(path).unwrap();
        let expected = xlsx_cell_address(&snapshot, "Sheet1", cell.row, cell.col).unwrap();
        assert_eq!(address.node_path, expected.node_path);
        assert_eq!(address.revision, expected.revision);
        actual.push((cell.row, cell.col));
    }).unwrap();
    let expected: Vec<_> = fixture["cells"].as_array().unwrap().iter().map(|cell| (cell[0].as_u64().unwrap() as u32, cell[1].as_u64().unwrap() as u32)).collect();
    assert_eq!(actual, expected);
    assert!(selected.visit_bands(axis("rows"), axis("columns"), 8, |_, _| panic!("rejected plan visited a cell")).is_err());
}

#[test]
fn viewport_revisions_match_first_physical_cell_addresses() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{
        xlsx_cell_address, xlsx_visible_cells, xlsx_worksheet_address, XlsxVisibleCellCollector,
    };
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use std::collections::BTreeMap;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧭️cell-address/viewport.json")).unwrap();
    let workbook = XlsxWorkbook { date_1904: false,
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] }],
        shared_strings: serde_json::from_value(fixture["sharedStrings"].clone()).unwrap(),
    };
    let mut snapshot = construction::build_minimal_xlsx(workbook);
    let original = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    snapshot.xml_part_mut(&original.part_path).unwrap().document = xml_document_from_text(fixture["worksheetXml"].as_str().unwrap()).unwrap();
    let worksheet = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    let range = |key: &str| serde_json::from_value::<[usize; 2]>(fixture[key].clone()).unwrap();
    let [first_row, end_row] = range("rows");
    let [first_col, end_col] = range("columns");
    let actual = xlsx_visible_cells(&snapshot, &worksheet, first_row..end_row, first_col..end_col).unwrap()
        .into_iter().map(|(coordinate, cell)| (coordinate, (cell.revision, cell.style_index.ok()))).collect::<BTreeMap<_, _>>();
    let expected: BTreeMap<_, _> = fixture["cells"].as_array().unwrap().iter().map(|cell| {
        let row = serde_json::from_value::<u32>(cell["row"].clone()).unwrap();
        let column = serde_json::from_value::<u32>(cell["column"].clone()).unwrap();
        let path = serde_json::from_value::<Vec<usize>>(cell["path"].clone()).unwrap();
        let style = serde_json::from_value::<Option<usize>>(cell["style"].clone()).unwrap();
        let address = xlsx_cell_address(&snapshot, "Sheet1", row, column).unwrap();
        assert_eq!(address.node_path, path);
        ((row, column), (address.revision, style))
    }).collect();
    assert_eq!(actual, expected);
    assert!(xlsx_visible_cells(&snapshot, &worksheet, first_row..first_row, first_col..end_col).unwrap().is_empty());

    let worksheets = project_worksheet_index(&snapshot).unwrap();
    let selected = prepare_selected_worksheet(&snapshot, &worksheets[0].0).unwrap();
    let collector = XlsxVisibleCellCollector::new(&snapshot, &worksheet, &selected).unwrap();
    let mut fused = BTreeMap::new();
    let mut projected = Vec::new();
    selected.visit_window(first_row..end_row, first_col..end_col, |cell, path| {
        let address = collector.cell(path).unwrap();
        fused.insert((cell.row, cell.col), (address.revision, address.style_index.ok()));
        projected.push(cell);
    }).unwrap();
    selected.visit_window(first_row..first_row, first_col..end_col, |_, _| panic!("empty viewport visited a cell")).unwrap();
    selected.visit_window(first_row..end_row, first_col..first_col, |_, _| panic!("empty viewport visited a cell")).unwrap();
    assert_eq!(fused, expected);
    let other = snapshot.clone();
    assert!(XlsxVisibleCellCollector::new(&other, &worksheet, &selected).is_err());
    assert_eq!(projected.len(), expected.len());
    let first = fixture["firstDuplicate"].as_array().unwrap();
    let matches = |cell: &&XlsxCell| u64::from(cell.row) == first[0].as_u64().unwrap() &&
        u64::from(cell.col) == first[1].as_u64().unwrap();
    let cell = projected.iter().find(matches).unwrap();
    assert_eq!(cell.value, XlsxCellValue::SharedString(0));
    assert_eq!(selected.shared_strings[0], first[2].as_str().unwrap());
    let mut changed = snapshot.clone();
    let text = fixture["changedSharedString"].as_str().unwrap();
    let xml = format!("<sst xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><si><t>{text}</t></si></sst>");
    changed.xml_part_mut(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::SHARED_STRINGS_PART).unwrap().document = xml_document_from_text(&xml).unwrap();
    let changed_worksheet = xlsx_worksheet_address(&changed, "Sheet1").unwrap();
    let changed_prepared = prepare_selected_worksheet(&changed, &worksheets[0].0).unwrap();
    let changed_collector = XlsxVisibleCellCollector::new(&changed, &changed_worksheet, &changed_prepared).unwrap();
    let mut changed_fused = BTreeMap::new();
    changed_prepared.visit_window(first_row..end_row, first_col..end_col, |cell, path| { let address = changed_collector.cell(path).unwrap(); changed_fused.insert((cell.row, cell.col), address.revision); }).unwrap();
    let coordinate = (first[0].as_u64().unwrap() as u32, first[1].as_u64().unwrap() as u32);
    assert_ne!(changed_fused[&coordinate], actual[&coordinate].0);
    assert_eq!(changed_fused[&coordinate], xlsx_cell_address(&changed, "Sheet1", coordinate.0, coordinate.1).unwrap().revision);

}

#[semio_framework_async_macros::async_test]
async fn insert_then_remove_sheet_apply_and_inverse() {
    let base = fixture();
    let insert = XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&base, XlsxSheet { name: "New".into(), cells: vec![] }, None).expect("the gesture mints the sheet slot"));
    let mut after = base.clone();
    apply_xlsx_mutation(&mut after, &insert);
    let sheets = workbook(&after).sheets;
    assert_eq!(sheets.len(), 3);
    assert!(sheets.iter().any(|s| s.name == "New"));

    for inv in ::semio_os_kernel::ColdMutation::inverse(&insert, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut after, &inv);
    }
    assert_eq!(after, base);
}

#[semio_framework_async_macros::async_test]
async fn worksheet_insertion_preserves_workbook_relationship_prefixes() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{R_NS, SML_NS};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let cases: serde_json::Value = serde_json::from_str(include_str!("worksheet-slot-prefixes.json")).unwrap();
    let workbook_path = "xl/workbook.xml";
    for case in cases.as_array().unwrap() {
        let local = |key: &str| case[key].as_str().unwrap();
        let owner_prefix = local("ownerPrefix");
        let qualify = |name: &str| if owner_prefix.is_empty() { name.to_string() } else { format!("{owner_prefix}:{name}") };
        let namespace = if owner_prefix.is_empty() { "xmlns".to_string() } else { format!("xmlns:{owner_prefix}") };
        let relationship_prefix = local("existingPrefix");
        let relationship_declaration = format!(r#" xmlns:{relationship_prefix}="{R_NS}""#);
        let (inherited, direct) = if case["inheritedPrefix"].is_null() { ("", relationship_declaration.as_str()) } else { (relationship_declaration.as_str(), "") };
        let (owner, sheets, sheet) = (qualify("workbook"), qualify("sheets"), qualify("sheet"));
        let xml = format!(r#"<{owner} {namespace}="{SML_NS}"{inherited}><{sheets}><{sheet}{direct} name="Sheet1" sheetId="1" {relationship_prefix}:id="rId1"/><{sheet}{direct} name="Sheet2" sheetId="2" {relationship_prefix}:id="rId2"/></{sheets}></{owner}>"#);
        let mut base = fixture();
        base.xml_part_mut(workbook_path).unwrap().document = xml_document_from_text(&xml).unwrap();
        let insert = insert_sheet::InsertSheet::minted(&base, XlsxSheet { name: "New".into(), cells: vec![] }, None).unwrap();
        let expected = local("expectedPrefix");
        let slot = insert.slot.as_ref().unwrap();
        let XmlNode::Element { attrs, .. } = &slot.entry else { panic!("worksheet element") };
        assert!(attrs.iter().any(|attr| attr.name == format!("{expected}:id") && attr.value == slot.relationship.id), "{}", local("name"));
        assert_eq!(attrs.iter().any(|attr| attr.name == format!("xmlns:{expected}") && attr.value == R_NS), case["local"].as_bool().unwrap());
        let mutation = XlsxMutation::InsertSheet(insert);
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
        assert!(apply_xlsx_mutation(&mut base, &mutation).messages().is_empty());
        assert_eq!(workbook(&base).sheets.last().unwrap().name, "New");
    }
}

#[semio_framework_async_macros::async_test]
async fn worksheet_removal_restores_the_exact_sheet_element() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{R_NS, SML_NS};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let cases: serde_json::Value = serde_json::from_str(include_str!("worksheet-slot-restoration.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let field = |key: &str| case[key].as_str().unwrap();
        let owner_prefix = field("ownerPrefix");
        let qualify = |name: &str| if owner_prefix.is_empty() { name.to_string() } else { format!("{owner_prefix}:{name}") };
        let namespace = if owner_prefix.is_empty() { "xmlns".to_string() } else { format!("xmlns:{owner_prefix}") };
        let (owner, sheets, first) = (qualify("workbook"), qualify("sheets"), qualify("sheet"));
        let (entry, rel, child) = (field("entryPrefix"), field("relationshipPrefix"), field("child"));
        let xml = format!(r#"<{owner} {namespace}="{SML_NS}"><{sheets}><{first} xmlns:first="{R_NS}" name="Sheet1" sheetId="1" first:id="rId1"/><{entry}:sheet xmlns:{entry}="{SML_NS}" xmlns:{rel}="{R_NS}" name="Sheet2" sheetId="2" {rel}:id="rId2">{child}</{entry}:sheet></{sheets}></{owner}>"#);
        let mut base = fixture();
        base.xml_part_mut("xl/workbook.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        let mutation = XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: "Sheet2".into() });
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
        let inverse = semio_os_kernel::ColdMutation::inverse(&mutation, &base).unwrap();
        let [restoration @ XlsxMutation::InsertSheet(_)] = inverse.as_slice() else { panic!("worksheet removal must carry one exact restoration") };
        let printed = restoration.print_op();
        assert!(!printed.contains('\n'));
        assert_eq!(&XlsxMutation::parse_op(&printed).unwrap(), restoration);
        assert_eq!(&XlsxMutation::decode_op(&restoration.encode_op().unwrap()).unwrap(), restoration);

    }
}

#[semio_framework_async_macros::async_test]
async fn remove_sheet_inverse_restores_removed_sheet() {
    let base = fixture();
    let remove = XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: "Sheet2".into() });
    let mut after = base.clone();
    apply_xlsx_mutation(&mut after, &remove);
    assert_eq!(workbook(&after).sheets.len(), 1);
    for inv in ::semio_os_kernel::ColdMutation::inverse(&remove, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut after, &inv);
    }
    assert_eq!(after, base);
}

#[semio_framework_async_macros::async_test]
async fn rename_sheet_apply_and_inverse() {
    let base = fixture();
    let rename = XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: "Sheet2".into(), new_name: "Renamed".into() });
    let mut after = base.clone();
    apply_xlsx_mutation(&mut after, &rename);
    let sheets = workbook(&after).sheets;
    assert!(!sheets.iter().any(|s| s.name == "Sheet2"));
    let renamed = sheets.iter().find(|s| s.name == "Renamed").expect("renamed sheet present");
    assert!(renamed.cells.is_empty());
    for inv in ::semio_os_kernel::ColdMutation::inverse(&rename, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut after, &inv);
    }
    assert_eq!(after, base);
}

#[semio_framework_async_macros::async_test]
async fn move_sheet_apply_inverse_and_refusals() {
    let base = ordered_base();
    let names = |snapshot: &XlsxSnapshot| workbook(snapshot).sheets.into_iter().map(|sheet| sheet.name).collect::<Vec<_>>();
    for (name, index, expected) in [("First", 2, ["Middle", "Last", "First"]), ("Last", 0, ["Last", "First", "Middle"]), ("Middle", 0, ["Middle", "First", "Last"]), ("Middle", 2, ["First", "Last", "Middle"]), ("First", 1, ["Middle", "First", "Last"])] {
        let moved = XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: name.into(), index });
        let mut after = base.clone();
        assert!(apply_xlsx_mutation(&mut after, &moved).messages().is_empty(), "{name} to {index}");
        assert_eq!(names(&after), expected, "{name} to {index}");
        assert_eq!(workbook(&after).sheets.iter().map(|sheet| sheet.cells.len()).sum::<usize>(), workbook(&base).sheets.iter().map(|sheet| sheet.cells.len()).sum::<usize>(), "no cell is lost");
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&moved, &base).expect("a move has an inverse");
        assert_eq!(inverse, vec![XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: name.into(), index: names(&base).iter().position(|sheet| sheet == name).unwrap() })]);
        for step in inverse {
            apply_xlsx_mutation(&mut after, &step);
        }
        assert_eq!(after, base, "{name} to {index} is undone verbatim");
    }
    let mut unchanged = base.clone();
    let outcome = apply_xlsx_mutation(&mut unchanged, &XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: "Middle".into(), index: 1 }));
    assert!(outcome.messages().is_empty() && unchanged == base, "moving a sheet to the position it holds changes nothing");
    for refused in [move_sheet::MoveSheet { name: "Missing".into(), index: 0 }, move_sheet::MoveSheet { name: "First".into(), index: 3 }] {
        let mut after = base.clone();
        assert!(!apply_xlsx_mutation(&mut after, &XlsxMutation::MoveSheet(refused.clone())).messages().is_empty(), "{refused:?} is refused");
        assert_eq!(after, base);
    }
}

#[semio_framework_async_macros::async_test]
async fn set_and_remove_cell_apply_and_inverse() {
    let base = fixture();
    let set_existing = set_cell_at(&base, "Sheet1", 1, 0, XlsxCellValue::Boolean(true));
    let mut after = base.clone();
    apply_xlsx_mutation(&mut after, &set_existing);
    assert_eq!(workbook(&after).sheets[0].cells[0].value, XlsxCellValue::Boolean(true));
    for inv in ::semio_os_kernel::ColdMutation::inverse(&set_existing, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut after, &inv);
    }
    assert_eq!(after, base);

    assert!(cell_address::xlsx_cell_address(&base, "Sheet1", 2, 3).is_err(), "set-cell edits an existing SpreadsheetML cell: a cell the worksheet does not carry has no address");

    let remove = remove_cell_at(&base, "Sheet1", 1, 0);
    let mut after3 = base.clone();
    apply_xlsx_mutation(&mut after3, &remove);
    assert!(workbook(&after3).sheets[0].cells.is_empty());
    for inv in ::semio_os_kernel::ColdMutation::inverse(&remove, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut after3, &inv);
    }
    assert_eq!(after3, base);
}

#[semio_framework_async_macros::async_test]
async fn shared_string_mutations_apply_and_inverse() {
    let base = fixture();
    let insert = XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: "world".into(), index: None, node: None });
    let mut after = base.clone();
    apply_xlsx_mutation(&mut after, &insert);
    assert_eq!(workbook(&after).shared_strings, vec!["hello".to_string(), "world".to_string()]);
    for inv in ::semio_os_kernel::ColdMutation::inverse(&insert, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut after, &inv);
    }
    assert_eq!(after, base);

    let set = XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index: 0, value: "changed".into(), node: None });
    let mut after2 = base.clone();
    apply_xlsx_mutation(&mut after2, &set);
    assert_eq!(workbook(&after2).shared_strings, vec!["changed".to_string()]);
    for inv in ::semio_os_kernel::ColdMutation::inverse(&set, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut after2, &inv);
    }
    assert_eq!(after2, base);

    let remove = XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 0 });
    let mut after3 = base.clone();
    apply_xlsx_mutation(&mut after3, &remove);
    assert!(workbook(&after3).shared_strings.is_empty());
    for inv in ::semio_os_kernel::ColdMutation::inverse(&remove, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut after3, &inv);
    }
    assert_eq!(after3, base);
}

#[semio_framework_async_macros::async_test]
async fn removing_unreferenced_shared_string_reindexes_later_references() {
    let mut snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(1) }] }],
        shared_strings: vec!["drop".into(), "keep".into()],
    });
    apply_xlsx_mutation(&mut snapshot, &XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 0 }));
    let projected = workbook(&snapshot);
    assert_eq!(projected.shared_strings, vec!["keep".to_string()]);
    assert_eq!(projected.sheets[0].cells[0].value, XlsxCellValue::SharedString(0));
    let shared_strings = snapshot.part_text(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::SHARED_STRINGS_PART).expect("shared strings XML");
    assert!(shared_strings.contains("count=\"1\""));
    assert!(shared_strings.contains("uniqueCount=\"1\""));
}

//#region 🔖️MutationDiffLaw
#[semio_framework_async_macros::async_test]
async fn mutation_diff_law() {
    for mutation in demo_mutation_cases() {
        let base = fixture();
        let diff_direct = ::semio_os_kernel::ColdMutation::diff(&mutation, &base);
        let applied_via_diff = protocol::apply_diff_cold(diff_direct.diff(), &base).unwrap();

        let mut via_apply = base.clone();
        let diff_from_apply = apply_xlsx_mutation(&mut via_apply, &mutation);

        assert_eq!(applied_via_diff, via_apply, "mutation_diff_law: apply mismatch for {mutation:?}");
        assert_eq!(diff_direct, diff_from_apply, "mutation_diff_law: diff mismatch for {mutation:?}");
    }
}
//#endregion 🔖️MutationDiffLaw

//#region 🔖️InverseLaw
#[semio_framework_async_macros::async_test]
async fn inverse_law() {
    for mutation in demo_mutation_cases() {
        let base = fixture();

        let mut round_tripped = base.clone();
        apply_xlsx_mutation(&mut round_tripped, &mutation);
        for inverse_mutation in <XlsxMutation as ColdMutation<XlsxSnapshot>>::inverse(&mutation, &base).expect("valid retained mutation inverse fixture") {
            apply_xlsx_mutation(&mut round_tripped, &inverse_mutation);
        }
        assert_eq!(round_tripped, base, "inverse_law (mutation-level).await failed for {mutation:?}");

        let diff = ::semio_os_kernel::ColdMutation::diff(&mutation, &base);
        let next = protocol::apply_diff_cold(diff.diff(), &base).unwrap();
        let inverse_diff = ColdDiffAlgebra::inverse(diff.diff(), &base);
        let restored = protocol::apply_diff_cold(&inverse_diff, &next).unwrap();
        assert_eq!(restored, base, "inverse_law (diff-level).await failed for {mutation:?}");
    }
}
//#endregion 🔖️InverseLaw

//#region 🔖️AbsorbLaw
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn assert_absorb_matches_sequential(base: &XlsxSnapshot, d1: &XlsxDiff, d2: &XlsxDiff) -> XlsxDiff {
    let sequential = protocol::apply_diff_cold(d2, &protocol::apply_diff_cold(d1, base).unwrap()).unwrap();
    let mut absorbed = d1.clone();
    ColdMutationDiff::absorb(&mut absorbed, d2.clone());
    assert_eq!(protocol::apply_diff_cold(&absorbed, base).unwrap(), sequential, "absorb_law: apply(absorb(d1,d2), base) != sequential");
    absorbed
}

/// 🧮️ One worksheet with two cells, `A1` and `B1` — cell edits address EXISTING SpreadsheetML cells.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn two_cell_base() -> XlsxSnapshot {
    semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.0) }, XlsxCell { row: 1, col: 1, value: XlsxCellValue::Number(2.0) }] }],
        shared_strings: vec![],
    })
}

/// 🎯️ A cell-level diff touches exactly one authoritative XML part — the addressed worksheet — and never the OPC lane.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn assert_only_part_modified(diff: &XlsxDiff, part: &str) {
    assert!(diff.opc.is_none(), "a cell edit never reaches the lossless OPC lane");
    let parts = diff.xml_parts.as_ref().expect("xml parts diff present");
    assert!(parts.removed.is_empty() && parts.inserted.is_empty() && parts.moved.is_empty(), "a cell edit neither adds nor removes a part");
    assert_eq!(parts.modified.iter().map(|modified| modified.id.as_str()).collect::<Vec<_>>(), vec![part], "a cell edit modifies only its worksheet part");
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn cell_value(snapshot: &XlsxSnapshot, row: u32, col: u32) -> Option<XlsxCellValue> {
    workbook(snapshot).sheets[0].cells.iter().find(|cell| cell.row == row && cell.col == col).map(|cell| cell.value.clone())
}

#[semio_framework_async_macros::async_test]
async fn absorb_law() {
    {
        let base = two_cell_base();
        let sheet = address(&base, "Sheet1", 1, 0).part_path;
        let d1 = ::semio_os_kernel::ColdMutation::diff(&set_cell_at(&base, "Sheet1", 1, 0, XlsxCellValue::Boolean(true)), &base);
        let mid = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&remove_cell_at(&mid, "Sheet1", 1, 0), &mid);
        let absorbed = assert_absorb_matches_sequential(&base, d1.diff(), d2.diff());
        assert_only_part_modified(&absorbed, &sheet);
        let result = protocol::apply_diff_cold(&absorbed, &base).unwrap();
        assert_eq!(cell_value(&result, 1, 0), None, "the modify of a since-removed cell must not survive absorb");
        assert_eq!(cell_value(&result, 1, 1), Some(XlsxCellValue::Number(2.0)), "the untouched neighbour survives");
    }

    {
        let base = two_cell_base();
        let sheet = address(&base, "Sheet1", 1, 0).part_path;
        let d1 = ::semio_os_kernel::ColdMutation::diff(&set_cell_at(&base, "Sheet1", 1, 0, XlsxCellValue::InlineString("f".into())), &base);
        let mid = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&set_cell_at(&mid, "Sheet1", 1, 1, XlsxCellValue::InlineString("g".into())), &mid);
        let absorbed = assert_absorb_matches_sequential(&base, d1.diff(), d2.diff());
        assert_only_part_modified(&absorbed, &sheet);
        let result = protocol::apply_diff_cold(&absorbed, &base).unwrap();
        assert_eq!((cell_value(&result, 1, 0), cell_value(&result, 1, 1)), (Some(XlsxCellValue::InlineString("f".into())), Some(XlsxCellValue::InlineString("g".into()))), "both cell edits must survive absorb");
    }

    {
        let base = two_cell_base();
        let sheet = address(&base, "Sheet1", 1, 0).part_path;
        let d1 = ::semio_os_kernel::ColdMutation::diff(&set_cell_at(&base, "Sheet1", 1, 0, XlsxCellValue::InlineString("f".into())), &base);
        let mid = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&set_cell_at(&mid, "Sheet1", 1, 0, XlsxCellValue::InlineString("patched".into())), &mid);
        let absorbed = assert_absorb_matches_sequential(&base, d1.diff(), d2.diff());
        assert_only_part_modified(&absorbed, &sheet);
        assert_eq!(cell_value(&protocol::apply_diff_cold(&absorbed, &base).unwrap(), 1, 0), Some(XlsxCellValue::InlineString("patched".into())));
    }

    {
        let base = two_cell_base();
        let d1 = ::semio_os_kernel::ColdMutation::diff(&set_cell_at(&base, "Sheet1", 1, 0, XlsxCellValue::Number(10.0)), &base);
        let mid1 = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&set_cell_at(&mid1, "Sheet1", 1, 1, XlsxCellValue::Number(20.0)), &mid1);
        let mid2 = protocol::apply_diff_cold(d2.diff(), &mid1).unwrap();
        let d3 = ::semio_os_kernel::ColdMutation::diff(&remove_cell_at(&mid2, "Sheet1", 1, 0), &mid2);
        let sequential = protocol::apply_diff_cold(d3.diff(), &mid2).unwrap();

        let mut left = d1.diff().clone();
        ColdMutationDiff::absorb(&mut left, d2.diff().clone());
        ColdMutationDiff::absorb(&mut left, d3.diff().clone());

        let mut d2_then_d3 = d2.diff().clone();
        ColdMutationDiff::absorb(&mut d2_then_d3, d3.diff().clone());
        let mut right = d1.diff().clone();
        ColdMutationDiff::absorb(&mut right, d2_then_d3);

        assert_eq!(protocol::apply_diff_cold(&left, &base).unwrap(), sequential, "absorb associativity (left) failed");
        assert_eq!(protocol::apply_diff_cold(&right, &base).unwrap(), sequential, "absorb associativity (right) failed");
    }
}
//#endregion 🔖️BetweenRoundtripLaw

//#region 🔖️CodecRetentionLaw
#[semio_framework_async_macros::async_test]
async fn codec_retention_law() {
    let snap = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![XlsxSheet {
            name: "Sheet1".into(),
            cells: vec![
                XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) },
                XlsxCell { row: 1, col: 1, value: XlsxCellValue::Number(9.5) },
                XlsxCell { row: 2, col: 0, value: XlsxCellValue::Boolean(true) },
                XlsxCell { row: 2, col: 1, value: XlsxCellValue::InlineString("literal".into()) },
                XlsxCell { row: 3, col: 0, value: XlsxCellValue::Formula { expr: "SUM(B1:B2)".into(), cached: Some(Box::new(XlsxCellValue::Number(9.5))) } },
            ],
        }],
        shared_strings: vec!["Hello".into()],
    });
    let bytes = pack::snapshot::ArtifactPack::encode_pack(&snap);
    let decoded = <XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("decode");
    assert_eq!(decoded, snap);
}
//#endregion 🔖️FieldSweep

//#region 🔖️OpTextBinaryRoundtripLaw
/// 🧪️ F6: `OpText`/`OpBinary` round-trip laws for the hand-rolled `XlsxMutation` grammar —
/// exercises every variant, incl. the optional insertion positions and
/// `SetCell`'s lineage-bound cell address plus its direct `XlsxCellValue` payload (incl.
/// `Formula.cached` and raw `,`/`:`/`[`/`]` bytes-through-hex in a string value).
#[semio_framework_async_macros::async_test]
async fn op_text_binary_roundtrip_law() {
    let base = fixture();
    let cell = || address(&base, "Sheet1", 1, 0);

    let mutations = vec![
        XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet: XlsxSheet { name: "New, odd: [name]".into(), cells: vec![XlsxCell { row: 1, col: 2, value: XlsxCellValue::Empty }] }, index: None, slot: None }),
        XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet: XlsxSheet { name: "Placed".into(), cells: vec![] }, index: Some(1), slot: None }),
        XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: "Sheet2".into() }),
        XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: "Sheet2".into(), new_name: "Renamed".into() }),
        XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: "Sheet, 2: [odd]".into(), index: 7 }),
        XlsxMutation::SetCell(set_cell::SetCell { address: cell(), value: XlsxCellValue::Number(-2.5), node: None }),
        XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), cells: vec![set_numeric_cells::NumericCellLexeme { row: 1, column: 0, lexeme: "-2.5".into() }] }),
        XlsxMutation::SetWorksheetPane(set_worksheet_pane::SetWorksheetPane::minted(&base, "Sheet1", true).unwrap()),
        XlsxMutation::SetCell(set_cell::SetCell { address: cell(), value: XlsxCellValue::SharedString(3), node: None }),
        XlsxMutation::SetCell(set_cell::SetCell { address: cell(), value: XlsxCellValue::Boolean(false), node: None }),
        XlsxMutation::SetCell(set_cell::SetCell { address: cell(), value: XlsxCellValue::InlineString("has, weird: [chars]".into()), node: None }),
        XlsxMutation::SetCell(set_cell::SetCell { address: cell(), value: XlsxCellValue::Formula { expr: "SUM(A1:A4)".into(), cached: Some(Box::new(XlsxCellValue::Number(1.5))) }, node: None }),
        XlsxMutation::SetCell(set_cell::SetCell { address: cell(), value: XlsxCellValue::Formula { expr: "NA()".into(), cached: None }, node: None }),
        XlsxMutation::RemoveCell(remove_cell::RemoveCell { address: cell(), keep_row: false }),
        XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: "z".into(), index: None, node: None }),
        XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: "z".into(), index: Some(0), node: None }),
        XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 0 }),
        XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index: 0, value: "y".into(), node: None }),
        XlsxMutation::SetCalculationProperties(calculation_properties::SetCalculationProperties { part_path: "xl/workbook.xml".into(), node: None, index: None }),
        XlsxMutation::SetCalculationProperties(calculation_properties::SetCalculationProperties { part_path: "xl/work book.xml".into(), node: Some(XmlNode::Element { name: "calcPr".into(), attrs: vec![XmlAttr { name: "fullCalcOnLoad".into(), value: "1".into() }], children: vec![] }), index: Some(3) }),
    ];
    for mutation in mutations {
        let printed = mutation.print_op();
        assert!(!printed.contains('\n'), "print_op must be one line, got {printed:?}");
        let parsed = XlsxMutation::parse_op(&printed).unwrap_or_else(|e| panic!("parse_op({printed:?}) failed: {e}"));
        assert_eq!(parsed, mutation, "print_op/parse_op round-trip mismatch for {mutation:?} (printed {printed:?})");

        let encoded = mutation.encode_op().unwrap_or_else(|e| panic!("encode_op({mutation:?}) failed: {e}"));
        let decoded = XlsxMutation::decode_op(&encoded).unwrap_or_else(|e| panic!("decode_op failed: {e}"));
        assert_eq!(decoded, mutation, "encode_op/decode_op round-trip mismatch for {mutation:?}");
    }
}

/// 🧪️ Array mutation text follows the language-neutral cases and preserves all optional payloads.
#[test]
fn array_mutation_text_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🚪️io/📝️text/🧬️mutations/🧪️tests/🔣️.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let line = case["line"].as_str().unwrap();
        let mutation = XlsxMutation::parse_op(line).unwrap();
        match &mutation {
            XlsxMutation::ReplaceArrayCells(value) => { assert_eq!(case["kind"], "replace-array-cells"); assert_eq!((value.first_row, value.first_col, value.last_row, value.last_col), (2, 1, 4, 1)); assert!(value.cells.is_empty()); }
            XlsxMutation::UpdateArrayFormula(value) => { assert_eq!(case["kind"], "update-array-formula"); assert_eq!(value.formula.as_deref(), Some("SUM(A1:A4)")); }
            XlsxMutation::CreateArrayFormula(value) => { assert_eq!(case["kind"], "create-array-formula"); assert_eq!((value.first_row, value.first_col, value.last_row, value.last_col), (2, 1, 4, 1)); assert_eq!(value.formula, "A2:A4*3"); }
            XlsxMutation::SetArrayAnchor(value) => {
                assert_eq!(case["kind"], "set-array-anchor");
                assert_eq!((value.first_row, value.first_col, value.last_row, value.last_col), (2, 1, 4, 1));
                assert_eq!(value.child_index, 3);
                assert_eq!(Some(value.result_revision.as_str()), case["resultRevision"].as_str());
                assert_eq!(value.row_index.map(|index| index as u64), case["rowIndex"].as_u64());
                assert_eq!(value.formula.as_deref(), case["formula"].as_str());
            }
            other => panic!("unexpected array mutation: {other:?}"),
        }
        assert_eq!(mutation.print_op(), line);
        assert_eq!(XlsxMutation::parse_op(&mutation.print_op()).unwrap(), mutation);
        assert_eq!(XlsxMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), mutation);
    }
    let base = fixture();
    let address = address(&base, "Sheet1", 1, 0);
    let worksheet = cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap();
    for mutation in [
        XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet, first_row: 1, first_col: 0, last_row: 1, last_col: 0, cells: vec![replace_array_cells::ArrayCellValue { row: 1, column: 0, value: XlsxCellValue::Number(3.5) }], restore: Some(XmlNode::Text { text: "original".into() }) }),
        XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address.clone(), formula: None, cache: Some(vec![XlsxCellValue::Boolean(true)]), restore: None }),
        XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address, formula: None, cache: None, restore: Some(vec![update_array_formula::ArrayFormulaNode { path: vec![0, 1], node: XmlNode::Text { text: "old".into() } }]) }),
    ] {
        assert_eq!(XlsxMutation::parse_op(&mutation.print_op()).unwrap(), mutation);
        assert_eq!(XlsxMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), mutation);
    }
    assert!(XlsxMutation::parse_op("create-array-formula worksheet=00").is_err());
    assert!(XlsxMutation::parse_op("update-array-formula address=00").is_err());
}
//#endregion 🔖️OpTextBinaryRoundtripLaw

//#region 🔖️KindsConformanceLaw
/// 🧭️ `kind_of` is an EXHAUSTIVE match (no wildcard arm) — the compiler refuses this file if a
/// variant is added to `XlsxMutation` without a matching kebab-case spelling here, which is what
/// keeps `KINDS` honest against the enum. The second half reads the sibling oracle manifest's
/// `kinds` array as text (the framework never parses Rust, so this is the only side that can
/// prove the manifest matches) and asserts the same list, in the same order.
#[semio_framework_async_macros::async_test]
async fn kinds_match_enum_and_catalog() {
    fn kind_of(mutation: &XlsxMutation) -> &'static str {
        match mutation {
            XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { .. }) => "replace-array-cells",
            XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { .. }) => "update-array-formula",
            XlsxMutation::CreateArrayFormula(create_array_formula::CreateArrayFormula { .. }) => "create-array-formula",
            XlsxMutation::RestoreSharedFormula(_) => "restore-shared-formula",
            XlsxMutation::SetArrayAnchor(_) => "set-array-anchor",
            XlsxMutation::InsertSheet(insert_sheet::InsertSheet { .. }) => "insert-sheet",
            XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { .. }) => "remove-sheet",
            XlsxMutation::RenameSheet(rename_sheet::RenameSheet { .. }) => "rename-sheet",
            XlsxMutation::MoveSheet(move_sheet::MoveSheet { .. }) => "move-sheet",
            XlsxMutation::SetCell(set_cell::SetCell { .. }) => "set-cell",
            XlsxMutation::SetNumericCells(_) => "set-numeric-cells",
            XlsxMutation::SetWorksheetPane(_) => "set-worksheet-pane",
            XlsxMutation::InsertCell(insert_cell::InsertCell { .. }) => "insert-cell",
            XlsxMutation::RemoveCell(remove_cell::RemoveCell { .. }) => "remove-cell",
            XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { .. }) => "insert-shared-string",
            XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { .. }) => "remove-shared-string",
            XlsxMutation::SetSharedString(set_shared_string::SetSharedString { .. }) => "set-shared-string",
            XlsxMutation::SetRelationship(set_relationship::SetRelationship { .. }) => "set-relationship",
            XlsxMutation::RemoveRelationship(remove_relationship::RemoveRelationship { .. }) => "remove-relationship",
            XlsxMutation::SetContentType(set_content_type::SetContentType { .. }) => "set-content-type",
            XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { .. }) => "remove-content-type",
            XlsxMutation::SetCalculationProperties(calculation_properties::SetCalculationProperties { .. }) => "set-calculation-properties",
        }
    }
    let samples = [
        XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet: XlsxSheet::default(), index: None, slot: None }),
        XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: String::new() }),
        XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: String::new(), new_name: String::new() }),
        XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: String::new(), index: 0 }),
        XlsxMutation::SetCell(set_cell::SetCell { address: address(&fixture(), "Sheet1", 1, 0), value: XlsxCellValue::Empty, node: None }),
        XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: cell_address::xlsx_worksheet_address(&fixture(), "Sheet1").unwrap(), cells: Vec::new() }),
        XlsxMutation::SetWorksheetPane(set_worksheet_pane::SetWorksheetPane::minted(&fixture(), "Sheet1", true).unwrap()),
        XlsxMutation::InsertCell(insert_cell::InsertCell { address: cell_address::xlsx_cell_vacancy_address(&fixture(), "Sheet1", 2, 1).unwrap(), value: XlsxCellValue::Empty, node: None }),
        XlsxMutation::RemoveCell(remove_cell::RemoveCell { address: address(&fixture(), "Sheet1", 1, 0), keep_row: false }),
        XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: String::new(), index: None, node: None }),
        XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 0 }),
        XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index: 0, value: String::new(), node: None }),
        XlsxMutation::SetRelationship(set_relationship::SetRelationship { owner: String::new(), id: String::new(), rel_type: String::new(), target: String::new(), external: false, index: None }),
        XlsxMutation::RemoveRelationship(remove_relationship::RemoveRelationship { owner: String::new(), id: String::new() }),
        XlsxMutation::SetContentType(set_content_type::SetContentType { is_override: false, name: String::new(), content_type: String::new(), index: None }),
        XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { is_override: false, name: String::new() }),
        XlsxMutation::SetCalculationProperties(calculation_properties::SetCalculationProperties { part_path: String::new(), node: None, index: None }),
        XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet: cell_address::xlsx_worksheet_address(&fixture(), "Sheet1").unwrap(), first_row: 1, first_col: 0, last_row: 1, last_col: 0, cells: Vec::new(), restore: None }),
        XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&fixture(), "Sheet1", 1, 0), formula: None, cache: None, restore: None }),
        XlsxMutation::CreateArrayFormula(create_array_formula::CreateArrayFormula { dynamic: false, worksheet: cell_address::xlsx_worksheet_address(&fixture(), "Sheet1").unwrap(), first_row: 1, first_col: 0, last_row: 1, last_col: 0, formula: "1".into() }),
        XlsxMutation::RestoreSharedFormula(restore_shared_formula::RestoreSharedFormula { set_anchor: None, insert_anchor: None, followers: Vec::new(), members: Vec::new() }),
        XlsxMutation::SetArrayAnchor(set_array_anchor::SetArrayAnchor { worksheet: cell_address::xlsx_worksheet_address(&fixture(), "Sheet1").unwrap(), first_row: 1, first_col: 0, last_row: 1, last_col: 0, row_index: None, child_index: 0, result_revision: String::new(), formula: None, metadata_cell: None, metadata_edit: None }),
    ];
    let from_enum: Vec<&'static str> = samples.iter().map(kind_of).collect();
    assert_eq!(from_enum, KINDS, "KINDS must list every XlsxMutation variant, in declaration order");

    let manifest = include_str!("../../../../🔮️oracles/🔣️.json");
    let needle = "\"kinds\": [";
    let start = manifest.find(needle).expect("manifest declares a kinds array") + needle.len();
    let end = start + manifest[start..].find(']').expect("kinds array is closed");
    let declared: Vec<String> = manifest[start..end].split(',').map(|entry| entry.trim().trim_matches('"').to_string()).filter(|entry| !entry.is_empty()).collect();
    assert_eq!(declared, KINDS, "the oracle manifest's kinds must match XlsxMutation exactly");
}
//#endregion 🔖️KindsConformanceLaw

//#region 🔖️InverseSumLaw
/// 🧮️ Three sheets, three shared strings (the last one referenced) and a worksheet whose rows 1-3 and row 1's cells A-C give every ordered collection a MIDDLE member.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn ordered_base() -> XlsxSnapshot {
    let cell = |row, col, value| XlsxCell { row, col, value };
    semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![
            XlsxSheet { name: "First".into(), cells: vec![cell(1, 0, XlsxCellValue::Number(1.0)), cell(1, 1, XlsxCellValue::Number(2.0)), cell(1, 2, XlsxCellValue::Number(3.0)), cell(2, 0, XlsxCellValue::Number(4.0)), cell(3, 0, XlsxCellValue::SharedString(2))] },
            XlsxSheet { name: "Middle".into(), cells: vec![cell(1, 0, XlsxCellValue::InlineString("kept".into()))] },
            XlsxSheet { name: "Last".into(), cells: vec![] },
        ],
        shared_strings: vec!["zero".into(), "one".into(), "two".into()],
    })
}

/// ⚖️ Every demo kind satisfies the inverse sum law on the demo fixture.
#[semio_framework_async_macros::async_test]
async fn every_demo_kind_satisfies_the_inverse_sum_law() {
    let base = fixture();
    for mutation in demo_mutation_cases() {
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
    }
}

/// ⚖️ Removing or moving a MIDDLE member of every ordered collection is restored at its original position.
#[semio_framework_async_macros::async_test]
async fn removing_a_middle_member_is_restored_at_its_original_position() {
    let base = ordered_base();
    let laws = protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law;
    laws(&XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: "Middle".into() }), &base).await;
    laws(&XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: "Middle".into(), new_name: "Renamed".into() }), &base).await;
    for (name, index) in [("First", 2), ("First", 1), ("Middle", 0), ("Middle", 2), ("Last", 0), ("Last", 1), ("Middle", 1)] {
        laws(&XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: name.into(), index }), &base).await;
    }
    laws(&remove_cell_at(&base, "First", 1, 1), &base).await;
    laws(&remove_cell_at(&base, "First", 2, 0), &base).await;
    laws(&set_cell_at(&base, "First", 1, 1, XlsxCellValue::Boolean(true)), &base).await;
    laws(&XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 1 }), &base).await;
    laws(&XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index: 1, value: "changed".into(), node: None }), &base).await;
    laws(&XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: "placed".into(), index: Some(1), node: None }), &base).await;
    laws(&XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&base, XlsxSheet { name: "Placed".into(), cells: vec![] }, Some(1)).expect("the gesture mints the sheet slot")), &base).await;
    let vacancy = cell_address::xlsx_cell_vacancy_address(&base, "First", 1, 5).expect("a vacancy after the last cell of row 1");
    laws(&XlsxMutation::InsertCell(insert_cell::InsertCell { address: vacancy, value: XlsxCellValue::Number(9.0), node: None }), &base).await;
    let between = cell_address::xlsx_cell_vacancy_address(&base, "Middle", 1, 3).expect("a vacancy in the middle sheet");
    laws(&XlsxMutation::InsertCell(insert_cell::InsertCell { address: between, value: XlsxCellValue::Number(9.0), node: None }), &base).await;
}

/// ⚖️ The reference renumbering of a removed shared string follows the diff and is undone by its inverse.
#[semio_framework_async_macros::async_test]
async fn removing_a_middle_shared_string_renumbers_the_references_behind_it() {
    let base = ordered_base();
    let mut after = base.clone();
    let remove = XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 1 });
    assert!(apply_xlsx_mutation(&mut after, &remove).messages().is_empty());
    assert_eq!(workbook(&after).shared_strings, vec!["zero".to_string(), "two".to_string()]);
    assert_eq!(workbook(&after).sheets[0].cells.last().map(|cell| cell.value.clone()), Some(XlsxCellValue::SharedString(1)));
    let referenced = XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 2 });
    assert!(!apply_xlsx_mutation(&mut base.clone(), &referenced).messages().is_empty(), "a referenced shared string cannot be removed");
}
//#endregion 🔖️InverseSumLaw

/// 🧮️ The ordered workbook with a styled cell (`s="3"`), a rich-text shared string (two runs) and a sheet entry that carries an extra attribute, so every verbatim carrier is exercised.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn rich_base() -> XlsxSnapshot {
    let mut base = ordered_base();
    let sheet_path = cell_address::xlsx_cell_address(&base, "First", 1, 1).expect("cell address").part_path;
    {
        let root = base.xml_part_mut(&sheet_path).and_then(|part| part.document.root.as_mut()).expect("worksheet root");
        let XmlNode::Element { children, .. } = root else { panic!("worksheet element") };
        let XmlNode::Element { children: rows, .. } = &mut children[0] else { panic!("sheetData") };
        let XmlNode::Element { children: cells, .. } = &mut rows[0] else { panic!("row") };
        let XmlNode::Element { attrs, .. } = &mut cells[1] else { panic!("cell") };
        attrs.insert(1, XmlAttr { name: "s".into(), value: "3".into() });
    }
    {
        let shared_path = shared_strings_path_of(&base);
        let root = base.xml_part_mut(&shared_path).and_then(|part| part.document.root.as_mut()).expect("shared strings root");
        let XmlNode::Element { children, .. } = root else { panic!("sst element") };
        let run = |text: &str| XmlNode::Element { name: "r".into(), attrs: vec![], children: vec![XmlNode::Element { name: "t".into(), attrs: vec![], children: vec![XmlNode::Text { text: text.into() }] }] };
        children[1] = XmlNode::Element { name: "si".into(), attrs: vec![], children: vec![run("o"), run("ne")] };
    }
    {
        let workbook = base.workbook_part_path().expect("workbook path");
        let root = base.xml_part_mut(&workbook).and_then(|part| part.document.root.as_mut()).expect("workbook root");
        let XmlNode::Element { children, .. } = root else { panic!("workbook element") };
        let XmlNode::Element { children: sheets, .. } = &mut children[0] else { panic!("sheets") };
        let XmlNode::Element { attrs, .. } = &mut sheets[1] else { panic!("sheet") };
        attrs.push(XmlAttr { name: "state".into(), value: "hidden".into() });
    }
    base.validate_authority().expect("rich fixture authority");
    base
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn shared_strings_path_of(base: &XlsxSnapshot) -> String {
    let workbook = base.workbook_part_path().expect("workbook path");
    let relationship = base.opc.relationships_for(&workbook).iter().find(|relationship| relationship.rel_type.ends_with("/sharedStrings")).expect("shared strings relationship");
    semio_s_artifact_stdio_zip::opc::resolve_relationship_target(&workbook, &relationship.target)
}

/// ⚖️ Cells, shared strings and sheets that rebuilding from their typed value would flatten return verbatim through their inverses.
#[semio_framework_async_macros::async_test]
async fn inverses_restore_what_the_typed_value_cannot_express() {
    let base = rich_base();
    let laws = protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law;
    laws(&remove_cell_at(&base, "First", 1, 1), &base).await;
    laws(&set_cell_at(&base, "First", 1, 1, XlsxCellValue::Boolean(true)), &base).await;
    laws(&XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 1 }), &base).await;
    laws(&XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index: 1, value: "flat".into(), node: None }), &base).await;
    laws(&XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: "Middle".into() }), &base).await;
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn local_name(node: &XmlNode) -> &str {
    match node {
        XmlNode::Element { name, .. } => name.rsplit(':').next().unwrap_or(name),
        _ => "",
    }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn attribute<'a>(node: &'a XmlNode, name: &str) -> Option<&'a str> {
    let XmlNode::Element { attrs, .. } = node else { return None };
    attrs.iter().find(|attr| attr.name == name || attr.name.ends_with(&format!(":{name}"))).map(|attr| attr.value.as_str())
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn children_of<'a>(node: &'a XmlNode, local: &str) -> Vec<&'a XmlNode> {
    let XmlNode::Element { children, .. } = node else { return Vec::new() };
    children.iter().filter(|child| local_name(child) == local).collect()
}

/// 🔎️ What a reader sees of the workbook part: the sheets in order, the sheet the view opens on, each scoped defined name under the sheet it is scoped to, the global names, and each sheet's `(sheetId, r:id)`.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn workbook_facts(snapshot: &XlsxSnapshot) -> (serde_json::Value, std::collections::BTreeMap<String, (String, String)>) {
    let root = snapshot.xml_part("xl/workbook.xml").and_then(|part| part.document.root.as_ref()).expect("the workbook part has a root");
    let entries: Vec<&XmlNode> = children_of(root, "sheets").into_iter().flat_map(|sheets| children_of(sheets, "sheet")).collect();
    let titles: Vec<String> = entries.iter().map(|entry| attribute(entry, "name").unwrap().to_string()).collect();
    let tab = |attribute_name: &str| children_of(root, "bookViews").into_iter().flat_map(|views| children_of(views, "workbookView")).find_map(|view| attribute(view, attribute_name).map(|value| value.parse::<usize>().unwrap())).unwrap_or(0);
    let (mut scoped, mut global) = (std::collections::BTreeMap::<String, Vec<String>>::new(), Vec::<String>::new());
    for name in children_of(root, "definedNames").into_iter().flat_map(|names| children_of(names, "definedName")) {
        let defined = attribute(name, "name").unwrap().to_string();
        match attribute(name, "localSheetId") {
            Some(id) => scoped.entry(titles[id.parse::<usize>().unwrap()].clone()).or_default().push(defined),
            None => global.push(defined),
        }
    }
    scoped.values_mut().for_each(|names| names.sort());
    global.sort();
    let identity = entries.iter().map(|entry| (attribute(entry, "name").unwrap().to_string(), (attribute(entry, "sheetId").unwrap().to_string(), attribute(entry, "id").unwrap().to_string()))).collect();
    (serde_json::json!({"sheets": titles, "active": titles[tab("activeTab")], "scoped": scoped, "global": global}), identity)
}

/// ↕️ openpyxl wrote each workbook, moved a sheet with its own `move_sheet` and read the saved result back (fixture `↕️sheet-reorder`): the reducer must leave the same sheet order, the same scope for every
/// defined name, the same active sheet and the same sheet identities, survive the save, and undo to the original.
#[test]
fn moving_a_sheet_matches_the_openpyxl_oracle_through_save_and_undo() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    let package = |case: &str| -> &'static [u8] {
        match case {
            "first-to-last" => include_bytes!("../../../../🧪️tests/🧫️fixtures/↕️sheet-reorder/first-to-last/⬅️before.xlsx").as_slice(),
            "last-to-first" => include_bytes!("../../../../🧪️tests/🧫️fixtures/↕️sheet-reorder/last-to-first/⬅️before.xlsx").as_slice(),
            "middle-to-first-active-follows-its-sheet" => include_bytes!("../../../../🧪️tests/🧫️fixtures/↕️sheet-reorder/middle-to-first-active-follows-its-sheet/⬅️before.xlsx").as_slice(),
            "adjacent-swap-active-stays-on-its-sheet" => include_bytes!("../../../../🧪️tests/🧫️fixtures/↕️sheet-reorder/adjacent-swap-active-stays-on-its-sheet/⬅️before.xlsx").as_slice(),
            "same-position-is-a-no-op" => include_bytes!("../../../../🧪️tests/🧫️fixtures/↕️sheet-reorder/same-position-is-a-no-op/⬅️before.xlsx").as_slice(),
            other => panic!("no committed package for {other}"),
        }
    };
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/↕️sheet-reorder/🔣️.json")).unwrap();
    assert_eq!(fixture["cases"].as_array().unwrap().len(), 5);
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let base = decode_xlsx(package(id)).unwrap();
        let (before, identity) = workbook_facts(&base);
        let expected_before = &case["before"];
        assert_eq!((&before["sheets"], &before["scoped"], &before["global"], &before["active"]), (&expected_before["sheets"], &expected_before["scoped"], &expected_before["global"], &expected_before["active"]), "{id}: the reader sees the oracle's before");
        let moved = XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: case["move"]["name"].as_str().unwrap().into(), index: case["move"]["index"].as_u64().unwrap() as usize });
        let mut after = base.clone();
        assert!(apply_xlsx_mutation(&mut after, &moved).messages().is_empty(), "{id}: the move applies");
        let (facts, moved_identity) = workbook_facts(&after);
        assert_eq!(identity, moved_identity, "{id}: every sheet keeps its sheetId and relationship");
        let expected = &case["expected"];
        for key in ["sheets", "scoped", "global", "active"] {
            assert_eq!(facts[key], expected[key], "{id}: {key} after the move");
        }
        let saved = encode_xlsx(&after).unwrap();
        if let Ok(directory) = std::env::var("SEMIO_XLSX_MOVE_SAVE_DIR") {
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(std::path::Path::new(&directory).join(format!("{id}.xlsx")), &saved).unwrap();
        }
        let reopened = decode_xlsx(&saved).unwrap();
        assert_eq!(workbook_facts(&reopened).0, facts, "{id}: the saved workbook reads back the same");
        assert_eq!(reopened.project_workbook().unwrap().sheets.iter().map(|sheet| (sheet.name.clone(), sheet.cells.len())).collect::<Vec<_>>(), expected["sheets"].as_array().unwrap().iter().map(|name| (name.as_str().unwrap().to_string(), 1)).collect::<Vec<_>>(), "{id}: each sheet keeps its cell");
        for inverse in ::semio_os_kernel::ColdMutation::inverse(&moved, &base).expect("a move has an inverse") {
            assert!(apply_xlsx_mutation(&mut after, &inverse).messages().is_empty());
        }
        assert_eq!(after, base, "{id}: undo restores the workbook verbatim");
    }
}

#[test]
fn inline_text_preserves_whitespace_in_each_conformance_class() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/inline-text/cases.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let strict = case["strict"].as_bool().unwrap();
        let namespace = if strict { "http://purl.oclc.org/ooxml/spreadsheetml/main" } else { "http://schemas.openxmlformats.org/spreadsheetml/2006/main" };
        let value = case["text"].as_str().unwrap();
        let sheet = XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString(value.into()) }] };
        let document = construction::worksheet_to_xml_with_namespace(&sheet, namespace);
        let root = document.root.as_ref().unwrap();
        let text = children_of(children_of(children_of(children_of(root, "sheetData")[0], "row")[0], "c")[0], "is")[0];
        assert_eq!(attribute(children_of(text, "t")[0], "space"), case["space"].as_str(), "{} constructed cell", case["id"]);
        let constructed = construction::stamp_workbook_namespaces(construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![sheet], shared_strings: vec![value.into()] }), strict);
        let root = constructed.xml_part("xl/sharedStrings.xml").unwrap().document.root.as_ref().unwrap();
        assert_eq!(attribute(children_of(children_of(root, "si")[0], "t")[0], "space"), case["space"].as_str(), "{} constructed shared string", case["id"]);
        let constructed = decode_xlsx(&encode_xlsx(&constructed).unwrap()).unwrap();
        assert_eq!(workbook(&constructed).sheets[0].cells[0].value, XlsxCellValue::InlineString(value.into()));
        assert_eq!(workbook(&constructed).shared_strings[0], value);
        let base = construction::stamp_workbook_namespaces(fixture(), strict);
        let value = case["text"].as_str().unwrap();
        let mut after = base.clone();
        assert!(apply_xlsx_mutation(&mut after, &set_cell_at(&base, "Sheet1", 1, 0, XlsxCellValue::InlineString(value.into()))).messages().is_empty());
        let path = address(&after, "Sheet1", 1, 0).part_path;
        let root = after.xml_part(&path).unwrap().document.root.as_ref().unwrap();
        let text = children_of(children_of(children_of(children_of(root, "sheetData")[0], "row")[0], "c")[0], "is")[0];
        let text = children_of(text, "t")[0];
        assert_eq!(attribute(text, "space"), case["space"].as_str(), "{}", case["id"]);
        let saved = decode_xlsx(&encode_xlsx(&after).unwrap()).unwrap();
        assert_eq!(workbook(&saved).sheets[0].cells.iter().find(|cell| cell.row == 1 && cell.col == 0).unwrap().value, XlsxCellValue::InlineString(value.into()), "{}", case["id"]);
        let insert = XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: value.into(), index: None, node: None });
        assert!(apply_xlsx_mutation(&mut after, &insert).messages().is_empty());
        let root = after.xml_part("xl/sharedStrings.xml").unwrap().document.root.as_ref().unwrap();
        let entries = children_of(root, "si");
        let text = children_of(entries.last().unwrap(), "t")[0];
        assert_eq!(attribute(text, "space"), case["space"].as_str(), "{} shared string", case["id"]);
        let saved = decode_xlsx(&encode_xlsx(&after).unwrap()).unwrap();
        assert_eq!(workbook(&saved).shared_strings.last().unwrap(), value, "{} shared string", case["id"]);
    }
}

#[test]
fn cell_mutations_encode_escaped_text_in_each_conformance_class() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    let fixture_cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/escaped-cell-text/cases.json")).unwrap();
    let cases = fixture_cases["cases"].as_array().unwrap();
    let inline = cases.iter().find(|case| case["storage"] == "inline").unwrap();
    let shared = cases.iter().find(|case| case["storage"] == "shared").unwrap();
    let inline_value = XlsxCellValue::InlineString(inline["value"].as_str().unwrap().into());
    let shared_value = shared["value"].as_str().unwrap();
    let pool_path = "xl/sharedStrings.xml";
    for profile in fixture_cases["profiles"].as_array().unwrap() {
        let base = construction::stamp_workbook_namespaces(fixture(), profile == "strict");
        let mut after = base.clone();
        let sheet = address(&base, "Sheet1", 1, 0).part_path;
        let set_cell = set_cell_at(&base, "Sheet1", 1, 0, inline_value.clone());
        assert!(apply_xlsx_mutation(&mut after, &set_cell).messages().is_empty());
        assert!(after.part_text(&sheet).unwrap().contains(inline["xml"].as_str().unwrap()));
        let cdata = XmlNode::Element {
            name: "si".into(),
            attrs: Vec::new(),
            children: vec![XmlNode::Element { name: "t".into(), attrs: Vec::new(), children: vec![XmlNode::CData { text: "hello".into() }] }],
        };
        let raw = XlsxMutation::SetSharedString(set_shared_string::SetSharedString { value: "hello".into(), index: 0, node: Some(cdata) });
        assert!(apply_xlsx_mutation(&mut after, &raw).messages().is_empty());
        let set = XlsxMutation::SetSharedString(set_shared_string::SetSharedString { value: shared_value.into(), index: 0, node: None });
        let insert = XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: shared_value.into(), index: None, node: None });
        assert!(apply_xlsx_mutation(&mut after, &set).messages().is_empty());
        assert!(apply_xlsx_mutation(&mut after, &insert).messages().is_empty());
        let pool = after.xml_part(pool_path).unwrap().document.root.as_ref().unwrap();
        for entry in children_of(pool, "si") {
            assert_eq!(attribute(children_of(entry, "t")[0], "space"), None);
        }
        assert_eq!(after.part_text(pool_path).unwrap().matches(shared["xml"].as_str().unwrap()).count(), 2);
        assert!(after.part_text(pool_path).unwrap().contains(&format!("<![CDATA[{}]]>", shared["xml"].as_str().unwrap())));
        let saved = decode_xlsx(&encode_xlsx(&after).unwrap()).unwrap();
        let projected = workbook(&saved);
        assert_eq!(projected.sheets[0].cells.iter().find(|cell| cell.row == 1 && cell.col == 0).unwrap().value, inline_value);
        assert_eq!(projected.shared_strings, [shared_value, shared_value]);
        let before_delimiter = after.clone();
        let delimiter = shared["editWithCdataEnd"].as_str().unwrap();
        let edit = XlsxMutation::SetSharedString(set_shared_string::SetSharedString { value: delimiter.into(), index: 0, node: None });
        assert!(apply_xlsx_mutation(&mut after, &edit).messages().is_empty());
        let edited = decode_xlsx(&encode_xlsx(&after).unwrap()).unwrap();
        assert_eq!(workbook(&edited).shared_strings, [delimiter, shared_value]);
        for inverse in ColdMutation::inverse(&edit, &before_delimiter).unwrap() {
            assert!(apply_xlsx_mutation(&mut after, &inverse).messages().is_empty());
        }
        assert_eq!(after, before_delimiter);
    }
}

#[test]
fn workbook_name_constraints_hold_at_the_mutation_boundary() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("worksheet-names.json")).unwrap();
    for case in fixture {
        let label = case["case"].as_str().unwrap();
        let name = case["name"].as_str().unwrap();
        let original = case["rename"].as_str().unwrap();
        let sheets: Vec<_> = case["sheets"].as_array().unwrap().iter().map(|name| XlsxSheet { name: name.as_str().unwrap().into(), cells: Vec::new() }).collect();
        let base = construction::build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
        let result = case["result"].as_str().unwrap();
        let rename = XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: original.into(), new_name: name.into() });
        let outcome = semio_os_kernel::ColdMutation::diff(&rename, &base).admit();
        let insert = insert_sheet::InsertSheet::minted(&base, XlsxSheet { name: name.into(), cells: Vec::new() }, None);
        let insert_result = case["insertResult"].as_str().unwrap_or(result);
        assert_eq!(insert.is_ok(), insert_result == "applied", "{label} insert");
        let insert = insert.ok().map(XlsxMutation::InsertSheet);
        if let Some(insert) = &insert {
            assert!(matches!(semio_os_kernel::ColdMutation::diff(insert, &base).admit(), protocol::MutationAdmission::Admitted(_)), "{label}");
        }
        let protocol::MutationAdmission::Admitted(outcome) = outcome else {
            assert_ne!(result, "applied", "{label} rename");
            continue;
        };
        assert_eq!(result, "applied", "{label} rename");
        let mut after = protocol::apply_diff_cold(outcome.diff(), &base).unwrap();
        if let Some(insert) = &insert {
            assert!(!matches!(semio_os_kernel::ColdMutation::diff(insert, &after).admit(), protocol::MutationAdmission::Admitted(_)), "{label} stale insert");
        }
        let names = project_worksheet_index(&after).unwrap();
        assert_eq!(names.iter().filter(|(_, title)| title == name).count(), 1, "{label}");
        for inverse in ColdMutation::inverse(&rename, &base).unwrap() {
            let protocol::MutationAdmission::Admitted(inverse) = semio_os_kernel::ColdMutation::diff(&inverse, &after).admit() else { panic!("{label} inverse") };
            after = protocol::apply_diff_cold(inverse.diff(), &after).unwrap();
        }
        assert_eq!(after, base, "{label} undo");
    }
}

#[test]
fn worksheet_part_ordinal_reads_only_paid_package_path_bytes() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🗣️vocabulary/worksheet-part-ordinal.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let prefix = case["prefix"].as_str().unwrap().as_bytes();
        let path = case["path"].as_str().unwrap().as_bytes();
        let expected = case["ordinal"].as_u64().map_or(WorksheetPartOrdinalStatus::Other, |ordinal| WorksheetPartOrdinalStatus::Occupied(ordinal as usize));
        for maximum in [1, 2, 7, usize::MAX] {
            let mut cursor = WorksheetPartOrdinalCursor::default();
            assert_eq!(cursor.advance(prefix, path, 0), (0, WorksheetPartOrdinalStatus::Pending));
            let mut total = 0;
            let terminal = (0..256).find_map(|_| {
                let (work, status) = cursor.advance(prefix, path, maximum);
                assert!(work <= maximum);
                total += work;
                (status != WorksheetPartOrdinalStatus::Pending).then_some(status)
            }).unwrap();
            assert!(total <= path.len());
            assert_eq!(terminal, expected);
            assert_eq!(cursor.advance(prefix, path, 0), (0, terminal));
        }
    }
}

#[test]
fn worksheet_relationship_identity_preserves_exact_id_and_dialect_rules() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
        R_NS, R_NS_STRICT, SML_NS, SML_NS_STRICT, WorksheetRelationshipAllocator, WorksheetRelationshipChoice, WorksheetRelationshipDialect,
    };
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🗣️vocabulary/worksheet-relationship-slot.json")).unwrap();
    let relation_type = |name| match name {
        "transitionalWorksheet" => format!("{R_NS}/worksheet"),
        "strictWorksheet" => format!("{R_NS_STRICT}/worksheet"),
        "customWorksheet" => "urn:custom/worksheet".into(),
        "strictLikeWorksheet" => format!("{R_NS_STRICT}-alternate/worksheet"),
        _ => format!("urn:other/{name}"),
    };
    let dialect = |name| WorksheetRelationshipDialect::from_workbook(if name == "strict" { SML_NS_STRICT } else { SML_NS });
    for case in cases.as_array().unwrap() {
        let edges: Vec<_> = if let Some(count) = case["dense"].as_u64() {
            (1..=count).map(|id| (format!("rId{id}"), relation_type("transitionalWorksheet"))).collect()
        } else {
            case["edges"].as_array().unwrap().iter().map(|edge| (edge[0].as_str().unwrap().to_string(), relation_type(edge[1].as_str().unwrap()))).collect()
        };
        let edge = |index: usize| edges.get(index).map(|(id, kind)| (id.as_str(), kind.as_str()));
        let fallback = dialect(case["fallback"].as_str().unwrap());
        let expected = WorksheetRelationshipChoice { ordinal: case["ordinal"].as_u64().unwrap() as usize, dialect: dialect(case["dialect"].as_str().unwrap()) };
        for grant in [1, 2, 7, 64, usize::MAX] {
            let mut cursor = WorksheetRelationshipAllocator::default();
            let mut words = vec![u64::MAX; WorksheetRelationshipAllocator::required_words(edges.len()).unwrap()];
            assert!(cursor.advance(edges.len(), edge, fallback, &mut [], 1).is_err());
            assert_eq!(cursor.advance(edges.len(), edge, fallback, &mut words, 0), Ok((0, None)));
            let result = (0..4096).find_map(|_| {
                let (used, result) = cursor.advance(edges.len(), edge, fallback, &mut words, grant).unwrap();
                assert!(used <= grant);
                result
            }).unwrap();
            assert_eq!(result, expected);
            assert_eq!(cursor.advance(edges.len(), edge, fallback, &mut words, 0), Ok((0, Some(expected))));
        }
    }
}

#[test]
fn workbook_relationship_owner_selection_is_bounded_and_exact() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::WorkbookRelationshipOwnerCursor;
    use semio_s_artifact_stdio_zip::opc::OpcPackage;
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../💡️inferences/🧭️cell-address/relationship-owner-selection.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut package = OpcPackage::default();
        for path in case["owners"].as_array().unwrap() {
            package.add_relationship(path.as_str().unwrap(), "check", "urn:semio:test", "destination");
        }
        let owner = case["owner"].as_str().unwrap().as_bytes();
        let expected = case["index"].as_u64().map(|index| index as usize);
        for grant in [1, 2, 7, 64, usize::MAX] {
            let mut cursor = WorkbookRelationshipOwnerCursor::default();
            assert_eq!(cursor.advance(&package, owner, 0), (0, false));
            assert!((0..256).any(|_| {
                let (used, complete) = cursor.advance(&package, owner, grant);
                assert!(used <= grant);
                complete
            }));
            assert_eq!(cursor.index(), expected);
            assert_eq!(cursor.advance(&package, owner, 0), (0, true));
        }
    }
}

#[test]
fn worksheet_part_collision_checks_are_bounded_and_ascii_case_insensitive() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::WorksheetPartCollisionCursor;
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🗣️vocabulary/worksheet-part-collision.json")).unwrap();
    for case in cases {
        let path = case["part"].as_str().unwrap();
        let names = case["names"].as_array().unwrap();
        let name = |index: usize| names.get(index).and_then(|value| value.as_str());
        for grant in [1, 2, 7, 64] {
            let mut cursor = WorksheetPartCollisionCursor::default();
            assert_eq!(cursor.advance(path, names.len(), name, 0), Ok((0, None)));
            let actual = (0..4096).find_map(|_| {
                let (used, occupied) = cursor.advance(path, names.len(), name, grant).unwrap();
                assert!(used <= grant);
                occupied
            }).expect("package collision did not settle");
            assert_eq!(actual, case["occupied"].as_bool().unwrap(), "{case}");
            assert_eq!(cursor.advance(path, names.len(), name, 0), Ok((0, Some(actual))));
        }
    }
}

#[test]
fn worksheet_part_names_are_collected_and_allocated_in_paid_turns() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::WorksheetPartNameAllocator;
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🗣️vocabulary/worksheet-part-selection.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let workbook = case["workbook"].as_str().unwrap().as_bytes();
        let names: Vec<_> = if let Some(count) = case["dense"].as_u64() {
            (1..=count).map(|ordinal| format!("xl/worksheets/sheet{ordinal}.xml")).collect()
        } else {
            ["xml", "opaque", "overrides"].into_iter().flat_map(|group| case[group].as_array().unwrap()).map(|value| value.as_str().unwrap().to_string()).collect()
        };
        let expected = case["expect"].as_u64().unwrap() as usize;
        let part = |index: usize| names.get(index).map(String::as_str);
        for maximum in [1, 2, 7, 64, usize::MAX] {
            let mut cursor = WorksheetPartNameAllocator::default();
            let mut words = vec![u64::MAX; WorksheetPartNameAllocator::required_words(names.len()).unwrap()];
            assert!(cursor.advance(workbook, names.len(), part, &mut [], 1).is_err());
            assert_eq!(cursor.advance(workbook, names.len(), part, &mut words, 0), Ok((0, None)));
            let actual = (0..4096).find_map(|_| {
                let (work, ordinal) = cursor.advance(workbook, names.len(), part, &mut words, maximum).unwrap();
                assert!(work <= maximum);
                ordinal
            }).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(cursor.advance(workbook, names.len(), part, &mut words, 0), Ok((0, Some(expected))));
        }
    }
}

#[test]
fn sheet_slot_mint_skips_occupied_opaque_package_parts() {
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../🧭️canonical-edit/sheet-slot-cases.json")).unwrap();
    let case = fixture.iter().find(|case| case["name"] == "opaque part blocks the next worksheet path").unwrap();
    let mut before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let reserved = case["opc"][0].as_str().unwrap();
    before.opc.set_part(reserved, "application/octet-stream", vec![42]);
    let insert = insert_sheet::InsertSheet::minted(&before, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap();
    let slot = insert.slot.as_ref().unwrap();
    let identity = case["expected"][0].as_u64().unwrap().to_string();
    let XmlNode::Element { attrs, .. } = &slot.entry else { panic!("worksheet element") };
    assert!(attrs.iter().any(|attr| attr.name == "sheetId" && attr.value == identity));
    assert_eq!(slot.part_path, case["expected"][1].as_str().unwrap());
    assert_eq!(slot.relationship.target, case["expected"][2].as_str().unwrap());
    let insert = XlsxMutation::InsertSheet(insert);
    let protocol::MutationAdmission::Admitted(outcome) = semio_os_kernel::ColdMutation::diff(&insert, &before).admit() else { panic!("worksheet slot was refused") };
    let after = protocol::apply_diff_cold(outcome.diff(), &before).unwrap();
    assert_eq!(after.opc.part_bytes(reserved), Some(&[42][..]));
    assert!(after.xml_part(case["expected"][1].as_str().unwrap()).is_some());

    let mut stale = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let planned = insert_sheet::InsertSheet::minted(&stale, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap();
    let equivalent_part = planned.slot.as_ref().unwrap().part_path.to_ascii_uppercase();
    stale.opc.set_part(&equivalent_part, "application/octet-stream", vec![42]);
    let mutation = XlsxMutation::InsertSheet(planned);
    assert!(!matches!(semio_os_kernel::ColdMutation::diff(&mutation, &stale).admit(), protocol::MutationAdmission::Admitted(_)));
    let revised = insert_sheet::InsertSheet::minted(&stale, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap();
    assert!(!revised.slot.unwrap().part_path.eq_ignore_ascii_case(&equivalent_part));
}

#[test]
fn workbook_sheet_id_stream_honors_lexical_work_grants() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorkbookSheetIdAllocator, WorkbookSheetIdCursor, WorkbookSheetIdStep, WorkbookSheetsCursor};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../💡️inferences/🧭️cell-address/worksheet-id-stream.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let root = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap().root.unwrap();
        let XmlNode::Element { children, .. } = &root else { panic!("workbook element") };
        let mut discover = WorkbookSheetsCursor::default();
        assert!(discover.advance(&root, usize::MAX).unwrap().1);
        let sheets = &children[discover.child_index().unwrap()];
        let namespace = case["namespace"].as_str().unwrap();
        let expected = case["expected"].as_array().unwrap().iter().map(serde_json::Value::as_u64).collect::<Vec<_>>();
        for grant in [1, 2, 7, 64, usize::MAX] {
            let mut cursor = WorkbookSheetIdCursor::default();
            let mut found = Vec::new();
            assert_eq!(cursor.advance(&root, sheets, namespace, 0), Ok((0, WorkbookSheetIdStep::Pending)));
            let finished = (0..32768).find_map(|_| match cursor.advance(&root, sheets, namespace, grant) {
                Ok((spent, status)) => {
                    assert!(spent <= grant);
                    match status {
                        WorkbookSheetIdStep::Pending => None,
                        WorkbookSheetIdStep::Id { ordinal, id } => { assert_eq!(ordinal, found.len()); found.push(id); None },
                        WorkbookSheetIdStep::Complete => Some(None),
                    }
                }
                Err(error) => Some(Some(error)),
            }).expect("sheet IDs finish within the test budget");
            assert_eq!(found, expected, "{}", case["name"]);
            assert_eq!(finished, case["error"].as_str());
            let free = case["free"].as_u64().map(|value| value as u32);
            let mut allocator = WorkbookSheetIdAllocator::default();
            let mut words = vec![u64::MAX; WorkbookSheetIdAllocator::required_words(sheets).unwrap()];
            assert!(allocator.advance(&root, sheets, namespace, &mut [], 1).is_err());
            assert_eq!(allocator.advance(&root, sheets, namespace, &mut words, 0), Ok((0, None)));
            let result = (0..32768).find_map(|_| match allocator.advance(&root, sheets, namespace, &mut words, grant) {
                Ok((spent, id)) => {
                    assert!(spent <= grant);
                    id.map(Ok)
                }
                Err(error) => Some(Err(error)),
            }).expect("sheet ID allocation finishes within the test budget");
            assert_eq!(result, free.ok_or_else(|| case["error"].as_str().unwrap()));
            if let Some(id) = free {
                assert_eq!(allocator.advance(&root, sheets, namespace, &mut words, 0), Ok((0, Some(id))));
            }
        }
    }
}

#[test]
fn workbook_sheet_name_cursor_yields_borrowed_names_under_small_grants() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorkbookSheetNameCursor, WorkbookSheetNameStep, WorkbookSheetsCursor};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../💡️inferences/🧭️cell-address/worksheet-names-stream.json")).unwrap();
    for case in cases {
        let doc = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap();
        let root = doc.root.as_ref().unwrap();
        let XmlNode::Element { children, .. } = root else { panic!("workbook element") };
        let namespace = case["namespace"].as_str().unwrap();
        let mut discover = WorkbookSheetsCursor::default();
        for _ in 0..2048 {
            let (work, complete) = discover.advance(root, 1).unwrap();
            assert!(work <= 1);
            if complete { break; }
        }
        let sheets = &children[discover.child_index().unwrap()];
        let expected: Vec<_> = case["expected"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        for maximum in [1, 2, 7, 64] {
            let mut cursor = WorkbookSheetNameCursor::default();
            assert_eq!(cursor.advance(root, sheets, namespace, 0), Ok((0, WorkbookSheetNameStep::Pending)));
            let mut actual = Vec::new();
            let end = (0..4096).find_map(|_| match cursor.advance(root, sheets, namespace, maximum) {
                Ok((work, step)) => {
                    assert!(work <= maximum);
                    match step {
                        WorkbookSheetNameStep::Name { name, ordinal } => {
                            assert!(work != 0);
                            assert_eq!(ordinal, actual.len());
                            assert_eq!(cursor.current(sheets), Some((name, ordinal)));
                            assert_eq!(cursor.advance(root, sheets, namespace, 0), Ok((0, step)));
                            assert!(cursor.consume());
                            assert!(!cursor.consume());
                            actual.push(name);
                            None
                        }
                        WorkbookSheetNameStep::Pending => None,
                        WorkbookSheetNameStep::Complete => Some(Ok(())),
                    }
                }
                Err(error) => Some(Err(error)),
            }).expect("cursor terminates");
            assert_eq!(actual, expected, "{}", case["name"]);
            assert_eq!(end.err(), case["error"].as_str());
        }
    }
}

#[test]
fn workbook_sheet_discovery_stops_at_the_exact_sheet_list() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{
        WorkbookSheetNameCursor, WorkbookSheetNameStep, worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityStatus},
    };
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../💡️inferences/🧭️cell-address/🧭️worksheet-identity/sheet-list-source.json")).unwrap();
    for case in cases {
        let mut snapshot = construction::build_minimal_xlsx(XlsxWorkbook {
            sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
            ..Default::default()
        });
        let path = snapshot.workbook_part_path().unwrap();
        snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap();
        for maximum in [1, 7, 64] {
            let mut cursor = WorksheetIdentityCursor::default();
            let mut bytes = Vec::new();
            assert!(cursor.workbook_sheets_source(&snapshot).is_err());
            let end = (0..4096).find_map(|_| match cursor.advance_workbook_sheets(&snapshot, &mut bytes, maximum) {
                Ok((work, status)) => {
                    assert!(work <= maximum);
                    match status {
                        WorksheetIdentityStatus::NeedWorkbookBytes(capacity) => bytes.resize(capacity, 0),
                        WorksheetIdentityStatus::Progress | WorksheetIdentityStatus::NeedBudget(_) => {},
                        WorksheetIdentityStatus::Complete => return Some(Ok(())),
                        other => panic!("unexpected workbook sheet-list operation {other:?}"),
                    }
                    None
                }
                Err(error) => Some(Err(error)),
            }).expect("discovery terminates");
            assert_eq!(end.err(), case["error"].as_str(), "{}", case["name"]);
            if end.is_err() { continue; }
            let (root, sheets, namespace) = cursor.workbook_sheets_source(&snapshot).unwrap();
            assert_eq!(namespace, case["namespace"].as_str().unwrap());
            let mut names = WorkbookSheetNameCursor::default();
            let mut actual = Vec::new();
            loop {
                match names.advance(root, sheets, namespace, maximum).unwrap().1 {
                    WorkbookSheetNameStep::Pending => {},
                    WorkbookSheetNameStep::Name { name, .. } => {
                        actual.push(name);
                        assert!(names.consume());
                    }
                    WorkbookSheetNameStep::Complete => break,
                }
            }
            let expected: Vec<_> = case["names"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
            assert_eq!(actual, expected, "{}", case["name"]);
        }
    }
}

#[test]
fn worksheet_slot_reads_numeric_sheet_ids_with_bounded_work() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::sheet_id::{SheetIdCursor, SheetIdStatus, parse_sheet_id};
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🗣️vocabulary/sheet-id-cases.json")).unwrap();
    for case in cases {
        let lexeme = case["lexeme"].as_str().unwrap();
        let expected = case["id"].as_str().map(|value| value.parse::<u64>().unwrap());
        assert_eq!(parse_sheet_id(lexeme).ok(), expected);
        for budget in [1, 2, 7, 64] {
            let mut cursor = SheetIdCursor::default();
            let (work, state) = cursor.advance(lexeme, 0);
            assert_eq!(work, 0);
            assert_eq!(state, SheetIdStatus::Pending);
            let final_status = (0..4096).find_map(|_| {
                let (work, state) = cursor.advance(lexeme, budget);
                assert!(work <= budget);
                (state != SheetIdStatus::Pending).then_some(state)
            }).expect("sheet ID reaches a decision");
            assert_eq!(final_status, expected.map_or(SheetIdStatus::Invalid, SheetIdStatus::Value), "{lexeme:?}");
            assert_eq!(cursor.advance(lexeme, budget), (0, final_status));
        }
    }
}

#[test]
fn worksheet_insertion_metadata_touches_only_rebased_attributes() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{SML_NS, sheet_metadata::insertion_metadata_diff};
    use semio_s_artifact_stdio_xml::schema::diff::{XmlDiff, XmlNodeDiff};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🗣️vocabulary/📑️sheet-metadata/insertion-cases.json")).unwrap();
    for case in cases {
        let doc = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap();
        let change = insertion_metadata_diff(
            doc.root.as_ref().unwrap(),
            &[],
            SML_NS,
            case["position"].as_u64().unwrap() as usize,
            case["count"].as_u64().unwrap() as usize,
        );
        if let Some(error) = case["error"].as_str() {
            assert_eq!(change.unwrap_err(), error, "{}", case["name"]);
            continue;
        }
        let expected = xml_document_from_text(case["expected"].as_str().unwrap()).unwrap();
        let changed = case["changed"].as_u64().unwrap() as usize;
        let change = change.unwrap();
        if changed == 0 {
            assert!(change.is_none(), "{}", case["name"]);
            assert_eq!(doc, expected);
            continue;
        }
        let Some(XmlNodeDiff::Element(root)) = change.as_ref() else { panic!("metadata diff must preserve the element") };
        let delta = root.children.as_ref().unwrap();
        assert_eq!(delta.modified.len(), changed);
        assert!(delta.added.is_empty() && delta.removed.is_empty());
        assert!(delta.modified.iter().all(|edit| matches!(&edit.diff, XmlNodeDiff::Element(partial) if partial.attributes.is_some() && partial.children.is_none())));
        use semio_s_artifact_stdio_xml::schema::snapshot::XmlSnapshot;
        let source = XmlSnapshot { doc, ..Default::default() };
        let actual = protocol::apply_diff_cold(&XmlDiff { root: change, ..Default::default() }, &source).unwrap();
        assert_eq!(actual.doc, expected, "{}", case["name"]);
    }
}

#[test]
fn worksheet_removal_keeps_its_exact_inverse_for_a_populated_sheet() {
    let case: serde_json::Value = serde_json::from_str(include_str!("worksheet-removal-roundtrip.json")).unwrap();
    let names = case["sheets"].as_array().unwrap();
    let removed = case["removed"].as_str().unwrap();
    let row_count = case["temporaryRows"].as_u64().unwrap() as u32;
    let number = XlsxCellValue::Number(case["sourceCell"].as_f64().unwrap());
    let formula = XlsxCellValue::Formula {
        expr: case["formula"].as_str().unwrap().into(),
        cached: Some(Box::new(XlsxCellValue::Number(case["result"].as_f64().unwrap()))),
    };
    let sheets = names.iter().enumerate().map(|(index, name)| {
        let name = name.as_str().unwrap();
        let cells = match index {
            0 => vec![XlsxCell { row: 1, col: 0, value: number.clone() }],
            1 => (1..=row_count).map(|row| XlsxCell { row, col: 0, value: XlsxCellValue::Number(f64::from(row)) }).collect(),
            _ => vec![XlsxCell { row: 1, col: 0, value: formula.clone() }],
        };
        XlsxSheet { name: name.into(), cells }
    }).collect();
    let before = construction::build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
    let mutation = XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: removed.into() });
    let protocol::MutationAdmission::Admitted(outcome) = semio_os_kernel::ColdMutation::diff(&mutation, &before).admit() else { panic!("worksheet removal refused") };
    let mut after = protocol::apply_diff_cold(outcome.diff(), &before).unwrap();
    let surviving = after.project_workbook().unwrap().sheets;
    let names: Vec<_> = surviving.iter().map(|sheet| sheet.name.as_str()).collect();
    let expected: Vec<_> = case["surviving"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
    assert_eq!(names, expected);
    assert_eq!(surviving.last().unwrap().cells[0].value, formula);
    for inverse in ColdMutation::inverse(&mutation, &before).unwrap() {
        let protocol::MutationAdmission::Admitted(outcome) = semio_os_kernel::ColdMutation::diff(&inverse, &after).admit() else { panic!("worksheet removal inverse refused") };
        after = protocol::apply_diff_cold(outcome.diff(), &after).unwrap();
    }
    assert_eq!(after, before);
}

#[test]
fn worksheet_and_scalar_edits_preserve_formula_cache_lifecycle() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::{apply_checked, xlsx_with_recalculated_caches};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("worksheet-cache-preview.json")).unwrap();
    let base = &fixture["base"];
    let sheet = base["sheet"].as_str().unwrap();
    let formula = XlsxCellValue::Formula {
        expr: base["formula"].as_str().unwrap().into(),
        cached: Some(Box::new(XlsxCellValue::Number(base["cached"].as_f64().unwrap()))),
    };
    let snapshot = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![
            XlsxSheet { name: sheet.into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(base["source"].as_f64().unwrap()) }] },
            XlsxSheet { name: "Results".into(), cells: vec![XlsxCell { row: 1, col: 0, value: formula }] },
        ],
        ..Default::default()
    });
    for case in fixture["cases"].as_array().unwrap() {
        let mutations = match case["kind"].as_str().unwrap() {
            "append" => vec![XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&snapshot, XlsxSheet { name: case["name"].as_str().unwrap().into(), cells: Vec::new() }, None).unwrap())],
            "rename" => vec![XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: sheet.into(), new_name: case["name"].as_str().unwrap().into() })],
            "remove" => vec![XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: sheet.into() })],
            "cell" => {
                let edit = set_cell_at(&snapshot, sheet, 1, 0, XlsxCellValue::Number(case["source"].as_f64().unwrap()));
                xlsx_with_recalculated_caches(&snapshot, vec![edit])
            }
            "none" => {
                let edits = xlsx_with_recalculated_caches(&snapshot, Vec::new());
                assert!(edits.is_empty());
                edits
            }
            kind => panic!("unexpected cache fixture edit {kind}"),
        };
        let mut after = snapshot.clone();
        let mut undo = Vec::new();
        for change in &mutations {
            undo.push(ColdMutation::inverse(change, &after).unwrap());
            assert!(apply_checked(&mut after, change).is_some(), "{}", case["id"]);
        }
        let workbook = after.project_workbook().unwrap();
        let observed: Vec<_> = workbook.sheets.iter().map(|sheet| sheet.name.as_str()).collect();
        let expected: Vec<_> = case["expectedSheets"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        assert_eq!(observed, expected, "{}", case["id"]);
        let value = &workbook.sheets.iter().find(|sheet| sheet.name == "Results").unwrap().cells[0].value;
        assert_eq!(value, &XlsxCellValue::Formula {
            expr: case["expectedFormula"].as_str().unwrap().into(),
            cached: Some(Box::new(XlsxCellValue::Number(case["expectedCache"].as_f64().unwrap()))),
        }, "{}", case["id"]);
        for inverse in undo.into_iter().rev().flatten() {
            assert!(apply_checked(&mut after, &inverse).is_some(), "{}", case["id"]);
        }
        assert_eq!(after, snapshot, "{}", case["id"]);
    }
}

#[test]
fn inserted_worksheet_slot_is_checked_against_current_workbook_authority() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_zip::opc::OpcTargetMode;

    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("worksheet-slot-authority.json")).unwrap();
    let before = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Original".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let inserted = XlsxSheet { name: "Authored".into(), cells: Vec::new() };
    for case in cases {
        let mut mutation = insert_sheet::InsertSheet::minted(&before, inserted.clone(), None).unwrap();
        let slot = mutation.slot.as_mut().unwrap();
        let value = case["value"].as_str().unwrap_or_default();
        let rel_attr = |attr: &XmlAttr| attr.name.rsplit_once(':').is_some_and(|(_, local)| local == "id");
        let XmlNode::Element { attrs, .. } = &mut slot.entry else { panic!("worksheet element") };
        match case["edit"].as_str().unwrap() {
            "none" => {},
            "sheetId" => attrs.iter_mut().find(|attr| attr.name == "sheetId").unwrap().value = value.into(),
            "dropRelationshipId" => attrs.retain(|attr| !rel_attr(attr)),
            "relationshipId" => attrs.iter_mut().find(|attr| rel_attr(attr)).unwrap().value = value.into(),
            "external" => slot.relationship.target_mode = OpcTargetMode::External,
            "relationshipType" => slot.relationship.rel_type = value.into(),
            "target" => slot.relationship.target = value.into(),
            "contentType" => slot.content_type = value.into(),
            "partRoot" => slot.document = xml_document_from_text(value).unwrap(),
            other => panic!("unknown slot fixture {other}"),
        }
        let mutation = XlsxMutation::InsertSheet(mutation);
        let outcome = semio_os_kernel::ColdMutation::diff(&mutation, &before).admit();
        match outcome {
            protocol::MutationAdmission::Admitted(outcome) => {
                assert_eq!(case["accepted"], true, "{}", case["name"]);
                let mut after = protocol::apply_diff_cold(outcome.diff(), &before).unwrap();
                assert_eq!(after.project_workbook().unwrap().sheets[1].name, inserted.name);
                for undo in ColdMutation::inverse(&mutation, &before).unwrap() {
                    let protocol::MutationAdmission::Admitted(inverse) = semio_os_kernel::ColdMutation::diff(&undo, &after).admit() else { panic!("worksheet slot inverse was refused") };
                    after = protocol::apply_diff_cold(inverse.diff(), &after).unwrap();
                }
                assert_eq!(after, before);
            }
            protocol::MutationAdmission::Refused(_) => assert_eq!(case["accepted"], false, "{}", case["name"]),
        }
    }
}

/// 🧊 Round-trips pane commands and their exact undo/redo operations through both mutation codecs.
#[test]
fn worksheet_pane_mutations_round_trip_and_restore_authored_views() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use set_worksheet_pane::SetWorksheetPane;

    let wire = |change: XlsxMutation| {
        let text = change.print_op();
        assert_eq!(XlsxMutation::parse_op(&text).unwrap(), change);
        let persisted = XlsxMutation::decode_op(&change.encode_op().unwrap()).unwrap();
        assert_eq!(persisted, change);
        persisted
    };
    let wire_fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧊️set-worksheet-pane/wire-fixture.json")).unwrap();
    for value in wire_fixture["valid"].as_array().unwrap() {
        let mutation = semio_framework_pack_json::from_json_str::<XlsxMutation>(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert!(matches!(wire(mutation), XlsxMutation::SetWorksheetPane(_)));
    }
    for row in include_str!("../../../🔺️diff/🪡️worksheet-cells/pane-fixture.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let [id, action, original, expected] = fields.as_slice() else { panic!("invalid pane fixture"); };
        let mut before = fixture();
        let part_path = cell_address::xlsx_worksheet_part_path(&before, "Sheet1").unwrap();
        before.xml_parts.iter_mut().find(|part| part.path == part_path).unwrap().document = xml_document_from_text(original).unwrap();
        let authored = SetWorksheetPane::minted(&before, "Sheet1", *action == "freeze").unwrap();
        let edit = wire(XlsxMutation::SetWorksheetPane(authored.clone()));
        let mut after = before.clone();
        assert!(apply_xlsx_mutation(&mut after, &edit).messages().is_empty(), "{id}");
        assert_eq!(after.xml_part(&part_path).unwrap().document, xml_document_from_text(expected).unwrap(), "{id}");
        let inverse = edit.inverse(&before).unwrap();
        if *original == *expected {
            assert!(inverse.is_empty(), "{id}");
        } else {
            let [inverse] = inverse.as_slice() else { panic!("{id} needs an exact inverse"); };
            let inverse = wire(inverse.clone());
            let redo = inverse.inverse(&after).unwrap();
            let [redo] = redo.as_slice() else { panic!("{id} needs an exact redo"); };
            let mut restored = after.clone();
            assert!(apply_xlsx_mutation(&mut restored, &inverse).messages().is_empty(), "{id}");
            assert_eq!(restored, before, "{id}");
            assert!(apply_xlsx_mutation(&mut restored, &wire(redo.clone())).messages().is_empty(), "{id}");
            assert_eq!(restored, after, "{id}");
            assert!(!apply_xlsx_mutation(&mut restored, &XlsxMutation::SetWorksheetPane(authored)).messages().is_empty(), "{id}");
        }
    }
}

/// 🔒 Rejects structural edits and pre-minted append payloads once workbook structure is locked.
#[test]
fn workbook_structure_protection_preserves_authored_worksheets() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::inventory::is_workbook_structure_locked;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{SML_NS, SML_NS_STRICT, workbook_structure_locked};

    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../🗣️vocabulary/workbook-structure-protection.json")).unwrap();
    let protection = |namespace: &str, attrs: &serde_json::Value| XmlNode::Element {
        name: "workbookProtection".into(),
        attrs: std::iter::once(XmlAttr { name: "xmlns".into(), value: namespace.into() })
            .chain(attrs.as_object().unwrap().iter().map(|(name, value)| XmlAttr { name: name.clone(), value: value.as_str().unwrap().into() }))
            .collect(),
        children: Vec::new(),
    };
    for case in vectors.as_array().unwrap() {
        let authored = case["ns"].as_str().map(|ns| protection(ns, &case["attrs"]));
        let root_ns = if case["ns"].as_str() == Some(SML_NS_STRICT) { SML_NS_STRICT } else { SML_NS };
        let workbook = XmlNode::Element {
            name: "workbook".into(),
            attrs: vec![XmlAttr { name: "xmlns".into(), value: root_ns.into() }],
            children: authored.into_iter().collect(),
        };
        assert_eq!(workbook_structure_locked(&workbook).unwrap(), case["locked"].as_bool().unwrap(), "{}", case["id"]);
    }

    let mut snapshot = construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![
            XlsxSheet { name: "First".into(), cells: Vec::new() },
            XlsxSheet { name: "Keep".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(42.0) }] },
        ],
        ..Default::default()
    });
    let new = XlsxSheet { name: "New".into(), cells: Vec::new() };
    let authored = insert_sheet::InsertSheet::minted(&snapshot, new.clone(), None).unwrap();
    let path = snapshot.workbook_part_path().unwrap();
    let root = snapshot.xml_parts.iter_mut().find(|part| part.path == path).unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("workbook root"); };
    let index = children.iter().position(|node| matches!(node, XmlNode::Element { name, .. } if name == "sheets")).unwrap();
    children.insert(index, protection(SML_NS, &serde_json::json!({"lockStructure":"true"})));
    assert!(is_workbook_structure_locked(&snapshot).unwrap());
    assert!(insert_sheet::InsertSheet::minted(&snapshot, new, None).is_err());
    let edits = [
        XlsxMutation::InsertSheet(authored),
        XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: "Keep".into() }),
        XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: "Keep".into(), index: 0 }),
        XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: "Keep".into(), new_name: "New".into() }),
    ];
    let before = snapshot.clone();
    for edit in edits {
        assert!(!apply_xlsx_mutation(&mut snapshot, &edit).messages().is_empty(), "{edit:?}");
        assert_eq!(snapshot, before, "{edit:?}");
    }
}

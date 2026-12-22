//! 🧮️ Array mutation laws and independent workbook witnesses.

extern crate semio_os_kernel as protocol;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction, snapshot::{XlsxCellValue, XlsxSheet, XlsxSnapshot, XlsxWorkbook}};
#[path = "../🧰️helpers/🦀️.rs"]
mod helpers;
use helpers::{address, set_cell_at, remove_cell_at};

#[semio_framework_async_macros::async_test]
async fn array_operations_match_independent_workbook_witnesses() {
    use calamine::{Data, Reader};
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    let before = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-formulas/before.xlsx");
    let clear = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-formulas/whole-clear.xlsx");
    let scalar = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-formulas/whole-scalar-replace.xlsx");
    let invalidated = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-formulas/invalidated.xlsx");
    let base = decode_xlsx(before).unwrap();
    for (clearing, expected) in [(true, clear.as_slice()), (false, scalar.as_slice())] {
        let operation = XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells {
            worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 4, last_col: 1,
            cells: (2..=4).map(|row| replace_array_cells::ArrayCellValue { row, column: 1, value: if clearing { XlsxCellValue::Empty } else { XlsxCellValue::Number(f64::from(row - 1) * 10.0) } }).collect(), restore: None,
        });
        let mut after = base.clone();
        assert!(apply_xlsx_mutation(&mut after, &operation).messages().is_empty());
        let produced = encode_xlsx(&after).unwrap();
        let mut actual: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(produced)).unwrap();
        let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(expected)).unwrap();
        let (actual, oracle) = (actual.worksheet_range("Sheet1").unwrap(), oracle.worksheet_range("Sheet1").unwrap());
        for row in 1..=3 { for column in [0, 1, 3] { assert_eq!(actual.get_value((row, column)).unwrap_or(&Data::Empty), oracle.get_value((row, column)).unwrap_or(&Data::Empty)); } }
    }
    let update = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&base, "Sheet1", 2, 1), formula: None, cache: None, restore: None });
    let mut after = base.clone();
    assert!(apply_xlsx_mutation(&mut after, &update).messages().is_empty());
    let mut actual: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&after).unwrap())).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(invalidated.as_slice())).unwrap();
    let (actual, oracle) = (actual.worksheet_range("Sheet1").unwrap(), oracle.worksheet_range("Sheet1").unwrap());
    for row in 1..=3 { for column in [0, 1, 3] { assert_eq!(actual.get_value((row, column)).unwrap_or(&Data::Empty), oracle.get_value((row, column)).unwrap_or(&Data::Empty)); } }
    for mutation in [
        XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, cells: Vec::new(), restore: None }),
        XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&base, "Sheet1", 3, 1), formula: None, cache: None, restore: None }),
    ] {
        let mut after = base.clone();
        assert!(!apply_xlsx_mutation(&mut after, &mutation).messages().is_empty());
        assert_eq!(after, base);
    }
}

#[semio_framework_async_macros::async_test]
async fn array_members_refuse_partial_edits_and_singletons_undo() {
    use calamine::{Data, Reader};
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::stamp_workbook_namespaces, vocabulary::{SML_NS, SML_NS_STRICT}};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-formulas/🔣️.json")).unwrap();
    let multi = &fixture["groups"][0];
    let single = &fixture["groups"][1];
    for profile in fixture["profiles"].as_array().unwrap() {
        let strict = profile == "strict";
        let ns = if strict { SML_NS_STRICT } else { SML_NS };
        let mut base = stamp_workbook_namespaces(fixture_snapshot_for_array_law(), strict);
        let xml = format!(r#"<worksheet xmlns="{ns}"><sheetData><row r="1"><c r="F1"><v>7</v></c></row><row r="2"><c r="A2"><v>1</v></c><c r="B2"><f t="array" ref="{}">{}</f><v>2</v></c><c r="D2"><f t="array" ref="{}">{}</f><v>3</v></c></row><row r="3"><c r="A3"><v>2</v></c><c r="B3"><v>4</v></c></row><row r="4"><c r="A4"><v>3</v></c><c r="B4"><v>6</v></c></row></sheetData></worksheet>"#, multi["range"].as_str().unwrap(), multi["formula"].as_str().unwrap(), single["range"].as_str().unwrap(), single["formula"].as_str().unwrap());
        base.xml_parts.iter_mut().find(|part| part.path == "xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        for formula in [None, Some("A2:A4*3".to_string())] {
            let update = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&base, "Sheet1", 2, 1), formula: formula.clone(), cache: None, restore: None });
            let inverse = ::semio_os_kernel::ColdMutation::inverse(&update, &base).unwrap();
            let mut changed = base.clone();
            assert!(apply_xlsx_mutation(&mut changed, &update).messages().is_empty());
            let xml = changed.part_text("xl/worksheets/sheet1.xml").unwrap();
            assert!(!xml.contains("<v>4</v>") && !xml.contains("<v>6</v>") && xml.contains("ref=\"B2:B4\""), "{profile} group metadata is retained and member caches are invalidated");
            let bytes = encode_xlsx(&changed).unwrap();
            let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
            let values = reader.worksheet_range("Sheet1").unwrap();
            for row in 1..=3 { assert_eq!(values.get_value((row, 1)).unwrap_or(&Data::Empty), &Data::Empty, "{profile} array member cache is absent"); }
            if let Some(formula) = &formula { assert!(xml.contains(formula)); }
            for mutation in inverse { assert!(apply_xlsx_mutation(&mut changed, &mutation).messages().is_empty()); }
            assert_eq!(changed, base, "{profile} array cache update undoes exactly");
        }
        let mut inline_cache = base.clone();
        let xml = inline_cache.part_text("xl/worksheets/sheet1.xml").unwrap().replace("<c r=\"B3\"><v>4</v></c>", "<c r=\"B3\" t=\"inlineStr\"><is><t>stale</t></is></c>");
        inline_cache.xml_parts.iter_mut().find(|part| part.path == "xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        let update = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&inline_cache, "Sheet1", 2, 1), formula: None, cache: None, restore: None });
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&update, &inline_cache).unwrap();
        let mut changed = inline_cache.clone();
        assert!(apply_xlsx_mutation(&mut changed, &update).messages().is_empty());
        let xml = changed.part_text("xl/worksheets/sheet1.xml").unwrap();
        assert!(!xml.contains("stale") && !xml.contains("inlineStr"));
        for mutation in inverse { assert!(apply_xlsx_mutation(&mut changed, &mutation).messages().is_empty()); }
        assert_eq!(changed, inline_cache, "{profile} inline cache restores exactly");
        for mutation in [set_cell_at(&base, "Sheet1", 2, 1, XlsxCellValue::Number(9.0)), remove_cell_at(&base, "Sheet1", 3, 1)] {
            let mut after = base.clone();
            assert!(!apply_xlsx_mutation(&mut after, &mutation).messages().is_empty());
            assert_eq!(after, base, "{profile} refuses a partial array edit");
        }
        let incomplete = XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells {
            worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 4, last_col: 1,
            cells: vec![replace_array_cells::ArrayCellValue { row: 2, column: 1, value: XlsxCellValue::Empty }], restore: None,
        });
        let wrong_anchor = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&base, "Sheet1", 3, 1), formula: None, cache: None, restore: None });
        for mutation in [incomplete, wrong_anchor] {
            let mut refused = base.clone();
            assert!(!apply_xlsx_mutation(&mut refused, &mutation).messages().is_empty());
            assert_eq!(refused, base, "{profile} rejected group mutation leaves the snapshot exact");
            let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&refused).unwrap())).unwrap();
            let values = reader.worksheet_range("Sheet1").unwrap();
            for (row, value) in [(1, 2.0), (2, 4.0), (3, 6.0)] { assert_eq!(values.get_value((row, 1)), Some(&Data::Float(value)), "{profile} rejected operation preserves independent cache values"); }
        }
        for value in [XlsxCellValue::Empty, XlsxCellValue::Number(9.0)] {
            let replace = XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells {
                worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 4, last_col: 1,
                cells: (2..=4).map(|row| replace_array_cells::ArrayCellValue { row, column: 1, value: value.clone() }).collect(), restore: None,
            });
            let inverse = ::semio_os_kernel::ColdMutation::inverse(&replace, &base).unwrap();
            let mut changed = base.clone();
            assert!(apply_xlsx_mutation(&mut changed, &replace).messages().is_empty());
            assert!(!changed.part_text("xl/worksheets/sheet1.xml").unwrap().contains("ref=\"B2:B4\""));
            let bytes = encode_xlsx(&changed).unwrap();
            let reopened = decode_xlsx(&bytes).unwrap();
            assert_eq!(reopened.project_workbook().unwrap(), changed.project_workbook().unwrap());
            let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
            let values = reader.worksheet_range("Sheet1").unwrap();
            for row in 1..=3 {
                let expected = if matches!(&value, XlsxCellValue::Empty) { Data::Empty } else { Data::Float(9.0) };
                assert_eq!(values.get_value((row, 1)).unwrap_or(&Data::Empty), &expected, "{profile} independent matrix value");
            }
            for mutation in inverse { assert!(apply_xlsx_mutation(&mut changed, &mutation).messages().is_empty()); }
            assert_eq!(changed, base, "{profile} full array replacement undoes exactly");
        }
        let mut sparse = base.clone();
        let xml = sparse.part_text("xl/worksheets/sheet1.xml").unwrap().replace("<c r=\"B3\"><v>4</v></c>", "");
        sparse.xml_parts.iter_mut().find(|part| part.path == "xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        let cached = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&sparse, "Sheet1", 2, 1), formula: None, cache: Some(vec![XlsxCellValue::Number(2.0), XlsxCellValue::Number(4.0), XlsxCellValue::Number(6.0)]), restore: None });
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&cached, &sparse).unwrap();
        let mut populated = sparse.clone();
        assert!(apply_xlsx_mutation(&mut populated, &cached).messages().is_empty());
        assert!(cell_address::xlsx_cell_address(&populated, "Sheet1", 3, 1).is_ok());
        let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&populated).unwrap())).unwrap();
        let values = reader.worksheet_range("Sheet1").unwrap();
        for (row, value) in [(1, 2.0), (2, 4.0), (3, 6.0)] { assert_eq!(values.get_value((row, 1)), Some(&Data::Float(value))); }
        let repeated = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&populated, "Sheet1", 2, 1), formula: None, cache: Some(vec![XlsxCellValue::Number(2.0), XlsxCellValue::Number(4.0), XlsxCellValue::Number(6.0)]), restore: None });
        let unchanged = populated.clone();
        assert!(apply_xlsx_mutation(&mut populated, &repeated).messages().is_empty());
        assert_eq!(populated, unchanged, "{profile} repeated cache write is a no-op");
        for mutation in inverse { assert!(apply_xlsx_mutation(&mut populated, &mutation).messages().is_empty()); }
        assert_eq!(populated, sparse, "{profile} cache write restores sparse XML exactly");
        let vacancy = cell_address::xlsx_cell_vacancy_address(&sparse, "Sheet1", 3, 1).unwrap();
        let insert = XlsxMutation::InsertCell(insert_cell::InsertCell { address: vacancy, value: XlsxCellValue::Number(9.0), node: None });
        let mut refused = sparse.clone();
        assert!(!apply_xlsx_mutation(&mut refused, &insert).messages().is_empty());
        assert_eq!(refused, sparse);
        let clear = XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells {
            worksheet: cell_address::xlsx_worksheet_address(&sparse, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 4, last_col: 1,
            cells: (2..=4).map(|row| replace_array_cells::ArrayCellValue { row, column: 1, value: XlsxCellValue::Empty }).collect(), restore: None,
        });
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&clear, &sparse).unwrap();
        let mut changed = sparse.clone();
        assert!(apply_xlsx_mutation(&mut changed, &clear).messages().is_empty());
        for row in 2..=4 { assert!(cell_address::xlsx_cell_address(&changed, "Sheet1", row, 1).is_err()); }
        for mutation in inverse { assert!(apply_xlsx_mutation(&mut changed, &mutation).messages().is_empty()); }
        assert_eq!(changed, sparse, "{profile} sparse clear restores absence and XML");
        for (row, column, value, affected) in [(1, 5, 8.0, false), (3, 0, 5.0, true)] {
            let edit = set_cell_at(&base, "Sheet1", row, column, XlsxCellValue::Number(value));
            let sequence = recalculation::xlsx_with_recalculated_caches(&base, vec![edit]);
            assert_eq!(sequence.iter().any(|mutation| matches!(mutation, XlsxMutation::UpdateArrayFormula(_))), affected, "{profile} affected array cache planning");
            let mut changed = base.clone();
            for mutation in sequence { assert!(apply_xlsx_mutation(&mut changed, &mutation).messages().is_empty()); }
            let xml = changed.part_text("xl/worksheets/sheet1.xml").unwrap();
            assert_eq!(xml.contains("<v>4</v>"), !affected);
            if affected { assert!(xml.contains("<c r=\"B3\"><v>10</v></c>")); }
        }
        let replacement = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "whole-replace").unwrap();
        let edit = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: address(&base, "Sheet1", 2, 1), formula: Some(replacement["formula"].as_str().unwrap().into()), cache: None, restore: None });
        let sequence = recalculation::xlsx_with_recalculated_caches(&base, vec![edit]);
        assert!(sequence.iter().any(|mutation| matches!(mutation, XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { cache: Some(_), .. }))), "{profile} formula edit plans a complete cache");
        let mut changed = base.clone();
        for mutation in sequence { assert!(apply_xlsx_mutation(&mut changed, &mutation).messages().is_empty()); }
        let xml = changed.part_text("xl/worksheets/sheet1.xml").unwrap();
        assert!(xml.contains("ref=\"B2:B4\"") && xml.contains("A2:A4*3"));
        let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&changed).unwrap())).unwrap();
        let values = reader.worksheet_range("Sheet1").unwrap();
        for (row, cell) in [(1, "B2"), (2, "B3"), (3, "B4")] { assert_eq!(values.get_value((row, 1)), Some(&Data::Float(replacement["expectedCached"][cell].as_f64().unwrap())), "{profile} recalculated array cache"); }
        let mut unsupported = base.clone();
        let xml = unsupported.part_text("xl/worksheets/sheet1.xml").unwrap().replace("A2:A4*2", "SUM(A2:A4)");
        unsupported.xml_parts.iter_mut().find(|part| part.path == "xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        let edit = set_cell_at(&unsupported, "Sheet1", 3, 0, XlsxCellValue::Number(5.0));
        let mut invalidated = unsupported.clone();
        for mutation in recalculation::xlsx_with_recalculated_caches(&unsupported, vec![edit]) { assert!(apply_xlsx_mutation(&mut invalidated, &mutation).messages().is_empty()); }
        assert!(!invalidated.part_text("xl/worksheets/sheet1.xml").unwrap().contains("<v>4</v>"));
        assert!(invalidated.part_text("xl/workbook.xml").unwrap().contains("fullCalcOnLoad"));
        let edit = set_cell_at(&base, "Sheet1", 2, 3, XlsxCellValue::Formula { expr: "A2*5".into(), cached: None });
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&edit, &base).unwrap();
        let mut after = base.clone();
        assert!(apply_xlsx_mutation(&mut after, &edit).messages().is_empty());
        assert!(!after.part_text("xl/worksheets/sheet1.xml").unwrap().contains("ref=\"D2\""));
        for mutation in inverse { assert!(apply_xlsx_mutation(&mut after, &mutation).messages().is_empty()); }
        assert_eq!(after, base, "{profile} singleton edit undoes exactly");
    }
}

fn fixture_snapshot_for_array_law() -> XlsxSnapshot {
    construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() })
}


#[semio_framework_async_macros::async_test]
async fn dynamic_array_metadata_is_reused_or_appended_and_undone() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️dynamic-array-metadata.json")).unwrap();
    let create = |snapshot: &XlsxSnapshot, row: u32| XlsxMutation::CreateArrayFormula(create_array_formula::CreateArrayFormula { dynamic: true, worksheet: cell_address::xlsx_worksheet_address(snapshot, "Sheet1").unwrap(), first_row: row, first_col: 1, last_row: row, last_col: 1, formula: "1+1".into() });
    for case in fixture["cases"].as_array().unwrap() {
        let mut base = fixture_snapshot_for_array_law();
        let seed = create(&base, 2);
        assert!(apply_xlsx_mutation(&mut base, &seed).messages().is_empty());
        base.xml_parts.iter_mut().find(|part| part.path == "xl/metadata.xml").unwrap().document = xml_document_from_text(case["metadataXml"].as_str().unwrap()).unwrap();
        let mutation = create(&base, 4);
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&mutation, &base).unwrap();
        let index = inverse.iter().find_map(|mutation| match mutation { XlsxMutation::SetArrayAnchor(anchor) => anchor.metadata_cell, _ => None }).unwrap();
        assert_eq!(index as u64, case["appendExpectedIndex"].as_u64().or_else(|| case["dynamicIndices"][0].as_u64()).unwrap(), "{}", case["id"]);
        let mut after = base.clone();
        assert!(apply_xlsx_mutation(&mut after, &mutation).messages().is_empty());
        for mutation in inverse { assert!(apply_xlsx_mutation(&mut after, &mutation).messages().is_empty()); }
        assert_eq!(after, base, "{} undoes exactly", case["id"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn dynamic_array_creation_undoes_redoes_and_keeps_shared_metadata() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/↩️dynamic-array-history.json")).unwrap();
    let sheets = (0..fixture["sheetCount"].as_u64().unwrap()).map(|index| XlsxSheet { name: format!("Sheet {index}"), cells: Vec::new() }).collect();
    let base = construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: Vec::new() });
    let metadata = fixture["metadataPart"].as_str().unwrap();
    let coordinate = |key: &str| u32::try_from(fixture["anchor"][key].as_u64().unwrap()).unwrap();
    let create = |snapshot: &XlsxSnapshot, sheet: &str| XlsxMutation::CreateArrayFormula(create_array_formula::CreateArrayFormula {
        dynamic: true, worksheet: cell_address::xlsx_worksheet_address(snapshot, sheet).unwrap(),
        first_row: coordinate("row"), first_col: coordinate("column"), last_row: coordinate("lastRow"), last_col: coordinate("lastColumn"),
        formula: fixture["formula"].as_str().unwrap().trim_start_matches('=').into(),
    });
    let apply = |snapshot: &XlsxSnapshot, mutations: &[XlsxMutation]| {
        let mut next = snapshot.clone();
        for mutation in mutations { assert!(apply_xlsx_mutation(&mut next, mutation).messages().is_empty()); }
        next
    };
    let first = create(&base, "Sheet 0");
    let undo_first = ::semio_os_kernel::ColdMutation::inverse(&first, &base).unwrap();
    let one = apply(&base, std::slice::from_ref(&first));
    assert!(one.xml_part(metadata).is_some());
    assert_eq!(apply(&one, &undo_first), base);
    assert_eq!(apply(&apply(&one, &undo_first), std::slice::from_ref(&first)), one);
    let second = create(&one, "Sheet 1");
    let undo_second = ::semio_os_kernel::ColdMutation::inverse(&second, &one).unwrap();
    let both = apply(&one, std::slice::from_ref(&second));
    assert_eq!(apply(&apply(&both, &undo_second), &undo_first), base);
    let remaining = apply(&both, &undo_first);
    let part = |snapshot: &XlsxSnapshot, sheet: &str| snapshot.part_text(&cell_address::xlsx_worksheet_address(snapshot, sheet).unwrap().part_path).unwrap();
    assert_eq!(part(&remaining, "Sheet 0"), part(&base, "Sheet 0"));
    assert_eq!(part(&remaining, "Sheet 1"), part(&both, "Sheet 1"));
    assert_eq!(remaining.xml_part(metadata), both.xml_part(metadata));
    assert_eq!(apply(&remaining, std::slice::from_ref(&first)), both);
    let cleared = apply(&remaining, &undo_second);
    for sheet in ["Sheet 0", "Sheet 1"] { assert_eq!(part(&cleared, sheet), part(&base, sheet)); }
}

//! 🧮️ Formula and worksheet-reference mutation laws.

extern crate semio_os_kernel as protocol;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxSnapshot, XlsxWorkbook}};
#[path = "../🧰️helpers/🦀️.rs"]
mod helpers;
use helpers::{address, set_cell_at, remove_cell_at, workbook, formula_cells};
#[path = "../../🧮️recalculation/🧪️tests/🦀️.rs"]
mod typed_recalculation_laws;

fn formulas_and_values(snapshot: &XlsxSnapshot) -> (std::collections::BTreeMap<String, String>, std::collections::BTreeMap<String, XlsxCellValue>) {
    use semio_s_artifact_stdio_xlsx_base_calculation::recalculate_workbook;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
    let projected = workbook(snapshot);
    let (mut formulas, mut values) = (std::collections::BTreeMap::new(), std::collections::BTreeMap::new());
    for sheet in &projected.sheets {
        for cell in &sheet.cells {
            if let XlsxCellValue::Formula { expr, .. } = &cell.value {
                formulas.insert(format!("{}!{}{}", sheet.name, column_letter(cell.col), cell.row), expr.clone());
            }
        }
    }
    for cell in recalculate_workbook(&projected) {
        values.insert(format!("{}!{}{}", cell.sheet, column_letter(cell.col), cell.row), cell.cached);
    }
    (formulas, values)
}

#[test]
fn empty_numeric_cell_survives_workbook_roundtrip() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let mut snapshot = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")).unwrap();
    let path = address(&snapshot, "Sheet1", 1, 0).part_path;
    let source = snapshot.part_text(&path).unwrap();
    assert!(source.contains("<c r=\"A1\"><v>10</v></c>"));
    let xml = source.replace("<c r=\"A1\"><v>10</v></c>", "<c r=\"A1\" t=\"n\"><v/></c>");
    snapshot.xml_parts.iter_mut().find(|part| part.path == path).unwrap().document = xml_document_from_text(&xml).unwrap();
    let reopened = decode_xlsx(&encode_xlsx(&snapshot).unwrap()).unwrap();
    let projected = reopened.project_workbook().unwrap();
    let cell = projected.sheets.iter().find(|sheet| sheet.name == "Sheet1").unwrap().cells.iter().find(|cell| cell.row == 1 && cell.col == 0).unwrap();
    assert_eq!(cell.value, XlsxCellValue::Empty);
}

#[test]
fn empty_shared_and_array_formula_caches_project_as_uncalculated() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let mut snapshot = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")).unwrap();
    let path = address(&snapshot, "Sheet1", 1, 2).part_path;
    let source = snapshot.part_text(&path).unwrap();
    let (follower, array) = ("<f t=\"shared\" si=\"1\"/>", "<f t=\"array\" ref=\"F1\">SUM(A2:A5)</f>");
    assert!(source.contains(follower) && source.contains(array));
    let xml = source.replace(follower, &format!("{follower}<v/>" )).replace(array, &format!("{array}<v/>"));
    snapshot.xml_parts.iter_mut().find(|part| part.path == path).unwrap().document = xml_document_from_text(&xml).unwrap();
    let reopened = decode_xlsx(&encode_xlsx(&snapshot).unwrap()).unwrap();
    let projected = reopened.project_workbook().unwrap();
    let sheet = projected.sheets.iter().find(|sheet| sheet.name == "Sheet1").unwrap();
    for (col, expected) in [(3, "B1+Other!$A$1"), (5, "SUM(A2:A5)")] {
        let cell = sheet.cells.iter().find(|cell| cell.row == 1 && cell.col == col).unwrap();
        assert!(matches!(&cell.value, XlsxCellValue::Formula { expr, cached: None } if expr == expected));
    }
}

#[test]
fn shared_followers_preserve_structured_identifiers_in_projected_workbook() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let mut snapshot = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")).unwrap();
    let path = address(&snapshot, "Sheet1", 1, 2).part_path;
    let source = snapshot.part_text(&path).unwrap();
    assert!(source.contains("A1+Other!$A$1") && source.contains("A2*2+$A$1"));
    let xml = source.replace("A1+Other!$A$1", "A1[Value]+D5").replace("A2*2+$A$1", "XFD1048576[Value]+D5");
    snapshot.xml_parts.iter_mut().find(|part| part.path == path).unwrap().document = xml_document_from_text(&xml).unwrap();
    let projected = snapshot.project_workbook().unwrap();
    let sheet = projected.sheets.iter().find(|sheet| sheet.name == "Sheet1").unwrap();
    for (row, col, expected) in [(1, 3, "A1[Value]+E5"), (3, 1, "XFD1048576[Value]+D6")] {
        let cell = sheet.cells.iter().find(|cell| cell.row == row && cell.col == col).unwrap();
        assert!(matches!(&cell.value, XlsxCellValue::Formula { expr, .. } if expr == expected));
    }
}

#[test]
fn shared_follower_keeps_external_range_start_during_projection() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let mut snapshot = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")).unwrap();
    let path = address(&snapshot, "Sheet1", 1, 2).part_path;
    let source = snapshot.part_text(&path).unwrap();
    assert!(source.contains("A1+Other!$A$1"));
    let xml = source.replace("A1+Other!$A$1", "D5:[Book.xlsx]Sheet1!F9");
    snapshot.xml_parts.iter_mut().find(|part| part.path == path).unwrap().document = xml_document_from_text(&xml).unwrap();
    let projected = snapshot.project_workbook().unwrap();
    let cell = projected.sheets.iter().find(|sheet| sheet.name == "Sheet1").unwrap().cells.iter().find(|cell| cell.row == 1 && cell.col == 3).unwrap();
    assert!(matches!(&cell.value, XlsxCellValue::Formula { expr, .. } if expr == "D5:[Book.xlsx]Sheet1!G9"));
}

#[semio_framework_async_macros::async_test]
async fn shared_formula_fixture_matches_openpyxl_and_formulas_through_every_edit_and_undo() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_index;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).unwrap();
    let base = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")).unwrap();
    let check = |snapshot: &XlsxSnapshot, case: &serde_json::Value| {
        let (formulas, values) = formulas_and_values(snapshot);
        let expected: std::collections::BTreeMap<String, String> = case["formulas"].as_object().unwrap().iter().map(|(key, expr)| (key.clone(), expr.as_str().unwrap().to_string())).collect();
        assert_eq!(formulas, expected, "{} formulas", case["id"]);
        for (key, expected) in case["values"].as_object().unwrap() {
            let actual = values.get(key);
            let expected = expected.as_f64().unwrap();
            match actual {
                Some(XlsxCellValue::Number(actual)) => assert!((actual - expected).abs() < 1e-9, "{} {key}: {actual} != {expected}", case["id"]),
                other => panic!("{} {key}: {other:?} != {expected}", case["id"]),
            }
        }
    };
    let cases = fixture["cases"].as_array().unwrap();
    check(&base, &cases[0]);
    for case in &cases[1..] {
        let edit = &case["edit"];
        let (sheet, reference) = edit["cell"].as_str().unwrap().split_once('!').unwrap();
        let letters = reference.trim_end_matches(|c: char| c.is_ascii_digit());
        let (row, col) = (reference[letters.len()..].parse::<u32>().unwrap(), column_index(letters).unwrap());
        let mutation = if edit["clear"] == true { remove_cell_at(&base, sheet, row, col) } else {
            let value = match edit["formula"].as_str() {
                Some(formula) => XlsxCellValue::Formula { expr: formula.trim_start_matches('=').into(), cached: None },
                None => XlsxCellValue::Number(edit["number"].as_f64().unwrap()),
            };
            set_cell_at(&base, sheet, row, col, value)
        };
        let mut after = base.clone();
        let outcome = apply_xlsx_mutation(&mut after, &mutation);
        assert!(outcome.diff().xml_parts.is_some(), "{} applies", case["id"]);
        check(&after, case);
        if edit["clear"] == true {
            let bytes = encode_xlsx(&after).unwrap();
            check(&decode_xlsx(&bytes).unwrap(), case);
            let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
            let formulas = reference.worksheet_formula("Sheet1").unwrap();
            let (coordinate, expected) = if case["id"] == "clear-vertical-master" { ((2, 1), "A3*2+$A$1") } else { ((0, 3), "B1+Other!$A$1") };
            assert_eq!(formulas.get_value(coordinate).map(String::as_str), Some(expected), "{} independently reopened formula", case["id"]);
        }
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&mutation, &base).expect("the edit has an inverse");
        let mut undone = after.clone();
        let mut redo = Vec::new();
        for operation in &inverse {
            redo.push(::semio_os_kernel::ColdMutation::inverse(operation, &undone).expect("the inverse has an inverse"));
            assert!(apply_xlsx_mutation(&mut undone, operation).messages().is_empty());
        }
        assert_eq!(undone, base, "{} undo restores the shared group verbatim", case["id"]);
        check(&undone, &cases[0]);
        let mut single_redo = undone.clone();
        assert!(apply_xlsx_mutation(&mut single_redo, &mutation).messages().is_empty());
        assert_eq!(single_redo, after, "{} one anchor edit redoes the complete group repair", case["id"]);
        for operation in redo.iter().rev().flatten() {
            assert!(apply_xlsx_mutation(&mut undone, operation).messages().is_empty());
        }
        assert_eq!(undone, after, "{} redo restores the edit verbatim", case["id"]);
        assert!(inverse.len() <= ::semio_os_kernel::Mutation::inverse_rows(&mutation), "{} inverse exceeds its declared Store footprint", case["id"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn shared_master_clear_restores_shifted_rows_and_implicit_cells() {
    use protocol::{OpBinary, OpText};
    use semio_plugin::{ArtifactEditor, plugin_app_close_prelude::store::os_store::store_schema::HistoryLane};
    use semio_s_artifact_stdio_xlsx_base::{editor::xlsx::standards::v_ecma_376::subsets::base::XlsxEditor, standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    let factory = XlsxEditor::build_artifact_store_one_item_preparation_factory().expect("XLSX document publication factory");
    let original = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")).unwrap();
    let controls: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/restore-cases.json")).unwrap();
    let mut row_drop = original.clone();
    let remove_input = remove_cell_at(&row_drop, "Sheet1", 2, 0);
    assert!(apply_xlsx_mutation(&mut row_drop, &remove_input).messages().is_empty());
    let mut implicit = original.clone();
    let path = address(&implicit, "Sheet1", 1, 2).part_path;
    let xml = implicit.part_text(&path).unwrap().replace("<c r=\"D1\">", "<c>");
    implicit.xml_parts.iter_mut().find(|part| part.path == path).unwrap().document = xml_document_from_text(&xml).unwrap();
    for (base, row, col, follower, expected) in [(row_drop, 2, 1, "Sheet1!B3", "A3*2+$A$1"), (implicit, 1, 2, "Sheet1!D1", "B1+Other!$A$1")] {
        let clear = remove_cell_at(&base, "Sheet1", row, col);
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&clear, &base).unwrap();
        let admission = factory.preflight(&clear, HistoryLane::Document).expect("shared master clear admits");
        assert_eq!(admission.work_items, 2, "one forward and one atomic undo");
        let mut after = base.clone();
        assert!(apply_xlsx_mutation(&mut after, &clear).messages().is_empty());
        assert_eq!(formulas_and_values(&after).0.get(follower).map(String::as_str), Some(expected));
        let edited = after.clone();
        let mut redo = Vec::new();
        for mutation in &inverse {
            assert_eq!(XlsxMutation::parse_op(&mutation.print_op()).unwrap(), *mutation);
            assert_eq!(XlsxMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), *mutation);
            let XlsxMutation::RestoreSharedFormula(undo) = mutation else { panic!("shared formula undo must use one atomic operation") };
            for control in controls["cases"].as_array().unwrap() {
                let mut changed = undo.clone();
                match control["change"].as_str().unwrap() {
                    "duplicateFollower" => changed.followers.push(changed.followers[0].clone()),
                    "foreignWorksheet" => changed.followers[0].address.part_path = "xl/worksheets/sheet2.xml".into(),
                    "staleRevision" => changed.followers[0].address.revision = "ffffffffffffffff".into(),
                    "wrongValue" => changed.followers[0].value = XlsxCellValue::Number(99.0),
                    "missingNode" => changed.followers[0].node = None,
                    "omittedFollower" => { changed.followers.pop(); }
                    change => panic!("unknown shared formula restore control {change}"),
                }
                let mut unchanged = after.clone();
                let result = apply_xlsx_mutation(&mut unchanged, &XlsxMutation::RestoreSharedFormula(changed));
                let outcome = if result.messages().is_empty() { "applied" } else { "rejected" };
                assert_eq!(outcome, control["outcome"].as_str().unwrap(), "{}", control["id"]);
                assert_eq!(unchanged, after, "a refused restoration preserves the canonical snapshot");
            }
            let next_redo = ::semio_os_kernel::ColdMutation::inverse(mutation, &after).unwrap();

            let undo_admission = factory.preflight(mutation, HistoryLane::Document).expect("shared master undo admits");
            assert_eq!(undo_admission.work_items, 2, "one undo and one redo");
            assert_eq!(next_redo.len() + 1, undo_admission.work_items);
            redo.push(next_redo);
            assert!(apply_xlsx_mutation(&mut after, mutation).messages().is_empty());
        }
        assert_eq!(after, base, "shared group and positions undo exactly");
        for mutation in redo.iter().rev().flatten() {
            assert!(apply_xlsx_mutation(&mut after, mutation).messages().is_empty());
        }
        assert_eq!(after, edited, "shared group and positions redo exactly");
        assert_eq!(inverse.len() + 1, admission.work_items, "shared master inverse exceeds its declared Store footprint");

    }
}

#[semio_framework_async_macros::async_test]
async fn a_cache_only_recalculation_keeps_the_shared_group_intact() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::schema::snapshot::XmlNode;
    fn formulas(node: &XmlNode, result: &mut Vec<XmlNode>) {
        if let XmlNode::Element { name, children, .. } = node {
            if name == "f" { result.push(node.clone()); }
            for child in children { formulas(child, result); }
        }
    }
    let base = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")).unwrap();
    let (expected_formulas, _) = formulas_and_values(&base);
    let mut after = base.clone();
    let mutations = recalculation::xlsx_with_recalculated_caches(&base, Vec::new());
    assert!(!mutations.is_empty(), "uncalculated formulas get caches");
    for mutation in &mutations {
        let outcome = apply_xlsx_mutation(&mut after, mutation);
        assert!(outcome.diff().xml_parts.is_some(), "{mutation:?}: {:?}", outcome.messages());
    }
    assert_eq!(formulas_and_values(&after).0, expected_formulas);
    let sheet_path = cell_address::xlsx_cell_address(&after, "Sheet1", 3, 1).unwrap().part_path;
    let mut before_nodes = Vec::new();
    let mut after_nodes = Vec::new();
    formulas(base.xml_part(&sheet_path).unwrap().document.root.as_ref().unwrap(), &mut before_nodes);
    formulas(after.xml_part(&sheet_path).unwrap().document.root.as_ref().unwrap(), &mut after_nodes);
    assert_eq!(after_nodes, before_nodes, "formula text and every shared-group attribute survive");
    let projected = workbook(&after);
    let sheet = projected.sheets.iter().find(|sheet| sheet.name == "Sheet1").unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).unwrap();
    for (row, col, reference) in [(1, 2, "C1"), (1, 3, "D1"), (2, 1, "B2"), (3, 1, "B3"), (4, 1, "B4"), (5, 1, "B5")] {
        let expected = fixture["cases"][0]["values"][format!("Sheet1!{reference}")].as_f64().unwrap();
        let cell = sheet.cells.iter().find(|cell| cell.row == row && cell.col == col).unwrap();
        assert!(matches!(&cell.value, XlsxCellValue::Formula { cached: Some(value), .. } if **value == XlsxCellValue::Number(expected)), "{row}, {col}: {:?}", cell.value);
    }
    let workbook_path = after.workbook_part_path().unwrap();
    assert!(after.part_text(&workbook_path).unwrap().contains("fullCalcOnLoad=\"1\""), "unsupported array formulas request recalculation on load");
    assert!(recalculation::xlsx_with_recalculated_caches(&after, Vec::new()).is_empty(), "repeating recalculation emits no no-op mutations");
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn rewrite_case_base(case: &serde_json::Value) -> XlsxSnapshot {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_index;
    let sheets = case["sheets"].as_array().unwrap().iter().map(|sheet| {
        let cells = sheet["cells"].as_object().unwrap().iter().map(|(reference, raw)| {
            let letters = reference.trim_end_matches(|c: char| c.is_ascii_digit());
            let value = match (raw.as_f64(), raw.as_str()) {
                (Some(number), _) => XlsxCellValue::Number(number),
                (_, Some(text)) => XlsxCellValue::Formula { expr: text.trim_start_matches('=').into(), cached: None },
                _ => panic!("unsupported fixture cell {raw}"),
            };
            XlsxCell { row: reference[letters.len()..].parse().unwrap(), col: column_index(letters).unwrap(), value }
        });
        XlsxSheet { name: sheet["name"].as_str().unwrap().into(), cells: cells.collect() }
    });
    let sheets = sheets.collect::<Vec<_>>();
    let base = construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: vec![] });
    let mut calculated = base.clone();
    for mutation in recalculation::xlsx_with_recalculated_caches(&base, Vec::new()) {
        assert!(apply_xlsx_mutation(&mut calculated, &mutation).messages().is_empty());
    }
    calculated
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
#[test]
fn sheet_rename_and_removal_rewrite_every_formula_like_excel_and_undo_restores_them() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🏷️sheet-reference-rewrite/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let base = rewrite_case_base(case);
        let before = formula_cells(&base);
        let primary = match (case["op"]["rename"].as_array(), case["op"]["remove"].as_str()) {
            (Some(pair), _) => recalculation::xlsx_rename_sheet_mutations(&base, pair[0].as_str().unwrap(), pair[1].as_str().unwrap()),
            (_, Some(name)) => recalculation::xlsx_remove_sheet_mutations(&base, name),
            _ => panic!("{id}: unknown op"),
        };
        let mutations = recalculation::xlsx_with_recalculated_caches(&base, primary.unwrap_or_else(|error| panic!("{id}: {error}")));
        let (mut after, mut inverses) = (base.clone(), Vec::new());
        for mutation in &mutations {
            inverses.push(::semio_os_kernel::ColdMutation::inverse(mutation, &after).expect("every step has an inverse"));
            assert!(apply_xlsx_mutation(&mut after, mutation).messages().is_empty(), "{id}: {mutation:?} was refused");
        }
        let formulas = formula_cells(&after);
        for (key, (expr, cached)) in &formulas {
            let expected_expr = case["expected_formulas"][key].as_str().map(|text| text[1..].to_string()).or_else(|| before.get(key).map(|(expr, _)| expr.clone()));
            assert_eq!(Some(expr.clone()), expected_expr, "{id}: {key} formula");
            let expected = &case["expected"][key];
            let actual = cached.clone().unwrap_or_else(|| panic!("{id}: {key} has no cache"));
            match (&actual, expected) {
                (XlsxCellValue::Number(left), serde_json::Value::Number(right)) => assert!((left - right.as_f64().unwrap()).abs() < 1e-9, "{id}: {key} {left}"),
                (XlsxCellValue::InlineString(left), serde_json::Value::String(right)) => assert_eq!(left, right, "{id}: {key}"),
                (XlsxCellValue::Error(left), serde_json::Value::Object(right)) => assert_eq!(left, right["error"].as_str().unwrap(), "{id}: {key}"),
                other => panic!("{id}: {key} cache {other:?}"),
            }
        }
        let bytes = encode_xlsx(&after).unwrap();
        let mut saved: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        for sheet in after.project_workbook().unwrap().sheets {
            let formulas = saved.worksheet_formula(&sheet.name).unwrap();
            for cell in &sheet.cells {
                if let XlsxCellValue::Formula { expr, .. } = &cell.value {
                    assert_eq!(formulas.get_value((cell.row - 1, cell.col)), Some(expr), "{id}: {}", sheet.name);
                }
            }
        }
        for inverse in inverses.iter().rev().flatten() {
            assert!(apply_xlsx_mutation(&mut after, inverse).messages().is_empty(), "{id}: undo refused");
        }
        assert_eq!(formula_cells(&after).into_iter().map(|(key, (expr, _))| (key, expr)).collect::<Vec<_>>(), before.iter().map(|(key, (expr, _))| (key.clone(), expr.clone())).collect::<Vec<_>>(), "{id}: undo restores the formula text");
    }
}

#[test]
fn sheet_reference_text_rewrites_follow_excel_quoting_rules() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::shared_formula::rewrite_sheet_references as rewrite;
    assert_eq!(rewrite("'Old Name'!A1:B2+Sheet1!A1", "Old Name", Some("Plain")), "Plain!A1:B2+Sheet1!A1");
    assert_eq!(rewrite("Sheet2!A1", "Sheet2", Some("R1C1")), "'R1C1'!A1");
    assert_eq!(rewrite("Sheet2!A1", "Sheet2", Some("TRUE")), "'TRUE'!A1");
    assert_eq!(rewrite("Sheet2!$A$1:$C$3", "Sheet2", None), "#REF!");
    assert_eq!(rewrite("Sheet2!A:C+1", "Sheet2", None), "#REF!+1");
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🏷️sheet-reference-rewrite/🔣️.json")).unwrap();
    for case in fixture["opaqueReferenceCases"].as_array().unwrap() {
        let operand = case["operand"].as_str().unwrap();
        let expression = format!("{operand}+Sheet2!A1");
        assert_eq!(rewrite(&expression, "Sheet2", Some("Data")), format!("{operand}+Data!A1"), "{}", case["id"]);
        assert_eq!(rewrite(&expression, "Sheet2", None), format!("{operand}+#REF!"), "{}", case["id"]);
    }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9

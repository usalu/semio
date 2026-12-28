use semio_s_artifact_stdio_xlsx_base_shared_formula::{expand_shared_formula, rewrite_sheet_references, translate_formula, SharedMaster};
use semio_s_artifact_stdio_xlsx_base_vocabulary::column_index;

#[test]
fn translation_fixture_matches_the_openpyxl_translator() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).unwrap();
    for case in fixture["translations"].as_array().unwrap() {
        let at = |reference: &str| {
            let letters = reference.trim_end_matches(|c: char| c.is_ascii_digit());
            (reference[letters.len()..].parse::<u32>().unwrap(), column_index(letters).unwrap())
        };
        let ((from_row, from_col), (to_row, to_col)) = (at(case["from"].as_str().unwrap()), at(case["to"].as_str().unwrap()));
        let master = SharedMaster { expr: case["master"].as_str().unwrap().into(), row: from_row, col: from_col };
        assert_eq!(expand_shared_formula(&master, to_row, to_col), case["expected"].as_str().unwrap(), "{} from {} to {}", case["master"], case["from"], case["to"]);
    }
}

#[test]
fn references_pushed_off_the_grid_become_ref_errors() {
    assert_eq!(translate_formula("A1+B2", -1, 0), "#REF!+B1");
    assert_eq!(translate_formula("A1+$B$2", 0, -1), "#REF!+$B$2");
    assert_eq!(translate_formula("A1", 1_048_576, 0), "#REF!");
    assert_eq!(translate_formula("XFD1", 0, 1), "#REF!");
    assert_eq!(translate_formula("SUM(1:2)", -1, 0), "SUM(#REF!)");
    assert_eq!(translate_formula("SUM($1:1048576)", 1, 0), "SUM(#REF!)");
    assert_eq!(translate_formula("SUM($1:$1048576)", i64::MAX, 0), "SUM($1:$1048576)");
}

#[test]
fn names_functions_strings_and_sheet_qualifiers_are_not_references() {
    assert_eq!(translate_formula("LOG10(1)+Sheet1!A1+SUM(1.5E3)+TAX_A1+\"A1\"", 1, 1), "LOG10(1)+Sheet1!B2+SUM(1.5E3)+TAX_A1+\"A1\"");
    assert_eq!(translate_formula("'It''s A1'!A1", 1, 0), "'It''s A1'!A2");
}

#[test]
fn renames_local_sheet_span_endpoints_without_changing_external_links() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).unwrap();
    for case in fixture["sheetSpanRenames"].as_array().unwrap() {
        let text = |name| case[name].as_str().unwrap();
        assert_eq!(rewrite_sheet_references(text("formula"), text("from"), Some(text("to")), &[]), text("expected"), "{}", text("formula"));
    }
}

#[test]
fn removes_complete_references_to_sheet_local_names() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).unwrap();
    for case in fixture["sheetScopedRemovals"].as_array().unwrap() {
        let text = |name| case[name].as_str().unwrap();
        assert_eq!(rewrite_sheet_references(text("formula"), text("from"), None, &[]), text("expected"), "{}", text("formula"));
    }
}

#[test]
fn sheet_removal_keeps_the_surviving_local_span() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).unwrap();
    for case in fixture["sheetSpanRemovals"].as_array().unwrap() {
        let text = |name| case[name].as_str().unwrap();
        let order: Vec<_> = case["sheets"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        assert_eq!(rewrite_sheet_references(text("formula"), text("removed"), None, &order), text("expected"), "{}", text("formula"));
    }
}

#[test]
fn out_of_grid_defined_names_are_not_translated_as_cells() {
    assert_eq!(translate_formula("XFE1+A1048577+A1", 1, 1), "XFE1+A1048577+B2");
    assert_eq!(translate_formula("XFD1048576+A1", 1, 1), "#REF!+B2");
    assert_eq!(translate_formula("Sheet1!XFE1+\"XFE1\"+A1", 1, 1), "Sheet1!XFE1+\"XFE1\"+B2");
}

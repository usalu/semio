//! 🧪️ Interchange and cache invalidation laws for imported XLSX formulas.

use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::{XlsxCellValue, XlsxSnapshot}, vocabulary::{column_index, column_letter}};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::*;
use semio_s_artifact_stdio_xml_snapshot::standards::v1_0::subsets::base::schema::snapshot::{XmlAttr, XmlNode};

fn set_cell_at(snapshot: &XlsxSnapshot, row: u32, column: &str, value: f64) -> XlsxMutation {
    let col = column_index(column).unwrap();
    XlsxMutation::SetCell(set_cell::SetCell { address: cell_address::xlsx_cell_address(snapshot, "Data", row, col).unwrap(), value: XlsxCellValue::Number(value), node: None })
}

fn formula_cells(snapshot: &XlsxSnapshot) -> std::collections::BTreeMap<String, (String, Option<XlsxCellValue>)> {
    let mut cells = std::collections::BTreeMap::new();
    for sheet in snapshot.project_workbook().unwrap().sheets {
        for cell in sheet.cells {
            if let XlsxCellValue::Formula { expr, cached } = cell.value {
                cells.insert(format!("{}!{}{}", sheet.name, column_letter(cell.col), cell.row), (expr, cached.map(|value| *value)));
            }
        }
    }
    cells
}

fn emit(case: &str, bytes: &[u8]) {
    if let Some(directory) = std::env::var_os("SEMIO_XLSX_FORMULA_CACHE_ORACLE_OUT") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join(format!("{case}.xlsx")), bytes).unwrap();
    }
}

fn fixture() -> XlsxSnapshot {
    decode_xlsx(include_bytes!("../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-cache/📊️workbook.xlsx")).unwrap()
}

#[test]
fn imported_formula_caches_survive_unrelated_edits_and_dependents_recalculate() {
    let expected: serde_json::Value = serde_json::from_str(include_str!("../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-cache/🔣️.json")).unwrap();
    let imported = fixture();
    let mut ranked = imported.clone();
    for (row, reference) in [(2, "E2"), (3, "E3")] {
        use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_set_cell_plan;
        let column = column_index("E").unwrap();
        let revision = cell_address::xlsx_cell_target_revision(&ranked, "Data", row, column).unwrap();
        let formula = expected["rank_setup"][reference].as_str().unwrap();
        let edit = xlsx_set_cell_plan(&ranked, "Data", row, column, &revision, formula, None, "stdio.xlsx").unwrap();
        for mutation in recalculation::xlsx_with_recalculated_caches(&ranked, edit) {
            assert!(recalculation::apply_checked(&mut ranked, &mutation).is_some());
        }
    }
    for (case, base, row, column, value) in [
        ("unrelated_edit", &imported, 1, "E", 11.0),
        ("dependency_edit", &imported, 2, "A", 5.0),
        ("rank_edit", &ranked, 2, "A", 10.0),
    ] {
        let mutations = recalculation::xlsx_with_recalculated_caches(base, vec![set_cell_at(base, row, column, value)]);
        let mut after = base.clone();
        let mut inverses = Vec::new();
        for mutation in mutations {
            inverses.push(::semio_os_kernel::ColdMutation::inverse(&mutation, &after).unwrap());
            assert!(recalculation::apply_checked(&mut after, &mutation).is_some());
        }
        let actual = formula_cells(&after);
        let encoded = encode_xlsx(&after).unwrap();
        emit(case, &encoded);
        assert_eq!(formula_cells(&decode_xlsx(&encoded).unwrap()), actual, "{case}: caches survive save and reopen");
        for (reference, expected) in expected[case].as_object().unwrap() {
            if matches!(reference.as_str(), "A2" | "E1") { continue }
            let (_, cached) = actual.get(&format!("Data!{reference}")).unwrap_or_else(|| panic!("{case}: missing {reference}"));
            let expected = if expected.is_null() { None } else if let Some(number) = expected.as_f64() { Some(XlsxCellValue::Number(number)) } else { Some(XlsxCellValue::Error(expected.as_str().unwrap().into())) };
            assert_eq!(*cached, expected, "{case}: {reference}");
        }
        for inverse in inverses.into_iter().rev().flatten() { assert!(recalculation::apply_checked(&mut after, &inverse).is_some()) }
        assert_eq!(&after, base, "{case}: undo restores the original workbook");
    }
}

#[test]
fn manual_calculation_clears_stale_caches_without_enabling_automatic_calculation() {
    let mut base = fixture();
    let unsupported = XlsxMutation::SetCell(set_cell::SetCell {
        address: cell_address::xlsx_cell_address(&base, "Data", 1, 1).unwrap(),
        value: XlsxCellValue::Formula { expr: "SQRT(A2^2)".into(), cached: Some(Box::new(XlsxCellValue::Number(3.0))) },
        node: None,
    });
    assert!(recalculation::apply_checked(&mut base, &unsupported).is_some());
    let manual = XlsxMutation::SetCalculationProperties(calculation_properties::SetCalculationProperties {
        part_path: base.workbook_part_path().unwrap(),
        node: Some(XmlNode::Element { name: "calcPr".into(), attrs: vec![XmlAttr { name: "calcMode".into(), value: "manual".into() }], children: vec![] }),
        index: None,
    });
    assert!(recalculation::apply_checked(&mut base, &manual).is_some());
    let mutations = recalculation::xlsx_with_recalculated_caches(&base, vec![set_cell_at(&base, 2, "A", 5.0)]);
    assert!(!mutations.iter().any(|mutation| matches!(mutation, XlsxMutation::SetCalculationProperties(_))));
    for mutation in mutations { assert!(recalculation::apply_checked(&mut base, &mutation).is_some()) }
    let formulas = formula_cells(&base);
    assert_eq!(formulas["Data!B1"].1, None);
    assert_eq!(formulas["Data!B2"].1, None);
    assert!(calculation_properties::plan_full_calculation_on_load(&base).unwrap().is_none());
    emit("manual", &encode_xlsx(&base).unwrap());
}

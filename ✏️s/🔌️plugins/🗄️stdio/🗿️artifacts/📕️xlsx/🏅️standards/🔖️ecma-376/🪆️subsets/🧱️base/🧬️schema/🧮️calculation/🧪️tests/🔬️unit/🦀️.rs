use semio_s_artifact_stdio_xlsx_base_calculation::{recalculate_after_edit, recalculate_workbook};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::workbook::XlsxDefinedName, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}, vocabulary::column_index};

fn cell_of(reference: &str, _: Option<String>) -> Option<XlsxCell> {
    let letters = reference.trim_end_matches(|character: char| character.is_ascii_digit());
    Some(XlsxCell { row: reference[letters.len()..].parse().ok()?, col: column_index(letters)?, value: XlsxCellValue::Empty })
}

fn workbook_of(sheets: &[(&str, &[(&str, XlsxCellValue)])]) -> XlsxWorkbook {
    XlsxWorkbook {
        sheets: sheets
            .iter()
            .map(|(name, cells)| XlsxSheet {
                name: (*name).into(),
                cells: cells.iter().map(|(reference, value)| { let cell = cell_of(reference, None).unwrap(); XlsxCell { row: cell.row, col: cell.col, value: value.clone() } }).collect(),
            })
            .collect(),
        shared_strings: vec!["shared".into()],
    }
}

fn formula(expr: &str) -> XlsxCellValue {
    XlsxCellValue::Formula { expr: expr.into(), cached: None }
}

fn evaluate(expr: &str) -> XlsxCellValue {
    let workbook = workbook_of(&[("S", &[("A1", XlsxCellValue::Number(2.0)), ("A2", XlsxCellValue::InlineString("x".into())), ("A3", XlsxCellValue::Number(4.0)), ("Z9", formula(expr))])]);
    recalculate_workbook(&workbook).into_iter().find(|cell| cell.row == 9).map(|cell| cell.cached).unwrap_or(XlsxCellValue::Empty)
}

fn number(value: f64) -> XlsxCellValue {
    XlsxCellValue::Number(value)
}

#[test]
fn operators_follow_excel_precedence() {
    assert_eq!(evaluate("1+2*3"), number(7.0));
    assert_eq!(evaluate("-2^2"), number(4.0));
    assert_eq!(evaluate("2^3^2"), number(64.0));
    assert_eq!(evaluate("50%*2"), number(1.0));
    assert_eq!(evaluate("1+2&3+4"), XlsxCellValue::InlineString("37".into()));
    assert_eq!(evaluate("1+1=2"), XlsxCellValue::Boolean(true));
    assert_eq!(evaluate("TRUE+1"), number(2.0));
}

#[test]
fn references_ranges_and_sheet_qualifiers_resolve() {
    assert_eq!(evaluate("$A$1+A$3+$A1"), number(8.0));
    assert_eq!(evaluate("SUM(A1:A3)"), number(6.0));
    let workbook = workbook_of(&[("S", &[("A1", formula("'My Sheet'!B2+Other!B2"))]), ("My Sheet", &[("B2", number(5.0))]), ("Other", &[("B2", number(1.0))])]);
    assert_eq!(recalculate_workbook(&workbook)[0].cached, number(6.0));
    assert_eq!(evaluate("SUM(S!A:A)"), number(6.0));
    assert_eq!(evaluate("SUM(S!1:1)"), number(2.0));
}

#[test]
fn errors_and_unknown_names_surface_as_excel_errors() {
    assert_eq!(evaluate("1/0"), XlsxCellValue::Error("#DIV/0!".into()));
    assert_eq!(evaluate("A2+1"), XlsxCellValue::Error("#VALUE!".into()));
    assert_eq!(evaluate("NOPE(1)"), XlsxCellValue::Empty);
    assert_eq!(evaluate("missing+1"), XlsxCellValue::Empty);
    assert_eq!(evaluate("Gone!A1"), XlsxCellValue::Error("#REF!".into()));
    assert_eq!(evaluate("IFERROR(1/0,7)"), number(7.0));
    assert_eq!(evaluate("AVERAGE(B1:B2)"), XlsxCellValue::Error("#DIV/0!".into()));
}

#[test]
fn functions_ignore_text_in_ranges_and_round_half_away_from_zero() {
    assert_eq!(evaluate("COUNT(A1:A3)"), number(2.0));
    assert_eq!(evaluate("COUNTA(A1:A3)"), number(3.0));
    assert_eq!(evaluate("ROUND(2.5,0)"), number(3.0));
    assert_eq!(evaluate("ROUND(-2.5,0)"), number(-3.0));
    assert_eq!(evaluate("ROUND(1.005,2)"), number(1.01));
    assert_eq!(evaluate("ROUND(1234,-2)"), number(1200.0));
    assert_eq!(evaluate("CONCAT(A1:A3,\"!\")"), XlsxCellValue::InlineString("2x4!".into()));
    assert_eq!(evaluate("IF(A1>1,\"big\",\"small\")"), XlsxCellValue::InlineString("big".into()));
}

#[test]
fn circular_references_keep_their_cache_and_stale_values_are_reported() {
    let workbook = workbook_of(&[(
        "S",
        &[
            ("A1", formula("B1+1")),
            ("B1", formula("A1+1")),
            ("C1", formula("A1+1")),
            ("D1", XlsxCellValue::Number(3.0)),
            ("E1", XlsxCellValue::Formula { expr: "D1*2".into(), cached: Some(Box::new(number(6.0))) }),
            ("F1", XlsxCellValue::Formula { expr: "D1*3".into(), cached: Some(Box::new(number(1.0))) }),
        ],
    )]);
    let changed = recalculate_workbook(&workbook);
    assert_eq!(changed.iter().map(|cell| (cell.col, cell.cached.clone())).collect::<Vec<_>>(), vec![(5, number(9.0))]);
}

#[test]
fn shared_string_cache_equal_to_computed_text_is_not_stale() {
    let workbook = workbook_of(&[("S", &[("A1", XlsxCellValue::Formula { expr: "\"shared\"".into(), cached: Some(Box::new(XlsxCellValue::SharedString(0))) })])]);
    assert!(recalculate_workbook(&workbook).is_empty());
}

fn fixture_workbook(case: &serde_json::Value) -> XlsxWorkbook {
    let mut workbook = XlsxWorkbook::default();
    for sheet in case["sheets"].as_array().unwrap() {
        let cells = sheet["cells"].as_object().unwrap().iter().map(|(reference, raw)| {
            let cell = cell_of(reference, None).unwrap();
            let value = match raw {
                serde_json::Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
                serde_json::Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
                serde_json::Value::String(text) => match text.strip_prefix('=') {
                    Some(expr) => XlsxCellValue::Formula { expr: expr.into(), cached: None },
                    None => XlsxCellValue::InlineString(text.clone()),
                },
                other => panic!("unsupported fixture cell {other}"),
            };
            XlsxCell { row: cell.row, col: cell.col, value }
        });
        workbook.sheets.push(XlsxSheet { name: sheet["name"].as_str().unwrap().into(), cells: cells.collect() });
    }
    workbook
}

fn expected_cache(expected: &serde_json::Value) -> XlsxCellValue {
    match expected {
        serde_json::Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
        serde_json::Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
        serde_json::Value::String(text) => XlsxCellValue::InlineString(text.clone()),
        other => XlsxCellValue::Error(other["error"].as_str().unwrap().into()),
    }
}

fn assert_formula_fixture(input: &str) {
    let fixture: serde_json::Value = serde_json::from_str(input).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let computed = recalculate_workbook(&fixture_workbook(case));
        for (key, expected) in case["expected"].as_object().unwrap() {
            let (sheet, reference) = key.rsplit_once('!').unwrap();
            let target = cell_of(reference, None).unwrap();
            let actual = computed.iter().find(|cell| cell.sheet == sheet && cell.row == target.row && cell.col == target.col).unwrap_or_else(|| panic!("{}: {key} not computed", case["id"]));
            let expected = expected_cache(expected);
            match (&actual.cached, &expected) {
                (XlsxCellValue::Number(left), XlsxCellValue::Number(right)) => assert!((left - right).abs() <= 1e-9 * right.abs().max(1.0), "{}: {key} {left} != {right}", case["id"]),
                _ => assert_eq!(actual.cached, expected, "{}: {key}", case["id"]),
            }
        }
    }
}

#[test]
fn formula_recalculation_fixture_matches_the_independent_formulas_library() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔣️.json"));
}

#[test]
fn sparse_and_mixed_ranges_match_the_independent_spreadsheet_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️streaming-ranges.json"));
}

#[test]
fn information_functions_match_the_independent_spreadsheet_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️information.json"));
    assert_eq!(evaluate("ISERROR(NOPE(1))"), XlsxCellValue::Empty);
    assert_eq!(evaluate("ISNUMBER(A1:A3)"), XlsxCellValue::Empty);
    let book = workbook_of(&[("S", &[("A1", formula("NOPE(1)")), ("A2", formula("A3")), ("B1", formula("ISBLANK(A1)")), ("B2", formula("ISNUMBER(A2)"))])]);
    let updates = recalculate_workbook(&book);
    assert_eq!(updates.iter().filter(|cell| Some(cell.col) == column_index("B")).map(|cell| (cell.row, cell.cached.clone())).collect::<Vec<_>>(), vec![(1, XlsxCellValue::Boolean(false))]);
}

#[test]
fn information_arrays_match_the_independent_spreadsheet_fixture() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{evaluate_array_formula_after_edit, XlsxArrayFormulaRange};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️information.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut book = fixture_workbook(case);
        let mut arrays = Vec::new();
        let mut expected = Vec::new();
        for (sheet, output) in case["sheets"].as_array().unwrap().iter().zip(&mut book.sheets) {
            for array in sheet["arrays"].as_array().unwrap() {
                let (first, last) = array["range"].as_str().unwrap().split_once(':').unwrap();
                let (first, last) = (cell_of(first, None).unwrap(), cell_of(last, None).unwrap());
                let expression = array["formula"].as_str().unwrap().strip_prefix('=').unwrap();
                output.cells.push(XlsxCell { row: first.row, col: first.col, value: formula(expression) });
                arrays.push(XlsxArrayFormulaRange { sheet: output.name.clone(), first_row: first.row, first_col: first.col, last_row: last.row, last_col: last.col, unchanged: false });
                expected.push(array["expected"].as_array().unwrap().iter().map(expected_cache).collect::<Vec<_>>());
            }
        }
        for (index, expected) in expected.into_iter().enumerate() {
            assert_eq!(evaluate_array_formula_after_edit(&book, &book, &[], &[], &arrays, index), Some(expected), "array {index}");
        }
    }
}

#[test]
fn information_functions_refresh_after_type_or_error_changes() {
    let cached = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(XlsxCellValue::Boolean(value))) };
    let before = workbook_of(&[("S", &[("A1", number(1.0)), ("B1", cached("ISNUMBER(A1)", true)), ("B2", cached("ISERROR(A1)", false)), ("B3", cached("ISBLANK(A2)", true))])]);
    let mut after = before.clone();
    after.sheets[0].cells.iter_mut().find(|cell| cell.row == 1 && Some(cell.col) == column_index("A")).unwrap().value = XlsxCellValue::Error("#N/A".into());
    let mut a2 = cell_of("A2", None).unwrap(); a2.value = XlsxCellValue::InlineString(String::new()); after.sheets[0].cells.push(a2);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert_eq!(updates.iter().map(|cell| (cell.row, cell.cached.clone())).collect::<Vec<_>>(), vec![(1, Some(XlsxCellValue::Boolean(false))), (2, Some(XlsxCellValue::Boolean(true))), (3, Some(XlsxCellValue::Boolean(false)))]);
}

#[test]
fn rank_functions_match_the_independent_spreadsheet_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️rank.json"));
    let error = XlsxCellValue::Error("#NUM!".into());
    assert_eq!(evaluate("LARGE(A1:A3,0)"), error);
    assert_eq!(evaluate("SMALL(A1:A3,3)"), error);
    assert_eq!(evaluate("SMALL(B1:B2,1)"), error);
    assert_eq!(evaluate("LARGE(A1:A3,-1)"), error);
    assert_eq!(evaluate(r#"LARGE(A1:A3,"bad")"#), XlsxCellValue::Error("#VALUE!".into()));
    assert_eq!(evaluate(r#"LARGE("5",1)"#), XlsxCellValue::Empty);
    assert_eq!(evaluate(r#"SMALL(A1:A3,"1")"#), XlsxCellValue::Empty);
    assert_eq!(evaluate("LARGE(TRUE,1)"), XlsxCellValue::Empty);
}

#[test]
fn rank_functions_refresh_after_data_or_rank_edits() {
    let cached = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(number(value))) };
    let before = workbook_of(&[("S", &[("A1", number(1.0)), ("A2", number(3.0)), ("A3", number(7.0)), ("C1", number(2.0)), ("B1", cached("LARGE(A1:A3,C1)", 3.0)), ("B2", cached("B1*2", 6.0))])]);
    for (column, row, value, expected) in [("A", 2, 9.0, 7.0), ("C", 1, 1.0, 7.0)] {
        let mut after = before.clone();
        after.sheets[0].cells.iter_mut().find(|cell| cell.row == row && Some(cell.col) == column_index(column)).unwrap().value = number(value);
        let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
        assert!(!incomplete);
        assert_eq!(updates.iter().map(|cell| (cell.row, cell.cached.clone())).collect::<Vec<_>>(), vec![(1, Some(number(expected))), (2, Some(number(expected * 2.0)))]);
    }
}

#[test]
fn median_matches_the_independent_spreadsheet_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️median.json"));
    assert_eq!(evaluate("MEDIAN(1E-100,3E-100)"), number(2e-100));
}

#[test]
fn median_ignores_nonnumeric_references_and_counts_zero() {
    let book = workbook_of(&[("S", &[("A1", number(0.0)), ("A2", XlsxCellValue::Boolean(true)), ("A3", XlsxCellValue::InlineString("text".into())), ("A4", number(4.0)), ("B1", formula("MEDIAN(A1:A4)")), ("B2", formula("MEDIAN(A2:A3)"))])]);
    let updates = recalculate_workbook(&book);
    assert_eq!(updates.iter().map(|cell| cell.cached.clone()).collect::<Vec<_>>(), vec![number(2.0), XlsxCellValue::Error("#NUM!".into())]);
}

#[test]
fn median_recalculates_transitive_dependents_after_cell_edit() {
    let cached = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(number(value))) };
    let before = workbook_of(&[("S", &[("A1", number(1.0)), ("A2", number(3.0)), ("A3", number(7.0)), ("B1", cached("MEDIAN(A1:A3)", 3.0)), ("B2", cached("B1*2", 6.0))])]);
    let mut after = before.clone();
    after.sheets[0].cells.iter_mut().find(|cell| cell.row == 2 && Some(cell.col) == column_index("A")).unwrap().value = number(9.0);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert_eq!(updates.iter().map(|cell| (cell.row, cell.cached.clone())).collect::<Vec<_>>(), vec![(1, Some(number(7.0))), (2, Some(number(14.0)))]);
}

#[test]
fn formula_sheet_span_recalculates_across_the_current_sheet_order() {
    let input = include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📚️sheet-span.json");
    assert_formula_fixture(input);
    let fixture: serde_json::Value = serde_json::from_str(input).unwrap();
    let mut before = fixture_workbook(&fixture["cases"][0]);
    let address = cell_of("A1", None).unwrap();
    let at_a1 = |cell: &XlsxCell| (cell.row, cell.col) == (address.row, address.col);
    before.sheets[0].cells.retain(at_a1);
    let XlsxCellValue::Formula { cached, .. } = &mut before.sheets[0].cells[0].value else { unreachable!() };
    *cached = Some(Box::new(number(10.0)));

    let mut edited = before.clone();
    edited.sheets[2].cells.iter_mut().find(|cell| at_a1(cell)).unwrap().value = number(31.0);
    let (updates, incomplete) = recalculate_after_edit(&before, &edited, &[], &[]);
    assert!(!incomplete);
    assert_eq!(updates.iter().map(|update| update.cached.clone()).collect::<Vec<_>>(), vec![Some(number(38.0))]);

    let mut reordered = before.clone();
    reordered.sheets.swap(2, 4);
    let (updates, incomplete) = recalculate_after_edit(&before, &reordered, &[], &[]);
    assert!(!incomplete);
    assert_eq!(updates.iter().map(|update| update.cached.clone()).collect::<Vec<_>>(), vec![Some(number(507.0))]);
}

#[test]
fn defined_ranges_preserve_reference_semantics_in_aggregates() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🏷️defined-ranges.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let book = fixture_workbook(case);
        let names: Vec<_> = case["names"].as_array().unwrap().iter().map(|name| XlsxDefinedName {
            name: name["name"].as_str().unwrap().into(),
            expression: name["expression"].as_str().unwrap().into(),
            local_sheet: name["local_sheet"].as_u64().map(|index| index as usize),
        }).collect();
        let (updates, incomplete) = recalculate_after_edit(&book, &book, &names, &names);
        assert!(!incomplete);
        for (key, expected) in case["expected"].as_object().unwrap() {
            let (sheet, reference) = key.rsplit_once('!').unwrap();
            let target = cell_of(reference, None).unwrap();
            let actual = updates.iter().find(|cell| cell.sheet == sheet && cell.row == target.row && cell.col == target.col).unwrap_or_else(|| panic!("{key} not computed"));
            assert_eq!(actual.cached, Some(expected_cache(expected)), "{key}");
        }
    }
}

#[test]
fn cyclic_and_relative_defined_names_remain_unresolved() {
    let book = workbook_of(&[("S", &[("A1", number(2.0)), ("B1", formula("SUM(Cycle)")), ("B2", formula("SUM(Relative)")), ("B3", formula("SUM(écycle)"))])]);
    let names = [
        XlsxDefinedName { name: "Cycle".into(), local_sheet: None, expression: "Cycle".into() },
        XlsxDefinedName { name: "Relative".into(), local_sheet: None, expression: "A1".into() },
        XlsxDefinedName { name: "Écycle".into(), local_sheet: None, expression: "ÉCYCLE".into() },
    ];
    let (updates, incomplete) = recalculate_after_edit(&book, &book, &names, &names);
    assert!(incomplete);
    assert!(updates.is_empty());
}

#[test]
fn changing_a_defined_name_recalculates_median_and_its_consumer() {
    let book = workbook_of(&[("S", &[("A2", number(3.0)), ("A3", number(5.0)), ("B1", XlsxCellValue::Formula { expr: "MEDIAN(Source)".into(), cached: Some(Box::new(number(3.0))) }), ("B2", XlsxCellValue::Formula { expr: "B1+1".into(), cached: Some(Box::new(number(4.0))) })])]);
    let name = |expression: &str| XlsxDefinedName { name: "Source".into(), local_sheet: None, expression: expression.into() };
    let before = vec![name("S!$A$2")];
    assert!(recalculate_after_edit(&book, &book, &before, &before).0.is_empty());
    let (changes, incomplete) = recalculate_after_edit(&book, &book, &before, &[name("S!$A$3")]);
    assert!(!incomplete);
    let column = column_index("B").unwrap();
    assert_eq!(changes.iter().map(|cell| (cell.row, cell.col, cell.cached.clone())).collect::<Vec<_>>(), vec![(1, column, Some(number(5.0))), (2, column, Some(number(6.0)))]);
}

#[test]
fn circular_formula_caches_are_kept_only_while_their_dependencies_are_unchanged() {
    let cached = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(number(value))) };
    let before = workbook_of(&[("S", &[("A1", number(1.0)), ("B1", cached("C1+A1", 2.0)), ("C1", cached("B1/2", 1.0)), ("D1", cached("B1+1", 3.0)), ("E1", number(0.0))])]);
    let mut unrelated = before.clone();
    unrelated.sheets[0].cells.iter_mut().find(|cell| Some(cell.col) == column_index("E")).unwrap().value = number(9.0);
    assert_eq!(recalculate_after_edit(&before, &unrelated, &[], &[]), (vec![], false));
    let mut dependent = before.clone();
    dependent.sheets[0].cells.iter_mut().find(|cell| Some(cell.col) == column_index("A")).unwrap().value = number(2.0);
    let (changes, incomplete) = recalculate_after_edit(&before, &dependent, &[], &[]);
    assert!(incomplete);
    let expected = ["B", "C", "D"].map(|column| (column_index(column).unwrap(), None));
    assert_eq!(changes.iter().map(|cell| (cell.col, cell.cached.clone())).collect::<Vec<_>>(), expected);
}

#[test]
fn deeply_chained_unsupported_dependencies_are_conservatively_invalidated() {
    let mut book = XlsxWorkbook::default();
    let first = column_index("A").unwrap();
    let last = column_index("Z").unwrap();
    let mut cells: Vec<_> = (1..=130).map(|row| XlsxCell { row, col: first, value: if row == 130 { number(1.0) } else { XlsxCellValue::Formula { expr: format!("A{}", row + 1), cached: Some(Box::new(number(1.0))) } } }).collect();
    cells.push(XlsxCell { row: 1, col: last, value: XlsxCellValue::Formula { expr: "STDEV(A1)".into(), cached: Some(Box::new(number(1.0))) } });
    book.sheets.push(XlsxSheet { name: "S".into(), cells });
    let (changes, incomplete) = recalculate_after_edit(&book, &book, &[], &[]);
    assert!(incomplete);
    assert!(changes.iter().any(|cell| cell.row == 1 && cell.col == last && cell.cached.is_none()));
}

#[test]
fn sparse_range_dependencies_refresh_only_after_an_inside_edit() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxArrayFormulaRange, affected_array_formulas};
    let input = include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️array-dependencies.json");
    let fixture: serde_json::Value = serde_json::from_str(input).unwrap();
    let sheet = fixture["sheet"].as_str().unwrap();
    let (first, last) = fixture["array"].as_str().unwrap().split_once(':').unwrap();
    let start = cell_of(first, None).unwrap();
    let end = cell_of(last, None).unwrap();
    let mut source: Vec<_> = fixture["before"].as_object().unwrap().iter().map(|(address, value)| (address.as_str(), number(value.as_f64().unwrap()))).collect();
    let cached = fixture["beforeResult"].as_array().unwrap();
    source.push((first, XlsxCellValue::Formula { expr: fixture["formula"].as_str().unwrap().into(), cached: Some(Box::new(number(cached[0].as_f64().unwrap()))) }));
    let mut before = workbook_of(&[(sheet, &source)]);
    for (offset, value) in cached.iter().enumerate().skip(1) {
        before.sheets[0].cells.push(XlsxCell { row: start.row + offset as u32, col: start.col, value: number(value.as_f64().unwrap()) });
    }
    let group = XlsxArrayFormulaRange { sheet: sheet.into(), first_row: start.row, first_col: start.col, last_row: end.row, last_col: end.col, unchanged: true };
    for case in fixture["cases"].as_array().unwrap() {
        let mut after = before.clone();
        let mut cell = cell_of(case["address"].as_str().unwrap(), None).unwrap();
        after.sheets[0].cells.retain(|stored| (stored.row, stored.col) != (cell.row, cell.col));
        if let Some(value) = case["value"].as_f64() {
            cell.value = number(value);
            after.sheets[0].cells.push(cell);
        }
        assert_eq!(affected_array_formulas(&before, &after, &[], &[], std::slice::from_ref(&group)), if case["affected"].as_bool().unwrap() { vec![0] } else { vec![] }, "{}", case["id"]);
    }
}

#[test]
fn affected_array_evaluations_preserve_group_order_and_isolation() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{affected_array_formula_evaluations, affected_array_formulas, evaluate_array_formula_after_edit, XlsxArrayFormulaRange};
    let book = workbook_of(&[("Sheet1", &[("A2", number(1.0)), ("A3", number(5.0)), ("A4", number(3.0)), ("B2", formula("A2:A4*2")), ("D2", formula("SUM(A2:A4)")), ("E2", formula("A2:A4+1"))])]);
    let first = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: false };
    let arrays = [first.clone(), XlsxArrayFormulaRange { first_col: 3, last_col: 3, ..first.clone() }, XlsxArrayFormulaRange { first_col: 4, last_col: 4, ..first }];
    let expected = vec![(0, Some(vec![number(2.0), number(10.0), number(6.0)])), (1, None), (2, Some(vec![number(2.0), number(6.0), number(4.0)]))];
    let previous = affected_array_formulas(&book, &book, &[], &[], &arrays).into_iter().map(|index| (index, evaluate_array_formula_after_edit(&book, &book, &[], &[], &arrays, index))).collect::<Vec<_>>();
    assert_eq!(previous, expected);
    assert_eq!(affected_array_formula_evaluations(&book, &book, &[], &[], &arrays).collect::<Vec<_>>(), expected);
    assert_eq!(affected_array_formula_evaluations(&book, &book, &[], &[], &[]).count(), 0);
}

fn array_evaluation_fixture() -> XlsxWorkbook {
    let mut before = workbook_of(&[("Sheet1", &[("A2", number(1.0)), ("A3", number(2.0)), ("A4", number(3.0)), ("B2", XlsxCellValue::Formula { expr: "A2:A4*2".into(), cached: Some(Box::new(number(2.0))) }), ("B3", number(4.0)), ("B4", number(6.0)), ("C2", XlsxCellValue::Formula { expr: "B3+1".into(), cached: Some(Box::new(number(5.0))) })])]);
    before.shared_strings.clear();
    before
}

#[test]
fn vector_array_limit_refuses_before_allocating_a_large_result() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{evaluate_array_formula_after_edit, XlsxArrayFormulaRange, MAX_ARRAY_FORMULA_CELLS};
    let before = array_evaluation_fixture();
    let oversized = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 2 + MAX_ARRAY_FORMULA_CELLS as u32, last_col: 1, unchanged: true };
    assert!(evaluate_array_formula_after_edit(&before, &before, &[], &[], &[oversized], 0).is_none());
}

#[test]
fn array_evaluator_refuses_partial_shapes_and_unsupported_or_recursive_expressions() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{evaluate_array_formula_after_edit, XlsxArrayFormulaRange};
    let before = array_evaluation_fixture();
    let group = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: true };
    for formula in ["A2:A3*2", "A2:A4+SUM(A2:A4)", "A2:A4*B2:B4"] {
        let mut after = before.clone();
        if let XlsxCellValue::Formula { expr, .. } = &mut after.sheets[0].cells[3].value { *expr = formula.into(); }
        assert!(evaluate_array_formula_after_edit(&before, &after, &[], &[], &[group.clone()], 0).is_none(), "{formula}");
    }
}

#[test]
fn a_scalar_array_formula_broadcasts_to_the_rectangle() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{evaluate_array_formula_after_edit, XlsxArrayFormulaRange};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../✏️editor/🧪️tests/🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let before = array_evaluation_fixture();
    let mut after = before.clone();
    let XlsxCellValue::Formula { expr, .. } = &mut after.sheets[0].cells[3].value else { panic!("missing array formula anchor") };
    *expr = fixture["formula"].as_str().unwrap().strip_prefix('=').unwrap().to_owned();
    let group = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: false };
    let expected = fixture["constantCachedValues"].as_array().unwrap().iter().map(|value| number(value.as_f64().unwrap())).collect();
    assert_eq!(evaluate_array_formula_after_edit(&before, &after, &[], &[], &[group], 0), Some(expected));
}

#[test]
fn round_extreme_precision_matches_independent_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔢️round-extremes.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let expression = case["expression"].as_str().unwrap();
        assert_eq!(evaluate(expression), number(case["expected"].as_f64().unwrap()), "{expression}");
    }
}

#[path = "../🦀️.rs"]
mod array_calculation_laws;

#[test]
fn calculation_cursor_matches_cold_calculation_and_independent_fixtures() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxCalculationCursor, XlsxCalculationIndex, XlsxCalculationStep, XlsxArrayFormulaRange, affected_array_formula_evaluations};
    let input = include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔣️.json");
    let fixture: serde_json::Value = serde_json::from_str(input).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let book = fixture_workbook(case);
        let expected = recalculate_after_edit(&book, &book, &[], &[]);
        let mut index = XlsxCalculationIndex::new(&book, &book);
        while !index.is_complete() { index.advance(); }
        let mut cursor = XlsxCalculationCursor::after_edit(index, &[], &[], &[], &[], false).unwrap();
        let mut updates = Vec::new();
        let mut incomplete = false;
        loop {
            match cursor.advance() {
                XlsxCalculationStep::Scalar { update, incomplete: missing } => { updates.extend(update); incomplete |= missing; }
                XlsxCalculationStep::Skipped => {},
                XlsxCalculationStep::Complete => break,
                _ => panic!("scalar cursor returned an array"),
            }
        }
        assert_eq!((updates, incomplete), expected, "{}", case["id"]);
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../✏️editor/🧪️tests/🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let before = array_evaluation_fixture();
    let mut after = before.clone();
    let XlsxCellValue::Formula { expr, .. } = &mut after.sheets[0].cells[3].value else { panic!("missing array anchor") };
    *expr = fixture["formula"].as_str().unwrap().strip_prefix('=').unwrap().to_owned();
    let group = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: false };
    let groups = [group];
    let expected = affected_array_formula_evaluations(&before, &after, &[], &[], &groups).collect::<Vec<_>>();
    let mut index = XlsxCalculationIndex::new(&before, &after);
    while !index.is_complete() { index.advance(); }
    let mut cursor = XlsxCalculationCursor::after_edit(index, &[], &[], &groups, &[], true).unwrap();
    let mut actual = Vec::new();
    loop {
        match cursor.advance() {
            XlsxCalculationStep::Array { index, cache } => actual.push((index, cache)),
            XlsxCalculationStep::Skipped => {},
            XlsxCalculationStep::Complete => break,
            _ => panic!("array cursor returned a scalar"),
        }
    }
    assert_eq!(actual, expected);
    let cache = fixture["constantCachedValues"].as_array().unwrap().iter().map(|value| number(value.as_f64().unwrap())).collect::<Vec<_>>();
    assert_eq!(actual, vec![(0, Some(cache))]);
}

#[test]
fn countblank_matches_independent_sparse_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️countblank.json"));
}

#[test]
fn countblank_refreshes_dependents_and_propagates_unresolved_values() {
    let cached = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(number(value))) };
    let before = workbook_of(&[("S", &[("A1", number(0.0)), ("B1", cached("COUNTBLANK(A1:A3)", 2.0)), ("C1", cached("B1*2", 4.0))])]);
    let mut after = before.clone();
    after.sheets[0].cells[0].value = XlsxCellValue::InlineString(String::new());
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert_eq!(updates.iter().map(|cell| cell.cached.clone()).collect::<Vec<_>>(), vec![Some(number(3.0)), Some(number(6.0))]);
    after.sheets[0].cells[0].value = formula("NOPE(1)");
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(incomplete);
    assert!(updates.iter().any(|cell| cell.col == 1 && cell.cached.is_none()));
    assert!(updates.iter().any(|cell| cell.col == 2 && cell.cached.is_none()));
}

#[test]
fn countblank_respects_array_cache_ownership() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{recalculate_after_edit_with_refreshed_arrays, XlsxArrayFormulaRange};
    let cached = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(value)) };
    let book = workbook_of(&[("S", &[("B2", cached("\"\"", XlsxCellValue::InlineString(String::new()))), ("B3", number(0.0)), ("B4", number(7.0)), ("C1", cached("COUNTBLANK(B2:B4)", number(9.0)))])]);
    let mut group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: true };
    let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&book, &book, &[], &[], &[group.clone()], &[]);
    assert!(!incomplete && affected.is_empty());
    assert_eq!(updates.iter().find(|cell| cell.col == 2).unwrap().cached, Some(number(1.0)));
    group.unchanged = false;
    let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&book, &book, &[], &[], &[group], &[]);
    assert!(incomplete && affected == vec![0]);
    assert_eq!(updates.iter().find(|cell| cell.col == 2).unwrap().cached, None);
}

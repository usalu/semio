use semio_s_artifact_stdio_xlsx_base_calculation::{plan_spill, recalculate_after_edit, recalculate_workbook, XlsxSpillPlan};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::workbook::XlsxDefinedName, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}, vocabulary::column_index};

fn cell_of(reference: &str, _: Option<String>) -> Option<XlsxCell> {
    let letters = reference.trim_end_matches(|character: char| character.is_ascii_digit());
    Some(XlsxCell { row: reference[letters.len()..].parse().ok()?, col: column_index(letters)?, value: XlsxCellValue::Empty })
}

fn workbook_of(sheets: &[(&str, &[(&str, XlsxCellValue)])]) -> XlsxWorkbook {
    XlsxWorkbook { date_1904: false,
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
    workbook.date_1904 = case["date1904"].as_bool().unwrap_or(false);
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
fn lookup_and_sheet_functions_match_workbook_fixtures() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/legacy-lookup.json"));
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/sheet-info.json"));
}

#[test]
fn formula_recalculation_fixture_matches_the_independent_formulas_library() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔣️.json"));
}

#[test]
fn criteria_aggregates_match_sparse_workbook_fixtures() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/criteria-aggregates.json"));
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
                arrays.push(XlsxArrayFormulaRange { sheet: output.name.clone(), first_row: first.row, first_col: first.col, last_row: last.row, last_col: last.col, unchanged: false, dynamic: false });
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
    let group = XlsxArrayFormulaRange { sheet: sheet.into(), first_row: start.row, first_col: start.col, last_row: end.row, last_col: end.col, unchanged: true, dynamic: false };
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
    let first = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: false, dynamic: false };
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
    let oversized = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 2 + MAX_ARRAY_FORMULA_CELLS as u32, last_col: 1, unchanged: true, dynamic: false };
    assert!(evaluate_array_formula_after_edit(&before, &before, &[], &[], &[oversized], 0).is_none());
}

#[test]
fn array_evaluator_refuses_partial_shapes_and_unsupported_or_recursive_expressions() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{evaluate_array_formula_after_edit, XlsxArrayFormulaRange};
    let before = array_evaluation_fixture();
    let group = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: true, dynamic: false };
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
    let group = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: false, dynamic: false };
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
    let group = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: false, dynamic: false };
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
    let mut group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: true, dynamic: false };
    let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&book, &book, &[], &[], &[group.clone()], &[], None);
    assert!(!incomplete && affected.is_empty());
    assert_eq!(updates.iter().find(|cell| cell.col == 2).unwrap().cached, Some(number(1.0)));
    group.unchanged = false;
    let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&book, &book, &[], &[], &[group], &[], None);
    assert!(incomplete && affected == vec![0]);
    assert_eq!(updates.iter().find(|cell| cell.col == 2).unwrap().cached, None);
}

#[test]
fn worksheet_completion_uses_the_canonical_calculation_roster() {
    use semio_s_artifact_stdio_xlsx_base_calculation::worksheet_function_names;
    let catalog: serde_json::Value = serde_json::from_str(include_str!("../../🎛️functions/🔣️.json")).unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🎛️functions/🧪️tests/capabilities.json")).unwrap();
    let names = worksheet_function_names().collect::<Vec<_>>();
    assert_eq!(names, catalog.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>());
    for row in cases.as_array().unwrap() {
        assert_eq!(names.contains(&row["name"].as_str().unwrap()), row["missing"] != true);
    }
}

#[test]
fn spreadsheetml_storage_prefixes_dispatch_only_function_calls() {
    use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::{Expr, parse_formula};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🎛️functions/🧪️tests/prefixes.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let expression = row["expression"].as_str().unwrap();
        let (kind, actual) = match parse_formula(expression).unwrap() {
            Expr::Call(name, _) => ("call", name),
            Expr::Name(name) => ("definedName", name),
            Expr::Str(text) => ("text", text),
            unexpected => panic!("{expression}: {unexpected:?}"),
        };
        assert_eq!(actual, row[kind].as_str().unwrap(), "{expression}");
    }
}

#[test]
fn exact_lookups_match_the_spreadsheet_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔎️lookup.json"));
}

#[test]
fn hypergeometric_probabilities_match_independent_tails() {
    let source = include_str!("../../🎛️functions/🧪️tests/hypergeometric.json");
    for row in serde_json::from_str::<Vec<serde_json::Value>>(source).unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let actual = evaluate(expression);
        if let Some(expected) = row["result"].as_f64() {
            let XlsxCellValue::Number(actual) = actual else { panic!("{expression}: {actual:?}") };
            assert!((actual - expected).abs() <= 2e-10 * expected.abs(), "{expression}: {actual} != {expected}");
        } else {
            assert_eq!(actual, XlsxCellValue::Error(row["result"].as_str().unwrap().into()), "{expression}");
        }
    }
}

#[test]
fn complex_transcendentals_preserve_components_and_excel_errors() {
    let source = include_str!("../../🎛️functions/🧪️tests/complex-transcendentals.json");
    for row in serde_json::from_str::<Vec<serde_json::Value>>(source).unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let actual = evaluate(expression);
        if let Some(expected) = row["result"].as_f64() {
            let XlsxCellValue::Number(actual) = actual else { panic!("{expression}: {actual:?}") };
            assert!((actual - expected).abs() <= 1e-12 * expected.abs().max(1.0), "{expression}");
        } else {
            let expected = row["result"].as_str().unwrap();
            let expected = if expected.starts_with('#') { XlsxCellValue::Error(expected.into()) } else { XlsxCellValue::InlineString(expected.into()) };
            assert_eq!(actual, expected, "{expression}");
        }
    }
}

#[test]
fn numeric_and_financial_functions_agree_with_the_independent_worksheet_oracle() {
    let fixtures = [include_str!("../../🎛️functions/🧪️tests/numeric-cases.json"), include_str!("../../🎛️functions/🧪️tests/extended-numeric-cases.json"), include_str!("../../🎛️functions/🧪️tests/financial-cases.json"), include_str!("../../🎛️functions/🧪️tests/financial-schedules.json"), include_str!("../../🎛️functions/🧪️tests/business-days.json"), include_str!("../../🎛️functions/🧪️tests/scalar-math-more.json"), include_str!("../../🎛️functions/🧪️tests/date-intervals.json"), include_str!("../../🎛️functions/🧪️tests/series-and-pairs.json"), include_str!("../../🎛️functions/🧪️tests/cash-flow.json"), include_str!("../../🎛️functions/🧪️tests/discounted-security.json"), include_str!("../../🎛️functions/🧪️tests/date-time-text.json"), include_str!("../../🎛️functions/🧪️tests/variable-depreciation.json"), include_str!("../../🎛️functions/🧪️tests/probability-table.json"), include_str!("../../🎛️functions/🧪️tests/hypothesis.json")];
    let cases: Vec<serde_json::Value> = fixtures.iter().flat_map(|fixture| serde_json::from_str::<Vec<serde_json::Value>>(fixture).unwrap()).collect();
    for row in cases {
        let expression = row["formula"].as_str().unwrap();
        let actual = evaluate(expression);
        if let Some(expected) = row["result"].as_f64() {
            let XlsxCellValue::Number(actual) = actual else { panic!("{expression}: {actual:?}") };
            assert!((actual - expected).abs() <= 1e-12 * expected.abs().max(1.0), "{expression}: {actual}, {expected}");
        } else {
            assert_eq!(actual, XlsxCellValue::Error(row["result"].as_str().unwrap().into()), "{expression}");
        }
    }
}

#[test]
fn conversions_preserve_tiny_factors_and_affine_units() {
    let source = include_str!("../../🎛️functions/🧪️tests/conversions.json");
    for row in serde_json::from_str::<Vec<serde_json::Value>>(source).unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let actual = evaluate(expression);
        if let Some(expected) = row["result"].as_f64() {
            let XlsxCellValue::Number(actual) = actual else { panic!("{expression}: {actual:?}") };
            let tolerance = if expected == 0.0 { 1e-12 } else { expected.abs() * 1e-12 };
            assert!((actual - expected).abs() <= tolerance, "{expression}: {actual}, {expected}");
        } else {
            assert_eq!(actual, XlsxCellValue::Error(row["result"].as_str().unwrap().into()), "{expression}");
        }
    }
}

#[test]
fn exact_lookup_recalculates_when_return_cells_change() {
    let before = workbook_of(&[("S", &[("A1", XlsxCellValue::InlineString("key".into())), ("B1", number(1.0)), ("C1", XlsxCellValue::Formula { expr: "VLOOKUP(\"key\",A1:B1,2,FALSE)".into(), cached: Some(Box::new(number(1.0))) })])]);
    let after = workbook_of(&[("S", &[("A1", XlsxCellValue::InlineString("key".into())), ("B1", number(2.0)), ("C1", XlsxCellValue::Formula { expr: "VLOOKUP(\"key\",A1:B1,2,FALSE)".into(), cached: Some(Box::new(number(1.0))) })])]);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 2 && update.cached == Some(number(2.0))));
}

#[test]
fn text_functions_agree_with_the_independent_worksheet_oracle() {
    let fixtures = [include_str!("../../🎛️functions/🧪️tests/text-cases.json"), include_str!("../../🎛️functions/🧪️tests/extended-text-cases.json"), include_str!("../../🎛️functions/🧪️tests/search-numbers.json"), include_str!("../../🎛️functions/🧪️tests/roman-numbers.json"), include_str!("../../🎛️functions/🧪️tests/array-text.json")];
    let cases: Vec<serde_json::Value> = fixtures.iter().flat_map(|fixture| serde_json::from_str::<Vec<serde_json::Value>>(fixture).unwrap()).collect();
    for row in cases {
        let expression = row["formula"].as_str().unwrap();
        let expected = match &row["result"] {
            serde_json::Value::String(value) if matches!(value.as_str(), "#VALUE!" | "#N/A") => XlsxCellValue::Error(value.clone()),
            serde_json::Value::String(value) => XlsxCellValue::InlineString(value.clone()),
            serde_json::Value::Number(value) => number(value.as_f64().unwrap()),
            serde_json::Value::Bool(value) => XlsxCellValue::Boolean(*value),
            value => panic!("invalid worksheet fixture result {value}"),
        };
        assert_eq!(evaluate(expression), expected, "{expression}");
    }
}

#[test]
fn statistics_agree_with_the_independent_worksheet_oracle() {
    let cases = [
        include_str!("../../🎛️functions/🧪️tests/statistics-cases.json"),
        include_str!("../../🎛️functions/🧪️tests/ordered-statistics.json"),
        include_str!("../../🎛️functions/🧪️tests/coerced-statistics.json"),
        include_str!("../../🎛️functions/🧪️tests/distribution-ranks.json"),
    ];
    let cases = cases.into_iter().flat_map(|source| serde_json::from_str::<Vec<serde_json::Value>>(source).unwrap());
    for row in cases {
        let expression = row["formula"].as_str().unwrap();
        let actual = evaluate(expression);
        if let Some(expected) = row["result"].as_f64() {
            let XlsxCellValue::Number(actual) = actual else { panic!("{expression}: {actual:?}") };
            assert!((actual - expected).abs() <= 1e-12 * expected.abs().max(1.0), "{expression}: {actual}, {expected}");
        } else {
            assert_eq!(actual, XlsxCellValue::Error(row["result"].as_str().unwrap().into()), "{expression}");
        }
    }
}

#[test]
fn logical_functions_agree_with_the_independent_worksheet_oracle() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🎛️functions/🧪️tests/logical-cases.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let expected = match &row["result"] {
            serde_json::Value::String(value) => XlsxCellValue::Error(value.clone()),
            serde_json::Value::Number(value) => number(value.as_f64().unwrap()),
            serde_json::Value::Bool(value) => XlsxCellValue::Boolean(*value),
            value => panic!("invalid worksheet fixture result {value}"),
        };
        assert_eq!(evaluate(expression), expected, "{expression}");
    }
}

#[test]
fn time_functions_match_the_independent_spreadsheet_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🕰️time.json"));
}

#[test]
fn shaped_array_functions_agree_with_the_independent_worksheet_oracle() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxArrayFormulaRange, evaluate_array_formula_after_edit};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🎛️functions/🧪️tests/shape-cases.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let expression = case["formula"].as_str().unwrap();
        let rows = case["result"].as_array().unwrap();
        let width = rows[0].as_array().unwrap().len();
        let expected = rows.iter().flat_map(|row| row.as_array().unwrap()).map(|value| {
            value.as_f64().map_or_else(|| XlsxCellValue::Error(value.as_str().unwrap().into()), number)
        }).collect::<Vec<_>>();
        let mut result = cell_of("D1", None).unwrap();
        result.value = formula(expression);
        let target = XlsxArrayFormulaRange {
            sheet: "S".into(), first_row: 1, last_row: rows.len() as u32,
            first_col: result.col, last_col: result.col + width as u32 - 1, unchanged: false,
            dynamic: false,
        };
        let mut book = workbook_of(&[("S", &[("A1", number(1.0)), ("B1", number(2.0)), ("A2", number(3.0)),
            ("B2", number(4.0)), ("A3", number(5.0)), ("B3", number(6.0))])]);
        book.sheets[0].cells.push(result);
        assert_eq!(evaluate_array_formula_after_edit(&book, &book, &[], &[], &[target], 0), Some(expected), "{expression}");
    }
}

#[test]
fn engineering_functions_agree_with_the_independent_worksheet_oracle() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🎛️functions/🧪️tests/engineering-cases.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let expected = match &row["result"] {
            serde_json::Value::String(value) if value.starts_with('#') => XlsxCellValue::Error(value.clone()),
            serde_json::Value::String(value) => XlsxCellValue::InlineString(value.clone()),
            serde_json::Value::Number(value) => number(value.as_f64().unwrap()),
            value => panic!("invalid worksheet fixture result {value}"),
        };
        assert_eq!(evaluate(expression), expected, "{expression}");
    }
}

#[test]
fn workbook_epoch_round_trips_and_invalidates_calendar_caches() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    let mut before = workbook_of(&[("S", &[("A1", XlsxCellValue::Formula { expr: "YEAR(0)".into(), cached: Some(Box::new(number(1900.0))) })])]);
    let mut after = before.clone();
    after.date_1904 = true;
    assert!(build_minimal_xlsx(after.clone()).project_workbook().unwrap().date_1904);
    assert!(!build_minimal_xlsx(before.clone()).project_workbook().unwrap().date_1904);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.cached == Some(number(1904.0))));
    before.date_1904 = true;
    assert!(recalculate_after_edit(&before, &after, &[], &[]).0.is_empty());
}

#[test]
fn additional_information_functions_match_the_spreadsheet_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔍️information-extra.json"));
}

#[test]
fn modern_array_errors_propagate_to_scalar_dependents() {
    let workbook = workbook_of(&[("S", &[("A1", XlsxCellValue::Error("#CALC!".into())),
        ("A2", XlsxCellValue::Error("#SPILL!".into())), ("B1", formula("IFERROR(A1,1)")),
        ("B2", formula("IFERROR(A2,2)"))])]);
    assert_eq!(recalculate_workbook(&workbook).into_iter().map(|cell| cell.cached).collect::<Vec<_>>(),
        vec![number(1.0), number(2.0)]);
}

#[test]
fn formula_text_recalculates_when_formula_changes_without_value_change() {
    let source = |expr: &str| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(number(3.0))) };
    let observer = XlsxCellValue::Formula { expr: "FORMULATEXT(A1)".into(), cached: Some(Box::new(XlsxCellValue::InlineString("=1+2".into()))) };
    let before = workbook_of(&[("S", &[("A1", source("1+2")), ("B1", observer.clone())])]);
    let after = workbook_of(&[("S", &[("A1", source("2+1")), ("B1", observer)])]);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 1 && update.cached == Some(XlsxCellValue::InlineString("=2+1".into()))));
}

#[test]
fn database_functions_match_the_independent_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🗃️database.json"));
}

#[test]
fn workbook_formula_parser_bounds_user_supplied_recursion() {
    use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::parse_formula;
    assert!(parse_formula(&"(".repeat(4096)).is_none());
    assert!(parse_formula(&format!("{}1", "+".repeat(4096))).is_none());
    assert!(parse_formula(&format!("{}1", "1+".repeat(4096))).is_none());
    assert!(parse_formula(&format!("{}1{}", "(".repeat(64), ")".repeat(64))).is_some());
}

#[test]
fn database_criteria_edits_invalidate_cached_aggregates() {
    let text = |value: &str| XlsxCellValue::InlineString(value.into());
    let cached = XlsxCellValue::Formula { expr: "DSUM(A1:B3,\"Value\",D1:D2)".into(), cached: Some(Box::new(number(1.0))) };
    let build = |criterion| workbook_of(&[("S", &[("A1", text("Name")), ("B1", text("Value")), ("A2", text("a")), ("B2", number(1.0)), ("A3", text("b")), ("B3", number(2.0)), ("D1", text("Name")), ("D2", text(criterion)), ("F1", cached.clone())])]);
    let (updates, incomplete) = recalculate_after_edit(&build("a"), &build("b"), &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 5 && update.cached == Some(number(2.0))));
}

#[test]
fn let_binds_values_references_and_nested_shadowing() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🎛️functions/🧪️tests/let-cases.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let value = &row["result"];
        let expected = value.as_bool().map_or_else(|| number(value.as_f64().unwrap()), XlsxCellValue::Boolean);
        assert_eq!(evaluate(expression), expected, "{expression}");
    }
}

#[test]
fn editor_formula_spellings_roundtrip_with_workbook_function_prefixes() {
    use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::{formula_editor_expression, workbook_storage_formula};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🎛️functions/🧪️tests/storage-cases.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let editor = row["editor"].as_str().unwrap();
        let storage = row["stored"].as_str().unwrap();
        assert_eq!(workbook_storage_formula(editor), storage);
        assert_eq!(formula_editor_expression(storage), editor);
        assert_eq!(workbook_storage_formula(storage), storage);
    }
}

#[test]
fn complex_engineering_matches_spreadsheet_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧲️complex.json"));
    assert_eq!(evaluate("IMSQRT(-4)"), XlsxCellValue::Empty);
}

#[test]
fn complex_reference_edits_invalidate_cached_results() {
    let source = |text: &str| XlsxCellValue::InlineString(text.into());
    let formula = XlsxCellValue::Formula { expr: "IMREAL(A1)".into(), cached: Some(Box::new(number(3.0))) };
    let before = workbook_of(&[("S", &[("A1", source("3+4i")), ("B1", formula.clone())])]);
    let after = workbook_of(&[("S", &[("A1", source("5+4i")), ("B1", formula)])]);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 1 && update.cached == Some(number(5.0))));
}

#[test]
fn paired_statistics_match_the_independent_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📈️paired-statistics.json"));
}

#[test]
fn paired_statistics_source_edits_invalidate_cache() {
    let cached = XlsxCellValue::Formula { expr: "SLOPE(B1:B2,A1:A2)".into(), cached: Some(Box::new(number(2.0))) };
    let before = workbook_of(&[("S", &[("A1", number(1.0)), ("A2", number(2.0)), ("B1", number(2.0)), ("B2", number(4.0)), ("D1", cached.clone())])]);
    let after = workbook_of(&[("S", &[("A1", number(1.0)), ("A2", number(2.0)), ("B1", number(2.0)), ("B2", number(6.0)), ("D1", cached)])]);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 3 && update.cached == Some(number(4.0))));
}

#[test]
fn rectangular_literal_grammar_and_scalar_aggregates() {
    use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::{parse_formula, Expr};
    let input = include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧱️array-literals.json");
    let fixture: serde_json::Value = serde_json::from_str(input).unwrap();
    for case in fixture["grammar"].as_array().unwrap() {
        let parsed = parse_formula(case["formula"].as_str().unwrap());
        if case["valid"].as_bool().unwrap() {
            let Some(Expr::Array { rows, cols, values }) = parsed else { panic!("{}", case["formula"]); };
            assert_eq!((rows, cols, values.len()), (case["rows"].as_u64().unwrap() as usize, case["cols"].as_u64().unwrap() as usize, rows * cols));
        } else { assert!(parsed.is_none(), "{}", case["formula"]); }
    }
    let too_large = format!("{{{}}}", vec!["1"; 1025].join(","));
    assert!(parse_formula(&too_large).is_none());
    assert_formula_fixture(&fixture["scalar"].to_string());
}

#[test]
fn array_literals_preserve_following_reference_dependencies() {
    let cached = XlsxCellValue::Formula { expr: "SUM({1,2},B1)".into(), cached: Some(Box::new(number(8.0))) };
    let before = workbook_of(&[("S", &[("B1", number(5.0)), ("C1", cached.clone())])]);
    let after = workbook_of(&[("S", &[("B1", number(7.0)), ("C1", cached)])]);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 2 && update.cached == Some(number(10.0))));
}

#[test]
fn matrix_determinants_match_fixture() {
    let input = include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📐️matrix.json");
    let fixture: serde_json::Value = serde_json::from_str(input).unwrap();
    assert_formula_fixture(&fixture["scalar"].to_string());
}

#[test]
fn determinant_source_edits_invalidate_cache() {
    let cached = XlsxCellValue::Formula { expr: "MDETERM(A1:B2)".into(), cached: Some(Box::new(number(-2.0))) };
    let build = |value| workbook_of(&[("S", &[("A1", number(1.0)), ("B1", number(2.0)), ("A2", number(3.0)), ("B2", number(value)), ("D1", cached.clone())])]);
    let (updates, incomplete) = recalculate_after_edit(&build(4.0), &build(5.0), &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 3 && update.cached.as_ref().is_some_and(|value| matches!(value, XlsxCellValue::Number(n) if (n + 1.0).abs() < 1e-9))));
}

#[test]
fn lambda_fixture_captures_lexical_values() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/λ️lambda.json"));
}

#[test]
fn lambda_references_in_body_and_arguments_invalidate_caches() {
    let cached = XlsxCellValue::Formula { expr: "LAMBDA(x,x+A1)(B1)".into(), cached: Some(Box::new(number(5.0))) };
    let build = |a,b| workbook_of(&[("S", &[("A1", number(a)), ("B1", number(b)), ("D1", cached.clone())])]);
    for (a,b,expected) in [(4.0,3.0,7.0),(2.0,6.0,8.0)] {
        let (updates, incomplete) = recalculate_after_edit(&build(2.0,3.0), &build(a,b), &[], &[]);
        assert!(!incomplete);
        assert!(updates.iter().any(|update| update.col == 3 && update.cached == Some(number(expected))));
    }
}

#[test]
fn let_bound_lambda_reference_arguments_invalidate_caches() {
    let cached = XlsxCellValue::Formula { expr: "LET(f,LAMBDA(x,x+A1),f(B1))".into(), cached: Some(Box::new(number(5.0))) };
    let build = |b| workbook_of(&[("S", &[("A1", number(2.0)), ("B1", number(b)), ("D1", cached.clone())])]);
    let (updates, incomplete) = recalculate_after_edit(&build(3.0), &build(6.0), &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 3 && update.cached == Some(number(8.0))));
}

#[test]
fn lambda_depth_and_parameter_names_are_bounded() {
    let mut expression = "1".to_owned();
    for _ in 0..40 { expression = format!("LAMBDA(x,x)({expression})"); }
    assert_eq!(evaluate(&expression), XlsxCellValue::Error("#NUM!".into()));
    assert_eq!(evaluate("LAMBDA(x.y,x.y)(1)"), XlsxCellValue::Error("#VALUE!".into()));
}

#[test]
fn reduce_matches_higher_order_fixture() {
    let input = include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧑‍🔬️higher-order.json");
    let fixture: serde_json::Value = serde_json::from_str(input).unwrap();
    assert_formula_fixture(&fixture["scalar"].to_string());
}

#[test]
fn omitted_lambda_branch_keeps_referenced_formula_dependencies() {
    let input = |value| XlsxCellValue::Formula { expr: format!("{value}+1"), cached: Some(Box::new(number(value + 1.0))) };
    let cached = XlsxCellValue::Formula { expr: "LAMBDA(x,y,IF(ISOMITTED(y),A1,B1))(1,)".into(), cached: Some(Box::new(number(3.0))) };
    let build = |value| workbook_of(&[("S", &[("A1", input(value)), ("B1", number(5.0)), ("D1", cached.clone())])]);
    let (updates, incomplete) = recalculate_after_edit(&build(2.0), &build(6.0), &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 3 && update.cached == Some(number(7.0))));
}

#[test]
fn dynamic_references_match_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧭️dynamic-reference.json"));
}

#[test]
fn dynamic_reference_changes_invalidate_formula_caches() {
    let cached = |expr: &str| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(number(3.0))) };
    let build = |target, text: &str| workbook_of(&[("S", &[("A1", number(0.0)), ("A2", number(target)), ("B1", XlsxCellValue::InlineString(text.into())), ("C1", number(8.0)), ("D1", cached("OFFSET(A1,1,0)")), ("E1", cached("INDIRECT(B1)"))])]);
    let before = build(3.0, "A2");
    let changed_target = build(7.0, "A2");
    let (updates, incomplete) = recalculate_after_edit(&before, &changed_target, &[], &[]);
    assert!(!incomplete);
    for col in [3,4] { assert!(updates.iter().any(|update| update.col == col && update.cached == Some(number(7.0)))); }
    let changed_address = build(3.0, "C1");
    let (updates, incomplete) = recalculate_after_edit(&before, &changed_address, &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 4 && update.cached == Some(number(8.0))));
}

#[test]
fn offset_does_not_read_its_reference_anchor() {
    let book = workbook_of(&[("S", &[("A1", formula("OFFSET(A1,1,0)")), ("A2", number(4.0))])]);
    let updates = recalculate_workbook(&book);
    assert!(updates.iter().any(|update| update.col == 0 && update.row == 1 && update.cached == number(4.0)));
}

#[test]
fn r1c1_reference_resize_and_cross_sheet_edits_invalidate_cache() {
    let cached = |expr: &str, value| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(number(value))) };
    let build = |reference: &str, remote| workbook_of(&[
        ("S", &[("A1", number(1.0)), ("A2", number(2.0)), ("A3", number(3.0)), ("C1", XlsxCellValue::InlineString(reference.into())), ("D1", cached("SUM(INDIRECT(C1,FALSE))", 3.0)), ("E1", cached("INDIRECT(\"'Other'!R1C1\",FALSE)", 10.0))]),
        ("Other", &[("A1", number(remote))]),
    ]);
    let before = build("R1C1:R2C1", 10.0);
    let after = build("R1C1:R3C1", 11.0);
    let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.sheet == "S" && update.col == 3 && update.cached == Some(number(6.0))));
    assert!(updates.iter().any(|update| update.sheet == "S" && update.col == 4 && update.cached == Some(number(11.0))));
}

#[test]
fn coupon_schedule_matches_epoch_and_day_count_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🎟️coupons.json"));
}

#[test]
fn coupon_source_edits_invalidate_cached_date() {
    let cached = XlsxCellValue::Formula { expr: "COUPNCD(A1,B1,2,1)".into(), cached: Some(Box::new(number(45351.0))) };
    let build = |settlement| workbook_of(&[("S", &[("A1", number(settlement)), ("B1", number(45900.0)), ("D1", cached.clone())])]);
    let (updates, incomplete) = recalculate_after_edit(&build(45306.0), &build(45352.0), &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 3 && update.cached == Some(number(45535.0))));
}

#[test]
fn coupon_valuation_matches_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/💵️coupon-valuation.json"));
}

#[test]
fn coupon_price_updates_when_yield_changes() {
    let cached = XlsxCellValue::Formula { expr: "PRICE(45352,46082,0.06,A1,100,2,1)".into(), cached: Some(Box::new(number(96.37010477574313))) };
    let build = |yield_rate| workbook_of(&[("S", &[("A1", number(yield_rate)), ("C1", cached.clone())])]);
    let (updates, incomplete) = recalculate_after_edit(&build(0.08), &build(0.06), &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 2 && update.cached.as_ref().is_some_and(|value| matches!(value, XlsxCellValue::Number(n) if (n - 100.0).abs() < 1e-9))));
}

#[test]
fn coupon_yield_matches_fixture() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/💹️yield.json"));
}

#[test]
fn coupon_yield_updates_when_price_changes() {
    let cached = XlsxCellValue::Formula { expr: "YIELD(45352,46082,0.06,A1,100,2,1)".into(), cached: Some(Box::new(number(0.08))) };
    let build = |price| workbook_of(&[("S", &[("A1", number(price)), ("C1", cached.clone())])]);
    let (updates, incomplete) = recalculate_after_edit(&build(96.37010477574313), &build(100.0), &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 2 && update.cached.as_ref().is_some_and(|value| matches!(value, XlsxCellValue::Number(n) if (n - 0.06).abs() < 1e-9))));
}

#[test]
fn maturity_security_and_accrual_match_fixtures() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧾️maturity-security.json"));
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🪙️accrintm.json"));
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/💵️accrint.json"));
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🪙️amortization.json"));
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🎟️odd-last.json"));
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🎟️odd-first.json"));
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/💶️euroconvert.json"));
}

#[test]
fn maturity_security_rejects_unverified_late_issue() {
    assert_eq!(evaluate("PRICEMAT(DATE(2024,1,1),DATE(2025,1,1),DATE(2024,2,1),0.06,0.07,1)"), XlsxCellValue::Empty);
}

#[test]
fn accrintm_recalculates_when_rate_changes() {
    let cached = XlsxCellValue::Formula { expr: "ACCRINTM(39539,39614,A1,1000,3)".into(), cached: Some(Box::new(number(20.54794520547945))) };
    let build = |rate| workbook_of(&[("S", &[("A1", number(rate)), ("C1", cached.clone())])]);
    let (updates, incomplete) = recalculate_after_edit(&build(0.1), &build(0.2), &[], &[]);
    assert!(!incomplete);
    assert!(updates.iter().any(|update| update.col == 2 && update.cached.as_ref().is_some_and(|value| matches!(value, XlsxCellValue::Number(n) if (n - 41.0958904109589).abs() < 1e-9))));
}

#[test]
fn worksheet_text_reference_and_rounding_match_fixtures() {
    let sources = [
        include_str!("../../🎛️functions/🧪️tests/cell-round-url.json"),
        include_str!("../../🎛️functions/🧪️tests/bahttext.json"),
    ];
    for row in sources.into_iter().flat_map(|source| serde_json::from_str::<Vec<serde_json::Value>>(source).unwrap()) {
        let expression = row["formula"].as_str().unwrap();
        let actual = evaluate(expression);
        if let Some(expected) = row["result"].as_f64() {
            let XlsxCellValue::Number(actual) = actual else { panic!("{expression}: {actual:?}") };
            assert!((actual - expected).abs() <= 1e-12 * expected.abs().max(1.0), "{expression}: {actual} != {expected}");
        } else {
            let expected = row["result"].as_str().unwrap();
            let expected = if expected.starts_with('#') { XlsxCellValue::Error(expected.into()) } else { XlsxCellValue::InlineString(expected.into()) };
            assert_eq!(actual, expected, "{expression}");
        }
    }
}

#[test]
fn spill_reference_storage_round_trips_excel_formulas() {
    use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::{formula_editor_expression, workbook_storage_formula};
    let fixtures = [
        include_str!("../../../🗣️vocabulary/🧮️formula/📦️storage/spill-references.json"),
        include_str!("../../../🗣️vocabulary/🧮️formula/📦️storage/eta-references.json"),
    ];
    for [editor, stored] in fixtures.into_iter().flat_map(|fixture| serde_json::from_str::<Vec<[String; 2]>>(fixture).unwrap()) {
        assert_eq!(workbook_storage_formula(&editor), stored);
        assert_eq!(formula_editor_expression(&stored), editor);
    }
}

#[test]
fn spill_references_use_only_the_refreshed_array_owner() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{recalculate_after_edit_with_refreshed_arrays, XlsxArrayFormulaRange};
    let source = include_str!("../../🎛️functions/🧪️tests/spill-reference-results.json");
    for row in serde_json::from_str::<Vec<serde_json::Value>>(source).unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let anchor = XlsxCellValue::Formula { expr: "SEQUENCE(2,3)".into(), cached: Some(Box::new(number(1.0))) };
        let book = workbook_of(&[("S", &[("B2", anchor), ("C2", number(2.0)), ("D2", number(3.0)), ("B3", number(4.0)), ("C3", number(5.0)), ("D3", number(6.0)), ("F4", formula(expression))])]);
        let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 2, first_col: 1, last_row: 3, last_col: 3, unchanged: false, dynamic: true };
        let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&book, &book, &[], &[], &[group], &[0], None);
        assert!(!incomplete && affected.is_empty(), "{expression}");
        let result = updates.into_iter().find(|update| update.row == 4 && update.col == 5).and_then(|update| update.cached);
        let expected = if let Some(number) = row["result"].as_f64() { XlsxCellValue::Number(number) } else { XlsxCellValue::Error(row["result"].as_str().unwrap().into()) };
        assert_eq!(result, Some(expected), "{expression}");
    }
}

#[test]
fn filterxml_uses_local_single_result_xpath() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📰️filterxml.json"));
    for (xml, path) in [
        ("<r><a>123</a></r>", "/r/a"),
        ("<r xmlns='urn:fixture'><a>x</a></r>", "/r/a"),
        ("<r><a>x</a><a>y</a></r>", "/r/a"),
        ("<r><r><a>x</a></r></r>", "//r//a"),
    ] {
        let expression = format!("FILTERXML(\"{xml}\",\"{path}\")");
        assert_eq!(evaluate(&expression), XlsxCellValue::Empty, "{expression}");
    }
}

#[test]
fn text_formulas_match_independent_width_regex_and_hyperlink_fixtures() {
    let quote = |value: &str| format!("\"{}\"", value.replace('"', "\"\""));
    let width: serde_json::Value = serde_json::from_str(include_str!("../../🔤️text/width-fixture.json")).unwrap();
    for row in width["cases"].as_array().unwrap() {
        let expression = format!("{}({})", row["function"].as_str().unwrap(), quote(row["input"].as_str().unwrap()));
        assert_eq!(evaluate(&expression), XlsxCellValue::InlineString(row["expected"].as_str().unwrap().into()), "{expression}");
    }
    let regex: serde_json::Value = serde_json::from_str(include_str!("../../🔤️text/regex-fixture.json")).unwrap();
    for row in regex["cases"].as_array().unwrap() {
        let name = row["function"].as_str().unwrap();
        let mut args = vec![quote(row["text"].as_str().unwrap()), quote(row["pattern"].as_str().unwrap())];
        match name {
            "REGEXEXTRACT" => args.push("0".into()),
            "REGEXREPLACE" => args.extend([quote(row["replacement"].as_str().unwrap()), "0".into()]),
            _ => {}
        }
        args.push(u8::from(row["case_insensitive"].as_bool().unwrap()).to_string());
        let expression = format!("{name}({})", args.join(","));
        let expected = match &row["expected"] {
            serde_json::Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
            serde_json::Value::String(text) => XlsxCellValue::InlineString(text.clone()),
            unexpected => panic!("unexpected regex fixture value {unexpected}"),
        };
        assert_eq!(evaluate(&expression), expected, "{expression}");
    }
    let links: serde_json::Value = serde_json::from_str(include_str!("../../🔤️text/hyperlink-fixture.json")).unwrap();
    for row in links["cases"].as_array().unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let expected = match row["kind"].as_str().unwrap() {
            "number" => XlsxCellValue::Number(row["expected"].as_f64().unwrap()),
            "text" => XlsxCellValue::InlineString(row["expected"].as_str().unwrap().into()),
            "error" => XlsxCellValue::Error(row["expected"].as_str().unwrap().into()),
            kind => panic!("unexpected hyperlink fixture kind {kind}"),
        };
        assert_eq!(evaluate(expression), expected, "{expression}");
    }
}

#[test]
fn aggregate_options_match_independent_numeric_and_error_fixtures() {
    let source: serde_json::Value = serde_json::from_str(include_str!("../../📈️statistics/aggregate-fixture.json")).unwrap();
    for row in source["cases"].as_array().unwrap() {
        let expression = row["formula"].as_str().unwrap();
        let mut cells = Vec::new();
        if let Some(inputs) = row["cells"].as_object() {
            for (address, value) in inputs {
                let value = if let Some(number) = value.as_f64() { XlsxCellValue::Number(number) }
                    else if let Some(text) = value.as_str() { XlsxCellValue::InlineString(text.into()) }
                    else { formula(value["formula"].as_str().unwrap()) };
                cells.push((address.as_str(), value));
            }
        }
        cells.push(("Z9", formula(expression)));
        let workbook = workbook_of(&[("S", &cells)]);
        let actual = recalculate_workbook(&workbook).into_iter().find(|cell| cell.row == 9 && cell.col == 25).unwrap().cached;
        if let Some(result) = row["expected"].as_f64() {
            let XlsxCellValue::Number(actual) = actual else { panic!("{expression}: {actual:?}") };
            assert!((actual - result).abs() <= 1e-12 * result.abs().max(1.0), "{expression}: {actual} != {result}");
        } else {
            assert_eq!(actual, XlsxCellValue::Error(row["expected"].as_str().unwrap().into()), "{expression}");
        }
    }
}

#[test]
fn groupby_spills_match_pandas_and_round_trip_eta_reducers() {
    use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::workbook_storage_formula;
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧮️groupby.json")).unwrap();
    let workbook = workbook_of(&[("S", &[])]);
    for case in source["arrays"].as_array().unwrap() {
        let expression = case["formula"].as_str().unwrap();
        let rows = case["result"].as_array().unwrap();
        let expected = rows.iter().flat_map(|row| row.as_array().unwrap()).map(|value| {
            if let Some(number) = value.as_f64() { XlsxCellValue::Number(number) } else { XlsxCellValue::InlineString(value.as_str().unwrap().into()) }
        }).collect::<Vec<_>>();
        let stored = workbook_storage_formula(expression);
        for formula in [expression, stored.as_ref()] {
            let plan = plan_spill(&workbook, &[], &[], "S", 2, 1, formula);
            assert_eq!(plan, XlsxSpillPlan::Ready { rows: rows.len() as u32, cols: 2, values: expected.clone() }, "{formula}");
        }
    }
}

#[test]
fn value_and_subtotal_constants_match_the_cached_spreadsheet_results() {
    for source in [include_str!("../../🔤️text/value-number-fixture.json"), include_str!("../../📈️statistics/subtotal-scalar-fixture.json")] {
        let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let formula = case["formula"].as_str().unwrap();
            let expected = match case["expected"].as_str() {
                Some(error) => XlsxCellValue::Error(error.into()),
                None => XlsxCellValue::Number(case["expected"].as_f64().unwrap()),
            };
            assert_eq!(evaluate(formula), expected, "{formula}");
        }
    }
}

#[test]
fn pivotby_spills_match_pandas_in_both_sort_orders() {
    use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::workbook_storage_formula;
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧮️pivotby.json")).unwrap();
    let workbook = workbook_of(&[("S", &[])]);
    for case in source["arrays"].as_array().unwrap() {
        let expression = case["formula"].as_str().unwrap();
        let rows = case["result"].as_array().unwrap();
        let cols = rows[0].as_array().unwrap().len() as u32;
        let expected = rows.iter().flat_map(|row| row.as_array().unwrap()).map(|value| {
            if let Some(number) = value.as_f64() { XlsxCellValue::Number(number) } else { XlsxCellValue::InlineString(value.as_str().unwrap().into()) }
        }).collect::<Vec<_>>();
        let stored = workbook_storage_formula(expression);
        for formula in [expression, stored.as_ref()] {
            let plan = plan_spill(&workbook, &[], &[], "S", 2, 1, formula);
            assert_eq!(plan, XlsxSpillPlan::Ready { rows: rows.len() as u32, cols, values: expected.clone() }, "{formula}");
        }
    }
}


#[test]
fn subtotal_recalculates_sparse_ranges_against_authored_row_visibility() {
    use semio_s_artifact_stdio_xlsx_base_calculation::recalculate_after_edit_with_refreshed_arrays;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx,
        snapshot::XlsxXmlPart,
        vocabulary::{R_NS, SML_NS},
    };
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📈️statistics/subtotal-ranges-fixture.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let sheets = fixture["sheets"].as_object().unwrap();
    let results = XlsxSheet {
        name: "Results".into(),
        cells: cases.iter().enumerate().map(|(index, case)| XlsxCell {
            row: index as u32 + 1,
            col: 0,
            value: formula(case["formula"].as_str().unwrap()),
        }).collect(),
    };
    let workbook = XlsxWorkbook {
        sheets: std::iter::once(results).chain(sheets.keys().map(|name| XlsxSheet {
            name: name.clone(),
            cells: Vec::new(),
        })).collect(),
        ..Default::default()
    };
    let mut snapshot = build_minimal_xlsx(workbook);
    for (index, metadata) in sheets.values().enumerate() {
        let mut worksheet = format!(r#"<worksheet xmlns="{SML_NS}"><sheetData>"#);
        for (index, value) in fixture["rows"].as_array().unwrap().iter().enumerate() {
            let row = index + 1;
            let hidden = metadata["hiddenRows"].as_array().is_some_and(|rows| rows.iter().any(|entry| entry.as_u64() == Some(row as u64)));
            let visibility = if hidden { r#" hidden="1""# } else { "" };
            worksheet.push_str(&format!(r#"<row r="{row}"{visibility}>"#));
            match value {
                serde_json::Value::Number(number) => worksheet.push_str(&format!(r#"<c r="A{row}"><v>{number}</v></c>"#)),
                serde_json::Value::String(text) if text.starts_with('=') => worksheet.push_str(&format!(r#"<c r="A{row}"><f>{}</f></c>"#, &text[1..])),
                serde_json::Value::String(error) if error.starts_with('#') => worksheet.push_str(&format!(r#"<c r="A{row}" t="e"><v>{error}</v></c>"#)),
                serde_json::Value::String(text) => worksheet.push_str(&format!(r#"<c r="A{row}" t="inlineStr"><is><t>{text}</t></is></c>"#)),
                serde_json::Value::Null => (),
                _ => panic!("unsupported fixture cell {value}"),
            }
            worksheet.push_str("</row>");
        }
        worksheet.push_str("</sheetData>");
        if let Some(reference) = metadata["filter"]["range"].as_str() {
            worksheet.push_str(&format!(r#"<autoFilter ref="{reference}">"#));
            if metadata["filter"]["controlsOnly"].as_bool() != Some(true) {
                worksheet.push_str(r#"<filterColumn colId="0"><filters>"#);
                for value in metadata["filter"]["allowed"].as_array().unwrap() {
                    worksheet.push_str(&format!(r#"<filter val="{}"/>"#, value.as_str().unwrap()));
                }
                worksheet.push_str("</filters></filterColumn>");
            }
            worksheet.push_str("</autoFilter>");
        }
        let path = format!("xl/worksheets/sheet{}.xml", index + 2);
        if let Some(reference) = metadata["table"].as_str().or_else(|| metadata["table"]["range"].as_str()) {
            worksheet.push_str(&format!(r#"<tableParts count="1" xmlns:r="{R_NS}"><tablePart r:id="rIdTable"/></tableParts>"#));
            let name = format!("table{}.xml", index + 2);
            let table_path = format!("xl/tables/{name}");
            let mut filters = String::new();
            if let Some(allowed) = metadata["table"]["allowed"].as_array() {
                filters.push_str(r#"<filterColumn colId="0"><filters>"#);
                for value in allowed {
                    filters.push_str(&format!(r#"<filter val="{}"/>"#, value.as_str().unwrap()));
                }
                filters.push_str("</filters></filterColumn>");
            }
            let document = xml_document_from_text(&format!(r#"<table xmlns="{SML_NS}" id="1" name="Quantities" displayName="Quantities" ref="{reference}"><autoFilter ref="{reference}">{filters}</autoFilter><tableColumns count="1"><tableColumn id="1" name="Quantity"/></tableColumns></table>"#)).unwrap();
            snapshot.xml_parts.push(XlsxXmlPart { path: table_path, content_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml".into(), document });
            snapshot.opc.add_relationship(&path, "rIdTable", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/table", &format!("../tables/{name}"));
        }
        worksheet.push_str("</worksheet>");
        snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(&worksheet).unwrap();
    }
    let workbook = snapshot.project_workbook().unwrap();
    let (updates, _, incomplete) = recalculate_after_edit_with_refreshed_arrays(&workbook, &workbook, &[], &[], &[], &[], Some((&snapshot, &snapshot)));
    assert!(incomplete, "the ambiguous filter must request recalculation in a spreadsheet");
    for (index, case) in cases.iter().enumerate() {
        let actual = updates.iter().find(|update| update.sheet == "Results" && update.row == index as u32 + 1).and_then(|update| update.cached.as_ref());
        let expected = if case["deferWhenFilterCauseIsUnknown"].as_bool() == Some(true) {
            None
        } else if let Some(error) = case["expected"].as_str() {
            Some(XlsxCellValue::Error(error.into()))
        } else {
            Some(number(case["expected"].as_f64().unwrap()))
        };
        assert_eq!(actual, expected.as_ref(), "{}", case["formula"]);
    }

    let mut cached = workbook.clone();
    let index = cases.iter().position(|case| case["deferWhenFilterCauseIsUnknown"].as_bool() == Some(true)).unwrap();
    let XlsxCellValue::Formula { cached: result, .. } = &mut cached.sheets[0].cells[index].value else { panic!("expected subtotal formula") };
    *result = Some(Box::new(number(cases[index]["expected"].as_f64().unwrap())));
    let (unchanged, _, _) = recalculate_after_edit_with_refreshed_arrays(&cached, &cached, &[], &[], &[], &[], Some((&snapshot, &snapshot)));
    assert!(!unchanged.iter().any(|update| update.sheet == "Results" && update.row == index as u32 + 1));
}

#[test]
fn sparse_lookup_uses_workbook_order_and_spreadsheet_patterns() {
    assert_formula_fixture(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/sparse-lookups.json"));
}

#[test]
fn iso_date_inputs_recalculate_using_workbook_epoch() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🔬️unit/iso-date.json")).unwrap();
    for (date_1904, key) in [(false, "serial1900"), (true, "serial1904")] {
        let cached = XlsxCellValue::Formula { expr: "A1+1".into(), cached: Some(Box::new(number(1.0))) };
        let mut before = workbook_of(&[("S", &[("A1", number(0.0)), ("B1", cached)])]);
        before.date_1904 = date_1904;
        let mut after = before.clone();
        after.sheets[0].cells.iter_mut().find(|cell| cell.row == 1 && cell.col == 0).unwrap().value = XlsxCellValue::IsoDate(law["date"].as_str().unwrap().into());
        let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
        assert!(!incomplete);
        assert!(updates.iter().any(|cell| cell.row == 1 && cell.col == 1 && cell.cached == Some(number(law[key].as_f64().unwrap() + 1.0))));
        after.sheets[0].cells.iter_mut().find(|cell| cell.row == 1 && cell.col == 0).unwrap().value = XlsxCellValue::IsoDate(law["offset"].as_str().unwrap().into());
        let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
        assert!(incomplete);
        assert!(updates.iter().all(|cell| cell.cached != Some(number(law[key].as_f64().unwrap() + 1.0))));
    }
}

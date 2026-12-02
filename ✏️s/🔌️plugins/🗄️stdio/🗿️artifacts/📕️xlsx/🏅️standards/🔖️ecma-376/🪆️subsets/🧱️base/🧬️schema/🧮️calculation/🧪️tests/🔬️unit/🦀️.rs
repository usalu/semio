use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{calculation::{recalculate_after_edit, recalculate_workbook}, inferences::workbook::XlsxDefinedName, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}, vocabulary::column_index};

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

#[test]
fn formula_recalculation_fixture_matches_the_independent_formulas_library() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔣️.json")).unwrap();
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
fn changing_a_defined_name_invalidates_an_unsupported_formula_and_its_consumer() {
    let book = workbook_of(&[("S", &[("A2", number(3.0)), ("A3", number(5.0)), ("B1", XlsxCellValue::Formula { expr: "MEDIAN(Source)".into(), cached: Some(Box::new(number(3.0))) }), ("B2", XlsxCellValue::Formula { expr: "B1+1".into(), cached: Some(Box::new(number(4.0))) })])]);
    let name = |expression: &str| XlsxDefinedName { name: "Source".into(), local_sheet: None, expression: expression.into() };
    let before = vec![name("S!$A$2")];
    assert!(recalculate_after_edit(&book, &book, &before, &before).0.is_empty());
    let (changes, incomplete) = recalculate_after_edit(&book, &book, &before, &[name("S!$A$3")]);
    assert!(incomplete);
    let column = column_index("B").unwrap();
    assert_eq!(changes.iter().map(|cell| (cell.row, cell.col, cell.cached.clone())).collect::<Vec<_>>(), vec![(1, column, None), (2, column, None)]);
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
    cells.push(XlsxCell { row: 1, col: last, value: XlsxCellValue::Formula { expr: "MEDIAN(A1)".into(), cached: Some(Box::new(number(1.0))) } });
    book.sheets.push(XlsxSheet { name: "S".into(), cells });
    let (changes, incomplete) = recalculate_after_edit(&book, &book, &[], &[]);
    assert!(incomplete);
    assert!(changes.iter().any(|cell| cell.row == 1 && cell.col == last && cell.cached.is_none()));
}

#[test]
fn affected_array_evaluations_preserve_group_order_and_isolation() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::calculation::{affected_array_formula_evaluations, affected_array_formulas, evaluate_array_formula_after_edit, XlsxArrayFormulaRange};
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
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::calculation::{evaluate_array_formula_after_edit, XlsxArrayFormulaRange, MAX_ARRAY_FORMULA_CELLS};
    let before = array_evaluation_fixture();
    let oversized = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 2 + MAX_ARRAY_FORMULA_CELLS as u32, last_col: 1, unchanged: true };
    assert!(evaluate_array_formula_after_edit(&before, &before, &[], &[], &[oversized], 0).is_none());
}

#[test]
fn array_evaluator_refuses_partial_shapes_and_unsupported_or_recursive_expressions() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::calculation::{evaluate_array_formula_after_edit, XlsxArrayFormulaRange};
    let before = array_evaluation_fixture();
    let group = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: true };
    for formula in ["A2:A3*2", "A2:A4+SUM(A2:A4)", "A2:A4*B2:B4", "2*3"] {
        let mut after = before.clone();
        if let XlsxCellValue::Formula { expr, .. } = &mut after.sheets[0].cells[3].value { *expr = formula.into(); }
        assert!(evaluate_array_formula_after_edit(&before, &after, &[], &[], &[group.clone()], 0).is_none(), "{formula}");
    }
}

#[test]
fn round_extreme_precision_matches_independent_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔢️round-extremes.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let expression = case["expression"].as_str().unwrap();
        assert_eq!(evaluate(expression), number(case["expected"].as_f64().unwrap()), "{expression}");
    }
}

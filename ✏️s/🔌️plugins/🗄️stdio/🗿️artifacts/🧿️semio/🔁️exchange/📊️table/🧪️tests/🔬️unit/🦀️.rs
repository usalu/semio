use super::*;
use calamine::{Data, Reader, Xlsx};
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};

const FIXTURE: &str = include_str!("../🧫️fixtures/📋️tables.json");

fn fixture() -> Vec<Table> {
    import_tables(FIXTURE.as_bytes(), TableFormat::Json).expect("fixture reads").tables
}

/// 🧾️ The fixture as serde_json sees it: per table, the text every text format must hold.
fn expected_text() -> Vec<(String, Vec<Vec<String>>)> {
    let json: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture is JSON");
    json["tables"].as_array().unwrap().iter().map(|table| {
        let text = |value: &serde_json::Value| match value {
            serde_json::Value::Null => String::new(),
            serde_json::Value::String(text) => text.clone(),
            serde_json::Value::Object(object) => match object.get("date") {
                Some(date) => date.as_str().unwrap().to_string(),
                None => object["value"].to_string(),
            },
            other => other.to_string(),
        };
        let mut records = vec![table["columns"].as_array().unwrap().iter().map(text).collect::<Vec<_>>()];
        records.extend(table["rows"].as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(text).collect()));
        (table["name"].as_str().unwrap().to_string(), records)
    }).collect()
}

fn as_text(table: &Table) -> Vec<Vec<String>> {
    let mut records = vec![table.columns.clone()];
    records.extend(table.rows.iter().map(|row| row.iter().map(Cell::text).collect()));
    records
}

fn oracle_delimited(bytes: &[u8], delimiter: u8, quoting: bool) -> Vec<Vec<String>> {
    csv::ReaderBuilder::new().has_headers(false).delimiter(delimiter).quoting(quoting).flexible(true).from_reader(bytes).records().map(|record| record.unwrap().iter().map(str::to_string).collect()).collect()
}

#[test]
fn csv_round_trips_and_an_independent_reader_agrees() {
    let tables = fixture();
    let exported = export_tables(&tables, TableFormat::Csv).unwrap();
    assert_eq!(oracle_delimited(&exported.bytes, b',', true), expected_text()[0].1);
    assert_eq!(exported.losses, vec![Loss::new(LossKind::ExtraTablesDropped, "Totals", 1)]);
    let imported = import_tables(&exported.bytes, TableFormat::Csv).unwrap();
    assert_eq!(as_text(&imported.tables[0]), expected_text()[0].1);
}

#[test]
fn csv_written_by_an_independent_writer_reads() {
    let mut writer = csv::Writer::from_writer(Vec::new());
    for record in &expected_text()[0].1 {
        writer.write_record(record).unwrap();
    }
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend(writer.into_inner().unwrap());
    let imported = import_tables(&bytes, TableFormat::Csv).unwrap();
    assert_eq!(as_text(&imported.tables[0]), expected_text()[0].1);
}

#[test]
fn tsv_replaces_line_breaks_and_says_so() {
    let exported = export_tables(&fixture()[..1], TableFormat::Tsv).unwrap();
    assert_eq!(exported.losses, vec![Loss::new(LossKind::ControlCharacterReplaced, "Rooms", 1)]);
    let mut expected = expected_text()[0].1.clone();
    expected[2][6] = "line one line two".into();
    assert_eq!(oracle_delimited(&exported.bytes, b'\t', false), expected);
    assert_eq!(as_text(&import_tables(&exported.bytes, TableFormat::Tsv).unwrap().tables[0]), expected);
}

#[test]
fn json_is_exact_and_an_independent_parser_agrees() {
    let tables = fixture();
    let exported = export_tables(&tables, TableFormat::Json).unwrap();
    assert!(exported.losses.is_empty());
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&exported.bytes).unwrap(), serde_json::from_str::<serde_json::Value>(FIXTURE).unwrap());
    assert_eq!(import_tables(&exported.bytes, TableFormat::Json).unwrap().tables, tables);
    let records = import_tables(br#"[{"a":1},{"b":"x","a":2}]"#, TableFormat::Json).unwrap().tables;
    assert_eq!(records[0].columns, ["a", "b"]);
    assert_eq!(records[0].rows, [[Cell::Integer(1), Cell::Empty], [Cell::Integer(2), Cell::Text("x".into())]]);
}

fn collect(node: &Handle, tables: &mut Vec<(String, Vec<Vec<String>>)>) {
    if let NodeData::Element { name, .. } = &node.data {
        match name.local.as_ref() {
            "table" => tables.push((String::new(), Vec::new())),
            "caption" => tables.last_mut().unwrap().0 = text(node),
            "tr" => tables.last_mut().unwrap().1.push(Vec::new()),
            "td" | "th" => return tables.last_mut().unwrap().1.last_mut().unwrap().push(text(node)),
            _ => {}
        }
    }
    node.children.borrow().iter().for_each(|child| collect(child, tables));
}

fn text(node: &Handle) -> String {
    match &node.data {
        NodeData::Text { contents } => contents.borrow().to_string(),
        NodeData::Element { name, .. } if name.local.as_ref() == "br" => "\n".into(),
        _ => node.children.borrow().iter().map(text).collect(),
    }
}

#[test]
fn html_round_trips_and_a_browser_grade_parser_agrees() {
    let tables = fixture();
    let exported = export_tables(&tables, TableFormat::Html).unwrap();
    let dom = html5ever::parse_document(RcDom::default(), Default::default()).one(std::str::from_utf8(&exported.bytes).unwrap());
    let mut seen = Vec::new();
    collect(&dom.document, &mut seen);
    assert_eq!(seen, expected_text());
    let imported = import_tables(&exported.bytes, TableFormat::Html).unwrap().tables;
    assert_eq!(imported.iter().map(|table| (table.name.clone(), as_text(table))).collect::<Vec<_>>(), expected_text());
}

#[test]
fn html_merged_cells_are_split_and_reported() {
    let imported = import_tables(b"<html><body><table><tr><th colspan=\"2\">a</th></tr><tr><td rowspan=\"2\">b</td><td>c</td></tr><tr><td>d</td></tr></table></body></html>", TableFormat::Html).unwrap();
    assert_eq!(as_text(&imported.tables[0]), [["a", ""], ["b", "c"], ["", "d"]]);
    assert_eq!(imported.losses, vec![Loss::new(LossKind::MergedCellsSplit, "", 2)]);
}

#[test]
fn xlsx_round_trips_typed_cells_and_sheets() {
    let tables = fixture();
    let exported = export_tables(&tables, TableFormat::Xlsx).unwrap();
    assert!(exported.losses.is_empty(), "{:?}", exported.losses);
    let imported = import_tables(&exported.bytes, TableFormat::Xlsx).unwrap();
    assert!(imported.losses.is_empty(), "{:?}", imported.losses);
    assert_eq!(imported.tables, tables);
}

#[test]
fn xlsx_is_read_by_an_independent_reader() {
    let exported = export_tables(&fixture(), TableFormat::Xlsx).unwrap();
    let mut book: Xlsx<_> = Xlsx::new(std::io::Cursor::new(exported.bytes)).unwrap();
    assert_eq!(book.sheet_names(), ["Rooms", "Totals"]);
    let rooms = book.worksheet_range("Rooms").unwrap();
    let at = |row, column| rooms.get_value((row, column)).cloned().unwrap_or(Data::Empty);
    assert_eq!(at(0, 0), Data::String("name".into()));
    assert_eq!(at(1, 1), Data::Float(42.5));
    assert_eq!(at(1, 3), Data::Bool(true));
    assert!(matches!(at(1, 4), Data::DateTime(value) if value.as_f64() == 46090.0));
    assert!(matches!(at(1, 5), Data::DateTime(value) if (value.as_f64() - 46379.587_152_777_8).abs() < 1e-6));
    assert_eq!(at(2, 6), Data::String("line one\nline two".into()));
    let formulas = book.worksheet_formula("Totals").unwrap();
    assert_eq!(formulas.get_value((1, 1)).unwrap(), "SUM(Rooms!B2:B4)");
    assert_eq!(book.worksheet_range("Totals").unwrap().get_value((1, 1)), Some(&Data::Float(60.25)));
}

#[test]
fn xlsx_written_by_an_independent_writer_reads() {
    let mut book = rust_xlsxwriter::Workbook::new();
    let date = rust_xlsxwriter::Format::new().set_num_format("dd/mm/yyyy");
    let sheet = book.add_worksheet().set_name("Data").unwrap();
    sheet.write_string(0, 0, "when").unwrap();
    sheet.write_string(0, 1, "how much").unwrap();
    sheet.write_datetime_with_format(1, 0, rust_xlsxwriter::ExcelDateTime::from_ymd(2026, 3, 9).unwrap(), &date).unwrap();
    sheet.write_number(1, 1, 7).unwrap();
    sheet.write_boolean(3, 1, true).unwrap();
    sheet.write_formula(3, 0, rust_xlsxwriter::Formula::new("=B2*2").set_result("14")).unwrap();
    book.add_worksheet().set_name("Empty").unwrap();
    let imported = import_tables(&book.save_to_buffer().unwrap(), TableFormat::Xlsx).unwrap();
    assert_eq!(imported.tables.len(), 2);
    let data = &imported.tables[0];
    assert_eq!(data.columns, ["when", "how much"]);
    assert_eq!(data.rows[0], [Cell::Date(Date { year: 2026, month: 3, day: 9, time: None }), Cell::Integer(7)]);
    assert_eq!(data.rows[1], [Cell::Empty, Cell::Empty]);
    assert_eq!(data.rows[2], [Cell::Formula { expression: "B2*2".into(), cached: Some(Box::new(Cell::Integer(14))) }, Cell::Bool(true)]);
    assert!(imported.tables[1].columns.is_empty());
}

#[test]
fn unrepresentable_content_is_reported() {
    let mut table = Table::new("a/b", ["x"]);
    table.push(vec![Cell::Number(f64::NAN), Cell::Integer(1)]);
    table.push(vec![Cell::Date(Date { year: 1800, month: 1, day: 1, time: None })]);
    let exported = export_tables(&[table], TableFormat::Xlsx).unwrap();
    let kinds: Vec<LossKind> = exported.losses.iter().map(|loss| loss.kind).collect();
    for kind in [LossKind::RaggedRowPadded, LossKind::SheetNameChanged, LossKind::NumberWrittenAsText, LossKind::DateWrittenAsText] {
        assert!(kinds.contains(&kind), "{kind:?} in {kinds:?}");
    }
    assert_eq!(import_tables(&exported.bytes, TableFormat::Xlsx).unwrap().tables[0].name, "a_b");
}

#[test]
fn xlsx_iso_date_cells_preserve_unrepresentable_precision_and_timezone() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/iso-dates.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let mut cells = vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("value".into()) }];
    for (index, case) in cases.iter().enumerate() { cells.push(XlsxCell { row: index as u32 + 2, col: 0, value: XlsxCellValue::IsoDate(case["input"].as_str().unwrap().into()) }); }
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "dates".into(), cells }], shared_strings: vec![] });
    let mut losses = Losses::default();
    let tables = spreadsheet::tables(&snapshot, &mut losses).unwrap();
    for (row, case) in tables[0].rows.iter().zip(cases) {
        let input = case["input"].as_str().unwrap();
        let expected = if case["kind"] == "date" { Cell::Date(Date::parse(input).unwrap()) } else { Cell::Text(input.into()) };
        assert_eq!(row[0], expected, "{input}");
    }
    assert_eq!(losses.into_vec(), vec![Loss::new(LossKind::DateReadAsText, "dates", 3)]);
}

#[test]
fn single_rectangular_csv_and_html_borrow_original_and_match_alignment() {
    let tables = fixture();
    let single = &tables[..1];
    let borrowed = borrow_single_rectangular(single).expect("fixture is rectangular");
    assert!(std::ptr::eq(borrowed, &single[0]));
    assert!(borrow_single_rectangular(&[]).is_none());
    assert!(borrow_single_rectangular(&tables).is_none());
    let mut ragged = single.to_vec();
    ragged[0].rows[0].pop();
    assert!(borrow_single_rectangular(&ragged).is_none());
    for input in [single, ragged.as_slice()] {
        for format in [TableFormat::Csv, TableFormat::Html] {
            let mut losses = Losses::default();
            let aligned = align(&input[0], &mut losses);
            let bytes = match format {
                TableFormat::Csv => delimited::write_csv(Some(&aligned), &mut losses),
                TableFormat::Html => html::write(std::slice::from_ref(&aligned), &mut losses),
                _ => unreachable!(),
            };
            assert_eq!(export_tables(input, format).unwrap(), Exported { bytes, losses: losses.into_vec() });
        }
    }
    let csv = export_tables(single, TableFormat::Csv).unwrap();
    assert_eq!(oracle_delimited(&csv.bytes, b',', true), expected_text()[0].1);
    let html = export_tables(single, TableFormat::Html).unwrap();
    let dom = html5ever::parse_document(RcDom::default(), Default::default()).one(std::str::from_utf8(&html.bytes).unwrap());
    let mut seen = Vec::new();
    collect(&dom.document, &mut seen);
    assert_eq!(seen, expected_text()[..1]);
}

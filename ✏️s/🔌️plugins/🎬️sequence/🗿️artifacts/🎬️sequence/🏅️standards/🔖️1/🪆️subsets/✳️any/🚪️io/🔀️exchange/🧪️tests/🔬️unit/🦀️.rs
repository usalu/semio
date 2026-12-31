use super::*;
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use semio_framework_test_fixtures::fixture_text;

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../../../../🚪️io/🧪️tests/🧫️fixtures/🔁️exchange.json")).expect("neutral exchange vectors")
}

fn host_from(value: &serde_json::Value) -> SequenceHostSnapshot {
    host_of_json(&value.to_string()).expect("owned fixture decoder")
}

/// 🔮️ The snapshot as the independent JSON oracle sees it, every number a float.
fn oracle(host: &SequenceHostSnapshot) -> serde_json::Value {
    normalized(serde_json::from_str(&json_of(host)).expect("independent JSON oracle"))
}

fn normalized(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(number) => serde_json::json!(number.as_f64()),
        serde_json::Value::Array(items) => serde_json::Value::Array(items.into_iter().map(normalized).collect()),
        serde_json::Value::Object(entries) => serde_json::Value::Object(entries.into_iter().filter(|(key, value)| !(key == "slot" && value.is_null())).map(|(key, value)| (key, normalized(value))).collect()),
        other => other,
    }
}

fn expected_rows(host: &SequenceHostSnapshot) -> Vec<Vec<String>> {
    table_of(host).0.iter().map(|row| row.iter().map(Cell::text).collect()).collect()
}

fn delimited(bytes: &[u8], delimiter: u8, quoting: bool) -> Vec<Vec<String>> {
    csv::ReaderBuilder::new().delimiter(delimiter).quoting(quoting).has_headers(false).from_reader(bytes).records().map(|record| record.expect("third-party record").iter().map(str::to_string).collect()).collect()
}

#[test]
fn every_format_round_trips_the_fixture() {
    let vectors = fixture();
    let host = host_from(&vectors["fixture"]);
    assert_eq!(vectors["columns"], serde_json::json!(COLUMNS));
    for format in Format::ALL {
        let file = export_file(&host, format).expect("export");
        assert_eq!(file.name, format!("sequence.{}", format.extension()));
        assert!(file.losses.is_empty(), "{format:?}: {:?}", file.losses);
        let (restored, losses) = import_file(&file.name, &file.bytes).unwrap_or_else(|error| panic!("{format:?}: {error}"));
        assert!(losses.is_empty(), "{format:?}: {losses:?}");
        assert_eq!(oracle(&restored), normalized(vectors["fixture"].clone()), "{format:?}");
    }
}

#[test]
fn third_party_readers_read_every_export() {
    let vectors = fixture();
    let host = host_from(&vectors["fixture"]);
    let rows = expected_rows(&host);

    assert_eq!(delimited(&export_file(&host, Format::Csv).unwrap().bytes, b',', true), rows);
    assert_eq!(delimited(&export_file(&host, Format::Tsv).unwrap().bytes, b'\t', false), rows);

    use calamine::{Data, Reader, Xlsx};
    let mut workbook: Xlsx<_> = Xlsx::new(std::io::Cursor::new(export_file(&host, Format::Xlsx).unwrap().bytes)).expect("calamine opens the workbook");
    assert_eq!(workbook.sheet_names(), vec!["sequence".to_string()]);
    let range = workbook.worksheet_range("sequence").expect("sheet");
    let read: Vec<Vec<String>> = range.rows().map(|row| row.iter().map(|cell| match cell { Data::Empty => String::new(), Data::Float(number) => number.to_string(), Data::Int(number) => number.to_string(), Data::Bool(flag) => flag.to_string(), Data::String(text) => text.clone(), other => panic!("unexpected cell {other:?}") }).collect()).collect();
    assert_eq!(read, rows);
    assert!(matches!(range.get_value((1, 3)), Some(Data::Float(_))), "x is a typed number");

    let markdown = String::from_utf8(export_file(&host, Format::Md).unwrap().bytes).unwrap();
    let mut inside = false;
    let mut code = String::new();
    for event in Parser::new(&markdown) {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                assert_eq!(info.as_ref(), "json");
                inside = true;
            }
            Event::End(TagEnd::CodeBlock) => inside = false,
            Event::Text(text) if inside => code.push_str(&text),
            other => assert!(!matches!(other, Event::Text(_)), "text outside the code block: {other:?}"),
        }
    }
    assert_eq!(normalized(serde_json::from_str(&code).expect("third-party JSON in Markdown")), normalized(vectors["fixture"].clone()));

    let json: serde_json::Value = serde_json::from_slice(&export_file(&host, Format::Json).unwrap().bytes).expect("third-party JSON");
    assert_eq!(normalized(json), normalized(vectors["fixture"].clone()));
}

#[test]
fn files_written_by_third_party_writers_import() {
    let vectors = fixture();
    for row in vectors["imports"].as_array().unwrap() {
        let rows: Vec<Vec<String>> = serde_json::from_value(row["rows"].clone()).unwrap();
        for (name, delimiter) in [("steps.csv", b','), ("steps.tsv", b'\t')] {
            let mut writer = csv::WriterBuilder::new().delimiter(delimiter).quote_style(if delimiter == b'\t' { csv::QuoteStyle::Never } else { csv::QuoteStyle::Necessary }).terminator(csv::Terminator::CRLF).from_writer(Vec::new());
            for record in &rows {
                writer.write_record(record).unwrap();
            }
            let mut bytes = "\u{feff}".as_bytes().to_vec();
            bytes.extend(writer.into_inner().unwrap());
            let (host, losses) = import_file(name, &bytes).unwrap_or_else(|error| panic!("{} {name}: {error}", row["id"]));
            assert_eq!(serde_json::json!(host.steps.iter().map(|step| &step.id).collect::<Vec<_>>()), row["steps"], "{} {name}", row["id"]);
            assert_eq!(serde_json::json!(host.steps.iter().map(|step| &step.kind).collect::<Vec<_>>()), row["kinds"], "{} {name}", row["id"]);
            assert_eq!(serde_json::json!(losses.iter().map(|loss| loss.code).collect::<Vec<_>>()), row["codes"], "{} {name}", row["id"]);
            assert!(host.edges.is_empty());
        }
    }
    let (host, losses) = import_file("steps.json", serde_json::to_string_pretty(&vectors["fixture"]).unwrap().as_bytes()).expect("third-party JSON");
    assert!(losses.is_empty());
    assert_eq!(oracle(&host), normalized(vectors["fixture"].clone()));
}

#[test]
fn shared_strings_formulas_and_extra_sheets_of_a_workbook_are_read_and_reported() {
    let text = |index| XlsxCellValue::SharedString(index);
    let cell = |row, col, value| XlsxCell { row, col, value };
    let cells = vec![cell(1, 0, text(0)), cell(1, 1, text(1)), cell(2, 0, text(2)), cell(2, 1, XlsxCellValue::Formula { expr: "\"log.\"&\"print\"".into(), cached: Some(Box::new(XlsxCellValue::InlineString("log.print".into()))) })];
    let sheets = vec![XlsxSheet { name: "sequence".into(), cells }, XlsxSheet { name: "notes".into(), cells: Vec::new() }];
    let (host, losses) = host_of_xlsx(&build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: vec!["id".into(), "kind".into(), "a".into()] })).expect("workbook");
    assert_eq!((host.steps[0].id.as_str(), host.steps[0].kind.as_str()), ("a", "log.print"));
    assert_eq!(losses.iter().map(|loss| loss.code).collect::<Vec<_>>(), ["sequence.exchange.extra-sheet", "sequence.exchange.formula"]);
}

#[test]
fn what_a_format_cannot_hold_is_reported_in_both_languages() {
    let vectors = fixture();
    for row in vectors["losses"].as_array().unwrap() {
        let mut host = host_from(&vectors["fixture"]);
        host.steps[2].kind = row["kind"].as_str().unwrap().into();
        if row["danglingSource"].as_bool().unwrap() {
            host.edges.push(SequenceEdge { id: "edge-9".into(), from: "gone".into(), to: "step-1".into() });
        }
        for format in row["formats"].as_array().unwrap() {
            let file = export_file(&host, Format::from_extension(format.as_str().unwrap()).unwrap()).expect("export");
            let codes: Vec<&str> = file.losses.iter().map(|loss| loss.code).collect();
            assert_eq!(codes, [row["code"].as_str().unwrap()], "{} {format}", row["id"]);
            let (en, de) = (file.losses[0].message(false), file.losses[0].message(true));
            assert_ne!(en, de);
            assert!(!en.ends_with("something was lost"), "{en}");
        }
    }
}

#[test]
fn unreadable_files_are_refused() {
    for row in fixture()["refused"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        assert!(import_file(name, row["text"].as_str().unwrap().as_bytes()).is_err(), "{row}");
    }
    assert!(import_file("steps.xlsx", b"not a zip").is_err());
}

#[test]
fn xlsx_iso_dates_preserve_the_lexeme_and_formula_loss() {
    use calamine::{Data, Reader, Xlsx};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("iso-date.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let text = row["lexeme"].as_str().unwrap();
        let formula = row["formula"].as_bool().unwrap();
        let value = XlsxCellValue::IsoDate(text.into());
        let value = if formula { XlsxCellValue::Formula { expr: "DATE(2020,6,7)".into(), cached: Some(Box::new(value)) } } else { value };
        let cell = |row, col, value| XlsxCell { row, col, value };
        let sheets = vec![XlsxSheet { name: "sequence".into(), cells: vec![
            cell(1, 0, XlsxCellValue::InlineString("id".into())),
            cell(1, 1, XlsxCellValue::InlineString("kind".into())),
            cell(2, 0, value),
            cell(2, 1, XlsxCellValue::InlineString("log.print".into())),
        ] }];
        let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: Vec::new() });
        let bytes = semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&snapshot).unwrap();
        let mut oracle: Xlsx<_> = Xlsx::new(std::io::Cursor::new(bytes)).unwrap();
        let range = oracle.worksheet_range("sequence").unwrap();
        assert_eq!(range.get_value((1, 0)), Some(&Data::DateTimeIso(text.into())), "{}", row["id"]);
        let (host, losses) = host_of_xlsx(&snapshot).unwrap();
        assert_eq!(host.steps[0].id, text);
        let codes: Vec<_> = losses.iter().map(|loss| loss.code).collect();
        assert_eq!(codes, if formula { vec!["sequence.exchange.formula"] } else { vec![] });
    }
}

#[test]
fn xlsx_iso_date_in_numeric_column_is_refused() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("iso-date.json")).unwrap();
    let text = fixture["cases"][0]["lexeme"].as_str().unwrap();
    let cell = |row, col, value| XlsxCell { row, col, value };
    let sheets = vec![XlsxSheet { name: "sequence".into(), cells: vec![
        cell(1, 0, XlsxCellValue::InlineString("id".into())),
        cell(1, 1, XlsxCellValue::InlineString("x".into())),
        cell(2, 0, XlsxCellValue::InlineString("step".into())),
        cell(2, 1, XlsxCellValue::IsoDate(text.into())),
    ] }];
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: Vec::new() });
    assert!(host_of_xlsx(&snapshot).is_err());
}

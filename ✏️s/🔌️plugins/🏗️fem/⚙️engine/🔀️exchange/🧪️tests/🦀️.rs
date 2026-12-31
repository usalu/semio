use super::*;
use calamine::{Data, Reader, Xlsx};

#[test]
fn xlsx_iso_dates_preserve_the_lexeme_in_tables() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("iso-date.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let text = row["lexeme"].as_str().unwrap();
        let value = XlsxCellValue::IsoDate(text.into());
        let value = if row["formula"].as_bool().unwrap() { XlsxCellValue::Formula { expr: "DATE(2020,6,7)".into(), cached: Some(Box::new(value)) } } else { value };
        let sheets = vec![XlsxSheet { name: "items".into(), cells: vec![
            XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("id".into()) },
            XlsxCell { row: 2, col: 0, value },
        ] }];
        let bytes = encode_xlsx(&build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: Vec::new() })).unwrap();
        let mut oracle: Xlsx<_> = Xlsx::new(std::io::Cursor::new(bytes.clone())).unwrap();
        let range = oracle.worksheet_range("items").unwrap();
        assert_eq!(range.get_value((1, 0)), Some(&Data::DateTimeIso(text.into())), "{}", row["id"]);
        let tables = read_tables("items.xlsx", &bytes).unwrap();
        assert_eq!(tables[0].columns, ["id"]);
        assert_eq!(tables[0].rows, vec![vec![text.to_owned()]]);
    }
    assert!(read_tables("bad.xlsx", b"not a workbook").is_err());
}

use super::*;

/// 🔁️ The language-neutral grid fixture survives building a workbook and projecting it again, blank rows included.
#[test]
fn text_sheets_round_trip_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️text-sheets.json")).expect("fixture");
    let sheets: Vec<XlsxTextSheet> = fixture
        .as_array()
        .expect("sheets")
        .iter()
        .map(|sheet| XlsxTextSheet {
            name: sheet["name"].as_str().expect("name").into(),
            rows: sheet["rows"].as_array().expect("rows").iter().map(|row| row.as_array().expect("row").iter().map(|cell| cell.as_str().expect("cell").into()).collect()).collect(),
        })
        .collect();
    let read = text_sheets(&build_text_xlsx(&sheets).project_workbook().expect("workbook"));
    let trimmed = |rows: &[Vec<String>]| rows.iter().map(|row| row.iter().rposition(|cell| !cell.is_empty()).map_or_else(Vec::new, |last| row[..=last].to_vec())).collect::<Vec<_>>();
    assert_eq!(read.len(), sheets.len());
    for (found, expected) in read.iter().zip(&sheets) {
        assert_eq!(found.name, expected.name);
        assert_eq!(trimmed(&found.rows), trimmed(&expected.rows));
    }
}

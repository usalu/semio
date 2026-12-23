use crate::results_tables::tests::{fixture, name_of, results};
use calamine::{Data, Reader, Xlsx};

#[test]
fn a_third_party_reader_reads_every_table_as_a_sheet() {
    let exported = super::serialize_results(&results(), &name_of).unwrap();
    let mut workbook = Xlsx::new(std::io::Cursor::new(exported.bytes)).unwrap();
    let sheets: Vec<String> = serde_json::from_value(fixture()["sheets"].clone()).unwrap();
    assert_eq!(workbook.sheet_names(), sheets);
    let range = workbook.worksheet_range("surfaces").unwrap();
    for (row, expected) in fixture()["surfaces"].as_array().unwrap().iter().enumerate() {
        assert_eq!(range.get((row + 1, 1)), Some(&Data::String(expected["name"].as_str().unwrap().to_string())));
        assert_eq!(range.get((row + 1, 2)), Some(&Data::Float(expected["conductionLossKwh"].as_f64().unwrap())));
    }
}

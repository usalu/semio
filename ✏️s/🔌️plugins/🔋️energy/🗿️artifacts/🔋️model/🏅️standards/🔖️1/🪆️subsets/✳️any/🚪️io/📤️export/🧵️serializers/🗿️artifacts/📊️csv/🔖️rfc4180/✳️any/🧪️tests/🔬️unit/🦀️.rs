use crate::results_tables::tests::{fixture, name_of, results};

#[test]
fn a_third_party_reader_reads_the_surface_table_and_the_other_tables_are_reported() {
    let exported = super::serialize_results(&results(), &name_of).unwrap();
    let mut reader = csv::Reader::from_reader(exported.bytes.as_slice());
    let columns: Vec<String> = serde_json::from_value(fixture()["columns"].clone()).unwrap();
    assert_eq!(reader.headers().unwrap().iter().collect::<Vec<_>>(), columns);
    let records: Vec<csv::StringRecord> = reader.records().collect::<Result<_, _>>().unwrap();
    assert_eq!(records.len(), 2);
    for (record, row) in records.iter().zip(fixture()["surfaces"].as_array().unwrap()) {
        assert_eq!(record[1].to_string(), row["name"].as_str().unwrap());
        for (index, column) in columns.iter().enumerate().skip(2) {
            assert_eq!(record[index].parse::<f64>().unwrap(), row[column].as_f64().unwrap());
        }
    }
    assert!(exported.losses.iter().any(|loss| loss.code() == "exchange.extra-tables-dropped"));
}

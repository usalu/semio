use crate::standards::v_rfc4180::subsets::any::io::{export::serializers::artifacts::txt::v_utf_8::any as export, import::deserializers::artifacts::txt::v_utf_8::any as import, text::snapshot::encode_csv};

const CASES: &str = include_str!("../../../../../🚪️io/📝️text/📸️snapshot/🧪️tests/🧫️fixtures/cursor.json");

#[test]
fn txt_carrier_roundtrip_preserves_csv_records_and_quoted_flags() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("CSV fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let id = case["id"].as_str().expect("id");
        let text = case["text"].as_str().expect("text");
        let rows: Vec<Vec<String>> = serde_json::from_value(case["rows"].clone()).expect("rows");
        let quoted: Vec<Vec<bool>> = serde_json::from_value(case["quoted"].clone()).expect("quoted");
        let decoded = import::deserialize_text(text).expect("TXT text to CSV");
        assert!(decoded.has_header, "{id}");
        assert_eq!(decoded.records.iter().map(|record| record.fields.iter().map(|field| field.value.clone()).collect::<Vec<_>>()).collect::<Vec<_>>(), rows, "{id}");
        assert_eq!(decoded.records.iter().map(|record| record.fields.iter().map(|field| field.quoted).collect::<Vec<_>>()).collect::<Vec<_>>(), quoted, "{id}");
        let carrier = export::serialize(&decoded).expect("CSV to TXT carrier");
        assert_eq!(carrier.to_body(), encode_csv(&decoded), "{id}");
        assert_eq!(import::deserialize(&carrier).expect("carrier roundtrip"), decoded, "{id}");
        let dsl = export::serialize_text(&decoded).expect("TXT DSL");
        assert_eq!(dsl, carrier.to_body(), "{id}");
        assert_eq!(import::deserialize_text(&dsl).expect("DSL roundtrip"), decoded, "{id}");
        if case["oracle"].as_bool() == Some(true) {
            let body = carrier.to_body();
            let mut reader = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(body.as_bytes());
            let actual: Vec<Vec<String>> = reader.records().map(|record| record.expect("reference record").iter().map(str::to_string).collect()).collect();
            assert_eq!(actual, rows, "{id}");
        }
    }
    let plain = import::deserialize_text("plain").expect("plain TXT DSL");
    assert!(plain.has_header);
    assert_eq!(plain.records[0].fields[0].value, "plain");
}

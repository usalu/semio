use crate::schema::response::FormsResponse;
use crate::standards::v1::subsets::any::io::text::snapshot::response::export::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn exports_match_shared_vectors_and_independent_csv() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🚪️io/📝️text/📸️snapshot/📨️response/📤️export/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let definition: crate::schema::definition::FormsDefinition = semio_framework_pack_json::from_json_str(&fixture["definition"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in fixture["injections"].as_array().unwrap() {
        assert_eq!(safe_cell(case["text"].as_str().unwrap().into()), case["cell"].as_str().unwrap());
    }
    for test in fixture["cases"].as_array().unwrap().iter().chain(std::iter::once(&fixture["parts"])) {
        let definition = test.get("definition").map_or_else(|| definition.clone(), |own| semio_framework_pack_json::from_json_str(&own.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        let responses: Vec<FormsResponse> = semio_framework_pack_json::from_json_str(&test["responses"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let expected: Vec<Vec<String>> = serde_json::from_value(test["rows"].clone()).unwrap();
        assert_eq!(response_rows(&definition, &responses), expected, "{}", test["name"]);
        let csv = export_responses_csv(&definition, &responses);
        assert_eq!(csv, test["csv"].as_str().unwrap(), "{}", test["name"]);
        let body = csv.strip_prefix('\u{feff}').expect("Excel needs the byte order mark to read UTF-8");
        let mut reader = csv::ReaderBuilder::new().has_headers(false).from_reader(body.as_bytes());
        let parsed: Vec<Vec<String>> = reader.records().map(|row| row.unwrap().iter().map(str::to_owned).collect()).collect();
        assert_eq!(parsed, expected, "{}", test["name"]);
        let mut records = test["responses"].clone();
        for (record, score) in records.as_array_mut().unwrap().iter_mut().zip(test["scores"].as_array().into_iter().flatten()) { record["score"] = score.clone(); }
        let json: serde_json::Value = serde_json::from_str(&export_responses_json(&definition, &responses)).unwrap();
        assert_eq!(json, records, "{}", test["name"]);
        for format in ["json", "csv"] {
            let mut work = ResponseExport::new(format, &definition).unwrap();
            let mut turns = 0;
            let result = loop {
                turns += 1;
                if let Some(ResponseExportOutput::Text(result)) = work.advance(&responses) { break result; }
                assert!(turns < 100, "the shared fixture must finish");
            };
            assert!(turns > responses.len(), "work yields between individual responses");
            if format == "csv" { assert_eq!(result, test["csv"].as_str().unwrap()); }
            else { assert_eq!(serde_json::from_str::<serde_json::Value>(&result).unwrap(), records); }
            assert!(work.is_empty());
            let mut cancelled = ResponseExport::new(format, &definition).unwrap();
            cancelled.advance(&responses);
            cancelled.cancel();
            assert!(cancelled.is_empty());
            assert!(cancelled.advance(&responses).is_none());
        }
    }
}

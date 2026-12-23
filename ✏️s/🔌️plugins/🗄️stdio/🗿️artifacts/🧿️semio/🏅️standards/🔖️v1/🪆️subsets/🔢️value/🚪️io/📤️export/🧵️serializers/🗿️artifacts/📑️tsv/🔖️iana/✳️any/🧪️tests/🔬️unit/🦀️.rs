use super::*;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry, STDIO_SEMIOVALUE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_import::deserializers::artifacts::tsv::iana::any::SemioValueFromTsv;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_tsv_snapshot::standards::iana::subsets::any::io::text::snapshot::encode_tsv;

fn text(value: &str) -> SemioValue {
    SemioValue::Str { value: value.into() }
}

fn value() -> SemioValueSnapshot {
    let row = |name: &str, age: &str| SemioValue::Map { entries: vec![SemioValueEntry { key: "name".into(), value: text(name) }, SemioValueEntry { key: "age".into(), value: text(age) }] };
    SemioValueSnapshot { schema: STDIO_SEMIOVALUE_DOCUMENT_SCHEMA.into(), root: SemioValue::List { items: vec![row("Ada", "36"), row("Grace \"G\"", "85")] }, nodes: Vec::new() }
}

#[semio_framework_async_macros::async_test]
async fn value_round_trips_through_tsv_and_an_independent_reader_agrees() {
    let tsv = SemioValueToTsv::serialize(&value()).await.expect("value->tsv");
    assert_eq!(SemioValueFromTsv::deserialize(&tsv).await.expect("tsv->value"), value());
    let bytes = encode_tsv(&tsv);
    let records: Vec<Vec<String>> = csv::ReaderBuilder::new().delimiter(b'\t').quoting(false).has_headers(false).from_reader(bytes.as_bytes()).records().map(|record| record.expect("record").iter().map(str::to_string).collect()).collect();
    assert_eq!(records, [["name", "age"], ["Ada", "36"], ["Grace \"G\"", "85"]]);
}

#[semio_framework_async_macros::async_test]
async fn a_line_break_in_a_cell_is_refused() {
    let row = SemioValue::Map { entries: vec![SemioValueEntry { key: "note".into(), value: text("a\nb") }] };
    let snapshot = SemioValueSnapshot { schema: STDIO_SEMIOVALUE_DOCUMENT_SCHEMA.into(), root: SemioValue::List { items: vec![row] }, nodes: Vec::new() };
    assert!(SemioValueToTsv::serialize(&snapshot).await.is_err());
}

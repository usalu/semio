use super::*;
use crate::standards::v1::subsets::any::io::text::snapshot::dsl_to_value;

static VECTORS: &str = include_str!("../🧫️fixtures/🔣️.json");

fn vectors() -> Value {
    serde_json::from_str(VECTORS).expect("vectors are JSON")
}

fn dialect(name: &Value) -> Dialect {
    match name.as_str() {
        Some("gpx") => GPX_DIALECT,
        Some("kml") => KML_DIALECT,
        _ => CSV_DIALECT,
    }
}

fn families(map: &GisMapSnapshot) -> Value {
    let family = |features: &[crate::schema::feature::MapFeature]| features.iter().map(|feature| serde_json::json!({ "id": feature.id, "data": dsl_to_value(&feature.data) })).collect::<Vec<_>>();
    serde_json::json!({ "positions": family(&map.positions), "routes": family(&map.routes), "regions": family(&map.regions) })
}

#[test]
fn language_neutral_vectors_import_exactly() {
    for case in vectors()["import"].as_array().expect("cases") {
        let read = reader(dialect(&case["format"])).expect("reader");
        let map = read(case["source"].as_str().expect("source").as_bytes()).expect("import");
        assert_eq!(families(&map), case["map"], "{}", case["format"]);
    }
}

#[test]
fn csv_export_is_the_fixture_file_and_kml_keeps_ids_and_geometry() {
    let vectors = vectors();
    let csv = vectors["csv"].as_str().expect("csv");
    let map = csv_in::deserialize_bytes(csv.as_bytes()).expect("import");
    assert_eq!(std::str::from_utf8(&csv_out::serialize_bytes(&map).expect("csv")).expect("utf-8"), csv);
    let back = kml_in::deserialize_bytes(&kml_out::serialize_bytes(&map).expect("kml")).expect("kml import");
    assert_eq!(families(&back), families(&map));
    let gpx = gpx_in::deserialize_bytes(&gpx_out::serialize_bytes(&map).expect("gpx")).expect("gpx import");
    assert_eq!((gpx.positions.len(), gpx.routes.len(), gpx.regions.len()), (1, 2, 0), "GPX has no polygons");
}

#[test]
fn language_neutral_vectors_are_refused_with_their_reason() {
    for case in vectors()["refused"].as_array().expect("cases") {
        let read = reader(dialect(&case["format"])).expect("reader");
        let error = read(case["source"].as_str().expect("source").as_bytes()).expect_err("refused").to_string();
        assert!(error.contains(case["reason"].as_str().expect("reason")), "{error}");
    }
}

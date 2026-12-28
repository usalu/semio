use super::*;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson as geojson_out;
use crate::standards::v1::subsets::any::io::text::snapshot::{dsl_to_value, value_to_dsl};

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

fn read_in_steps(format: &str, source: &str, language: &str) -> (GisMapSnapshot, usize) {
    let mut reading = reading::Reading::new(format, source.as_bytes().to_vec()).expect("opens");
    reading.caption(language);
    loop {
        if let Some((map, _)) = reading.step().expect("reads") {
            return (map, reading.without_geometry());
        }
    }
}

/// 🔮️ The properties of every feature as the third-party `geojson` crate reads them.
fn oracle_properties(text: &str) -> Vec<Value> {
    let geojson::GeoJson::FeatureCollection(collection) = text.parse::<geojson::GeoJson>().expect("the geojson crate reads it") else { panic!("a collection") };
    collection.features.into_iter().map(|feature| Value::Object(feature.properties.unwrap_or_default())).collect()
}

#[test]
fn csv_reads_semicolons_tabs_and_decimal_commas() {
    for case in vectors()["separators"].as_array().expect("cases") {
        let source = case["source"].as_str().expect("source");
        let (map, _) = read_in_steps("csv", source, "");
        let mut expected = case["positions"].as_array().expect("positions").clone();
        assert_eq!(map.positions.len(), expected.len(), "{source}");
        for (feature, expected) in map.positions.iter().zip(&mut expected) {
            let mut data = dsl_to_value(&feature.data);
            let members = data.as_object_mut().expect("payload");
            for added in ["id", "label", "captionSource"] {
                members.remove(added);
            }
            assert_eq!(&data, expected, "{source}");
        }
        let written = String::from_utf8(csv_out::serialize_bytes(&map).expect("csv")).expect("utf-8");
        assert!(written.starts_with("id,lat,lon,alt,wkt"), "{written}");
        assert!(!written.lines().next().expect("header").contains("label"), "{written}");
    }
}

#[test]
fn an_export_holds_exactly_the_attributes_of_the_imported_file_also_after_renaming() {
    let case = vectors()["attributes"].take();
    let source = case["source"].to_string();
    let (mut map, without) = read_in_steps("geojson", &source, case["language"].as_str().expect("language"));
    assert_eq!(without as u64, case["withoutGeometry"].as_u64().expect("count"));
    let captions: Vec<Value> = map.positions.iter().map(|feature| dsl_to_value(&feature.data)["label"].clone()).collect();
    assert_eq!(Value::from(captions), case["captions"]);
    let written = |map: &GisMapSnapshot| String::from_utf8(geojson_out::serialize_bytes(map).expect("export")).expect("utf-8");
    let mut original = oracle_properties(&source);
    original.truncate(map.positions.len());
    assert_eq!(oracle_properties(&written(&map)), original);
    for feature in &mut map.positions {
        let mut data = dsl_to_value(&feature.data);
        let members = data.as_object_mut().expect("payload");
        members.insert("label".into(), case["rename"].clone());
        if members.contains_key("name") {
            members.insert("name".into(), case["rename"].clone());
        }
        feature.data = value_to_dsl(&data);
    }
    assert_eq!(Value::from(oracle_properties(&written(&map))), case["renamed"]);
    let gpx = String::from_utf8(gpx_out::serialize_bytes(&map).expect("gpx")).expect("utf-8");
    assert_eq!(gpx.matches("<name>Neu</name>").count(), map.positions.len(), "{gpx}");
}

#[test]
fn a_shapefile_export_cuts_long_texts() {
    let case = vectors()["longText"].take();
    let text = case["letter"].as_str().expect("letter").repeat(case["repeat"].as_u64().expect("repeat") as usize);
    let source = serde_json::json!({ "type": "Feature", "id": "a", "properties": { "note": text }, "geometry": { "type": "Point", "coordinates": [7.5, 46.5] } }).to_string();
    let (map, _) = read_in_steps("geojson", &source, "");
    let mut reading = reading::Reading::new("shp", shp_out::serialize_bytes(&map).expect("shp")).expect("opens");
    let back = loop {
        if let Some((map, _)) = reading.step().expect("reads") {
            break map;
        }
    };
    assert_eq!(dsl_to_value(&back.positions[0].data)["note"].as_str().expect("note").len() as u64, case["kept"].as_u64().expect("kept"));
}

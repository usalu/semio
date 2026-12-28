//! 🧪️ The language-neutral file exchange vectors through the editor's import and export operations.

use super::*;
use protocol::{ColdMutation as _, Mutation as _, MutationDiff as _};
use serde_json::{json, Value};

static VECTORS: &str = include_str!("🧫️fixtures/🔣️.json");

fn vectors() -> Value {
    serde_json::from_str(VECTORS).expect("vectors are JSON")
}

fn map() -> GisMapSnapshot {
    let map = vectors()["map"].take();
    let records = |family: &str| Value::Array(map[family].as_array().expect("family").iter().map(|feature| feature["data"].clone()).collect());
    crate::standards::v1::subsets::any::io::text::snapshot::gis_map_document_from_descriptor_json(&json!({ "positions": records("positions"), "routes": records("routes"), "regions": records("regions") }).to_string())
}

fn ids(features: &[MapFeature]) -> Vec<&str> {
    features.iter().map(|feature| feature.id.as_str()).collect()
}

fn families(map: &GisMapSnapshot) -> Value {
    json!({ "positions": ids(&map.positions), "routes": ids(&map.routes), "regions": ids(&map.regions) })
}

fn read_back(format: &str, bytes: &[u8]) -> GisMapSnapshot {
    let mut reading = Reading::new(format, bytes.to_vec()).expect("opens");
    loop {
        if let Some((map, _)) = reading.step().expect("reads back") {
            return map;
        }
    }
}

fn source(vector: &Value) -> String {
    let text = vector["source"].as_str().expect("source");
    match vector["row"].as_str() {
        Some(row) => format!("{text}{}", row.repeat(vector["repeat"].as_u64().expect("repeat") as usize)),
        None => text.to_string(),
    }
}

#[test]
fn language_neutral_vectors_are_added_under_fresh_ids_and_undo_in_one_step() {
    for vector in vectors()["import"].as_array().expect("cases") {
        let before = map();
        let (operations, renamed) = counted_import_operations(&before, vector["name"].as_str().expect("name"), &source(vector)).expect("import");
        assert_eq!(json!(renamed), vector["renamed"], "{}", vector["name"]);
        let (mut after, mut inverses) = (before.clone(), Vec::new());
        for operation in &operations {
            inverses.extend(operation.inverse(&after).expect("inverse"));
            after = protocol::apply_diff_cold(operation.diff(&after).diff(), &after).expect("apply");
        }
        for (family, previous, next) in [("positions", &before.positions, &after.positions), ("routes", &before.routes, &after.routes), ("regions", &before.regions, &after.regions)] {
            assert_eq!(json!(ids(&next[previous.len()..])), vector["added"][family], "{} {family}", vector["name"]);
            for feature in next.iter() {
                assert_eq!(feature.data.get("id").and_then(DslValue::as_str), Some(feature.id.as_str()));
            }
        }
        for operation in inverses.iter().rev() {
            after = protocol::apply_diff_cold(operation.diff(&after).diff(), &after).expect("undo");
        }
        assert_eq!(families(&after), families(&before), "{}", vector["name"]);
    }
}

#[test]
fn language_neutral_vectors_are_refused_with_their_code_and_reason() {
    for vector in vectors()["refused"].as_array().expect("cases") {
        let fault = import_operations(&map(), vector["name"].as_str().expect("name"), &source(vector)).expect_err("refused");
        assert_eq!(fault.code.0.to_string(), vector["code"].as_str().expect("code"));
        assert!(fault.message.contains(vector["reason"].as_str().expect("reason")), "{}", fault.message);
        let german = REFUSALS.iter().find(|(code, _, _)| *code == fault.code.0.to_string()).expect("worded").2;
        let worded = fault.params.iter().flat_map(|params| params.0.iter()).fold(german.to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value));
        assert!(worded.contains(vector["de"].as_str().expect("de")) && !worded.contains('{'), "{worded}");
    }
}

#[test]
fn language_neutral_vectors_export_a_file_that_reads_back() {
    for vector in vectors()["export"].as_array().expect("cases") {
        let (format, text) = export_file(&map(), vector["format"].as_str().expect("format")).expect("export");
        assert_eq!((format!("map.{}", format.id).as_str(), format.mime), (vector["file"].as_str().expect("file"), vector["mime"].as_str().expect("mime")));
        if let Some(expected) = vector["text"].as_str() {
            assert_eq!(text, expected);
        }
        assert_eq!(families(&read_back(format.id, text.as_bytes())), vector["ids"], "{}", format.id);
    }
}

#[test]
fn added_attributes_survive_export_and_import() {
    let attributes = vectors()["attributes"].take();
    let id = attributes["id"].as_str().expect("id");
    let mut document = map();
    let station = document.positions.iter_mut().find(|feature| feature.id == id).expect("feature");
    let DslValue::Object(entries) = &mut station.data else { panic!("an object payload") };
    entries.extend(attributes["values"].as_object().expect("values").iter().map(|(key, value)| (key.clone(), DslValue::from(value))));
    for vector in attributes["exports"].as_array().expect("cases") {
        let (format, text) = export_file(&document, vector["format"].as_str().expect("format")).expect("export");
        let read = read_back(format.id, text.as_bytes());
        let feature = read.positions.iter().find(|feature| feature.id == id).expect("feature");
        for (key, expected) in vector["values"].as_object().expect("values") {
            assert_eq!(feature.data.get(key).map(Value::from).as_ref(), Some(expected), "{} {key}", format.id);
        }
    }
}

#[test]
fn language_neutral_vectors_download_every_picture_format() {
    let vectors = vectors();
    let pictures = vectors["pictures"].as_array().expect("cases");
    assert_eq!(pictures.len(), PICTURES.len());
    for vector in pictures {
        let (target, bytes) = export_bytes(&map(), vector["format"].as_str().expect("format")).expect("export");
        let Effect::DownloadMediaExport { filename, mime_type, data, encoding } = download_effect(&target, bytes).expect("download") else { panic!("a download") };
        assert_eq!((filename.as_str(), mime_type.as_str(), encoding.as_deref()), (vector["file"].as_str().expect("file"), vector["mime"].as_str().expect("mime"), vector["encoding"].as_str()));
        assert!(data.starts_with(vector["head"].as_str().expect("head")), "{filename}");
    }
}

/// 🛬️ The declared app hands each dropped file of the shared fixture to the command the TypeScript shell picks.
#[test]
fn every_dropped_file_goes_to_the_import_command_of_its_format() {
    let drop: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🛬️file-drop.json")).expect("drop fixture");
    let app = crate::editor::gis2d::create_gis2d_app();
    for file in drop["files"].as_array().expect("files") {
        let port = app.file_drop_port(file["name"].as_str().expect("name"), "");
        assert_eq!(port.as_ref().map(|port| port.action.as_str()), file["command"].as_str(), "{}", file["name"]);
        assert!(port.is_none_or(|port| port.read_as == "dataUrl"));
    }
}

/// 🧩️ The archives the Python fixture writer packed, imported through the editor, and the exports that are archives read
/// back under their ids.
#[test]
fn zipped_formats_import_refuse_and_read_back() {
    let formats: Value = serde_json::from_str(include_str!("../../../../🚪️io/🗺️exchange/🧪️tests/🧫️fixtures/🗂️formats/🔣️.json")).expect("format vectors");
    for case in formats["archives"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let content = base64_codec::base64_standard_decode(case["bytes"].as_str().expect("bytes")).expect("base64");
        let imported = import_operations(&empty_map(), name, &content);
        if case["refused"].as_bool() == Some(true) {
            assert_eq!(imported.expect_err(name).code.0.to_string(), "gis.map.import.archive");
            continue;
        }
        let places: Vec<[f64; 2]> = imported.expect(name).iter().filter_map(|operation| match operation {
            GisMapMutation::CreatePosition(created) => vertices("positions", &created.item.data).first().copied(),
            _ => None,
        }).collect();
        let tolerance = case["tolerance"].as_f64().expect("tolerance");
        for (place, expected) in places.iter().zip(case["positions"].as_array().expect("positions")) {
            assert!((place[0] - expected[0].as_f64().expect("lon")).abs() <= tolerance && (place[1] - expected[1].as_f64().expect("lat")).abs() <= tolerance, "{name} {place:?}");
        }
        assert_eq!(places.len(), case["positions"].as_array().expect("positions").len(), "{name}");
    }
    for id in ["kmz", "shp"] {
        let (target, bytes) = export_bytes(&map(), id).expect(id);
        let format = FORMATS.iter().find(|format| format.id == id).expect("format");
        assert_eq!(target.extension, format.extensions[0]);
        assert_eq!(families(&read_back(id, &bytes)), families(&map()), "{id}");
    }
}

fn empty_map() -> GisMapSnapshot {
    crate::standards::v1::subsets::any::io::text::snapshot::empty_gis_map_snapshot()
}

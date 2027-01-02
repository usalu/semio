//! 🔁️ Every shipped example through every format: what a codec writes, it reads back and writes identically.

use crate::examples;
use crate::import::{any, epjson, idf, json, txt, zip};
use crate::export::report::object_of;
use crate::snapshot::EnergyModelSnapshot;

macro_rules! shipped {
    ($($module:ident),+) => {
        vec![$((examples::$module::ID, EnergyModelSnapshot::from_model(&examples::$module::model()).expect(stringify!($module)))),+]
    };
}

fn shipped_examples() -> Vec<(&'static str, EnergyModelSnapshot)> {
    shipped!(demo, bestest_600, bestest_600ff, bestest_610, bestest_620, bestest_630, bestest_640, bestest_650, bestest_900, bestest_900ff, bestest_910, bestest_920, bestest_930, bestest_940, bestest_950)
}

fn native(snapshot: &EnergyModelSnapshot) -> Vec<u8> {
    crate::export::json::serialize_bytes(snapshot).expect("native JSON")
}

#[test]
fn native_json_zip_and_text_keep_the_model_exactly() {
    for (id, snapshot) in shipped_examples() {
        let expected = native(&snapshot);
        assert_eq!(native(&json::deserialize_bytes(&expected).expect(id)), expected, "{id}: json");
        assert_eq!(native(&any::deserialize_bytes(&expected).expect(id).value), expected, "{id}: json by content");
        let archive = crate::export::zip::serialize_bytes(&snapshot).expect(id);
        assert_eq!(native(&zip::deserialize_bytes(&archive).expect(id)), expected, "{id}: zip");
        let text = <EnergyModelSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot);
        assert_eq!(native(&txt::deserialize_bytes(text.as_bytes()).expect(id).value), expected, "{id}: text");
    }
}

#[test]
fn native_json_retains_authored_doors_and_portable_weather() {
    use semio_framework_value::DslValue;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
    let corpus: DslValue = from_json_str(include_str!("../../🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json"), JsonMemberPolicy::Reject).unwrap();
    let weather: DslValue = from_json_str(include_str!("../../../🧬️schema/📸️snapshot/🌧️portable-weather/🧪️.json"), JsonMemberPolicy::Reject).unwrap();
    let link = weather.get("link").unwrap().clone();
    let capture = DslValue::object([("link".into(), link.clone()), ("source".into(), weather.get("source").unwrap().clone())]);
    let mut populated = corpus.get("completeModel").unwrap().clone();
    let doors: DslValue = from_json_str(include_str!("🚪️doors.json"), JsonMemberPolicy::Reject).unwrap();
    let DslValue::Object(fields) = &mut populated else { panic!("model fixture is not an object") };
    fields.retain(|(key, _)| key != "doors");
    fields.push(("doors".into(), doors.clone()));
    let mut absent = populated.clone();
    let DslValue::Object(fields) = &mut absent else { panic!("model fixture is not an object") };
    fields.retain(|(key, _)| key != "doors");
    let mut empty = populated.clone();
    let DslValue::Object(fields) = &mut empty else { panic!("model fixture is not an object") };
    fields.iter_mut().find(|(key, _)| key == "doors").unwrap().1 = DslValue::Array(vec![]);
    for (model, expected) in [(absent, DslValue::Array(vec![])), (empty, DslValue::Array(vec![])), (populated, doors)] {
        for portable in [DslValue::Null, capture.clone()] {
            let document = DslValue::object([("schema".into(), DslValue::String("energy.model".into())), ("model".into(), model.clone()), ("referencedModel".into(), DslValue::Null), ("weatherLink".into(), link.clone()), ("portableWeather".into(), portable.clone())]);
            let source = EnergyModelSnapshot::from_document(document).unwrap();
            let bytes = native(&source);
            let value: DslValue = from_json_str(std::str::from_utf8(&bytes).unwrap(), JsonMemberPolicy::Reject).unwrap();
            assert_eq!(value.get("model").unwrap().get("doors"), Some(&expected));
            assert_eq!(value.get("portableWeather"), Some(&portable));
            let restored = json::deserialize_bytes(&bytes).unwrap();
            assert_eq!(native(&restored), bytes);
        }
    }
}

#[test]
fn epjson_reads_back_what_it_wrote() {
    for (id, snapshot) in shipped_examples() {
        let written = crate::export::epjson::serialize_bytes_noticed(&snapshot).expect(id);
        let read = epjson::deserialize_bytes(&written.value).expect(id);
        assert!(read.notices.is_empty(), "{id}: {:?}", read.notices.iter().map(object_of).collect::<Vec<_>>());
        let again = crate::export::epjson::serialize_bytes(&read.value).expect(id);
        assert_eq!(String::from_utf8(again).unwrap(), String::from_utf8(written.value.clone()).unwrap(), "{id}: epJSON");
        assert_eq!(native(&any::deserialize_bytes(&written.value).expect(id).value), native(&read.value), "{id}: epJSON is recognized by content");
    }
}

#[test]
fn idf_reads_back_what_it_wrote() {
    for (id, snapshot) in shipped_examples() {
        let written = crate::export::idf::serialize(&snapshot).expect(id);
        let read = idf::deserialize_bytes(written.as_bytes()).expect(id);
        assert!(read.notices.is_empty(), "{id}: {:?}", read.notices.iter().map(object_of).collect::<Vec<_>>());
        assert_eq!(crate::export::idf::serialize(&read.value).expect(id), written, "{id}: IDF");
    }
}

/// 🚪️ The `.energy` text and the JSON document of the BIM energy export open and become EnergyPlus files without refusal.
#[test]
fn the_bim_energy_export_opens_and_exports_to_energyplus() {
    for (id, text, document) in [
        ("room", include_str!("../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️energy/🏠️room/🗣️.dsl.semio"), include_str!("../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️energy/🏠️room/🔋️model.json")),
        ("pair", include_str!("../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️energy/🏘️pair/🗣️.dsl.semio"), include_str!("../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️energy/🏘️pair/🔋️model.json")),
        ("stack", include_str!("../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️energy/🧱️stack/🗣️.dsl.semio"), include_str!("../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️energy/🧱️stack/🔋️model.json")),
    ] {
        let opened = any::deserialize_bytes(text.as_bytes()).expect(id).value;
        assert_eq!(native(&any::deserialize_bytes(document.as_bytes()).expect(id).value), native(&opened), "{id}: both carriers hold one model");
        let epjson = crate::export::epjson::serialize_noticed(&opened).expect(id);
        assert!(epjson.notices.iter().all(|notice| object_of(notice).0 == "ThermalEnclosure"), "{id}: {:?}", epjson.notices.iter().map(object_of).collect::<Vec<_>>());
        crate::export::idf::serialize(&opened).expect(id);
    }
}

#[test]
fn natural_idf_save_refuses_loss_and_explicit_export_keeps_the_conversion() {
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy::Reject};
    use semio_framework_value::DslValue;
    let law: DslValue = from_json_str(include_str!("natural-idf-save.json"), Reject).unwrap();
    let weather: DslValue = from_json_str(include_str!("../../../🧬️schema/📸️snapshot/🌧️portable-weather/🧪️.json"), Reject).unwrap();
    let link = weather.get("link").unwrap().clone();
    let capture = DslValue::object([("link".into(), link.clone()), ("source".into(), weather.get("source").unwrap().clone())]);
    for row in law.as_array().unwrap() {
        let multiplier = row["multiplier"].as_u64().unwrap() as u32;
        let mut model = if multiplier > 1 { examples::bestest_600::model() } else { crate::model::Model::default() };
        if multiplier > 1 { model.surfaces[0].multiplier = multiplier; }
        let (weather_link, portable) = match row["weather"].as_str().unwrap() {
            "linked" => (link.clone(), DslValue::Null),
            "portable" => (link.clone(), capture.clone()),
            _ => (DslValue::Null, DslValue::Null),
        };
        let mut document = EnergyModelSnapshot::document_value(&model);
        let DslValue::Object(fields) = &mut document else { panic!("model document is not an object") };
        fields.iter_mut().find(|(key, _)| key == "weatherLink").unwrap().1 = weather_link.clone();
        fields.iter_mut().find(|(key, _)| key == "portableWeather").unwrap().1 = portable.clone();
        let snapshot = EnergyModelSnapshot::from_document(document).unwrap();
        let explicit = crate::export::idf::serialize_noticed(&snapshot).unwrap();
        assert!(!explicit.value.is_empty());
        let ordinary = crate::export::idf::serialize_bytes(&snapshot);
        match row["expected"].as_str() {
            Some("links") => {
                assert!(ordinary.unwrap_err().contains("links or embedded data"));
                let reopened = json::deserialize_bytes(&native(&snapshot)).unwrap();
                assert_eq!(native(&reopened), native(&snapshot));
                assert_eq!(snapshot.selected_portable_weather().is_some(), row["weather"].as_str() == Some("portable"));
            }
            Some("settings") => {
                assert!(explicit.notices.iter().any(|note| note.code.as_str() == "epjson.surface.multiplier-dropped"));
                assert!(ordinary.unwrap_err().contains("authored settings"));
            }
            None => {
                assert!(explicit.notices.is_empty());
                assert_eq!(ordinary.unwrap(), explicit.value.into_bytes());
            }
            other => panic!("unknown expected natural IDF Save outcome: {other:?}"),
        }
    }
}

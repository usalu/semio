//! 🧪️ The language-neutral admission cases of `🧫️fixtures/🔣️.json`, written by an independent Python implementation.

use super::*;
use serde_json::Value;

fn read<T: serde::de::DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).expect("fixture value matches the model type")
}

#[test]
fn every_case_answers_the_stated_code_in_both_languages() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture parses");
    let context = &fixture["context"];
    let model = Model { plant_loops: read(&context["plantLoops"]), zone_equipment: read(&context["zoneEquipment"]), plant_equipment: read(&context["plantEquipment"]), ..Model::default() };
    for case in fixture["cases"].as_array().expect("cases") {
        let value = &case["value"];
        let actual = match case["check"].as_str().expect("check") {
            "zone-design" => zone_equipment_design_refusal(read(&value["equipmentType"]), read(&value["design"])),
            "shw" => read::<ShwSystemConfig>(value).refusal(),
            "plant-equipment" => read::<PlantEquipment>(value).refusal(),
            "loop-pump" => read::<LoopPump>(value).refusal(&model),
            "plant-connection" => read::<PlantConnection>(value).refusal(&model),
            "plant-loop" => read::<PlantLoopConfig>(value).refusal(),
            other => panic!("unknown check {other}"),
        };
        assert_eq!(actual, case["expected"].as_str(), "{}", case["name"]);
        for language in ["en", "de"] {
            assert!(actual.is_none_or(|code| hvac_reference_text(code, language).is_some()), "{}", case["name"]);
        }
    }
}

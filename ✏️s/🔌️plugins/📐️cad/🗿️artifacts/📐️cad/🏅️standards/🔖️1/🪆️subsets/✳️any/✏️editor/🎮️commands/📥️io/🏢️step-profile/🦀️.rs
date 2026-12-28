//! 🏢️ Native STEP classification from the active Building extension’s presentation-layer profile.

use semio_framework_pack_json::{self as json, Value};
use semio_s_artifact_cad_cad_inferences::validate_cad_computer_contributions;
use semio_s_artifact_cad_cad_io::{import_admission::CadImportFormat, CadImportedObject};
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;

fn building_layers(format: CadImportFormat, pane: CadPaneId, contributions: &str) -> Option<Value> {
    if format != CadImportFormat::Step || pane != CadPaneId::Building {
        return None;
    }
    let entry = validate_cad_computer_contributions(contributions)
        .into_iter()
        .find(|entry| entry.plugin_id == "cad-extension-aec-building" && entry.module_id == "aec-building")?;
    let manifest = json::parse(&entry.computers_json, json::JsonMemberPolicy::Reject).ok()?;
    let profiles = manifest.get("importProfiles")?.as_array()?;
    let profile = profiles.iter().find(|profile| profile.get("modelDefinitionId").and_then(Value::as_str) == Some(pane.model_definition_id()))?;
    profile.get("layerTypology").cloned()
}

fn building_typology<'a>(layers: &'a Value, layer: &str) -> Option<&'a str> {
    layers.get(&layer.trim().to_ascii_lowercase())?.as_str().filter(|typology| typology.starts_with("building.building."))
}

/// 🏷️ Classifies mapped Building STEP parts without changing their imported metadata or geometry.
pub(super) fn classify_imported_objects(format: CadImportFormat, pane: CadPaneId, contributions: &str, objects: &mut [CadImportedObject]) {
    let Some(layers) = building_layers(format, pane, contributions) else { return };
    for object in objects {
        if let Some(typology) = object.layer.as_ref().and_then(|layer| building_typology(&layers, &layer.name)) {
            object.classify(typology);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROFILE: &str = include_str!("../../../../../../../../../../🧩️extensions/🏢️aec-building/🧬️schema/step-import-profile.json");
    const CASES: &str = include_str!("../../../../../../../../../../🧩️extensions/🏢️aec-building/🧪️tests/🧫️fixtures/step-profile.json");

    #[test]
    fn native_step_profiles_apply_to_the_addressed_building_pane() {
        let parse = |text| json::parse(text, json::JsonMemberPolicy::Reject).expect("fixture JSON");
        let profile = parse(PROFILE);
        let fixture = parse(CASES);
        let layers = profile.get("layerTypology").expect("authored layers");
        for case in fixture.get("cases").and_then(Value::as_array).expect("cases") {
            let text = |key| case.get(key).and_then(Value::as_str).expect(key);
            let format = match text("format") {
                "step" => CadImportFormat::Step,
                "ifc" => CadImportFormat::Ifc,
                _ => panic!("unknown fixture format"),
            };
            let pane = match text("pane") {
                "building" => CadPaneId::Building,
                "shape" => CadPaneId::Shape,
                _ => panic!("unknown fixture pane"),
            };
            let profiles = json::object([("importProfiles".into(), json::array([json::object([
                ("modelDefinitionId".into(), Value::from(text("model"))),
                ("layerTypology".into(), layers.clone()),
            ])]))]);
            let rows = case.get("plugin").and_then(Value::as_str).into_iter().map(|plugin| json::object([
                ("pluginId".into(), Value::from(plugin)),
                ("topicContribution".into(), json::object([
                    ("topic".into(), Value::from(text("topic"))),
                    ("payload".into(), json::object([
                        ("appId".into(), Value::from(text("app"))),
                        ("moduleId".into(), Value::from(text("module"))),
                        ("computersJson".into(), Value::from(json::to_string(&profiles))),
                    ])),
                ])),
            ]));
            let contributions = json::to_string(&json::array(rows));
            let table = building_layers(format, pane, &contributions);
            let typology = table.as_ref().and_then(|table| building_typology(table, case.get("layer")?.as_str()?));
            assert_eq!(typology.unwrap_or("spatial.shape.imported"), text("expected"), "{}", text("name"));
        }
    }
}

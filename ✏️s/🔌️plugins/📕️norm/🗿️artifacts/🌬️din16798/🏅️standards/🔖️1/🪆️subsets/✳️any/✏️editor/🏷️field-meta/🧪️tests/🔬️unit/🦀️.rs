use super::*;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use semio_s_artifact_norm_din16798_scene as scene;

fn documents() -> Vec<Din16798Snapshot> {
    vec![Din16798Snapshot::compliant_office(), Din16798Snapshot::residential_method3(), Din16798Snapshot::noncompliant_office()]
}

fn assert_described(path: &str, unit: &str) {
    let meta = din16798_field_meta(path).unwrap_or_else(|| panic!("{path} has no field meta"));
    assert!(!meta.label.en.is_empty() && !meta.label.de.is_empty(), "{path} has no English and German label");
    assert_ne!(meta.label.en, meta.label.de, "{path} label is not translated");
    if unit != "1" && unit != "token" {
        assert_eq!(meta.unit(), Some(unit), "{path} unit");
    }
}

/// 🏷️ Every property the document schema knows, at its place in the document, is labelled in both languages and never by its stored key.
#[test]
fn no_label_of_a_schema_property_is_its_raw_key() {
    use semio_s_plugin_norm_app_surface::{field_label, resolve_field_meta};
    use semio_ui_locale::Locale;
    fn visit(node: &serde_json::Value, schema: &serde_json::Value, path: &str, seen: &mut Vec<String>) {
        if let Some(target) = node["$ref"].as_str() {
            let target = target.strip_prefix('#').and_then(|pointer| schema.pointer(pointer)).unwrap_or_else(|| panic!("{path}: {target} leads nowhere"));
            return visit(target, schema, path, seen);
        }
        for branch in ["anyOf", "oneOf"].iter().filter_map(|choice| node[*choice].as_array()).flatten() {
            visit(branch, schema, path, seen);
        }
        if node["items"].is_object() {
            visit(&node["items"], schema, &format!("{path}[0]"), seen);
        }
        for (key, property) in node["properties"].as_object().into_iter().flatten() {
            let path = if path.is_empty() { key.clone() } else { format!("{path}.{key}") };
            for locale in [Locale::En, Locale::De] {
                assert_ne!(&field_label(&path, resolve_field_meta(&path, Some(din16798_field_meta)), locale), key, "{path} shows its raw key");
            }
            seen.push(path.clone());
            visit(property, schema, &path, seen);
        }
    }
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/📸️snapshot/🔣️.json")).expect("snapshot schema");
    let mut seen = Vec::new();
    visit(&schema, &schema, "", &mut seen);
    for path in ["envelopePressureTest.permeabilityM3HM2", "siteWind.weatherReference", "steadyPressure.paths[0].kind", "zones[0].hourlyComfort.samples[0].operativeC", "ventSystems[0].inspectionEvidence.filterFindings"] {
        assert!(seen.iter().any(|known| known == path), "{path} is not reached");
    }
}

#[test]
fn every_handle_write_path_has_bilingual_meta_with_the_unit_of_the_binding() {
    for document in documents() {
        for handle in scene::handles(&document, &scene::entities_of(&document)) {
            for write in &handle.writes {
                assert_described(&write.path, &write.unit);
            }
        }
    }
}

#[test]
fn every_diagram_marker_binding_shares_the_unit_of_the_inspector() {
    for document in documents() {
        let report = semio_s_artifact_norm_din16798_inferences::evaluate(&document);
        for diagram in scene::diagrams(&document, &report, None) {
            for marker in &diagram.markers {
                if let Some(binding) = &marker.binding {
                    assert_described(&binding.path, &binding.unit);
                }
            }
        }
    }
}

#[test]
fn the_category_and_method_choices_speak_both_languages() {
    for path in ["zones[id=zone-office].comfortCategory", "zones[id=zone-office].ventMethod", "zones[id=zone-office].pollutionClass", "zones[id=zone-office].comfortModel", "zones[id=zone-office].mechanicalCooling"] {
        let meta = din16798_field_meta(path).unwrap_or_else(|| panic!("{path}"));
        let choices = meta.choices().unwrap_or_else(|| panic!("{path} offers choices"));
        assert!(choices.iter().all(|choice| !choice.label_en.is_empty() && !choice.label_de.is_empty()));
    }
    let tokens: Vec<&str> = din16798_field_meta("zones[id=zone-office].comfortCategory").and_then(|m| m.choices().map(|c| c.iter().map(|x| x.value).collect())).expect("category choices");
    assert_eq!(tokens, ["I", "II", "III", "IV"]);
    let modes: Vec<&str> = din16798_field_meta("zones[id=zone-office].comfortModel").and_then(|m| m.choices().map(|c| c.iter().map(|x| x.value).collect())).expect("comfort model choices");
    assert_eq!(modes, ["fixed_hvac", "fixed_hvac_seasonal_operating", "fixed_hvac_personal_fan", "adaptive"]);
    let states: Vec<&str> = din16798_field_meta("zones[id=zone-office].mechanicalCooling").and_then(|m| m.choices().map(|c| c.iter().map(|x| x.value).collect())).expect("mechanical cooling choices");
    assert_eq!(states, semio_s_artifact_norm_din16798_model::MechanicalCooling::NAMES);
}

#[test]
fn monthly_fan_and_inspection_evidence_have_localized_editable_metadata() {
    for (field, unit) in [("monthlyFanEvidence.m04Hours", "h"), ("monthlyFanEvidence.supplyPowerKw", "kW"), ("inspectionEvidence.supplyAirflowM3H", "m³/h"), ("inspectionEvidence.fanPowerKw", "kW"), ("inspectionEvidence.filterFindings", "token")] {
        let path = format!("ventSystems[id=vent-central].{field}");
        assert_described(&path, unit);
        assert!(semio_s_artifact_norm_din16798_mutations::EDIT_RULES.can_set_field(&path));
    }
}

/// 🎯️ Sends one picker value through the `setField` handler and applies the mutations it raises.
fn picked(document: &Din16798Snapshot, path: &str, value: &str) -> Din16798Snapshot {
    use semio_s_artifact_norm_din16798_mutations::{resolve_edit, Din16798Mutation};
    let json = serde_json::to_string(value).expect("JSON text");
    let emitted = semio_s_plugin_norm_app_surface::dispatch_set_field(document, path, &json, resolve_edit).unwrap_or_else(|fault| panic!("{path} refuses the offered choice {value}: {fault:?}"));
    assert_eq!(emitted.artifact_mutations.len(), 1, "{path} {value}");
    let outcome = <Din16798Mutation as semio_os_kernel::ColdMutation<Din16798Snapshot>>::diff(&emitted.artifact_mutations[0], document);
    assert!(outcome.worst_level().is_none(), "{path} {value} is refused by its mutation");
    semio_os_kernel::apply_diff_cold(outcome.diff(), document).expect("the choice applies")
}

fn offered(path: &str) -> Vec<&'static str> {
    din16798_field_meta(path).and_then(|meta| meta.choices().map(|choices| choices.iter().map(|choice| choice.value).collect())).unwrap_or_else(|| panic!("{path} offers choices"))
}

/// 🌍️ Every annex the picker offers loads and is the one the document then names.
#[test]
fn every_offered_annex_is_accepted_and_stored() {
    use semio_s_plugin_norm_compliance::AnnexChoice;
    let choices = offered("annex");
    assert_eq!(choices, ["En", "De"]);
    for start in [AnnexChoice::En, AnnexChoice::De] {
        for (choice, expected) in choices.iter().zip([AnnexChoice::En, AnnexChoice::De]).filter(|(_, expected)| *expected != start) {
            let document = Din16798Snapshot { annex: start, ..Din16798Snapshot::compliant_office() };
            assert_eq!(picked(&document, "annex", choice).annex, expected, "{choice}");
        }
    }
}

/// 🧽 Every optional inspection choice stores each offered state, and its first entry clears the state again and touches nothing else.
#[test]
fn every_offered_inspection_choice_is_stored_and_can_be_cleared() {
    use semio_framework_value::{DslValue, ToValue};
    let mut document = Din16798Snapshot::compliant_office();
    let empty = semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence::default();
    document.vent_systems[0].inspection_evidence = Some(empty.clone());
    let DslValue::Object(entries) = empty.to_value() else { panic!("inspection evidence is an object") };
    let base = format!("ventSystems[id={}].inspectionEvidence", document.vent_systems[0].id);
    let stored = |document: &Din16798Snapshot, field: &str| document.vent_systems[0].inspection_evidence.as_ref().and_then(|evidence| evidence.to_value().get(field).cloned());
    let mut optional = 0;
    for (field, _) in entries.iter().filter(|(_, value)| *value == DslValue::Null) {
        let path = format!("{base}.{field}");
        let Some(choices) = din16798_field_meta(&path).and_then(|meta| meta.choices()) else { continue };
        optional += 1;
        assert_eq!((choices[0].value, choices[0].label_en, choices[0].label_de), ("none", "Not given", "Nicht angegeben"), "{path}");
        for choice in &choices[1..] {
            let chosen = picked(&document, &path, choice.value);
            assert_eq!(stored(&chosen, field), Some(DslValue::String(choice.value.into())), "{path}");
            assert_eq!(picked(&chosen, &path, choices[0].value), document, "{path} is cleared from {}", choice.value);
        }
    }
    assert_eq!(optional, 19, "optional inspection choices");
    for field in ["originalDocuments", "subsequentAlterations"] {
        let edit = semio_s_plugin_norm_app_surface::NormEdit::SetField { path: format!("{base}.{field}"), value: DslValue::String("none".into()) };
        assert!(semio_s_artifact_norm_din16798_mutations::resolve_edit(&document, &edit).is_err(), "{field} is required");
    }
}

/// 🔗️ The ventilation system picker of a zone offers the systems of the document at hand, under names no list could know in advance, and links each of them.
#[test]
fn the_vent_system_picker_offers_and_links_the_systems_of_the_document() {
    use semio_framework_value::ToValue;
    use semio_s_plugin_norm_app_surface::{field_view, FieldControl, UnitSystem};
    let mut document = Din16798Snapshot::compliant_office();
    let mut second = document.vent_systems[0].clone();
    second.id = "roof-unit-7".into();
    second.name = "Roof unit 7".into();
    document.vent_systems.push(second);
    let ids: Vec<String> = document.vent_systems.iter().map(|vent| vent.id.clone()).collect();
    let path = format!("zones[id={}].ventSystemId", document.zones[0].id);
    let view = field_view(&path, &document.zones[0].vent_system_id.to_value(), &document.to_value(), semio_ui_locale::Locale::En, Some(din16798_field_meta), UnitSystem::Engineering);
    let FieldControl::EntityRef { to, options } = view.control else { panic!("{path} is not a reference picker") };
    assert_eq!(to, "ventSystems");
    assert_eq!(options.iter().map(|option| option.value.clone()).collect::<Vec<_>>(), ids);
    for id in ids.iter().rev() {
        document = picked(&document, &path, id);
        assert_eq!(&document.zones[0].vent_system_id, id);
    }
}

/// 🎛️ Every choice of every picker is what the document holds after its mutation, a class number included, and a text that is no class is refused.
#[test]
fn every_offered_choice_of_every_picker_is_stored_by_its_mutation() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din16798_model::{MonthlyFanEvidence, UnoccupiedVentilation, UnoccupiedVentilationOperation, VentilationInspectionEvidence};
    use semio_s_plugin_norm_app_surface::{get_value_at_path, NormEdit};
    let mut document = Din16798Snapshot::compliant_office();
    document.zones[0].unoccupied_ventilation = Some(UnoccupiedVentilation { operation: UnoccupiedVentilationOperation::NonResidentialPurge, assessed_area_m2: 200.0, zone_volume_m3: 600.0, minutes_before_occupancy: 60.0, residential_design_rate_l_per_s_m2: 0.0, outdoor_air_m3_h: 1200.0 });
    document.vent_systems[0].monthly_fan_evidence = Some(MonthlyFanEvidence::default());
    document.vent_systems[0].inspection_evidence = Some(VentilationInspectionEvidence::default());
    let (zone, vent) = (format!("zones[id={}]", document.zones[0].id), format!("ventSystems[id={}]", document.vent_systems[0].id));
    let heads = [String::new(), zone.clone(), format!("{zone}.unoccupiedVentilation"), vent.clone(), format!("{vent}.monthlyFanEvidence"), format!("{vent}.inspectionEvidence")];
    let root = document.to_value();
    let mut pickers = 0;
    for head in &heads {
        let node = if head.is_empty() { &root } else { get_value_at_path(&root, head).expect("the row is in the document") };
        let DslValue::Object(entries) = node else { panic!("{head} is an object") };
        for (field, _) in entries.iter() {
            let path = if head.is_empty() { field.to_string() } else { format!("{head}.{field}") };
            let Some(choices) = din16798_field_meta(&path).and_then(|meta| meta.choices()) else { continue };
            pickers += 1;
            let held = |document: &Din16798Snapshot| match get_value_at_path(&document.to_value(), &path).expect("the field stays in the document") {
                DslValue::String(text) => text.clone(),
                DslValue::Number(number) => number.as_f64().to_string(),
                DslValue::Null => "none".to_string(),
                other => panic!("{path} holds {other:?}"),
            };
            for choice in choices {
                let start = if held(&document) == choice.value {
                    let other = choices.iter().find(|other| other.value != choice.value).unwrap_or_else(|| panic!("{path} offers one choice only"));
                    picked(&document, &path, other.value)
                } else {
                    document.clone()
                };
                assert_eq!(held(&picked(&start, &path, choice.value)), choice.value, "{path}");
            }
        }
    }
    assert_eq!(pickers, include_str!("../../🦀️.rs").matches("FieldSpec::choice(").count(), "every picker of the table is reached");
    for token in ["", "-1", "2.5", "300", "two"] {
        let edit = NormEdit::SetField { path: format!("{vent}.sfpRequiredClass"), value: DslValue::String(token.into()) };
        assert!(semio_s_artifact_norm_din16798_mutations::resolve_edit(&document, &edit).is_err(), "sfpRequiredClass refuses {token:?}");
    }
}

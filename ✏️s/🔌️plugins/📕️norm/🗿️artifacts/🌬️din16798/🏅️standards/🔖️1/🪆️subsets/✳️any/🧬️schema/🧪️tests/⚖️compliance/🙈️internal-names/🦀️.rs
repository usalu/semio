//! 🙈️ What a visitor reads names no inside of the document: neither a field, a path nor the stored spelling of a choice.

use super::*;
use semio_s_artifact_norm_din16798_checks::CHOICE_FIELDS;
use semio_s_artifact_norm_din16798_model::{EnvelopePressureTestEvidence, InspectionMethod, LocalThermalComfortEvidence, MonthlyFanEvidence, ObservationState, SiteWindEvidence, VentilationInspectionEvidence};
use serde_json::Value;
use std::collections::BTreeSet;

/// 🏷️ The compound field names of the schema, as stored and as the program spells them, and its compound choice values; a name that begins with a single letter, such as `t_op_summer_c`, is no word of its own in the second spelling.
fn internal_names() -> BTreeSet<String> {
    fn collect(node: &Value, names: &mut BTreeSet<String>) {
        match node {
            Value::Object(entries) => {
                for name in entries.get("properties").and_then(Value::as_object).into_iter().flatten().map(|(name, _)| name).filter(|name| name.contains(char::is_uppercase)) {
                    let spelled = name.chars().fold(String::new(), |out, letter| if letter.is_uppercase() { format!("{out}_{}", letter.to_lowercase()) } else { format!("{out}{letter}") });
                    names.extend(spelled.find('_').filter(|at| *at > 1).map(|_| spelled.clone()));
                    names.insert(name.clone());
                }
                names.extend(entries.get("enum").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter(|value| compound(value)).map(str::to_owned));
                entries.values().for_each(|child| collect(child, names));
            }
            Value::Array(items) => items.iter().for_each(|child| collect(child, names)),
            _ => {}
        }
    }
    let mut names = BTreeSet::new();
    collect(&serde_json::from_str(include_str!("../../../📸️snapshot/🔣️.json")).expect("snapshot schema"), &mut names);
    names.extend(CHOICE_FIELDS.iter().flat_map(|field| field.words).map(|word| word.value).filter(|value| compound(value)).map(str::to_owned));
    names
}

fn compound(value: &str) -> bool {
    value.contains('_') || value.chars().zip(value.chars().skip(1)).any(|(left, right)| left.is_lowercase() && right.is_uppercase() && !value.starts_with("ePM"))
}

/// 🔎️ What `text` shows of the inside of the document.
fn internal_in(text: &str, names: &BTreeSet<String>) -> Vec<String> {
    let words = text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').filter(|word| names.contains(*word));
    words.chain(["[id=", "[]"].into_iter().filter(|mark| text.contains(mark))).map(str::to_owned).collect()
}

/// 🔢️ `document` with every decimal number set to `value`.
fn numbered(document: &Din16798Snapshot, value: f64) -> Din16798Snapshot {
    fn change(node: &mut Value, value: f64) {
        match node {
            Value::Number(number) if number.is_f64() => *node = value.into(),
            Value::Object(entries) => entries.values_mut().for_each(|child| change(child, value)),
            Value::Array(items) => items.iter_mut().for_each(|child| change(child, value)),
            _ => {}
        }
    }
    let mut tree = serde_json::to_value(document).expect("document json");
    change(&mut tree, value);
    serde_json::from_value(tree).expect("the changed document decodes")
}

/// 🗂️ An office with every optional record that adds rows of its own; `state` stands in every observed inspection state.
fn recorded(method: InspectionMethod, state: ObservationState) -> Din16798Snapshot {
    let mut document = Din16798Snapshot::compliant_office();
    document.envelope_pressure_test = Some(EnvelopePressureTestEvidence { permeability_m3_h_m2: 3.0, reference_area_m2: 400.0, reference_pressure_pa: 50.0, pressure_exponent: 0.67, test_reference: "blower door".into() });
    document.site_wind = Some(SiteWindEvidence { reference_wind_speed_mps: 4.0, site_roughness_factor: 1.0, site_topography_factor: 1.0, meteorological_roughness_factor: 1.0, meteorological_topography_factor: 1.0, weather_reference: "weather".into(), exposure_reference: "survey".into() });
    document.zones[0].local_thermal_comfort = Some(LocalThermalComfortEvidence { occupied_zone_basis: "seated".into(), head_air_temperature_c: Some(23.0), ankle_air_temperature_c: Some(21.0), floor_surface_temperature_c: Some(22.0), warm_ceiling_asymmetry_k: Some(3.0), cool_wall_asymmetry_k: None, cool_ceiling_asymmetry_k: None, warm_wall_asymmetry_k: None });
    document.zones[0].ventilation_effectiveness = Some(0.5);
    document.vent_systems[0].monthly_fan_evidence = Some(MonthlyFanEvidence { m01_hours: Some(700.0), ..Default::default() });
    document.vent_systems[0].inspection_evidence = Some(VentilationInspectionEvidence {
        inspection_method: Some(method),
        ahu_observation_state: Some(state),
        ductwork_state: Some(state),
        filter_gauge_status: Some(state),
        filter_warning_status: Some(state),
        filter_monitoring_reference: Some("record 7".into()),
        ..Default::default()
    });
    document
}

fn documents() -> Vec<Din16798Snapshot> {
    let shipped = [Din16798Snapshot::compliant_office(), Din16798Snapshot::noncompliant_office(), Din16798Snapshot::residential_method3()];
    let mut bases: Vec<Din16798Snapshot> = shipped.iter().flat_map(|document| [AnnexChoice::De, AnnexChoice::En].map(|annex| Din16798Snapshot { annex, ..document.clone() })).collect();
    for method in [InspectionMethod::Method1, InspectionMethod::Method2] {
        bases.extend([ObservationState::Unknown, ObservationState::Absent, ObservationState::Present, ObservationState::Inaccessible].map(|state| recorded(method, state)));
    }
    let mut all = bases.clone();
    all.extend(bases.iter().flat_map(|document| [0.0, -1.0, 1.0e19].map(|value| numbered(document, value))));
    for field in CHOICE_FIELDS {
        for value in field.words.iter().map(|word| word.value).chain(["", "no such choice", "coarse"]) {
            let mut document = Din16798Snapshot::compliant_office();
            let (zone, vent) = (&mut document.zones[0], &mut document.vent_systems[0]);
            *match field.field {
                "usageType" => &mut zone.usage_type,
                "comfortCategory" => &mut zone.comfort_category,
                "pollutionClass" => &mut zone.pollution_class,
                "comfortModel" => &mut zone.comfort_model,
                "ventMethod" => &mut zone.vent_method,
                "systemType" => &mut vent.system_type,
                "odaClass" => &mut vent.oda_class,
                "filterSupClass" => &mut vent.filter_sup_class,
                other => panic!("{other}"),
            } = value.into();
            all.push(document);
        }
    }
    for link in ["", "gone"] {
        let mut document = Din16798Snapshot::compliant_office();
        document.zones[0].vent_system_id = link.into();
        all.push(document.clone());
        document.vent_systems.clear();
        all.push(document);
    }
    let mut twice = Din16798Snapshot::compliant_office();
    twice.zones.push(twice.zones[0].clone());
    twice.vent_systems.push(twice.vent_systems[0].clone());
    twice.vent_systems.push(semio_s_artifact_norm_din16798_model::VentSystemDocument { id: "third".into(), ..twice.vent_systems[0].clone() });
    all.push(twice.clone());
    twice.zones[0].vent_system_id = "gone".into();
    all.push(twice);
    all.push(Din16798Snapshot { zones: vec![], vent_systems: vec![], ..Din16798Snapshot::compliant_office() });
    all
}

#[test]
fn no_text_of_a_check_names_an_internal_field() {
    let names = internal_names();
    assert!(names.len() > 250, "{}", names.len());
    for (text, found) in [("tOpSummerC is missing", vec!["tOpSummerC"]), ("the floor_area_m2", vec!["floor_area_m2"]), ("assume «fixed_hvac»", vec!["fixed_hvac"]), ("ePM1_80_G", vec!["ePM1_80_G"]), ("zones[id=a]", vec!["[id="]), ("θ_op, L_Aeq,nT and q_design; ePM1 ≥ 80 %, ODA2", vec![])] {
        assert_eq!(internal_in(text, &names), found, "{text}");
    }
    let mut found = BTreeSet::new();
    for document in documents() {
        for check in check_full_environment(&document).checks {
            let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
            for text in copies.flat_map(|copy| [copy.en.as_str(), copy.de.as_str()]) {
                found.extend(internal_in(text, &names).into_iter().map(|name| format!("{}: {name} in {text}", check.id)));
            }
        }
    }
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.into_iter().take(40).collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_words_of_a_check_are_the_labels_of_the_editor() {
    for field in CHOICE_FIELDS {
        let meta = din16798_field_meta(field.field).unwrap_or_else(|| panic!("{} has no label", field.field));
        assert_eq!((field.en, field.de), (meta.label.en, meta.label.de), "{}", field.field);
        let choices = meta.choices().unwrap_or_else(|| panic!("{} offers choices", field.field));
        let mut shared = 0;
        for word in field.words {
            if let Some(choice) = choices.iter().find(|choice| choice.value == word.value) {
                assert_eq!((word.en, word.de), (choice.label_en, choice.label_de), "{} {}", field.field, word.value);
                shared += 1;
            }
        }
        assert!(shared >= 3, "{}: {shared} shared choices", field.field);
    }
}

/// 🗣️ The sentences about a doubled identifier, a broken link and an unknown choice name the rows and speak both languages.
#[test]
fn the_sentences_about_wrong_entries_name_the_room_and_the_system() {
    let mut document = Din16798Snapshot::compliant_office();
    let mut twin = document.zones[0].clone();
    twin.name = "Second office".into();
    twin.vent_system_id = "gone".into();
    twin.comfort_model = String::new();
    document.zones.push(twin);
    document.vent_systems[0].system_type = "fan".into();
    let report = check_full_environment(&document);
    let said = |start: &str, en: &str, de: &str| {
        let texts: Vec<_> = report.checks.iter().filter(|check| check.id.starts_with(start)).map(|check| &check.explanation).collect();
        assert!(texts.iter().any(|text| text.en.contains(en) && text.de.contains(de)), "{start}: {texts:?}");
    };
    said("din16798.integrity.duplicate.zones.", "2 rooms share the identifier «zone-office»: «Open office», «Second office».", "2 Räume tragen dieselbe Kennung «zone-office»: «Open office», «Second office».");
    said("din16798.zone.ventSystem.", "The room «Second office» is linked to a ventilation system with the identifier «gone»", "Der Raum «Second office» ist mit einer Lüftungsanlage der Kennung «gone» verknüpft");
    said("din16798.integrity.unrecognised.comfortModel.", "Room «Second office». Comfort evaluation model is not entered. The other checks assume «Fixed HVAC (PMV/PPD)»", "Raum «Second office». Komfortbewertungsmodell ist nicht eingetragen. Die übrigen Nachweise nehmen «Feste HVAC-Grenzen (PMV/PPD)»");
    said("din16798.integrity.unrecognised.systemType.", "System type: «fan» is not one of the choices.", "Anlagentyp: «fan» steht nicht zur Auswahl.");
}

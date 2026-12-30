//! 🔽️ Every choice a DIN 4108 document picker offers changes a result, is named by a check that stays open, or shares its result for a stated reason.

use crate::field_meta::*;
use semio_s_artifact_norm_din4108_checks::choices;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_norm_din4108_checks::part_10;
use semio_s_artifact_norm_din4108_inferences::evaluate;
use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use semio_s_plugin_norm_compliance::{CheckResult, CheckStatus};

fn place(value: &mut DslValue, path: &str, new: &DslValue) -> usize {
    let (field, rest) = path.split_once('.').map_or((path, None), |(field, rest)| (field, Some(rest)));
    let DslValue::Object(entries) = value else { return 0 };
    let Some((_, found)) = entries.iter_mut().find(|(key, _)| key == field.trim_end_matches("[]")) else { return 0 };
    match (rest, found) {
        (None, found) => {
            *found = new.clone();
            1
        }
        (Some(rest), DslValue::Array(items)) => items.iter_mut().map(|item| place(item, rest, new)).sum(),
        (Some(rest), found) => place(found, rest, new),
    }
}

fn picked(path: &str, value: &str) -> DslValue {
    match (path, value) {
        ("hasMechanicalVentilation" | "bb2DetailsConform", flag) => DslValue::Bool(flag == "true"),
        (_, text) => DslValue::String(text.into()),
    }
}

fn checks(context: &serde_json::Value, path: &str, value: &str) -> Vec<CheckResult> {
    let mut document = Din4108Snapshot::compliant_etics_dwelling().with_timber_frame_wall().to_value();
    for edit in context.as_array().unwrap() {
        let new = edit[1].as_f64().map_or_else(|| DslValue::String(edit[1].as_str().unwrap().into()), DslValue::float);
        assert!(place(&mut document, edit[0].as_str().unwrap(), &new) > 0, "{edit}");
    }
    assert!(place(&mut document, path, &picked(path, value)) > 0, "{path}");
    evaluate(&Din4108Snapshot::from_value(document).expect("document")).checks
}

#[test]
fn every_offered_choice_changes_a_result_or_is_refused() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut pickers = 0;
    for (path, spec) in TABLE {
        let Some(choices) = spec.choices() else { continue };
        pickers += 1;
        let results: Vec<(Vec<String>, bool)> = choices.iter().map(|choice| {
            let rows: Vec<CheckResult> = fixture["contexts"].as_array().unwrap().iter().flat_map(|context| checks(context, path, choice.value)).collect();
            let named = (path.ends_with("Class") || path.ends_with(".applicationType")) && rows.iter().any(|check| check.status == CheckStatus::UnverifiedBasis && check.explanation.en.split(|letter: char| !letter.is_alphanumeric()).any(|word| word == choice.value));
            (rows.iter().map(|check| format!("{} {:?} {:?} {:?}", check.id, check.status, check.computed, check.limit)).collect(), named)
        }).collect();
        for (index, first) in choices.iter().enumerate() {
            for (other, second) in choices.iter().enumerate().skip(index + 1) {
                let reached = results[index].0 != results[other].0 || (results[index].1 && results[other].1);
                let shared = fixture["same"].as_array().unwrap().iter().any(|group| {
                    let values = group["values"].as_array().unwrap();
                    group["path"] == *path && values.iter().any(|value| value == first.value) && values.iter().any(|value| value == second.value)
                });
                assert_eq!(reached, !shared, "{path}: {} and {}", first.value, second.value);
            }
        }
    }
    assert_eq!(pickers, 17);
}

#[test]
fn every_offered_application_type_fits_a_position() {
    let document = Din4108Snapshot::compliant_etics_dwelling();
    let choices = din4108_field_meta("elements[0].layers[0].applicationType").and_then(|meta| meta.choices()).expect("application types");
    assert_eq!(choices.iter().map(|choice| choice.value).collect::<Vec<_>>(), part_10::APPLICATION_TYPES);
    for choice in choices {
        let fits = ["exterior", "ground", "cellar", "garage", "unheated", "otherHeated"].iter().any(|adjacent| {
            document.elements.iter().any(|element| {
                let mut element = element.clone();
                element.adjacent = (*adjacent).into();
                (0..element.layers.len()).any(|index| part_10::required_application_types(&element, index).contains(&choice.value))
            })
        });
        assert!(fits, "{} is accepted nowhere", choice.value);
    }
}

#[test]
fn a_climate_region_the_standard_does_not_have_is_refused_with_its_field() {
    let mut document = Din4108Snapshot::compliant_etics_dwelling().to_value();
    assert_eq!(place(&mut document, "climateZone", &DslValue::String("Zone4".into())), 1);
    let refused = Din4108Snapshot::from_value(document).unwrap_err().to_string();
    assert!(refused.contains("climateZone") && refused.contains("Zone4"), "{refused}");
}

#[test]
fn a_class_without_a_confirmed_meaning_is_marked() {
    for class in ["tk", "tf"] {
        let rows = checks(&serde_json::json!([]), "elements[].layers[].tensileClass", class);
        let marked = rows.iter().filter(|check| check.id.starts_with("din4108-10.app.") && check.explanation.en.contains(&format!("Meaning not confirmed: {class}"))).count();
        assert!(marked > 0 && rows.iter().all(|check| check.explanation.en.contains("Meaning not confirmed") == check.explanation.de.contains("Bedeutung nicht bestätigt")), "{class}");
    }
}

#[test]
fn a_summer_limit_that_is_not_recorded_stays_open_and_names_its_field() {
    for (path, value, field) in [
        ("zones[].nightVentilation", "", "nightVentilation"),
        ("zones[].heaviness", "", "heaviness"),
        ("zones[].windows[].orientation", "", "orientation"),
    ] {
        let rows = checks(&serde_json::json!([]), path, value);
        let summer: Vec<&CheckResult> = rows.iter().filter(|check| check.id.starts_with("din4108-2.summer.")).collect();
        assert!(!summer.is_empty());
        for check in summer {
            assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{path} = {value}");
            assert_eq!(check.limit.value, 0.0, "{path} = {value}");
            assert!(check.remedies.iter().any(|remedy| remedy.target.path.contains(field)), "{path} = {value}: {:?}", check.remedies);
        }
    }
}

#[test]
fn the_pickers_and_the_report_share_one_table_of_labels() {
    let pickers: Vec<_> = TABLE.iter().filter_map(|(path, spec)| Some((*path, spec.choices()?.iter().map(|choice| (choice.value, choice.label_en, choice.label_de)).collect::<Vec<_>>()))).collect();
    let shared: Vec<_> = choices::FIELDS.iter().map(|(path, choices)| (*path, choices.iter().map(|choice| (choice.value, choice.en, choice.de)).collect::<Vec<_>>())).collect();
    assert_eq!(pickers, shared);
}

use crate::evaluate;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_norm_din4108_model::{CaseNumber, CaseRow, CaseText, Din4108Snapshot, EnvelopeElement, LayerSegment};
use semio_s_artifact_norm_din4108_checks::choices;
use semio_s_plugin_norm_compliance::design_case::InputChoice;
use semio_s_plugin_norm_compliance::CheckStatus;
use std::collections::BTreeSet;

#[path = "../../⚖️checks/🧪️tests/🗣️report-words/🦀️.rs"]
mod report_words;
use report_words::{decimal_points, raw_choices, sentences};

fn edited(case: &serde_json::Value) -> Din4108Snapshot {
    let mut root = Din4108Snapshot::compliant_etics_dwelling().to_value();
    for edit in case["edits"].as_array().into_iter().flatten() {
        semio_s_plugin_norm_app_surface::set_value_at_path(&mut root, edit[0].as_str().unwrap(), DslValue::float(edit[1].as_f64().unwrap())).expect("set");
    }
    let mut document = Din4108Snapshot::from_value(root).expect("decode");
    if let Some(segments) = case["segments"].as_array() {
        let wall = document.elements.iter_mut().find(|element| element.id == "wall-north").unwrap();
        let layer = wall.layers.iter_mut().find(|layer| layer.id == "eps").unwrap();
        layer.segments = segments
            .iter()
            .map(|row| LayerSegment { id: row[0].as_str().unwrap().into(), material_id: String::new(), fraction: row[1].as_f64().unwrap(), lambda: row[2].as_f64().unwrap(), mu: row[3].as_f64().unwrap_or(10.0), density: 20.0 })
            .collect();
    }
    if case["site"].as_bool() == Some(true) {
        document.cases.push(CaseRow {
            id: "site".into(),
            label_en: "Site".into(),
            label_de: "Standort".into(),
            entry_id: "DINA-01".into(),
            numbers: vec![CaseNumber { id: "site_elevation".into(), value: 100.0 }],
            texts: vec![CaseText { id: "period_conditions".into(), value: "confirmed".into() }],
        });
    }
    if let Some(ventilation) = case["ventilation"].as_bool() {
        document.has_mechanical_ventilation = ventilation;
    }
    if let Some(volume) = case["envelopeTestVolume"].as_f64() {
        document.cases.push(CaseRow { id: "envelope-test".into(), label_en: "Envelope test".into(), label_de: "Hüllflächenprüfung".into(), entry_id: "G26-02".into(), numbers: vec![CaseNumber { id: "test_volume".into(), value: volume }], texts: vec![] });
    }
    if let Some(usage) = case["usage"].as_str() {
        document.usage = usage.into();
    }
    for (id, adjacent) in case["adjacent"].as_object().into_iter().flatten() {
        document.elements.iter_mut().find(|element| &element.id == id).unwrap().adjacent = adjacent.as_str().unwrap().into();
    }
    if let Some(openings) = case["openings"].as_array() {
        let layers = document.elements.iter().find(|element| Some(element.id.as_str()) == case["openingLayers"].as_str()).map_or_else(Vec::new, |element| element.layers.clone());
        document.zones.iter_mut().find(|zone| zone.id == "zone-living").unwrap().windows.clear();
        document.elements.extend(openings.iter().enumerate().map(|(index, area)| EnvelopeElement {
            id: format!("opening-{index}"),
            kind: case["openingKind"].as_str().unwrap_or("window").into(),
            zone_id: "zone-living".into(),
            orientation_deg: case["openingAngles"][0].as_f64().unwrap_or(180.0),
            inclination_deg: case["openingAngles"][1].as_f64().unwrap_or(90.0),
            adjacent: "exterior".into(),
            area_m2: area.as_f64().unwrap(),
            delta_u_g: 0.0,
            delta_u_f: 0.0,
            delta_u_r: 0.0,
            layers: layers.clone(),
        }));
    }
    document
}

#[test]
fn an_uncomputable_check_names_its_field_instead_of_passing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let report = evaluate(&edited(case));
        for (id, expected) in case["checks"].as_object().unwrap() {
            let check = report.checks.iter().find(|check| &check.id == id).unwrap_or_else(|| panic!("{}: {id} is missing", case["id"]));
            let expected = match expected.as_str().unwrap() {
                "pass" => CheckStatus::Pass,
                "fail" => CheckStatus::Fail,
                "notApplicable" => CheckStatus::NotApplicable,
                "unverifiedBasis" => CheckStatus::UnverifiedBasis,
                other => panic!("unknown status {other}"),
            };
            assert_eq!(check.status, expected, "{}: {id}: {}", case["id"], check.explanation.en);
            assert_ne!(check.explanation.en, check.explanation.de, "{}: {id}", case["id"]);
            for part in case["says"][id].as_array().into_iter().flatten().map(|part| part.as_str().unwrap()) {
                assert!(check.explanation.en.contains(part), "{}: {id} does not say {part}: {}", case["id"], check.explanation.en);
            }
            for part in case["saysGerman"][id].as_array().into_iter().flatten().map(|part| part.as_str().unwrap()) {
                assert!(check.explanation.de.contains(part), "{}: {id} does not say {part}: {}", case["id"], check.explanation.de);
            }
            for part in case["omits"][id].as_array().into_iter().flatten().map(|part| part.as_str().unwrap()) {
                assert!(!check.explanation.en.contains(part), "{}: {id} says {part}: {}", case["id"], check.explanation.en);
            }
            if let Some(asked) = case["asks"][id].as_array() {
                let targets: Vec<&str> = check.remedies.iter().map(|remedy| remedy.target.path.as_str()).collect();
                assert_eq!(targets, asked.iter().map(|path| path.as_str().unwrap()).collect::<Vec<_>>(), "{}: {id}", case["id"]);
                for remedy in &check.remedies {
                    assert!(!remedy.applicable, "{}: {id} offers an assumed value", case["id"]);
                    assert!(check.explanation.en.contains(&remedy.target.label.en) && check.explanation.de.contains(&remedy.target.label.de), "{}: {id} does not name the field: {}", case["id"], check.explanation.en);
                }
            }
            let Some(path) = case["path"].as_str() else { continue };
            assert_eq!(check.subject.path, path, "{}: {id}", case["id"]);
            assert_eq!(check.remedies.len(), 1, "{}: {id}", case["id"]);
            assert_eq!(check.remedies[0].target.path, path, "{}: {id}", case["id"]);
            assert!(!check.remedies[0].applicable, "{}: {id} offers an assumed value", case["id"]);
            assert_ne!(check.remedies[0].action.en, check.remedies[0].action.de, "{}: {id}", case["id"]);
        }
    }
}

#[test]
fn every_german_sentence_writes_the_decimal_comma() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        for check in evaluate(&edited(case)).checks {
            for text in sentences(&check) {
                assert_eq!(decimal_points(&text.de, &text.en), Vec::<&str>::new(), "{}: {}: {}", case["id"], check.id, text.de);
            }
        }
    }
}

/// 🆔️ Marks every id of the document and every reference to it, so that a sentence that names an entity never repeats a stored choice; the ids inside design cases are input keys and stay.
fn mark_ids(value: &mut DslValue) {
    match value {
        DslValue::Object(entries) => {
            for (key, inner) in entries.iter_mut().filter(|(key, _)| key.as_str() != "cases") {
                match inner {
                    DslValue::String(id) if ["id", "zoneId"].contains(&key.as_str()) => *id = format!("id-{id}"),
                    _ => mark_ids(inner),
                }
            }
        }
        DslValue::Array(items) => items.iter_mut().for_each(mark_ids),
        _ => {}
    }
}

/// 🏷️ The field names of the document that are no plain words.
fn field_names(value: &DslValue, found: &mut BTreeSet<String>) {
    match value {
        DslValue::Object(entries) => {
            for (key, inner) in entries.iter() {
                if key.contains(|sign: char| sign.is_ascii_uppercase() || sign == '_') {
                    found.insert(key.clone());
                }
                field_names(inner, found);
            }
        }
        DslValue::Array(items) => items.iter().for_each(|item| field_names(item, found)),
        _ => {}
    }
}

fn pick(value: &mut DslValue, field: &str, picked: &DslValue) -> usize {
    match value {
        DslValue::Object(entries) => entries
            .iter_mut()
            .map(|(key, inner)| match inner {
                DslValue::Object(_) | DslValue::Array(_) => pick(inner, field, picked),
                _ if key.as_str() == field => {
                    *inner = picked.clone();
                    1
                }
                _ => 0,
            })
            .sum(),
        DslValue::Array(items) => items.iter_mut().map(|item| pick(item, field, picked)).sum(),
        _ => 0,
    }
}

fn assert_no_raw_choice(document: &Din4108Snapshot, offered: &[InputChoice], place: &str) {
    let mut tree = document.to_value();
    mark_ids(&mut tree);
    let mut fields = BTreeSet::new();
    field_names(&tree, &mut fields);
    for check in evaluate(&Din4108Snapshot::from_value(tree).expect("decode")).checks {
        for text in sentences(&check) {
            for (sentence, german) in [(&text.en, false), (&text.de, true)] {
                assert_eq!(raw_choices(sentence, offered, german), Vec::<&str>::new(), "{place}: {}: {sentence}", check.id);
                let named: Vec<_> = sentence.split(|sign: char| !sign.is_alphanumeric() && sign != '_').filter(|word| fields.contains(*word)).collect();
                assert_eq!(named, Vec::<&str>::new(), "{place}: {}: {sentence}", check.id);
            }
        }
    }
}

#[test]
fn every_stored_choice_stands_in_a_sentence_by_its_label() {
    let offered: Vec<InputChoice> = choices::FIELDS.iter().flat_map(|(_, choices)| choices.iter()).copied().collect();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        assert_no_raw_choice(&edited(case), &offered, &case["id"].to_string());
    }
    for (path, choices) in choices::FIELDS.iter().copied() {
        let field = path.rsplit('.').next().unwrap();
        for choice in choices {
            let picked = if choices == choices::BOOL { DslValue::Bool(choice.value == "true") } else { DslValue::String(choice.value.into()) };
            let mut document = Din4108Snapshot::compliant_etics_dwelling().to_value();
            assert!(pick(&mut document, field, &picked) > 0, "{path}");
            assert_no_raw_choice(&Din4108Snapshot::from_value(document).expect("decode"), &offered, &format!("{path} = {}", choice.value));
        }
    }
}

/// 🔎️ What `text` shows of the inside of the document: a path, or one of `names` as a whole word.
fn internal_in(text: &str, names: &BTreeSet<String>) -> Vec<String> {
    let words = text.split(|sign: char| !sign.is_alphanumeric() && sign != '_').filter(|word| names.contains(*word));
    words.chain(["[id=", "[]"].into_iter().filter(|mark| text.contains(mark))).map(str::to_owned).collect()
}

fn each_number(value: &mut DslValue, new: f64) {
    match value {
        DslValue::Number(_) => *value = DslValue::float(new),
        DslValue::Object(entries) => entries.iter_mut().for_each(|(_, inner)| each_number(inner, new)),
        DslValue::Array(items) => items.iter_mut().for_each(|item| each_number(item, new)),
        _ => {}
    }
}

fn double_rows(value: &mut DslValue) {
    match value {
        DslValue::Object(entries) => entries.iter_mut().for_each(|(_, inner)| double_rows(inner)),
        DslValue::Array(items) => {
            items.iter_mut().for_each(double_rows);
            items.extend(items.first().cloned());
        }
        _ => {}
    }
}

/// 🙈️ No text of a check shows a reader the internal name of a field or a list or a document path: titles, explanations, remedies and subjects, in English and German, of complete, incomplete, senseless, unlinked and doubled documents.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    let full = Din4108Snapshot::compliant_etics_dwelling().with_timber_frame_wall().to_value();
    let mut names = BTreeSet::new();
    field_names(&full, &mut names);
    let spelled: Vec<String> = names.iter().map(|name| name.chars().fold(String::new(), |out, letter| if letter.is_uppercase() { format!("{out}_{}", letter.to_lowercase()) } else { format!("{out}{letter}") })).collect();
    names.extend(spelled);
    assert!(names.len() > 50, "{names:?}");
    for (text, found) in [("Duplicate thermalBridges id", vec!["thermalBridges"]), ("rh_int must be positive", vec!["rh_int"]), ("elements[id=a].layers", vec!["[id="]), ("ΔU_g = 0, S_vorh, f_Rsi, n50 and Layers of element 'a'", vec![])] {
        assert_eq!(internal_in(text, &names), found, "{text}");
    }
    let changed = |change: &dyn Fn(&mut DslValue)| {
        let mut document = full.clone();
        change(&mut document);
        Din4108Snapshot::from_value(document).expect("decode")
    };
    let unlinked = changed(&|document| {
        for field in ["zoneId", "materialId"] {
            assert!(pick(document, field, &DslValue::String("gone".into())) > 0, "{field}");
        }
    });
    let mut documents = vec![changed(&|_| {}), Din4108Snapshot::failing_thin_insulation(), unlinked, changed(&double_rows)];
    documents.extend([0.0, -1.0, 1.0e19].map(|new| changed(&|document| each_number(document, new))));
    documents.push(Din4108Snapshot { zones: vec![], elements: vec![], thermal_bridges: vec![], ..Din4108Snapshot::default() });
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    documents.extend(fixture["cases"].as_array().unwrap().iter().map(edited));
    let checks: Vec<_> = documents.iter().flat_map(|document| evaluate(document).checks).collect();
    for family in ["duplicate.zones.", "duplicate.elements.", "duplicate.thermalBridges.", "duplicate.cases.", "duplicate.windows.", "duplicate.layers.", "duplicate.segments.", "elements.", "layers.", "segments."] {
        assert!(checks.iter().any(|check| check.id.starts_with(&format!("din4108.integrity.{family}"))), "no document shows {family}");
    }
    let mut found = BTreeSet::new();
    for check in &checks {
        let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
        for text in copies.flat_map(|copy| [copy.en.as_str(), copy.de.as_str()]) {
            found.extend(internal_in(text, &names).into_iter().map(|name| format!("{}: {name} in {text}", check.id)));
        }
    }
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.into_iter().collect::<Vec<_>>().join("\n"));
}

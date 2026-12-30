use super::*;
use semio_s_plugin_norm_compliance::german_check_leaks;

#[test]
fn every_catalogue_entry_explains_missing_input_in_both_languages() {
    let mut leaks = Vec::new();
    for entry in registry() {
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            let case = Case::new("probe", annex);
            if let Err(refusal) = evaluate_outcomes(entry.id, &case) {
                assert!(refusal.en != refusal.de && !refusal.fields.is_empty(), "{}: {refusal}", entry.id);
            }
            leaks.extend(german_check_leaks(&evaluate_case(entry.id, &case)));
        }
    }
    assert!(leaks.is_empty(), "English sentences in German check texts: {leaks:#?}");
}

/// 🗣️ Whatever inputs of an entry are missing together, the German sentence with their labels reads as German.
#[test]
fn every_input_label_fits_a_german_refusal() {
    for entry in registry().into_iter().filter(|entry| !entry.inputs.is_empty()) {
        let copy = Refusal::missing_all(entry.inputs).copy::<En1990Cases>(entry.id);
        assert!(!semio_s_plugin_norm_compliance::looks_english(&copy.de) && !copy.de.contains("{label}"), "{}: {}", entry.id, copy.de);
    }
}

#[test]
fn every_refusal_is_bilingual_and_names_an_input() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1990Cases>();
}

/// 🚫️ A wrong value of a stored case is refused with the code and the inputs of the fixture, and the refused row points at each of these inputs.
#[test]
fn every_refusal_names_the_input_to_correct() {
    let read = |text: &str| -> Vec<serde_json::Value> { serde_json::from_str(text).expect("fixture json") };
    let stored = read(include_str!("../../../../../../🧪️tests/🧫️fixtures/📇️catalogue/🔣️.json"));
    for wrong in read(include_str!("../../../../../../🧪️tests/🧫️fixtures/📇️catalogue/refusals.json")) {
        let entry = wrong["entry"].as_str().expect("entry");
        let base = stored.iter().find(|case| case["id"] == wrong["from"] && case["entry"] == wrong["entry"]).unwrap_or_else(|| panic!("no stored case {wrong}"));
        let mut case = Case::new("refused", if base["annex"] == "De" { AnnexChoice::De } else { AnnexChoice::En });
        for source in [base, &wrong] {
            case.num.extend(source["num"].as_object().expect("num").iter().map(|(key, value)| (key.clone(), value.as_f64().expect("number"))));
            case.text.extend(source["text"].as_object().expect("text").iter().map(|(key, value)| (key.clone(), value.as_str().expect("text").to_owned())));
        }
        for key in wrong["drop"].as_array().expect("drop").iter().filter_map(|key| key.as_str()) {
            case.num.remove(key);
            case.text.remove(key);
        }
        let refusal = evaluate_outcomes(entry, &case).err().unwrap_or_else(|| panic!("accepted: {wrong}"));
        let mut fields: Vec<&str> = wrong["fields"].as_array().expect("fields").iter().filter_map(|key| key.as_str()).collect();
        assert_eq!((refusal.code, refusal.fields.iter().map(String::as_str).collect::<Vec<_>>()), (wrong["code"].as_str().expect("code"), fields.clone()), "{wrong}");
        let rows = evaluate_case(entry, &case);
        let [row] = rows.as_slice() else { panic!("{wrong}: {rows:#?}") };
        let mut named: Vec<&str> = row.remedies.iter().filter_map(|remedy| remedy.target.path.rsplit_once("[id=")?.1.strip_suffix("].value")).collect();
        named.sort_unstable();
        fields.sort_unstable();
        assert_eq!(named, fields, "{wrong}");
    }
}

/// 🇩🇪️ The steps of every stored case read as German: no English sentence, no English word of a combination and the decimal comma in every calculated number, while equation numbers keep their point.
#[test]
fn every_stored_case_is_calculated_in_german_with_a_decimal_comma() {
    let stored: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/📇️catalogue/🔣️.json")).expect("fixture json");
    let mut found = Vec::new();
    for item in &stored {
        let (entry, id) = (item["entry"].as_str().expect("entry"), item["id"].as_str().expect("id"));
        let mut case = Case::new(id, if item["annex"] == "De" { AnnexChoice::De } else { AnnexChoice::En });
        case.num.extend(item["num"].as_object().expect("num").iter().map(|(key, value)| (key.clone(), value.as_f64().expect("number"))));
        case.text.extend(item["text"].as_object().expect("text").iter().map(|(key, value)| (key.clone(), value.as_str().expect("text").to_owned())));
        let checks = evaluate_case(entry, &case);
        found.extend(german_check_leaks(&checks));
        for check in &checks {
            let (en, de) = (&check.explanation.en, &check.explanation.de);
            let words = [" vs ", "leading=", "group=", "without=", "Table ", "iterations", "unknown", " with "];
            if words.iter().any(|word| de.contains(word)) || *de != german_steps(de) || (german_steps(en) != *en && !de.contains(',')) {
                found.push(format!("{}: {de}", check.id));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(german_steps("6.10 leading=Q1 G*1.3500 Q1*1.5000 (A1.2) 2.5000e5 and 1.12345"), "6.10 leading=Q1 G*1,3500 Q1*1,5000 (A1.2) 2,5000e5 and 1.12345");
}

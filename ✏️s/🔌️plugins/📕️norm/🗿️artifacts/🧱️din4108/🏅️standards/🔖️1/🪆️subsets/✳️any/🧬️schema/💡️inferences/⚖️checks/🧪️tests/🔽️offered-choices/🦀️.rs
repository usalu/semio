//! 🔽️ Every choice a DIN 4108 design case offers reaches its own result, is refused, or shares its result for a stated reason; every input left empty is named.

use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, CaseValues, DesignCase, InputKind, declared, issues};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus};
use std::collections::BTreeSet;

#[path = "../🗣️report-words/🦀️.rs"]
mod report_words;
use report_words::{decimal_points, raw_choices, sentences};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn enter(values: &mut CaseValues, inputs: &serde_json::Value) {
    for (key, value) in inputs.as_object().unwrap() {
        if let Some(number) = value.as_f64() {
            values.numbers.insert(key.clone(), number);
        } else {
            values.texts.insert(key.clone(), value.as_str().unwrap().into());
        }
    }
}

fn base(fixture: &serde_json::Value, entry: &CaseEntry) -> DesignCase {
    let mut values = CaseValues::default();
    enter(&mut values, &fixture["bases"][entry.id]);
    let case = DesignCase { id: "case".into(), label_en: entry.en.into(), label_de: entry.de.into(), entry_id: entry.id.into(), values };
    assert_eq!(issues::<Din4108Cases>(entry, &case.values), Vec::new(), "{}", entry.id);
    case
}

fn numbers(check: &CheckResult) -> String {
    format!("{:?} {:?} {:?}", check.status, check.computed, check.limit)
}

#[test]
fn every_offered_choice_reaches_its_own_result_or_is_refused() {
    let fixture = fixture();
    let rows = fixture["choices"].as_array().unwrap();
    let mut offered = 0;
    for entry in Din4108Cases::entries() {
        for input in declared::<Din4108Cases>(&entry).into_iter().filter(|input| input.kind == InputKind::Choice) {
            offered += 1;
            let row = rows.iter().find(|row| row["entry"] == entry.id && row["key"] == input.key).unwrap_or_else(|| panic!("{} {} has no expected results", entry.id, input.key));
            let results: Vec<Vec<String>> = input.choices.iter().map(|choice| {
                row["rounds"].as_array().unwrap().iter().flat_map(|round| {
                    let mut case = base(&fixture, &entry);
                    enter(&mut case.values, &round["with"]);
                    case.values.texts.insert(input.key.into(), choice.value.into());
                    let checks = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
                    let found: Vec<String> = checks.iter().map(|check| format!("{:?}", check.status)).collect();
                    let expected: Vec<&str> = round["expected"][choice.value].as_array().unwrap_or_else(|| panic!("{} {} {}", entry.id, input.key, choice.value)).iter().map(|status| status.as_str().unwrap()).collect();
                    assert_eq!(found, expected, "{} {} = {} with {}", entry.id, input.key, choice.value, round["with"]);
                    checks.iter().map(|check| format!("{} {}", numbers(check), check.explanation.en)).collect::<Vec<_>>()
                }).collect()
            }).collect();
            for (index, first) in input.choices.iter().enumerate() {
                for (other, second) in input.choices.iter().enumerate().skip(index + 1) {
                    let shared = row["same"].as_array().unwrap().iter().any(|group| {
                        let values = group["values"].as_array().unwrap();
                        values.iter().any(|value| value == first.value) && values.iter().any(|value| value == second.value)
                    });
                    assert_eq!(results[index] == results[other], shared, "{} {}: {} and {}", entry.id, input.key, first.value, second.value);
                }
            }
        }
    }
    assert_eq!(offered, rows.len());
}

#[test]
fn every_design_case_stands_in_the_catalogue_once() {
    let mut seen = BTreeSet::new();
    let twice: Vec<&str> = Din4108Cases::entries().iter().map(|entry| entry.id).filter(|id| !seen.insert(*id)).collect();
    assert_eq!(twice, Vec::<&str>::new());
}

#[test]
fn no_design_case_hides_a_missing_input() {
    let fixture = fixture();
    for entry in Din4108Cases::entries() {
        let full = base(&fixture, &entry);
        let before: BTreeSet<String> = Din4108Cases::compared(&entry, AnnexChoice::De, &full).iter().map(numbers).collect();
        for input in declared::<Din4108Cases>(&entry) {
            let mut case = full.clone();
            if case.values.numbers.remove(input.key).is_none() && case.values.texts.remove(input.key).is_none() {
                continue;
            }
            for check in Din4108Cases::compared(&entry, AnnexChoice::De, &case) {
                let named = check.explanation.en.contains(input.en) && check.explanation.de.contains(input.de);
                assert!(before.contains(&numbers(&check)) || (check.status == CheckStatus::UnverifiedBasis && named), "{} without {}: {} {}", entry.id, input.key, numbers(&check), check.explanation.en);
            }
        }
    }
}

#[test]
fn a_new_case_holds_only_offered_values() {
    for entry in Din4108Cases::entries() {
        let case = Din4108Cases::new_document_case(&entry, "new");
        assert_eq!(issues::<Din4108Cases>(&entry, &case.values), Vec::new(), "{}", entry.id);
    }
}

#[test]
fn every_german_design_case_text_writes_the_decimal_comma() {
    let fixture = fixture();
    for entry in Din4108Cases::entries() {
        for check in Din4108Cases::evaluate(&entry, AnnexChoice::De, &base(&fixture, &entry)) {
            for text in sentences(&check) {
                let german = text.de.replace(entry.clause, "");
                assert_eq!(decimal_points(&german, &text.en), Vec::<&str>::new(), "{}: {}", entry.id, text.de);
            }
        }
    }
}

#[test]
fn every_design_case_choice_stands_in_a_sentence_by_its_label() {
    let fixture = fixture();
    for entry in Din4108Cases::entries() {
        let inputs = declared::<Din4108Cases>(&entry);
        let offered: Vec<_> = inputs.iter().flat_map(|input| input.choices.iter().copied()).collect();
        for input in inputs.iter().filter(|input| input.kind == InputKind::Choice) {
            for choice in input.choices {
                let mut case = base(&fixture, &entry);
                case.values.texts.insert(input.key.into(), choice.value.into());
                for check in Din4108Cases::evaluate(&entry, AnnexChoice::De, &case) {
                    for text in sentences(&check) {
                        for (sentence, german) in [(&text.en, false), (&text.de, true)] {
                            assert_eq!(raw_choices(sentence, &offered, german), Vec::<&str>::new(), "{} {} = {}: {sentence}", entry.id, input.key, choice.value);
                        }
                    }
                }
            }
        }
    }
}

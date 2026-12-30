use super::*;
use crate::design_case::{CaseEntry, DesignCase, InputChoice};

struct Toy;

impl CaseCatalogue for Toy {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: "T-01", part: "EN TOY-1", clause: "1", en: "Twist", de: "Verwindung", inputs: &["twist", "basis"], geometry: None }]
    }

    fn vocabulary() -> &'static [InputSpec] {
        static ROWS: [InputSpec; 3] = [InputSpec::number("twist", "Twist", "Verwindung", UnitId::Metre), InputSpec::choice("basis", "Basis", "Grundlage", &[InputChoice::new("tested", "tested", "geprüft")]), InputSpec::number("corner", "Corner", "Ecke", UnitId::One)];
        &ROWS
    }

    fn evaluate(_: &CaseEntry, _: crate::AnnexChoice, _: &DesignCase) -> Vec<CheckResult> {
        Vec::new()
    }
}

fn row(refusal: Refusal) -> CheckResult {
    let subject = crate::SubjectRef::new("c1", "cases[id=c1]", LocalizedCopy::new("c1", "c1"));
    let check = CheckResult::assess("toy.t-01.input.c1", "EN TOY-1", crate::ClauseId::new("EN TOY-1", "§1", "1"), subject, LocalizedCopy::new("Twist", "Verwindung"));
    refusal.row::<Toy>(check, "T-01", Some("c1"))
}

fn german(refusal: Refusal) -> String {
    row(refusal).explanation.de
}

#[test]
fn a_refused_row_reads_in_both_languages_and_targets_the_named_input() {
    let check = row(Refusal::missing("twist"));
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert_eq!((check.explanation.en.as_str(), check.explanation.de.as_str()), ("T-01: The input “Twist” is missing.", "T-01: Die Eingabe „Verwindung“ fehlt."));
    assert_eq!(check.remedies.iter().map(|remedy| remedy.target.path.as_str()).collect::<Vec<_>>(), ["cases[id=c1].numbers[id=twist].value"]);
}

#[test]
fn labels_limits_units_and_choices_come_from_the_vocabulary_and_the_caller() {
    assert_eq!(german(Refusal::out_of_range("twist", 0.5..=2.0)), "T-01: „Verwindung“ muss mindestens 0,5 m und höchstens 2 m sein.");
    assert_eq!(german(Refusal::not_offered("basis", "guessed")), "T-01: „guessed“ wird für „Grundlage“ nicht angeboten; zur Wahl stehen geprüft.");
    assert_eq!(german(Refusal::inconsistent(&["twist", "basis"])), "T-01: Diese Eingaben passen nicht zusammen: Verwindung, Grundlage.");
}

fn advice(check: &CheckResult) -> Vec<(&str, &str)> {
    check.remedies.iter().map(|remedy| (remedy.target.path.as_str(), remedy.action.de.as_str())).collect()
}

#[test]
fn a_proven_failure_fails_and_advises_on_the_case() {
    let check = row(Refusal::exceeded("section.exceeded", &["twist"], "The section is too small", "Der Querschnitt ist zu klein"));
    assert_eq!(check.status, CheckStatus::Fail);
    assert_eq!(advice(&check), [("cases[id=c1]", "Querschnitt vergrößern oder Einwirkungen verringern.")]);
}

#[test]
fn a_refusal_without_a_field_to_blame_advises_on_the_case() {
    let check = row(Refusal::new("solver.no-root", &[], "No equilibrium was found", "Es wurde kein Gleichgewicht gefunden"));
    assert_eq!(advice(&check), [("cases[id=c1]", "Die Eingaben dieses Falls prüfen.")]);
}

#[test]
fn an_input_the_case_carries_beyond_its_entry_is_named_by_its_label() {
    let check = row(Refusal::whole_number("corner"));
    assert_eq!(check.explanation.de, "T-01: „Ecke“ muss eine ganze Zahl sein.");
    assert_eq!(check.remedies.len(), 1);
    assert_eq!(german_number(format_args!("{:.2}", 1.5)), "1,50");
}

#[test]
fn a_check_that_is_not_asked_for_is_not_applicable() {
    let check = row(Refusal::not_applicable("situation.uniform-ground", &["twist"], "not needed", "nicht nötig"));
    assert_eq!(check.status, CheckStatus::NotApplicable);
    assert!(check.remedies.is_empty());
}

#[test]
fn a_part_without_a_confirmed_rule_advises_to_verify_it_separately() {
    let check = row(Refusal::unconfirmed("rule.unconfirmed", &[], "No confirmed rule covers this part", "Für diesen Teil gibt es keine bestätigte Regel"));
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert_eq!(check.remedies.iter().map(|remedy| (remedy.target.path.as_str(), remedy.action.de.as_str())).collect::<Vec<_>>(), [("cases[id=c1]", "Diesen Teil gesondert nachweisen.")]);
}

#[test]
fn a_typed_value_stays_as_typed_and_a_list_label_loses_its_entry_note() {
    assert_eq!(german(Refusal::not_offered("basis", "{unit} {label}")), "T-01: „{unit} {label}“ wird für „Grundlage“ nicht angeboten; zur Wahl stehen geprüft.");
    assert_eq!(inline_label("Wall lengths (one value per element)"), "Wall lengths");
    assert_eq!(inline_label("Wandlängen (je ein Wert pro Element)"), "Wandlängen");
    assert_eq!(filled("{a} {label} {", &[("{label}", "{unit}"), ("{unit}", "m")]), "{a} {unit} {");
}

#[test]
fn missing_inputs_an_infinite_number_and_a_malformed_row_read_in_both_languages() {
    assert_eq!(german(Refusal::missing_all(&["twist", "basis"])), "T-01: Diese Eingaben fehlen: Verwindung, Grundlage.");
    assert_eq!(german(Refusal::not_finite("twist")), "T-01: „Verwindung“ muss eine endliche Zahl sein.");
    assert_eq!(german(Refusal::row_form("basis", "1;{label}", "a:b")), "T-01: Zeile „1;{label}“ in „Grundlage“ muss die Form a:b haben.");
}

#[test]
#[should_panic(expected = "names no input")]
fn a_field_outside_the_vocabulary_is_a_fault() {
    row(Refusal::missing("torque"));
}

#[test]
fn the_string_reason_table_is_gone() {
    assert!(!std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🗣️reasons")).exists(), "a norm still refuses with a String: convert it, then delete the table");
}

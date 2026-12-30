//! 🔟️ The decimal mark and the language of every EN 1999 report text: a comma and no English word in German, a point in English. See [`super`].

use super::*;
use semio_s_artifact_norm_en1999_model::{ActionCategory, ActionKind, En1999Snapshot};

/// 📖️ What stands before a clause, table or equation number, whose point stays in German.
const REFERENCES: [&str; 3] = ["Gl. ", "Tabelle ", "EN 1999-1-1 "];

/// 🔎️ Every number of `text` with exactly one `mark` between its digits that is neither the end of an id nor a reference nor part of a registry id (`ndp.…`).
fn numbers_with(mark: char, text: &str) -> Vec<String> {
    let text = text.replace("(6.59/6.60)", "");
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find(|c: char| c.is_ascii_digit()).map(|at| from + at) {
        let end = text[start..].find(|c: char| !c.is_ascii_digit() && c != mark).map_or(text.len(), |at| start + at);
        let (before, number) = (&text[..start], text[start..end].trim_end_matches(mark));
        let in_registry_id = before.rsplit(char::is_whitespace).next().is_some_and(|word| word.starts_with("ndp."));
        if !in_registry_id && number.matches(mark).count() == 1 && !before.ends_with(char::is_alphanumeric) && !REFERENCES.iter().any(|name| before.ends_with(name)) {
            found.push(number.to_owned());
        }
        from = end;
    }
    found
}

#[test]
fn the_search_finds_decimals_and_leaves_ids_and_references() {
    assert_eq!(numbers_with('.', "N = 1.25 kN, -0.5, (2.0; 3)"), ["1.25", "0.5", "2.0"]);
    assert_eq!(numbers_with('.', "ndp.en1999.fire.k-0.2proof.100, 0.2, k = 0.2, ndp 0.3"), ["0.2", "0.2", "0.3"]);
    assert!(numbers_with('.', "en1999.1-4.x, Gl. 6.59, Tabelle 3.2, EN 1999-1-1 6.1.6.3, 1,25 kN. 7").is_empty());
}

#[test]
fn german_texts_write_the_decimal_comma_and_english_texts_the_point() {
    let mut wrong = Vec::new();
    for doc in [En1999Snapshot::compliant_roof_purlin(), En1999Snapshot::noncompliant_multi_fail(), En1999Snapshot::full_showcase()] {
        for check in evaluate_structure(&doc).checks {
            for text in [&check.title, &check.explanation].into_iter().chain(check.remedies.iter().map(|remedy| &remedy.action)) {
                for (mark, side) in [('.', &text.de), (',', &text.en)] {
                    let numbers = numbers_with(mark, side);
                    if !numbers.is_empty() {
                        wrong.push(format!("{}: {numbers:?} in {side:.300}", check.id));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 🔤️ English words and wire values that no German report text may show; quoted values and ids are left out before the search.
const ENGLISH: [&str; 25] = ["the", "of", "with", "against", "and", "per", "governs", "governing", "lines", "true", "false", "support", "restrained", "selfWeight", "udl", "external", "simplySupported", "continuous", "cantilever", "instantaneousCentre", "elastic", "class", "method", "instantaneous-centre", "simply"];

/// 🔎️ The words of [`ENGLISH`] that stand alone in `text`, whatever their case.
fn english_words(text: &str) -> Vec<&str> {
    let part_of_id = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '\'' | '`' | '[');
    text.split(|c: char| !part_of_id(c)).map(|word| word.trim_end_matches('.')).filter(|word| ENGLISH.iter().any(|english| english.eq_ignore_ascii_case(word))).collect()
}

#[test]
fn german_texts_show_no_english_word() {
    assert_eq!(english_words("support=SimplySupported; Klasse 3 per rib, governs."), ["support", "SimplySupported", "per", "governs"]);
    assert!(english_words("'external' von support-weld, `udl`, ndp.en1999.class").is_empty());
    for doc in [En1999Snapshot::compliant_roof_purlin(), En1999Snapshot::noncompliant_multi_fail(), En1999Snapshot::full_showcase()] {
        let checks = evaluate_structure(&doc).checks;
        assert_eq!(semio_s_plugin_norm_compliance::german_check_leaks(&checks), Vec::<String>::new());
        for check in &checks {
            for text in [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().map(|remedy| &remedy.action)) {
                assert_eq!(english_words(&text.de), Vec::<&str>::new(), "{}: {}", check.id, text.de);
            }
        }
    }
}

#[test]
fn every_name_is_the_one_of_the_schema() {
    let schema = include_str!("../../../../📸️snapshot/🔣️.json");
    let after = |text: &'static str, mark: String| text.split_once(&mark).unwrap_or_else(|| panic!("{mark}")).1;
    for (choice, value, english, german) in CHOICE_NAMES {
        let key = format!("{}{}", value[..1].to_lowercase(), &value[1..]);
        let options = after(after(schema, format!("\"title\":\"{choice}\"")), format!("\"{key}\":{{"));
        for (language, name) in [("en", english), ("de", german)] {
            let shown = after(options, format!("\"{language}\":\"")).split('"').next().expect("name");
            assert!(shown.to_lowercase().contains(&name.to_lowercase()), "{choice}::{value}: {name} against {shown}");
        }
    }
}

#[test]
fn every_action_label_is_the_one_of_the_form() {
    assert_eq!(action_label("newK"), ("newK", "newK"), "a field without a label keeps its stored name");
    let schema = include_str!("../../../../📸️snapshot/🔣️.json");
    let actions = schema.split_once("\"title\":\"MemberAction\"").expect("the action").1;
    for (field, en, de) in ACTION_LABELS {
        let shown = actions.split_once(&format!("\"{field}\":{{")).unwrap_or_else(|| panic!("{field}")).1;
        assert!(shown.split_once("\"label\":").expect("a label").1.starts_with(&format!("{{\"en\":\"{en}\",\"de\":\"{de}\"}}")), "{field}");
    }
}

#[test]
fn no_text_shows_an_internal_name() {
    assert_eq!(internal_names("aw6082-t6 ExtrudedI, support=SimplySupported; (FilletWeld 36) Mig, memberId."), ["ExtrudedI", "SimplySupported", "FilletWeld", "Mig", "memberId"]);
    assert!(internal_names("f_o = 250 MPa, 'bucklingLengthY', ('memberId') `ltbLength`, AlMgSi, MIG, T-Stoß, L_cr,T").is_empty());
    for doc in [En1999Snapshot::compliant_roof_purlin(), En1999Snapshot::noncompliant_multi_fail(), En1999Snapshot::full_showcase()] {
        for check in evaluate_structure(&doc).checks {
            for text in [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().map(|remedy| &remedy.action)) {
                assert_eq!([internal_names(&text.en), internal_names(&text.de)].concat(), Vec::<&str>::new(), "{}: {} | {}", check.id, text.en, text.de);
            }
        }
    }
}

#[test]
fn a_shared_text_changes_its_numbers_and_words_but_no_entered_id() {
    assert_eq!(in_both("F = 1.50 kN per bolt".to_owned(), &[("per bolt", "je Schraube")]), ("F = 1.50 kN per bolt".to_owned(), "F = 1,50 kN je Schraube".to_owned()));
    assert_eq!(in_both("Clause 6.1.3. x = 2.5.".to_owned(), &[]).1, "Clause 6.1.3. x = 2,5.");
    let mut actions = En1999Snapshot::compliant_roof_purlin().members[0].actions.clone();
    actions.truncate(1);
    (actions[0].id, actions[0].kind, actions[0].category, actions[0].n_k) = ("load 1.5".to_owned(), ActionKind::Permanent, ActionCategory::SelfWeight, 2.5);
    let (en, de) = actions_digest(&actions);
    assert!(en.starts_with("load 1.5/permanent/self-weight/") && en.contains("/N=2.5000/"), "{en}");
    assert!(de.starts_with("load 1.5/Ständig/Eigengewicht/") && de.contains("/N=2,5000/"), "{de}");
}

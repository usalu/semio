//! 🗣️ The words of the reports: the decimal sign of each language, and no name of the program or stored choice in a sentence.

use super::*;
use semio_framework_value::{DslValue, FromValue, ToValue};

/// 🍃️ How many numbers and strings `value` holds.
fn leaves(value: &DslValue) -> usize {
    match value {
        DslValue::Object(fields) => fields.iter().map(|(_, held)| leaves(held)).sum(),
        DslValue::Array(rows) => rows.iter().map(leaves).sum(),
        DslValue::Number(_) | DslValue::String(_) => 1,
        _ => 0,
    }
}

/// ✏️ Gives the leaf at position `at` the value of `edit`; `at` counts down to it.
fn changed(value: &mut DslValue, at: &mut usize, edit: usize) -> bool {
    match value {
        DslValue::Object(fields) => fields.iter_mut().any(|(_, held)| changed(held, at, edit)),
        DslValue::Array(rows) => rows.iter_mut().any(|held| changed(held, at, edit)),
        DslValue::Number(_) | DslValue::String(_) if *at > 0 => {
            *at -= 1;
            false
        }
        DslValue::Number(_) => {
            *value = [DslValue::float(-1.5), DslValue::float(5.5), DslValue::uint(0)][edit].clone();
            true
        }
        DslValue::String(_) => {
            *value = DslValue::String(["", "INVALID", "0"][edit].into());
            true
        }
        _ => false,
    }
}

/// 💬️ Every text of the reports of all sheet datasets and of each dataset with one leaf missing, unknown, negative or fractional, as `(check id, English, German)`, each once.
fn report_texts() -> BTreeSet<(String, String, String)> {
    let mut texts = BTreeSet::new();
    let mut read = |document: &Vdi3805Snapshot| {
        for check in evaluate(document).checks {
            let remedies = check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]);
            texts.extend([&check.title, &check.explanation, &check.subject.label].into_iter().chain(remedies).map(|text| (check.id.clone(), text.en.clone(), text.de.clone())));
        }
    };
    read(&Vdi3805Snapshot::default());
    let mut stated = conforming_blatt_dataset(2);
    let path = |field: &str| format!("catalog.products[id={}].configuration.attributes.{field}", stated.catalog.products[0].id);
    let paths = [path("authorityMin"), path("dn"), "curves[id=gone].points".to_owned()];
    stated.stated_zeros = Some(paths.into_iter().map(|path| semio_s_plugin_norm_compliance::StatedZero { path, reason: "test report".into() }).collect());
    read(&stated);
    for sheet in ASSESSED_BLATT_SHEETS.iter().copied() {
        read(&nonconforming_blatt_dataset(sheet));
        let base = conforming_blatt_dataset(sheet);
        read(&base);
        for at in 0..leaves(&base.to_value()) {
            for edit in 0..3 {
                let (mut tree, mut left) = (base.to_value(), at);
                changed(&mut tree, &mut left, edit);
                if let Ok(document) = Vdi3805Snapshot::from_value(tree) {
                    read(&document);
                }
            }
        }
    }
    texts
}

/// ✂️ The words of a text outside its quotations, without the punctuation around them.
fn plain_words(text: &str) -> Vec<String> {
    text.split('`').step_by(2).flat_map(str::split_whitespace).map(|word| word.trim_matches(|sign: char| !sign.is_alphanumeric()).to_owned()).filter(|word| !word.is_empty()).collect()
}

/// 🔑️ Whether `text` quotes a path of the document, or a stored attribute name other than as "key `…`".
fn shows_a_stored_name(text: &str) -> bool {
    let parts: Vec<&str> = text.split('`').collect();
    let stored = |quote: &str| semio_s_artifact_norm_vdi3805_checks::names::ATTRIBUTE_NAMES.iter().any(|row| quote == row.field && is_internal(quote) || quote.eq_ignore_ascii_case(row.key) && row.key.contains('_'));
    parts.iter().enumerate().skip(1).step_by(2).any(|(at, quote)| quote.contains(".configuration.") || quote.contains("[id=") || stored(quote) && !parts[at - 1].ends_with("key ") && !parts[at - 1].ends_with("Schlüssel "))
}

/// 🔟️ Whether `word` is a number with one `sign` between its digits; a record family such as 710.09 is none.
fn is_decimal(word: &str, sign: char) -> bool {
    word.split_once(sign).is_some_and(|(whole, part)| !whole.is_empty() && !part.is_empty() && whole != "710" && whole.chars().chain(part.chars()).all(|c| c.is_ascii_digit()))
}

/// 🐫️ Whether `word` is a CamelCase or snake_case name of the program; units and the ids of the shared value table are none.
fn is_internal(word: &str) -> bool {
    let signs: Vec<char> = word.chars().collect();
    let symbol = ["t_flow", "t_return", "t_VL", "t_RL"].iter().any(|symbol| word.starts_with(symbol));
    !["kW", "mK", "kPa"].contains(&word) && !symbol && (word.contains('_') || signs.windows(2).any(|pair| pair[0].is_lowercase() && pair[1].is_uppercase()))
}

#[test]
fn the_search_for_wrong_texts_finds_them_and_leaves_the_rest() {
    assert_eq!(plain_words("Die Anschlussart `flange` (DN 50)."), ["Die", "Anschlussart", "DN", "50"]);
    assert!(is_decimal("1.25", '.') && is_decimal("0,5", ',') && !is_decimal("710.09", '.') && !is_decimal("420.10.1", '.') && !is_decimal("geom.1", '.'));
    assert!(shows_a_stored_name("Fuel type (`fuel_type`)") && shows_a_stored_name("Stated 0 at `curves[id=k].points`") && !shows_a_stored_name("Fuel type (key `fuel_type`)") && !shows_a_stored_name("Curve `curve-kvs`"));
    assert!(is_internal("airflow_m3_s") && is_internal("kvsM3S") && is_internal("ValveHeating") && !is_internal("kW") && !is_internal("Produkt-ID") && !is_internal("t_VL,max"));
}

/// 💬️ Every text of a report writes the decimal sign of its language, and shows neither a name of the program nor a stored choice outside a quotation; an empty entry is told as empty.
#[test]
fn every_report_text_has_the_decimal_sign_of_its_language_and_no_internal_name() {
    use semio_s_artifact_norm_vdi3805_checks::names::{CONNECTION_MEDIUM_NAMES, FUEL_TYPE_NAMES};
    let choices: BTreeSet<&str> = [FUEL_TYPE_NAMES, CONNECTION_MEDIUM_NAMES, semio_s_artifact_norm_vdi3805_model::CONNECTION_TYPE_ROWS].into_iter().flatten().map(|(code, _, _)| *code).collect();
    let texts = report_texts();
    assert!(texts.len() > 500, "{} texts read", texts.len());
    let faults: Vec<String> = texts
        .iter()
        .filter_map(|(id, en, de)| {
            let (english, german) = (plain_words(en), plain_words(de));
            let signs = english.iter().any(|word| is_decimal(word, ',')) || german.iter().any(|word| is_decimal(word, '.'));
            let names = english.iter().chain(&german).any(|word| is_internal(word)) || german.iter().any(|word| choices.contains(word.as_str()));
            (signs || names || shows_a_stored_name(en) || shows_a_stored_name(de) || en.contains("``") || de.contains("``") || en.is_empty() != de.is_empty()).then(|| format!("{id}: {en} | {de}"))
        })
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
    let leaks: BTreeSet<String> = ASSESSED_BLATT_SHEETS.iter().flat_map(|sheet| [conforming_blatt_dataset(*sheet), nonconforming_blatt_dataset(*sheet)]).flat_map(|document| semio_s_plugin_norm_compliance::german_leaks(&evaluate(&document))).collect();
    assert!(leaks.is_empty(), "{leaks:#?}");
}

/// 🔑️ No title of a check names a key, and a missing typed attribute is told by its label and its unit alone.
#[test]
fn titles_and_typed_attributes_are_told_without_a_key() {
    let mut faults = BTreeSet::new();
    for sheet in ASSESSED_BLATT_SHEETS.iter().copied() {
        for document in [conforming_blatt_dataset(sheet), nonconforming_blatt_dataset(sheet)] {
            faults.extend(evaluate(&document).checks.into_iter().filter(|check| check.title.en.contains("key `") || check.title.de.contains("Schlüssel `")).map(|check| check.title.en));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    let mut pump = conforming_blatt_dataset(4);
    let product = &mut pump.catalog.products[0];
    let SheetAttributes::PumpHeating(attributes) = &mut product.configuration.attributes else { panic!("pump") };
    attributes.nominal_flow_m3_s = 0.0;
    let blank = semio_s_artifact_norm_vdi3805_inferences_check_evidence::uncompared_attributes(product);
    assert_eq!(blank.iter().map(|entry| (entry.label.en.as_str(), entry.label.de.as_str())).collect::<Vec<_>>(), [("Nominal flow (m³/s)", "Nennvolumenstrom (m³/s)")]);
}

/// 🏷️ Every code a check admits has a name in both languages.
#[test]
fn every_admitted_code_has_a_name() {
    use semio_s_artifact_norm_vdi3805_checks::names::{attribute_name, attribute_value_name, connection_medium_name};
    for key in ["fuel_type", "connection_type", "pressure_class", "type_code"] {
        for code in code_list_for_key(key).expect(key) {
            let name = attribute_value_name(key, code);
            assert!(!name.en.contains('`') && !name.de.contains('`'), "{key} = {code}");
        }
    }
    assert!(CONNECTION_MEDIUM_CODES.iter().all(|code| !connection_medium_name(code).en.contains('`')));
    assert!((1..=100).flat_map(|sheet| sheet_mandatory_keys(sheet, EditionProfileChoice::Current)).all(|key| !attribute_name(key).en.starts_with("Attribute ")));
}

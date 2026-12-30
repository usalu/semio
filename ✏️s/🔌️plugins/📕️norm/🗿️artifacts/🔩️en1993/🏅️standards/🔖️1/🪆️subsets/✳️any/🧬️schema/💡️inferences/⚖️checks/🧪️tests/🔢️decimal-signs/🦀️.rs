//! 🔢️ Measured numbers in report texts: English writes the decimal point, German the decimal comma; clause numbers, grades and strength classes keep their point in both, no German text holds an English word, and no text holds the stored key of a choice.

use crate::case_catalogue::{evaluate_design_case, En1993Cases};
use crate::{check_full_steel_structure, CHOICE_NAMES};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::design_case::{self, CaseCatalogue};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, LocalizedCopy};
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::LazyLock;

struct Rule {
    units: Vec<String>,
    before: Vec<String>,
    english: Vec<String>,
    identifiers: Vec<String>,
    keys: Vec<String>,
}

fn vectors() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("vectors")
}

fn list(value: &Value) -> Vec<String> {
    value.as_array().expect("list").iter().map(|item| item.as_str().expect("text").to_owned()).collect()
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Rule {
    fn new(vectors: &Value) -> Self {
        let compound = CHOICE_NAMES.iter().map(|(_, key, ..)| *key).filter(|key| key.chars().skip(1).any(char::is_uppercase));
        let keys = compound.flat_map(|key| [key.to_owned(), key[..1].to_lowercase() + &key[1..]]).chain(list(&vectors["keys"])).collect();
        Self { units: list(&vectors["units"]), before: list(&vectors["before"]), english: list(&vectors["english"]), identifiers: list(&vectors["identifiers"]), keys }
    }

    /// 🔎️ The numbers of `text` written with `sign` that stand before a unit or after a relation sign.
    fn measured(&self, text: &str, sign: char) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        let digits = |from: usize| from + chars[from..].iter().take_while(|c| c.is_ascii_digit()).count();
        let (mut found, mut at) = (Vec::new(), 0);
        while at < chars.len() {
            let (start, whole) = (at, digits(at));
            at = whole.max(at + 1);
            if whole == start || chars.get(whole) != Some(&sign) || start > 0 && (in_word(chars[start - 1]) || matches!(chars[start - 1], '.' | ',')) {
                continue;
            }
            let mut end = digits(whole + 1);
            if end == whole + 1 {
                continue;
            }
            if chars.get(end) == Some(&'e') {
                let exponent = end + 1 + usize::from(chars.get(end + 1) == Some(&'-'));
                let last = digits(exponent);
                end = if last > exponent { last } else { end };
            }
            let next = chars.get(end).copied().unwrap_or(' ');
            if in_word(next) || matches!(next, '.' | ',') && chars.get(end + 1).is_some_and(char::is_ascii_digit) {
                continue;
            }
            let (left, right): (String, String) = (chars[..start].iter().collect(), chars[end..].iter().collect());
            let right = right.trim_start_matches(')').trim_start();
            let unit = self.units.iter().any(|unit| right.strip_prefix(unit.as_str()).is_some_and(|rest| !rest.starts_with(|c: char| in_word(c) || "·/".contains(c))));
            if unit || self.before.iter().any(|relation| left.trim_end().ends_with(relation.as_str())) {
                found.push(chars[start..end].iter().collect());
            }
        }
        found
    }

    fn wrong(&self, check: &CheckResult) -> Vec<String> {
        texts(check)
            .flat_map(|copy| [(&copy.en, ','), (&copy.de, '.')])
            .flat_map(|(text, sign)| self.measured(text, sign).into_iter().map(move |number| format!("{}: {number} in {text}", check.id)))
            .collect()
    }

    /// ✂️ `text` without the names of load combinations and the ids of registry rows, which are the same in every language.
    fn prose(&self, text: &str) -> String {
        let words = text.split_whitespace().filter(|word| !self.identifiers.iter().any(|start| word.trim_start_matches('(').starts_with(start.as_str())));
        words.collect::<Vec<_>>().join(" ")
    }

    /// 🔤️ The English words in the prose of `text`.
    fn english_in(&self, text: &str) -> Vec<&str> {
        let prose = self.prose(text);
        self.english.iter().map(String::as_str).filter(|word| holds(&prose, word)).collect()
    }

    fn english_words(&self, check: &CheckResult) -> Vec<String> {
        texts(check).flat_map(move |copy| self.english_in(&copy.de).into_iter().map(move |word| format!("{}: {word} in {}", check.id, copy.de))).collect()
    }

    fn stored_keys(&self, check: &CheckResult) -> Vec<String> {
        texts(check).flat_map(|copy| [&copy.en, &copy.de]).flat_map(move |text| self.keys.iter().filter(move |key| holds(text, key)).map(move |key| format!("{}: {key} in {text}", check.id))).collect()
    }
}

fn texts(check: &CheckResult) -> impl Iterator<Item = &LocalizedCopy> {
    [&check.title, &check.explanation].into_iter().chain(check.remedies.iter().map(|remedy| &remedy.action))
}

/// 🔎️ Whether `text` holds `word` as a whole word.
fn holds(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| !text[..at].ends_with(in_word) && !text[at + word.len()..].starts_with(in_word))
}

/// 🏷️ The names of the fields and tables below `value`, as stored and as the program spells them: `flangeThickness` and `flange_thickness`.
pub(crate) fn field_names(value: &Value, names: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => map.iter().for_each(|(name, inner)| {
            names.insert(name.clone());
            names.insert(name.chars().fold(String::new(), |out, c| if c.is_uppercase() { format!("{out}_{}", c.to_lowercase()) } else { format!("{out}{c}") }));
            field_names(inner, names);
        }),
        Value::Array(rows) => rows.iter().for_each(|row| field_names(row, names)),
        _ => {}
    }
}

/// 🔎️ What a text shows of the inside of the document: a path, a compound field name, or in the German text a short one in brackets such as `(iz)`; `(n)` and the like are symbols, and `(width)` is a word in the English text.
fn internal_in(copy: &LocalizedCopy, names: &BTreeSet<String>) -> BTreeSet<String> {
    let compound = |word: &&str| word.contains(|c: char| c.is_uppercase() || c == '_') && names.contains(*word);
    let words = [&copy.en, &copy.de].into_iter().flat_map(|text| text.split(|c: char| !in_word(c))).filter(compound);
    let paths = ["[id=", "[]."].into_iter().filter(|mark| copy.en.contains(mark) || copy.de.contains(mark));
    let brackets = copy.de.split('(').skip(1).filter_map(|rest| rest.split_once(')')).map(|(inner, _)| inner).filter(|inner| inner.len() > 1 && names.contains(*inner));
    words.chain(paths).chain(brackets).map(str::to_owned).collect()
}

/// 🙈️ Every internal name in the title, explanation, remedies and labels of a check.
pub(crate) fn internal_names(check: &CheckResult, names: &BTreeSet<String>) -> Vec<String> {
    let labels = std::iter::once(&check.subject.label).chain(check.remedies.iter().map(|remedy| &remedy.target.label));
    texts(check).chain(labels).flat_map(|copy| internal_in(copy, names).into_iter().map(move |name| format!("{}: {name} in {}", check.id, copy.en))).collect()
}

/// 📂️ Every stored document of the oracles.
fn stored_documents() -> Vec<En1993Snapshot> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.ends_with("✳️any")).expect("the subset folder");
    let folder = std::fs::read_dir(root.join("🧪️tests/🧫️fixtures/📄️oracle-documents")).expect("the document folder is readable");
    let files = folder.map(|entry| entry.expect("directory entry").path().join("🔣️.json")).filter(|file| file.exists());
    let documents: Vec<En1993Snapshot> = files.map(|file| serde_json::from_str(&std::fs::read_to_string(&file).expect("document")).unwrap_or_else(|e| panic!("{file:?}: {e}"))).collect();
    assert!(documents.len() > 40, "{} documents", documents.len());
    documents
}

/// 📚️ The checks of every stored document as entered, and of the showcase document and every seeded catalogue case under both annexes, calculated once for all laws.
static CALCULATED: LazyLock<Vec<CheckResult>> = LazyLock::new(calculated);

fn calculated() -> Vec<CheckResult> {
    let mut checks: Vec<CheckResult> = stored_documents().iter().flat_map(|document| check_full_steel_structure(document).checks).collect();
    for annex in [AnnexChoice::En, AnnexChoice::De] {
        let mut document = full_showcase();
        document.annex = annex;
        checks.extend(check_full_steel_structure(&document).checks);
        for entry in En1993Cases::entries() {
            checks.extend(evaluate_design_case(&design_case::seed::<En1993Cases>(&entry, "decimal-signs"), annex));
        }
    }
    checks
}

#[test]
fn the_rule_tells_measured_numbers_from_clause_numbers() {
    let vectors = vectors();
    let rule = Rule::new(&vectors);
    for case in vectors["texts"].as_array().expect("texts") {
        let text = case["text"].as_str().expect("text");
        for (key, sign) in [("point", '.'), ("comma", ',')] {
            assert_eq!(rule.measured(text, sign), list(&case[key]), "{key}: {text}");
        }
    }
}

#[test]
fn every_report_text_writes_the_decimal_sign_of_its_language() {
    let rule = Rule::new(&vectors());
    let wrong: Vec<String> = CALCULATED.iter().flat_map(|check| rule.wrong(check)).collect();
    assert!(wrong.is_empty(), "{} texts:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_rule_tells_english_words_from_names_and_ids() {
    let vectors = vectors();
    let rule = Rule::new(&vectors);
    for case in vectors["german"].as_array().expect("german") {
        let text = case["text"].as_str().expect("text");
        let mut found = rule.english_in(text);
        found.sort_unstable();
        assert_eq!(found, list(&case["words"]).iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>(), "{text}");
    }
}

#[test]
fn no_german_report_text_holds_an_english_word() {
    let rule = Rule::new(&vectors());
    let wrong: Vec<String> = CALCULATED.iter().flat_map(|check| rule.english_words(check)).collect();
    assert!(wrong.is_empty(), "{} texts:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn no_report_text_holds_the_stored_key_of_a_choice() {
    let rule = Rule::new(&vectors());
    let wrong: Vec<String> = CALCULATED.iter().flat_map(|check| rule.stored_keys(check)).collect();
    assert!(wrong.is_empty(), "{} texts:\n{}", wrong.len(), wrong.join("\n"));
}

/// 🙈️ Titles, explanations, remedies and labels call a field as the editor does. Beside the stored documents, a showcase whose references point nowhere, one with a doubled member and two with a refused outline are read; the laws of the senseless values read the sentences about missing and impossible entries.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    let base = serde_json::to_value(full_showcase()).expect("showcase");
    let mut names = BTreeSet::new();
    field_names(&base, &mut names);
    assert!(names.iter().filter(|name| name.contains(char::is_uppercase)).count() > 250, "{} names", names.len());
    for (en, de, found) in [("Width (width) of members[id=m].b", "Breite (width) von members[id=m].b", vec!["[id=", "width"]), ("the bolt_rows", "die sectionId", vec!["bolt_rows", "sectionId"]), ("N_Ed = 5 kN at the (width)", "N_Ed = 5 kN, V_y = 0 (n = 1)", vec![])] {
        assert_eq!(internal_in(&LocalizedCopy::new(en, de), &names), found.into_iter().map(str::to_owned).collect::<BTreeSet<_>>(), "{en}");
    }
    let mut unlinked = base.clone();
    for row in unlinked.as_object_mut().expect("document").values_mut().filter_map(Value::as_array_mut).flatten().filter_map(Value::as_object_mut) {
        row.iter_mut().filter(|(name, value)| name.ends_with("Id") && value.is_string()).for_each(|(_, value)| *value = Value::from("gone"));
    }
    let mut twice = full_showcase();
    twice.members.push(twice.members[0].clone());
    let (mut wide, mut deep) = (full_showcase(), full_showcase());
    wide.parametric_sections[0].width = 1.0e6;
    deep.built_up_members[0].chord_depth = 1.0e6;
    let documents = [serde_json::from_value(unlinked).expect("the document without links decodes"), twice, wide, deep];
    let more: Vec<CheckResult> = documents.iter().flat_map(|document| check_full_steel_structure(document).checks).collect();
    let wrong: BTreeSet<String> = CALCULATED.iter().chain(&more).flat_map(|check| internal_names(check, &names)).collect();
    assert!(wrong.is_empty(), "{} texts:\n{}", wrong.len(), wrong.iter().cloned().collect::<Vec<_>>().join("\n"));
}

//! 🙈️ No text of a check shows a reader a field name, a path or a stored choice of the document model. The table is language-neutral.

use super::german_reports::{documents, entered, folder, json, GermanRule};
use super::*;
use serde_json::Value;
use std::collections::BTreeSet;

/// 📑️ The parts of the document a path starts with.
const PARTS: [&str; 8] = ["catalogue", "dictionary", "geometry", "selection", "partNumberRule", "partNumberInputs", "scriptLimits", "exchangeProcess"];

/// 📐️ Whether a word joins two words by a capital letter.
fn joined(word: &str) -> bool {
    let letters: Vec<char> = word.chars().collect();
    letters.windows(2).any(|pair| pair[0].is_lowercase() && pair[1].is_uppercase())
}

/// 📖️ The joined field names and stored choices of the JSON schema.
fn collect(node: &Value, names: &mut BTreeSet<String>) {
    match node {
        Value::Array(entries) => entries.iter().for_each(|entry| collect(entry, names)),
        Value::Object(fields) => {
            let words = fields.get("properties").and_then(Value::as_object).into_iter().flat_map(|fields| fields.keys().cloned());
            let choices = fields.get("enum").and_then(Value::as_array).into_iter().flatten().chain(fields.get("const")).filter_map(Value::as_str).map(str::to_owned);
            names.extend(words.chain(choices).filter(|word| joined(word)));
            fields.values().for_each(|entry| collect(entry, names));
        }
        _ => {}
    }
}

/// 🔎️ What of the model a text shows: a path, a field name, a stored choice or another joined word that starts small and is not `entered`.
fn shown(text: &str, names: &BTreeSet<String>, entered: &[String]) -> Vec<String> {
    let mut found: Vec<String> = ["[id=", "[]"].iter().filter(|mark| text.contains(**mark)).map(|mark| (*mark).to_owned()).collect();
    for part in PARTS {
        let start = format!("{part}.");
        if text.match_indices(&start).any(|(at, _)| !text[..at].ends_with(char::is_alphanumeric) && text[at + start.len()..].starts_with(char::is_alphabetic)) {
            found.push(start);
        }
    }
    let foreign = |word: &str| word.len() > 4 && word.starts_with(char::is_lowercase) && joined(word) && !entered.iter().any(|name| name.contains(word));
    found.extend(text.split(|c: char| !c.is_alphanumeric()).filter(|word| names.contains(*word) || foreign(word)).map(str::to_owned));
    found
}

/// 🔁️ `tree` with every value replaced for which `change` gives another one, by its field name.
fn replaced(tree: &Value, change: &dyn Fn(&str, &Value) -> Option<Value>) -> Value {
    fn walk(name: &str, node: &mut Value, change: &dyn Fn(&str, &Value) -> Option<Value>) {
        if let Some(value) = change(name, node) {
            *node = value;
            return;
        }
        match node {
            Value::Array(entries) => entries.iter_mut().for_each(|entry| walk(name, entry, change)),
            Value::Object(fields) => fields.iter_mut().for_each(|(name, entry)| walk(name, entry, change)),
            _ => {}
        }
    }
    let mut tree = tree.clone();
    walk("", &mut tree, change);
    tree
}

/// 🧨️ `tree` with links that lead nowhere, with every list of rows twice, with every decimal number 0, negative or huge, and with blank texts.
fn spoiled(tree: &Value, blank: &[String]) -> Vec<Value> {
    let number = |value: f64| move |_: &str, old: &Value| old.is_f64().then(|| Value::from(value));
    let gone = |name: &str, old: &Value| (name.ends_with("Id") && old.is_string()).then(|| Value::from("gone"));
    let twice = |_: &str, old: &Value| old.as_array().filter(|rows| rows.first().is_some_and(|row| row.get("id").is_some())).map(|rows| rows.iter().chain(rows).cloned().collect::<Value>());
    let empty = |name: &str, old: &Value| (old.is_string() && blank.iter().any(|field| field == name)).then(|| Value::from(""));
    vec![replaced(tree, &gone), replaced(tree, &twice), replaced(tree, &number(0.0)), replaced(tree, &number(-1.0)), replaced(tree, &number(1.0e9)), replaced(tree, &empty)]
}

/// 🙈️ Titles, explanations, remedies and labels call a field as the editor does. Read are all stored documents, the example and the broken one spoiled in six ways, and the edits of the table that raise the rare sentences.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    let mut names = BTreeSet::new();
    collect(&json(&family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")), &mut names);
    assert!(names.len() > 70 && ["geometryId", "InOutlet", "scriptLimits"].iter().all(|name| names.contains(*name)), "{} names", names.len());
    let table = json(&folder().join("🙈️internal-names/🔣️.json"));
    for sample in table["samples"].as_array().expect("samples") {
        let found = shown(sample["text"].as_str().expect("text"), &names, &[]);
        assert_eq!(serde_json::to_value(&found).expect("words"), sample["found"], "{}", sample["id"]);
    }
    let blank: Vec<String> = serde_json::from_value(table["blank"].clone()).expect("fields");
    let tree = |document: Iso16757Snapshot| serde_json::to_value(document).expect("document");
    let example = tree(Iso16757Snapshot::default());
    let mut found: Vec<Value> = documents(&GermanRule::read()).into_iter().map(|(_, tree)| tree).collect();
    found.extend([&example, &tree(Iso16757Snapshot::broken_fixture())].into_iter().flat_map(|tree| spoiled(tree, &blank).into_iter().chain([tree.clone()])));
    for case in table["cases"].as_array().expect("cases") {
        let mut tree = example.clone();
        for edit in case["edits"].as_array().expect("edits") {
            let at = edit["at"].as_str().expect("at");
            *tree.pointer_mut(at).unwrap_or_else(|| panic!("{} {at}", case["id"])) = edit["value"].clone();
        }
        found.push(tree);
    }
    let mut wrong = BTreeSet::new();
    for tree in found {
        let mut own = Vec::new();
        entered(&tree, &mut own);
        let document: Iso16757Snapshot = serde_json::from_value(tree).expect("document");
        for check in evaluate(&document).checks {
            let remedies = check.remedies.iter().flat_map(|remedy| [&remedy.target.label, &remedy.action]);
            for text in [&check.title, &check.subject.label, &check.explanation].into_iter().chain(remedies).flat_map(|copy| [&copy.en, &copy.de]) {
                let names = shown(text, &names, &own);
                if !names.is_empty() {
                    wrong.insert(format!("{}: {names:?} in {text}", check.id));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} texts:\n{}", wrong.len(), wrong.into_iter().collect::<Vec<_>>().join("\n"));
}

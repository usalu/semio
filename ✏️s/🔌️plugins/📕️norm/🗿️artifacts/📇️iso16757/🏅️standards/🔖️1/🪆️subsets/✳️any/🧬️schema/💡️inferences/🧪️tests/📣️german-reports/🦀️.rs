//! 📣️ German report texts hold no English word and no decimal point outside clause numbers, paths and entered names. The table is shared with the rustc witness.

use super::*;
use serde_json::Value;

/// 📖️ The shared table of English words, documents and samples.
pub struct GermanRule {
    english: HashSet<String>,
    both: HashSet<String>,
    table: Value,
}

impl GermanRule {
    pub fn read() -> Self {
        let table = json(&folder().join("📣️german-reports/🔣️.json"));
        Self { english: strings(&table["english"]).into_iter().collect(), both: strings(&table["both"]).into_iter().collect(), table }
    }

    /// 🔎️ The English words and numbers with a decimal point in `text`, without quoted entries, `names`, paths and clause numbers.
    fn found(&self, text: &str, names: &[String]) -> Vec<String> {
        let mut found = Vec::new();
        for token in without_names(text, names).split(|c: char| c.is_whitespace() || "()„“,;:/|=".contains(c)).map(|token| token.trim_matches('.')) {
            let letters: Vec<char> = token.chars().collect();
            if token.starts_with('§') || letters.windows(2).any(|pair| pair[0].is_lowercase() && pair[1].is_uppercase()) {
                continue;
            }
            if letters.windows(3).any(|part| part[0].is_ascii_digit() && part[1] == '.' && part[2].is_ascii_digit()) {
                found.push(token.to_owned());
            }
            found.extend(token.split(|c: char| !c.is_alphabetic()).filter(|word| self.english.contains(&word.to_lowercase())).map(str::to_owned));
        }
        found
    }

    /// 🇩🇪️ Every fault in the German texts of the report of `document`; a text that is the same in both languages may hold entered names only.
    pub fn faults(&self, document: &Value, report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<String> {
        let mut names = Vec::new();
        entered(document, &mut names);
        names.sort_by_key(|name| std::cmp::Reverse(name.len()));
        names.dedup();
        let mut faults = Vec::new();
        for check in &report.checks {
            let remedies = check.remedies.iter().flat_map(|remedy| [&remedy.target.label, &remedy.action]);
            for text in [&check.title, &check.subject.label, &check.explanation].into_iter().chain(remedies) {
                let same = text.en == text.de && !self.both.contains(&text.de) && without_names(&text.de, &names).split(|c: char| !c.is_alphabetic()).any(|word| word.chars().count() > 2);
                let found = self.found(&text.de, &names);
                if same || !found.is_empty() {
                    faults.push(format!("{}: {found:?} in {:?}", check.id, text.de));
                }
            }
        }
        faults
    }
}

pub(super) fn folder() -> PathBuf {
    family_any_dir().join("🧪️tests/🧫️fixtures")
}

pub(super) fn json(path: &std::path::Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("JSON")
}

fn strings(list: &Value) -> Vec<String> {
    list.as_array().expect("list").iter().map(|entry| entry.as_str().expect("text").to_owned()).collect()
}

/// ⌨️ Every entered text of three or more letters; the choices of the schema are not names.
pub(super) fn entered(node: &Value, names: &mut Vec<String>) {
    match node {
        Value::String(text) if text.chars().count() > 2 => names.push(text.clone()),
        Value::Array(entries) => entries.iter().for_each(|entry| entered(entry, names)),
        Value::Object(fields) => fields.iter().filter(|(key, _)| !["kind", "node", "operator"].contains(&key.as_str())).for_each(|(_, entry)| entered(entry, names)),
        _ => {}
    }
}

/// 🛤️ Whether `token` is the path of an entry: it starts with a letter and has a bracket or a point between letters.
fn is_path(token: &str) -> bool {
    let letters: Vec<char> = token.trim_matches(|c: char| "()„“,;:.".contains(c)).chars().collect();
    letters.first().is_some_and(|c| c.is_alphabetic()) && (letters.contains(&'[') || letters.windows(3).any(|part| part[0].is_alphabetic() && part[1] == '.' && part[2].is_alphabetic()))
}

/// 🫥️ `text` without what stands in quotation marks or, as a key, in backticks, without paths and without `names` as whole words, longest first.
fn without_names(text: &str, names: &[String]) -> String {
    let unkeyed = text.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    let (mut rest, mut open) = (String::new(), unkeyed.as_str());
    while let Some(start) = open.find('\'') {
        let inner = &open[start + 1..];
        let end = inner.match_indices('\'').find(|(at, _)| !inner[at + 1..].starts_with(char::is_alphanumeric)).map(|(at, _)| at);
        rest.push_str(&open[..start]);
        rest.push(' ');
        open = end.map_or(inner, |end| &inner[end + 1..]);
    }
    rest.push_str(open);
    rest = rest.split_whitespace().filter(|token| !is_path(token)).collect::<Vec<_>>().join(" ");
    for name in names {
        let mut from = 0;
        while let Some(at) = rest[from..].find(name.as_str()).map(|at| from + at) {
            let end = at + name.len();
            if rest[..at].ends_with(char::is_alphanumeric) || rest[end..].starts_with(char::is_alphanumeric) {
                from = end;
            } else {
                rest.replace_range(at..end, " ");
                from = at + 1;
            }
        }
    }
    rest
}

/// 📚️ Every stored JSON document of the norm, then every edited document of the named tables.
pub(super) fn documents(rule: &GermanRule) -> Vec<(String, Value)> {
    let mut found = Vec::new();
    let mut open = vec![family_any_dir()];
    while let Some(place) = open.pop() {
        for entry in std::fs::read_dir(&place).expect("folder") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|kind| kind == "json") {
                let tree = json(&path);
                if ["catalogue", "geometry", "partNumberRule"].iter().all(|key| tree.get(key).is_some()) {
                    found.push((path.display().to_string(), tree));
                }
            }
        }
    }
    for name in strings(&rule.table["tables"]) {
        let table = json(&folder().join(&name).join("🔣️.json"));
        let reference = json(&folder().join(&name).join(table["document"].as_str().expect("document")));
        for case in table["cases"].as_array().expect("cases") {
            let mut tree = reference.clone();
            for edit in case["edits"].as_array().expect("edits") {
                *tree.pointer_mut(edit["at"].as_str().expect("at")).expect("place") = edit["value"].clone();
            }
            found.push((format!("{name} {}", case["id"]), tree));
        }
    }
    found
}

#[test]
fn the_search_finds_english_words_and_decimal_points() {
    let rule = GermanRule::read();
    for sample in rule.table["samples"].as_array().expect("samples") {
        assert_eq!(rule.found(sample["text"].as_str().expect("text"), &strings(&sample["names"])), strings(&sample["found"]), "{}", sample["id"]);
    }
}

#[test]
fn german_reports_of_all_stored_documents_are_german() {
    let rule = GermanRule::read();
    let documents = documents(&rule);
    assert!(documents.len() > 150, "only {} documents", documents.len());
    let mut faults = Vec::new();
    for (name, tree) in documents {
        let document: Iso16757Snapshot = serde_json::from_value(tree.clone()).unwrap_or_else(|error| panic!("{name}: {error}"));
        faults.extend(rule.faults(&tree, &evaluate(&document)));
    }
    faults.sort();
    faults.dedup();
    assert!(faults.is_empty(), "{faults:#?}");
}

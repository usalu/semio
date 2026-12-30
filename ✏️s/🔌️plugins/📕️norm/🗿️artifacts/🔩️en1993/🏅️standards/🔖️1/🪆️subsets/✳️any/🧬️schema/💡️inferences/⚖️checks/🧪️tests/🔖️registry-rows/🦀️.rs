//! 🔖️ Numbers of the standard come from the registry of norm values: no function that reads a row keeps another number than the ones listed in `🔣️.json`, and each check cites the rows it rests on. `🚦️check-outcome` of the oracles reads the same table for its verdicts.

use crate::check_full_steel_structure;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{ndp_common, AnnexChoice, CheckResult, CheckStatus};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn table() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("registry rows table")
}

fn list<'a>(row: &'a Value, key: &str) -> &'a Vec<Value> {
    row[key].as_array().unwrap_or_else(|| panic!("{key} of {row}"))
}

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or_else(|| panic!("{key} of {row}"))
}

fn texts<'a>(row: &'a Value, key: &str) -> impl Iterator<Item = &'a str> {
    list(row, key).iter().map(|v| v.as_str().expect("text"))
}

fn subset() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.ends_with("✳️any")).expect("the subset folder").to_path_buf()
}

fn checks_folder() -> PathBuf {
    subset().join("🧬️schema/💡️inferences/⚖️checks")
}

/// ✂️ The code of a source without comments and without the content of its texts.
fn code(source: &str) -> String {
    let (mut out, mut rest) = (String::new(), source);
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("//") {
            rest = &rest[rest.find('\n').unwrap_or(rest.len())..];
        } else if c == '"' {
            let mut escaped = false;
            let end = rest[1..].find(|c: char| {
                let closes = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                closes
            });
            out.push_str("\"\"");
            rest = end.map_or("", |end| &rest[end + 2..]);
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// 🧩️ The name of the function a line starts.
fn declared(line: &str) -> Option<&str> {
    let line = line.strip_prefix("pub").map_or(line, |rest| rest.strip_prefix('(').map_or(rest, |rest| rest.split_once(')').map_or(rest, |(_, rest)| rest)).trim_start());
    let name = line.strip_prefix("const ").unwrap_or(line).strip_prefix("fn ")?;
    Some(&name[..name.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(name.len())])
}

/// 🧩️ Every function of a source with its text, from its declaration to the closing brace in the same column.
fn functions(source: &str) -> Vec<(String, String)> {
    let code = code(source.split("#[cfg(test)]").next().unwrap_or_default());
    let lines = code.lines().collect::<Vec<_>>();
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start_matches(' ');
        let Some(name) = declared(trimmed) else { continue };
        let closing = format!("{}}}", &line[..line.len() - trimmed.len()]);
        let single = line.ends_with('}') && line.matches('{').count() == line.matches('}').count();
        let end = if single { at } else { (at + 1..lines.len()).find(|&i| lines[i].starts_with(&closing)).unwrap_or(lines.len() - 1) };
        found.push((name.to_owned(), lines[at..=end].join("\n")));
    }
    found
}

fn in_word(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || *c == '_')
}

/// 🔢️ Every number written in a function; the index of a tuple field is none.
fn literals(body: &str) -> Vec<f64> {
    let chars = body.chars().collect::<Vec<_>>();
    let word = |mut at: usize| {
        while in_word(chars.get(at)) {
            at += 1;
        }
        at
    };
    let (mut found, mut at) = (Vec::<f64>::new(), 0);
    while at < chars.len() {
        if !chars[at].is_ascii_digit() {
            at += 1;
            continue;
        }
        let before = at.checked_sub(1).map(|i| &chars[i]);
        let field = before == Some(&'.') && at.checked_sub(2).map(|i| &chars[i]) != Some(&'.');
        let mut end = word(at);
        if chars.get(end) == Some(&'.') && chars.get(end + 1).is_some_and(char::is_ascii_digit) {
            end = word(end + 1);
        }
        let mantissa = chars[at..end].strip_suffix(&['e']).is_some_and(|m| m.iter().all(|c| c.is_ascii_digit() || matches!(c, '_' | '.')));
        if mantissa && matches!(chars.get(end), Some('+' | '-')) {
            end = word(end + 1);
        }
        if !in_word(before) && !field {
            let written = chars[at..end].iter().filter(|c| **c != '_').collect::<String>();
            let number = ["f64", "f32", "usize", "u8", "u16", "u32", "u64", "i32", "i64"].iter().find_map(|suffix| written.strip_suffix(suffix)).unwrap_or(&written);
            found.push(number.parse().unwrap_or_else(|e| panic!("number {written}: {e}")));
        }
        at = end;
    }
    found.sort_by(f64::total_cmp);
    found.dedup();
    found
}

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("source folder") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            if !path.ends_with("🧪️tests") {
                sources(&path, found);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

fn calls(body: &str, name: &str) -> bool {
    let call = format!("{name}(");
    let body = body.split_once('{').map_or("", |(_, body)| body);
    body.match_indices(&call).any(|(at, _)| !in_word(body[..at].chars().next_back().as_ref()))
}

/// 🕳️ The rows of a table entry a check does not cite: every id of `rows`, and each prefix of `oneOf` without a cited row below it.
fn uncited(check: &CheckResult, entry: &Value) -> Vec<String> {
    let cited = check.ndps();
    let rows = texts(entry, "rows").filter(|row| cited.iter().all(|id| id != row));
    rows.chain(texts(entry, "oneOf").filter(|prefix| cited.iter().all(|id| !id.starts_with(prefix)))).map(str::to_owned).collect()
}

#[test]
fn numbers_and_texts_of_a_source_are_told_apart() {
    let source = "/// 9.0 of it\npub(crate) fn a(x: [f64; 2]) -> f64 {\n    // 8.0\n    let y = x.0 * 1.5e-3_f64 + 235.0f64; // 7.0\n    format!(\"6.0 {{\");\n    (3..=4).count()\n}\n\nfn b2() -> f64 { 0.5 }\n";
    let found = functions(source).into_iter().map(|(name, body)| (name, literals(&body))).collect::<Vec<_>>();
    assert_eq!(found, [("a".to_owned(), vec![1.5e-3, 2.0, 3.0, 4.0, 235.0]), ("b2".to_owned(), vec![0.5])]);
}

#[test]
fn a_function_that_reads_a_row_keeps_only_the_listed_numbers() {
    let (table, root) = (table(), checks_folder());
    let listed = table["functions"].as_object().expect("functions");
    let mut paths = Vec::new();
    sources(&root, &mut paths);
    let (mut wrong, mut seen) = (Vec::new(), BTreeSet::new());
    for path in paths {
        let file = path.strip_prefix(&root).expect("path below the checks").components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
        let own = listed.get(&file);
        let mut written = BTreeMap::<String, Vec<f64>>::new();
        for (name, body) in functions(&std::fs::read_to_string(&path).expect("source")) {
            let known = own.is_some_and(|functions| functions.get(&name).is_some());
            if known {
                written.entry(name).or_default().extend(literals(&body));
            } else if texts(&table, "readers").any(|reader| calls(&body, reader)) {
                wrong.push(format!("{file}: {name} reads a row and is not listed"));
            }
        }
        for (name, mut numbers) in written {
            numbers.sort_by(f64::total_cmp);
            numbers.dedup();
            let expected = list(own.expect("listed file"), &name).iter().map(|v| v.as_f64().expect("number")).collect::<Vec<_>>();
            if numbers != expected {
                wrong.push(format!("{file}: {name} holds {numbers:?}, listed are {expected:?}"));
            }
            seen.insert((file.clone(), name));
        }
    }
    let all = listed.iter().flat_map(|(file, functions)| functions.as_object().expect("functions of a file").keys().map(move |name| (file.clone(), name.clone())));
    let gone = all.filter(|key| !seen.contains(key)).collect::<Vec<_>>();
    assert_eq!((wrong, gone), (Vec::new(), Vec::new()));
}

#[test]
fn every_listed_row_holds_a_number() {
    let table = table();
    let rows = list(&table, "checks").iter().chain(list(&table, "designCases")).flat_map(|entry| texts(entry, "rows")).collect::<BTreeSet<_>>();
    assert!(!rows.is_empty());
    let textual = texts(&table, "withoutNumber").collect::<BTreeSet<_>>();
    let empty = rows.into_iter().filter(|id| ndp_common(id).is_finite() == textual.contains(id)).collect::<Vec<_>>();
    assert_eq!(empty, Vec::<&str>::new());
}

#[test]
fn each_check_cites_the_rows_it_rests_on() {
    let table = table();
    let mut documents = vec![("showcase".to_owned(), full_showcase())];
    for entry in std::fs::read_dir(subset().join("🧪️tests/🧫️fixtures/📄️oracle-documents")).expect("the document folder is readable") {
        let path = entry.expect("directory entry").path();
        let name = path.file_name().expect("name").to_string_lossy().into_owned();
        let document: En1993Snapshot = serde_json::from_str(&std::fs::read_to_string(path.join("🔣️.json")).expect("document")).unwrap_or_else(|e| panic!("{name}: {e}"));
        documents.push((name, document));
    }
    let (mut wrong, mut met) = (Vec::new(), BTreeSet::new());
    for (name, document) in &documents {
        for check in check_full_steel_structure(document).checks {
            let family = list(&table, "checks").iter().filter(|c| check.id.strip_prefix(text(c, "check")).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))).max_by_key(|c| text(c, "check").len());
            let Some(family) = family.filter(|_| check.status != CheckStatus::NotApplicable && check.utilization > 0.0) else { continue };
            met.insert(text(family, "check"));
            let missing = uncited(&check, family);
            if !missing.is_empty() {
                wrong.push(format!("{name}: {} does not cite {missing:?}", check.id));
            }
        }
    }
    let unmet = list(&table, "checks").iter().filter(|c| c["outcome"] == true).map(|c| text(c, "check")).filter(|check| !met.contains(check)).collect::<Vec<_>>();
    assert_eq!((wrong, unmet), (Vec::new(), Vec::new()));
}

#[test]
fn each_design_case_cites_the_rows_of_its_table() {
    use crate::case_catalogue::{evaluate_design_case, En1993Cases};
    use semio_s_plugin_norm_compliance::design_case;

    let table = table();
    for cases in list(&table, "designCases") {
        let entry = design_case::entry::<En1993Cases>(text(cases, "entry")).expect("entry");
        let source = std::fs::read_to_string(checks_folder().join("📇️catalogue/🧪️tests").join(text(cases, "fixture"))).expect("fixture");
        let fixture: Value = serde_json::from_str(&source).expect("fixture");
        let mut evaluated = 0;
        for row in fixture["cases"].as_array().expect("cases").iter().filter(|row| row[3].as_array().is_some_and(|expected| !expected.is_empty())) {
            let mut case = design_case::seed::<En1993Cases>(&entry, "case");
            case.values.texts.extend(serde_json::from_value::<BTreeMap<String, String>>(row[1].clone()).expect("choices"));
            case.values.numbers.extend(serde_json::from_value::<BTreeMap<String, f64>>(row[2].clone()).expect("numbers"));
            let referred = &cases["referred"];
            let reference = referred["choice"].as_str().and_then(|choice| row[1][choice].as_str()).map(|table| &referred[table]).filter(|rows| rows.is_array());
            let mut expected = cases.clone();
            if let Some(rows) = reference {
                expected["oneOf"] = rows.clone();
            }
            for check in evaluate_design_case(&case, AnnexChoice::En) {
                assert_eq!(uncited(&check, &expected), Vec::<String>::new(), "{} {row}: {}", text(cases, "entry"), check.id);
                evaluated += 1;
            }
        }
        assert!(evaluated > 0, "{}", text(cases, "fixture"));
    }
}

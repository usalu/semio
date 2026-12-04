//! 🎯️ Selects direct changed tests and directory members from their declared case, runner and import policies.

use super::{cases, direct_change, paths, text, DeclaredRoute, Workspace, POLICY};
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, path::Path};

use semio_framework_schema_validator::PatternMatcher;
use serde_json::Value;
use std::sync::LazyLock;

struct Classifier { process: PatternMatcher, vitest: PatternMatcher }

fn expression(patterns: &Value) -> Option<PatternMatcher> {
    let patterns = patterns.as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    PatternMatcher::compile(&patterns.join("|")).ok()
}

static CLASSIFIER: LazyLock<Option<Classifier>> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(super::SUITE_SCHEMA).ok()?;
    Some(Classifier {
        process: expression(&schema["definitions"]["Protocol"]["const"]["importPatterns"])?,
        vitest: expression(&POLICY["affected"]["vitestImportPatterns"])?,
    })
});

fn script_test(workspace: &Workspace, file: &str, declared: &dyn Fn(&str) -> bool, cancelled: &dyn Fn() -> bool) -> Option<bool> {
    let rules = &POLICY["affected"];
    let tests = rules["testDirectory"].as_str()?;
    let scan = rules["scanRoots"].as_array()?.iter().any(|scan| scan.as_str().is_some_and(|s| s == "." || Path::new(file).starts_with(s)));
    let extension = POLICY["extensions"].as_array()?.iter().any(|ext| ext.as_str().is_some_and(|s| file.ends_with(s)));
    if !scan || !extension || !file.split('/').any(|part| part == tests) || file.split('/').any(skipped) { return Some(false); }
    let source = super::metadata(workspace, file, cancelled)??;
    let classifier = CLASSIFIER.as_ref()?;
    if classifier.process.is_match_with_cancellation(&source, cancelled)? {
        return (declared(file) && !cases::candidate(file, tests)).then_some(true);
    }
    (!classifier.vitest.is_match_with_cancellation(&source, cancelled)?).then_some(false)
}

fn skipped(name: &str) -> bool {
    let rules = &POLICY["affected"];
    rules["fixtureDirectory"].as_str() == Some(name)
        || rules["skipDirectories"].as_array().is_some_and(|rows| rows.iter().any(|row| row.as_str() == Some(name)))
}

fn member(root: &Path, workspace: &Workspace, directory: &str, declared: &dyn Fn(&str) -> bool, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let rules = &POLICY["affected"];
    let mut found = Vec::new();
    if directory.split('/').any(skipped) { return Some(found); }
    let maximum = rules["maximumTests"].as_u64()? as usize;
    let mut direct_count = 0;
    let mut pending = vec![directory.to_owned()];
    while let Some(path) = pending.pop() {
        for entry in fs::read_dir(root.join(&path)).ok()? {
            if cancelled() { return None; }
            let entry = entry.ok()?;
            let name = entry.file_name().into_string().ok()?;
            if skipped(&name) { continue; }
            let file = format!("{path}/{name}");
            let kind = entry.file_type().ok()?;
            if kind.is_dir() { pending.push(file); }
            else if kind.is_file() {
                if script_test(workspace, &file, declared, cancelled)? {
                    found.push(file);
                    continue;
                }
                if direct_change(&file) {
                    found.push(file);
                    direct_count += 1;
                    if direct_count > maximum { return None; }
                }
            }
        }
    }
    let operands: Vec<_> = found.iter().map(String::as_str).collect();
    paths(root, root, &operands, true, cancelled)?.ok()
}

pub(super) fn select(root: &Path, workspace: &Workspace, changed: Vec<String>, tests: &str,
    budget: u64, language: &str, declared: &dyn Fn(&str) -> bool, cancelled: &dyn Fn() -> bool, notices: &mut Vec<String>,
) -> Option<(Vec<String>, BTreeMap<String, DeclaredRoute>)> {
    let mut groups = Vec::new();
    let mut all = BTreeSet::new();
    for file in changed {
        if cancelled() { return None; }
        let directory = fs::symlink_metadata(root.join(&file)).ok()?.is_dir();
        if !directory && file.split('/').any(|part| POLICY["affected"]["fixtureDirectory"].as_str() == Some(part)) { return None; }
        let requires_case = !directory && !direct_change(&file) && cases::candidate(&file, tests);
        let members = if directory { member(root, workspace, &file, declared, cancelled)? }
            else if requires_case || direct_change(&file) || script_test(workspace, &file, declared, cancelled)? { vec![file.clone()] }
            else { return None; };
        all.extend(members.iter().cloned());
        groups.push((file, directory, requires_case, members));
    }
    let all: Vec<_> = all.into_iter().collect();
    let mut routes = cases::plan(root, workspace, &all, tests, budget, cancelled)?;
    let mut selected = BTreeSet::new();
    for (file, directory, requires_case, members) in groups {
        if requires_case && !routes.contains_key(&file) { return None; }
        let group: BTreeSet<_> = members.iter().map(|member| routes.get(member)
            .map_or(member, |route| &route.file).clone()).collect();
        let message = if !directory { "affected.row.test" } else if group.is_empty() { "affected.row.unmapped" } else { "affected.row.member" };
        notices.push(text(language, message, &[("file", &file), ("tests", &group.len().to_string())]));
        selected.extend(group);
    }
    if selected.is_empty() { notices.push(text(language, "affected.none", &[])); }
    if selected.len() > POLICY["affected"]["maximumTests"].as_u64()? as usize { return None; }
    routes = routes.into_values().map(|route| (route.file.clone(), route)).collect();
    let mut files: Vec<_> = selected.into_iter().collect();
    files.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    Some((files, routes))
}

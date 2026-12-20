//! 🎯️ Selects direct changed tests and directory members from their declared case, runner and import policies.

#[path = "📥️imports/🦀️.rs"]
mod graph;
#[path = "🗂️suites/🦀️.rs"]
mod suite_selection;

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
        return declared(file).then_some(true);
    }
    (!classifier.vitest.is_match_with_cancellation(&source, cancelled)?).then_some(false)
}

pub(super) fn registered_script(source: &str, cancelled: &dyn Fn() -> bool) -> Option<bool> {
    static RUNNERS: LazyLock<Option<Vec<PatternMatcher>>> = LazyLock::new(|| {
        POLICY["runners"].as_array()?.iter().filter(|row| matches!(row["id"].as_str(), Some("bun-test" | "vitest")))
            .map(|row| expression(&row["imports"])).collect()
    });
    for matcher in RUNNERS.as_ref()? {
        if matcher.is_match_with_cancellation(source, cancelled)? { return Some(true); }
    }
    Some(false)
}

pub(super) fn skipped(name: &str) -> bool {
    let rules = &POLICY["affected"];
    rules["fixtureDirectory"].as_str() == Some(name)
        || rules["skipDirectories"].as_array().is_some_and(|rows| rows.iter().any(|row| row.as_str() == Some(name)))
}

pub(super) struct TooWide { count: usize, maximum: usize }

impl TooWide {
    pub(super) fn message(&self, language: &str) -> String {
        text(language, "affected.too-wide", &[("count", &self.count.to_string()), ("maximum", &self.maximum.to_string())])
    }
}

type Checked<T> = Option<Result<T, TooWide>>;

fn overlaps_scan(directory: &str) -> bool {
    let member = Path::new(directory);
    POLICY["affected"]["scanRoots"].as_array().expect("affected scan roots").iter().any(|row| {
        let root = Path::new(row.as_str().expect("scan root"));
        root == Path::new(".") || member.starts_with(root) || root.starts_with(member)
    })
}

fn member(root: &Path, workspace: &Workspace, directory: &str, exact: &mut dyn FnMut(&str) -> Option<bool>, declared: &dyn Fn(&str) -> bool, cancelled: &dyn Fn() -> bool) -> Checked<Vec<String>> {
    let rules = &POLICY["affected"];
    let mut found = Vec::new();
    if directory.split('/').any(skipped) { return Some(Ok(found)); }
    let maximum = rules["maximumTests"].as_u64()? as usize;
    let scans_scripts = overlaps_scan(directory);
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
                if exact(&file)? || script_test(workspace, &file, declared, cancelled)? {
                    found.push(file);
                    continue;
                }
                if direct_change(&file) {
                    direct_count += 1;
                    if direct_count <= maximum { found.push(file); }
                    else if !scans_scripts { return Some(Err(TooWide { count: direct_count, maximum })); }
                }
            }
        }
    }
    if direct_count > maximum { return Some(Err(TooWide { count: maximum + 1, maximum })); }
    let operands: Vec<_> = found.iter().map(String::as_str).collect();
    paths(root, root, &operands, true, cancelled)?.ok().map(Ok)
}

pub(super) fn select(root: &Path, workspace: &Workspace, changed: Vec<String>, tests: &str, level: &str,
    projects: &mut super::vitest::Projects, tables: &[(&str, &Value, super::JsonValue)], budget: u64, language: &str, declared: &dyn Fn(&str) -> bool, cancelled: &dyn Fn() -> bool, notices: &mut Vec<String>,
) -> Checked<(Vec<String>, BTreeMap<String, DeclaredRoute>)> {
    let mut graph = None;
    let mut inventory = suite_selection::Inventory::default();
    let extensions = POLICY["runners"].as_array()?.iter().find(|row| row["id"] == POLICY["vitest"]["id"])?["extensions"].as_array()?;
    let mut groups = Vec::new();
    let mut all = BTreeSet::new();
    let mut directory_limit = None;
    for file in changed {
        if cancelled() { return None; }
        let kind = match fs::symlink_metadata(root.join(&file)) {
            Ok(entry) if entry.is_file() || entry.is_dir() => Some(entry.file_type()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            _ => return None,
        };
        let directory = kind.is_some_and(|kind| kind.is_dir());
        let present = kind.is_some_and(|kind| kind.is_file());
        if !directory && file.split('/').any(|part| POLICY["affected"]["fixtureDirectory"].as_str() == Some(part)) { return None; }
        let mut exact = |file: &str| {
            if !extensions.iter().any(|extension| extension.as_str().is_some_and(|suffix| file.ends_with(suffix))) { return Some(false); }
            Some(matches!(projects.owner(file, workspace, cancelled)?, super::vitest::Resolution::Owned(_)))
        };
        let configured = present && !direct_change(&file) && exact(&file)?;
        let requires_case = present && !configured && !direct_change(&file) && cases::candidate(&file, tests);
        let mut source_row = None;
        let members = if directory {
            match member(root, workspace, &file, &mut exact, declared, cancelled)? {
                Ok(files) => files,
                Err(limit) => { directory_limit = Some(limit); break; }
            }
        }
            else if present && (requires_case || configured || direct_change(&file) || script_test(workspace, &file, declared, cancelled)?) { vec![file.clone()] }
            else {
                if graph.is_none() { graph = Some(graph::Graph::read(root, workspace, cancelled)?); }
                let (own, count) = graph.as_ref()?.nearby(&file, &mut |candidate| {
                    match projects.owner(candidate, workspace, cancelled)? {
                        super::vitest::Resolution::Owned(_) => Some(true),
                        super::vitest::Resolution::Unowned => Some(false),
                        super::vitest::Resolution::Dynamic => None,
                    }
                }, cancelled)?;
                let wide = count > POLICY["affected"]["wideImporters"].as_u64()? as usize;
                let (suited, suites) = if wide || own.is_empty() {
                    inventory.expand(root, workspace, &file, tables, cancelled)?
                } else { (Vec::new(), Vec::new()) };
                let (mode, files) = if !suited.is_empty() && (wide || own.is_empty()) {
                    (if wide { "affected.row.wide" } else { "affected.row.fallback" }, suited)
                } else if own.is_empty() { ("affected.row.unmapped", own) }
                else { ("affected.row.leaf", own) };
                source_row = Some((mode, count, suites.join(", ")));
                files
            };
        all.extend(members.iter().cloned());
        groups.push((file, directory, requires_case, members, source_row));
    }
    let all: Vec<_> = all.into_iter().collect();
    let mut routes = cases::plan(root, workspace, &all, tests, level, budget, cancelled)?;
    let mut selected = BTreeSet::new();
    let mut rows = Vec::new();
    for (file, directory, requires_case, members, source_row) in groups {
        if requires_case && !routes.contains_key(&file) && !script_test(workspace, &file, declared, cancelled)? { return None; }
        let group: BTreeSet<_> = members.into_iter().map(|member| {
            if (directory || source_row.is_some()) && !direct_change(&member) { return member; }
            routes.get(&member).map(|route| route.file.clone()).unwrap_or(member)
        }).collect();
        let default = if !directory { "affected.row.test" } else if group.is_empty() { "affected.row.unmapped" } else { "affected.row.member" };
        let (message, importers, suites) = source_row.unwrap_or((default, 0, String::new()));
        rows.push(text(language, message, &[("file", &file), ("tests", &group.len().to_string()), ("importers", &importers.to_string()), ("suites", &suites)]));
        selected.extend(group);
    }
    if let Some(limit) = directory_limit { return Some(Err(limit)); }
    let maximum = POLICY["affected"]["maximumTests"].as_u64()? as usize;
    if selected.len() > maximum { return Some(Err(TooWide { count: selected.len(), maximum })); }
    notices.extend(rows);
    if selected.is_empty() { notices.push(text(language, "affected.none", &[])); }
    let mut files: Vec<_> = selected.into_iter().collect();
    files.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let mut seen = BTreeSet::new();
    let files = files.into_iter().filter_map(|file| {
        let canonical = routes.get(&file).map(|route| route.file.clone()).unwrap_or(file);
        seen.insert(canonical.clone()).then_some(canonical)
    }).collect();
    routes = routes.into_values().map(|route| (route.file.clone(), route)).collect();
    Some(Ok((files, routes)))
}

#[cfg(test)]
mod reverse_import_tests {
    use super::*;
    #[test]
    fn traverses_reverse_imports_in_bounded_levels() {
        let data: Value = serde_json::from_str(include_str!("🧪️tests/reverse-imports.json")).unwrap();
        let edges = serde_json::from_value(data["edges"].clone()).unwrap();
        let tests: BTreeSet<String> = serde_json::from_value(data["tests"].clone()).unwrap();
        let walk = graph::closure(&edges, data["source"].as_str().unwrap(), data["depth"].as_u64().unwrap() as usize,
            &mut |file| Some(tests.contains(file)), &|| false).unwrap();
        assert_eq!(serde_json::json!(walk.0), data["modules"]);
        assert_eq!(serde_json::json!(walk.1), data["selected"]);
        assert!(graph::closure(&edges, "mod.ts", 2, &mut |_| Some(false), &|| true).is_none());
    }
}

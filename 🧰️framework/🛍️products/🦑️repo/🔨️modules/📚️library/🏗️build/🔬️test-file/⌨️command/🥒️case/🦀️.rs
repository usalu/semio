//! 🥒️ Plans physically authored test cases from the live repository taxonomy.

use semio_framework_filesystem_workspace::Workspace;
use semio_framework_hash::sha256_hex;
use super::{CaseTarget, DeclaredRoute};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

const TAXONOMY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json";
const TEST_DOMAIN: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test";
const MAXIMUM_BYTES: u64 = 4 * 1024 * 1024;
const IMPLEMENTATIONS: [&str; 5] = ["rust", "typescript", "go", "python", "dotnet"];
const DISALLOWED: [&str; 14] = [
    "node_modules", ".git", ".cache", "target", "dist", "📤️dist", "build",
    "out", "storybook-static", ".venv", "__pycache__", "obj", "bin", "🗑️generated",
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Taxonomy {
    file_kinds: BTreeMap<String, FileKind>,
    path_exclusions: BTreeMap<String, Exclusion>,
    tests_dir_name: String,
    test_fixtures_dir_name: String,
    test_feature_file_kind_id: String,
    test_adapter_file_kinds: BTreeMap<String, String>,
    test_implementation_ids: BTreeMap<String, String>,
    schema_scope_owner_levels: OwnerLevels,
    test_domain_path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileKind { emoji: String, extension_chains: Vec<String> }

#[derive(Deserialize)]
struct Exclusion { path: String }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnerLevels { module_member_dir_name: String }

fn component(value: &str) -> bool {
    !matches!(value, "" | "." | "..") && !value.contains(['/', '\\', ':', '\0'])
}

fn filename(taxonomy: &Taxonomy, id: &str) -> Option<String> {
    let kind = taxonomy.file_kinds.get(id)?;
    let name = format!("{}{}", kind.emoji, kind.extension_chains.first()?);
    component(&name).then_some(name)
}

fn parts<'a>(file: &'a str, tests: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let (directory, member) = file.rsplit_once('/')?;
    let (collection, name) = directory.rsplit_once('/')?;
    let (owner, folder) = collection.rsplit_once('/').unwrap_or((".", collection));
    (folder == tests && component(name) && component(member)).then_some((owner, name, member))
}

pub(super) fn candidate(file: &str, tests: &str) -> bool { parts(file, tests).is_some() }

fn project(owner: &str) -> String {
    let slug = owner.split('/').map(|segment| {
        segment.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase()
    }).filter(|segment| !segment.is_empty()).collect::<Vec<_>>().join("-");
    let slug = if slug.is_empty() { "root" } else { &slug };
    format!("test-{slug}-{}", &sha256_hex(owner.as_bytes())[..6])
}

fn allowed(root: &Path, owner: &str, tests: &str, taxonomy: &Taxonomy) -> bool {
    let modules = taxonomy.schema_scope_owner_levels.module_member_dir_name.as_str();
    let mut previous = "";
    let mut collections = 0;
    let mut prefix = String::new();
    for segment in owner.split('/').filter(|_| owner != ".").chain(std::iter::once(tests)) {
        if !component(segment) || DISALLOWED.contains(&segment) || prefix.is_empty() && segment == ".🧬semio" {
            return false;
        }
        if previous != modules {
            if segment == taxonomy.test_fixtures_dir_name { return false; }
            if segment == tests { collections += 1; }
        }
        if !prefix.is_empty() { prefix.push('/'); }
        prefix.push_str(segment);
        if taxonomy.path_exclusions.values().any(|row| {
            prefix == row.path.trim_end_matches('/') || prefix.starts_with(&row.path)
                || prefix.match_indices(&row.path).any(|(index, _)| index > 0 && prefix.as_bytes()[index - 1] == b'/')
        }) || !fs::symlink_metadata(root.join(&prefix)).is_ok_and(|info| info.is_dir()) {
            return false;
        }
        previous = segment;
    }
    collections == 1
}

/// 🎚️ The level a run takes its cases at: the `--level` flag, else a valid `SEMIO_TEST_LEVEL`, else quick; the same rule and fixture (`🧪️tests/case-selection.json`) as the TypeScript `testFileLevelV1`.
pub(super) fn resolve_level(flag: Option<&str>, environment: Option<&str>) -> &'static str {
    match flag.or(environment) { Some("long") => "long", _ => "quick" }
}

fn route(file: String, owner: &str, case: &str, domain: &str, level: &str, budget: u64, preparation: u64) -> DeclaredRoute {
    DeclaredRoute {
        file, mode: "case", runner: "repo-case", environment: "native", table: None,
        suite: "repo-case", owner: owner.to_owned(), typecheck: "none", budget, preparation: Some(preparation), python: false,
        launcher: None, runs_on_host: true,
        target: Some(CaseTarget {
            project: project(owner),
            arguments: vec![format!("./{domain}/📜️script.ts"), "cases".into(), owner.into(), level.into(), "--case".into(), case.into()],
        }),
    }
}

pub(super) fn plan(root: &Path, workspace: &Workspace, files: &[String], tests: &str, level: &str, budget: u64, cancelled: &dyn Fn() -> bool) -> Option<BTreeMap<String, DeclaredRoute>> {
    if !files.iter().any(|file| candidate(file, tests)) { return Some(BTreeMap::new()); }
    let mut bytes = Vec::new();
    if !workspace.observe_optional_bytes(TAXONOMY, MAXIMUM_BYTES, cancelled, &mut |part| bytes.extend_from_slice(part)).ok()? {
        return None;
    }
    let taxonomy: Taxonomy = serde_json::from_slice(&bytes).ok()?;
    if taxonomy.tests_dir_name != tests || !component(&taxonomy.test_fixtures_dir_name)
        || !component(&taxonomy.schema_scope_owner_levels.module_member_dir_name)
        || taxonomy.test_domain_path != TEST_DOMAIN {
        return None;
    }
    let feature = filename(&taxonomy, &taxonomy.test_feature_file_kind_id)?;
    let adapters = taxonomy.test_adapter_file_kinds.iter().filter(|(key, _)| {
        taxonomy.test_implementation_ids.get(*key).is_some_and(|id| IMPLEMENTATIONS.contains(&id.as_str()))
    }).map(|(_, kind)| filename(&taxonomy, kind)).collect::<Option<HashSet<_>>>()?;
    let preparation = super::POLICY["native"]["cargo"]["maximumFundedMs"].as_u64()?;
    let mut routes = BTreeMap::new();
    for file in files {
        if cancelled() { return None; }
        let Some((owner, name, member)) = parts(file, tests) else { continue; };
        if name == taxonomy.test_fixtures_dir_name || (member != feature && !adapters.contains(member)) { continue; }
        let (directory, _) = file.rsplit_once('/')?;
        let source = format!("{directory}/{feature}");
        if !allowed(root, owner, tests, &taxonomy)
            || !fs::symlink_metadata(root.join(&source)).is_ok_and(|info| info.is_file()) {
            continue;
        }
        routes.insert(file.clone(), route(source, owner, name, &taxonomy.test_domain_path, level, budget, preparation));
    }
    Some(routes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn case_project_and_arguments_match_the_shared_fixture() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/case-selection.json")).unwrap();
        let owner = fixture["owner"].as_str().unwrap();
        let name = fixture["name"].as_str().unwrap();
        let feature = fixture["feature"].as_str().unwrap();
        let files = fixture["members"].as_array().unwrap().iter().map(|member| {
            format!("{owner}/🧪️tests/{name}/{}", member.as_str().unwrap())
        }).collect::<Vec<_>>();
        for file in files {
            let (resolved_owner, resolved_case, _) = parts(&file, "🧪️tests").unwrap();
            let route = route(format!("{owner}/🧪️tests/{name}/{feature}"), resolved_owner, resolved_case, TEST_DOMAIN, fixture["level"].as_str().unwrap(), 900_000, 7_200_000);
            let target = route.target.unwrap();
            assert_eq!(target.project, fixture["project"]);
            assert_eq!(target.arguments, [
                fixture["entry"].as_str().unwrap(), "cases", owner,
                fixture["level"].as_str().unwrap(), "--case", name,
            ]);
        }
    }

    #[test]
    fn every_level_source_of_the_shared_fixture_resolves_as_in_typescript() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/case-selection.json")).unwrap();
        for row in fixture["levels"].as_array().unwrap() {
            assert_eq!(resolve_level(row["flag"].as_str(), row["environment"].as_str()), row["expected"].as_str().unwrap(), "{row}");
        }
    }

    #[test]
    fn the_plan_of_a_case_shows_the_level_it_runs_at() {
        for level in ["quick", "long"] {
            let planned = route("o/🧪️tests/c/🥒️.feature".into(), "o", "c", TEST_DOMAIN, level, 1, 2).target.unwrap();
            assert_eq!(planned.arguments[3], level);
            assert_eq!(planned.arguments[2], "o");
            assert_eq!(planned.arguments[5], "c");
        }
    }
}

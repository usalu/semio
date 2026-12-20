//! 🗂️ Resolves test suite ownership and emits public command plan rows.

#[path = "🧰️tools/🦀️.rs"]
mod tools;
use super::{accepts, imports, path_matches, text, JsonValue, Serialize, Value, POLICY};
use super::{metadata, Workspace};

pub(super) fn lists(suite: &JsonValue, field: &str, value: &str) -> bool {
    suite[field].as_array().is_some_and(|rows| rows.iter().any(|row| row == value))
}

pub(super) fn owners<'a>(table: &'a JsonValue, module: &str) -> Vec<&'a JsonValue> {
    let Some(suites) = table["suites"].as_array() else { return Vec::new() };
    let mut matched = Vec::new();
    let mut explicit = false;
    let mut deepest = None;
    for suite in suites {
        let named = lists(suite, "files", module);
        let full = named && suite["testNamePattern"].as_str().is_none();
        let depth =
            suite["trees"].as_array().into_iter().flatten().filter_map(JsonValue::as_str).map(|tree| tree.strip_suffix('/').unwrap_or(tree)).filter(|tree| module.strip_prefix(*tree).is_some_and(|tail| tail.starts_with('/'))).map(str::len).max();
        explicit |= full;
        deepest = deepest.max(depth);
        matched.push((suite, named, depth));
    }
    matched.into_iter().filter_map(|(suite, named, depth)| (named || !explicit && depth.is_some() && depth == deepest).then_some(suite)).collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SuiteRoute {
    file: String,
    mode: &'static str,
    runner: &'static str,
    environment: &'static str,
    table: String,
    suite: String,
    owner: String,
    typecheck: String,
    budget_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    preparation_ms: Option<u64>,
    python: bool,
    launcher: Option<String>,
    runs_on_host: bool,
}

impl SuiteRoute {
    pub(super) fn render(&self, language: &str) -> String {
        let mut extras = String::new();
        if self.python {
            extras.push_str(&text(language, "plan.extra-python", &[]));
        }
        if let Some(launcher) = &self.launcher {
            extras.push_str(&text(language, "plan.extra-launcher", &[("launcher", launcher)]));
        }
        if !self.runs_on_host {
            extras.push_str(&text(language, "plan.extra-skipped", &[]));
        }
        let seconds = (self.budget_ms + self.preparation_ms.unwrap_or(0) + 500) / 1000;
        text(language, "plan.row", &[("file", &self.file), ("mode", self.mode), ("suite", &format!("{}:{}", self.table, self.suite)), ("typecheck", &self.typecheck), ("seconds", &seconds.to_string()), ("extras", &extras)])
    }
}

pub(super) struct Planner<'a> {
    root: &'a std::path::Path,
    workspace: &'a Workspace,
    cancelled: &'a dyn Fn() -> bool,
    policy_checked: bool,
}

impl<'a> Planner<'a> {
    pub(super) fn new(root: &'a std::path::Path, workspace: &'a Workspace, cancelled: &'a dyn Fn() -> bool) -> Self {
        Self { root, workspace, cancelled, policy_checked: false }
    }

    pub(super) fn plan(&mut self, file: &str, module: &str, source: &str, owner: &Value, suites: &[&JsonValue]) -> Option<Vec<SuiteRoute>> {
        let cancelled = self.cancelled;
        let workspace = self.workspace;
        let imported = imports::imported(source, cancelled)?;
        let mut rules = POLICY["rules"].as_array()?.iter().filter(|rule| path_matches(rule, file) && accepts(rule, "owners", "table") && accepts(rule, "imports", imported) && accepts(rule, "sources", "plain"));
        let rule = rules.next()?;
        if rules.next().is_some() || rule["runner"] != "bun-test" {
            return None;
        }
        let environment = POLICY["exceptions"].as_array()?.iter().find(|row| row["file"] == file).unwrap_or(rule)["environment"].as_str()?;
        let platform = match std::env::consts::OS {
            "macos" => "darwin",
            "windows" => "win32",
            other => other,
        };
        let mut inferred_python = false;
        if suites.iter().any(|suite| !lists(suite, "tools", "python")) {
            if !self.policy_checked {
                tools::current(workspace, cancelled)?;
                self.policy_checked = true;
            }
            inferred_python = tools::python(self.root, file, source, |path| metadata(workspace, path, cancelled), cancelled)?;
        }
        suites
            .iter()
            .map(|suite| {
                if cancelled() {
                    return None;
                }
                Some(SuiteRoute {
                    file: file.to_owned(),
                    mode: "suite",
                    runner: rule["runner"].as_str()?,
                    environment,
                    table: owner["id"].as_str()?.into(),
                    suite: suite["id"].as_str()?.to_owned(),
                    owner: owner["owner"].as_str()?.into(),
                    typecheck: suite["typecheck"].as_str()?.to_owned(),
                    budget_ms: suite["budgetMs"].as_u64()?,
                    preparation_ms: suite["preparationMs"].as_u64(),
                    python: inferred_python || lists(suite, "tools", "python"),
                    launcher: suite["fileLaunchers"][module].as_str().map(str::to_owned),
                    runs_on_host: suite["platforms"].as_array().is_none() || lists(suite, "platforms", platform),
                })
            })
            .collect()
    }
}

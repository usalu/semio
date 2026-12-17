//! 🧰️ Adapts the native tool registry's authored scopes to the spawn consultation.

use super::{Access, Registry, Scope};
use serde_json::Value;
use std::collections::HashMap;

#[path = "../registry_glob.rs"]
mod glob;

pub use glob::matches_path;
use glob::TOOLS_MODULE;

pub(super) fn values(document: &Value) -> impl Iterator<Item = &Value> {
    document.as_array().into_iter().flatten()
}

pub(super) fn patterns(document: &Value) -> impl Iterator<Item = &str> {
    values(document).filter_map(Value::as_str)
}

/// 🗂️ The tool ids, adapter scopes and caller rules supplied by one validated native registry.
pub struct RegistryRules<'a> {
    tools: HashMap<&'a str, &'a Value>,
    test_callers: &'a Value,
    scan: &'a Value,
    commands: HashMap<&'a str, &'a Value>,
}

impl<'a> RegistryRules<'a> {
    pub(crate) fn from_document(document: &'a Value) -> Self {
        let tools = values(&document["tools"]).filter_map(|tool| Some((tool["id"].as_str()?, tool))).collect();
        let commands = values(&document["tools"]).flat_map(|tool| patterns(&tool["commands"]).map(move |command| (command, tool))).collect();
        Self { tools, test_callers: &document["testCallers"], scan: &document["scan"], commands }
    }

    pub(super) fn command(&self, word: &str) -> Option<(&'a str, &'a str)> {
        let base = word.rsplit(['/', '\\']).next()?;
        let normalized = base.rsplit_once('.').filter(|(_, suffix)| ["exe", "cmd", "bat"].iter().any(|ending| ending.eq_ignore_ascii_case(suffix))).map_or(base, |(name, _)| name);
        let entry = *self.commands.get(normalized)?;
        Some((entry["id"].as_str()?, entry["commands"][0].as_str()?))
    }

    pub(super) fn scan_path(&self, path: &str, language: &str) -> bool {
        path.rsplit('/').next().and_then(|name| name.rsplit_once('.')).is_some_and(|(_, ext)| patterns(&self.scan["extensions"][language]).any(|suffix| suffix.strip_prefix('.') == Some(ext)))
    }

    pub(super) fn ignored(&self, path: &str) -> bool {
        use super::scan::SELF;
        let name = path.rsplit('/').next().unwrap_or_default();
        name.starts_with('.') || path.split('/').any(|segment| patterns(&self.scan["ignoredSegments"]).any(|ignored| segment == ignored))
            || SELF.iter().any(|pattern| matches_path(pattern, path))
    }

    pub(super) fn declared_path(&self, path: &str) -> bool {
        path.rsplit('/').next().is_some_and(|name| patterns(&self.scan["declaredNames"]).any(|candidate| name == candidate))
    }

    pub(super) fn scope(&self, path: &str) -> Scope {
        let explicit_test = path.rsplit_once('.').is_some_and(|(stem, ext)| !ext.is_empty() && ext.bytes().all(|byte| byte.is_ascii_lowercase()) && (stem.ends_with(".test") || stem.ends_with(".spec")));
        if explicit_test || path.ends_with("_test.go") || path.split('/').any(|segment| patterns(&self.scan["testSegments"]).any(|word| segment == word)) {
            Scope::Test
        } else {
            Scope::Prod
        }
    }

    pub(super) fn ecma_callee(&self, name: &str) -> Option<(usize, &'a str, &'a str)> {
        values(&self.scan["callees"]).enumerate().find_map(|(rank, callee)| {
            if callee["language"] != "ts" || callee["name"] != name {
                return None;
            }
            Some((rank, callee["name"].as_str()?, callee["shape"].as_str()?))
        })
    }

    pub(super) fn go_callees(&self) -> impl Iterator<Item = &'a str> {
        values(&self.scan["callees"]).filter_map(|row|
            (row["language"] == "go" && row["shape"] == "command")
                .then(|| row["name"].as_str()).flatten())
    }

    pub(super) fn python_callees(&self) -> impl Iterator<Item = &'a str> {
        values(&self.scan["callees"]).filter_map(|row|
            (row["language"] == "python" && matches!(row["shape"].as_str(), Some("array" | "optionsCmd")))
                .then(|| row["name"].as_str()).flatten())
    }

    pub(super) fn self_expression(&self, expression: &str) -> bool {
        patterns(&self.scan["selfExpressions"]).any(|name| name == expression)
    }

    pub(super) fn shell_wrapper(&self, command: &str) -> bool {
        patterns(&self.scan["shellWrappers"]).any(|name| name == command)
    }
}

impl Registry for RegistryRules<'_> {
    fn access(&self, tool: &str, path: &str) -> Option<Access> {
        let entry = self.tools.get(tool)?;
        let raw_spawn = entry["adapter"].as_str() == Some(path) || entry["provision"]["installer"].as_str() == Some(path) || patterns(&entry["adapterScope"]).any(|pattern| matches_path(pattern, path)) || matches_path(TOOLS_MODULE, path);
        let caller = patterns(&entry["allowedCallers"]).chain(patterns(self.test_callers)).any(|pattern| matches_path(pattern, path));
        Some(Access { raw_spawn, caller })
    }
}

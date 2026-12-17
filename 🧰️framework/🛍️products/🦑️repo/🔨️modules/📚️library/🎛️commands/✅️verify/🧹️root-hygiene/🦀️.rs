//! 🧺 Checks the live repository root against the shared hygiene policy.

use semio_framework_replica_boundary::normalize::nfc;
use semio_framework_repo_js_regex::Regex;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

const POLICY: &str = include_str!("🔣️.json");
static CATALOGUE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../📖️texts/🔣️.json")).expect("verification texts"));
static RULES: LazyLock<Policy> = LazyLock::new(|| Policy::parse(POLICY).expect("root hygiene policy"));

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    version: u64,
    allowed: Vec<String>,
    machine_state: Vec<String>,
    machine_state_patterns: Vec<String>,
}

struct Policy {
    names: HashSet<String>,
    patterns: Vec<Regex>,
}

impl Policy {
    fn parse(document: &str) -> Result<Self, String> {
        let rules: Rules = serde_json::from_str(document).map_err(|error| error.to_string())?;
        if rules.version != 1 {
            return Err(format!("Unsupported root hygiene policy version {}", rules.version));
        }
        let names = rules.allowed.iter().chain(&rules.machine_state).map(|name| nfc(name)).collect();
        let patterns = rules.machine_state_patterns.iter().map(|pattern| Regex::new(pattern, "u")).collect::<Result<_, _>>()?;
        Ok(Self { names, patterns })
    }

    fn breaches<'a>(&self, entries: &'a [String]) -> Vec<&'a str> {
        let mut breaches: Vec<_> = entries
            .iter()
            .map(String::as_str)
            .filter(|entry| {
                let name = nfc(entry);
                !self.names.contains(&name) && !self.patterns.iter().any(|pattern| pattern.is_match(&name))
            })
            .collect();
        breaches.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
        breaches
    }
}

pub(super) fn text(key: &str, language: &str) -> &'static str {
    CATALOGUE["messages"][key][language].as_str().expect("root hygiene text")
}

pub(super) fn usage(language: &str) -> &'static str {
    text("root-hygiene.usage", language)
}

pub(super) fn missing_root(language: &str) -> &'static str {
    text("root-hygiene.root", language)
}

fn report(entries: &[String], language: &str) -> Result<String, Vec<String>> {
    let breaches = RULES.breaches(entries);
    if breaches.is_empty() {
        return Ok(text("root-hygiene.clean", language).replace("{entries}", &entries.len().to_string()));
    }
    let unexpected = text("root-hygiene.unexpected-entry", language);
    let summary = text("root-hygiene.breach", language).replace("{breaches}", &breaches.len().to_string());
    Err(breaches.into_iter().map(|name| unexpected.replace("{name}", name)).chain([summary]).collect())
}

/// 🔦 Reads each root entry once and emits a verdict without starting a runtime.
pub(super) fn run(root: &Path, language: &str) -> Result<String, Vec<String>> {
    let entries: std::io::Result<Vec<_>> = std::fs::read_dir(root).and_then(|entries| entries.map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned())).collect());
    let entries = entries.map_err(|error| vec![text("root-hygiene.read", language).replace("{detail}", &error.to_string())])?;
    report(&entries, language)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

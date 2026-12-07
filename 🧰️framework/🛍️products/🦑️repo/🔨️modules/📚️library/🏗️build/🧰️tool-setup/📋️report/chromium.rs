//! 🎭 Opens the pinned Playwright registry in an admitted observation child.

use super::{native_version, VersionProbe};
use semio_framework_process_owned_child::capture_text;
use serde_json::Value;
use std::{ffi::OsStr, path::{Path, PathBuf}, process::Command, sync::LazyLock};

const BROWSER_SCHEMA: &str = include_str!("../../../🧪️testing/🌐️browser/🧬️schema/🔣️.json");
const BRIDGE: &str = include_str!("../../../🧪️testing/🌐️browser/🩺️executables/🟨️.cjs");
const RUN: &str = r#"
const [registry, browserEnvironment, locationPrefix, cacheFolder, ...names] = process.argv.slice(1);
module.exports(require, registry, names).then(() => {
  const location = require("node:path").join(process.env[browserEnvironment], cacheFolder);
  process.stdout.write("\n" + locationPrefix + JSON.stringify(location) + "\n");
}, error => { console.error(error); process.exitCode = 1; });
"#;

pub(super) fn policy() -> &'static Value { &native_version()["runtimeProbe"]["chromium"] }

pub(super) fn revision<'a>(rows: &'a Value, rule: &Value) -> Option<&'a str> {
    let field = rule["field"].as_str()?;
    let name = rule["where"]["name"].as_str()?;
    for row in rows.as_array()? {
        if row.is_null() { return None; }
        let mut candidate = &row["name"];
        while let Some([item]) = candidate.as_array().map(Vec::as_slice) {
            candidate = item;
        }
        if candidate == name { return row[field].as_str(); }
    }
    None
}

static BROWSER_POLICY: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(BROWSER_SCHEMA).expect("authored browser policy"));

/// 🗝 Resolves the actual package supplying both the browser pin and its registry.
pub fn package(root: &Path, probe: &VersionProbe) -> Option<PathBuf> {
    let rule = &probe.row()["pin"];
    let from = root.join("node_modules").join(rule["from"].as_str()?).canonicalize().ok()?;
    let name = rule["package"].as_str()?;
    from.parent()?.ancestors().map(|directory| directory.join(name).join("package.json"))
        .find(|candidate| candidate.exists()).and_then(|manifest| manifest.parent().map(Path::to_owned))
}

/// 📂 Names the browser cache selected by the same registry used by browser setup.
pub fn cache(root: &Path, entry: &Value, explicit: Option<&OsStr>) -> Option<PathBuf> {
    if let Some(explicit) = explicit { return Some(PathBuf::from(explicit)); }
    let segments = &entry["environment"]["cacheDirectories"][browser_environment()];
    let base = root.join(sections(&policy()["cacheRoot"])?);
    Some(base.join(sections(segments)?))
}

fn sections(value: &Value) -> Option<PathBuf> {
    value.as_array()?.iter().map(Value::as_str).collect()
}

/// 🏷 Names the browser cache environment key in the execution registry.
pub fn browser_environment() -> &'static str {
    policy()["browserEnvironment"].as_str().expect("authored browser cache environment")
}

/// 🧰 Constructs the bounded observation of both pinned browser executables.
pub fn command(runtime: &Path, package: &Path, browsers: &Path, pin: &str) -> Option<Command> {
    let bundle = package.join(sections(&policy()["bundle"])?);
    let prefix = policy()["cachePrefix"].as_str()?;
    let receipt = policy()["locationPrefix"].as_str()?;
    let names = BROWSER_POLICY["definitions"]["Policy"]["const"]["executables"]
        .as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    let mut command = Command::new(runtime);
    command.args(["--eval", &format!("{BRIDGE}\n{RUN}"), "--"]).arg(bundle)
        .arg(browser_environment()).arg(receipt).arg(format!("{prefix}{pin}")).args(names)
        .env(browser_environment(), browsers);
    Some(command)
}

/// 🧾 Reads the successful bridge result after settling its whole subprocess tree.
pub fn observed_location(command: Command, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<String> {
    let limits = capture_text::Limits {
        bytes: native_version()["maximumProbeBytes"].as_u64()? as usize,
        lines: native_version()["maximumProbeLines"].as_u64()? as usize,
    };
    let captured = capture_text::capture(command, limits, cancelled).ok()?;
    if captured.exit != Some(0) || captured.child_signal.is_some() || captured.refusal.is_some() { return None; }
    let prefix = policy()["locationPrefix"].as_str()?;
    let wire = captured.output.lines().rev().find_map(|line| line.strip_prefix(prefix))?;
    serde_json::from_str(wire).ok()
}

#[cfg(test)]
#[test]
fn cache_path_matches_the_browser_environment_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("../../../🧪️testing/🌐️browser/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let root = Path::new("workspace");
    let default = root.join(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
    let entry = serde_json::json!({"environment":{"cacheDirectories":{(browser_environment()):["tools","ms-playwright"]}}});
    for row in vectors["pathCases"].as_array().unwrap() {
        let explicit = row["existing"].as_str().map(OsStr::new);
        assert_eq!(cache(root, &entry, explicit), Some(explicit.map_or_else(|| default.clone(), PathBuf::from)));
    }
}

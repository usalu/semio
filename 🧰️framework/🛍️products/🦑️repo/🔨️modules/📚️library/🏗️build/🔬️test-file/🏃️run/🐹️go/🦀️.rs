//! 🐹️ Authenticates a dispatched Go test package against its physical checkout.

use super::{direct_plan, metadata, runner, Outcome, DOMAIN, POLICY_SOURCE, SUITE_SCHEMA_PATH};
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const SCHEMA: &str = include_str!("🔣️.json");
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> =
    LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("Go test-file request schema"));
static SCHEMA_VALUE: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(SCHEMA).expect("Go test-file port"));

/// 🚪️ Names the owned Go test-file process port and its finite request size.
pub fn port() -> &'static Value {
    &SCHEMA_VALUE["definitions"]["Port"]["const"]
}

/// 📋️ Names the pure outer Go planner bound to the same executable as the registered runner.
pub fn plan_port() -> &'static Value {
    &SCHEMA_VALUE["definitions"]["PlanPort"]["const"]
}

/// 🧭️ Plans a whole direct Go batch from the physical checkout, leaving other owners to the normal planner.
pub fn outer_plan(root: &Path, request: &str, cancelled: &dyn Fn() -> bool) -> Option<String> {
    static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
        let schema = json!({"definitions":{"PlanRequest":SCHEMA_VALUE["definitions"]["PlanRequest"]},"$ref":"#/definitions/PlanRequest"});
        OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("Go outer route request")
    });
    if request.len() > plan_port()["maximumRequestBytes"].as_u64()? as usize || cancelled()
        || VALIDATOR.validate_json(request).is_err() { return None; }
    let request: Value = serde_json::from_str(request).ok()?;
    let cwd = Path::new(request["cwd"].as_str()?);
    if !cwd.is_absolute() { return None; }
    let cwd = cwd.canonicalize().ok()?;
    if !cwd.starts_with(root) { return None; }
    let files = request["files"].as_array()?;
    let mut args = ["test-file", "--dry-run", "--json", "--"].map(str::to_owned).to_vec();
    for file in files {
        let file = file.as_str()?;
        if !file.ends_with("_test.go") { return None; }
        args.push(file.into());
    }
    let Outcome::Output(output) = direct_plan(root, &cwd, &args, request["language"].as_str()?, cancelled)? else { return None; };
    let plan: Value = serde_json::from_str(&output).ok()?;
    let rows = plan["files"].as_array()?;
    if rows.is_empty() { return None; }
    let workspace = Workspace::new(root).ok()?;
    let mut used = BTreeSet::from([SUITE_SCHEMA_PATH.to_owned()]);
    used.extend(["🔣️.json","🧬️schema/🔣️.json","📖️texts/🔣️.json"].map(|file| format!("{DOMAIN}/{file}")));
    for table in super::POLICY["tables"].as_array()? { used.insert(table["table"].as_str()?.to_owned()); }
    for row in rows {
        let file = row["file"].as_str()?;
        if row["mode"] != "go" || !row["table"].is_null() || !file.ends_with("_test.go")
            || metadata(&workspace, file, cancelled)??.contains("vitest") { return None; }
        used.insert(file.into());
        used.insert(row["selection"]["manifest"].as_str()?.into());
    }
    if cancelled() { return None; }
    let output = json!({"version":1,"plan":plan,"used":used}).to_string();
    (output.len() <= plan_port()["maximumOutputBytes"].as_u64()? as usize).then_some(output)
}

/// 🗺️ Carries only registry tool arguments freshly resolved within the supplied checkout.
pub struct Invocation {
    pub directory: PathBuf,
    pub arguments: Vec<String>,
}

fn relative(path: &str) -> bool {
    !path.contains(['\\', ':', '\0']) && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

/// 📌️ Resolves the selected Go module and exact test command from the original Source.
pub fn prepare(root: &Path, request: &str, cancelled: &dyn Fn() -> bool) -> Option<Invocation> {
    if request.len() > port()["maximumRequestBytes"].as_u64()? as usize || cancelled()
        || VALIDATOR.validate_json(request).is_err() {
        return None;
    }
    let request: Value = serde_json::from_str(request).ok()?;
    let file = request["file"].as_str()?;
    if !file.ends_with(".go") || !relative(file) { return None; }
    let workspace = Workspace::new(root).ok()?;
    if metadata(&workspace, &format!("{DOMAIN}/🔣️.json"), cancelled)?? != POLICY_SOURCE
        || workspace.entry_facts(file,cancelled).ok()??.directory {
        return None;
    }
    let policy = &super::POLICY;
    if let Some(feature) = runner::case_feature(file, policy["affected"]["testDirectory"].as_str()?) {
        if metadata(&workspace, &feature, cancelled)?.is_some() { return None; }
    }
    let manifest = policy["native"]["go"]["manifest"].as_str()?;
    let mut observe = |path: &str| super::go_manifest_present(&workspace, path, cancelled);
    let observed = runner::GoManifestObservations::default().select(file, manifest, &mut observe, cancelled)??;
    if cancelled() || request["selection"] != serde_json::to_value(&observed).ok()? { return None; }
    let runner::Selection::Go { directory, arguments, .. } = observed else { return None; };
    let directory=if directory=="." { root.to_owned() } else { root.join(directory) };
    Some(Invocation { directory, arguments })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

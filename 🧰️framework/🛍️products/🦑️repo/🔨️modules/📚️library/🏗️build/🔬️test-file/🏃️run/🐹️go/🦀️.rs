//! 🐹️ Authenticates a dispatched Go test package against its physical checkout.

use super::{metadata, runner, DOMAIN, POLICY_SOURCE};
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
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
    let mut read = |path: &str| metadata(&workspace, path, cancelled);
    let observed = runner::go(file, manifest, &mut read)??;
    if cancelled() || request["selection"] != serde_json::to_value(&observed).ok()? { return None; }
    let runner::Selection::Go { directory, arguments, .. } = observed else { return None; };
    let directory=if directory=="." { root.to_owned() } else { root.join(directory) };
    Some(Invocation { directory, arguments })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

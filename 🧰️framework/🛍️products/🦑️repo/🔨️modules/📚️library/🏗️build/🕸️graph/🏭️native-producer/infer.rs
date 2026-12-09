//! 🧮️ The pure answers of the derived-node kinds project-set and project over already parsed root configurations.
//! @see ../🧮️derived-nodes/🧩️kinds/🟨️.mjs

use super::manifest::{dependency_names, unique};
use super::policy::POLICY;
use super::roster::{dir_of, PROJECT_BASENAME};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// 📖️ One configuration file of a root as read: whether it parses, its authored project name and its parsed manifest.
#[derive(Clone, Debug)]
pub struct Read { pub ok: bool, pub name: Option<String>, pub manifest: Value, pub sha256: String }

impl Read {
    /// 🗃️ The cacheable document form of the read.
    pub fn to_value(&self) -> Value { json!({"ok": self.ok, "name": self.name, "manifest": self.manifest, "sha256": self.sha256}) }

    /// 🗃️ Restores a read from its document form.
    pub fn from_value(value: &Value) -> Option<Self> {
        Some(Self { ok: value["ok"].as_bool()?, name: value["name"].as_str().map(str::to_owned), manifest: value["manifest"].clone(), sha256: value["sha256"].as_str()?.to_owned() })
    }
}

/// 📁️ The configuration files present in one project root, in the order the assembly reads them.
#[derive(Clone, Debug, Default)]
pub struct RootConfig { pub files: Vec<(String, Read)> }

impl RootConfig {
    /// 🔎️ The read of one named configuration file.
    pub fn get(&self, name: &str) -> Option<&Read> { self.files.iter().find(|(file, _)| file == name).map(|(_, read)| read) }
}

/// 📋️ The roots of a candidate list: every directory with an authored project file or a Cargo manifest.
pub fn roots_of(project_files: &[&str], cargo_files: &[&str]) -> (Vec<String>, BTreeSet<String>) {
    let with_project: BTreeSet<String> = project_files.iter().map(|file| dir_of(file).to_owned()).collect();
    let roots = with_project.iter().cloned().chain(cargo_files.iter().map(|file| dir_of(file).to_owned())).collect::<BTreeSet<_>>();
    (roots.into_iter().collect(), with_project)
}

/// 🏗️ The project set of the given roots.
pub fn project_set(roots: &[String], with_project: &BTreeSet<String>, configs: &BTreeMap<String, RootConfig>) -> Value {
    let empty = RootConfig::default();
    let mut names = Map::new();
    let mut duplicates = BTreeSet::new();
    let projects: Vec<Value> = roots.iter().map(|root| {
        let config = configs.get(root).unwrap_or(&empty);
        let entry = config.get(if with_project.contains(root) { PROJECT_BASENAME } else { "Cargo.toml" });
        let (name, unavailable) = match entry { None => (None, false), Some(read) if !read.ok => (None, true), Some(read) => (read.name.clone(), false) };
        if let Some(name) = &name {
            if names.contains_key(name) { duplicates.insert(name.clone()); } else { names.insert(name.clone(), json!(root)); }
        }
        json!({"root": root, "name": name, "unavailable": unavailable, "files": config.files.iter().map(|(file, _)| file).collect::<Vec<_>>()})
    }).collect();
    json!({"projects": projects, "names": names, "duplicates": duplicates})
}

fn truthy(value: &Value) -> bool {
    match value { Value::Null => false, Value::Bool(flag) => *flag, Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()), Value::String(text) => !text.is_empty(), _ => true }
}

/// 🏗️ The project node of one root: name, declared dependency names, named inputs and declared targets.
pub fn project_node(root: &str, config: &RootConfig) -> Value {
    let values: Vec<&Value> = config.files.iter().map(|(_, read)| &read.manifest).collect();
    let declared = values.iter().find(|value| value["format"] == "project.json");
    let named = values.iter().find(|value| truthy(&value["name"]));
    let name = declared.map(|value| &value["name"]).filter(|value| !value.is_null()).or_else(|| named.map(|value| &value["name"]).filter(|value| !value.is_null())).cloned().unwrap_or(Value::Null);
    let dependencies = unique(values.iter().flat_map(|value| dependency_names(value)).collect());
    json!({"root": root, "name": name, "dependencies": dependencies,
        "namedInputs": declared.map_or_else(|| json!({}), |value| value["namedInputs"].clone()),
        "targets": declared.map_or_else(|| json!({}), |value| value["targets"].clone())})
}

/// 🎯️ The target names of a project: the declared targets and the native leaves of a concrete Cargo package.
pub fn target_names(node: &Value, config: &RootConfig) -> Vec<String> {
    let mut names: BTreeSet<String> = node["targets"].as_object().into_iter().flat_map(|targets| targets.keys().cloned()).collect();
    if config.get("Cargo.toml").is_some_and(|read| read.manifest["name"].is_string()) { names.extend(POLICY.cargo_targets.iter().cloned()); }
    names.into_iter().collect()
}

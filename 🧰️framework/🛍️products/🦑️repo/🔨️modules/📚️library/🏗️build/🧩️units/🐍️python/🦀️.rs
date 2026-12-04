//! 🐍️ Builds Python compilation units and condenses cycles in their import graph.

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::{graph::components, unavailable, CANCELLED, POLICY};

#[path = "🔤️tokens/🦀️.rs"]
pub mod tokens;

#[path = "🔤️imports/🦀️.rs"]
mod imports;
pub use imports::{header_body,parse_import,Import};

struct Module<'a> {
    file: &'a str,
    name: String,
    id: String,
    package: bool,
}

fn importable(name: &str) -> Result<bool, i32> {
    if name.is_empty() || name.split('.').any(|part| {
        part.is_empty() || part.bytes().next().is_some_and(|byte| byte.is_ascii_digit()) ||
            part.chars().any(|c| (c.is_ascii() && !(c.is_ascii_alphanumeric() || c == '_')) || matches!(c, '\u{1f300}'..='\u{1faff}'))
    }) { return Ok(false); }
    if !name.is_ascii() { return Err(unavailable()); }
    Ok(true)
}

fn targets(import: &imports::Import, module: &Module<'_>) -> Vec<String> {
    if import.level == 0 && import.module.is_empty() { return import.names.clone(); }
    let mut base = if import.level == 0 {
        Vec::new()
    } else {
        let mut path: Vec<&str> = module.name.split('.').filter(|part| !part.is_empty()).collect();
        if !module.package { path.pop(); }
        if import.level - 1 > path.len() { return Vec::new(); }
        path.truncate(path.len() - (import.level - 1));
        path
    };
    if !import.module.is_empty() { base.push(&import.module); }
    let base = base.join(".");
    let mut names = Vec::new();
    if !base.is_empty() { names.push(base.clone()); }
    names.extend(import.names.iter().filter(|name| *name != "*").map(|name| {
        if base.is_empty() { name.clone() } else { format!("{base}.{name}") }
    }));
    names
}

pub(super) fn plan(mut paths: Vec<String>, mut read: impl FnMut(&str) -> Result<String, i32>,
    toolchain: &str, cancelled: &dyn Fn() -> bool) -> Result<(Value, Value, usize), i32> {
    paths.sort_unstable();
    let policy = &POLICY["python"];
    let skip = policy["skipDirectories"].as_array().unwrap();
    let stdlib = policy["stdlib"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<HashSet<_>>();
    let files = paths.iter().map(String::as_str).collect::<HashSet<_>>();
    let mut claimed = HashSet::new();
    let mut modules = Vec::new();
    for path in &paths {
        if cancelled() { return Err(CANCELLED); }
        let Some(stem) = path.strip_suffix(".py") else { continue };
        if path.split('/').any(|part| skip.iter().any(|skip| skip == part)) { continue; }
        let package = stem == "__init__" || stem.ends_with("/__init__");
        let name = if package { stem.strip_suffix("__init__").unwrap().trim_end_matches('/') } else { stem }.replace('/', ".");
        let (name, id) = if importable(&name)? && claimed.insert(name.clone()) {
            let id = format!("python:{name}");
            (name, id)
        } else {
            (String::new(), format!("python:file:{path}"))
        };
        modules.push(Module { file: path, name, id, package });
    }
    let names = modules.iter().enumerate().filter(|(_, row)| !row.name.is_empty()).map(|(index, row)| (row.name.as_str(), index)).collect::<HashMap<_, _>>();
    let tops = names.keys().map(|name| name.split('.').next().unwrap()).collect::<HashSet<_>>();
    let mut edges = vec![BTreeSet::new(); modules.len()];
    let mut external = vec![BTreeSet::new(); modules.len()];
    for (index, module) in modules.iter().enumerate() {
        for import in imports::scan(&read(module.file)?, cancelled)? {
            for target in targets(&import, module) {
                if cancelled() { return Err(CANCELLED); }
                if let Some(&to) = names.get(target.as_str()) {
                    if to != index { edges[index].insert(to); }
                } else {
                    let top = target.split('.').next().unwrap();
                    if import.level == 0 && !top.is_empty() && !tops.contains(top) && !stdlib.contains(top) {
                        external[index].insert(format!("python-import:{top}@unpinned"));
                    }
                }
            }
        }
    }
    let mut groups = components(&edges, cancelled)?;
    for group in &mut groups { group.sort_unstable_by_key(|&index| &modules[index].id); }
    groups.sort_unstable_by_key(|group| &modules[group[0]].id);
    let ids = groups.iter().map(|group| {
        let first = &modules[group[0]].id;
        if group.len() == 1 { first.clone() } else { format!("python:cycle:{}", &first["python:".len()..]) }
    }).collect::<Vec<_>>();
    let mut membership = vec![0; modules.len()];
    for (index, group) in groups.iter().enumerate() { for &unit in group { membership[unit] = index; } }
    let mut graph = Vec::new();
    let mut dependencies = Vec::new();
    let mut edge_count = 0;
    for (index, group) in groups.iter().enumerate() {
        if cancelled() { return Err(CANCELLED); }
        let mut sources = BTreeSet::new();
        let mut deps = BTreeSet::new();
        let mut externals = BTreeSet::new();
        let mut action_modules = BTreeMap::new();
        for &unit in group {
            let module = &modules[unit];
            sources.insert(module.file.to_owned());
            let stub = format!("{}i", module.file);
            if files.contains(stub.as_str()) { sources.insert(stub); }
            deps.extend(edges[unit].iter().map(|&to| membership[to]).filter(|to| *to != index));
            externals.extend(external[unit].iter());
            if !module.name.is_empty() { action_modules.insert(module.file, json!({"name":module.name,"package":module.package})); }
        }
        let mut dep_ids = deps.iter().map(|&target| ids[target].as_str()).collect::<Vec<_>>();
        dep_ids.sort_unstable();
        edge_count += deps.len();
        dependencies.push(deps);
        let mut argv = vec!["python3", "-m", "py_compile"];
        argv.extend(sources.iter().filter(|path| path.ends_with(".py")).map(String::as_str));
        let label = if group.len() == 1 { modules[group[0]].file.to_owned() } else { format!("import cycle of {} modules", group.len()) };
        graph.push(json!({
            "id":ids[index], "language":"python", "kind":"library", "label":label,
            "sources":sources, "inputs":[], "dependencies":dep_ids.iter().map(|target|json!({"unit":target,"use":"interface"})).collect::<Vec<_>>(),
            "externals":externals, "interface":{"kind":"python-api"}, "outputs":["pyc"],
            "toolchain":{"id":toolchain,"parts":[format!("unannotatedReturns={}",policy["unannotatedReturns"].as_str().unwrap())]},
            "action":{"argv":argv,"env":{"PYTHONPYCACHEPREFIX":"{out}/pyc","SOURCE_DATE_EPOCH":"0","SEMIO_PYTHON_MODULES":serde_json::to_string(&action_modules).map_err(|_|2)?}}
        }));
    }
    Ok((json!({"version":1,"units":graph}), json!(dependencies), edge_count))
}

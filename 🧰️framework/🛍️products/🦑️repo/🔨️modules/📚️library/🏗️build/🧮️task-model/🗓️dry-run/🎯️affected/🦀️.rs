//! 🎯️ Computes the build projects touched by an owned set of changed files.

use super::{Error, Result};
use semio_framework_repo_workspace::Pattern;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};

const WORKSPACE: &str = "{workspaceRoot}/";

fn workspace_glob(pattern: &str, files: &[&str], cancelled: &dyn Fn() -> bool) -> Result<bool> {
    if pattern.as_bytes().windows(2).any(|pair| matches!(pair, b"?(" | b"*(" | b"+(" | b"@(" | b"!(")) {
        return Ok(!files.is_empty());
    }
    let body = pattern.trim_start_matches('!');
    let negated = (pattern.len() - body.len()) % 2 != 0;
    if body.contains('\\') || body.contains("//") || body.starts_with('/')
        || body.split('/').any(|segment| segment != "**" && segment.contains("**")) {
        return Err(Error::Unsupported);
    }
    let mut tail = body;
    while let Some(open) = tail.find('[') {
        let (prefix, class) = tail.split_at(open);
        if prefix.contains(']') { return Err(Error::Unsupported); }
        let (class, rest) = class[1..].split_once(']').ok_or(Error::Unsupported)?;
        let items = class.strip_prefix(['!', '^']).unwrap_or(class);
        if items.is_empty() || items.contains(['[', '{', '}', '/']) { return Err(Error::Unsupported); }
        tail = rest;
    }
    if tail.contains(']') { return Err(Error::Unsupported); }
    let mut group = None;
    let mut alternatives = 1usize;
    for symbol in body.bytes() {
        match (symbol, &mut group) {
            (b'{', None) => group = Some(1usize),
            (b',', Some(count)) => *count += 1,
            (b'}', Some(count)) if *count > 1 => {
                alternatives = alternatives.saturating_mul(*count);
                group = None;
            }
            (b'{' | b'}', _) => return Err(Error::Unsupported),
            _ => {}
        }
    }
    if group.is_some() || alternatives > 1024 { return Err(Error::Unsupported); }
    let normalized = body.contains("[!").then(|| body.replace("[!", "[^"));
    let glob = Pattern::compile(normalized.as_deref().unwrap_or(body)).map_err(|_| Error::Unsupported)?;
    let literals = glob.required_literals();
    for file in files {
        if cancelled() { return Err(Error::Cancelled); }
        if file.starts_with('/') || file.contains("//") || file.contains('\\') { return Err(Error::Unsupported); }
        let matches = literals.as_ref().is_none_or(|needles| needles.iter().any(|needle| file.contains(needle))) && glob.matches(file);
        if matches != negated { return Ok(true); }
    }
    Ok(false)
}

fn shared_input_matches<'a>(graph: &'a Value, project: &'a Value, files: &[&str], matches: &mut HashMap<&'a str, bool>,
    cancelled: &dyn Fn() -> bool) -> Result<bool> {
    let targets = project["targets"].as_object().ok_or(Error::Unsupported)?;
    let mut pending = Vec::new();
    for target in targets.values() {
        if let Some(inputs) = target.get("inputs") { pending.extend(inputs.as_array().ok_or(Error::Unsupported)?); }
    }
    let mut seen = HashSet::new();
    let mut patterns = BTreeSet::new();
    while let Some(input) = pending.pop() {
        if cancelled() { return Err(Error::Cancelled); }
        if let Some(name) = input.as_str() {
            if let Some(group) = project["namedInputs"].get(name).or_else(|| graph["namedInputs"].get(name)) {
                if seen.insert(name) { pending.extend(group.as_array().ok_or(Error::Unsupported)?); }
                continue;
            }
        }
        let pattern = input.as_str().or_else(|| input["fileset"].as_str()).and_then(|input| input.strip_prefix(WORKSPACE));
        if let Some(pattern) = pattern { patterns.insert(pattern); }
    }
    for pattern in patterns {
        if cancelled() { return Err(Error::Cancelled); }
        let hit = match matches.get(pattern) {
            Some(hit) => *hit,
            None => {
                let hit = workspace_glob(pattern, files, cancelled)?;
                matches.insert(pattern, hit);
                hit
            }
        };
        if hit { return Ok(true); }
    }
    Ok(false)
}

fn owner<'a>(roots: &HashMap<&str, &'a str>, file: &str) -> Option<&'a str> {
    let nearest = file.rmatch_indices('/').find_map(|(offset, _)| {
        roots.get(&file[..offset]).map(|name| (offset, *name))
    });
    match (nearest, roots.get(".")) {
        (Some((offset, name)), Some(root)) if file[..offset].encode_utf16().count() <= 1 => {
            if offset == 0 || root.encode_utf16().cmp(name.encode_utf16()).is_lt() { Some(*root) } else { Some(name) }
        }
        (Some((_, name)), _) => Some(name),
        (None, root) => root.copied(),
    }
}

/// 🧲️ Selects path owners and their transitive dependents from the admitted graph.
pub(super) fn projects<'a>(graph: &'a Value, files: &[&str], cancelled: &dyn Fn() -> bool) -> Result<HashSet<&'a str>> {
    if cancelled() { return Err(Error::Cancelled); }
    let projects = graph["projects"].as_object().ok_or(Error::Unsupported)?;
    if files.is_empty() { return Ok(HashSet::new()); }
    if files.contains(&"nx.json") {
        return projects.keys().map(|name| if cancelled() { Err(Error::Cancelled) } else { Ok(name.as_str()) }).collect();
    }
    let mut roots = HashMap::<&str, &str>::with_capacity(projects.len());
    for (name, project) in projects {
        if cancelled() { return Err(Error::Cancelled); }
        let root = project["root"].as_str().ok_or(Error::Unsupported)?;
        let name = name.as_str();
        let best = roots.entry(root).or_insert(name);
        if name.encode_utf16().cmp(best.encode_utf16()).is_lt() { *best = name; }
    }
    let mut touched = HashSet::new();
    for file in files {
        if cancelled() { return Err(Error::Cancelled); }
        if let Some(name) = owner(&roots, file) { touched.insert(name); }
    }
    let mut matches = HashMap::new();
    for (name, project) in projects {
        if cancelled() { return Err(Error::Cancelled); }
        if !touched.contains(name.as_str()) && shared_input_matches(graph, project, files, &mut matches, cancelled)? { touched.insert(name); }
    }
    if touched.is_empty() { return Ok(touched); }
    let mut dependents: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in graph["dependencies"].as_array().ok_or(Error::Unsupported)? {
        if cancelled() { return Err(Error::Cancelled); }
        let source = edge["source"].as_str().ok_or(Error::Unsupported)?;
        let target = edge["target"].as_str().ok_or(Error::Unsupported)?;
        if projects.contains_key(source) { dependents.entry(target).or_default().push(source); }
    }
    let mut pending: Vec<_> = touched.iter().copied().collect();
    while let Some(name) = pending.pop() {
        if cancelled() { return Err(Error::Cancelled); }
        for dependent in dependents.get(name).into_iter().flatten() {
            if cancelled() { return Err(Error::Cancelled); }
            if touched.insert(*dependent) { pending.push(dependent); }
        }
    }
    Ok(touched)
}

#[cfg(test)]
#[test]
fn shared_owner_ties_and_selection_work_bound() {
    use std::cell::Cell;
    let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    for row in fixture["globPatterns"].as_array().unwrap() {
        let actual = workspace_glob(row["pattern"].as_str().unwrap(), &[row["path"].as_str().unwrap()], &|| false).unwrap();
        assert_eq!(actual, row["matched"].as_bool().unwrap(), "{row}");
    }
    let ties = &fixture["ownerTies"];
    let graph = serde_json::json!({"projects":ties["projects"],"dependencies":[]});
    for row in ties["rows"].as_array().unwrap() {
        let actual = projects(&graph, &[row["path"].as_str().unwrap()], &|| false).unwrap();
        let actual: BTreeSet<_> = actual.into_iter().collect();
        assert_eq!(serde_json::to_value(actual).unwrap(), row["projects"]);
    }

    let large = &fixture["large"];
    let count = large["projects"].as_u64().unwrap() as usize;
    let mut graph = serde_json::json!({"projects":{},"dependencies":[],"namedInputs":{"shared":[large["workspaceInput"]]}});
    let mut files = vec![large["trigger"].as_str().unwrap().to_owned()];
    files.extend((0..large["unownedFiles"].as_u64().unwrap()).map(|index| format!("outside/{index}.txt")));
    for index in 0..count {
        graph["projects"][index.to_string()] = serde_json::json!({"root":format!("owned/{index}"),"targets":{"test":{"inputs":["shared"]}}});
        if index + 1 < count {
            graph["dependencies"].as_array_mut().unwrap().push(serde_json::json!({"source":index.to_string(),"target":(index+1).to_string()}));
        }
    }
    let file_names: Vec<_> = files.iter().map(String::as_str).collect();
    let checks = Cell::new(0);
    let actual = projects(&graph, &file_names, &|| { checks.set(checks.get() + 1); checks.get() > large["maximumChecks"].as_u64().unwrap() }).unwrap();
    assert_eq!(actual.len(), count);
    eprintln!("{} projects, {} files, {} selection and cancellation checks", actual.len(), file_names.len(), checks.get());
    assert!(matches!(projects(&graph, &file_names, &|| true), Err(Error::Cancelled)));
}

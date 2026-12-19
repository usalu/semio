//! 🤝 Classifies a checkout's contract schema against the contract an installed binary embeds: only behavioural facts make it incompatible, never message text, descriptions or additive optional fields.
//! @see ../🧬️schema/🤝️compatibility.json
//! Included by path into every crate that classifies a pinned contract (the CLI admission, the launcher's namespace declarations), so one policy and one algorithm decide.

use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::LazyLock;

const POLICY_TEXT: &str = include_str!("../🧬️schema/🤝️compatibility.json");
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(POLICY_TEXT).expect("compatibility policy"));

/// 📜 The shipped compatibility policy.
#[allow(dead_code)]
pub(super) fn policy() -> &'static Value { &POLICY }

struct Facts { facts: BTreeSet<String>, optional: BTreeSet<String>, required: BTreeSet<String> }

fn listed(policy: &Value, key: &str) -> BTreeSet<String> {
    policy[key].as_array().map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

fn pointer(segment: &str) -> String { segment.replace('~', "~0").replace('/', "~1") }

fn walk(policy: &Value, value: &Value, path: &str, opaque: bool, names: bool, out: &mut Facts) {
    match value {
        Value::Object(map) => {
            out.facts.insert(format!("{path}#object"));
            if !opaque && !names {
                if let Some(properties) = map.get("properties").and_then(Value::as_object) {
                    let required: BTreeSet<&str> = map.get("required").and_then(Value::as_array).map(|rows| rows.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
                    for name in properties.keys().filter(|name| !required.contains(name.as_str())) { out.optional.insert(format!("{path}/properties/{}", pointer(name))); }
                    for name in properties.keys().filter(|name| required.contains(name.as_str())) { out.required.insert(format!("{path}/properties/{}", pointer(name))); }
                }
            }
            let ignored = listed(policy, "ignoredKeywords");
            let definitions = listed(policy, "ignoredDefinitions");
            let opaques = listed(policy, "opaqueKeywords");
            for (key, child) in map {
                if !opaque && !names && ignored.contains(key) { continue; }
                if names && path.ends_with("/definitions") && definitions.contains(key) { continue; }
                let as_names = !opaque && !names && matches!(key.as_str(), "properties" | "definitions");
                walk(policy, child, &format!("{path}/{}", pointer(key)), opaque || (!names && opaques.contains(key)), as_names, out);
            }
        }
        Value::Array(rows) => {
            out.facts.insert(format!("{path}#array"));
            for (index, row) in rows.iter().enumerate() {
                if row.is_object() || row.is_array() { walk(policy, row, &format!("{path}/{index}"), opaque, false, out); } else { out.facts.insert(format!("{path}[{row}]")); }
            }
        }
        scalar => { out.facts.insert(format!("{path}={scalar}")); }
    }
}

fn facts(policy: &Value, contract: &Value) -> Facts {
    let mut out = Facts { facts: BTreeSet::new(), optional: BTreeSet::new(), required: BTreeSet::new() };
    walk(policy, contract, "", false, false, &mut out);
    out
}

fn delimited(fact: &str, root: &str) -> bool { fact.strip_prefix(root).is_some_and(|rest| rest.starts_with(['/', '=', '[', '#'])) }

/// ⚖ Whether a binary embedding `embedded` keeps working against `live`: nothing it knows disappeared or changed, and what appeared is only optional properties it did not have, or (below the pointers `additiveRequiredUnder` lists: documents the binary only reads) properties that are newly required.
pub(super) fn compatible_with(policy: &Value, embedded: &Value, live: &Value) -> bool {
    let (known, now) = (facts(policy, embedded), facts(policy, live));
    if !known.facts.is_subset(&now.facts) { return false; }
    let additive = policy["additiveOptionalProperties"].as_bool().unwrap_or(false);
    let reads_only = listed(policy, "additiveRequiredUnder");
    let new_property = |root: &str| !known.facts.contains(&format!("{root}#object"));
    let new_required_array = |fact: &str| fact.rsplit_once("/required[").is_some_and(|(parent, rest)| {
        let name = rest.strip_suffix(']').and_then(|name| serde_json::from_str::<String>(name).ok());
        name.is_some_and(|name| { let root = format!("{parent}/properties/{}", pointer(&name)); now.required.contains(&root) && new_property(&root) })
    });
    now.facts.difference(&known.facts).all(|fact| additive && (
        now.optional.iter().any(|root| delimited(fact, root) && !known.facts.iter().any(|old| delimited(old, root)))
        || reads_only.iter().any(|under| delimited(fact, under) && (new_required_array(fact) || now.required.iter().any(|root| delimited(fact, root) && new_property(root))))
    ))
}

fn repeats_a_key(text: &str) -> bool {
    let bytes = text.as_bytes();
    let (mut at, mut objects, mut expecting): (usize, Vec<Option<BTreeSet<String>>>, bool) = (0, Vec::new(), false);
    while at < bytes.len() {
        match bytes[at] {
            b'"' => {
                let start = at;
                at += 1;
                while at < bytes.len() && bytes[at] != b'"' { at += if bytes[at] == b'\\' { 2 } else { 1 }; }
                if let (true, Some(Some(keys))) = (expecting, objects.last_mut()) {
                    let Ok(key) = serde_json::from_str::<String>(text.get(start..=at.min(bytes.len() - 1)).unwrap_or("")) else { return false };
                    if !keys.insert(key) { return true; }
                }
                expecting = false;
            }
            b'{' => { objects.push(Some(BTreeSet::new())); expecting = true; }
            b'[' => { objects.push(None); expecting = false; }
            b'}' | b']' => { objects.pop(); expecting = false; }
            b',' => expecting = matches!(objects.last(), Some(Some(_))),
            _ => {}
        }
        at += 1;
    }
    false
}

/// 📖 Parses a JSON document, refusing a repeated key in any object (the ambiguity the validator of the namespace also refuses).
pub(super) fn parse(text: &str) -> Option<Value> { if repeats_a_key(text) { None } else { serde_json::from_str(text).ok() } }

/// 🔭 The pinned parts of a document: the subtrees at `paths` (each a list of object keys) nested at their keys, `None` when one is missing.
#[allow(dead_code)]
pub(super) fn project(document: &Value, paths: &[Vec<String>]) -> Option<Value> {
    let mut out = Value::Object(Default::default());
    for path in paths {
        let mut source = document;
        let mut target = &mut out;
        for (depth, key) in path.iter().enumerate() {
            source = source.get(key)?;
            target = target.as_object_mut()?.entry(key.clone()).or_insert_with(|| if depth + 1 == path.len() { source.clone() } else { Value::Object(Default::default()) });
        }
    }
    Some(out)
}

/// 🧾 Applies one edit step of the vectors (`set`, `remove` at a JSON pointer, `push` onto the array at it).
#[cfg(test)]
pub(super) fn edit(document: &mut Value, step: &Value) {
    let at = step["at"].as_str().unwrap();
    if step["op"] == "push" { document.pointer_mut(at).unwrap().as_array_mut().unwrap().push(step["value"].clone()); return; }
    let (parent, key) = at.rsplit_once('/').unwrap();
    match (step["op"].as_str().unwrap(), document.pointer_mut(parent).unwrap()) {
        ("remove", Value::Object(map)) => { map.remove(key).unwrap(); }
        ("remove", Value::Array(rows)) => { rows.remove(key.parse::<usize>().unwrap()); }
        ("set", Value::Object(map)) => { map.insert(key.to_owned(), step["value"].clone()); }
        ("set", Value::Array(rows)) => { rows[key.parse::<usize>().unwrap()] = step["value"].clone(); }
        (other, _) => panic!("{other}"),
    }
}

/// ⚖ The verdict on two contract texts under the shipped policy: byte equality is compatible, a text that is not JSON (or repeats a key) never is.
#[allow(dead_code)]
pub(super) fn compatible(embedded: &str, live: &[u8]) -> bool {
    if embedded.as_bytes() == live { return true; }
    match (parse(embedded), std::str::from_utf8(live).ok().and_then(parse)) {
        (Some(known), Some(now)) => compatible_with(&POLICY, &known, &now),
        _ => false,
    }
}

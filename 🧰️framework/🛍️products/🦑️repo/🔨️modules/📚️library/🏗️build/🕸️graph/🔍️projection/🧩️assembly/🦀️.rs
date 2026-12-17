//! 🧩️ Reconstructs one graph from its retained generation and expanded owner records.

#[path="project_frame.rs"]
pub(crate) mod project_frame;
#[path="task_inputs.rs"]
pub(crate) mod task_inputs;
#[path="task_plan.rs"]
pub(crate) mod task_plan;

use super::{JsonProjectionWriter, RenderError, sealed};
use semio_framework_schema_validator::{JsonValue, OwnedJsonSchemaValidator};
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};
use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, Write};
use std::sync::LazyLock;

static SCHEMA: &str = include_str!("🔣️.json");
pub(crate) static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).unwrap());
static GRAPH: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🧬️schema/🔣️.json")).unwrap());
static PROJECT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema = GRAPH["properties"]["projects"]["additionalProperties"].clone();
    schema["$defs"] = GRAPH["$defs"].clone();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("portable graph project schema")
});
static TAIL: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema = GRAPH.clone();
    schema["required"] = json!(["dependencies", "namedInputs", "externalNodes", "unavailable"]);
    schema["properties"]["kind"] = json!({"const":"end"});
    schema["properties"]["nativeClosures"] = json!({"type":"object","additionalProperties":{"type":"object","additionalProperties":false,"properties":{"direct":{"type":"array","items":{"type":"string"}},"tests":{"type":"array","items":{"type":"string"}}}}});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("portable graph assembly tail schema")
});

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Begin {
    kind: String,
    generation: u64,
    identity: String,
    sha256: String,
    registry: String,
    document: String,
    #[serde(default, deserialize_with = "present_scope")]
    scope: Option<ProjectScope>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectScope {
    project: String,
    owners: Vec<String>,
}

fn present_scope<'de, D: serde::Deserializer<'de>>(source: D) -> Result<Option<ProjectScope>, D::Error> {
    ProjectScope::deserialize(source).map(Some)
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    kind: String,
    name: String,
    fragment: String,
    project: Box<RawValue>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct End<'a> {
    kind: String,
    #[serde(borrow)]
    dependencies: &'a RawValue,
    named_inputs: &'a RawValue,
    external_nodes: &'a RawValue,
    unavailable: &'a RawValue,
    #[serde(default)]
    native_closures: Option<&'a RawValue>,
}

/// 🔓️ The owners a native dependency input names: reached from `owner` through the closure table (the test row at the root when `tests`), without the owner, in code unit order.
fn closure_owners(table: &Value, owner: &str, tests: bool) -> Vec<String> {
    let row = |name: &str, key: &str| table[name][key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
    let mut seen = HashSet::from([owner.to_owned()]);
    let mut pending = row(owner, if tests { "tests" } else { "direct" });
    while let Some(next) = pending.pop() {
        if !seen.insert(next.clone()) { continue; }
        pending.extend(row(&next, "direct"));
    }
    seen.remove(owner);
    let mut owners: Vec<String> = seen.into_iter().collect();
    owners.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    owners
}

/// 🪢️ The project text with every compact `{closureOf, tests}` project list of its target inputs expanded; `None` when it holds none.
fn expand_closures(text: &str, table: Option<&Value>) -> Result<Option<String>, i32> {
    if !text.contains("\"closureOf\"") { return Ok(None); }
    let table = table.ok_or(2)?;
    let mut project: Value = serde_json::from_str(text).map_err(|_| 2)?;
    for target in project["targets"].as_object_mut().ok_or(2)?.values_mut() {
        for input in target["inputs"].as_array_mut().into_iter().flatten() {
            let Some(reference) = input.get("projects").and_then(Value::as_object) else { continue; };
            let owner = reference.get("closureOf").and_then(Value::as_str).ok_or(2)?;
            let expanded = closure_owners(table, owner, reference.get("tests") == Some(&json!(true)));
            input["projects"] = json!(expanded);
        }
    }
    serde_json::to_string(&project).map(Some).map_err(|_| 2)
}

fn record<'a, T: serde::Deserialize<'a>>(source: &'a str) -> Result<T, i32> {
    if !source.trim_ascii_start().starts_with('{') { return Err(2); }
    serde_json::from_str(source).map_err(|_| 2)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tail {
    #[serde(default)]
    native_closures: Option<Box<RawValue>>,
}

fn closure_table(tail: &[u8]) -> Result<Option<Value>, i32> {
    if tail.is_empty() { return Ok(None); }
    let tail: Tail = record(std::str::from_utf8(tail).map_err(|_| 2)?)?;
    tail.native_closures.map(|table| serde_json::from_str(table.get()).map_err(|_| 2)).transpose()
}

pub(super) fn digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn portable(project: &JsonValue, cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    let mut pending = vec![project];
    while let Some(value) = pending.pop() {
        if cancelled() { return Err(130); }
        match value {
            JsonValue::Array(values) => pending.extend(values),
            JsonValue::Object(object) => {
                if object.len() == 1 && object.get("env").and_then(JsonValue::as_str).is_some_and(|name| {
                    ["SEMIO_SOURCE_CLOSURE_", "SEMIO_CARGO_LOCK_"].iter().any(|prefix| name.strip_prefix(prefix).is_some_and(digest))
                }) { return Err(2); }
                pending.extend(object.iter().map(|(_, value)| value));
            }
            _ => {}
        }
    }
    Ok(())
}

fn line(source: &mut impl BufRead, text: &mut String, remaining: &mut usize, cancelled: &dyn Fn() -> bool) -> Result<bool, i32> {
    let maximum = CONTRACT["definitions"]["Policy"]["const"]["maximumLineBytes"].as_u64().unwrap() as usize;
    let mut buffer = Vec::new();
    loop {
        if cancelled() { return Err(130); }
        let block = source.fill_buf().map_err(|_| if cancelled() { 130 } else { 2 })?;
        if block.is_empty() {
            if buffer.is_empty() { return Ok(false); }
            return Err(2);
        }
        let end = block.iter().position(|byte| *byte == b'\n');
        let count = end.map_or(block.len(), |index| index + 1);
        *remaining = remaining.checked_sub(count).ok_or(75)?;
        if buffer.len().saturating_add(count) > maximum { return Err(75); }
        buffer.extend_from_slice(&block[..count]);
        source.consume(count);
        if end.is_some() {
            buffer.pop();
            *text = String::from_utf8(buffer).map_err(|_| 2)?;
            return Ok(true);
        }
    }
}

fn index(name: &str) -> u32 {
    name.parse::<u32>().ok().filter(|value| value.to_string() == name).unwrap_or(u32::MAX)
}

pub(crate) fn reconstruct(mut source: impl BufRead, output: impl Write, scoped: bool, cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    let mut remaining = CONTRACT["definitions"]["Policy"]["const"]["maximumStreamBytes"].as_u64().unwrap() as usize;
    let next = |source: &mut _, text: &mut _, remaining: &mut _| line(source, text, remaining, cancelled);
    let mut text = String::new();
    if !next(&mut source, &mut text, &mut remaining)? { return Err(2); }
    let begin: Begin = record(&text)?;
    let registry = begin.registry;
    if begin.kind != "begin" || begin.scope.is_some() != scoped || !digest(&registry) { return Err(2); }
    let manifest = sealed::verify(&begin.document, &begin.sha256, &begin.identity, begin.generation, cancelled)?;
    reconstruct_rows(source, output, &manifest, &registry, begin.scope.as_ref(), remaining, sealed::Origin::Unsealed, cancelled)
}

/// 🧾️ Projects rows under a generation manifest already owned by the physical Store reader.
pub(crate) fn reconstruct_current(source: impl BufRead, output: impl Write, manifest: &JsonValue,
    registry: &str, maximum_bytes: usize, cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    if !digest(registry) { return Err(2); }
    reconstruct_rows(source, output, manifest, registry, None, maximum_bytes, sealed::Origin::Sealed, cancelled)
}

fn reconstruct_rows(mut source: impl BufRead, mut output: impl Write, manifest: &JsonValue, registry: &str,
    scope: Option<&ProjectScope>, mut remaining: usize, origin: sealed::Origin, cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    let next = |source: &mut _, text: &mut _, remaining: &mut _| line(source, text, remaining, cancelled);
    let mut text = String::new();
    let owners = manifest["owners"].as_object().ok_or(2)?;
    let mut scoped_names = HashSet::new();
    let mut scoped_roots = HashSet::new();
    if let Some(scope) = scope {
        for name in &scope.owners {
            if cancelled() { return Err(130); }
            if name.is_empty() || !scoped_names.insert(name.as_str()) { return Err(2); }
            scoped_roots.insert(owners.get(name.as_str()).and_then(|owner| owner["root"].as_str()).ok_or(2)?);
        }
        if !scoped_names.contains(scope.project.as_str()) || !owners.get(scope.project.as_str()).is_some_and(|owner| owner["kind"] == "project") { return Err(2); }
    }
    let expected = owners.iter().filter(|(name, row)| {
        row["kind"] == "project" && (scope.is_none() || scoped_names.contains(*name))
    });
    let mut expected = expected.collect::<BTreeMap<_, _>>();
    let mut roots = HashSet::new();
    let mut names = HashSet::new();
    let mut members = Vec::with_capacity(if scope.is_some() { 1 } else { expected.len() });
    for _ in 0..expected.len() {
        if !next(&mut source, &mut text, &mut remaining)? { return Err(2); }
        let member: Member = record(&text)?;
        if member.kind != "member" { return Err(2); }
        let name = member.name;
        let owner = expected.remove(name.as_str()).ok_or(2)?;
        let project = sealed::checked_document(&PROJECT, member.project.get(), origin, cancelled)?;
        portable(&project, cancelled)?;
        let root = project["root"].as_str().ok_or(2)?;
        if owner["fragment"].as_str() != Some(member.fragment.as_str()) || owner["root"] != root || project["name"].as_str() != Some(name.as_str()) || !roots.insert(root.to_owned()) {
            return Err(2);
        }
        let targets = project["targets"].as_object().ok_or(2)?;
        let sealed_targets = owner["targets"].as_array().ok_or(2)?;
        let mut target_names: HashSet<_> = targets.iter().map(|(name, _)| name).collect();
        if targets.len() != sealed_targets.len() || !sealed_targets.iter().all(|target| target.as_str().is_some_and(|target| target_names.remove(target))) {
            return Err(2);
        }
        names.insert(name.clone());
        if scope.is_none_or(|scope| scope.project == name) { members.push((name, member.project)); }
    }
    if !next(&mut source, &mut text, &mut remaining)? { return Err(2); }
    let end: End = record(&text)?;
    if end.kind != "end" { return Err(2); }
    let tail = sealed::checked_document(&TAIL, &text, origin, cancelled)?;
    if next(&mut source, &mut String::new(), &mut remaining)? { return Err(2); }
    let closures: Option<Value> = match end.native_closures { Some(table) => Some(serde_json::from_str(table.get()).map_err(|_| 2)?), None => None };
    let external = tail["externalNodes"].as_object().ok_or(2)?;
    let external_names: HashSet<_> = external.iter().map(|(name, _)| name).collect();
    for edge in tail["dependencies"].as_array().ok_or(2)? {
        if cancelled() { return Err(130); }
        for field in ["source", "target"] {
            let name = edge[field].as_str().ok_or(2)?;
            if !names.contains(name) && !external_names.contains(name) { return Err(2); }
        }
    }
    if let Some(notices) = manifest.get("catalogueUnavailable") {
        let expected = notices.as_array().ok_or(2)?.iter().filter(|row| {
            let root = row["root"].as_str().unwrap_or_default();
            scope.is_none() || scoped_roots.contains(root) || root.match_indices('/').any(|(index, _)| scoped_roots.contains(&root[..index]))
        });
        let actual = tail["unavailable"].as_array().ok_or(2)?;
        let mut matched = 0;
        for row in expected {
            if cancelled() { return Err(130); }
            if !actual.get(matched).is_some_and(|got| semio_framework_schema_validator::json_values_equal(row, got)) { return Err(2); }
            matched += 1;
        }
        if matched != actual.len() { return Err(2); }
    }
    if scope.is_some() {
        let [(_, project)] = members.as_slice() else { return Err(2); };
        let mut writer = JsonProjectionWriter::new(&mut output, 1024, usize::MAX);
        let text = expand_closures(project.get(), closures.as_ref())?;
        writer.feed(text.as_deref().unwrap_or(project.get()).as_bytes(), cancelled).map_err(render_status)?;
        writer.finish(cancelled).map_err(render_status)?;
        return output.write_all(b"\n").and_then(|_| output.flush()).map_err(|_| 1);
    }
    members.sort_by_cached_key(|(name, _)| index(name));
    let admission = format!(r#"{{"selection":{{"kind":"all"}},"registry":"{}","closure":{}}}"#, registry, manifest["membership"]);
    let mut writer = JsonProjectionWriter::new(&mut output, 1024, usize::MAX);
    let mut write = |bytes: &str| writer.feed(bytes.as_bytes(), cancelled).map_err(render_status);
    write(r#"{"version":1,"projects":{"#)?;
    for (position, (name, project)) in members.into_iter().enumerate() {
        if position != 0 { write(",")?; }
        write(&serde_json::to_string(&name).map_err(|_| 2)?)?;
        write(":")?;
        match expand_closures(project.get(), closures.as_ref())? { Some(text) => write(&text)?, None => write(project.get())? }
    }
    write(r#"},"dependencies":"#)?;
    write(end.dependencies.get())?;
    write(r#","namedInputs":"#)?;
    write(end.named_inputs.get())?;
    write(r#","externalNodes":"#)?;
    write(end.external_nodes.get())?;
    if end.unavailable.get() != "[]" {
        write(r#","unavailable":"#)?;
        write(end.unavailable.get())?;
    }
    write(r#","admission":"#)?;
    write(&admission)?;
    write("}")?;
    writer.finish(cancelled).map_err(render_status)?;
    output.write_all(b"\n").and_then(|_| output.flush()).map_err(|_| 1)
}

fn render_status(error: RenderError) -> i32 {
    match error {
        RenderError::Cancelled => 130,
        RenderError::Limit => 75,
        RenderError::Invalid => 2,
        RenderError::Output => 1,
    }
}

#[cfg(test)]
mod closure_tests {
    use super::*;

    #[test]
    fn compact_native_closures_expand_to_the_sorted_transitive_owner_list() {
        let table = json!({"a": {"direct": ["b", "c"], "tests": ["b", "c", "t"]}, "b": {"direct": ["d"]}, "c": {"direct": ["d"]}, "d": {"direct": []}});
        let project = json!({"targets": {"build": {"inputs": ["x", {"input": "nativeSources", "projects": {"closureOf": "a", "tests": false}}]}, "test": {"inputs": [{"input": "nativeTestSources", "projects": {"closureOf": "a", "tests": true}}]}}});
        let expanded: Value = serde_json::from_str(&expand_closures(&project.to_string(), Some(&table)).unwrap().unwrap()).unwrap();
        assert_eq!(expanded["targets"]["build"]["inputs"][1]["projects"], json!(["b", "c", "d"]));
        assert_eq!(expanded["targets"]["test"]["inputs"][0]["projects"], json!(["b", "c", "d", "t"]));
        assert!(expand_closures("{\"targets\":{}}", None).unwrap().is_none());
        assert!(expand_closures(&project.to_string(), None).is_err());
    }
}

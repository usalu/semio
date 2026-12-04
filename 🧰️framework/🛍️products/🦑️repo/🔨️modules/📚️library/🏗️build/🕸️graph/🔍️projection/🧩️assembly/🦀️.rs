//! 🧩️ Reconstructs one graph from its retained generation and expanded owner records.

use super::{JsonProjectionWriter, RenderError, sealed};
use semio_framework_schema_validator::{JsonValue, OwnedJsonSchemaValidator};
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
}

fn record<'a, T: serde::Deserialize<'a>>(source: &'a str) -> Result<T, i32> {
    if !source.trim_ascii_start().starts_with('{') { return Err(2); }
    serde_json::from_str(source).map_err(|_| 2)
}

fn digest(value: &str) -> bool {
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
        let block = source.fill_buf().map_err(|_| 2)?;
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

pub(crate) fn reconstruct(mut source: impl BufRead, mut output: impl Write, cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    let mut remaining = CONTRACT["definitions"]["Policy"]["const"]["maximumStreamBytes"].as_u64().unwrap() as usize;
    let next = |source: &mut _, text: &mut _, remaining: &mut _| line(source, text, remaining, cancelled);
    let mut text = String::new();
    if !next(&mut source, &mut text, &mut remaining)? { return Err(2); }
    let begin: Begin = record(&text)?;
    let registry = begin.registry;
    if begin.kind != "begin" || !digest(&registry) { return Err(2); }
    let manifest = sealed::verify(&begin.document, &begin.sha256, &begin.identity, begin.generation, cancelled)?;
    let expected = manifest["owners"].as_object().ok_or(2)?.iter().filter(|(_, row)| row["kind"] == "project");
    let mut expected = expected.collect::<BTreeMap<_, _>>();
    let mut roots = HashSet::new();
    let mut names = HashSet::new();
    let mut members = Vec::with_capacity(expected.len());
    for _ in 0..expected.len() {
        if !next(&mut source, &mut text, &mut remaining)? { return Err(2); }
        let member: Member = record(&text)?;
        if member.kind != "member" { return Err(2); }
        let name = member.name;
        let owner = expected.remove(name.as_str()).ok_or(2)?;
        let project = sealed::validated_document(&PROJECT, member.project.get(), cancelled)?;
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
        members.push((name, member.project));
    }
    if !next(&mut source, &mut text, &mut remaining)? { return Err(2); }
    let end: End = record(&text)?;
    if end.kind != "end" { return Err(2); }
    let tail = sealed::validated_document(&TAIL, &text, cancelled)?;
    if next(&mut source, &mut String::new(), &mut remaining)? { return Err(2); }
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
        if !semio_framework_schema_validator::json_values_equal(notices, &tail["unavailable"]) { return Err(2); }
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
        write(project.get())?;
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

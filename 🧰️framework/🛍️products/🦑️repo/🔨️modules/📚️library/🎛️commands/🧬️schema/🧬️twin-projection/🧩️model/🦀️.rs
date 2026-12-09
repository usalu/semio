//! 🧩️ The schema-first model of the twin projection: every schema module under a scope, addressed by `$id`, with the twins it provides. The JSON Schema document is the only source; no twin is read to produce another.
//! @see 🧩️model/🟦️.ts

use crate::json::{self, Json, Map};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// 🧬️ A facet of a schema module: a projected language, or the layout of the JSON Schema document itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facet { Typescript, Rust, Protobuf, Graphql, Json }

/// 🗣️ The projected languages in the order of `TWIN_FILE`.
pub const LANGUAGES: [Facet; 4] = [Facet::Typescript, Facet::Rust, Facet::Protobuf, Facet::Graphql];

impl Facet {
    /// 🏷️ The facet as the `--only` flag and the report name it.
    pub fn name(self) -> &'static str {
        match self { Facet::Typescript => "typescript", Facet::Rust => "rust", Facet::Protobuf => "protobuf", Facet::Graphql => "graphql", Facet::Json => "json" }
    }

    /// 🍃️ The twin leaf file name of a projected language.
    pub fn file(self) -> &'static str {
        match self { Facet::Typescript => "🟦️.ts", Facet::Rust => "🦀️.rs", Facet::Protobuf => "🛰️.proto", Facet::Graphql => "🔗️.graphql", Facet::Json => "🔣️.json" }
    }

    /// 🔎️ The facet a name spells.
    pub fn parse(name: &str) -> Option<Facet> { [Facet::Typescript, Facet::Rust, Facet::Protobuf, Facet::Graphql, Facet::Json].into_iter().find(|facet| facet.name() == name) }
}

/// 🗂️ The schema document file name.
pub const SCHEMA_FILE: &str = "🔣️.json";

const SKIPPED: [&str; 8] = ["node_modules", "target", "🗑️generated", "🧫️fixtures", "🧪️fixtures", "🧪️tests", "📦️packages", ".git"];

/// 📄️ One schema module: its document, its folder and the twins it provides.
#[derive(Clone, Debug)]
pub struct SchemaModule {
    pub dir: PathBuf,
    pub json_path: PathBuf,
    pub schema: Json,
    pub id: String,
    pub twins: Vec<Facet>,
    pub definitions: Map,
}

impl SchemaModule {
    /// 🧭️ The folder with forward slashes.
    pub fn dir_text(&self) -> String { slash(&self.dir) }

    /// 🏷️ The `title` of the document as `String(title)`.
    pub fn title(&self) -> String { self.schema.get("title").map_or_else(|| "undefined".to_owned(), Json::display) }

    /// 🏷️ The exported root record name of a module.
    pub fn root_name(&self) -> String { self.schema.get("title").and_then(Json::as_str).unwrap_or("Record").to_owned() }
}

/// 🧭️ A path with forward slashes.
pub fn slash(path: &Path) -> String { path.to_string_lossy().replace('\\', "/") }

/// 🧹️ A slash path with `.` and `..` folded away, as `path.normalize`.
pub fn normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut kept: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if kept.last().is_some_and(|last| *last != "..") => { kept.pop(); }
            ".." if absolute => {}
            other => kept.push(other),
        }
    }
    format!("{}{}", if absolute { "/" } else { "" }, kept.join("/"))
}

/// 🧭️ `path.relative(from, to)` of two absolute slash paths.
pub fn relative(from: &str, to: &str) -> String {
    let (from, to) = (normalize(from), normalize(to));
    let left: Vec<&str> = from.split('/').filter(|part| !part.is_empty()).collect();
    let right: Vec<&str> = to.split('/').filter(|part| !part.is_empty()).collect();
    let common = left.iter().zip(&right).take_while(|(one, other)| one == other).count();
    left[common..].iter().map(|_| "..").chain(right[common..].iter().copied()).collect::<Vec<_>>().join("/")
}

/// 🧭️ A repository-relative path with forward slashes.
pub fn portable(root: &Path, path: &Path) -> String { relative(&slash(root), &slash(path)) }

/// 📚️ The `$defs` and `definitions` of a document in the order they are written.
pub fn definitions_of(schema: &Json) -> Map {
    let mut map = Map::default();
    for key in ["definitions", "$defs"] {
        if let Some(Json::Obj(entries)) = schema.get(key) { for (name, node) in entries.iter() { map.insert(name, node.clone()); } }
    }
    map
}

fn is_schema(schema: &Json) -> bool {
    schema.is_object() && schema.get("$schema").is_some_and(|value| value.as_str().is_some()) && ["properties", "$defs", "definitions", "oneOf", "anyOf"].iter().any(|key| schema.get(key).is_some())
}

/// 🌳️ Reads every schema module below `root`, in UTF-8 path order, skipping folders no module lives in; `stopped` is polled between folders.
pub fn load_modules(root: &Path, stopped: &dyn Fn() -> bool) -> Result<Vec<SchemaModule>, String> {
    let mut modules = Vec::new();
    walk(root, &mut modules, stopped)?;
    Ok(modules)
}

fn walk(dir: &Path, modules: &mut Vec<SchemaModule>, stopped: &dyn Fn() -> bool) -> Result<(), String> {
    if stopped() { return Ok(()); }
    let mut entries: Vec<(String, bool, bool)> = Vec::new();
    for entry in fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))? {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let kind = entry.file_type().map_err(|error| format!("{}: {error}", dir.display()))?;
        entries.push((entry.file_name().to_string_lossy().into_owned(), kind.is_file(), kind.is_dir()));
    }
    entries.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    let json_path = dir.join(SCHEMA_FILE);
    if entries.iter().any(|(name, is_file, _)| name == SCHEMA_FILE && *is_file) {
        let schema = fs::read(&json_path).ok().and_then(|bytes| json::parse(&String::from_utf8_lossy(&bytes)).ok());
        if let Some(schema) = schema.filter(is_schema) {
            let twins = LANGUAGES.iter().copied().filter(|facet| dir.join(facet.file()).exists()).collect();
            let id = schema.get("$id").and_then(Json::as_str).unwrap_or("").to_owned();
            let definitions = definitions_of(&schema);
            modules.push(SchemaModule { dir: dir.to_path_buf(), json_path, schema, id, twins, definitions });
        }
    }
    for (name, _, is_dir) in &entries {
        if *is_dir && !name.starts_with('.') && !SKIPPED.contains(&name.as_str()) { walk(&dir.join(name), modules, stopped)?; }
    }
    Ok(())
}

/// 🗺️ The modules of a scope addressed by `$id`; the first module in path order owns a duplicate id.
pub struct Index<'a> { modules: &'a [SchemaModule], ids: HashMap<&'a str, usize> }

impl<'a> Index<'a> {
    /// 🏗️ Indexes the modules by `$id`.
    pub fn new(modules: &'a [SchemaModule]) -> Index<'a> {
        let mut ids = HashMap::new();
        for (at, module) in modules.iter().enumerate() { if !module.id.is_empty() { ids.entry(module.id.as_str()).or_insert(at); } }
        Index { modules, ids }
    }

    /// 🔎️ The module a document id names.
    pub fn get(&self, id: &str) -> Option<&'a SchemaModule> { self.ids.get(id).map(|at| &self.modules[*at]) }
}

fn compact_layout(document: &Json) -> String {
    let inline = |value: &Json| json::stringify(value, None);
    let Some(entries) = document.as_object() else { return String::new() };
    let rows: Vec<String> = entries.iter().map(|(key, value)| match value {
        Json::Obj(nodes) if key == "$defs" || key == "definitions" => format!("  {}:{{\n{}\n  }}", json::quote(key), nodes.iter().map(|(name, node)| format!("    {}:{}", json::quote(name), inline(node))).collect::<Vec<_>>().join(",\n")),
        other => format!("  {}:{}", json::quote(key), inline(other)),
    }).collect();
    format!("{{\n{}\n}}\n", rows.join(",\n"))
}

/// 📏️ The most lines a schema document may take in the indented layout; a longer document is laid out compact.
pub const SCHEMA_INDENT_LINES: usize = 1500;

/// 💾️ The canonical text of a schema document: compact when `original` already is compact or the indented layout would exceed `SCHEMA_INDENT_LINES`, else two-space indent.
pub fn serialize_schema(document: &Json, original: &str) -> Result<String, String> {
    let indented = format!("{}\n", json::stringify(document, Some(2)));
    let compact = original == compact_layout(&json::parse(original)?);
    Ok(if compact || indented.split('\n').count() > SCHEMA_INDENT_LINES { compact_layout(document) } else { indented })
}

/// 📍️ The node a JSON Pointer names inside `schema` (RFC 6901 unescaping).
pub fn pointed<'a>(schema: &'a Json, pointer: &str) -> Option<&'a Json> {
    let mut node = schema;
    for step in pointer.split('/').skip(1) {
        let key = step.replace("~1", "/").replace("~0", "~");
        node = match node {
            Json::Obj(map) => map.get(&key)?,
            Json::Arr(items) => items.get(key.parse::<usize>().ok().filter(|at| at.to_string() == key)?)?,
            _ => return None,
        };
    }
    Some(node)
}

/// 🔗️ A `$ref` split into the owning document id (empty for a local ref) and the pointer inside it.
pub fn split_ref(reference: &str) -> (&str, &str) {
    reference.find('#').map_or((reference, ""), |at| (&reference[..at], &reference[at + 1..]))
}

/// 🔑️ The definition key a pointer `/$defs/Name` or `/definitions/Name` names.
pub fn definition_key(pointer: &str) -> Option<&str> {
    let rest = pointer.strip_prefix("/$defs/").or_else(|| pointer.strip_prefix("/definitions/"))?;
    (!rest.is_empty() && !rest.contains('/')).then_some(rest)
}

/// 🏷️ The twin annotation a schema node states under `x-semio-twin`.
pub fn twin_note(node: Option<&Json>) -> Option<&Map> {
    node.and_then(|node| node.get("x-semio-twin")).and_then(Json::as_object)
}

/// 🍃️ The descriptor beside a mutation leaf payload.
pub struct Leaf { pub kind: String, pub emoji: String }

/// 🍃️ The descriptor beside a mutation leaf payload: the sibling `🔣️.json` of the folder that holds the payload schema.
pub fn leaf_descriptor(module: &SchemaModule) -> Result<Option<Leaf>, String> {
    let text = module.dir_text();
    let parts: Vec<&str> = text.split('/').collect();
    let length = parts.len();
    let shaped = length >= 3 && parts[length - 1] == "🧬️schema" && parts[length - 3] == "🧬️mutations" && !parts[length - 2].is_empty() && length > 3;
    if !shaped { return Ok(None); }
    let Some(parent) = module.dir.parent() else { return Ok(None) };
    let path = parent.join(SCHEMA_FILE);
    if !path.exists() { return Ok(None); }
    let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let descriptor = json::parse(&String::from_utf8_lossy(&bytes)).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(descriptor.get("semanticKind").and_then(Json::as_str).map(|kind| Leaf { kind: kind.to_owned(), emoji: descriptor.get("emoji").and_then(Json::as_str).unwrap_or("").to_owned() }))
}

/// 🪪️ The node without the properties whose names are no identifier: protobuf and GraphQL cannot name them.
pub fn without_meta_properties(node: &Json) -> Json {
    let Some(properties) = node.get("properties").and_then(Json::as_object) else { return node.clone() };
    let kept = Json::object(properties.iter().filter(|(key, _)| key.chars().next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_')).map(|(key, value)| (key.clone(), value.clone())));
    with_property(node, "properties", kept)
}

/// 🏷️ The envelope tag of a leaf payload (`mutation: { const }`) is no payload field of the foreign twins.
pub fn without_tag(node: &Json) -> Json {
    let Some(properties) = node.get("properties").and_then(Json::as_object) else { return node.clone() };
    let kept = Json::object(properties.iter().filter(|(key, value)| !(key.as_str() == "mutation" && value.get("const").is_some())).map(|(key, value)| (key.clone(), value.clone())));
    let required = node.get("required").and_then(Json::as_array).map(|list| Json::Arr(list.iter().filter(|key| key.as_str() != Some("mutation")).cloned().collect()));
    let copy = with_property(node, "properties", kept);
    required.map_or(copy.clone(), |list| with_property(&copy, "required", list))
}

/// 🪞️ A copy of an object node with one property set.
pub fn with_property(node: &Json, key: &str, value: Json) -> Json {
    node.as_object().map_or_else(|| node.clone(), |map| Json::Obj(map.with(key, value)))
}

/// 🔢️ The node with every integer that carries no `format` given the protobuf width its bounds pin.
pub fn with_integer_formats(node: &Json) -> Json {
    match node {
        Json::Arr(items) => Json::Arr(items.iter().map(with_integer_formats).collect()),
        Json::Obj(map) => {
            let mut copy = Map::default();
            for (key, value) in map.iter() {
                let next = match key.as_str() {
                    "properties" => value.as_object().map_or_else(|| Json::Obj(Map::default()), |members| Json::object(members.iter().map(|(name, member)| (name.clone(), with_integer_formats(member))))),
                    "items" | "anyOf" | "oneOf" | "additionalProperties" => with_integer_formats(value),
                    _ => value.clone(),
                };
                copy.insert(key, next);
            }
            let integer = match map.get("type") { Some(Json::Arr(kinds)) => kinds.iter().any(|kind| kind.as_str() == Some("integer")), Some(other) => other.as_str() == Some("integer"), None => false };
            if integer && map.get("format").is_none() {
                if map.get("minimum").and_then(Json::as_f64).is_some_and(|minimum| minimum >= 0.0) {
                    let narrow = map.get("maximum").and_then(Json::as_f64).is_some_and(|maximum| maximum <= 4_294_967_295.0);
                    copy.insert("format", Json::Str(if narrow { "uint32" } else { "uint64" }.to_owned()));
                }
            }
            Json::Obj(copy)
        }
        other => other.clone(),
    }
}

/// 🧺️ A variant of a mutation aggregate: its tag and the record name of its payload.
pub struct AggregateMember<'a> { pub variant: String, pub type_name: String, pub payload: &'a SchemaModule }

/// 🧺️ The branches of an aggregate document, or `None` when the document is no aggregate.
pub fn aggregate_members<'a>(module: &SchemaModule, index: &Index<'a>) -> Option<Vec<AggregateMember<'a>>> {
    let branches = module.schema.get("oneOf").filter(|value| !matches!(value, Json::Null)).or_else(|| module.schema.get("anyOf"))?.as_array()?;
    if branches.is_empty() || module.schema.get("properties").is_some() { return None; }
    let mut members = Vec::new();
    for branch in branches {
        let tagged: Option<Vec<&String>> = if branch.get("$ref").and_then(Json::as_str).is_some() { None } else { Some(branch.get("properties").and_then(Json::as_object).map(|map| map.keys().collect()).unwrap_or_default()) };
        let variant = tagged.as_ref().filter(|keys| keys.len() == 1).map(|keys| keys[0].clone());
        let reference = match branch.get("$ref").and_then(Json::as_str) {
            Some(reference) => Some(reference),
            None => variant.as_ref().and_then(|name| branch.get("properties").and_then(|properties| properties.get(name)).and_then(|member| member.get("$ref")).and_then(Json::as_str)),
        }?;
        let (id, pointer) = split_ref(reference);
        let target = if pointer.is_empty() { index.get(id)? } else { return None };
        let title = target.schema.get("title").and_then(Json::as_str).map(str::to_owned).or_else(|| variant.clone())?;
        members.push(AggregateMember { variant: variant.unwrap_or_else(|| title.clone()), type_name: title, payload: target });
    }
    Some(members)
}

/// 🔗️ The node a `$ref` chain ends at, followed through the scope's `$id` index; the node itself when it is no reference or the chain cannot be followed.
pub fn resolve_node(node: &Json, module: &SchemaModule, index: &Index<'_>) -> Json {
    let mut current = node.clone();
    let mut owner = module;
    for _ in 0..12 {
        let Some(reference) = current.get("$ref").and_then(Json::as_str) else { break };
        let (id, pointer) = split_ref(reference);
        let next = if id.is_empty() { Some(owner) } else { index.get(id) };
        let target = next.and_then(|found| if pointer.is_empty() { Some(&found.schema) } else { pointed(&found.schema, pointer) });
        let (Some(found), Some(target)) = (next, target) else { return current };
        owner = found;
        current = target.clone();
    }
    current
}

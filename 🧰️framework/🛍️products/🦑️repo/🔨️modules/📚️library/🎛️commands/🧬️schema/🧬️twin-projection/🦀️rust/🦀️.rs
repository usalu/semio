//! 🦀️ Renders the Rust structs of a schema module from its JSON Schema and splices them into the module's `🦀️.rs`, leaving every other item untouched: the payload struct of a mutation leaf (the leaf template) and every record struct a schema annotates with `x-semio-rust.derive`. Also harvests the annotations of committed structs (`annotate`).
//! @see 🦀️rust/🟦️.ts

use crate::json::{self, utf16_order, Json, Map};
use crate::model::{definition_key, split_ref, Index, SchemaModule};
use crate::Text;
use std::collections::HashSet;

const LEAF_ATTRIBUTES: [&str; 6] = [
    "#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]",
    "#[canonical_json(owner = semio_framework_pack_json)]",
    "#[cfg_attr(any(test, feature = \"test-support\"), derive(serde::Serialize, serde::Deserialize))]",
    "#[mutation_leaf(contract = ::protocol)]",
    "#[cfg_attr(any(test, feature = \"test-support\"), serde(rename_all = \"camelCase\"))]",
    "#[value(rename_all = \"camelCase\")]",
];

/// 🐍️ A wire name as the Rust field name (`newMEdY` to `new_m_ed_y`: every capital opens a word).
pub fn snake(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for character in name.chars() {
        if character.is_ascii_uppercase() { out.push('_'); }
        out.push(character);
    }
    out.to_lowercase()
}

fn integer_type(node: &Json) -> &'static str {
    let (minimum, maximum) = (node.get("minimum").and_then(Json::as_f64), node.get("maximum").and_then(Json::as_f64));
    if minimum.is_some_and(|low| low >= 0.0) {
        return match maximum { None => "usize", Some(high) if high <= 255.0 => "u8", Some(high) if high <= 65535.0 => "u16", Some(high) if high <= 4_294_967_295.0 => "u32", Some(_) => "u64" };
    }
    "i64"
}

fn node_of<'a>(module: &'a SchemaModule, key: Option<&str>) -> Option<&'a Json> { match key { None => Some(&module.schema), Some(key) => module.definitions.get(key) } }

/// 🦀️ The Rust name of a record: the annotated name, else its definition key (the title for a root).
pub fn rust_name(module: &SchemaModule, key: Option<&str>) -> String {
    if let Some(named) = node_of(module, key).and_then(|node| node.get("x-semio-rust")).and_then(|note| note.get("name")).and_then(Json::as_str) { return named.to_owned(); }
    key.map_or_else(|| module.title(), str::to_owned)
}

fn reference_name(target: &str, module: &SchemaModule, index: &Index<'_>) -> Option<String> {
    let (id, pointer) = split_ref(target);
    let owner = if id.is_empty() { Some(module) } else { index.get(id) }?;
    let key = definition_key(pointer)?;
    owner.definitions.get(key).map(|_| rust_name(owner, Some(key)))
}

/// 🕳️ True when a property admits `null`.
pub fn admits_null(node: &Json) -> bool {
    let typed = match node.get("type") { Some(Json::Arr(kinds)) => kinds.iter().any(|kind| kind.as_str() == Some("null")), _ => false };
    let branches = node.get("anyOf").filter(|value| !matches!(value, Json::Null)).or_else(|| node.get("oneOf")).and_then(Json::as_array);
    typed || branches.is_some_and(|list| list.iter().any(|branch| branch.get("type").and_then(Json::as_str) == Some("null")))
}

fn base_type(node: &Json, module: &SchemaModule, index: &Index<'_>) -> Option<String> {
    if let Some(annotated) = node.get("x-semio-rust").and_then(|note| note.get("type")).and_then(Json::as_str) { return Some(annotated.to_owned()); }
    if let Some(target) = node.get("$ref").and_then(Json::as_str) { return reference_name(target, module, index); }
    if let Some(branches) = node.get("anyOf").filter(|value| !matches!(value, Json::Null)).or_else(|| node.get("oneOf")) {
        let rest: Vec<&Json> = branches.as_array()?.iter().filter(|branch| branch.get("type").and_then(Json::as_str) != Some("null")).collect();
        return if rest.len() == 1 { base_type(rest[0], module, index) } else { None };
    }
    let kind: Option<&Json> = match node.get("type") { Some(Json::Arr(kinds)) => kinds.iter().find(|kind| kind.as_str() != Some("null")), other => other.filter(|kind| kind.as_str() != Some("null")) };
    match kind.and_then(Json::as_str)? {
        "string" => node.get("enum").is_none().then(|| "String".to_owned()),
        "number" => Some(if node.get("format").and_then(Json::as_str) == Some("float") { "f32" } else { "f64" }.to_owned()),
        "integer" => Some(integer_type(node).to_owned()),
        "boolean" => Some("bool".to_owned()),
        "array" => {
            let items = node.get("items").filter(|items| !matches!(items, Json::Arr(_)))?;
            let item = base_type(items, module, index)?;
            Some(format!("Vec<{}>", if admits_null(items) { format!("Option<{item}>") } else { item }))
        }
        "object" if node.get("properties").is_none() => {
            let values = node.get("additionalProperties").filter(|values| values.is_object() || matches!(values, Json::Arr(_)))?;
            base_type(values, module, index).map(|value| format!("BTreeMap<String, {value}>"))
        }
        _ => None,
    }
}

/// 🗂️ The Rust type of a property: the base type, `Option`-wrapped when the property is optional or nullable.
pub fn rust_type(node: &Json, required: bool, module: &SchemaModule, index: &Index<'_>) -> Option<String> {
    let base = base_type(node, module, index)?;
    Some(if required && !admits_null(node) { base } else { format!("Option<{base}>") })
}

fn dsl_attribute(dsl: Option<&Json>) -> Option<String> {
    let parts: Vec<String> = dsl?.as_object()?.iter().filter_map(|(key, value)| match value { Json::Bool(true) => Some(key.clone()), Json::Str(text) => Some(format!("{key} = {}", json::quote(text))), _ => None }).collect();
    (!parts.is_empty()).then(|| format!("#[dsl({})]", parts.join(", ")))
}

fn doc_lines(note: Option<&Json>, indent: &str) -> Vec<String> {
    note.and_then(|note| note.get("doc")).and_then(Json::as_array).map(|lines| lines.iter().map(|line| { let text = line.display(); format!("{indent}///{}", if text.is_empty() { String::new() } else { format!(" {text}") }) }).collect()).unwrap_or_default()
}

fn string_list(value: Option<&Json>) -> Vec<String> {
    value.and_then(Json::as_array).map(|list| list.iter().filter_map(|entry| entry.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

fn required_keys(node: &Json) -> HashSet<String> {
    node.get("required").and_then(Json::as_array).map(|list| list.iter().filter_map(|key| key.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

fn render_fields(node: &Json, module: &SchemaModule, index: &Index<'_>, skip: &dyn Fn(&str, &Json) -> bool, record: Option<&str>) -> Result<Option<Vec<String>>, Text> {
    let required = required_keys(node);
    let mut lines = Vec::new();
    let Some(properties) = node.get("properties").and_then(Json::as_object) else { return Ok(Some(lines)) };
    for (key, member) in properties.iter() {
        if skip(key, member) { continue; }
        let Some(kind) = rust_type(member, required.contains(key), module, index) else {
            return match record {
                Some(record) => Err(Text::new(
                    format!("[schema twins] {record}.{key} has no derivable Rust type (an inline enum or an unresolved reference): state it with \"x-semio-rust\": {{ \"type\": \"<Rust type>\" }}."),
                    format!("[schema twins] {record}.{key} hat keinen ableitbaren Rust-Typ (ein Inline-Enum oder eine unaufgelöste Referenz): geben Sie ihn mit \"x-semio-rust\": {{ \"type\": \"<Rust-Typ>\" }} an."),
                )),
                None => Ok(None),
            };
        };
        let note = member.get("x-semio-rust");
        let state = member.get("x-semio-state").and_then(Json::as_str).map(|state| format!("#[state({state})]"));
        let attributes: Vec<String> = [dsl_attribute(member.get("x-semio-dsl")), state].into_iter().flatten().chain(string_list(note.and_then(|note| note.get("attributes")))).collect();
        lines.extend(doc_lines(note, "    "));
        lines.extend(attributes.iter().map(|line| format!("    {line}")));
        let name = note.and_then(|note| note.get("name")).and_then(Json::as_str).map_or_else(|| snake(key), str::to_owned);
        lines.push(format!("    pub {name}: {kind},"));
    }
    Ok(Some(lines))
}

/// 📝️ The generated struct of a leaf payload (the leaf template), or `None` when a property has no derivable Rust type.
pub fn render_leaf_struct(module: &SchemaModule, index: &Index<'_>) -> Result<Option<String>, Text> {
    let skip = |key: &str, member: &Json| key == "mutation" && member.get("const").is_some();
    let Some(fields) = render_fields(&module.schema, module, index, &skip, None)? else { return Ok(None) };
    let derives = string_list(module.schema.get("x-semio-rust").and_then(|note| note.get("derive")));
    let mut lines: Vec<String> = if derives.is_empty() { LEAF_ATTRIBUTES.iter().map(|line| (*line).to_owned()).collect() } else { std::iter::once(format!("#[derive({})]", derives.join(", "))).chain(LEAF_ATTRIBUTES[1..].iter().map(|line| (*line).to_owned())).collect() };
    lines.push(format!("pub struct {} {{", module.title()));
    lines.extend(fields);
    lines.push("}".to_owned());
    Ok(Some(lines.join("\n")))
}

fn in_snapshot(module: &SchemaModule) -> bool {
    let text = module.dir_text();
    text.contains("/📸️snapshot/") || text.ends_with("/📸️snapshot")
}

/// 📝️ The generated struct of an annotated record (`key` `None` for the document root), or `None` when the record is not annotated with a derive list or a property has no derivable Rust type.
pub fn render_record_struct(module: &SchemaModule, index: &Index<'_>, key: Option<&str>) -> Result<Option<String>, Text> {
    let Some(node) = node_of(module, key) else { return Ok(None) };
    let note = node.get("x-semio-rust");
    let derive = string_list(note.and_then(|note| note.get("derive")));
    if derive.is_empty() { return Ok(None); }
    let name = rust_name(module, key);
    if derive.iter().any(|entry| entry == "Default") && in_snapshot(module) {
        return Err(Text::new(
            format!("[schema twins] {}: snapshot record {name} derives Default; snapshot entities are constructed explicitly (NO-DEFAULTS).", module.json_path.display()),
            format!("[schema twins] {}: der Snapshot-Datensatz {name} leitet Default ab; Snapshot-Entitäten werden explizit konstruiert (NO-DEFAULTS).", module.json_path.display()),
        ));
    }
    let record = format!("{} {name}", module.json_path.display());
    let Some(fields) = render_fields(node, module, index, &|_, _| false, Some(&record))? else { return Ok(None) };
    let schema = note.and_then(|note| note.get("artifactSchema")).and_then(Json::as_str).map(|id| format!("#[artifact_schema(id = {})]", json::quote(id)));
    let mut lines = doc_lines(note, "");
    lines.push(format!("#[derive({})]", derive.join(", ")));
    lines.extend(string_list(note.and_then(|note| note.get("attributes"))));
    lines.extend(dsl_attribute(node.get("x-semio-dsl")));
    lines.extend(schema);
    lines.push(format!("pub struct {name} {{"));
    lines.extend(fields);
    lines.push("}".to_owned());
    Ok(Some(lines.join("\n")))
}

fn is_header_line(line: &str) -> bool {
    let body = line.trim_start_matches([' ', '\t']);
    body.starts_with("///") || (body.starts_with("#[") && body.ends_with(']') && body.len() >= 3)
}

/// 🔎️ The byte range of `pub struct <name>` in a Rust source with the doc lines and attributes right above it, or `None` when the source declares no such struct.
pub fn find_struct(source: &str, name: &str) -> Option<(usize, usize)> {
    let opening = format!("pub struct {name} {{\n");
    let mut from = 0;
    while let Some(found) = source[from..].find(&opening) {
        let at = from + found;
        from = at + 1;
        if at > 0 && source.as_bytes()[at - 1] != b'\n' { continue; }
        let body = at + opening.len();
        let mut cursor = body;
        let end = loop {
            if source[cursor..].starts_with('}') { break Some(cursor + 1); }
            match source[cursor..].find('\n') { Some(newline) => cursor += newline + 1, None => break None }
        };
        let Some(end) = end else { continue };
        let mut start = at;
        while start > 0 {
            let above = &source[..start - 1];
            let line_start = above.rfind('\n').map_or(0, |newline| newline + 1);
            if !is_header_line(&above[line_start..]) { break; }
            start = line_start;
        }
        return Some((start, end));
    }
    None
}

/// 🪡️ Replaces the doc lines, attributes and body of `pub struct <name>` in a Rust source with the generated struct; `None` when the source declares no such struct.
pub fn splice_struct(source: &str, name: &str, generated: &str) -> Option<String> {
    let (start, end) = find_struct(source, name)?;
    Some(format!("{}{generated}{}", &source[..start], &source[end..]))
}

/// ➕️ Puts a generated struct into a Rust source that declares none of that name: after the struct of `after` when the source declares it, else at the end of the file.
pub fn insert_struct(source: &str, after: Option<&str>, generated: &str) -> String {
    match after.and_then(|name| find_struct(source, name)) {
        None => format!("{}\n\n{generated}\n", source.trim_end_matches('\n')),
        Some((_, end)) => format!("{}\n\n{generated}{}", &source[..end], &source[end..]),
    }
}

#[derive(Clone, Debug)]
pub struct ParsedField { pub docs: Vec<String>, pub attributes: Vec<String>, pub name: String, pub ty: String }

#[derive(Clone, Debug)]
pub struct ParsedStruct { pub docs: Vec<String>, pub attributes: Vec<String>, pub fields: Vec<ParsedField> }

fn doc_text(line: &str) -> String { let body = line.strip_prefix("///").unwrap_or(line); body.strip_prefix(' ').unwrap_or(body).to_owned() }

fn is_word_text(text: &str) -> bool { !text.is_empty() && text.chars().all(json::is_word) }

/// 🔬️ A committed `pub struct <name>` as doc lines, attribute lines and `pub field: type,` fields, or `None` when it holds anything else.
pub fn parse_struct(source: &str, name: &str) -> Option<ParsedStruct> {
    let (start, end) = find_struct(source, name)?;
    let lines: Vec<&str> = source[start..end].split('\n').collect();
    let position = lines.iter().position(|line| line.starts_with("pub struct "))?;
    if !lines[position].ends_with(" {") || *lines.last()? != "}" { return None; }
    let header = &lines[..position];
    let docs: Vec<String> = header.iter().filter(|line| line.starts_with("///")).map(|line| doc_text(line)).collect();
    let attributes: Vec<String> = header.iter().filter(|line| line.starts_with("#[")).map(|line| (*line).to_owned()).collect();
    if docs.len() + attributes.len() != header.len() { return None; }
    let mut parsed = ParsedStruct { docs, attributes, fields: Vec::new() };
    let (mut docs, mut attributes) = (Vec::new(), Vec::new());
    for line in &lines[position + 1..lines.len() - 1] {
        let text = line.strip_prefix("    ")?;
        if text.starts_with(' ') { return None; }
        if text.starts_with("///") { docs.push(doc_text(text)); } else if text.starts_with("#[") { attributes.push(text.to_owned()); } else {
            let rest = text.strip_prefix("pub ")?.strip_suffix(',')?;
            let (field, ty) = rest.split_once(": ")?;
            if !is_word_text(field) || ty.is_empty() { return None; }
            parsed.fields.push(ParsedField { docs: std::mem::take(&mut docs), attributes: std::mem::take(&mut attributes), name: field.to_owned(), ty: ty.to_owned() });
        }
    }
    if docs.is_empty() && attributes.is_empty() { Some(parsed) } else { None }
}

fn parse_dsl(attribute: &str) -> Option<Map> {
    let body = attribute.strip_prefix("#[dsl(")?.strip_suffix(")]")?;
    let chars: Vec<char> = body.chars().collect();
    let mut parts = Vec::new();
    let mut from = 0;
    let mut at = 0;
    while at + 1 < chars.len() {
        if chars[at] == ',' && chars[at + 1] == ' ' {
            let mut end = at + 2;
            while end < chars.len() && json::is_word(chars[end]) { end += 1; }
            if end > at + 2 && (end == chars.len() || chars[end] == ',' || (chars[end] == ' ' && chars.get(end + 1) == Some(&'='))) {
                parts.push(chars[from..at].iter().collect::<String>());
                from = at + 2;
                at += 2;
                continue;
            }
        }
        at += 1;
    }
    parts.push(chars[from..].iter().collect::<String>());
    let mut result = Map::default();
    for part in parts {
        match part.split_once(" = \"") {
            None if is_word_text(&part) => result.insert(&part, Json::Bool(true)),
            Some((key, value)) if is_word_text(key) && value.ends_with('"') && !value[..value.len() - 1].contains('"') => result.insert(key, Json::Str(value[..value.len() - 1].to_owned())),
            _ => return None,
        }
    }
    Some(result)
}

fn compact(text: &str) -> String {
    let mut out = String::new();
    for word in text.split(json::is_space).filter(|word| !word.is_empty()) { if !out.is_empty() { out.push(' '); } out.push_str(word); }
    out
}

#[derive(PartialEq, Eq)]
struct Reading { docs: Vec<String>, derive: Vec<String>, attributes: Vec<String>, fields: Vec<(Vec<String>, Vec<String>, String, String)> }

fn sorted_compact(attributes: &[String]) -> Vec<String> {
    let mut list = attributes.to_vec();
    list.sort_by(|left, right| utf16_order(left, right));
    list.iter().map(|line| compact(line)).collect()
}

fn reading(parsed: &ParsedStruct) -> Reading {
    let (derive, rest): (Vec<String>, Vec<String>) = parsed.attributes.iter().cloned().partition(|line| line.starts_with("#[derive("));
    Reading {
        docs: parsed.docs.clone(),
        derive: derive.iter().map(|line| compact(line)).collect(),
        attributes: sorted_compact(&rest),
        fields: parsed.fields.iter().map(|field| (field.docs.clone(), sorted_compact(&field.attributes), field.name.clone(), compact(&field.ty))).collect(),
    }
}

struct Harvest { record: Map, properties: Vec<(String, Map)> }

fn strings(list: &[String]) -> Json { Json::Arr(list.iter().map(|line| Json::Str(line.clone())).collect()) }

fn state_of(line: &str) -> Option<&str> {
    let name = line.strip_prefix("#[state(")?.strip_suffix(")]")?;
    is_word_text(name).then_some(name)
}

fn harvest(node: &Json, source: &str, name: &str, module: &SchemaModule, index: &Index<'_>) -> Option<Harvest> {
    let parsed = parse_struct(source, name)?;
    let keys: Vec<&String> = node.get("properties").and_then(Json::as_object).map(|map| map.keys().collect()).unwrap_or_default();
    if parsed.fields.len() != keys.len() { return None; }
    let derive: Vec<&String> = parsed.attributes.iter().filter(|line| line.starts_with("#[derive(")).collect();
    let derive_body = if derive.len() == 1 { derive[0].strip_prefix("#[derive(")?.strip_suffix(")]")? } else { return None };
    let mut record = Map::default();
    record.insert("doc", strings(&parsed.docs));
    record.insert("derive", Json::Arr(derive_body.split(", ").map(|entry| Json::Str(entry.to_owned())).collect()));
    let mut dsl = Map::default();
    let mut attributes = Vec::new();
    for line in &parsed.attributes {
        if line.starts_with("#[derive(") { continue; }
        let artifact = line.strip_prefix("#[artifact_schema(id = \"").and_then(|rest| rest.strip_suffix("\")]")).filter(|id| !id.contains('"'));
        if let Some(found) = parse_dsl(line) { for (key, value) in found.iter() { dsl.insert(key, value.clone()); } }
        else if let Some(id) = artifact { record.insert("artifactSchema", Json::Str(id.to_owned())); }
        else { attributes.push(line.clone()); }
    }
    if !attributes.is_empty() { record.insert("attributes", strings(&attributes)); }
    let required = required_keys(node);
    let mut properties = Vec::new();
    let mut misaligned = false;
    for (at, key) in keys.iter().enumerate() {
        let field = &parsed.fields[at];
        let member = node.get("properties")?.get(key)?;
        let mut note = Map::default();
        if !field.docs.is_empty() { note.insert("doc", strings(&field.docs)); }
        if snake(key) != field.name { note.insert("name", Json::Str(field.name.clone())); }
        if snake(key).replace('_', "") != field.name.replace('_', "") { misaligned = true; }
        let mut bare = member.as_object().cloned().unwrap_or_default();
        bare.remove("x-semio-rust");
        let derived = rust_type(&Json::Obj(bare), required.contains(*key), module, index);
        if derived.as_ref().is_none_or(|text| compact(text) != compact(&field.ty)) {
            let optional = !(required.contains(*key) && !admits_null(member));
            let inner = field.ty.strip_prefix("Option<").and_then(|rest| rest.strip_suffix('>')).filter(|_| optional).unwrap_or(&field.ty);
            note.insert("type", Json::Str(inner.to_owned()));
        }
        let mut member_dsl = Map::default();
        let mut state: Option<String> = None;
        let mut rest = Vec::new();
        for line in &field.attributes {
            if let Some(stated) = state_of(line) { state = Some(stated.to_owned()); }
            else if let Some(found) = parse_dsl(line) { for (name, value) in found.iter() { member_dsl.insert(name, value.clone()); } }
            else { rest.push(line.clone()); }
        }
        if !rest.is_empty() { note.insert("attributes", strings(&rest)); }
        let mut out = Map::default();
        if !note.is_empty() { out.insert("x-semio-rust", Json::Obj(note)); }
        if !member_dsl.is_empty() { out.insert("x-semio-dsl", Json::Obj(member_dsl)); }
        if let Some(state) = state { out.insert("x-semio-state", Json::Str(state)); }
        properties.push(((*key).clone(), out));
    }
    if !dsl.is_empty() { record.insert("dsl", Json::Obj(dsl)); }
    if misaligned { None } else { Some(Harvest { record, properties }) }
}

fn spread(target: &mut Map, source: Option<&Json>) {
    if let Some(Json::Obj(map)) = source { for (key, value) in map.iter() { target.insert(key, value.clone()); } }
}

fn annotated(node: &Json, found: &Harvest) -> Json {
    let mut note = found.record.clone();
    let dsl = note.get("dsl").cloned();
    note.remove("dsl");
    let mut properties = Map::default();
    if let Some(members) = node.get("properties").and_then(Json::as_object) {
        for (key, member) in members.iter() {
            let extra = found.properties.iter().find(|(name, _)| name == key).map(|(_, map)| map.clone()).unwrap_or_default();
            let state = extra.get("x-semio-state").cloned();
            let mut rest = extra.clone();
            rest.remove("x-semio-state");
            let mut copy = member.as_object().cloned().unwrap_or_default();
            if let Some(state) = state { if member.get("x-semio-state").and_then(Json::as_str).is_none() { copy.insert("x-semio-state", state); } }
            for (name, value) in rest.iter() { copy.insert(name, value.clone()); }
            if let Some(stated) = rest.get("x-semio-rust") {
                let mut merged = Map::default();
                spread(&mut merged, member.get("x-semio-rust"));
                spread(&mut merged, Some(stated));
                copy.insert("x-semio-rust", Json::Obj(merged));
            }
            properties.insert(key, Json::Obj(copy));
        }
    }
    let mut result = node.as_object().cloned().unwrap_or_default();
    let mut merged = Map::default();
    spread(&mut merged, node.get("x-semio-rust"));
    for (key, value) in note.iter() { merged.insert(key, value.clone()); }
    result.insert("x-semio-rust", Json::Obj(merged));
    if let Some(dsl) = dsl { result.insert("x-semio-dsl", dsl); }
    result.insert("properties", Json::Obj(properties));
    Json::Obj(result)
}

/// 🏷️ The annotated copy of every record of a module whose committed struct in `source` the schema can reproduce, as `(key | None for the root, node)`.
pub fn annotate_records(module: &SchemaModule, index: &Index<'_>, source: &str, claimed: &mut HashSet<String>) -> Result<Vec<(Option<String>, Json)>, Text> {
    let mut candidates: Vec<(Option<String>, &Json)> = Vec::new();
    if module.schema.get("properties").is_some() { candidates.push((None, &module.schema)); }
    for (key, node) in module.definitions.iter() {
        let kind = node.get("type");
        if node.is_object() && node.get("properties").is_some() && (kind.is_none() || kind.and_then(Json::as_str) == Some("object")) { candidates.push((Some(key.clone()), node)); }
    }
    let mut result = Vec::new();
    for (key, node) in candidates {
        let name = rust_name(module, key.as_deref());
        if claimed.contains(&name) { continue; }
        if node.get("x-semio-rust").and_then(|note| note.get("derive")).is_some() { claimed.insert(name); continue; }
        let Some(found) = harvest(node, source, &name, module, index) else { continue };
        let Some(parsed) = parse_struct(source, &name) else { continue };
        let copy = annotated(node, &found);
        let mut probe = module.clone();
        match &key { None => probe.schema = copy.clone(), Some(key) => { let mut definitions = probe.definitions.clone(); definitions.insert(key, copy.clone()); probe.definitions = definitions; } }
        let text = render_record_struct(&probe, index, key.as_deref())?;
        let Some(again) = text.and_then(|text| parse_struct(&text, &name)) else { continue };
        if reading(&again) != reading(&parsed) { continue; }
        claimed.insert(name);
        result.push((key, copy));
    }
    Ok(result)
}

/// 🧾️ The `pub <name>: <type>,` fields of a committed struct, in order.
pub fn struct_fields(source: &str, title: &str) -> Option<Vec<(String, String)>> {
    let opening = format!("pub struct {title} {{\n");
    let mut from = 0;
    while let Some(found) = source[from..].find(&opening) {
        let at = from + found;
        from = at + 1;
        if at > 0 && source.as_bytes()[at - 1] != b'\n' { continue; }
        let body = at + opening.len();
        let mut cursor = body;
        let end = loop {
            if source[cursor..].starts_with('}') { break Some(cursor); }
            match source[cursor..].find('\n') { Some(newline) => cursor += newline + 1, None => break None }
        };
        let Some(end) = end else { continue };
        let fields = source[body..end].split('\n').filter_map(|line| {
            let rest = line.strip_prefix("    pub ")?;
            let (name, tail) = rest.split_once(": ")?;
            let ty = tail.strip_suffix(',')?;
            is_word_text(name).then(|| (name.to_owned(), ty.to_owned()))
        }).collect();
        return Some(fields);
    }
    None
}

/// 🏷️ The `x-semio-rust` annotations a leaf payload schema needs so that its derived struct equals the committed one: per property, the Rust name and type where the derivation differs.
pub fn annotations_for(module: &SchemaModule, index: &Index<'_>, source: &str) -> Option<Vec<(String, Map)>> {
    let fields = struct_fields(source, &module.title())?;
    let required = required_keys(&module.schema);
    let properties = module.schema.get("properties").and_then(Json::as_object);
    let keys: Vec<&String> = properties.map(|map| map.iter().filter(|(key, member)| !(key.as_str() == "mutation" && member.get("const").is_some())).map(|(key, _)| key).collect()).unwrap_or_default();
    if fields.len() != keys.len() { return None; }
    let mut notes = Vec::new();
    for (at, key) in keys.iter().enumerate() {
        let mut bare = properties?.get(key)?.as_object().cloned().unwrap_or_default();
        bare.remove("x-semio-rust");
        let node = Json::Obj(bare);
        let derived = rust_type(&node, required.contains(*key), module, index);
        let mut note = Map::default();
        if snake(key) != fields[at].0 { note.insert("name", Json::Str(fields[at].0.clone())); }
        if derived.as_deref() != Some(fields[at].1.as_str()) {
            let ty = &fields[at].1;
            let inner = match ty.strip_prefix("Option<").and_then(|rest| rest.strip_suffix('>')) { Some(inner) if !(required.contains(*key) && !admits_null(&node)) => inner, _ => ty.as_str() };
            note.insert("type", Json::Str(inner.to_owned()));
        }
        if !note.is_empty() { notes.push(((*key).clone(), note)); }
    }
    Some(notes)
}

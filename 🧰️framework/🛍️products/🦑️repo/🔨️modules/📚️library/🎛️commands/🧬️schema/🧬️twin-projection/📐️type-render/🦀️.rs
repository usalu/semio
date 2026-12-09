//! 📐️ Renders one schema export as a GraphQL type or a protobuf message, derived from the normative JSON Schema alone; a form the target cannot express carries its JSON (`JSON` scalar, protobuf `bytes`).
//! @see 📐️type-render/🟦️.ts

use crate::json::{is_index_key, Json, EMPTY};
use std::collections::HashSet;

/// 🫥️ The object itself, or an empty object for any other value.
pub fn as_dict(value: &Json) -> &Json { if value.is_object() { value } else { &EMPTY } }

/// ⌨️ True when the object states `key` itself.
pub fn has(node: &Json, key: &str) -> bool { node.get(key).is_some() }

/// 🏷️ An export name: starts with an upper-case letter, ends in one optional newline.
pub fn is_export_name(text: &str) -> bool {
    let body = text.strip_suffix('\n').unwrap_or(text);
    body.chars().next().is_some_and(|first| first.is_ascii_uppercase()) && body.chars().all(|character| character.is_ascii_alphanumeric())
}

/// 🪪️ A GraphQL or TypeScript identifier, ending in one optional newline.
pub fn is_identifier_name(text: &str) -> bool {
    let body = text.strip_suffix('\n').unwrap_or(text);
    body.chars().next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_') && body.chars().all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// 🐍️ `CsvRecordAdded` to `csv_record_added`.
pub fn snake(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (at, character) in name.chars().enumerate() {
        if at > 0 && character.is_ascii_uppercase() { out.push('_'); }
        out.push(character);
    }
    out.to_lowercase()
}

/// 📄️ The properties of an object in document order, or `None` when the node is no object with properties or an index-like key makes that order unrecoverable.
pub fn object_entries(node: &Json) -> Option<Vec<(&String, &Json)>> {
    if has(node, "type") && node.get("type").and_then(Json::as_str) != Some("object") { return None; }
    let properties = node.get("properties")?.as_object()?;
    if properties.is_empty() || properties.keys().any(|key| is_index_key(key)) { return None; }
    Some(properties.iter().collect())
}

fn is_null_type(node: &Json) -> bool { node.is_object() && node.get("type").and_then(Json::as_str) == Some("null") }

/// 🔂️ The single non-null alternative of `type: [T, "null"]` or `anyOf|oneOf: [T, {"type": "null"}]`.
pub fn nullable_of(node: &Json) -> Option<Json> {
    if let Some(Json::Arr(kinds)) = node.get("type") {
        if kinds.iter().any(|kind| kind.as_str() == Some("null")) {
            let rest: Vec<&Json> = kinds.iter().filter(|kind| kind.as_str() != Some("null")).collect();
            if rest.len() != 1 { return None; }
            let mut copy = node.as_object()?.clone();
            copy.remove("type");
            copy.insert("type", rest[0].clone());
            return Some(Json::Obj(copy));
        }
    }
    for key in ["anyOf", "oneOf"] {
        if let Some(Json::Arr(alternatives)) = node.get(key) {
            if alternatives.len() == 2 && alternatives.iter().filter(|alternative| is_null_type(alternative)).count() == 1 {
                let other = alternatives.iter().find(|alternative| !is_null_type(alternative))?;
                return other.is_object().then(|| other.clone());
            }
        }
    }
    None
}

fn string_enum(node: &Json) -> Option<Vec<&str>> {
    node.get("enum")?.as_array()?.iter().map(Json::as_str).collect()
}

const ANNOTATIONS: [&str; 10] = ["description", "title", "default", "examples", "$comment", "deprecated", "readOnly", "writeOnly", "$id", "$schema"];

/// 📊️ A node that states no structure, only annotations: any JSON value.
pub fn is_any(node: &Json) -> bool {
    node.as_object().is_some_and(|map| map.keys().all(|key| ANNOTATIONS.contains(&key.as_str()) || key.starts_with("x-")))
}

fn identifier_of(field: &str) -> Option<String> {
    let name: String = field.chars().map(|character| if character.is_ascii_alphanumeric() || character == '_' { character } else { '_' }).collect();
    if name.is_empty() { None } else if name.starts_with(|first: char| first.is_ascii_digit()) { Some(format!("_{name}")) } else { Some(name) }
}

fn pascal(field: &str) -> String {
    field.split(|character: char| !character.is_ascii_alphanumeric()).filter(|part| !part.is_empty()).map(|part| format!("{}{}", part[..1].to_uppercase(), &part[1..])).collect()
}

fn referenced(node: &Json) -> Option<String> {
    let target = node.get("$ref").map(Json::display)?;
    let last = target.split('/').next_back().unwrap_or("").to_owned();
    is_export_name(&last).then_some(last)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scalar { Text, Integer, Number, Boolean }

fn member_kind(value: &Json) -> Option<Scalar> {
    match value {
        Json::Str(_) => Some(Scalar::Text),
        Json::Bool(_) => Some(Scalar::Boolean),
        Json::Num(number) => Some(if number.is_finite() && number.fract() == 0.0 { Scalar::Integer } else { Scalar::Number }),
        _ => None,
    }
}

fn pinned_kind(node: &Json) -> Option<Scalar> {
    let members: Vec<&Json> = if let Some(constant) = node.get("const") { vec![constant] } else if let Some(Json::Arr(list)) = node.get("enum") { list.iter().collect() } else { return None };
    if members.is_empty() { return None; }
    let kinds: Option<Vec<Scalar>> = members.iter().map(|member| member_kind(member)).collect();
    let kinds = kinds?;
    let first = kinds[0];
    if kinds.iter().all(|kind| *kind == first) { return Some(first); }
    kinds.iter().all(|kind| matches!(kind, Scalar::Integer | Scalar::Number)).then_some(Scalar::Number)
}

fn kind_of(node: &Json) -> Option<String> {
    if let Some(kind) = pinned_kind(node) { return Some(match kind { Scalar::Text => "string", Scalar::Integer => "integer", Scalar::Number => "number", Scalar::Boolean => "boolean" }.to_owned()); }
    match node.get("type") {
        Some(Json::Str(kind)) => Some(kind.clone()),
        None if object_entries(node).is_some() => Some("object".to_owned()),
        _ => None,
    }
}

/// 📄️ True when a name is already declared in the leaf (or is an export of the document) and must not be taken by an auxiliary declaration.
pub type Taken<'a> = &'a dyn Fn(&str) -> bool;

struct Auxiliaries<'a> { claimed: HashSet<String>, texts: Vec<(String, String)>, taken: Taken<'a> }

impl<'a> Auxiliaries<'a> {
    fn new(taken: Taken<'a>, root: &str) -> Self { Auxiliaries { claimed: HashSet::from([root.to_owned()]), texts: Vec::new(), taken } }

    fn claim(&mut self, name: &str) -> bool {
        if self.claimed.contains(name) || (self.taken)(name) { return false; }
        self.claimed.insert(name.to_owned());
        true
    }

    fn put(&mut self, name: &str, text: String) {
        if let Some(slot) = self.texts.iter_mut().find(|(key, _)| key == name) { slot.1 = text; } else { self.texts.push((name.to_owned(), text)); }
    }

    fn scalar(&mut self, name: &str) { if self.claim(name) { self.put(name, format!("scalar {name}\n")); } }

    fn all(&self) -> Vec<&str> { self.texts.iter().map(|(_, text)| text.as_str()).collect() }
}

struct GraphqlType { text: String, nullable: bool }

fn graphql_integer(node: &Json) -> &'static str {
    match node.get("format").and_then(Json::as_str) {
        Some("uint32") => "UInt32",
        Some("uint64") => "UInt64",
        Some("int64") => "Int64",
        _ => {
            let minimum = node.get("minimum").and_then(Json::as_f64);
            let maximum = node.get("maximum").and_then(Json::as_f64);
            if minimum.is_some_and(|low| low >= 0.0) && maximum.is_some_and(|high| high > 2_147_483_647.0 && high <= 4_294_967_295.0) { "UInt32" } else { "Int" }
        }
    }
}

fn required_set(node: &Json) -> HashSet<String> {
    node.get("required").and_then(Json::as_array).map(|list| list.iter().map(Json::display).collect()).unwrap_or_default()
}

fn graphql_object(name: &str, node: &Json, aux: &mut Auxiliaries<'_>) -> Option<String> {
    let entries = object_entries(node)?;
    let required = required_set(node);
    let mut lines = Vec::new();
    let mut names = HashSet::new();
    for (field, shape) in entries {
        let label = identifier_of(field)?;
        if !names.insert(label.clone()) { return None; }
        let rendered = graphql_type(as_dict(shape), name, field, aux);
        lines.push(format!("  {label}: {}{}", rendered.text, if required.contains(field) && !rendered.nullable { "!" } else { "" }));
    }
    Some(format!("type {name} {{\n{}\n}}\n", lines.join("\n")))
}

fn graphql_json(aux: &mut Auxiliaries<'_>) -> GraphqlType {
    aux.scalar("JSON");
    GraphqlType { text: "JSON".to_owned(), nullable: false }
}

fn graphql_type(node: &Json, parent: &str, field: &str, aux: &mut Auxiliaries<'_>) -> GraphqlType {
    if has(node, "$ref") {
        return match referenced(node) { Some(target) => GraphqlType { text: target, nullable: false }, None => graphql_json(aux) };
    }
    if let Some(present) = nullable_of(node) {
        let inner = graphql_type(&present, parent, field, aux);
        return GraphqlType { text: inner.text, nullable: true };
    }
    let kind = kind_of(node);
    match kind.as_deref() {
        Some("integer") => {
            let text = graphql_integer(node);
            if text != "Int" { aux.scalar(text); }
            GraphqlType { text: text.to_owned(), nullable: false }
        }
        Some(scalar @ ("string" | "boolean" | "number")) => GraphqlType { text: match scalar { "string" => "String", "boolean" => "Boolean", _ => "Float" }.to_owned(), nullable: false },
        Some("array") => {
            let Some(items) = node.get("items").filter(|items| items.is_object()) else { return graphql_json(aux) };
            let inner = graphql_type(items, parent, field, aux);
            GraphqlType { text: format!("[{}{}]", inner.text, if inner.nullable { "" } else { "!" }), nullable: false }
        }
        Some("object") if object_entries(node).is_some() => {
            let name = format!("{parent}{}", pascal(field));
            if pascal(field).is_empty() || !aux.claim(&name) { return graphql_json(aux); }
            match graphql_object(&name, node, aux) {
                None => graphql_json(aux),
                Some(text) => { aux.put(&name, text); GraphqlType { text: name, nullable: false } }
            }
        }
        _ => graphql_json(aux),
    }
}

/// 🖌️ The GraphQL declarations of one export: an enum, an object type (with the types of its nested objects in front) or a scalar; `None` only when a property has no GraphQL name.
pub fn render_graphql(name: &str, definition: &Json, taken: Taken<'_>) -> Option<String> {
    if let Some(members) = string_enum(definition) {
        if members.iter().all(|entry| is_identifier_name(entry)) { return Some(format!("enum {name} {{\n{}\n}}\n", members.iter().map(|entry| format!("  {entry}")).collect::<Vec<_>>().join("\n"))); }
        return Some(format!("# 🔤️ {name} is a string domain whose members are not GraphQL names; the JSON Schema enumerates them.\nscalar {name}\n"));
    }
    let mut aux = Auxiliaries::new(taken, name);
    if object_entries(definition).is_some() {
        let text = graphql_object(name, definition, &mut aux)?;
        let mut parts = aux.all();
        parts.push(&text);
        return Some(parts.join("\n"));
    }
    if definition.get("properties").is_some_and(|properties| properties.is_object() && properties.is_filled()) { return None; }
    Some(format!("scalar {name}\n"))
}

struct ProtoType { text: String, repeated: bool, map: bool }

fn bytes() -> ProtoType { ProtoType { text: "bytes".to_owned(), repeated: false, map: false } }

fn single(text: &str) -> ProtoType { ProtoType { text: text.to_owned(), repeated: false, map: false } }

fn proto_message(name: &str, node: &Json, aux: &mut Auxiliaries<'_>) -> Option<String> {
    let entries = object_entries(node)?;
    let required = required_set(node);
    let mut lines = Vec::new();
    let mut names = HashSet::new();
    for (position, (field, shape)) in entries.into_iter().enumerate() {
        let label = identifier_of(&snake(field))?;
        if !names.insert(label.clone()) { return None; }
        let rendered = proto_type(as_dict(shape), name, field, aux);
        let prefix = if rendered.repeated { "repeated " } else if rendered.map || (required.contains(field) && nullable_of(as_dict(shape)).is_none()) { "" } else { "optional " };
        lines.push(format!("  {prefix}{} {label} = {};", rendered.text, position + 1));
    }
    Some(format!("message {name} {{\n{}\n}}\n", lines.join("\n")))
}

fn proto_type(node: &Json, parent: &str, field: &str, aux: &mut Auxiliaries<'_>) -> ProtoType {
    if has(node, "$ref") { return referenced(node).map_or_else(bytes, |target| single(&target)); }
    if let Some(present) = nullable_of(node) {
        let inner = proto_type(&present, parent, field, aux);
        return if inner.repeated || inner.map { bytes() } else { inner };
    }
    let declared = node.get("format").and_then(Json::as_str);
    match kind_of(node).as_deref() {
        Some("string") => single("string"),
        Some("boolean") => single("bool"),
        Some("integer") => single(declared.filter(|format| ["uint32", "uint64", "int32", "int64"].contains(format)).unwrap_or("int64")),
        Some("number") => single(declared.filter(|format| ["double", "float"].contains(format)).unwrap_or("double")),
        Some("array") => {
            let Some(items) = node.get("items").filter(|items| items.is_object() && nullable_of(items).is_none()) else { return bytes() };
            let inner = proto_type(items, parent, field, aux);
            if inner.repeated || inner.map { bytes() } else { ProtoType { text: inner.text, repeated: true, map: false } }
        }
        Some("object") => {
            if object_entries(node).is_some() {
                let name = format!("{parent}{}", pascal(field));
                if pascal(field).is_empty() || !aux.claim(&name) { return bytes(); }
                return match proto_message(&name, node, aux) {
                    None => bytes(),
                    Some(text) => { aux.put(&name, text); single(&name) }
                };
            }
            match node.get("additionalProperties") {
                Some(values) if values.is_object() && !is_any(values) && nullable_of(values).is_none() => {
                    let inner = proto_type(values, parent, field, aux);
                    if inner.repeated || inner.map { bytes() } else { ProtoType { text: format!("map<string, {}>", inner.text), repeated: false, map: true } }
                }
                _ => bytes(),
            }
        }
        _ => bytes(),
    }
}

/// 📨️ The protobuf messages of one export: the message itself (with the messages of its nested objects in front) or, for a value that is no object, a message whose one field carries the value; `None` only when a property has no protobuf name.
pub fn render_proto(name: &str, definition: &Json, taken: Taken<'_>) -> Option<String> {
    let mut aux = Auxiliaries::new(taken, name);
    if object_entries(definition).is_some() {
        let text = proto_message(name, definition, &mut aux)?;
        let mut parts = aux.all();
        parts.push(&text);
        return Some(parts.join("\n"));
    }
    if definition.get("properties").is_some_and(|properties| properties.is_object() && properties.is_filled()) { return None; }
    if string_enum(definition).is_some() { return Some(format!("message {name} {{\n  string value = 1;\n}}\n")); }
    let rendered = proto_type(definition, name, "value", &mut aux);
    let field = if rendered.map { format!("{} entries = 1;", rendered.text) } else { format!("{}{} value = 1;", if rendered.repeated { "repeated " } else { "" }, rendered.text) };
    let tail = format!("message {name} {{\n  {field}\n}}\n");
    let mut parts = aux.all();
    parts.push(&tail);
    Some(parts.join("\n"))
}

//! 🛰️ Renders the protobuf twin of a schema module by extending the framework's type renderer: the file header, one message per record the schema keeps in protobuf, and the state lane of each field as a comment.
//! @see 🛰️protobuf/🟦️.ts

use crate::json::Json;
use crate::model::{aggregate_members, resolve_node, with_integer_formats, without_meta_properties, without_tag, Index, SchemaModule};
use crate::type_render::{render_proto, snake};

/// 📦️ The protobuf package a document id names: `…/s/norm-eurocode/en1990/artifact.json` to `semio.s.norm_eurocode.en1990`.
pub fn proto_package(id: &str) -> String {
    let stripped = strip_origin(id);
    let mut parts: Vec<&str> = stripped.split('/').collect();
    parts.pop();
    let segments = parts.iter().map(|segment| segment.chars().map(|character| if character.is_ascii_alphanumeric() || character == '_' { character } else { '_' }).collect::<String>());
    std::iter::once("semio".to_owned()).chain(segments).collect::<Vec<_>>().join(".")
}

fn strip_origin(id: &str) -> &str {
    let rest = id.strip_prefix("https://").or_else(|| id.strip_prefix("http://"));
    match rest.and_then(|rest| rest.find('/').filter(|at| *at > 0).map(|at| &rest[at + 1..])) { Some(path) => path, None => id }
}

/// 🏷️ True when the schema keeps a record out of protobuf (`x-semio-formats` without `🛰️protobuf`).
pub fn kept_in_protobuf(node: &Json) -> bool {
    node.get("x-semio-formats").and_then(Json::as_array).is_none_or(|formats| formats.iter().any(|format| format.as_str() == Some("🛰️protobuf")))
}

fn nullable_scalar(member: &Json, module: &SchemaModule, index: &Index<'_>) -> Option<&'static str> {
    let alternatives = member.get("anyOf").filter(|value| !matches!(value, Json::Null)).or_else(|| member.get("oneOf"));
    let picked: Option<Json> = match alternatives {
        None => {
            let kind = match member.get("type") { Some(Json::Arr(kinds)) => kinds.iter().find(|kind| kind.as_str() != Some("null")).cloned(), Some(other) => (other.as_str() != Some("null")).then(|| other.clone()), None => None };
            let mut copy = member.as_object().cloned().unwrap_or_default();
            match kind { Some(kind) => copy.insert("type", kind), None => copy.remove("type") }
            Some(Json::Obj(copy))
        }
        Some(list) => list.as_array()?.iter().find(|alternative| alternative.get("type").and_then(Json::as_str) != Some("null")).cloned(),
    };
    let base = picked.map(|picked| resolve_node(&picked, module, index))?;
    if base.get("enum").is_some() { return Some("string"); }
    match base.get("type").and_then(Json::as_str)? {
        "string" => Some("string"),
        "number" => Some("double"),
        "boolean" => Some("bool"),
        "integer" => Some(if base.get("minimum").and_then(Json::as_f64).is_some_and(|low| low >= 0.0) { if base.get("maximum").and_then(Json::as_f64).is_some_and(|high| high <= 4_294_967_295.0) { "uint32" } else { "uint64" } } else { "int64" }),
        _ => None,
    }
}

fn screaming(name: &str) -> String {
    let mut out = String::new();
    let mut pending = false;
    for character in snake(name).chars() {
        if character.is_ascii_alphanumeric() { if pending && !out.is_empty() { out.push('_'); } pending = false; out.push(character); } else { pending = true; }
    }
    out.to_uppercase()
}

fn enum_declaration(name: &str, node: &Json) -> Option<String> {
    if node.get("type").and_then(Json::as_str) != Some("string") { return None; }
    let members: Vec<&str> = node.get("enum")?.as_array()?.iter().map(Json::as_str).collect::<Option<_>>()?;
    if members.is_empty() { return None; }
    let names: Vec<String> = members.iter().map(|member| format!("{}_{}", screaming(name), screaming(member))).collect();
    let unique: std::collections::HashSet<&String> = names.iter().collect();
    if members.iter().any(|member| screaming(member).is_empty()) || unique.len() != names.len() { return None; }
    Some(format!("enum {name} {{\n{}\n}}", names.iter().enumerate().map(|(at, entry)| format!("  {entry} = {at};")).collect::<Vec<_>>().join("\n")))
}

fn aggregate_message(name: &str, members: &[(String, String)]) -> String {
    format!("message {name} {{\n  oneof kind {{\n{}\n  }}\n}}", members.iter().enumerate().map(|(at, (variant, ty))| format!("    {ty} {} = {};", snake(variant), at + 1)).collect::<Vec<_>>().join("\n"))
}

fn field_name(line: &str) -> Option<&str> {
    let body = line.strip_prefix("  ").filter(|rest| !rest.starts_with(' '))?;
    let attempts: Vec<&str> = ["optional ", "repeated "].iter().filter_map(|prefix| body.strip_prefix(prefix)).chain(std::iter::once(body)).collect();
    attempts.into_iter().find_map(|rest| {
        let after = if let Some(map) = rest.strip_prefix("map<") {
            let close = map.find('>').filter(|at| *at > 0)?;
            &map[close + 1..]
        } else {
            let end = rest.find(|character: char| !(character.is_ascii_alphanumeric() || character == '_' || character == '.')).unwrap_or(rest.len());
            if end == 0 { return None; }
            &rest[end..]
        };
        let after = after.strip_prefix(' ')?;
        let end = after.find(|character: char| !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_')).unwrap_or(after.len());
        if end == 0 { return None; }
        let tail = after[end..].strip_prefix(" = ")?.strip_suffix(';')?;
        (!tail.is_empty() && tail.chars().all(|digit| digit.is_ascii_digit())).then(|| &after[..end])
    })
}

fn with_states(message: &str, node: &Json, module: &SchemaModule, index: &Index<'_>) -> String {
    let properties: Vec<(String, Option<String>, Option<&'static str>)> = node.get("properties").and_then(Json::as_object).map(|map| map.iter().map(|(key, member)| (snake(key), member.get("x-semio-state").and_then(Json::as_str).map(str::to_owned), nullable_scalar(member, module, index))).collect()).unwrap_or_default();
    if properties.is_empty() { return message.to_owned(); }
    let mut lines = Vec::new();
    for line in message.split('\n') {
        let entry = field_name(line).and_then(|field| properties.iter().find(|property| property.0 == field));
        let Some((_, state, scalar)) = entry else { lines.push(line.to_owned()); continue };
        let typed = match scalar { Some(scalar) if line.starts_with("  optional bytes ") => line.replacen("optional bytes", &format!("optional {scalar}"), 1), _ => line.to_owned() };
        if let Some(state) = state { lines.push(format!("  // @state {state}")); }
        lines.push(typed);
    }
    lines.join("\n")
}

/// 📝️ The generated protobuf text of one module.
pub fn render_protobuf(module: &SchemaModule, index: &Index<'_>) -> String {
    let root = module.root_name();
    let mut taken: std::collections::HashSet<String> = std::iter::once(root.clone()).chain(module.definitions.keys().cloned()).collect();
    taken.insert(root.clone());
    let entries: Vec<(&str, &Json, bool)> = std::iter::once((root.as_str(), &module.schema, true)).chain(module.definitions.iter().filter(|(_, node)| kept_in_protobuf(node)).map(|(key, node)| (key.as_str(), node, false))).collect();
    let aggregate = aggregate_members(module, index);
    let mut messages: Vec<String> = Vec::new();
    for (name, node, is_root) in entries {
        if let (Some(members), true) = (&aggregate, is_root) {
            messages.push(aggregate_message(name, &members.iter().map(|member| (member.variant.clone(), member.type_name.clone())).collect::<Vec<_>>()));
            for member in members {
                let prepared = with_integer_formats(&without_meta_properties(&without_tag(&member.payload.schema)));
                if let Some(text) = render_proto(&member.type_name, &prepared, &|_| false) { messages.push(with_states(text.trim_end_matches(crate::json::is_space), &member.payload.schema, member.payload, index)); }
            }
            continue;
        }
        if let Some(declared) = enum_declaration(name, node) { messages.push(declared); continue; }
        let prepared = with_integer_formats(&without_meta_properties(node));
        if let Some(text) = render_proto(name, &prepared, &|candidate| taken.contains(candidate) && candidate != name) { messages.push(with_states(text.trim_end_matches(crate::json::is_space), node, module, index)); }
    }
    let mut lines = vec!["syntax = \"proto3\";".to_owned(), format!("package {};", proto_package(&module.id))];
    lines.extend(messages);
    lines.push(String::new());
    lines.join("\n")
}

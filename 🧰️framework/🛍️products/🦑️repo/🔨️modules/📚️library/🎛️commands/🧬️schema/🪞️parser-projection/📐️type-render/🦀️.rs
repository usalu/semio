//! 📐️ Renders one schema export as a GraphQL type, a protobuf message or a TypeScript type, derived from the normative JSON Schema alone.
//! A nested object becomes a named declaration `<Parent><Field>` in GraphQL and protobuf. A form the target language cannot express (a union, a map, a tuple, any value) carries its JSON: the GraphQL scalar `JSON`, the protobuf field `bytes`; the JSON Schema keeps stating the shape.
//! @see ../🟦️.ts
//! @see ../📐️type-render/🟦️.ts

use crate::json_text::{as_dict, is_dict, is_export_name, is_identifier_name, json_string, json_value, snake, str_is, truthy, Dict, Num, Ordered, Value};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

/// 🔎️ The one element schema of an array; a positional (tuple) `items` list has none.
pub fn item_schema(node: &Dict) -> &Dict { as_dict(node.get("items")) }

/// 🧾️ The text `String(value)` gives a schema value.
pub fn js_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Num(Num { big: Some(text), .. }) => text.clone(),
        Value::Num(Num { value, .. }) => crate::json_text::js_number(*value),
        Value::Str(text) => text.clone(),
        Value::Arr(items) => items.iter().map(|item| if matches!(item, Value::Null) { String::new() } else { js_string(item) }).collect::<Vec<_>>().join(","),
        Value::Obj(_) => "[object Object]".to_owned(),
    }
}

fn referenced(node: &Dict) -> Option<String> {
    let text = js_string(node.get("$ref")?);
    let target = text.rsplit('/').next().unwrap_or("").to_owned();
    is_export_name(&target).then_some(target)
}

fn is_null(node: &Value) -> bool { node.dict().is_some_and(|dict| str_is(dict, "type", "null")) }

/// 🔂️ The single non-null alternative of `type: [T, "null"]` or `anyOf|oneOf: [T, {"type": "null"}]`.
pub fn nullable_of(node: &Dict) -> Option<Cow<'_, Dict>> {
    if let Some(Value::Arr(kinds)) = node.get("type") {
        if kinds.iter().any(|kind| kind.is_str("null")) {
            let rest: Vec<&Value> = kinds.iter().filter(|kind| !kind.is_str("null")).collect();
            if rest.len() != 1 { return None; }
            let mut copy = Dict::new();
            for (key, value) in node.js_entries() { if key != "type" { copy.set(key, value.clone()); } }
            copy.set("type", rest[0].clone());
            return Some(Cow::Owned(copy));
        }
    }
    for key in ["anyOf", "oneOf"] {
        if let Some(Value::Arr(alternatives)) = node.get(key) {
            if alternatives.len() == 2 && alternatives.iter().filter(|alternative| is_null(alternative)).count() == 1 {
                return alternatives.iter().find(|alternative| !is_null(alternative)).and_then(Value::dict).map(Cow::Borrowed);
            }
        }
    }
    None
}

fn string_enum(node: &Dict) -> Option<Vec<&str>> {
    match node.get("enum") { Some(Value::Arr(items)) => items.iter().map(Value::string).collect(), _ => None }
}

fn is_scalar(value: &Value) -> bool { matches!(value, Value::Str(_) | Value::Num(_) | Value::Bool(_)) }

fn object_entries(node: &Dict) -> Option<Vec<(&String, &Value)>> {
    if (!str_is(node, "type", "object") && node.has("type")) || !matches!(node.get("properties"), Some(Value::Obj(_))) || !truthy(node.get("properties")) { return None; }
    node.get("properties").and_then(Value::dict).and_then(Dict::ordered_entries)
}

const ANNOTATIONS: [&str; 10] = ["description", "title", "default", "examples", "$comment", "deprecated", "readOnly", "writeOnly", "$id", "$schema"];

/// 📊️ A node that states no structure, only annotations: any JSON value.
pub fn is_any(node: &Dict) -> bool { node.entries().iter().all(|(key, _)| ANNOTATIONS.contains(&key.as_str()) || key.starts_with("x-")) }

fn identifier_of(field: &str) -> Option<String> {
    let name: String = field.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
    if name.is_empty() { None } else if name.starts_with(|c: char| c.is_ascii_digit()) { Some(format!("_{name}")) } else { Some(name) }
}

fn pascal(field: &str) -> String {
    field.split(|c: char| !c.is_ascii_alphanumeric()).filter(|part| !part.is_empty()).map(|part| format!("{}{}", part[..1].to_uppercase(), &part[1..])).collect()
}

fn member_kind(value: &Value) -> Option<&'static str> {
    match value {
        Value::Str(_) => Some("string"),
        Value::Bool(_) => Some("boolean"),
        Value::Num(Num { big: Some(_), .. }) => Some("integer"),
        Value::Num(Num { value, .. }) => Some(if value.is_finite() && value.fract() == 0.0 { "integer" } else { "number" }),
        _ => None,
    }
}

fn pinned_kind(node: &Dict) -> Option<&'static str> {
    let single;
    let members: &[Value] = if let Some(value) = node.get("const") { single = [value.clone()]; &single } else if let Some(Value::Arr(items)) = node.get("enum") { items } else { return None };
    if members.is_empty() { return None; }
    let kinds: Vec<Option<&'static str>> = members.iter().map(member_kind).collect();
    if kinds.iter().any(Option::is_none) { return None; }
    let unique: HashSet<&str> = kinds.iter().flatten().copied().collect();
    if unique.len() == 1 { return unique.into_iter().next(); }
    if unique.iter().all(|kind| *kind == "integer" || *kind == "number") { Some("number") } else { None }
}

fn kind_of(node: &Dict) -> Option<String> {
    if let Some(kind) = pinned_kind(node) { return Some(kind.to_owned()); }
    match node.get("type") { Some(Value::Str(kind)) => Some(kind.clone()), _ => if !node.has("type") && object_entries(node).is_some() { Some("object".to_owned()) } else { None } }
}

/// 📄️ True when a name is already declared in the leaf (or is an export of the document) and must not be taken by an auxiliary declaration.
pub type Taken<'a> = &'a dyn Fn(&str) -> bool;

struct Auxiliaries<'a> { claimed: HashSet<String>, texts: Ordered<String>, taken: Taken<'a> }

impl<'a> Auxiliaries<'a> {
    fn new(taken: Taken<'a>, root: &str) -> Self { Auxiliaries { claimed: std::iter::once(root.to_owned()).collect(), texts: Ordered::new(), taken } }
    fn claim(&mut self, name: &str) -> bool {
        if self.claimed.contains(name) || (self.taken)(name) { return false; }
        self.claimed.insert(name.to_owned());
        true
    }
    fn put(&mut self, name: &str, text: String) { self.texts.insert(name, text); }
    fn scalar(&mut self, name: &str) { if self.claim(name) { self.put(name, format!("scalar {name}\n")); } }
    fn all(&self) -> Vec<String> { self.texts.iter().map(|(_, text)| text.clone()).collect() }
}

struct GraphqlType { text: String, nullable: bool }

fn graphql_integer(node: &Dict) -> &'static str {
    match node.get("format").and_then(Value::string) {
        Some("uint32") => return "UInt32",
        Some("uint64") => return "UInt64",
        Some("int64") => return "Int64",
        _ => {}
    }
    match (node.get("minimum").and_then(Value::number), node.get("maximum").and_then(Value::number)) { (Some(minimum), Some(maximum)) if minimum >= 0.0 && maximum > 2_147_483_647.0 && maximum <= 4_294_967_295.0 => "UInt32", _ => "Int" }
}

fn required_set(node: &Dict) -> HashSet<&str> { match node.get("required") { Some(Value::Arr(items)) => items.iter().filter_map(Value::string).collect(), _ => HashSet::new() } }

fn graphql_object(name: &str, node: &Dict, aux: &mut Auxiliaries<'_>) -> Option<String> {
    let entries = object_entries(node)?;
    let required = required_set(node);
    let mut lines = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    for (field, shape) in entries {
        let label = identifier_of(field)?;
        if !names.insert(label.clone()) { return None; }
        let rendered = graphql_type(as_dict(Some(shape)), name, field, aux);
        lines.push(format!("  {label}: {}{}", rendered.text, if required.contains(field.as_str()) && !rendered.nullable { "!" } else { "" }));
    }
    Some(format!("type {name} {{\n{}\n}}\n", lines.join("\n")))
}

fn graphql_json(aux: &mut Auxiliaries<'_>) -> GraphqlType { aux.scalar("JSON"); GraphqlType { text: "JSON".to_owned(), nullable: false } }

fn graphql_type(node: &Dict, parent: &str, field: &str, aux: &mut Auxiliaries<'_>) -> GraphqlType {
    if node.has("$ref") { return match referenced(node) { None => graphql_json(aux), Some(target) => GraphqlType { text: target, nullable: false } }; }
    if let Some(present) = nullable_of(node) { return GraphqlType { nullable: true, ..graphql_type(&present, parent, field, aux) }; }
    let kind = kind_of(node);
    match kind.as_deref() {
        Some("integer") => {
            let text = graphql_integer(node);
            if text != "Int" { aux.scalar(text); }
            GraphqlType { text: text.to_owned(), nullable: false }
        }
        Some("string") => GraphqlType { text: "String".to_owned(), nullable: false },
        Some("boolean") => GraphqlType { text: "Boolean".to_owned(), nullable: false },
        Some("number") => GraphqlType { text: "Float".to_owned(), nullable: false },
        Some("array") => {
            let Some(Value::Obj(items)) = node.get("items") else { return graphql_json(aux) };
            let inner = graphql_type(items, parent, field, aux);
            GraphqlType { text: format!("[{}{}]", inner.text, if inner.nullable { "" } else { "!" }), nullable: false }
        }
        Some("object") if object_entries(node).is_some() => {
            let name = format!("{parent}{}", pascal(field));
            if pascal(field).is_empty() || !aux.claim(&name) { return graphql_json(aux); }
            let Some(text) = graphql_object(&name, node, aux) else { return graphql_json(aux) };
            aux.put(&name, text);
            GraphqlType { text: name, nullable: false }
        }
        _ => graphql_json(aux),
    }
}

/// 🖌️ The GraphQL declarations of one export: an enum, an object type (with the types of its nested objects in front) or a scalar. `None` only when a property has no GraphQL name.
pub fn render_graphql(name: &str, definition: &Dict, taken: Taken<'_>) -> Option<String> {
    if let Some(members) = string_enum(definition) {
        if members.iter().all(|entry| is_identifier_name(entry)) { return Some(format!("enum {name} {{\n{}\n}}\n", members.iter().map(|entry| format!("  {entry}")).collect::<Vec<_>>().join("\n"))); }
        return Some(format!("# 🔤️ {name} is a string domain whose members are not GraphQL names; the JSON Schema enumerates them.\nscalar {name}\n"));
    }
    let mut aux = Auxiliaries::new(taken, name);
    if object_entries(definition).is_some() {
        let text = graphql_object(name, definition, &mut aux)?;
        let mut all = aux.all();
        all.push(text);
        return Some(all.join("\n"));
    }
    if matches!(definition.get("properties"), Some(Value::Obj(_))) && truthy(definition.get("properties")) { return None; }
    Some(format!("scalar {name}\n"))
}

struct ProtoType { text: String, repeated: bool, map: bool }

fn bytes() -> ProtoType { ProtoType { text: "bytes".to_owned(), repeated: false, map: false } }

fn single(text: &str) -> ProtoType { ProtoType { text: text.to_owned(), repeated: false, map: false } }

fn proto_message(name: &str, node: &Dict, aux: &mut Auxiliaries<'_>) -> Option<String> {
    let entries = object_entries(node)?;
    let required = required_set(node);
    let mut lines = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    let mut index = 1;
    for (field, shape) in entries {
        let label = identifier_of(&snake(field))?;
        if !names.insert(label.clone()) { return None; }
        let shape = as_dict(Some(shape));
        let rendered = proto_type(shape, name, field, aux);
        let prefix = if rendered.repeated { "repeated " } else if rendered.map { "" } else if required.contains(field.as_str()) && nullable_of(shape).is_none() { "" } else { "optional " };
        lines.push(format!("  {prefix}{} {label} = {index};", rendered.text));
        index += 1;
    }
    Some(format!("message {name} {{\n{}\n}}\n", lines.join("\n")))
}

fn proto_type(node: &Dict, parent: &str, field: &str, aux: &mut Auxiliaries<'_>) -> ProtoType {
    if node.has("$ref") { return referenced(node).map_or_else(bytes, |target| single(&target)); }
    if let Some(present) = nullable_of(node) {
        let inner = proto_type(&present, parent, field, aux);
        return if inner.repeated || inner.map { bytes() } else { inner };
    }
    let kind = kind_of(node);
    let declared = node.get("format").and_then(Value::string);
    match kind.as_deref() {
        Some("string") => single("string"),
        Some("boolean") => single("bool"),
        Some("integer") => single(match declared { Some(format @ ("uint32" | "uint64" | "int32" | "int64")) => format, _ => "int64" }),
        Some("number") => single(match declared { Some(format @ ("double" | "float")) => format, _ => "double" }),
        Some("array") => {
            let Some(Value::Obj(items)) = node.get("items") else { return bytes() };
            if nullable_of(items).is_some() { return bytes(); }
            let inner = proto_type(items, parent, field, aux);
            if inner.repeated || inner.map { bytes() } else { ProtoType { text: inner.text, repeated: true, map: false } }
        }
        Some("object") => {
            if object_entries(node).is_some() {
                let name = format!("{parent}{}", pascal(field));
                if pascal(field).is_empty() || !aux.claim(&name) { return bytes(); }
                let Some(text) = proto_message(&name, node, aux) else { return bytes() };
                aux.put(&name, text);
                return single(&name);
            }
            if let Some(Value::Obj(values)) = node.get("additionalProperties") {
                if !is_any(values) && nullable_of(values).is_none() {
                    let inner = proto_type(values, parent, field, aux);
                    return if inner.repeated || inner.map { bytes() } else { ProtoType { text: format!("map<string, {}>", inner.text), repeated: false, map: true } };
                }
            }
            bytes()
        }
        _ => bytes(),
    }
}

/// 📨️ The protobuf messages of one export: the message itself (with the messages of its nested objects in front) or, for a value that is no object, a message whose one field carries the value. `None` only when a property has no protobuf name.
pub fn render_proto(name: &str, definition: &Dict, taken: Taken<'_>) -> Option<String> {
    let mut aux = Auxiliaries::new(taken, name);
    if object_entries(definition).is_some() {
        let text = proto_message(name, definition, &mut aux)?;
        let mut all = aux.all();
        all.push(text);
        return Some(all.join("\n"));
    }
    if matches!(definition.get("properties"), Some(Value::Obj(_))) && truthy(definition.get("properties")) { return None; }
    if string_enum(definition).is_some() { return Some(format!("message {name} {{\n  string value = 1;\n}}\n")); }
    let rendered = proto_type(definition, name, "value", &mut aux);
    let field = if rendered.map { format!("{} entries = 1;", rendered.text) } else { format!("{}{} value = 1;", if rendered.repeated { "repeated " } else { "" }, rendered.text) };
    let mut all = aux.all();
    all.push(format!("message {name} {{\n  {field}\n}}\n"));
    Some(all.join("\n"))
}

fn splits_at_top(text: &str, operator: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let operator: Vec<char> = operator.chars().collect();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if let Some(open) = quote {
            if c == '\\' { at += 1; } else if c == open { quote = None; }
        } else if c == '"' || c == '\'' || c == '`' { quote = Some(c); }
        else if "([{<".contains(c) { depth += 1; }
        else if ")]}>".contains(c) && !(c == '>' && at > 0 && chars[at - 1] == '=') { depth -= 1; }
        else if depth == 0 && chars[at..].starts_with(&operator) { return true; }
        at += 1;
    }
    false
}

fn group(text: &str) -> String { if text.starts_with("readonly ") || splits_at_top(text, " | ") || splits_at_top(text, " & ") { format!("({text})") } else { text.to_owned() } }

fn property_name(field: &str) -> String { if is_identifier_name(field) { field.to_owned() } else { json_string(field, false) } }

/// 🧭️ How the TypeScript type of a reference outside the plain export names is found: the type text, or the node to render in the scope of the document that states it.
pub enum TypeResolution { Text(String), Node { node: Dict, scope: Rc<dyn TypeScope> } }

/// ⌨️ The references one document's types can follow (a whole document, a pointer into this or another document); without a scope only a reference to an export name has a type.
pub trait TypeScope {
    /// 🔎️ What a reference resolves to.
    fn resolve(&self, reference: &str) -> Option<TypeResolution>;
}

thread_local! { static FOLLOWING: Cell<usize> = const { Cell::new(0) }; }

const MAX_FOLLOWED: usize = 12;

fn ts_fields(node: &Dict, scope: Option<&dyn TypeScope>) -> Option<Vec<String>> {
    let entries = object_entries(node)?;
    let required = required_set(node);
    let mut lines = Vec::new();
    for (field, shape) in entries {
        let rendered = ts_type(as_dict(Some(shape)), scope)?;
        lines.push(format!("readonly {}{}: {rendered}", property_name(field), if required.contains(field.as_str()) { "" } else { "?" }));
    }
    Some(lines)
}

fn const_type(value: &Value) -> Option<String> {
    match value {
        Value::Null => Some("null".to_owned()),
        Value::Arr(items) => { let parts: Option<Vec<String>> = items.iter().map(const_type).collect(); parts.map(|parts| format!("readonly [{}]", parts.join(", "))) }
        Value::Obj(dict) => {
            let parts: Option<Vec<String>> = dict.js_entries().into_iter().map(|(key, member)| const_type(member).map(|rendered| format!("readonly {}: {rendered}", property_name(key)))).collect();
            parts.map(|parts| format!("{{ {} }}", parts.join("; ")))
        }
        scalar if is_scalar(scalar) => Some(json_value(scalar, false)),
        _ => None,
    }
}

fn with_type(node: &Dict, kind: Value) -> Dict {
    let mut copy = node.clone();
    copy.set("type", kind);
    copy
}

fn all_defined(parts: Vec<Option<String>>) -> Option<Vec<String>> { parts.into_iter().collect() }

/// 📜️ The TypeScript type text of one schema node, or `None` when it has no plain form: a reference nothing resolves, or a nested object with a property that has no plain form.
pub fn ts_type(node: &Dict, scope: Option<&dyn TypeScope>) -> Option<String> {
    if node.has("$ref") {
        let (Some(scope), Some(Value::Str(reference))) = (scope, node.get("$ref")) else { return referenced(node) };
        return match scope.resolve(reference)? {
            TypeResolution::Text(text) => Some(text),
            TypeResolution::Node { node, scope } => {
                if FOLLOWING.with(Cell::get) >= MAX_FOLLOWED { return None; }
                FOLLOWING.with(|count| count.set(count.get() + 1));
                let rendered = ts_type(&node, Some(&*scope));
                FOLLOWING.with(|count| count.set(count.get() - 1));
                rendered
            }
        };
    }
    if let Some(nullable) = nullable_of(node) {
        let inner = ts_type(&nullable, scope).filter(|text| !text.is_empty());
        return inner.map(|text| format!("{text} | null"));
    }
    if let Some(members) = string_enum(node) { return Some(members.iter().map(|entry| json_string(entry, false)).collect::<Vec<_>>().join(" | ")); }
    if let Some(constant) = node.get("const") { return const_type(constant); }
    if let Some(Value::Arr(items)) = node.get("enum") { if !items.is_empty() && items.iter().all(is_scalar) { return Some(items.iter().map(|entry| json_value(entry, false)).collect::<Vec<_>>().join(" | ")); } }
    let kind = node.get("type");
    let Some(kind) = kind else {
        for key in ["oneOf", "anyOf"] {
            if let Some(Value::Arr(alternatives)) = node.get(key) {
                if !alternatives.is_empty() {
                    let parts = all_defined(alternatives.iter().map(|alternative| alternative.dict().and_then(|dict| ts_type(dict, scope))).collect())?;
                    return Some(parts.join(" | "));
                }
            }
        }
        if let Some(Value::Arr(parts)) = node.get("allOf") {
            if !parts.is_empty() {
                let rendered = all_defined(parts.iter().map(|part| part.dict().and_then(|dict| ts_type(dict, scope))).collect())?;
                return Some(rendered.iter().map(|part| group(part)).collect::<Vec<_>>().join(" & "));
            }
        }
        if matches!(node.get("properties"), Some(Value::Obj(_))) && truthy(node.get("properties")) { return ts_type(&with_type(node, Value::Str("object".to_owned())), scope); }
        return if is_any(node) { Some("unknown".to_owned()) } else { None };
    };
    match kind {
        Value::Arr(kinds) => {
            let parts = all_defined(kinds.iter().map(|entry| if matches!(entry, Value::Str(_)) { ts_type(&with_type(node, entry.clone()), scope) } else { None }).collect())?;
            Some(parts.join(" | "))
        }
        Value::Str(kind) => match kind.as_str() {
            "null" => Some("null".to_owned()),
            "string" => Some("string".to_owned()),
            "boolean" => Some("boolean".to_owned()),
            "integer" | "number" => Some("number".to_owned()),
            "array" => {
                if let Some(Value::Arr(items)) = node.get("items") {
                    let parts = all_defined(items.iter().map(|member| member.dict().and_then(|dict| ts_type(dict, scope))).collect())?;
                    return Some(format!("readonly [{}]", parts.join(", ")));
                }
                let inner = ts_type(item_schema(node), scope).filter(|text| !text.is_empty())?;
                Some(format!("readonly {}[]", group(&inner)))
            }
            "object" => {
                if !truthy(node.get("properties")) {
                    let inner = match node.get("additionalProperties") { Some(Value::Obj(values)) if !is_any(values) => ts_type(values, scope), _ => None };
                    return Some(match inner { Some(text) if !text.is_empty() => format!("Readonly<Record<string, {text}>>"), _ => "Readonly<Record<string, unknown>>".to_owned() });
                }
                let fields = ts_fields(node, scope)?;
                Some(format!("{{ {} }}", fields.join("; ")))
            }
            _ => None,
        },
        _ => None,
    }
}

/// 📤️ An exported TypeScript interface or alias for one export, or `None` when the schema has no plain form.
pub fn render_ts_type(name: &str, definition: &Dict, scope: Option<&dyn TypeScope>) -> Option<String> {
    if let Some(fields) = ts_fields(definition, scope) { return Some(format!("export interface {name} {{\n{}\n}}\n", fields.iter().map(|line| format!("  {line};")).collect::<Vec<_>>().join("\n"))); }
    let inline = ts_type(definition, scope).filter(|text| !text.is_empty())?;
    Some(format!("export type {name} = {inline};\n"))
}

/// 🔣️ An object value, when the value is one (a convenience for callers that hold optional values).
pub fn dict_of(value: Option<&Value>) -> Option<&Dict> { is_dict(value) }

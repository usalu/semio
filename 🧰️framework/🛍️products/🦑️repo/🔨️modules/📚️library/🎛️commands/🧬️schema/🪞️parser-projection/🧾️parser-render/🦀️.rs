//! 🧾️ Renders one schema export as a typed `parse<Export>` function: the expression for every schema form, the callees it needs and the source it reads its declared types from.
//! @see ../🟦️.ts
//! @see ../🧾️parser-render/🟦️.ts

use crate::declared_types::{alias_members, alias_text, alias_variants, declared_types, defines_parser, imports_parser, instantiates_generic, member_types, normalize_type, reexported_binding, split_top, union_members};
use crate::documents::{paths, SourceStore};
use crate::json_text::{as_dict, is_bare_type_name, is_export_name, is_dict, json_string, json_value, key_text, regex, str_is, truthy, Dict, Num, Ordered, Value};
use crate::type_render::{is_any, nullable_of};
use semio_framework_hash::sha256_hex;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// 🧭️ One schema document's TypeScript leaf and the exports it states, addressed by the document's `$id` and by its file (`file:<absolute path>`); `root` is the export a reference to the whole document names.
#[derive(Debug)]
pub struct Owner { pub ts: String, pub exports: HashSet<String>, pub root: Option<String>, pub shared: bool, pub document: Option<Rc<Dict>>, pub specifier: Option<String> }

/// 🗂️ Every owner by `$id` and by `file:<absolute path>`.
pub type OwnerIndex = HashMap<String, Rc<Owner>>;

/// 🔗️ A parser named by the file that declares it.
pub type ParserKey = String;

/// 🗝️ The key of parser `name` declared (or promised) in `owner`.
pub fn parser_key(owner: &str, name: &str) -> ParserKey { format!("{owner}\u{0}{name}") }

/// 〽️ The owner and the name a parser key addresses.
pub fn parser_key_parts(key: &str) -> (&str, &str) { key.split_once('\u{0}').unwrap_or(("", key)) }

/// 🏫️ What one parser rendering needs from its surroundings, and what it learned about its callees.
pub struct Context<'a> {
    /// 📞️ The parsers of this file the rendered parser calls.
    pub local: RefCell<HashSet<String>>,
    /// 🪞️ The export being rendered.
    pub self_name: RefCell<Option<String>>,
    /// 🔒️ The guard prefix.
    pub helper: &'a str,
    /// 🆔️ The `$id` of the document rendered.
    pub document_id: Option<String>,
    /// 🗂️ Every owner by `$id` and by file.
    pub index: &'a OwnerIndex,
    /// 🎯️ The leaf the parser is written to.
    pub target: String,
    /// 👥️ The leaves of the sibling facets of the module.
    pub siblings: &'a [String],
    /// 📚️ The leaf sources of the run.
    pub sources: &'a SourceStore,
    /// 🤝️ The parsers that will exist after this pass.
    pub promised: &'a HashSet<ParserKey>,
    /// 🚪️ Whether `additionalProperties: false` is refused.
    pub closed: bool,
    /// 📄️ The document rendered.
    pub document: Option<Rc<Dict>>,
    /// 🛡️ The names the receiving schema reserves.
    pub reserved: Rc<HashSet<String>>,
    /// 🔁️ The pointers being resolved, against cycles.
    pub resolving: Rc<RefCell<HashSet<String>>>,
    /// 🌐️ The parsers of other leaves the rendered parser calls, with the binding used.
    pub foreign: Rc<RefCell<Ordered<String>>>,
    /// ↪️ The owner whose document a view reads.
    pub redirect: Option<Rc<Owner>>,
    /// 📥️ The leaf that receives the parser.
    pub receiver: String,
}

impl<'a> Context<'a> {
    /// 🆕️ The context of one parser rendering.
    #[allow(clippy::too_many_arguments)]
    pub fn new(helper: &'a str, document_id: Option<String>, index: &'a OwnerIndex, target: &str, siblings: &'a [String], sources: &'a SourceStore, promised: &'a HashSet<ParserKey>, closed: bool, document: Option<Rc<Dict>>, reserved: Option<Rc<HashSet<String>>>) -> Context<'a> {
        let reserved = reserved.unwrap_or_else(|| Rc::new(document_id.as_deref().and_then(|id| index.get(id)).map(|owner| owner.exports.clone()).unwrap_or_default()));
        Context { local: RefCell::new(HashSet::new()), self_name: RefCell::new(None), helper, document_id, index, target: target.to_owned(), siblings, sources, promised, closed, document, reserved, resolving: Rc::new(RefCell::new(HashSet::new())), foreign: Rc::new(RefCell::new(Ordered::new())), redirect: None, receiver: target.to_owned() }
    }

    /// 👁️ The context in which the nodes of another document are rendered: it reads that document, names its parsers as imports of the referring leaf, and shares the callees and the cycle guard of this one.
    pub fn view_of(&self, owner: &Rc<Owner>, document: Option<Rc<Dict>>) -> Context<'a> {
        Context {
            local: RefCell::new(HashSet::new()), self_name: RefCell::new(None), helper: self.helper, document_id: document.as_ref().and_then(|doc| doc.get("$id")).and_then(Value::string).map(str::to_owned), index: self.index, target: owner.ts.clone(), siblings: &[], sources: self.sources, promised: self.promised,
            closed: self.closed, document, reserved: self.reserved.clone(), resolving: self.resolving.clone(), foreign: self.foreign.clone(), redirect: Some(owner.clone()), receiver: self.receiver.clone(),
        }
    }

    /// 📖️ The text of the leaf.
    pub fn own(&self) -> Rc<str> { self.sources.read(&self.target) }

    /// 📜️ The text of the leaf's module tree.
    pub fn declared(&self) -> Rc<str> { self.sources.declarations(&self.target) }
}

fn locate_parser(name: &str, context: &Context<'_>) -> Option<String> {
    let own = context.own();
    if defines_parser(&own, name) || imports_parser(&own, name) || context.promised.contains(&parser_key(&context.target, name)) {
        context.local.borrow_mut().insert(name.to_owned());
        return Some(name.to_owned());
    }
    for sibling in context.siblings {
        if *sibling != context.target && (defines_parser(&context.sources.read(sibling), name) || context.promised.contains(&parser_key(sibling, name))) {
            context.foreign.borrow_mut().insert(&parser_key(sibling, name), format!("parse{name}"));
            return Some(name.to_owned());
        }
    }
    None
}

fn callee_of(name: &str, context: &Context<'_>) -> String { reexported_binding(&context.own(), &format!("parse{name}")).unwrap_or_else(|| format!("parse{name}")) }

fn decode_uri_component(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let piece = text.get(at + 1..at + 3)?;
            if !piece.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
            out.push(u8::from_str_radix(piece, 16).ok()?);
            at += 3;
        } else { out.push(bytes[at]); at += 1; }
    }
    String::from_utf8(out).ok()
}

/// 🔎️ The document a reference addresses: by `$id`, or, for a relative file reference, by the file it resolves to from the folder of the leaf that refers to it.
pub fn find_owner(index: &OwnerIndex, document: &str, leaf: &str) -> Option<Rc<Owner>> {
    let found = index.get(document);
    if found.is_some() || regex(r"^[A-Za-z][A-Za-z0-9+.-]*:", "u").is_match(document) { return found.cloned(); }
    let decoded = decode_uri_component(document)?;
    index.get(&format!("file:{}", paths::resolve(&paths::dirname(leaf), &decoded))).cloned()
}

fn owner_of(document: &str, context: &Context<'_>) -> Option<Rc<Owner>> { find_owner(context.index, document, &context.target) }

fn js_index(key: &str) -> Option<usize> {
    let trimmed = crate::json_text::trim(key);
    let number: f64 = if trimmed.is_empty() { 0.0 } else if let Some(hex) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) { u64::from_str_radix(hex, 16).ok()? as f64 }
        else if trimmed.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) { trimmed.parse().ok()? } else { return None };
    (number.fract() == 0.0 && number >= 0.0 && number < 4_294_967_295.0).then_some(number as usize)
}

/// 📍️ The node a JSON pointer addresses inside `document`, or `None`.
pub fn pointed_document<'d>(pointer: &str, document: &'d Dict) -> Option<&'d Dict> {
    let segments: Vec<&str> = pointer.split('/').skip(1).collect();
    if segments.is_empty() { return Some(document); }
    let mut node: Option<&Value> = None;
    for (position, segment) in segments.iter().enumerate() {
        let key = decode_uri_component(segment)?.replace("~1", "/").replace("~0", "~");
        node = if position == 0 { document.get(&key) } else { match node { Some(Value::Obj(dict)) => dict.get(&key), Some(Value::Arr(items)) => js_index(&key).and_then(|at| items.get(at)), _ => None } };
    }
    node.and_then(Value::dict)
}

fn foreign_parser_binding(owner: &Owner, name: &str, context: &Context<'_>) -> String {
    let local = context.reserved.contains(name) || context.promised.contains(&parser_key(&context.receiver, name)) || defines_parser(&context.sources.read(&context.receiver), name);
    if owner.ts == context.receiver || !local { return format!("parse{name}"); }
    let origin = owner.specifier.clone().unwrap_or_else(|| paths::relative(&paths::dirname(&context.receiver), &owner.ts).replace('\\', "/"));
    format!("parse{name}${}", sha256_hex(origin.as_bytes()))
}

fn at_text(path: &str) -> String { format!("`{path}`") }

fn reference_call(reference: &str, access: &str, at: &str, context: &Context<'_>, path: &str, depth: usize) -> Option<String> {
    let (document, pointer) = match reference.find('#') { Some(hash) => (&reference[..hash], &reference[hash + 1..]), None => (reference, "") };
    let same = document.is_empty() || context.document_id.as_deref() == Some(document);
    let owner = if same { context.redirect.clone() } else { owner_of(document, context) };
    if !same && owner.is_none() { return None; }
    let target: Option<String> = if pointer.is_empty() { owner.as_ref().and_then(|owner| owner.root.clone()) } else { Some(pointer.rsplit('/').next().unwrap_or("").to_owned()) };
    let signature = match (&owner, &target) {
        (Some(owner), Some(target)) if owner.shared && is_export_name(target) => regex(&format!(r"export function parse{target}\(value: unknown(, at\b)?"), "u").find_at(&context.sources.read(&owner.ts), 0),
        _ => None,
    };
    let callable = owner.as_ref().is_none_or(|owner| !owner.shared || (owner.specifier.is_some() && signature.is_some()));
    let exported = target.as_deref().is_some_and(is_export_name) && owner.as_ref().is_none_or(|owner| owner.exports.contains(target.as_deref().unwrap_or(""))) && callable;
    if pointer.starts_with('/') && !exported {
        let own_view;
        let redirected = match (&owner, &context.redirect) { (Some(a), Some(b)) => Rc::ptr_eq(a, b), _ => false };
        let view: &Context<'_> = if owner.is_none() || redirected { context } else { own_view = context.view_of(owner.as_ref()?, owner.as_ref()?.document.clone()); &own_view };
        let node = pointed_document(pointer, view.document.as_deref()?)?;
        let key = format!("{}{pointer}", view.target);
        if context.resolving.borrow().contains(&key) { return None; }
        context.resolving.borrow_mut().insert(key.clone());
        let result = parser_expression(node, access, path, view, depth, None);
        context.resolving.borrow_mut().remove(&key);
        return result;
    }
    let target = target.filter(|name| is_export_name(name))?;
    let arguments = match (&owner, &signature) { (Some(owner), Some(found)) if owner.shared && found.groups.get(1).copied().flatten().is_none() => access.to_owned(), _ => format!("{access}, {at}") };
    let callee = match &owner {
        Some(owner) => {
            if !owner.exports.contains(&target) { return None; }
            let binding = foreign_parser_binding(owner, &target, context);
            let key = parser_key(&owner.ts, &target);
            context.foreign.borrow_mut().insert(&key, binding.clone());
            binding
        }
        None => { context.local.borrow_mut().insert(target.clone()); callee_of(&target, context) }
    };
    Some(format!("{callee}({arguments})"))
}

/// 📏️ The schema's own bounds, passed to the guard so the parser refuses what the schema refuses.
pub fn bounds_text(node: &Dict, keys: &[&str]) -> String {
    let mut stated = Dict::new();
    for key in keys { if let Some(value @ (Value::Num(_) | Value::Str(_))) = node.get(key) { stated.set(key, value.clone()); } }
    if stated.is_empty() { String::new() } else { format!(", {}", json_value(&Value::Obj(stated), false)) }
}

fn opaque(node: &Dict) -> bool {
    !node.has("$ref") && ((str_is(node, "type", "object") && !truthy(node.get("properties")) && is_dict(node.get("additionalProperties")).is_none() && !matches!(node.get("additionalProperties"), Some(Value::Bool(false)))) || (str_is(node, "type", "array") && !truthy(node.get("items"))))
}

fn key_list(keys: &[&str]) -> String { format!("[{}]", keys.iter().map(|key| json_string(key, false)).collect::<Vec<_>>().join(", ")) }

fn property_keys(node: &Dict) -> Vec<&str> { as_dict(node.get("properties")).js_entries().into_iter().map(|(key, _)| key.as_str()).collect() }

fn closed_read(node: &Dict, read: &str, at: &str, keys: &[&str], context: &Context<'_>) -> Option<String> {
    if !context.closed || !matches!(node.get("additionalProperties"), Some(Value::Bool(false))) { return Some(read.to_owned()); }
    if node.has("patternProperties") { None } else { Some(format!("{}Closed({read}, {at}, {})", context.helper, key_list(keys))) }
}

fn exact_items(count: usize) -> String { format!(", {{\"minItems\": {count}, \"maxItems\": {count}}}") }

const MAX_TUPLE: f64 = 16.0;

fn fixed_count(node: &Dict) -> Option<usize> {
    let (minimum, maximum) = (node.get("minItems").and_then(Value::number)?, node.get("maxItems").and_then(Value::number)?);
    (minimum == maximum && (1.0..=MAX_TUPLE).contains(&minimum) && minimum.fract() == 0.0).then_some(minimum as usize)
}

fn fixed_items(node: &Dict) -> bool { matches!(node.get("items"), Some(Value::Obj(_))) && truthy(node.get("items")) && fixed_count(node).is_some() }

fn item_bindings(depth: usize) -> (String, String) { if depth == 0 { ("item".to_owned(), "index".to_owned()) } else { (format!("item{depth}"), format!("index{depth}")) } }

fn strip_quotes(text: &str) -> &str { text.trim_matches(|c| c == '\'' || c == '"') }

fn typed_expression(raw: &str, access: &str, path: &str, context: &Context<'_>, depth: usize) -> Option<String> {
    let helper = context.helper;
    let at = at_text(path);
    let text = normalize_type(raw);
    match text.as_str() {
        "number" => return Some(format!("{helper}Number({access}, {at})")),
        "string" => return Some(format!("{helper}String({access}, {at})")),
        "boolean" => return Some(format!("{helper}Boolean({access}, {at})")),
        _ => {}
    }
    if text.starts_with('[') && text.ends_with(']') {
        let members = split_top(&text[1..text.len() - 1]);
        let items = format!("items{depth}");
        let elements: Vec<Option<String>> = members.iter().enumerate().map(|(index, member)| typed_expression(member, &format!("{items}[{index}]"), &format!("{path}[{index}]"), context, depth + 1)).collect();
        if members.is_empty() || elements.iter().any(Option::is_none) { return None; }
        return Some(format!("(({items}) => [{}])({helper}Array({access}, {at}{}))", elements.into_iter().flatten().collect::<Vec<_>>().join(", "), exact_items(members.len())));
    }
    if let Some(inner) = text.strip_suffix("[]") {
        let (item, index) = item_bindings(depth);
        let element = typed_expression(inner, &item, &format!("{path}[${{{index}}}]"), context, depth + 1)?;
        return Some(format!("{helper}Array({access}, {at}).map(({item}, {index}) => {element})"));
    }
    if context.self_name.borrow().as_deref() == Some(text.as_str()) && access == "value" { return None; }
    if is_bare_type_name(&text) { return locate_parser(&text, context).map(|_| format!("{}({access}, {at})", callee_of(&text, context))); }
    None
}

fn default_text(shape: &Dict, nullable: bool) -> Option<String> {
    match shape.get("default")? {
        Value::Null => nullable.then(|| "null".to_owned()),
        value @ (Value::Str(_) | Value::Bool(_) | Value::Arr(_) | Value::Obj(_)) => Some(json_value(value, false)),
        value @ Value::Num(Num { big: None, .. }) => Some(json_value(value, false)),
        Value::Num(_) => None,
    }
}

fn object_fields(node: &Dict, row: &str, path: &str, context: &Context<'_>, depth: usize, declared: Option<&Ordered<bool>>, types: Option<&Ordered<String>>) -> Option<Vec<String>> {
    let mut required: HashSet<String> = match node.get("required") { Some(Value::Arr(items)) => items.iter().filter_map(Value::string).map(str::to_owned).collect(), _ => HashSet::new() };
    let properties = as_dict(node.get("properties"));
    let null_typed = |field: &str| types.and_then(|map| map.get(field)).is_some_and(|kind| union_members(kind).iter().any(|member| member == "null"));
    if let Some(declared) = declared { for (field, optional) in declared.iter() { if !optional && default_text(as_dict(properties.get(field)), null_typed(field)).is_none() { required.insert(field.clone()); } } }
    let entries = properties.ordered_entries()?;
    let mut lines = Vec::new();
    for (field, shape) in entries {
        let access = format!("{row}[{}]", json_string(field, true));
        let field_type = types.and_then(|map| map.get(field));
        let shape = as_dict(Some(shape));
        let inner = nullable_of(shape);
        let is_required = required.contains(field.as_str());
        let absent = !is_required && inner.is_some() && field_type.is_some_and(|kind| !union_members(kind).iter().any(|member| member == "null"));
        let read = parser_expression(if absent { inner.as_deref().unwrap_or(shape) } else { shape }, &access, &format!("{path}.{field}"), context, depth, field_type.map(String::as_str))?;
        let expression = if read == access && is_required { format!("({access} !== undefined ? {access} : {}Reject(`{path}.{field}`, \"required property is missing\"))", context.helper) } else { read };
        let fallback = if !is_required && declared.and_then(|map| map.get(field)) == Some(&false) { default_text(shape, null_typed(field)) } else { None };
        lines.push(if is_required { format!("{}: {expression}", key_text(field)) } else { format!("{}: {access} {} {} ? {} : {expression}", key_text(field), if absent { "==" } else { "===" }, if absent { "null" } else { "undefined" }, fallback.unwrap_or_else(|| "undefined".to_owned())) });
    }
    Some(lines)
}

fn tagged_discriminator(alternatives: &[Value]) -> Option<String> {
    if alternatives.is_empty() || !alternatives.iter().all(|alternative| alternative.dict().is_some_and(|dict| matches!(dict.get("properties"), Some(Value::Obj(_))))) { return None; }
    let first = alternatives[0].dict()?;
    for (key, _) in as_dict(first.get("properties")).js_entries() {
        let tags: Vec<Option<&str>> = alternatives.iter().map(|alternative| as_dict(as_dict(alternative.dict().and_then(|dict| dict.get("properties"))).get(key)).get("const").and_then(Value::string)).collect();
        if tags.iter().all(Option::is_some) { let unique: HashSet<&str> = tags.iter().flatten().copied().collect(); if unique.len() == tags.len() { return Some(key.clone()); } }
    }
    None
}

fn union_expression(alternatives: &[Value], access: &str, path: &str, context: &Context<'_>, depth: usize, declared: Option<&str>) -> Option<String> {
    let helper = context.helper;
    let at = at_text(path);
    let row = format!("row{depth}");
    if let Some(key) = tagged_discriminator(alternatives) {
        let tags: Vec<&str> = alternatives.iter().map(|alternative| as_dict(as_dict(alternative.dict().and_then(|dict| dict.get("properties"))).get(&key)).get("const").and_then(Value::string).unwrap_or("")).collect();
        let mut cases = Vec::new();
        for (position, alternative) in alternatives.iter().enumerate() {
            let alternative = alternative.dict()?;
            let tag = tags[position];
            let mut parts = Vec::new();
            if let Some(Value::Arr(all_of)) = alternative.get("allOf") {
                for member in all_of {
                    let call = member.dict().and_then(|dict| parser_expression(dict, &row, path, context, depth + 1, None))?;
                    parts.push(format!("...{call}"));
                }
            }
            let properties = as_dict(alternative.get("properties"));
            let entries = properties.ordered_entries()?;
            let mut rest_properties = Dict::new();
            for (field, shape) in entries { if *field != key { rest_properties.set(field, shape.clone()); } }
            let mut rest = alternative.clone();
            rest.set("properties", Value::Obj(rest_properties));
            let variant = declared.map(|name| alias_members(&context.own(), name)).unwrap_or_default().into_iter().find(|members| strip_quotes(members.get(&key).map_or("", String::as_str)) == tag);
            let fields = if truthy(rest.get("properties")) { object_fields(&rest, &row, path, context, depth + 1, None, variant.as_ref())? } else { Vec::new() };
            let closed = if context.closed && matches!(alternative.get("additionalProperties"), Some(Value::Bool(false))) && !parts.is_empty() { None } else { closed_read(alternative, &row, &at, &property_keys(alternative), context) }?;
            let mut members = vec![format!("{}: {}", key_text(&key), json_string(tag, true))];
            members.extend(parts);
            members.extend(fields);
            cases.push(format!("case {}: {}return {{ {} }};", json_string(tag, true), if closed == row { String::new() } else { format!("{closed}; ") }, members.join(", ")));
        }
        let members = tags.iter().map(|tag| json_string(tag, true)).collect::<Vec<_>>().join(", ");
        return Some(format!("(({row}) => {{ switch ({helper}Member({row}[{}], `{path}.{key}`, [{members}] as const)) {{ {} }} }})({helper}Object({access}, {at}))", json_string(&key, true), cases.join(" ")));
    }
    let single = !alternatives.is_empty() && alternatives.iter().all(|alternative| alternative.dict().is_some_and(|dict| str_is(dict, "type", "object") && is_dict(dict.get("properties")).is_some_and(|properties| properties.len() == 1)));
    if single {
        let mut branches = Vec::new();
        for alternative in alternatives {
            let alternative = alternative.dict()?;
            let (field, shape) = as_dict(alternative.get("properties")).js_entries().into_iter().next()?;
            let variants = declared.map_or_else(Ordered::new, |name| alias_variants(&context.own(), name));
            let expression = parser_expression(as_dict(Some(shape)), &format!("{row}[{}]", json_string(field, true)), &format!("{path}.{field}"), context, depth + 1, variants.get(field).map(String::as_str))?;
            let closed = closed_read(alternative, &row, &at, &[field.as_str()], context)?;
            let plain = closed == row;
            branches.push(format!("if ({row}[{}] !== undefined) {}return {{ {}: {expression} }};{}", json_string(field, true), if plain { String::new() } else { format!("{{ {closed}; ") }, key_text(field), if plain { "" } else { " }" }));
        }
        return Some(format!("(({row}) => {{ {} return {helper}Reject({at}, \"value matches no variant\"); }})({helper}Object({access}, {at}))", branches.join(" ")));
    }
    alternatives_expression(alternatives, access, path, context, depth)
}

fn class_of_value(value: &Value) -> Option<&'static str> {
    match value { Value::Null => Some("null"), Value::Str(_) => Some("string"), Value::Num(_) => Some("number"), Value::Bool(_) => Some("boolean"), Value::Arr(_) => Some("array"), Value::Obj(_) => Some("object") }
}

fn json_class(node: &Dict) -> Option<&'static str> {
    if node.has("$ref") { return None; }
    if let Some(value) = node.get("const") { return class_of_value(value); }
    if let Some(Value::Arr(items)) = node.get("enum") {
        if !items.is_empty() {
            let classes: HashSet<Option<&'static str>> = items.iter().map(class_of_value).collect();
            return if classes.len() == 1 { classes.into_iter().next().flatten() } else { None };
        }
    }
    match node.get("type").and_then(Value::string)? { "integer" | "number" => Some("number"), "string" => Some("string"), "boolean" => Some("boolean"), "null" => Some("null"), "array" => Some("array"), "object" => Some("object"), _ => None }
}

fn class_test(kind: &str, value: &str) -> String {
    match kind {
        "string" => format!("typeof {value} === \"string\""),
        "number" => format!("typeof {value} === \"number\""),
        "boolean" => format!("typeof {value} === \"boolean\""),
        "null" => format!("{value} === null"),
        "array" => format!("Array.isArray({value})"),
        _ => format!("typeof {value} === \"object\" && {value} !== null && !Array.isArray({value})"),
    }
}

fn alternatives_expression(alternatives: &[Value], access: &str, path: &str, context: &Context<'_>, depth: usize) -> Option<String> {
    let helper = context.helper;
    let input = format!("input{depth}");
    let mut branches = Vec::new();
    for alternative in alternatives {
        let alternative = alternative.dict()?;
        let expression = parser_expression(alternative, &input, path, context, depth + 1, None)?;
        let attempt = format!("try {{ return {expression}; }} catch (error) {{ if (!(error instanceof {helper}Refusal)) throw error; }}");
        branches.push(match json_class(alternative) { None => attempt, Some(kind) => format!("if ({}) {{ {attempt} }}", class_test(kind, &input)) });
    }
    if alternatives.is_empty() { return None; }
    Some(format!("(({input}: unknown) => {{ {} return {helper}Reject(`{path}`, \"value matches no variant\"); }})({access})", branches.join(" ")))
}

fn is_scalar_member(value: &Value) -> bool { matches!(value, Value::Str(_) | Value::Num(_) | Value::Bool(_)) }

/// 🧬️ The parser expression of one schema node. `path` is the INNER text of a template literal (for example `${at}.edits`), so an array element extends it positionally without nesting one template literal in another; `depth` names the row, item and index bindings of nested levels so an inner level never shadows an outer one.
pub fn parser_expression(node: &Dict, access: &str, path: &str, context: &Context<'_>, depth: usize, declared: Option<&str>) -> Option<String> {
    let helper = context.helper;
    let at = at_text(path);
    if node.has("$ref") { return match node.get("$ref") { Some(Value::Str(reference)) => reference_call(reference, access, &at, context, path, depth), _ => None }; }
    if let Some(declared) = declared {
        if opaque(node) || is_any(node) || (str_is(node, "type", "array") && !matches!(node.get("items"), Some(Value::Arr(_))) && !fixed_items(node) && declared.starts_with('[') && declared.ends_with(']')) {
            if let Some(typed) = typed_expression(declared, access, path, context, depth) { return Some(typed); }
            let own = context.declared();
            if instantiates_generic(declared, &|name| alias_text(&own, name), 0) { return None; }
        }
    }
    if let Some(nullable) = nullable_of(node) {
        let inner = declared.map(|text| regex(r"\s*\|\s*null\s*$", "u").replace_first(text, &mut |_| String::new()));
        let expression = parser_expression(&nullable, access, path, context, depth, inner.as_deref())?;
        return Some(format!("({access} === null ? null : {expression})"));
    }
    if let Some(Value::Arr(members)) = node.get("enum") {
        if members.iter().all(|entry| matches!(entry, Value::Str(_))) { return Some(format!("{helper}Member({access}, {at}, [{}] as const)", members.iter().map(|entry| json_string(entry.string().unwrap_or(""), false)).collect::<Vec<_>>().join(", "))); }
        if !members.is_empty() && members.iter().all(is_scalar_member) {
            let list = members.iter().map(|entry| json_value(entry, false)).collect::<Vec<_>>().join(", ");
            let input = format!("input{depth}");
            let union = members.iter().map(|entry| json_value(entry, false)).collect::<Vec<_>>().join(" | ");
            let shown: String = list.chars().filter(|c| !matches!(c, '"' | '\\' | '`' | '$')).collect();
            return Some(format!("(({input}: unknown) => ([{list}] as readonly unknown[]).includes({input}) ? ({input} as {union}) : {helper}Reject({at}, \"value is not one of {shown}\"))({access})"));
        }
    }
    if let Some(constant) = node.get("const") {
        if is_scalar_member(constant) { return Some(format!("{helper}Constant({access}, {at}, {})", json_value(constant, false))); }
        if matches!(constant, Value::Arr(_) | Value::Obj(_) | Value::Null) { return constant_expression(constant, access, path, context, depth); }
    }
    for key in ["oneOf", "anyOf"] { if let Some(Value::Arr(alternatives)) = node.get(key) { return union_expression(alternatives, access, path, context, depth, declared); } }
    if let Some(Value::Arr(all_of)) = node.get("allOf") {
        if all_of.len() == 1 && all_of[0].dict().is_some() && !node.has("properties") { return parser_expression(all_of[0].dict()?, access, path, context, depth, None); }
        if all_of.len() > 1 && !node.has("properties") && all_of.iter().all(|part| part.dict().is_some_and(|dict| dict.has("$ref") || str_is(dict, "type", "object"))) { return merged_expression(all_of, access, path, context, depth); }
    }
    let kind = node.get("type");
    if let Some(Value::Arr(kinds)) = kind {
        let expanded: Vec<Value> = kinds.iter().map(|entry| { let mut copy = node.clone(); copy.set("type", entry.clone()); Value::Obj(copy) }).collect();
        return alternatives_expression(&expanded, access, path, context, depth);
    }
    match kind {
        Some(Value::Str(kind)) => match kind.as_str() {
            "null" => Some(format!("({access} === null ? null : {helper}Reject({at}, \"value is not null\"))")),
            "string" => Some(format!("{helper}String({access}, {at}{})", bounds_text(node, &["minLength", "maxLength", "pattern"]))),
            "boolean" => Some(format!("{helper}Boolean({access}, {at})")),
            "integer" => Some(format!("{helper}Integer({access}, {at}{})", bounds_text(node, &["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"]))),
            "number" => Some(format!("{helper}Number({access}, {at}{})", bounds_text(node, &["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"]))),
            "array" => array_expression(node, access, path, context, depth, declared),
            "object" => object_expression(node, access, path, context, depth, declared),
            _ => None,
        },
        None if is_any(node) => Some(access.to_owned()),
        _ => None,
    }
}

fn merged_expression(parts: &[Value], access: &str, path: &str, context: &Context<'_>, depth: usize) -> Option<String> {
    let row = format!("row{depth}");
    let mut calls = Vec::new();
    for part in parts {
        let call = parser_expression(part.dict()?, &row, path, context, depth + 1, None)?;
        calls.push(format!("...{call}"));
    }
    Some(format!("(({row}) => ({{ {} }}))({}Object({access}, {}))", calls.join(", "), context.helper, at_text(path)))
}

fn constant_expression(value: &Value, access: &str, path: &str, context: &Context<'_>, depth: usize) -> Option<String> {
    let helper = context.helper;
    let at = at_text(path);
    match value {
        Value::Null => Some(format!("({access} === null ? null : {helper}Reject({at}, \"value is not null\"))")),
        Value::Str(_) | Value::Num(_) | Value::Bool(_) => Some(format!("{helper}Constant({access}, {at}, {})", json_value(value, false))),
        Value::Arr(items) => {
            let names = format!("items{depth}");
            let elements: Option<Vec<String>> = items.iter().enumerate().map(|(index, member)| constant_expression(member, &format!("{names}[{index}]"), &format!("{path}[{index}]"), context, depth + 1)).collect();
            Some(format!("(({names}) => [{}] as const)({helper}Array({access}, {at}{}))", elements?.join(", "), exact_items(items.len())))
        }
        Value::Obj(dict) => {
            let row = format!("row{depth}");
            let entries = dict.ordered_entries()?;
            let fields: Option<Vec<String>> = entries.iter().map(|(field, member)| constant_expression(member, &format!("{row}[{}]", json_string(field, true)), &format!("{path}.{field}"), context, depth + 1).map(|expression| format!("{}: {expression}", key_text(field)))).collect();
            let keys: Vec<&str> = entries.iter().map(|(field, _)| field.as_str()).collect();
            Some(format!("(({row}) => ({{ {} }}))({helper}Closed({helper}Object({access}, {at}), {at}, {}))", fields?.join(", "), key_list(&keys)))
        }
    }
}

fn array_expression(node: &Dict, access: &str, path: &str, context: &Context<'_>, depth: usize, declared: Option<&str>) -> Option<String> {
    let helper = context.helper;
    let at = at_text(path);
    let limits = bounds_text(node, &["minItems", "maxItems"]);
    let element_declared = declared.and_then(|text| text.strip_suffix("[]"));
    if let Some(Value::Arr(items)) = node.get("items") {
        let names = format!("items{depth}");
        let elements: Option<Vec<String>> = items.iter().enumerate().map(|(index, member)| parser_expression(as_dict(Some(member)), &format!("{names}[{index}]"), &format!("{path}[{index}]"), context, depth + 1, None)).collect();
        return Some(format!("(({names}) => [{}])({helper}Array({access}, {at}{}))", elements?.join(", "), exact_items(items.len())));
    }
    let items = is_dict(node.get("items"));
    if let (Some(items), true, Some(fixed)) = (items, truthy(node.get("items")), fixed_count(node)) {
        let names = format!("items{depth}");
        let elements: Option<Vec<String>> = (0..fixed).map(|position| parser_expression(items, &format!("{names}[{position}]"), &format!("{path}[{position}]"), context, depth + 1, element_declared)).collect();
        return Some(format!("(({names}) => [{}])({helper}Array({access}, {at}{}))", elements?.join(", "), exact_items(fixed)));
    }
    if let (Some(items), true) = (items, truthy(node.get("items"))) {
        let (item, index) = item_bindings(depth);
        let element = parser_expression(items, &item, &format!("{path}[${{{index}}}]"), context, depth + 1, element_declared)?;
        return Some(format!("{helper}Array({access}, {at}{limits}).map(({item}, {index}) => {element})"));
    }
    Some(format!("[...{helper}Array({access}, {at}{limits})]"))
}

fn object_expression(node: &Dict, access: &str, path: &str, context: &Context<'_>, depth: usize, declared: Option<&str>) -> Option<String> {
    let helper = context.helper;
    let at = at_text(path);
    if matches!(node.get("properties"), Some(Value::Obj(_))) && truthy(node.get("properties")) {
        let row = format!("row{depth}");
        let named = declared.filter(|text| is_bare_type_name(text));
        let known: Option<Ordered<String>> = match named {
            Some(name) => Some(declared_types(&context.declared(), name)),
            None => declared.filter(|text| text.starts_with('{') && text.ends_with('}')).map(|text| member_types(&text[1..text.len() - 1])),
        };
        let fields = object_fields(node, &row, path, context, depth + 1, None, known.as_ref());
        let read = closed_read(node, &format!("{helper}Object({access}, {at})"), &at, &property_keys(node), context);
        return match (fields, read) { (Some(fields), Some(read)) => Some(format!("(({row}) => ({{ {} }}))({read})", fields.join(", "))), _ => None };
    }
    if let Some(extra @ Value::Obj(extra_dict)) = node.get("additionalProperties") {
        if truthy(Some(extra)) {
            let (key, value) = (format!("key{depth}"), format!("value{depth}"));
            let element = parser_expression(extra_dict, &value, &format!("{path}.${{{key}}}"), context, depth + 1, None)?;
            return Some(format!("Object.fromEntries(Object.entries({helper}Object({access}, {at})).map(([{key}, {value}]) => [{key}, {element}]))"));
        }
    }
    closed_read(node, &format!("{helper}Object({access}, {at})"), &at, &[], context)
}

/// 🖌️ The `export function parse<name>` source of one export, or `None` when the schema has a form no renderer covers.
pub fn render_parser(name: &str, definition: &Dict, context: &Context<'_>, declared: Option<&Ordered<bool>>) -> Option<String> {
    *context.self_name.borrow_mut() = Some(name.to_owned());
    let discriminated = matches!(definition.get("oneOf"), Some(Value::Arr(_))) || matches!(definition.get("anyOf"), Some(Value::Arr(_)));
    let own = context.declared();
    if str_is(definition, "type", "object") && matches!(definition.get("properties"), Some(Value::Obj(_))) && truthy(definition.get("properties")) && !discriminated {
        let lines = object_fields(definition, "row", "${at}", context, 0, declared, Some(&declared_types(&own, name)))?;
        let body = lines.iter().map(|line| format!("    {line},")).collect::<Vec<_>>().join("\n");
        let read = closed_read(definition, &format!("{}Object(value, at)", context.helper), "at", &property_keys(definition), context)?;
        return Some(format!("export function parse{name}(value: unknown, at = \"$\"): {name} {{\n  const row = {read};\n  return {{\n{body}\n  }};\n}}\n"));
    }
    let alias = alias_text(&own, name);
    let aliased = match &alias { Some(text) if text.starts_with('[') && str_is(definition, "type", "array") && !matches!(definition.get("items"), Some(Value::Arr(_))) => typed_expression(text, "value", "${at}", context, 0), _ => None };
    let expression = aliased.filter(|text| !text.is_empty()).or_else(|| parser_expression(definition, "value", "${at}", context, 0, Some(name)));
    expression.filter(|text| !text.is_empty()).map(|text| format!("export function parse{name}(value: unknown, at = \"$\"): {name} {{\n  return {text};\n}}\n"))
}

/// 📜️ True for an export name carried by the owner index of the run (used by callers that only hold the key).
pub fn is_export(name: &str) -> bool { is_export_name(name) }

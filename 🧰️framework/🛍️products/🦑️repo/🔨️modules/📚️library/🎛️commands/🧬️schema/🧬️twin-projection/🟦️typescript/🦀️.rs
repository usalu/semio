//! 🟦️ Renders the TypeScript twin of a schema module: one interface or alias per record and its `parse<Record>` wire reader, derived from the JSON Schema alone.
//! @see 🟦️typescript/🟦️.ts

use crate::dialect::{facet_of, Dialect};
use crate::json::{self, Json, Map};
use crate::model::{definition_key, leaf_descriptor, pointed, split_ref, twin_note, Facet, Index, SchemaModule};
use crate::Text;
use std::collections::{BTreeMap, BTreeSet};

struct Shape { ty: String, read: String }

#[derive(Default)]
struct Uses { contract: BTreeSet<String>, imports: BTreeMap<String, BTreeSet<String>> }

impl Uses {
    fn wire(&mut self, name: String) -> String { self.contract.insert(name.clone()); name }

    fn bring(&mut self, twin: String, name: &str) { self.imports.entry(twin).or_default().insert(name.to_owned()); }
}

#[derive(Clone, Copy)]
struct Scope<'a, 'b> { origin: &'a SchemaModule, module: &'a SchemaModule, index: &'b Index<'a>, dialect: &'b Dialect }

fn group(ty: &str) -> String { if ty.contains(['|', '&']) { format!("({ty})") } else { ty.to_owned() } }

fn fail(context: &str, en: &str, de: &str, what: &str) -> Text { Text::new(format!("[schema twins] {context}: {en} {what}"), format!("[schema twins] {context}: {de} {what}")) }

/// 🔤️ The TypeScript name a definition of a module takes: the annotated name, else the key, prefixed by the family when the schema withholds the record from TypeScript.
pub fn record_name(module: &SchemaModule, key: &str, dialect: &Dialect) -> String {
    let node = module.definitions.get(key);
    if let Some(named) = twin_note(node).and_then(|note| note.get("name")).and_then(Json::as_str) { return named.to_owned(); }
    let withheld = node.and_then(|node| node.get("x-semio-formats")).and_then(Json::as_array).is_some_and(|formats| !formats.iter().any(|format| format.as_str() == Some("🟦️typescript")));
    if withheld { format!("{}{key}", dialect.record_prefix.first_match(&module.root_name()).unwrap_or_default()) } else { key.to_owned() }
}

/// 🗂️ The twin file a module provides.
pub fn twin_path(module: &SchemaModule) -> String { format!("{}/{}", module.dir_text(), Facet::Typescript.file()) }

fn json_shape(uses: &mut Uses, dialect: &Dialect) -> Shape { Shape { ty: dialect.json_type.clone(), read: uses.wire(dialect.reader_name("Json")) } }

fn literal(values: &[&Json], uses: &mut Uses, dialect: &Dialect) -> Shape {
    let texts: Vec<String> = values.iter().map(|value| json::stringify(value, None)).collect();
    Shape { ty: texts.join(" | "), read: format!("{}({})", uses.wire(dialect.reader_name("Literal")), texts.join(", ")) }
}

fn reference(target: &str, scope: Scope<'_, '_>, uses: &mut Uses, context: &str) -> Result<Shape, Text> {
    let (id, pointer) = split_ref(target);
    let owner = if id.is_empty() { Some(scope.module) } else { scope.index.get(id) };
    let Some(owner) = owner else { return Err(fail(context, "unresolved reference", "nicht aufgelöste Referenz", target)) };
    let key = definition_key(pointer);
    if !pointer.is_empty() && key.is_none() {
        let Some(found) = pointed(&owner.schema, pointer) else { return Err(fail(context, "unresolved pointer", "nicht aufgelöster Zeiger", target)) };
        return shape(found, Scope { module: owner, ..scope }, uses, context, None);
    }
    let name = key.map_or_else(|| owner.root_name(), |key| record_name(owner, key, scope.dialect));
    if std::ptr::eq(owner, scope.origin) {
        let wired = uses.wire(scope.dialect.reader_name("Ref"));
        Ok(Shape { ty: name.clone(), read: format!("{wired}(() => parse{name})") })
    } else {
        uses.bring(twin_path(owner), &name);
        Ok(Shape { read: format!("parse{name}"), ty: name })
    }
}

fn with_type(node: &Json, kind: Option<&str>) -> Json {
    let mut map = node.as_object().cloned().unwrap_or_default();
    match kind { Some(kind) => map.insert("type", Json::Str(kind.to_owned())), None => map.remove("type") }
    Json::Obj(map)
}

fn nullable_of(inner: Shape, uses: &mut Uses, dialect: &Dialect) -> Shape {
    Shape { ty: format!("{} | null", group(&inner.ty)), read: format!("{}({})", uses.wire(dialect.reader_name("Nullable")), inner.read) }
}

fn any_of(parts: &[Shape], uses: &mut Uses, dialect: &Dialect) -> Shape {
    Shape {
        ty: parts.iter().map(|part| group(&part.ty)).collect::<Vec<_>>().join(" | "),
        read: format!("{}<[{}]>({})", uses.wire(dialect.reader_name("Any")), parts.iter().map(|part| part.ty.as_str()).collect::<Vec<_>>().join(", "), parts.iter().map(|part| part.read.as_str()).collect::<Vec<_>>().join(", ")),
    }
}

fn is_null_type(node: &Json) -> bool { node.get("type").and_then(Json::as_str) == Some("null") }

fn shape(node: &Json, scope: Scope<'_, '_>, uses: &mut Uses, context: &str, named: Option<&str>) -> Result<Shape, Text> {
    let dialect = scope.dialect;
    if let Some(target) = node.get("$ref").and_then(Json::as_str) { return reference(target, scope, uses, context); }
    let branches = node.get("oneOf").filter(|value| !matches!(value, Json::Null)).or_else(|| node.get("anyOf"));
    if let Some(branches) = branches {
        let branches = branches.as_array().ok_or_else(|| Text::same(format!("[schema twins] {context}: oneOf is not an array")))?;
        let nulls = branches.iter().filter(|branch| is_null_type(branch)).count();
        let rest: Vec<&Json> = branches.iter().filter(|branch| !is_null_type(branch)).collect();
        if nulls == 1 && rest.len() == 1 {
            let inner = shape(rest[0], scope, uses, context, None)?;
            return Ok(nullable_of(inner, uses, dialect));
        }
        return union(branches, scope, uses, context, named);
    }
    if let Some(constant) = node.get("const") { return Ok(literal(&[constant], uses, dialect)); }
    if let Some(Json::Arr(values)) = node.get("enum") { return Ok(literal(&values.iter().collect::<Vec<_>>(), uses, dialect)); }
    let types: Vec<String> = match node.get("type") {
        Some(Json::Arr(list)) => list.iter().map(Json::display).collect(),
        Some(other) => vec![other.display()],
        None if node.get("properties").is_some() => vec!["object".to_owned()],
        None => Vec::new(),
    };
    if types.len() == 2 && types.iter().any(|kind| kind == "null") {
        let kind = types.iter().find(|kind| kind.as_str() != "null").map(String::as_str);
        let inner = shape(&with_type(node, kind), scope, uses, context, None)?;
        return Ok(nullable_of(inner, uses, dialect));
    }
    if types.len() > 1 && !types.iter().any(|kind| kind == "null") {
        let parts = types.iter().map(|kind| shape(&with_type(node, Some(kind)), scope, uses, context, None)).collect::<Result<Vec<_>, _>>()?;
        return Ok(any_of(&parts, uses, dialect));
    }
    if types.len() != 1 { return Ok(json_shape(uses, dialect)); }
    match types[0].as_str() {
        "null" => Ok(literal(&[&Json::Null], uses, dialect)),
        "string" => Ok(Shape { ty: "string".to_owned(), read: uses.wire(dialect.reader_name("String")) }),
        "boolean" => Ok(Shape { ty: "boolean".to_owned(), read: uses.wire(dialect.reader_name("Boolean")) }),
        kind @ ("number" | "integer") => {
            let reader = uses.wire(dialect.reader_name(if kind == "number" { "Number" } else { "Integer" }));
            let bounds = Json::object(["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"].iter().filter_map(|key| node.get(key).filter(|value| value.as_f64().is_some()).map(|value| ((*key).to_owned(), value.clone()))));
            let read = if bounds.as_object().is_some_and(|map| !map.is_empty()) { format!("{}({reader}, {})", uses.wire(dialect.reader_name("Range")), json::stringify(&bounds, None)) } else { reader };
            Ok(Shape { ty: "number".to_owned(), read })
        }
        "array" => {
            let item = match node.get("items") { None => json_shape(uses, dialect), Some(items) => shape(items, scope, uses, &format!("{context}[]"), None)? };
            let lower = node.get("minItems").filter(|value| !matches!(value, Json::Null));
            let upper = node.get("maxItems").filter(|value| !matches!(value, Json::Null));
            let bounds = if node.get("minItems").is_some() || node.get("maxItems").is_some() { format!(", {}, {}", lower.map_or_else(|| "0".to_owned(), Json::display), upper.map_or_else(|| "Number.POSITIVE_INFINITY".to_owned(), Json::display)) } else { String::new() };
            Ok(Shape { ty: format!("{}[]", group(&item.ty)), read: format!("{}({}{bounds})", uses.wire(dialect.reader_name("Array")), item.read) })
        }
        "object" => {
            if node.get("properties").is_none() {
                let value = match node.get("additionalProperties") {
                    Some(extra) if extra.is_object() || matches!(extra, Json::Arr(_)) => shape(extra, scope, uses, &format!("{context}{{}}"), None)?,
                    _ => json_shape(uses, dialect),
                };
                return Ok(Shape { ty: format!("{{ [key: string]: {} }}", value.ty), read: format!("{}({})", uses.wire(dialect.reader_name("Map")), value.read) });
            }
            let object = members(node, scope, uses, context)?;
            let inline = format!("{{ {} }}", object.fields.iter().map(|field| field.text.as_str()).collect::<Vec<_>>().join(" "));
            let tail = if node.get("additionalProperties") == Some(&Json::Bool(false)) { "" } else { ", false" };
            Ok(Shape { read: format!("{}<{}>({{ {} }}{tail})", uses.wire(dialect.reader_name("Object")), named.unwrap_or(&inline), object.reads), ty: inline })
        }
        other => Err(fail(context, "unsupported type", "nicht unterstützter Typ", other)),
    }
}

fn union(branches: &[Json], scope: Scope<'_, '_>, uses: &mut Uses, context: &str, named: Option<&str>) -> Result<Shape, Text> {
    let dialect = scope.dialect;
    let sole = |branch: &Json| -> Option<(String, Json)> {
        let properties = branch.get("properties")?.as_object()?;
        if properties.len() != 1 { return None; }
        let variant = properties.keys().next()?.clone();
        let member = properties.get(&variant)?;
        member.get("$ref").map(|target| (variant, target.clone()))
    };
    let external: Option<Vec<(String, Json)>> = branches.iter().map(sole).collect();
    if let Some(rows) = external {
        let mut payloads = Vec::new();
        for (variant, target) in &rows {
            let text = target.as_str().ok_or_else(|| Text::same(format!("[schema twins] {context}: reference is not a string")))?;
            payloads.push((variant.clone(), reference(text, scope, uses, context)?));
        }
        return Ok(Shape {
            ty: format!("\n{}", payloads.iter().map(|(variant, payload)| format!("  | {{ {variant}: {} }}", payload.ty)).collect::<Vec<_>>().join("\n")),
            read: format!("{}<{}>({{\n{}\n}})", uses.wire(dialect.reader_name("External")), named.unwrap_or("unknown"), payloads.iter().map(|(variant, payload)| format!("  {variant}: {},", payload.read)).collect::<Vec<_>>().join("\n")),
        });
    }
    let refs: Option<Vec<&str>> = branches.iter().map(|branch| branch.get("$ref").and_then(Json::as_str)).collect();
    if let Some(refs) = refs {
        let tags: Vec<Option<&str>> = refs.iter().map(|target| scope.index.get(split_ref(target).0).and_then(|owner| owner.schema.get("properties")).and_then(|properties| properties.get("mutation")).and_then(|tag| tag.get("const")).and_then(Json::as_str)).collect();
        if tags.iter().all(Option::is_some) {
            let payloads = refs.iter().map(|target| reference(target, scope, uses, context)).collect::<Result<Vec<_>, _>>()?;
            return Ok(Shape {
                ty: format!("\n{}", payloads.iter().map(|payload| format!("  | {}", payload.ty)).collect::<Vec<_>>().join("\n")),
                read: format!("{}<{}, \"mutation\">(\"mutation\", {{\n{}\n}})", uses.wire(dialect.reader_name("Tagged")), named.unwrap_or("unknown"), payloads.iter().zip(&tags).map(|(payload, tag)| format!("  {}: {},", tag.unwrap_or(""), payload.read)).collect::<Vec<_>>().join("\n")),
            });
        }
    }
    let parts = branches.iter().enumerate().map(|(at, branch)| shape(branch, scope, uses, &format!("{context}|{at}"), None)).collect::<Result<Vec<_>, _>>()?;
    Ok(any_of(&parts, uses, dialect))
}

struct Field { text: String, line: String }

struct Members { fields: Vec<Field>, reads: String }

fn field_doc(member: &Json) -> Option<String> {
    let emoji = twin_note(Some(member)).and_then(|note| note.get("emoji")).and_then(Json::as_str).map(str::to_owned);
    let state = member.get("x-semio-state").and_then(Json::as_str).map(|state| format!("@state {state}"));
    let parts: Vec<String> = [emoji, state].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| format!("/** {} */", parts.join(" ")))
}

fn is_plain_name(key: &str) -> bool {
    key.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_') && key.chars().all(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn members(node: &Json, scope: Scope<'_, '_>, uses: &mut Uses, context: &str) -> Result<Members, Text> {
    let dialect = scope.dialect;
    let required: Vec<&str> = node.get("required").and_then(Json::as_array).map(|list| list.iter().filter_map(Json::as_str).collect()).unwrap_or_default();
    let empty = Map::default();
    let properties = node.get("properties").and_then(Json::as_object).unwrap_or(&empty);
    let mut fields = Vec::new();
    let mut reads = Vec::new();
    for (key, member) in properties.iter() {
        let inner = shape(member, scope, uses, &format!("{context}.{key}"), None)?;
        let optional = !required.contains(&key.as_str()) || inner.ty.ends_with(" | null");
        let property = if is_plain_name(key) { key.clone() } else { json::quote(key) };
        let mark = if optional { "?" } else { "" };
        let doc = field_doc(member).map_or_else(String::new, |doc| format!("  {doc}\n"));
        fields.push(Field { text: format!("{property}{mark}: {};", inner.ty), line: format!("{doc}  {property}{mark}: {};", inner.ty) });
        reads.push(format!("{property}: {}({})", uses.wire(dialect.reader_name(if optional { "Optional" } else { "Required" })), inner.read));
    }
    Ok(Members { fields, reads: reads.join(", ") })
}

struct Declaration { ty: String, parser: String }

fn declare(name: &str, node: &Json, scope: Scope<'_, '_>, uses: &mut Uses) -> Result<Declaration, Text> {
    let dialect = scope.dialect;
    let reader_type = format!("{}<{name}>", dialect.reader_type);
    let kind = node.get("type");
    if node.get("properties").is_some() && (kind.is_none() || kind.and_then(Json::as_str) == Some("object")) {
        let object = members(node, scope, uses, name)?;
        let tail = if node.get("additionalProperties") == Some(&Json::Bool(false)) { "" } else { ", false" };
        return Ok(Declaration {
            ty: if object.fields.is_empty() { format!("export type {name} = Record<string, never>;") } else { format!("export interface {name} {{\n{}\n}}", object.fields.iter().map(|field| field.line.as_str()).collect::<Vec<_>>().join("\n")) },
            parser: format!("export const parse{name}: {reader_type} = {}<{name}>({{ {} }}{tail});", uses.wire(dialect.reader_name("Object")), object.reads),
        });
    }
    let inner = shape(node, scope, uses, name, Some(name))?;
    Ok(Declaration { ty: format!("export type {name} ={}{};", if inner.ty.starts_with('\n') { "" } else { " " }, inner.ty), parser: format!("export const parse{name}: {reader_type} = {};", inner.read) })
}

fn specifier(from: &str, to: &str) -> String {
    let directory = from.rsplit_once('/').map_or("", |(head, _)| head);
    let path = crate::model::relative(directory, to);
    if path.starts_with('.') { path } else { format!("./{path}") }
}

fn header(module: &SchemaModule, dialect: &Dialect) -> Result<Vec<String>, Text> {
    let note = twin_note(Some(&module.schema));
    let root = module.root_name();
    let leaf = leaf_descriptor(module).map_err(Text::same)?;
    let style = dialect.facet(&facet_of(module));
    let emoji = note.and_then(|note| note.get("emoji")).and_then(Json::as_str).map(str::to_owned).or_else(|| leaf.as_ref().map(|leaf| leaf.emoji.clone())).unwrap_or_else(|| style.and_then(|style| style.emoji.clone()).unwrap_or_default());
    let subject = leaf.as_ref().map_or_else(|| format!("`{root}`"), |leaf| format!("`{}`", leaf.kind));
    let summary = match note.and_then(|note| note.get("summary")).and_then(Json::as_str) {
        Some(summary) => summary.to_owned(),
        None if leaf.is_some() => format!("{} `{root}`", dialect.leaf_summary.clone().ok_or_else(|| Text::new("[schema twins] the dialect declares no leaf summary".to_owned(), "[schema twins] der Dialekt deklariert keine Blattzusammenfassung".to_owned()))?),
        None => style.and_then(|style| style.summary.clone()).unwrap_or_default(),
    };
    Ok(vec![format!("/** {emoji} {subject} wire twin: {summary}, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`"), format!(" * by `{}`; readers judge structure, the schema's bounds stay Ajv's.", dialect.generated_by), " * @see ./🔣️.json */".to_owned()])
}

/// 📝️ The generated TypeScript text of one module.
pub fn render_typescript(module: &SchemaModule, index: &Index<'_>, dialect: &Dialect) -> Result<String, Text> {
    let scope = Scope { origin: module, module, index, dialect };
    let mut uses = Uses::default();
    uses.contract.insert(format!("type {}", dialect.reader_type));
    let mut declarations = vec![declare(&module.root_name(), &module.schema, scope, &mut uses)?];
    for (key, node) in module.definitions.iter() { declarations.push(declare(&record_name(module, key, dialect), node, scope, &mut uses)?); }
    let own = twin_path(module);
    let contract = uses.contract.iter().cloned().collect::<Vec<_>>().join(", ");
    let source = dialect.contract_file.as_ref().map_or_else(|| dialect.contract_module.clone(), |file| specifier(&own, file));
    let mut imports: Vec<(String, String)> = uses.imports.iter().map(|(path, names)| (specifier(&own, path), names.iter().flat_map(|name| [format!("type {name}"), format!("parse{name}")]).collect::<Vec<_>>().join(", "))).collect();
    imports.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    let mut lines = header(module, dialect)?;
    lines.push(format!("import {{ {contract} }} from \"{source}\";"));
    lines.extend(imports.iter().map(|(from, names)| format!("import {{ {names} }} from \"{from}\";")));
    lines.push(String::new());
    for declaration in &declarations { lines.push(declaration.ty.clone()); lines.push(String::new()); }
    lines.extend(declarations.iter().map(|declaration| declaration.parser.clone()));
    lines.push(String::new());
    Ok(lines.join("\n"))
}

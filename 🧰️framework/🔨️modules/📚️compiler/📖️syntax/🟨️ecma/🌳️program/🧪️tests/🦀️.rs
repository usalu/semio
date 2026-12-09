//! 🧪️ Language-agnostic ECMAScript fixtures produced by the TypeScript tokenizer and parser, replayed token for token and node for node.
//! @see ../../🧫️fixtures/🔣️.json

use super::{program, tokens, Body, Declaration, Expr, Kind, Pattern, Prop, Statement};
use serde_json::{json, Map, Value};
use std::path::Path;

fn put<T>(map: &mut Map<String, Value>, key: &str, value: &Option<T>, render: impl Fn(&T) -> Value) { if let Some(inner) = value { map.insert(key.to_owned(), render(inner)); } }

fn list<T>(rows: &[T], render: impl Fn(&T) -> Value) -> Value { Value::Array(rows.iter().map(render).collect()) }

fn pattern(row: &Pattern) -> Value {
    let mut map = Map::new();
    map.insert("names".into(), json!(row.names));
    map.insert("defaults".into(), json!(row.defaults));
    map.insert("destructured".into(), json!(row.destructured));
    put(&mut map, "objectBindings", &row.object_bindings, |rows| list(rows, |(imported, local)| json!({ "imported": imported, "local": local })));
    Value::Object(map)
}

fn expr(row: &Expr) -> Value {
    let mut map = Map::new();
    map.insert("kind".into(), json!(row.kind));
    put(&mut map, "async", &row.is_async, |value| json!(value));
    for (key, value) in [("name", &row.name), ("operator", &row.operator), ("value", &row.value)] { put(&mut map, key, value, |text| json!(text)); }
    put(&mut map, "property", &row.property, |value| match value { Prop::Name(name) => json!(name), Prop::Expr(inner) => expr(inner) });
    put(&mut map, "optional", &row.optional, |value| json!(value));
    for (key, value) in [("object", &row.object), ("callee", &row.callee), ("left", &row.left), ("right", &row.right), ("condition", &row.condition), ("whenTrue", &row.when_true), ("whenFalse", &row.when_false)] { put(&mut map, key, value, |inner| expr(inner)); }
    for (key, value) in [("arguments", &row.arguments), ("elements", &row.elements), ("expressions", &row.expressions)] { put(&mut map, key, value, |rows| list(rows, expr)); }
    put(&mut map, "properties", &row.properties, |rows| list(rows, |property| {
        let mut entry = Map::new();
        put(&mut entry, "key", &property.key, expr);
        entry.insert("value".into(), expr(&property.value));
        put(&mut entry, "computed", &property.computed, |value| json!(value));
        Value::Object(entry)
    }));
    put(&mut map, "parameters", &row.parameters, |rows| list(rows, pattern));
    put(&mut map, "body", &row.body, |body| match body { Body::Block(rows) => list(rows, statement), Body::Expr(inner) => expr(inner) });
    Value::Object(map)
}

fn declaration(row: &Declaration) -> Value { json!({ "pattern": pattern(&row.pattern), "initializer": expr(&row.initializer) }) }

fn statement(row: &Statement) -> Value {
    let mut map = Map::new();
    map.insert("kind".into(), json!(row.kind));
    put(&mut map, "async", &row.is_async, |value| json!(value));
    put(&mut map, "name", &row.name, |text| json!(text));
    put(&mut map, "imports", &row.imports, |rows| list(rows, |binding| json!({ "local": binding.local, "imported": binding.imported, "runtime": binding.runtime, "module": binding.module })));
    for (key, value) in [("base", &row.base), ("expression", &row.expression), ("iterable", &row.iterable)] { put(&mut map, key, value, expr); }
    put(&mut map, "parameters", &row.parameters, |rows| list(rows, pattern));
    put(&mut map, "body", &row.body, |rows| list(rows, statement));
    put(&mut map, "declarations", &row.declarations, |rows| list(rows, declaration));
    for (key, value) in [("then", &row.then), ("otherwise", &row.otherwise), ("statement", &row.statement)] { put(&mut map, key, value, |inner| statement(inner)); }
    put(&mut map, "initializer", &row.initializer, pattern);
    Value::Object(map)
}

fn token_rows(content: &str) -> Value {
    let never = || false;
    let rows = tokens(content, &never).expect("tokens");
    Value::Array(rows.iter().map(|token| {
        let kind = match token.kind { Kind::Identifier => "identifier", Kind::String => "string", Kind::Number => "number", Kind::Template => "template", Kind::Regex => "regex", Kind::Punctuation => "punctuation", Kind::Invalid => "invalid", Kind::Eof => "eof" };
        match &token.expressions { Some(spans) => json!([kind, token.text, spans.iter().map(|span| &span.text).collect::<Vec<_>>()]), None => json!([kind, token.text]) }
    }).collect())
}

fn tree(content: &str) -> String {
    let never = || false;
    serde_json::to_string(&program(content, &never).map_or(Value::Null, |rows| list(&rows, statement))).unwrap()
}

fn replay(cases: &[Value], failures: &mut Vec<String>) {
    for case in cases {
        let (name, content) = (case["name"].as_str().unwrap(), case["content"].as_str().unwrap());
        if token_rows(content) != case["tokens"] { failures.push(format!("{name}: tokens")); }
        if tree(content) != case["program"].as_str().unwrap() { failures.push(format!("{name}: program")); }
    }
}

#[test]
fn tokens_and_trees_match_the_typescript_oracle() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧫️fixtures/🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(&text).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.len() > 200);
    let mut failures = Vec::new();
    replay(cases, &mut failures);
    assert!(failures.is_empty(), "{} of {} differ: {:?}", failures.len(), cases.len(), &failures[..failures.len().min(15)]);
}

#[test]
fn cancellation_stops_tokenizing_and_parsing() {
    let always = || true;
    assert!(tokens("const a = 1;", &always).is_none());
    assert!(program("const a = 1;", &always).is_none());
    let never = || false;
    assert_eq!(program("const a = 1;", &never).map(|rows| rows.len()), Some(1));
}

#[test]
#[ignore = "set SEMIO_ECMA_FULL to the oracle full-corpus JSON"]
fn full_corpus_matches_the_typescript_oracle() {
    let path = std::env::var("SEMIO_ECMA_FULL").expect("SEMIO_ECMA_FULL");
    let fixture: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let mut failures = Vec::new();
    replay(cases, &mut failures);
    assert!(failures.is_empty(), "{} of {} differ: {:?}", failures.len(), cases.len(), &failures[..failures.len().min(30)]);
}

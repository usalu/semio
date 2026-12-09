//! ✅️ The admission of a native build plan and of the primary groups of a pipeline: the Draft-07 subset the TypeScript validator owns (type, const, enum, length, pattern, items, required, additional properties, `$ref`) over the first-party native build schema, with the same message for every violation.
//! @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json

use crate::{Json, Refusal};
use semio_framework_schema_validator::PatternMatcher;
use semio_plugin_describe_emitter::contract::same_value;
use std::sync::OnceLock;

const NATIVE_BUILD_SCHEMA: &str = include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json");

/// 🧬️ The parsed native build schema.
pub fn native_build_schema() -> &'static Json {
    static CELL: OnceLock<Json> = OnceLock::new();
    CELL.get_or_init(|| Json::parse(NATIVE_BUILD_SCHEMA).expect("native build schema"))
}

fn reference<'a>(root: &'a Json, schema: &Json) -> Option<&'a Json> {
    schema.get("$ref")?.as_str()?.strip_prefix("#/")?.split('/').try_fold(root, |node, part| node.get(part))
}

fn kind_matches(kind: &str, value: &Json) -> bool {
    match kind {
        "object" => matches!(value, Json::Obj(_)),
        "array" => matches!(value, Json::Arr(_)),
        "string" => matches!(value, Json::Str(_)),
        "boolean" => matches!(value, Json::Bool(_)),
        "null" => value.is_null(),
        "number" => matches!(value, Json::Int(_) | Json::Float(_)),
        "integer" => matches!(value, Json::Int(_)) || matches!(value, Json::Float(number) if number.fract() == 0.0),
        _ => false,
    }
}

/// 🔑️ The text of a value with its object keys in sorted order, the identity two equal values share.
pub fn canonical(value: &Json) -> String {
    match value {
        Json::Obj(rows) => { let mut rows: Vec<_> = rows.iter().map(|(key, row)| (key.clone(), canonical(row))).collect(); rows.sort(); format!("{{{}}}", rows.iter().map(|(key, row)| format!("{key:?}:{row}")).collect::<Vec<_>>().join(",")) }
        Json::Arr(items) => format!("[{}]", items.iter().map(canonical).collect::<Vec<_>>().join(",")),
        other => other.compact(),
    }
}

fn number(schema: &Json, key: &str) -> Option<f64> { schema.get(key).and_then(Json::as_f64) }

fn shown(value: f64) -> String { if value.fract() == 0.0 { format!("{}", value as i64) } else { value.to_string() } }

/// ✅️ Validates `value` against `schema` (resolving `$ref` in `root`) and lists every violation as `<path> <rule>`, in the order of the TypeScript validator.
pub fn schema_errors(root: &Json, schema: &Json, value: &Json, path: &str, out: &mut Vec<String>) {
    if let Some(target) = reference(root, schema) { schema_errors(root, target, value, path, out); }
    if let Some(constant) = schema.get("const") { if !same_value(value, constant) { out.push(format!("{path} must equal its const")); } }
    if let Some(allowed) = schema.get("enum") { if !allowed.as_array().iter().any(|candidate| same_value(value, candidate)) { out.push(format!("{path} must be an allowed enum value")); } }
    if let Some(kind) = schema.get("type") {
        let kinds: Vec<&str> = match kind { Json::Arr(rows) => rows.iter().filter_map(Json::as_str).collect(), other => other.as_str().into_iter().collect() };
        if !kinds.iter().any(|kind| kind_matches(kind, value)) { out.push(format!("{path} must be {}", kinds.join(","))); return; }
    }
    if let Json::Str(text) = value {
        let length = text.chars().count() as f64;
        if number(schema, "minLength").is_some_and(|minimum| length < minimum) { out.push(format!("{path} must contain at least {} character(s)", shown(number(schema, "minLength").unwrap_or(0.0)))); }
        if number(schema, "maxLength").is_some_and(|maximum| length > maximum) { out.push(format!("{path} must contain at most {} character(s)", shown(number(schema, "maxLength").unwrap_or(0.0)))); }
        if let Some(pattern) = schema.get("pattern").and_then(Json::as_str) {
            if PatternMatcher::compile(pattern).is_ok_and(|matcher| !matcher.is_match(text)) { out.push(format!("{path} must match {pattern}")); }
        }
    }
    if let Some(actual) = value.as_f64().filter(|_| matches!(value, Json::Int(_) | Json::Float(_))) {
        if number(schema, "minimum").is_some_and(|minimum| actual < minimum) { out.push(format!("{path} must be at least {}", shown(number(schema, "minimum").unwrap_or(0.0)))); }
        if number(schema, "maximum").is_some_and(|maximum| actual > maximum) { out.push(format!("{path} must be at most {}", shown(number(schema, "maximum").unwrap_or(0.0)))); }
    }
    if let Json::Arr(items) = value {
        let length = items.len() as f64;
        if number(schema, "minItems").is_some_and(|minimum| length < minimum) { out.push(format!("{path} must contain at least {} item(s)", shown(number(schema, "minItems").unwrap_or(0.0)))); }
        if number(schema, "maxItems").is_some_and(|maximum| length > maximum) { out.push(format!("{path} must contain at most {} item(s)", shown(number(schema, "maxItems").unwrap_or(0.0)))); }
        if schema.get("uniqueItems").and_then(Json::as_bool) == Some(true) {
            let mut seen = std::collections::BTreeSet::new();
            if items.iter().any(|item| !seen.insert(canonical(item))) { out.push(format!("{path} items must be unique")); }
        }
        if let Some(child) = schema.get("items").filter(|child| matches!(child, Json::Obj(_))) {
            for (index, item) in items.iter().enumerate() { schema_errors(root, child, item, &format!("{path}/{index}"), out); }
        }
    }
    if let Json::Obj(rows) = value {
        let size = rows.len() as f64;
        if number(schema, "minProperties").is_some_and(|minimum| size < minimum) { out.push(format!("{path} must contain at least {} property(s)", shown(number(schema, "minProperties").unwrap_or(0.0)))); }
        if number(schema, "maxProperties").is_some_and(|maximum| size > maximum) { out.push(format!("{path} must contain at most {} property(s)", shown(number(schema, "maxProperties").unwrap_or(0.0)))); }
        for key in schema.get("required").map(Json::as_array).unwrap_or(&[]).iter().filter_map(Json::as_str) { if value.get(key).is_none() { out.push(format!("{path}/{key} is required")); } }
        let properties = schema.get("properties");
        for (key, child) in properties.map(Json::entries).unwrap_or(&[]) { if let Some(row) = value.get(key) { schema_errors(root, child, row, &format!("{path}/{key}"), out); } }
        for (key, row) in rows {
            if properties.is_some_and(|known| known.get(key).is_some()) { continue; }
            match schema.get("additionalProperties") {
                Some(Json::Bool(false)) => out.push(format!("{path}/{key} is not allowed")),
                Some(extra @ Json::Obj(_)) => schema_errors(root, extra, row, &format!("{path}/{key}"), out),
                _ => {}
            }
        }
    }
}

fn catalog(key: &str, en: &str, de: &str) -> Refusal { Refusal::catalog("invalid", &format!("native-build.{key}"), &Json::obj(), en.to_owned(), de.to_owned()) }

/// 🧲️ Admits only a plan that satisfies the first-party schema and names every pass, package and job once; the plan is returned unchanged.
pub fn admit_plan(value: &Json) -> Result<&Json, Refusal> {
    let mut errors = Vec::new();
    schema_errors(native_build_schema(), native_build_schema(), value, "", &mut errors);
    let invalid = |detail: String| Refusal::plain(format!("Invalid native build plan: {detail}"), format!("Ungültiger nativer Build-Plan: {detail}"));
    if !errors.is_empty() { return Err(invalid(errors.join("; "))); }
    let passes = value.get("passes").map(Json::as_array).unwrap_or(&[]);
    let unique = |names: Vec<&str>| { let mut seen = std::collections::BTreeSet::new(); names.into_iter().all(|name| seen.insert(name.to_owned())) };
    if !unique(passes.iter().filter_map(|pass| pass.get("id").and_then(Json::as_str)).collect()) { return Err(invalid("duplicate pass id".to_owned())); }
    for pass in passes {
        let id = pass.get("id").and_then(Json::as_str).unwrap_or("");
        if !unique(pass.get("packages").map(Json::as_array).unwrap_or(&[]).iter().filter_map(|row| row.get("name").and_then(Json::as_str)).collect()) { return Err(invalid(format!("duplicate package in {id}"))); }
    }
    let jobs: Vec<&str> = value.get("jobs").map(Json::as_array).unwrap_or(&[]).iter().filter_map(|job| job.get("id").and_then(Json::as_str)).collect();
    if !unique(jobs.clone()) { return Err(catalog("component-pass.invalid-native-build-plan-duplicate-job-id", "Invalid native build plan: duplicate job id", "Ungültiger Native-Build-Plan: doppelte Job-ID")); }
    for dependency in value.get("stageAfter").map(Json::entries).unwrap_or(&[]).iter().flat_map(|(_, row)| row.as_array()).filter_map(Json::as_str) {
        if dependency.starts_with("job:") && !jobs.contains(&&dependency[4..]) {
            return Err(Refusal::catalog("invalid", "native-build.component-pass.invalid-native-build-plan-unknown-stage-dependency", &Json::obj().with("dependency", Json::str(dependency)), format!("Invalid native build plan: unknown stage dependency {dependency}"), format!("Ungültiger Native-Build-Plan: unbekannte Stage-Abhängigkeit {dependency}")));
        }
    }
    Ok(value)
}

/// 🧲️ Admits the primary groups of a pipeline declaration (`{prerequisites: [], jobs: [], primaryGroups}`) and returns them; absent groups are none.
pub fn admit_primary_groups(groups: Option<&Json>) -> Result<Vec<Json>, Refusal> {
    let pipeline = Json::obj().with("prerequisites", Json::arr([])).with("jobs", Json::arr([])).with_some("primaryGroups", groups.cloned());
    let schema = native_build_schema();
    let mut errors = Vec::new();
    if let Some(target) = schema.get("definitions").and_then(|rows| rows.get("PipelineV1")) { schema_errors(schema, target, &pipeline, "", &mut errors); }
    if !errors.is_empty() { let detail = errors.join("; "); return Err(Refusal::plain(format!("Invalid native build pipeline: {detail}"), format!("Ungültige native Build-Pipeline: {detail}"))); }
    Ok(pipeline.get("primaryGroups").map(Json::as_array).unwrap_or(&[]).to_vec())
}

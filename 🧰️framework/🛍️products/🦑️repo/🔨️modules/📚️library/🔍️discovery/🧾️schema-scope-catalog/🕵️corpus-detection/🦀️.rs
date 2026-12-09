//! 🕵️ Recognizes test corpus contracts and schema-shaped specimens inside JSON documents: the heuristics behind `schema-fixture-defines-schema`,
//! transcribed branch by branch from the TypeScript so both implementations judge every document alike.
//! Approximation: a `properties` value that is an array (invalid JSON Schema) counts as having no members.
//! @see ../../🧾️schema-scope-catalog/🟦️.ts

use crate::json::{Json, Object};
use semio_framework_repo_js_regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

struct Patterns {
    produced_record: Regex,
    named_corpus: Regex,
    marker: Regex,
    test_case_key: Regex,
    fixed_trials: Regex,
    fixed_refusals: Regex,
    fixed_after: Regex,
    fixed_effects: Regex,
    schema_key: Regex,
    json_schema_dialect: Regex,
}

fn patterns() -> &'static Patterns {
    static CELL: OnceLock<Patterns> = OnceLock::new();
    CELL.get_or_init(|| {
        let build = |source: &str, flags: &str| Regex::new(source, flags).unwrap_or_else(|error| panic!("static pattern {source}: {error}"));
        Patterns {
            produced_record: build(r"(?:Report|Result|Progress|Outcome|Diagnostic|Coverage)(?:V\d+)?$", "u"),
            named_corpus: build(r"(?:Fixture|Corpus|Cases|(?:^|[A-Z])Vectors?(?:File)?$)", "iu"),
            marker: build(r"(?:fixture|corpus|test[-.]cases)", "iu"),
            test_case_key: build(r"(?:^|[A-Z])(?:cases|vectors|scenarios|valid|invalid)$", "iu"),
            fixed_trials: build(r"(?:Grants|Frontiers|Cuts|budgetCases|zeroGrants)$", "u"),
            fixed_refusals: build(r"(?:^refusals$|Refusals$)", "u"),
            fixed_after: build(r"^after[A-Z]", "u"),
            fixed_effects: build(r"(?:Survives|Allocations|Readable|Mutates|Unchanged|RequiresTerminal|AfterClose|BeforeFinalReader)", "u"),
            schema_key: build(r"(?:^|[A-Z])schema$", "iu"),
            json_schema_dialect: build(r"^https?://json-schema\.org/", "u"),
        }
    })
}

fn empty() -> &'static Json {
    static CELL: OnceLock<Json> = OnceLock::new();
    CELL.get_or_init(|| Json::Object(Object::new()))
}

fn expect_key(key: &str) -> bool { key == "expect" || key == "expected" || key.strip_prefix("expected").is_some_and(|rest| rest.chars().next().is_some_and(|next| next.is_ascii_uppercase())) }

fn example_input_key(key: &str) -> bool { matches!(key, "input" | "inputs" | "value" | "values" | "payload" | "request" | "document" | "documents" | "files" | "expect") }

fn has(value: &Json, key: &str) -> bool { value.as_record().is_some_and(|object| object.has(key)) }

fn owns(value: &Json, keys: &[&str]) -> bool { keys.iter().all(|key| has(value, key)) }

fn is_number(value: Option<&Json>) -> bool { matches!(value, Some(Json::Number(_))) }

fn is_text(value: Option<&Json>) -> bool { matches!(value, Some(Json::String(_))) }

fn is_array(value: Option<&Json>) -> bool { matches!(value, Some(Json::Array(_))) }

fn text_is(value: Option<&Json>, expected: &str) -> bool { matches!(value, Some(Json::String(text)) if text == expected) }

fn bool_is(value: Option<&Json>, expected: bool) -> bool { matches!(value, Some(Json::Bool(flag)) if *flag == expected) }

fn non_negative_integer(value: Option<&Json>) -> Option<f64> { value.and_then(Json::as_number).filter(|number| number.is_finite() && number.fract() == 0.0 && *number >= 0.0) }

fn member<'a>(value: Option<&'a Json>, key: &str) -> Option<&'a Json> { value.and_then(|inner| inner.field(key)) }

fn dialect_text(text: &str) -> bool { patterns().json_schema_dialect.is_match(text) }

/// 🧠️ Recognizes JSON Schema grammar without requiring an optional dialect marker.
pub fn schema_root_authority(value: &Json) -> bool {
    let Some(node) = value.as_record() else { return false };
    if node.get("$schema").and_then(Json::as_str).is_some_and(dialect_text) { return true; }
    const TYPES: [&str; 7] = ["null", "boolean", "object", "array", "number", "string", "integer"];
    fn record(child: Option<&Json>) -> Option<&Object> { child.and_then(Json::as_record) }
    let node_type = node.get("type");
    if let Some(kind) = node_type {
        let valid = match kind {
            Json::String(text) => TYPES.contains(&text.as_str()),
            Json::Array(items) => !items.is_empty() && items.iter().all(|item| item.as_str().is_some_and(|text| TYPES.contains(&text))),
            _ => false,
        };
        if !valid { return false; }
    }
    if let Some(properties) = node.get("properties") {
        let admitted = record(Some(properties)).is_some_and(|rows| rows.values().all(|child| match child {
            Json::Bool(_) => true,
            Json::Object(inner) => inner.is_empty() || schema_root_authority(child) || inner.has("const") || is_array(inner.get("enum")),
            _ => false,
        }));
        if !admitted { return false; }
    }
    if let Some(required) = node.get("required") {
        if !required.as_array().is_some_and(|items| items.iter().all(|item| item.as_str().is_some())) { return false; }
    }
    const CONSTRAINTS: [&str; 28] = ["enum", "const", "minLength", "maxLength", "pattern", "format", "minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum", "multipleOf", "items", "additionalItems", "minItems", "maxItems", "uniqueItems", "contains", "required", "additionalProperties", "patternProperties", "propertyNames", "minProperties", "maxProperties", "dependencies", "not", "if", "then", "else"];
    const ANNOTATIONS: [&str; 10] = ["type", "title", "description", "default", "examples", "readOnly", "writeOnly", "$id", "$comment", "$schema"];
    let properties_authority = record(node.get("properties")).is_some_and(|properties| {
        !properties.is_empty() || node_type.is_some() || node.keys().all(|key| ANNOTATIONS.contains(&key) || CONSTRAINTS.contains(&key) || matches!(key, "properties" | "$defs" | "definitions" | "allOf" | "anyOf" | "oneOf") || key.starts_with("x-"))
    });
    if is_text(node.get("$ref")) || properties_authority || (node_type.is_some() && (CONSTRAINTS.iter().any(|key| node.has(key)) || node.keys().all(|key| ANNOTATIONS.contains(&key)))) { return true; }
    ["allOf", "anyOf", "oneOf"].iter().any(|key| node.get(key).and_then(Json::as_array).is_some_and(|items| !items.is_empty() && items.iter().all(|child| matches!(child, Json::Bool(_)) || schema_root_authority(child))))
        || ["$defs", "definitions"].iter().any(|key| record(node.get(key)).is_some_and(|rows| rows.values().any(schema_root_authority)))
}

/// 🧪️ Distinguishes embedded schema authority from schema-shaped input specimens.
pub fn schema_embedded_example_authority(subject: &Json) -> bool {
    match subject {
        Json::Array(items) => items.iter().any(schema_embedded_example_authority),
        Json::Object(object) => object.iter().any(|(key, value)| {
            if example_input_key(key) || key.strip_prefix("expected").is_some_and(|rest| rest.chars().next().is_none_or(|next| next.is_ascii_uppercase())) { return false; }
            if patterns().schema_key.is_match(key) {
                if let Some(schema) = value.as_record() {
                    if ["$schema", "$ref", "type", "properties", "items", "allOf", "anyOf", "oneOf", "enum", "const"].iter().any(|keyword| schema.has(keyword)) { return true; }
                }
            }
            schema_embedded_example_authority(value)
        }),
        _ => false,
    }
}

fn literal_trial_envelope(entries: &[(&str, &Json)]) -> bool {
    const AXES: [(&str, &str); 5] = [("work", "maximumItems"), ("copy", "maximumCopyBytes"), ("capacity", "maximumCapacityBytes"), ("release", "maximumReleaseBytes"), ("depth", "maximumDepth")];
    let authorities: Vec<&Json> = entries.iter().map(|(_, child)| *child).filter(|child| child.as_record().is_some() && AXES.iter().all(|(_, axis)| non_negative_integer(child.field(axis)).is_some())).collect();
    if authorities.is_empty() { return false; }
    entries.iter().any(|(key, rows)| {
        let Some(rows) = rows.as_array() else { return false };
        if rows.is_empty() { return false; }
        let trials = rows.iter().all(|row| row.as_record().is_some_and(|object| !object.has("actual") && ["input", "inputs", "operation", "setup", "grant"].iter().any(|field| object.has(field)) && object.keys().any(expect_key)));
        trials || (patterns().fixed_refusals.is_match(key) && rows.len() > 1 && authorities.iter().any(|authority| rows.iter().all(|row| {
            let axis = row.field("axis").and_then(Json::as_str).and_then(|axis| AXES.iter().find(|(name, _)| *name == axis).map(|(_, limit)| *limit));
            let value = non_negative_integer(row.field("value"));
            match (row.as_record(), axis, value) {
                (Some(_), Some(limit), Some(value)) => non_negative_integer(authority.field(limit)).is_some_and(|ceiling| value <= ceiling) && is_text(row.field("kind")),
                _ => false,
            }
        })))
    })
}

fn literal_trial_value(value: Option<&Json>) -> bool {
    value.and_then(Json::as_record).is_some_and(|object| literal_trial_envelope(&object.iter().collect::<Vec<_>>()))
}

fn hex_digest(value: Option<&Json>) -> bool { value.and_then(Json::as_str).is_some_and(|text| text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))) }

struct Corpus<'a> {
    document: &'a Json,
    produced_record: bool,
    named_corpus: bool,
    visited: [HashSet<usize>; 4],
}

fn reference_target(reference: &str) -> Option<(&str, &str)> {
    let rest = reference.strip_prefix("#/")?;
    let (keyword, name) = rest.split_once('/')?;
    ((keyword == "$defs" || keyword == "definitions") && !name.is_empty() && !name.contains('/')).then_some((keyword, name))
}

impl<'a> Corpus<'a> {
    fn inspect(&mut self, value: Option<&'a Json>, test_cases: bool, row: bool) -> bool {
        let Some(value) = value else { return false };
        if !value.is_object_like() { return false; }
        let slot = usize::from(test_cases) + 2 * usize::from(row);
        if !self.visited[slot].insert(std::ptr::from_ref(value) as usize) { return false; }
        if let Json::Array(items) = value { return items.iter().any(|child| self.inspect(Some(child), test_cases, row)); }
        let Some(node) = value.as_record() else { return false };
        let constant = node.get("const");
        if literal_trial_value(constant) { return true; }
        if let Some(rows) = constant.and_then(Json::as_array) {
            if rows.iter().any(|candidate| candidate.as_record().is_some_and(|object| object.keys().any(expect_key))) { return true; }
        }
        if let Some(envelope) = constant.and_then(Json::as_record) {
            if envelope.iter().any(|(key, rows)| ["cases", "vectors", "scenarios", "laws"].contains(&key) && rows.as_array().is_some())
                || (is_array(envelope.get("prefixTurns")) && ["maximumItems", "maximumCopyBytes", "maximumDepth", "maximumTurns"].iter().all(|key| is_number(envelope.get(key)))) { return true; }
            if let Some(tiles) = envelope.get("tiles").and_then(Json::as_array) {
                if !tiles.is_empty() && tiles.iter().all(|tile| {
                    is_text(tile.field("file")) && hex_digest(tile.field("sha256")) && is_number(tile.field("bytes"))
                        && tile.field("layers").and_then(Json::as_array).is_some_and(|layers| layers.iter().all(|layer| {
                            is_number(layer.field("features")) && layer.field("geometryTypes").and_then(Json::as_array).is_some_and(|counts| counts.iter().all(|count| matches!(count, Json::Number(_))))
                        }))
                }) { return true; }
            }
        }
        if let Some((keyword, name)) = node.get("$ref").and_then(Json::as_str).and_then(reference_target) {
            let target = self.document.field(keyword).and_then(|rows| rows.field(name));
            if self.inspect(target, test_cases, row) { return true; }
        }
        let properties = node.get("properties").and_then(Json::as_record).unwrap_or_else(|| empty().as_record().unwrap_or_else(|| unreachable!()));
        let expectations = properties.keys().filter(|key| expect_key(key)).count();
        let trial_input = ["input", "inputs", "setup", "operation", "sourceFixture"].iter().any(|key| properties.has(key));
        let measured_verification = !trial_input && ["fixture", "role", "path", "expected", "actual", "ok", "missing"].iter().all(|key| {
            properties.get(key).is_some_and(|child| child.as_record().is_some_and(|inner| text_is(inner.get("type"), if matches!(*key, "ok" | "missing") { "boolean" } else { "string" }) && !inner.has("const") && !inner.has("enum")))
        });
        let produced = self.produced_record;
        if ((!produced && !measured_verification) || (test_cases && trial_input)) && expectations > 0 && (test_cases || (self.named_corpus && row) || ["grants", "hostile", "hostiles", "sourceFixture"].iter().any(|key| properties.has(key))) { return true; }
        if !produced && test_cases && ["accepted", "valid"].iter().any(|key| properties.has(key)) { return true; }
        let marker = properties.get("schema").and_then(Json::as_record).and_then(|schema| schema.get("const"));
        if marker.and_then(Json::as_str).is_some_and(|text| patterns().marker.is_match(text)) { return true; }
        let fixed_properties: Vec<(&str, &Json)> = properties.iter().filter(|(_, child)| child.as_record().is_some_and(|inner| inner.has("const"))).collect();
        let fixed_envelope: Vec<(&str, &Json)> = fixed_properties.iter().filter_map(|(key, child)| child.field("const").map(|constant| (*key, constant))).collect();
        if literal_trial_envelope(&fixed_envelope) { return true; }
        let fixed = |key: &str| fixed_properties.iter().find(|(name, _)| *name == key).map(|(_, child)| *child);
        let fixed_const = |key: &str| fixed(key).and_then(|child| child.field("const"));
        let fields = |child: Option<&'a Json>| -> &'a Json { child.filter(|inner| inner.is_object_like()).and_then(|inner| inner.field("properties")).unwrap_or_else(|| empty()) };
        let fixed_numbers = |keys: &[&str]| keys.iter().all(|key| is_number(fixed_const(key)));
        let items = |key: &str| -> &'a Json { properties.get(key).filter(|child| child.is_object_like()).and_then(|child| child.field("items")).unwrap_or_else(|| empty()) };
        if node.get("additionalProperties").is_some_and(|flag| matches!(flag, Json::Bool(false))) {
            let owner_rows = properties.get("rows");
            let owner_pair = items("rows");
            if text_is(member(owner_rows, "type"), "array") && member(owner_rows, "minItems").and_then(Json::as_number).is_some_and(|minimum| minimum >= 3.0)
                && text_is(owner_pair.field("type"), "array") && owner_pair.field("items").and_then(Json::as_array).is_some_and(|pair| pair.len() == 2 && pair.iter().all(|item| text_is(item.field("type"), "string")))
                && owns(fields(properties.get("relay")), &["artifactRef", "role", "expectedOwner"]) { return true; }
            if is_array(fixed_const("ports")) && ["selection", "hover"].iter().all(|key| is_array(member(fixed_const(key), "ids")))
                && ["x", "y", "zoom"].iter().all(|key| is_number(member(fixed_const("viewport"), key))) && is_array(fixed_const("methods")) { return true; }
            let source_text = text_is(member(properties.get("source"), "type"), "string");
            if source_text && fixed_numbers(&["maximumBytes", "maximumItems", "maximumCopyBytes", "maximumTurns"]) { return true; }
            if owns_record(properties, &["source", "maximumItems", "maximumCopyBytes", "maximumDepth", "maximumTurns", "cancelUnits"]) && source_text && fixed_numbers(&["maximumItems", "maximumCopyBytes", "maximumDepth", "maximumTurns"]) && is_array(fixed_const("cancelUnits")) { return true; }
            if fixed_numbers(&["maximumItems", "maximumCopyBytes", "maximumDepth", "maximumTurns"]) && is_array(fixed_const("prefixTurns")) { return true; }
            if is_text(fixed_const("text")) && fixed_numbers(&["reservedCapacity", "maximumTurns"]) && ["unsupportedKind", "unsupportedFullGrantKind"].iter().any(|key| is_text(fixed_const(key))) && (fixed_numbers(&["maximumItems", "maximumCopyBytes", "maximumDepth"]) || fixed_numbers(&["logicalPage"])) { return true; }
            if owns_record(properties, &["maximumSymbols", "maximumSymbolBytes", "constructorBytes", "valid", "invalid", "large"]) { return true; }
            if owns_record(properties, &["lanes", "grants", "maximumItems", "coldBirthCredited", "terminalDropBytes"]) { return true; }
            if owns_record(properties, &["copyBytes", "grants", "cancelStops", "elements"]) { return true; }
            if owns_record(properties, &["targets", "groups", "dependencies"]) && fixed("targets").is_some() && fixed("dependencies").is_some() { return true; }
            if owns_record(properties, &["maximumBytes", "constructorAllocationBytes", "variants", "initializerOwners", "axes", "backingBytes", "terminalEmpty"]) { return true; }
            if owns_record(properties, &["wideListItems", "cancelAfter", "maximumOwnedBytes", "maximumFrontierBytes", "unknownKeyBytes", "maximumErrorBytes", "rangeListItems"]) { return true; }
            if owns_record(properties, &["fields", "maximumBytes", "tinyMaximumBytes", "cancelAt"]) && fixed("schema").is_some() { return true; }
            if ["package", "module", "manifest", "library", "mount", "dependencies", "publicEntries", "forbiddenProviders"].iter().all(|key| fixed(key).is_some()) { return true; }
            let owners = properties.get("owners");
            if owns_record(properties, &["owners", "routers", "artifactDefinitions", "inputs", "registration"]) && member(owners, "minItems").and_then(Json::as_number).is_some_and(|minimum| minimum > 0.0 && member(owners, "maxItems").and_then(Json::as_number) == Some(minimum)) { return true; }
            let revisions = properties.get("rows");
            if member(revisions, "minItems").and_then(Json::as_number).is_some_and(|minimum| minimum > 0.0 && member(revisions, "maxItems").and_then(Json::as_number) == Some(minimum)) && owns(fields(Some(items("rows"))), &["path", "originalSha256", "currentSha256"]) { return true; }
            let contexts = fields(Some(items("contexts")));
            let phases = contexts.field("phases");
            if properties.has("imports") && owns(contexts, &["id", "source", "phases"]) && owns(fields(member(phases, "items")), &["file", "projects", "packages", "locked", "targets"]) { return true; }
            if owns_record(properties, &["counts", "rows", "refused", "encodings"]) && ["owner", "table", "columns", "identity"].iter().all(|key| fixed(key).is_some()) { return true; }
            if ["renderId", "kind", "group", "handle", "label", "revision", "expectedBytes"].iter().all(|key| fixed(key).is_some()) { return true; }
            let empty_segments = fields(properties.get("emptySegments"));
            let capacity_refusal = empty_segments.field("accepted");
            if owns_record(properties, &["byteGrants", "capacityGrant", "cancelAt", "cases", "emptySegments"]) && owns(fields(Some(items("cases"))), &["code", "message", "target"]) && has(empty_segments, "count") && bool_is(member(capacity_refusal, "const"), false) { return true; }
            if owns_record(properties, &["cancelAt", "sourceUnchanged", "changedSourceAccepted"]) && bool_is(member(properties.get("sourceUnchanged"), "const"), true) && bool_is(member(properties.get("changedSourceAccepted"), "const"), false) { return true; }
            if owns_record(properties, &["bodyBytes", "text", "repeat", "originalUnchanged", "terminalEmpty"]) && fixed("bodyBytes").is_some() && ["originalUnchanged", "terminalEmpty"].iter().all(|key| bool_is(member(properties.get(key), "const"), true)) { return true; }
            if owns_record(properties, &["prefix", "prefixRepeat", "cancelAt", "comparisons", "objectEntries"]) && ["bodyBytes", "payloadChunkBytes", "treeDepth", "maximumCursorBytes"].iter().all(|key| fixed(key).is_some()) && owns(fields(Some(items("comparisons"))), &["left", "right", "ordering"]) { return true; }
            if owns_record(properties, &["initial", "first", "latest", "remote", "unsubmitted", "commandsAfterEnterAndBlur", "commandsAfterNextBlur", "draftAfterFirstEcho", "conflictAfterFirstEcho", "dirtyAfterFinalEcho"]) { return true; }
            let refusals = fields(properties.get("refusals"));
            if owns_record(properties, &["fields", "copy", "frontier", "maximumBytes", "tinyMaximumBytes", "recursiveDepth", "refusals"]) && owns(fields(properties.get("copy")), &["repeatCount", "cancelAt"]) && owns(fields(properties.get("frontier")), &["fieldCount", "cancelAt"])
                && ["ownership", "cancellation"].iter().all(|key| refusals.field(key).is_some_and(|inner| has(inner, "const"))) { return true; }
        }
        let constant_array = |child: &Json| child.field("const").is_some_and(|constant| matches!(constant, Json::Array(_)));
        let fixed_trials = fixed_properties.iter().any(|(key, child)| patterns().fixed_trials.is_match(key) && constant_array(child));
        let fixed_refusals = fixed_properties.iter().any(|(key, child)| patterns().fixed_refusals.is_match(key) && constant_array(child));
        let fixed_after_verification = fixed_properties.iter().any(|(key, child)| {
            patterns().fixed_after.is_match(key) && child.field("const").and_then(Json::as_record).is_some_and(|outcome| outcome.values().any(|inner| matches!(inner, Json::Bool(_))))
        });
        let fixed_scalar_schedules = fixed_properties.iter().filter(|(_, child)| child.field("const").and_then(Json::as_array).is_some_and(|schedule| !schedule.is_empty() && schedule.iter().all(|entry| matches!(entry, Json::Number(_))))).count();
        let sample_texts = properties.values().any(|child| child.is_object_like() && text_is(child.field("type"), "array") && text_is(member(child.field("items"), "type"), "string"));
        let fixed_ownership_move = fixed_properties.iter().any(|(_, child)| child.field("const").and_then(Json::as_record).is_some_and(|movement| movement.get("items").and_then(Json::as_number) == Some(1.0) && movement.get("copyBytes").and_then(Json::as_number) == Some(0.0)));
        if !produced && ((fixed_refusals && fixed_after_verification) || (fixed_trials && (expectations > 0 || fixed_properties.iter().any(|(key, _)| patterns().fixed_effects.is_match(key)))) || (fixed_refusals && sample_texts && fixed_scalar_schedules >= 2 && fixed_ownership_move)) { return true; }
        if properties.iter().any(|(key, child)| {
            let examples = if child.is_object_like() { child.field("const").and_then(Json::as_array) } else { None };
            examples.is_some_and(|rows| ["cases", "vectors", "scenarios", "laws"].contains(&key) || rows.iter().any(|example| example.as_record().is_some_and(|object| object.keys().any(expect_key))))
        }) { return true; }
        for (key, child) in properties.iter() {
            let nested = test_cases || patterns().test_case_key.is_match(key);
            if self.inspect(Some(child), nested, false) { return true; }
        }
        for (key, child) in node.iter() {
            if matches!(key, "properties" | "$defs" | "definitions") { continue; }
            if self.inspect(Some(child), test_cases, row || key == "items") { return true; }
        }
        false
    }
}

fn owns_record(properties: &Object, keys: &[&str]) -> bool { keys.iter().all(|key| properties.has(key)) }

/// 📜️ Recognizes test corpus contracts from their examples and expectations independently of titles.
pub fn schema_test_corpus_definition(export_id: &str, subject: &Json, document: &Json) -> bool {
    let mut corpus = Corpus {
        document,
        produced_record: patterns().produced_record.is_match(export_id),
        named_corpus: patterns().named_corpus.is_match(export_id),
        visited: [HashSet::new(), HashSet::new(), HashSet::new(), HashSet::new()],
    };
    corpus.inspect(Some(subject), false, true)
}

/// 🧬️ Whether one parsed JSON document names a json-schema.org `$schema` and so DEFINES a schema.
pub fn is_schema_definition_document(document: &Json) -> bool { document.field("$schema").and_then(Json::as_str).is_some_and(dialect_text) }

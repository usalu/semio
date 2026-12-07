//! 🔐️ Verification of exact graph publication bytes supplied by the owning store.

use semio_framework_hash::Sha256;
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, SchemaError, ValidationControl};
use serde_json::{value::RawValue, Value};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const RECEIPT_SCHEMA: &str = include_str!("../../🧬️schema/📥️authority.json");
const GRAPH_SCHEMA: &str = include_str!("../../🧬️schema/🔣️.json");
const GRAPH_LIMITS: &str = include_str!("../🧬️schema/🔣️.json");
const STORE_POLICY: &str = include_str!("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🔣️policy.json");

static SCHEMA: LazyLock<Option<OwnedJsonSchemaValidator>> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(RECEIPT_SCHEMA).ok());
static GRAPH: LazyLock<Option<OwnedJsonSchemaValidator>> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(GRAPH_SCHEMA).ok());
static POLICY: LazyLock<(usize, usize)> = LazyLock::new(|| {
    let number = |source, pointer| serde_json::from_str::<Value>(source).unwrap().pointer(pointer).unwrap().as_u64().unwrap() as usize;
    (number(STORE_POLICY, "/maximumSnapshotBytes"), number(GRAPH_LIMITS, "/definitions/Limits/const/snapshotReadChunkBytes"))
});

/// 🧾️ Facts established by the current producer and inventory, outside the cached documents.
pub struct Expected<'a> {
    pub implementation: &'a str,
    pub publication: &'a str,
    pub membership: &'a str,
}

/// 🚪️ Why the cache publication did not establish current graph authority.
#[derive(Debug, Eq, PartialEq)]
pub enum Refusal {
    Unavailable,
    Malformed,
    Stale,
    Cancelled,
}

/// 🔖️ A checked publication from a store reader that still owns its read lease.
#[derive(Debug, Eq, PartialEq)]
pub struct Publication<'a> {
    pub digest: String,
    pub source: &'a str,
}

/// 📖️ Checks both documents before use. The owning store supplies exact descriptor bytes and verifies the indexed source facts while holding its reader lease.
pub fn verify<'a>(receipt: Option<&[u8]>, source: Option<&'a [u8]>, expected: Expected<'_>,
    control: &ValidationControl, observations_hold: impl FnOnce(&str) -> Result<bool, Refusal>) -> Result<Publication<'a>, Refusal> {
    check(control)?;
    let receipt = text(receipt.ok_or(Refusal::Unavailable)?)?;
    validate(&SCHEMA, receipt, control)?;
    let receipt: BTreeMap<String, &RawValue> = serde_json::from_str(receipt).map_err(|_| Refusal::Malformed)?;
    let field = |key: &str| receipt.get(key).map(|value| value.get()).ok_or(Refusal::Malformed);
    let decoded = |key| serde_json::from_str::<String>(field(key)?).map_err(|_| Refusal::Malformed);
    let module: BTreeMap<String, String> = serde_json::from_str(field("module")?).map_err(|_| Refusal::Malformed)?;
    let observations = field("observations")?;
    let rows: Vec<Value> = serde_json::from_str(observations).map_err(|_| Refusal::Malformed)?;
    check_references(&rows, control)?;
    if module.get("implementation").map(String::as_str) != Some(expected.implementation)
        || module.get("publication").map(String::as_str) != Some(expected.publication)
        || decoded("membership")? != expected.membership {
        return Err(Refusal::Stale);
    }
    let source = text(source.ok_or(Refusal::Unavailable)?)?;
    let mut hash = Sha256::new();
    for chunk in source.as_bytes().chunks(POLICY.1) {
        check(control)?;
        hash.update(chunk);
    }
    let digest = semio_framework_hash::hex_lower(&hash.finalize());
    if decoded("graph")? != digest { return Err(Refusal::Stale); }
    validate(&GRAPH, source, control)?;
    if !observations_hold(observations)? { return Err(Refusal::Stale); }
    check(control)?;
    Ok(Publication { digest, source })
}

/// 🧮️ Validates an already decoded neutral Graph without losing its member order.
pub(crate) fn validate_ordered_graph(graph:&semio_framework_schema_validator::JsonValue,cancelled:&dyn Fn()->bool) -> Result<(),i32> {
    let schema=GRAPH.as_ref().ok_or(75)?;
    schema.validate_value_observing(graph,&ValidationControl::default(),cancelled)
        .map(|_|()).map_err(|error|match error{SchemaError::Cancelled=>130,_=>75})
}

fn text(bytes: &[u8]) -> Result<&str, Refusal> {
    if bytes.len() > POLICY.0 { return Err(Refusal::Malformed); }
    std::str::from_utf8(bytes).map_err(|_| Refusal::Malformed)
}

fn check(control: &ValidationControl) -> Result<(), Refusal> {
    if control.is_cancelled() { Err(Refusal::Cancelled) } else { Ok(()) }
}

fn validate(schema: &Option<OwnedJsonSchemaValidator>, source: &str, control: &ValidationControl) -> Result<(), Refusal> {
    check(control)?;
    schema.as_ref().ok_or(Refusal::Unavailable)?.validate_json_with_control(source, control).map_err(|error| match error {
        SchemaError::Cancelled => Refusal::Cancelled,
        SchemaError::LimitExceeded(_) => Refusal::Unavailable,
        SchemaError::Validation(_) => Refusal::Malformed,
    })?;
    Ok(())
}

fn check_references(rows: &[Value], control: &ValidationControl) -> Result<(), Refusal> {
    let mut count = 0;
    let mut roots = false;
    for entry in rows {
        check(control)?;
        let reference = |value: &Value| value.as_u64().is_some_and(|index| index < count);
        if entry.is_number() {
            if !reference(entry) { return Err(Refusal::Malformed); }
            roots = true;
            continue;
        }
        if roots || (entry["kind"] == "analysis" && !entry["fact"]["nestedObservations"].as_array().is_some_and(|rows| rows.iter().all(reference))) {
            return Err(Refusal::Malformed);
        }
        count += 1;
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn validates_exact_documents_against_the_current_producer_and_verified_facts() {
    use serde_json::json;
    use std::cell::Cell;
    let corpus: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    let source = br#"{"version":1,"projects":{},"dependencies":[]}"#;
    let digest = semio_framework_hash::sha256_hex(source);
    let expected = || Expected { implementation: &digest, publication: &digest, membership: &digest };
    let control = ValidationControl::default();
    let seen = Cell::new(0);
    for row in corpus["rows"].as_array().unwrap() {
        let receipt = json!({"version":4,"module":{"implementation":digest,"publication":digest},"membership":digest,"graph":digest,"observations":row["observations"]}).to_string();
        let candidate = verify(Some(receipt.as_bytes()), Some(source), expected(), &control, |observations| {
            seen.set(seen.get() + 1);
            assert_eq!(serde_json::from_str::<Value>(observations).unwrap(), row["observations"]);
            Ok(true)
        });
        if row["valid"] == true {
            assert_eq!(candidate.unwrap().digest, digest, "{}", row["id"]);
            assert_eq!(verify(Some(receipt.as_bytes()), Some(source), expected(), &control, |_| Ok(false)), Err(Refusal::Stale));
            assert_eq!(verify(Some(receipt.as_bytes()), None, expected(), &control, |_| panic!()), Err(Refusal::Unavailable));
            assert_eq!(verify(Some(receipt.as_bytes()), Some(b"{}"), expected(), &control, |_| panic!()), Err(Refusal::Stale));
            let foreign = Expected { membership: "other", ..expected() };
            assert_eq!(verify(Some(receipt.as_bytes()), Some(source), foreign, &control, |_| panic!()), Err(Refusal::Stale));
        } else {
            assert_eq!(candidate, Err(Refusal::Malformed), "{}", row["id"]);
        }
    }
    assert_eq!(seen.get(), 3);
    assert_eq!(verify(Some(b"{"), Some(source), expected(), &control, |_| panic!()), Err(Refusal::Malformed));
    control.cancel();
    assert_eq!(verify(None, None, expected(), &control, |_| panic!()), Err(Refusal::Cancelled));
}

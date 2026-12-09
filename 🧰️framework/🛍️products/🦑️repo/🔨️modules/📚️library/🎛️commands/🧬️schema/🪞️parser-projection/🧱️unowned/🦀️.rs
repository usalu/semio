//! 🧱️ The registry of hand-written parsers that no schema can own yet: each one validates something the normative JSON Schema does not state, so the projection must neither regenerate it nor accept new drift next to it. The registry is data (`🔣️.json`); the freshness gate fails on a drifted parser that is not listed and on a listed parser that no longer drifts, so the list only shrinks.
//! @see ../🟦️.ts
//! @see ../🧱️unowned/🟦️.ts

use semio_framework_repo_schema_json_text::{as_dict, parse_json, Failure, Value};

/// 🦑️ One hand-written parser (`path` is its repository-relative leaf) and why its schema cannot own it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnownedParser { pub path: String, pub name: String, pub reason: String }

const REGISTRY: &str = include_str!("🔣️.json");

/// 🔑️ The key a parser is looked up by.
pub fn unowned_key(path: &str, name: &str) -> String { format!("{path}\u{0}{name}") }

/// 📥️ Reads and validates the registry text; a missing reason or a malformed row is refused.
pub fn parse_unowned(text: &str) -> Result<Vec<UnownedParser>, Failure> {
    let Some(Value::Obj(document)) = parse_json(text) else { return Err(Failure::new("[schema parsers] the unowned registry is not a JSON object.", "[schema parsers] das Register der fremden Parser ist kein JSON-Objekt.")) };
    let reasons = as_dict(document.get("reasons"));
    let rows: &[Value] = match document.get("parsers") { Some(Value::Arr(rows)) => rows, _ => &[] };
    let mut parsers = Vec::new();
    for (at, row) in rows.iter().enumerate() {
        let entry = as_dict(Some(row));
        let (Some(Value::Str(path)), Some(Value::Str(name)), Some(Value::Str(reason))) = (entry.get("path"), entry.get("name"), entry.get("reason")) else { return Err(malformed(at)) };
        if !matches!(reasons.get(reason), Some(Value::Str(_))) { return Err(malformed(at)); }
        parsers.push(UnownedParser { path: path.clone(), name: name.clone(), reason: reason.clone() });
    }
    Ok(parsers)
}

fn malformed(at: usize) -> Failure {
    Failure::new(format!("[schema parsers] unowned parser {at} is malformed or names a reason the registry does not explain."), format!("[schema parsers] fremder Parser {at} ist fehlerhaft oder nennt einen Grund, den das Register nicht erklärt."))
}

/// 📚️ The registry file shipped with the projection.
pub fn load_unowned() -> Result<Vec<UnownedParser>, Failure> { parse_unowned(REGISTRY) }

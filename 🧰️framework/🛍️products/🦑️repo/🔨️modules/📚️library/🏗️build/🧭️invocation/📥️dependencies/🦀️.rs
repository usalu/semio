//! 📥️ Reads the direct dependency command against the repository's portable request contract.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::sync::LazyLock;

pub const CONTRACT: &str = include_str!("../../🧬️schema/📥️dependencies.json");
static LAW: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(CONTRACT).unwrap());
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> =
    LazyLock::new(|| OwnedJsonSchemaValidator::compile(CONTRACT).unwrap());

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode { Ensure, Lock, Sync }

#[derive(Debug, Eq, PartialEq)]
pub enum Selection<'a> { All, Scope(&'a str), Scopes(Vec<&'a str>) }

#[derive(Debug, Eq, PartialEq)]
pub struct Request<'a> {
    pub mode: Mode,
    pub selection: Selection<'a>,
}

impl Request<'_> {
    fn document(&self) -> Value {
        let mode = match self.mode { Mode::Ensure => "ensure", Mode::Lock => "lock", Mode::Sync => "sync" };
        let selection = match &self.selection {
            Selection::All => json!({"kind":"all"}),
            Selection::Scope(owner) => json!({"kind":"scope","owner":owner}),
            Selection::Scopes(owners) => json!({"kind":"scopes","owners":owners}),
        };
        json!({"mode":mode,"selection":selection})
    }
}

/// 🧾 Parses the literal command tail from its public operation owner.
pub fn read_request<'a>(args: &[&'a str]) -> Option<Request<'a>> {
    let (mode, words) = args.split_first()?;
    let mode = match *mode { "ensure" => Mode::Ensure, "lock" => Mode::Lock, "sync" => Mode::Sync, _ => return None };
    let selection = match words {
        [] if mode == Mode::Ensure => Selection::All,
        ["--all"] if mode != Mode::Ensure => Selection::All,
        ["--scope", owner] => Selection::Scope(owner),
        words if words.len() >= 4 && words.len() % 2 == 0 => {
            let maximum = LAW["definitions"]["Scopes"]["properties"]["owners"]["maxItems"].as_u64()?;
            if (words.len() / 2) as u64 > maximum { return None; }
            let owners = words.chunks_exact(2).map(|pair| (pair[0] == "--scope").then_some(pair[1])).collect::<Option<Vec<_>>>()?;
            Selection::Scopes(owners)
        }
        _ => return None,
    };
    let request = Request { mode, selection };
    VALIDATOR.validate_json(&request.document().to_string()).ok()?;
    Some(request)
}

/// 💬 Returns the authored usage diagnostic in the selected command language.
pub fn usage(language: &str) -> Option<&'static str> {
    LAW["definitions"]["Usage"]["const"].get(language)?.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_requests_match_shared_dependency_vectors() {
        let corpus: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let argv: Vec<_> = case["args"].as_array().unwrap().iter().skip(1).map(|w| w.as_str().unwrap()).collect();
            assert_eq!(read_request(&argv).unwrap().document(), case["value"]);
        }
        for args in corpus["refused"].as_array().unwrap() {
            if args[0] != "dependencies" { continue; }
            let argv: Vec<_> = args.as_array().unwrap().iter().skip(1).map(|w| w.as_str().unwrap()).collect();
            assert_eq!(read_request(&argv), None, "{argv:?}");
        }
        for row in corpus["scopeCounts"].as_array().unwrap() {
            let owners: Vec<_> = (0..row["count"].as_u64().unwrap()).map(|n| n.to_string()).collect();
            let argv: Vec<_> = std::iter::once("sync").chain(owners.iter().flat_map(|owner| ["--scope", owner.as_str()])).collect();
            assert_eq!(read_request(&argv).is_some(), row["valid"].as_bool().unwrap());
        }
        for row in corpus["ownerLengths"].as_array().unwrap() {
            let owner = row["character"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap() as usize);
            assert_eq!(read_request(&["sync", "--scope", &owner]).is_some(), row["valid"].as_bool().unwrap());
        }
        for document in corpus["refusedDocuments"].as_array().unwrap() {
            assert!(VALIDATOR.validate_json(&document.to_string()).is_err());
        }
    }
}

//! 🧾 Parses the repository Cargo ingress using its shared launcher schema.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::sync::LazyLock;

pub const CONTRACT: &str = include_str!("../🧬️schema/🔣️.json");
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(CONTRACT).unwrap());
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile(&SCHEMA["definitions"]["Request"].to_string()).unwrap()
});

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal<'a> {
    MissingDelimiter,
    RepeatedFreshLane,
    UnknownOption(&'a str),
    MissingValue(&'static str),
    MissingOptions,
    ConflictingConfiguration,
    IsolatedFreshLane,
    InvalidParallelism,
    UnknownSubcommand,
    ArgumentBounds,
    InvalidRequest,
}

fn policy() -> &'static Value {
    &SCHEMA["definitions"]["Configuration"]["const"]
}

fn option(name: &str) -> &'static str {
    policy()["options"][name].as_str().unwrap()
}

fn words(array: &Value) -> impl Iterator<Item = &str> {
    array.as_array().unwrap().iter().map(|value| value.as_str().unwrap())
}

fn kinds() -> impl Iterator<Item = &'static str> {
    words(&SCHEMA["definitions"]["Request"]["properties"]["kind"]["enum"])
}

/// 📜 The admitted Cargo ingress arguments and their unchanged literal tail.
#[derive(Debug, PartialEq, Eq)]
pub struct Request<'a> {
    store: &'a str,
    configuration: &'a str,
    parallelism: Option<u16>,
    kind: &'static str,
    fresh_lane: bool,
    cargo: &'a [&'a str],
}

impl Request<'_> {
    fn json(&self) -> Value {
        let parallelism = self.parallelism.map_or_else(|| policy()["parallelism"].clone(), |cores| json!(cores));
        let mut request = json!({"version":1,"store":self.store,"configuration":self.configuration,
            "parallelism":parallelism,"kind":self.kind,"cargo":self.cargo});
        if self.fresh_lane { request["freshLane"] = json!(true); }
        request
    }
}

/// 🛂 Validates the request without altering bytes after the first delimiter.
pub fn read_request<'a>(args: &'a [&'a str], mode: Option<&str>) -> Result<Request<'a>, Refusal<'a>> {
    use Refusal::*;
    let delimiter = policy()["delimiter"].as_str().unwrap();
    let boundary = args.iter().position(|word| *word == delimiter).ok_or(MissingDelimiter)?;
    let (head, cargo) = (&args[..boundary], &args[boundary+1..]);
    let fresh_flag = option("freshLane");
    let count = head.iter().filter(|word| **word == fresh_flag).count();
    if count > 1 { return Err(RepeatedFreshLane); }
    let mut args = head.iter().copied().filter(|word| *word != fresh_flag);
    let [mut store, mut configuration, mut parallelism] = [None; 3];
    while let Some(word) = args.next() {
        let (name, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        let Some((declared, field)) = [
            (option("store"), &mut store),
            (option("configuration"), &mut configuration),
            (option("parallelism"), &mut parallelism),
        ].into_iter().find(|(flag, field)| name == *flag && field.is_none()) else { return Err(UnknownOption(word)); };
        *field = Some(value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with('-')).ok_or(MissingValue(declared))?);
    }
    let (store, configuration) = store.zip(configuration).ok_or(MissingOptions)?;
    if mode.is_some_and(|mode| mode != configuration) { return Err(ConflictingConfiguration); }
    if count == 1 && store != "shared" { return Err(IsolatedFreshLane); }
    let parallelism = match parallelism {
        None => None,
        Some(text) if text.len() <= 4 && !text.starts_with('0') && text.bytes().all(|byte| byte.is_ascii_digit()) => {
            Some(text.parse::<u16>().map_err(|_| InvalidParallelism)?)
        }
        Some(_) => return Err(InvalidParallelism),
    };
    let command = cargo.first().ok_or(UnknownSubcommand)?;
    let kind = kinds().find(|kind| words(&policy()["subcommands"][kind]).any(|name| name == *command)).ok_or(UnknownSubcommand)?;
    let limit = |name: &str| policy()[name].as_u64().unwrap() as usize;
    if cargo.len() > limit("maximumArguments") || cargo.iter().any(|word| word.contains('\0') || word.encode_utf16().count() > limit("maximumArgumentLength")) {
        return Err(ArgumentBounds);
    }
    let request = Request { store, configuration, parallelism, kind, fresh_lane: count == 1, cargo };
    REQUEST.is_valid_json(&request.json().to_string()).then_some(request).ok_or(InvalidRequest)
}

/// 💬 Renders the localized public cargo usage refusal from the shared contract.
pub fn diagnostic(refusal: &Refusal<'_>, language: &str) -> String {
    use Refusal::*;
    let (code, option_name) = match refusal {
        MissingDelimiter => ("missingDelimiter", None),
        RepeatedFreshLane => ("repeatedFreshLane", None),
        UnknownOption(flag) => ("unknownOption", Some(*flag)),
        MissingValue(flag) => ("missingValue", Some(*flag)),
        MissingOptions => ("missingOptions", None),
        ConflictingConfiguration => ("conflictingConfiguration", None),
        IsolatedFreshLane => ("isolatedFreshLane", None),
        InvalidParallelism => ("invalidParallelism", None),
        UnknownSubcommand => ("unknownSubcommand", None),
        ArgumentBounds => ("argumentBounds", None),
        InvalidRequest => ("invalidRequest", None),
    };
    let message = SCHEMA["definitions"]["ArgumentDiagnostics"]["const"][code][language].as_str().unwrap();
    match refusal {
        MissingOptions => message.replace("{stores}", &words(&policy()["stores"]).collect::<Vec<_>>().join("|"))
            .replace("{configurations}", &words(&policy()["configurations"]).collect::<Vec<_>>().join("|")),
        UnknownSubcommand => message.replace("{subcommands}", &kinds().flat_map(|kind| words(&policy()["subcommands"][kind])).collect::<Vec<_>>().join(", ")),
        _ => option_name.map_or_else(|| message.to_owned(), |flag| message.replace("{option}", flag)),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

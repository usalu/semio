//! 🧭️ Parses the authored public serve operations before local I/O.

use super::{diagnostic, message, NAME, POLICY};
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, io};

#[derive(Debug)]
pub(super) struct Fault {
    pub(super) key: &'static str,
    fields: Vec<(&'static str, String)>,
}

impl Fault {
    pub(super) fn new(key: &'static str, fields: &[(&'static str, &str)]) -> Self {
        Self { key, fields: fields.iter().map(|(key, value)| (*key, (*value).to_owned())).collect() }
    }

    pub(super) fn emit(&self, language: &str) -> io::Result<()> {
        let fields = self.fields.iter().map(|(key, value)| (*key, value.as_str())).collect::<Vec<_>>();
        diagnostic(&message(language, self.key, &fields))
    }
}

pub(super) struct Options<'a> {
    pub(super) values: BTreeMap<&'a str, &'a str>,
    pub(super) flags: BTreeSet<&'a str>,
    pub(super) words: Vec<&'a str>,
    pub(super) forwarded: &'a [String],
}

pub(super) fn options<'a>(args: &'a [String], valued: &Value, plain: &Value, forward: bool) -> Result<Options<'a>, Fault> {
    let mut parsed = Options { values: BTreeMap::new(), flags: BTreeSet::new(), words: Vec::new(), forwarded: &[] };
    let mut at = 0;
    while let Some(word) = args.get(at) {
        at += 1;
        if word == "--" && forward {
            parsed.forwarded = &args[at..];
            break;
        }
        let Some(option) = word.strip_prefix("--") else {
            if word.starts_with('-') { return Err(Fault::new("option.unknown", &[("option", word)])); }
            parsed.words.push(word.as_str());
            continue;
        };
        let (key, inline) = option.split_once('=').map_or((option, None), |(key, value)| (key, Some(value)));
        let allowed = |list: &Value| list.as_array().is_some_and(|names| names.iter().any(|entry| entry.as_str() == Some(key)));
        if allowed(valued) || key == "language" {
            let from_next = inline.is_none();
            let value = inline.or_else(|| args.get(at).map(String::as_str)).filter(|value| !value.is_empty())
                .ok_or_else(|| Fault::new("option.value", &[("option", &format!("--{key}"))]))?;
            if from_next { at += 1; }
            parsed.values.insert(key, value);
        } else if allowed(plain) && inline.is_none() {
            parsed.flags.insert(key);
        } else {
            return Err(Fault::new("option.unknown", &[("option", word)]));
        }
    }
    Ok(parsed)
}

pub(super) fn positive(values: &BTreeMap<&str, &str>, flag: &str, default: &str) -> Result<f64, Fault> {
    let Some(value) = values.get(flag) else { return Ok(POLICY[default].as_f64().expect("serve numeric default")); };
    let text = value.trim();
    let lowered = text.to_ascii_lowercase();
    let radix = [("0x", 16), ("0o", 8), ("0b", 2)].into_iter().find(|(prefix, _)| lowered.starts_with(*prefix));
    let number = match radix {
        Some((_, radix)) => u64::from_str_radix(&text[2..], radix).ok().map(|parsed| parsed as f64),
        None => text.parse::<f64>().ok(),
    };
    let maximum = POLICY["maximumNumericArgument"].as_f64().expect("serve numeric bound");
    number.filter(|value| value.is_finite() && *value > 0.0 && *value <= maximum)
        .ok_or_else(|| Fault::new("option.number", &[("option", &format!("--{flag}")), ("value", value)]))
}

pub(super) enum Request<'a> {
    Start(&'a [String]), List, Status(&'a str), Wait(&'a str, f64), Logs(&'a str, usize, bool), Stop(&'a str, f64),
}

pub(super) fn route(args: &[String]) -> Option<Result<(Request<'_>, bool), Fault>> {
    let index = super::version::native_build_operation_index(args)?;
    if args.get(index)?.as_str() != "serve" { return None; }
    let mut tail = &args[index + 1..];
    if tail.iter().take_while(|word| word.as_str() != "--").any(|word| matches!(word.as_str(), "-h" | "--help")) {
        return None;
    }
    while let Some((first, rest)) = tail.split_first() {
        if first.starts_with("--language=") {
            tail = rest;
        } else if first == "--language" && !rest.is_empty() {
            tail = &rest[1..];
        } else {
            break;
        }
    }
    Some(request(tail))
}

fn request(args: &[String]) -> Result<(Request<'_>, bool), Fault> {
    let Some((verb, args)) = args.split_first() else { return Err(Fault::new("usage", &[])); };
    if verb == "start" { return Ok((Request::Start(args), false)); }
    let policy = &POLICY["queryOptions"][verb.as_str()];
    let Some(operand) = policy["operand"].as_str() else { return Err(Fault::new("usage", &[])); };
    let parsed = options(args, &policy["valued"], &policy["plain"], false)?;
    let name = match (operand, parsed.words.as_slice()) {
        ("none" | "optional", []) => "",
        ("required", []) => return Err(Fault::new("id.required", &[])),
        ("required" | "optional", [name]) if NAME.is_match(name) => *name,
        ("required" | "optional", [name]) => return Err(Fault::new("name.invalid", &[("name", name)])),
        _ => return Err(Fault::new("usage", &[])),
    };
    let request = match verb.as_str() {
        "list" | "status" if name.is_empty() => Request::List,
        "status" => Request::Status(name),
        "wait" => Request::Wait(name, positive(&parsed.values, "timeout", "readySeconds")?),
        "stop" => Request::Stop(name, positive(&parsed.values, "timeout", "stopSeconds")?),
        "logs" => Request::Logs(name, positive(&parsed.values, "tail", "defaultTail")?.floor() as usize, parsed.flags.contains("follow")),
        _ => return Err(Fault::new("usage", &[])),
    };
    Ok((request, parsed.flags.contains("json")))
}

#[cfg(test)]
#[test]
fn public_serve_claims_the_authored_routes_and_refusals() {
    use serde_json::{json, Map};
    let rows: Vec<Value> = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/native-route.json")).unwrap();
    for row in rows {
        let argv: Vec<String> = serde_json::from_value(row["argv"].clone()).unwrap();
        let actual = match route(&argv) {
            None => json!({"kind":"skipped"}),
            Some(Err(fault)) => {
                let fields: Map<String, Value> = fault.fields.into_iter().map(|(key, value)| (key.to_owned(), Value::String(value))).collect();
                json!({"error":fault.key,"fields":fields})
            }
            Some(Ok((request, json))) => match request {
                Request::Start(args) => json!({"kind":"start","args":args}),
                Request::List => json!({"kind":"list","json":json}),
                Request::Status(name) => json!({"kind":"status","name":name,"json":json}),
                Request::Wait(name, seconds) => json!({"kind":"wait","name":name,"seconds":seconds,"json":json}),
                Request::Logs(name, tail, follow) => json!({"kind":"logs","name":name,"tail":tail,"follow":follow}),
                Request::Stop(name, seconds) => json!({"kind":"stop","name":name,"seconds":seconds,"json":json}),
            },
        };
        assert_eq!(actual, row["record"], "{argv:?}");
    }
}

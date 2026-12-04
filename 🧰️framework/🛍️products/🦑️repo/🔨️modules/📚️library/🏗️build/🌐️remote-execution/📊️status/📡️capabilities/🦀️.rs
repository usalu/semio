//! 📡️ Decodes the REAPI capabilities observation with the authored message numbers.

use super::{object, parse, Value};
use std::sync::LazyLock;

const SCHEMA: &str = include_str!("../../📡️wire/📋️messages/🔣️.json");
const SERVICE: &str = "build.bazel.remote.execution.v2.Capabilities";
const DIGEST: &str = "build.bazel.remote.execution.v2.DigestFunction.Value";
static TAGS: LazyLock<Layout> = LazyLock::new(|| Layout::from_schema(&parse(SCHEMA).expect("REAPI message schema")));

struct Layout {
    cache: u64,
    execution: u64,
    low: u64,
    high: u64,
    digests: u64,
    enabled: u64,
    major: u64,
    minor: u64,
    sha256: i64,
}

impl Layout {
    fn from_schema(schema: &Value) -> Self {
        let messages = &schema["messages"];
        let method = &schema["services"][SERVICE]["GetCapabilities"];
        let response = &messages[method["response"].as_str().expect("capability response")];
        let field = |message: &Value, name: &str| {
            message.as_array().unwrap().iter().find(|field| field["name"].as_str() == Some(name)).expect("authored capability field").clone()
        };
        let number = |row: &Value| row["number"].as_u64().expect("authored protobuf tag");
        let message = |row: &Value| &messages[row["message"].as_str().expect("nested capability field")];
        let cache = field(response, "cache_capabilities");
        let execution = field(response, "execution_capabilities");
        let low = field(response, "low_api_version");
        let high = field(response, "high_api_version");
        let version = message(&low);
        assert_eq!(low["message"], high["message"]);
        Self {
            cache: number(&cache), execution: number(&execution), low: number(&low), high: number(&high),
            digests: number(&field(message(&cache), "digest_functions")), enabled: number(&field(message(&execution), "exec_enabled")),
            major: number(&field(version, "major")), minor: number(&field(version, "minor")),
            sha256: schema["enums"][DIGEST]["SHA256"].as_i64().expect("authored SHA256 number"),
        }
    }
}

#[derive(Clone, Copy)]
enum Wire<'a> { Number(i64), Bytes(&'a [u8]), Fixed }

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, amount: usize) -> Result<&'a [u8], &'static str> {
        let (value, rest) = self.0.split_at_checked(amount).ok_or("Truncated field")?;
        self.0 = rest;
        Ok(value)
    }

    fn varint(&mut self) -> Result<i64, &'static str> {
        let mut result = 0u64;
        for offset in 0..10 {
            let (&byte, rest) = self.0.split_first().ok_or("Truncated varint")?;
            self.0 = rest;
            if offset == 9 && byte > 1 { return Err("Varint too long"); }
            result |= u64::from(byte & 0x7f) << (offset * 7);
            if byte < 128 {
                let signed = result as i64;
                if signed.unsigned_abs() > 9_007_199_254_740_991 { return Err("Integer out of range"); }
                return Ok(signed);
            }
        }
        Err("Varint too long")
    }

    fn field(&mut self) -> Result<Option<(u64, Wire<'a>)>, &'static str> {
        if self.0.is_empty() { return Ok(None); }
        let key = u64::try_from(self.varint()?).map_err(|_| "Field number required")?;
        if key >> 3 == 0 { return Err("Field number required"); }
        let value = match key & 7 {
            0 => Wire::Number(self.varint()?),
            1 => { self.take(8)?; Wire::Fixed }
            2 => {
                let amount = usize::try_from(self.varint()?).map_err(|_| "Truncated field")?;
                Wire::Bytes(self.take(amount)?)
            }
            5 => { self.take(4)?; Wire::Fixed }
            _ => return Err("Unsupported wire type"),
        };
        Ok(Some((key >> 3, value)))
    }
}

fn scalar(bytes: &[u8], key: u64, switched: Option<u64>) -> Result<(i64, i64), &'static str> {
    let mut reader = Reader(bytes);
    let mut pair = (0, 0);
    while let Some((tag, entry)) = reader.field()? {
        if let Wire::Number(value) = entry {
            if tag == key { pair.0 = value; }
            if Some(tag) == switched { pair.1 = value; }
        }
    }
    Ok(pair)
}

fn cache(bytes: &[u8], key: u64, sha256: i64) -> Result<Vec<Value>, &'static str> {
    let mut reader = Reader(bytes);
    let mut result = Vec::new();
    let name = |value: i64| if value == sha256 { "SHA256".into() } else { Value::from(value.to_string()) };
    while let Some((tag, entry)) = reader.field()? {
        if tag != key { continue; }
        match entry {
            Wire::Number(value) => result.push(name(value)),
            Wire::Bytes(bytes) => {
                let mut packed = Reader(bytes);
                while !packed.0.is_empty() { result.push(name(packed.varint()?)); }
            }
            Wire::Fixed => {}
        }
    }
    Ok(result)
}

pub(super) fn status(bytes: &[u8], milliseconds: u64) -> Result<Value, &'static str> {
    let layout = &*TAGS;
    let mut reader = Reader(bytes);
    let (mut digests, mut execution, mut versions) = (Vec::new(), false, [None, None]);
    while let Some((tag, field)) = reader.field()? {
        let Wire::Bytes(data) = field else { continue; };
        if tag == layout.cache { digests = cache(data, layout.digests, layout.sha256)?; }
        else if tag == layout.execution { execution = scalar(data, layout.enabled, None)?.0 != 0; }
        else if tag == layout.low || tag == layout.high {
            let (major, minor) = scalar(data, layout.major, Some(layout.minor))?;
            versions[usize::from(tag == layout.high)] = Some(Value::from(format!("{major}.{minor}")));
        }
    }
    Ok(object([
        ("capabilities", true.into()), ("execution", execution.into()), ("apiVersions", Value::Array(versions.into_iter().flatten().collect())),
        ("digestFunctions", Value::Array(digests)), ("probe", probe(true, milliseconds, "")),
    ]))
}

pub(super) fn failed(milliseconds: u64, detail: &str) -> Value {
    object([
        ("capabilities", false.into()), ("execution", false.into()), ("apiVersions", Value::Array(Vec::new())),
        ("digestFunctions", Value::Array(Vec::new())), ("probe", probe(false, milliseconds, detail)),
    ])
}

fn probe(reachable: bool, milliseconds: u64, detail: &str) -> Value {
    object([("reachable", reachable.into()), ("milliseconds", milliseconds.into()), ("detail", detail.into())])
}

//! 🔬️ Observes verbatim green contract witnesses in one retained frontend.

use semio_framework_filesystem_workspace::Workspace;
use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_io_base64::{base64_standard_decode_controlled, Base64Control};
use semio_framework_process_stdio::{read_stdin_prefix, WorkerOutput};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{ffi::OsString, io, path::PathBuf, sync::LazyLock, time::Duration};

const SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(SCHEMA).expect("green observation contract"));
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> =
    LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("green observation schema"));

fn port() -> &'static Value {
    &CONTRACT["definitions"]["Worker"]["const"]
}

fn limit(field: &str) -> u64 {
    port()[field].as_u64().expect("green observation bound")
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct Claim {
    sha256: String,
    byte_length: u64,
}

#[derive(Deserialize)]
struct Request {
    version: u8,
    frontend: String,
    expected: Claim,
    witnesses: Vec<String>,
}

#[derive(Serialize)]
struct Reply {
    version: u8,
    frontend: Claim,
    matches: Vec<bool>,
}

struct Witness {
    bytes: Vec<u8>,
    prefix: Vec<usize>,
    matched: usize,
}

impl Witness {
    fn new(bytes: Vec<u8>) -> Self {
        let mut prefix = vec![0; bytes.len()];
        let mut matched = 0;
        for index in 1..bytes.len() {
            matched = Self::advance(&bytes, &prefix, matched, bytes[index]);
            prefix[index] = matched;
        }
        Self { bytes, prefix, matched: 0 }
    }

    fn advance(bytes: &[u8], prefix: &[usize], mut matched: usize, byte: u8) -> usize {
        while matched > 0 && bytes[matched] != byte {
            matched = prefix[matched - 1];
        }
        matched + usize::from(bytes[matched] == byte)
    }

    fn found(&self) -> bool {
        self.matched == self.bytes.len()
    }

    fn observe(&mut self, chunk: &[u8]) {
        if self.found() {
            return;
        }
        for &byte in chunk {
            self.matched = Self::advance(&self.bytes, &self.prefix, self.matched, byte);
            if self.found() {
                return;
            }
        }
    }
}

fn request(source: &str, cancelled: &dyn Fn() -> bool) -> Option<(Request, Vec<Witness>)> {
    VALIDATOR.validate_document_observing(source, &ValidationControl::default(), cancelled).ok()?;
    let request: Request = serde_json::from_str(source).ok()?;
    let mut budget = limit("maximumWitnessBytes") as usize;
    let mut witnesses = Vec::with_capacity(request.witnesses.len());
    for encoded in &request.witnesses {
        let bytes = base64_standard_decode_controlled(encoded.as_bytes(), &mut Base64Control {
            maximum_output_bytes: budget,
            progress: &mut |_| !cancelled(),
        }).ok()?;
        budget -= bytes.len();
        witnesses.push(Witness::new(bytes));
    }
    Some((request, witnesses))
}

fn observe(
    root: PathBuf,
    request: Request,
    mut witnesses: Vec<Witness>,
    cancelled: &dyn Fn() -> bool,
) -> Option<Reply> {
    let workspace = Workspace::new(root).ok()?;
    let mut hash = Sha256::new();
    let facts = workspace.observe_file_bytes(
        &request.frontend,
        request.expected.byte_length,
        cancelled,
        &mut |chunk| {
            hash.update(chunk);
            for witness in &mut witnesses {
                witness.observe(chunk);
            }
        },
    ).ok()?;
    let frontend = Claim { sha256: hex_lower(&hash.finalize()), byte_length: facts.byte_length() };
    if cancelled() || request.expected != frontend {
        return None;
    }
    Some(Reply { version: request.version, frontend, matches: witnesses.iter().map(Witness::found).collect() })
}

/// 🧾️ Returns evidence only for the exact caller-qualified release frontend under the current artifact root.
pub fn try_run(args: &[OsString], cancelled: &(dyn Fn() -> bool + Sync)) -> Option<i32> {
    let argument = port()["argument"].as_str().expect("green observation argument");
    if !args.first().is_some_and(|value| value.as_os_str() == std::ffi::OsStr::new(argument)) {
        return None;
    }
    if args.len() == 2 && args[1] == port()["capabilityArgument"].as_str().expect("green observation capability argument") {
        return Some(publish(&CONTRACT["definitions"]["Capability"]["const"], cancelled));
    }
    if args.len() != 1 {
        return Some(2);
    }
    let maximum = limit("maximumRequestBytes");
    let unavailable = limit("unavailable") as i32;
    let input = match read_stdin_prefix(maximum + 1, Duration::from_millis(limit("maximumInputMilliseconds")), cancelled) {
        Ok(bytes) => bytes,
        Err(_) if cancelled() => return Some(130),
        Err(error) if error.kind() == io::ErrorKind::TimedOut => return Some(unavailable),
        Err(_) => return Some(2),
    };
    if input.len() as u64 > maximum {
        return Some(unavailable);
    }
    let Some((request, witnesses)) = std::str::from_utf8(&input).ok().and_then(|source| request(source, cancelled)) else {
        return Some(if cancelled() { 130 } else { 2 });
    };
    let idle = Duration::from_millis(limit("maximumIdleReadMilliseconds"));
    let observation = semio_framework_store_gate::read_progressing(idle, Some(cancelled), move |checkpoint| {
        observe(std::env::current_dir().ok()?, request, witnesses, checkpoint)
    });
    if cancelled() {
        return Some(130);
    }
    let Ok(Some(reply)) = observation else { return Some(unavailable); };
    Some(publish(&reply, cancelled))
}

fn publish(reply: &impl Serialize, cancelled: &dyn Fn() -> bool) -> i32 {
    let mut bytes = serde_json::to_vec(reply).expect("green observation reply");
    bytes.push(b'\n');
    if bytes.len() as u64 > limit("maximumReplyBytes") {
        return limit("unavailable") as i32;
    }
    let result = WorkerOutput::stdout(cancelled).and_then(|output| output.send(bytes));
    if cancelled() { 130 } else if result.is_ok() { 0 } else { 1 }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

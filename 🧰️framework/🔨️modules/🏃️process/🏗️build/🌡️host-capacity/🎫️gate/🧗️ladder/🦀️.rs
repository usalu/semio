//! 🧗️ Authenticates and projects capacity ladder sidecars for an exact grant.

use super::{record_schema, HOST_SCHEMA};
use semio_framework_filesystem_workspace::{EntryFacts, Workspace};
use serde_json::Value;
use std::{path::Path, time::{SystemTime, UNIX_EPOCH}};

const MAXIMUM_BYTES: u64 = 4096;
const MAXIMUM_SAFE: u64 = (1 << 53) - 1;

fn protocol() -> &'static Value { &HOST_SCHEMA["definitions"]["Protocol"]["const"] }
fn valid(shape: &str, value: &Value) -> bool {
    record_schema::validates(value, &HOST_SCHEMA["definitions"][shape], &HOST_SCHEMA)
}

fn milliseconds(stamp: SystemTime) -> Option<u64> {
    u64::try_from(stamp.duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()
}

/// 🔑️ Parses a closed scalar record without accepting repeated JSON keys.
fn parse(bytes: &[u8], shape: &str) -> Option<Value> {
    if bytes.len() as u64 > MAXIMUM_BYTES { return None; }
    let value: Value = serde_json::from_slice(bytes).ok()?;
    let fields = value.as_object()?;
    (valid(shape, &value) && bytes.iter().filter(|&&byte| byte == b':').count() == fields.len()).then_some(value)
}

fn project(grant: &mut Value, ladder: Value, modified: u64, now: u64) -> Option<()> {
    let admitted = grant["admittedAtMs"].as_u64()?;
    if modified < admitted || modified > now || now > MAXIMUM_SAFE { return None; }
    if ladder.get("priority").is_some() && grant["priority"] != "batch" { return None; }
    let Value::Object(mut fields) = ladder else { return None };
    if let Some(since) = fields.get("servingSinceMs") {
        let since = since.as_u64()?;
        if since < admitted || since > modified || grant["operation"] != "interactive-service" { return None; }
        if grant.get("rebuildBookedAtMs").is_some() || grant["phase"] == "rebuild" || grant.get("lentSinceMs").is_some() {
            fields.remove("servingSinceMs");
        }
    }
    grant.as_object_mut()?.extend(fields);
    Some(())
}

/// 📂️ Reads exact, completed sidecars from one anchored grants directory.
pub struct Reader { directory: Workspace, device: u64 }

impl Reader {
    /// 📍️ Opens the grants directory without traversing links.
    pub fn open(directory: &Path) -> Option<Self> {
        let directory = Workspace::new(directory).ok()?;
        let device = directory.root_identity().ok()?.0;
        Some(Self { directory, device })
    }

    fn read(&self, name: &str, maximum: u64, cancelled: &dyn Fn() -> bool) -> Option<(Vec<u8>, EntryFacts)> {
        let mut bytes = Vec::new();
        let facts = self.directory.observe_owned_file_bytes(name, maximum, Some(self.device), cancelled,
            &mut |part| bytes.extend_from_slice(part)).ok()??;
        Some((bytes, facts))
    }

    fn ladder(&self, row: &Value, cancelled: &dyn Fn() -> bool) -> Option<(String, Value, EntryFacts)> {
        let id = row["id"].as_str()?;
        if !(8..=32).contains(&id.len()) || !id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')) {
            return None;
        }
        let name = format!("{id}{}", protocol()["ladderSuffix"].as_str()?);
        let (bytes, facts) = self.read(&name, MAXIMUM_BYTES, cancelled)?;
        Some((name, parse(&bytes, "GrantLadder")?, facts))
    }

    /// 🔒️ Projects a sidecar after the writer transaction authenticated the base grant.
    pub(super) fn project_locked(&self, row: &mut Value, cancelled: &dyn Fn() -> bool) -> Option<()> {
        let (_, ladder, facts) = self.ladder(row, cancelled)?;
        project(row, ladder, milliseconds(facts.modified?)?, milliseconds(SystemTime::now())?)
    }

    /// 🔎️ Projects a sidecar after an independent caller identified the living owner and the anchored current publication agrees.
    pub fn project_current(&self, row: &mut Value, now: u64, cancelled: &dyn Fn() -> bool) -> Option<()> {
        let (name, ladder, facts) = self.ladder(row, cancelled)?;
        let id = row["id"].as_str()?;
        let (format, _) = self.read(&format!("{id}{}", protocol()["formatSuffix"].as_str()?), MAXIMUM_BYTES, cancelled)?;
        let marker = parse(&format, "GrantFormat")?;
        if marker["format"] != protocol()["grantFormat"] { return None; }
        let (base, _) = self.read(&format!("{id}.json"), protocol()["maximumFileBytes"].as_u64()?, cancelled)?;
        if serde_json::from_slice::<Value>(&base).ok()? != *row
            || self.directory.entry_facts(&name, cancelled).ok()?.as_ref() != Some(&facts) {
            return None;
        }
        project(row, ladder, milliseconds(facts.modified?)?, now)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

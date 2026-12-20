//! ✂️ The live applied cut of this machine's replica (`.cache/f/replica-cut.json`, schema `ReplicaCutRecord`): the segment and byte of every origin the replica daemon has applied, served only while fresh and of the closed shape. The worker of a remote request answers its revision check from it, never from the attestation.
//! @see ../../🧬️schema/🔣️.json `ReplicaCutRecord`, `ReplicaCutPolicy`
//! @see ../../../../../🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts the TypeScript twin and the writer

use semio_framework_repo_fleet_status::text::SCHEMA;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, io::{self, Read}, path::Path, sync::{mpsc::Sender, LazyLock}};

struct Bound { file: String, maximum_bytes: u64, fresh: u64, maximum_origins: u64, record: OwnedJsonSchemaValidator }

/// 📌️ The policy and the record validator of a schema, bound once; `None` when the schema does not carry the cut (a typed refusal of the reader: nothing is served, nothing panics).
fn bind(schema: &Value) -> Option<Bound> {
    let policy = &schema["definitions"]["ReplicaCutPolicy"]["const"];
    let wrapped = json!({"$ref": "#/definitions/ReplicaCutRecord", "definitions": {"ReplicaCutRecord": schema["definitions"].get("ReplicaCutRecord")?}});
    Some(Bound { file: policy["fileName"].as_str()?.to_string(), maximum_bytes: policy["maximumBytes"].as_u64()?, fresh: policy["freshMilliseconds"].as_u64()?, maximum_origins: policy["maximumOrigins"].as_u64()?, record: OwnedJsonSchemaValidator::compile(&wrapped.to_string()).ok()? })
}

static BOUND: LazyLock<Option<Bound>> = LazyLock::new(|| bind(&SCHEMA));

/// 🧭️ The record when its text is of the closed shape, within `maximumOrigins` and no further than `freshMilliseconds` from `now`; `None` otherwise, and always `None` when the bound schema does not carry the cut.
pub fn served(text: &str, now: u64) -> Option<Value> { served_with(BOUND.as_ref()?, text, now) }

fn served_with(bound: &Bound, text: &str, now: u64) -> Option<Value> {
    if text.len() as u64 > bound.maximum_bytes || bound.record.validate_json(text).is_err() { return None; }
    let record: Value = serde_json::from_str(text).ok()?;
    let wall = record["wallMs"].as_u64()?;
    if now.abs_diff(wall) > bound.fresh || record["cursors"].as_object()?.len() as u64 > bound.maximum_origins { return None; }
    Some(record)
}

/// 📖️ The record of a worktree, bounded while reading; `None` when it is missing, oversized, damaged or stale.
pub fn read(worktree: &Path, now: u64) -> Option<Value> {
    let bound = BOUND.as_ref()?;
    let mut text = String::new();
    fs::File::open(worktree.join(".cache").join("f").join(&bound.file)).ok()?.take(bound.maximum_bytes + 1).read_to_string(&mut text).ok()?;
    served_with(bound, &text, now)
}

/// 📡️ Streams the served record as one `cut` message; fails (the runner then answers an incomplete reading) when nothing serves.
pub fn collect(worktree: &Path, now: u64, send: Sender<Value>) -> io::Result<()> {
    let record = read(worktree, now).ok_or_else(|| io::Error::other("no live replica cut"))?;
    let mut message = record;
    message["type"] = json!("cut");
    send.send(message).map_err(io::Error::other)?;
    send.send(json!({"type": "complete", "complete": true})).map_err(io::Error::other)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

//! 📖 Observes the stage document and shape through its physical workspace.

use semio_framework_filesystem_workspace::{self as fs, EntryFacts, Workspace};
use semio_framework_hash::sha256_hex;
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet}, sync::LazyLock};

static ENTRY_LIMIT: LazyLock<usize> = LazyLock::new(|| {
    let policy: serde_json::Value = serde_json::from_str(include_str!("../../🔣️.json")).expect("Land policy");
    policy["limits"]["maximumEntries"].as_u64().expect("Land Stage entry limit") as usize
});

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub version: u8,
    pub id: String,
    pub lane: String,
    pub title: String,
    pub bases: BTreeMap<String, Option<String>>,
    pub deletes: Vec<String>,
    #[serde(default, deserialize_with = "after", skip_serializing_if = "Option::is_none")]
    after: Option<Vec<String>>,
}

fn after<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<String>>, D::Error> {
    Vec::<String>::deserialize(deserializer).map(Some)
}

fn id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 64 && value.as_bytes()[0].is_ascii_alphanumeric()
        && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub fn portable(path: &str) -> bool {
    fs::validate_relative(path).is_ok()
        && !path.split('/').any(|part| matches!(part, ".cache" | ".git" | "target" | "node_modules"))
}

impl Document {
    /// 📜 Parses the closed Stage document before trusting any stage path.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let value: Self = serde_json::from_slice(bytes).ok()?;
        if value.version != 1 || !id(&value.id) || value.lane.is_empty() || value.lane.chars().count() > 64
            || value.title.chars().count() > 200
            || value.deletes.iter().any(|path| !portable(path))
            || value.bases.iter().any(|(path, hash)| !portable(path) || hash.as_deref().is_some_and(|hash| !digest(hash))) {
            return None;
        }
        if let Some(after) = &value.after {
            if after.iter().any(|reference| !id(reference)) || after.iter().collect::<BTreeSet<_>>().len() != after.len() {
                return None;
            }
        }
        Some(value)
    }

    /// 🧬 Records the first live lock base alongside a newly staged lock.
    pub fn record_write(&mut self, path: &str, live: Option<&[u8]>) {
        self.bases.entry(path.to_owned()).or_insert_with(|| live.map(sha256_hex));
        self.deletes.retain(|entry| entry != path);
    }

    /// 📌 Answers whether an observed valid changeset touches a Cargo manifest.
    pub fn changes_manifests(&self, files: &BTreeMap<&str, String>) -> Option<bool> {
        let deleted: BTreeSet<&str> = self.deletes.iter().map(String::as_str).collect();
        let paths: BTreeSet<&str> = files.keys().copied().chain(self.bases.keys().map(String::as_str))
            .chain(deleted.iter().copied()).collect();
        let mut count = 0;
        let mut cargo = false;
        for path in paths {
            let base = self.bases.get(path).and_then(Option::as_ref);
            let held = files.get(path);
            if !deleted.contains(path) {
                if held.is_none() && base.is_some() { return None; }
                if held == base { continue; }
            }
            count += 1;
            if count > *ENTRY_LIMIT { return None; }
            cargo |= path.rsplit('/').next() == Some("Cargo.toml");
        }
        Some(cargo)
    }
}

/// 🧷 Reads the exact physical file and the matching predecessor facts.
pub fn observe(
    workspace: &Workspace,
    path: &str,
    maximum: u64,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<(EntryFacts, Vec<u8>)>, fs::Error> {
    let Some(prior) = workspace.entry_facts(path, cancelled)? else { return Ok(None); };
    let mut bytes = Vec::new();
    let facts = workspace.observe_file_bytes(path, maximum, cancelled, &mut |block| bytes.extend_from_slice(block))?;
    if facts != prior || facts.link_count() != 1 {
        return Err(fs::Error { kind: fs::ErrorKind::Conflict, path: path.into(), detail: "Stage source changed".into(), recovery_path: None });
    }
    Ok(Some((facts, bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn no_cargo_decision_matches_shared_cases() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/noop.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let files: BTreeMap<&str, String> = row["tree"].as_object().unwrap().iter()
                .map(|(path, value)| (path.as_str(), sha256_hex(value.as_str().unwrap().as_bytes()))).collect();
            let bases: BTreeMap<&str, String> = row["bases"].as_object().unwrap().iter().map(|(path, value)| {
                let digest = if value == "same" { files[path.as_str()].clone() } else { sha256_hex(b"unseen") };
                (path.as_str(), digest)
            }).collect();
            let stage = json!({"version":1,"id":"noop","lane":"a","title":"","bases":bases,"deletes":row["deletes"]});
            let document = Document::parse(&serde_json::to_vec(&stage).unwrap()).unwrap();
            assert_eq!(json!(document.changes_manifests(&files)), row["wouldRegenerate"], "{}", row["name"]);
        }
    }
}

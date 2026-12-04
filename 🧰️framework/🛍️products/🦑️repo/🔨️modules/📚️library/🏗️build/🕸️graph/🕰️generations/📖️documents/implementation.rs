//! 🔖️ Computes generation freshness from the classified facts captured by the invocation.

use super::{HeadError, JsonValue};
use semio_framework_hash::sha256_hex;
use semio_framework_repo_graph_registry::{RegistryError,source::CurrentSourceAuthority};
use std::path::{Path,PathBuf};

/// 🔏️ A locally witnessed producer identity for a native current-generation read.
pub struct WorkspaceImplementation {
    source: CurrentSourceAuthority,
    digest: String,
}

impl WorkspaceImplementation {
    /// 📥️ Derives the implementation from the physical workspace and its validated local receipts.
    pub fn capture(workspace:&Path,cancelled:&dyn Fn()->bool) -> Result<Self,HeadError> {
        let receipts=receipt_directory().ok_or(HeadError::Unsupported)?;
        let source=CurrentSourceAuthority::capture(workspace,&receipts,cancelled).map_err(observation_failure)?;
        let digest=digest(&source_facts(&source,cancelled)?,cancelled)?;
        Ok(Self{source,digest})
    }

    /// 🪪️ Returns the digest carried by the existing generation manifest.
    pub fn digest(&self) -> &str { &self.digest }

    /// 🔁️ Rechecks the same source and receipts while the caller owns the verified generation.
    pub fn recheck(&self,cancelled:&dyn Fn()->bool) -> Result<(),HeadError> {
        self.source.recheck(cancelled).map_err(observation_failure)
    }
}

fn observation_failure(error:RegistryError)->HeadError{
    match error {
        RegistryError::Cancelled=>HeadError::Cancelled,
        RegistryError::Changed=>HeadError::Changed,
        _=>HeadError::Unsupported,
    }
}


pub(super) fn digest(records: &JsonValue, cancelled: &dyn Fn() -> bool) -> Result<String, HeadError> {
    let source = records.as_array().ok_or(HeadError::Corrupt)?;
    let mut rows = Vec::with_capacity(source.len());
    for record in source {
        if cancelled() { return Err(HeadError::Cancelled); }
        let fields = record.as_array().ok_or(HeadError::Corrupt)?;
        let [kind, path, fact] = fields.as_slice() else { return Err(HeadError::Corrupt); };
        let row = [kind, path, fact].map(JsonValue::as_str);
        let [Some(kind), Some(path), Some(fact)] = row else { return Err(HeadError::Corrupt); };
        let content = kind == "digest" && fact.len() == 64 &&
            fact.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        if path.is_empty() || !(content || kind == "stamp" && !fact.is_empty()) {
            return Err(HeadError::Corrupt);
        }
        rows.push([kind, path, fact]);
    }
    rows.sort_by(|left, right| left[1..].cmp(&right[1..]));
    if cancelled() { return Err(HeadError::Cancelled); }
    let bytes = serde_json::to_vec(&rows).map_err(|_| HeadError::Corrupt)?;
    Ok(sha256_hex(&bytes))
}

fn receipt_directory() -> Option<PathBuf> {
    let path=|name| std::env::var_os(name).map(PathBuf::from);
    let home=std::env::home_dir;
    let base=if cfg!(target_os="macos") {
        home()?.join("Library").join("Caches")
    } else if cfg!(windows) {
        path("LOCALAPPDATA").or_else(||Some(home()?.join("AppData").join("Local")))?
    } else {
        path("XDG_CACHE_HOME").filter(|directory|directory.is_absolute()).or_else(||Some(home()?.join(".cache")))?
    };
    base.is_absolute().then(||base.join("semio").join("inference-conformance"))
}

fn source_facts(source:&CurrentSourceAuthority,cancelled:&dyn Fn()->bool) -> Result<JsonValue,HeadError> {
    let mut input=JsonValue::Object(Default::default());
    let document=input.as_object_mut().ok_or(HeadError::Corrupt)?;
    document.insert("schemaSha256",source.protocol_digest().into());
    document.insert("sources",JsonValue::Array(source.rows().iter().map(|row|{
        JsonValue::Array(vec![row.path.clone().into(),row.digest.clone().into()])
    }).collect()));
    document.insert("derived",JsonValue::Array(source.derived().iter().map(|row|{
        JsonValue::Array(vec![row.id.clone().into(),row.stamp.clone().into()])
    }).collect()));
    super::classification::project(&input,cancelled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds};

    #[test]
    fn matches_original_and_independent_digest() {
        let cases = include_str!("🧪️tests/implementation-cases.json");
        let fixture = parse_bounded_buffer(cases, JsonBufferBounds::for_bytes(cases.len()), &|| false).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            assert_eq!(digest(&case["rows"], &|| false).unwrap(), case["sha256"].as_str().unwrap());
        }
    }
}

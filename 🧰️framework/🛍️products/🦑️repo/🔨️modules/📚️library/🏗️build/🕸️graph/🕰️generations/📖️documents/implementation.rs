//! 🔖️ Computes generation freshness from the classified facts captured by the invocation.

use super::{HeadError, JsonValue};
use semio_framework_repo_graph_tree_epoch as tree_epoch;
use semio_framework_hash::sha256_hex;
use semio_framework_repo_graph_registry::{RegistryError,source::CurrentSourceAuthority};
use std::path::{Path,PathBuf};

/// 🔏️ A locally witnessed producer identity for a native current-generation read.
pub struct WorkspaceImplementation {
    witness: Witness,
    digest: String,
}

enum Witness {
    Walked(CurrentSourceAuthority),
    Epoch { workspace: PathBuf, record: tree_epoch::Record, outside: String },
}

impl WorkspaceImplementation {
    /// 📥️ Derives the implementation from the physical workspace and its validated local receipts; while the epoch of a live daemon is unchanged since an earlier capture, that capture's digest is reused instead of walking the sources.
    pub fn capture(workspace:&Path,cancelled:&dyn Fn()->bool) -> Result<Self,HeadError> {
        let receipts=receipt_directory().ok_or_else(||crate::unsupported("implementation-receipts-absent"))?;
        let memos=observation_directory("implementation-epochs");
        let outside=tree_epoch::outside(&receipts);
        let before=tree_epoch::live(workspace);
        if let (Some(record),Some(outside),Some(memos))=(&before,&outside,&memos) {
            if let Some(memo)=tree_epoch::recall(memos,workspace).filter(|memo|memo.holds(record,outside)) {
                return Ok(Self{witness:Witness::Epoch{workspace:workspace.into(),record:record.clone(),outside:outside.clone()},digest:memo.digest});
            }
        }
        let source=CurrentSourceAuthority::capture(workspace,&receipts,cancelled).map_err(observation_failure)?;
        let digest=digest(&source_facts(&source,cancelled)?,cancelled)?;
        if let (Some(before),Some(outside),Some(memos))=(before,outside,memos) {
            let unchanged=tree_epoch::live(workspace).is_some_and(|after|after.holds(&before))&&tree_epoch::outside(&receipts).as_deref()==Some(outside.as_str());
            if unchanged { tree_epoch::remember(&memos,workspace,&tree_epoch::Memo::under(&before,&outside,&digest)); }
        }
        Ok(Self{witness:Witness::Walked(source),digest})
    }

    /// 🪪️ Returns the digest carried by the existing generation manifest.
    pub fn digest(&self) -> &str { &self.digest }

    /// 🔁️ Rechecks the same source and receipts while the caller owns the verified generation.
    pub fn recheck(&self,cancelled:&dyn Fn()->bool) -> Result<(),HeadError> {
        match &self.witness {
            Witness::Walked(source)=>source.recheck(cancelled).map_err(observation_failure),
            Witness::Epoch{workspace,record,outside}=>{
                let receipts=receipt_directory().ok_or_else(||crate::unsupported("implementation-receipts-absent"))?;
                let held=tree_epoch::live(workspace).is_some_and(|now|now.holds(record))&&tree_epoch::outside(&receipts).as_deref()==Some(outside.as_str());
                if held { Ok(()) } else { Err(HeadError::Changed) }
            }
        }
    }
}

fn observation_failure(error:RegistryError)->HeadError{
    match error {
        RegistryError::Cancelled=>HeadError::Cancelled,
        RegistryError::Changed=>HeadError::Changed,
        other=>crate::unsupported(format!("implementation-{other:?}")),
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

/// 🗃️ The machine-local directory where stat-fingerprinted observations of one named source are remembered.
pub(super) fn observation_directory(name:&str) -> Option<PathBuf> { receipt_directory()?.parent().map(|parent|parent.join(name)) }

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
        JsonValue::Array(vec![row.id.clone().into(),row.stamp.clone().map_or(JsonValue::Null,Into::into)])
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

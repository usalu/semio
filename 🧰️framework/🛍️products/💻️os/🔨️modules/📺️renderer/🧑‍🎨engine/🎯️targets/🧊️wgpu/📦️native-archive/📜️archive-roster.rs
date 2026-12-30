//! 📜️ Validates the bounded archive asset roster.
use std::collections::{BTreeMap, BTreeSet};
use semio_framework_replication_mutation::{ByteReference, parse_byte_file_url};
use semio_os_channel_archive::archive_schema::{DocumentArchiveArtifactRef, DocumentArchivePack};
use serde_json::Value;

const MAX_ROOTS: usize = 1024;
const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;
pub const MAX_ARCHIVE_CONTENT_BYTES: u64 = 256 * 1024 * 1024;
const INVALID: &str = "archive-byte-files.invalid-receipt";

pub fn has_fields(value: &Value, fields: &[&str]) -> bool {
    value.as_object().is_some_and(|object| object.len() == fields.len() && fields.iter().all(|field| object.contains_key(*field)))
}

fn artifact_matches(value: &Value, expected: &DocumentArchiveArtifactRef) -> bool {
    has_fields(value, &["artifact_id", "artifact_kind", "standard", "subset"])
        && value["artifact_id"].as_str() == Some(&expected.artifact_id)
        && value["artifact_kind"].as_str() == Some(&expected.artifact_kind)
        && value["standard"].as_str() == Some(&expected.standard)
        && value["subset"].as_str() == Some(&expected.subset)
}

fn read_lines(value: &Value, count: &mut usize) -> Result<Vec<ByteReference>, &'static str> {
    let entries = value.as_array().ok_or(INVALID)?;
    *count = count.checked_add(entries.len()).filter(|total| *total <= MAX_ROOTS).ok_or(INVALID)?;
    let mut seen = BTreeSet::new();
    entries.iter().map(|line| {
        let line = line.as_str().ok_or(INVALID)?;
        if line.len() > 76 { return Err(INVALID); }
        let reference = parse_byte_file_url(&format!("semio-blob:{line}")).ok_or(INVALID)?;
        if !seen.insert(reference.root) { return Err(INVALID); }
        Ok(reference)
    }).collect()
}

fn decode_roster(state: &Value, archive: &DocumentArchivePack) -> Result<Vec<ByteReference>, &'static str> {
    let mut count = 0;
    if archive.members.is_empty() {
        if !has_fields(state, &["version", "references"]) || state["version"].as_u64() != Some(1) { return Err(INVALID); }
        return read_lines(&state["references"], &mut count);
    }
    if !has_fields(state, &["version", "references", "members"]) || state["version"].as_u64() != Some(2) { return Err(INVALID); }
    let members = state["members"].as_array().filter(|members| members.len() == archive.members.len()).ok_or(INVALID)?;
    let mut roots = BTreeMap::new();
    for file in read_lines(&state["references"], &mut count)? { roots.insert(file.root, file); }
    for (member, expected) in members.iter().zip(&archive.members) {
        let owner = &member["owner"];
        if !has_fields(member, &["ordinal", "reference", "owner", "references"])
            || member["ordinal"].as_u64() != Some(expected.ordinal as u64)
            || !artifact_matches(&member["reference"], &expected.reference)
            || !has_fields(owner, &["parent", "slot", "child_id"])
            || !artifact_matches(&owner["parent"], &expected.owner.parent)
            || owner["slot"].as_str() != Some(&expected.owner.slot)
            || owner["child_id"].as_str() != Some(&expected.owner.child_id) {
            return Err(INVALID);
        }
        for file in read_lines(&member["references"], &mut count)? {
            if roots.get(&file.root).is_some_and(|prior| prior.byte_size != file.byte_size) { return Err(INVALID); }
            roots.insert(file.root, file);
        }
    }
    Ok(roots.into_values().collect())
}

pub fn decode_archive_roots(state: &Value, archive: &DocumentArchivePack) -> Result<Vec<ByteReference>, &'static str> {
    let roots = decode_roster(state, archive)?;
    roots.iter().try_fold(0u64, |total, root| {
        if root.byte_size > MAX_FILE_BYTES { return Err("archive-byte-files.extent"); }
        total.checked_add(root.byte_size).filter(|bytes| *bytes <= MAX_ARCHIVE_CONTENT_BYTES).ok_or("archive-byte-files.extent")
    })?;
    Ok(roots)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_os_channel_archive::archive_schema::{DocumentArchiveOwnerRef, OwnedDocumentMemberPackEntry};

    #[test]
    fn native_archive_receipt_checks_member_owner_and_conflicting_extents() {
        let artifact = DocumentArchiveArtifactRef { artifact_id: "part".into(), artifact_kind: "block.3d".into(), standard: "1".into(), subset: "any".into() };
        let owner = DocumentArchiveOwnerRef { parent: artifact.clone(), slot: "parts".into(), child_id: "part".into() };
        let archive = DocumentArchivePack { parent_pack: vec![], parent_spr: vec![], members: vec![
            OwnedDocumentMemberPackEntry { ordinal: 0, reference: artifact, owner, envelope_pack: vec![] }
        ] };
        let name = "a".repeat(64);
        let reference = serde_json::json!({"artifact_id":"part","artifact_kind":"block.3d","standard":"1","subset":"any"});
        let mut receipt = serde_json::json!({"version":2,"references":[format!("{name}:4b")],"members":[
            {"ordinal":0,"reference":reference,"owner":{"parent":reference,"slot":"parts","child_id":"part"},"references":[format!("{name}:4b")]}
        ]});
        let roots = decode_archive_roots(&receipt, &archive).unwrap();
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0].byte_size, 4);
        receipt["members"][0]["references"][0] = Value::String(format!("{name}:5b"));
        assert!(decode_archive_roots(&receipt, &archive).is_err());
        receipt["members"][0]["references"][0] = Value::String(format!("{name}:4b"));
        receipt["members"][0]["owner"]["child_id"] = Value::String("foreign".into());
        assert!(decode_archive_roots(&receipt, &archive).is_err());
    }
}

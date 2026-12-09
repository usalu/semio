//! 🧭️ Selects the physical project frame, closure fragments and withheld notices from one generation.

use super::{HeadError, JsonValue};
use std::collections::{BTreeSet, HashSet};
use std::ops::Range;

pub(super) struct Scope<'a> {
    pub span: Range<usize>,
    pub digest: &'a str,
    pub end: Range<usize>,
    pub end_digest: &'a str,
    pub fragments: BTreeSet<&'a str>,
    pub notices: serde_json::Value,
}

pub(super) fn select<'a>(manifest: &'a JsonValue, name: &str, bytes: usize, cancelled: &dyn Fn() -> bool) -> Result<Scope<'a>, HeadError> {
    let bad = HeadError::Corrupt;
    let owners = manifest["owners"].as_object().ok_or(bad)?;
    let index = manifest["assembly"]["projectFrames"].as_object().ok_or_else(|| crate::unsupported("project-frames-absent"))?;
    let owner = owners.get(name).filter(|row| row["kind"] == "project").ok_or_else(|| crate::unsupported("not-a-project-owner"))?;
    let frame = index.get(name).ok_or(bad)?;
    let extent = |field: &str| frame[field].as_u64().and_then(|n| usize::try_from(n).ok()).ok_or(bad);
    let offset = extent("offset")?;
    let end = offset.checked_add(extent("length")?).filter(|&end| end > offset && end <= bytes).ok_or(bad)?;
    let digest = frame["sha256"].as_str().ok_or_else(|| crate::unsupported("frame-digest-absent"))?;
    let tail = &manifest["assembly"]["end"];
    let tail_offset = tail["offset"].as_u64().and_then(|n| usize::try_from(n).ok()).ok_or_else(|| crate::unsupported("end-row-absent"))?;
    let tail_length = tail["length"].as_u64().and_then(|n| usize::try_from(n).ok()).ok_or(bad)?;
    let tail_end = tail_offset.checked_add(tail_length).filter(|&stop| tail_length > 0 && stop == bytes && tail_offset >= end).ok_or(bad)?;
    let end_digest = tail["sha256"].as_str().ok_or(bad)?;
    let mut fragments = BTreeSet::from([manifest["global"].as_str().ok_or(bad)?]);
    let mut roots = HashSet::new();
    let mut seen = HashSet::from([name]);
    let mut pending = vec![(name, owner)];
    while let Some((next, row)) = pending.pop() {
        if cancelled() {
            return Err(HeadError::Cancelled);
        }
        roots.insert(row["root"].as_str().ok_or(bad)?);
        fragments.insert(row["fragment"].as_str().ok_or(bad)?);
        for target in index.get(next).and_then(|r| r["neighbors"].as_array()).ok_or(bad)? {
            if cancelled() {
                return Err(HeadError::Cancelled);
            }
            let target = target.as_str().ok_or(bad)?;
            if target == "*" {
                for (_, other) in owners.iter() {
                    if cancelled() {
                        return Err(HeadError::Cancelled);
                    }
                    roots.insert(other["root"].as_str().ok_or(bad)?);
                    fragments.insert(other["fragment"].as_str().ok_or(bad)?);
                }
                pending.clear();
                break;
            }
            if seen.insert(target) {
                pending.push((target, owners.get(target).ok_or(bad)?));
            }
        }
    }
    let mut notices = Vec::new();
    for row in manifest["catalogueUnavailable"].as_array().ok_or(bad)? {
        if cancelled() {
            return Err(HeadError::Cancelled);
        }
        let root = row["root"].as_str().ok_or(bad)?;
        if roots.contains(root) || root.match_indices('/').any(|(i, _)| roots.contains(&root[..i])) {
            notices.push(serde_json::from_str::<serde_json::Value>(&row.to_string()).map_err(|_| bad)?);
        }
    }
    Ok(Scope { span: offset..end, digest, end: tail_offset..tail_end, end_digest, fragments, notices: serde_json::Value::Array(notices) })
}

#[cfg(test)]
#[path="🧪️tests/project-scope.rs"]
mod tests;

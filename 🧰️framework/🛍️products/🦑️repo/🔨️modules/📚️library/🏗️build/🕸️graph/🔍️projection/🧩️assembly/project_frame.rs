//! 🏷️ Reads a project and its scoped notices from a source-bound generation frame index.

use super::{portable, record, sealed, Member, PROJECT};
use semio_framework_schema_validator::JsonValue;
use std::collections::HashSet;

pub(super) fn checked_member<'a>(frames: &'a [u8], manifest: &JsonValue, name: &str, cancelled: &dyn Fn() -> bool) -> Result<(Member, &'a [u8]), i32> {
    let owners = manifest["owners"].as_object().ok_or(2)?;
    let owner = owners.get(name).filter(|row| row["kind"] == "project").ok_or(75)?;
    let (row, tail) = frames.split_at(frames.iter().position(|byte| *byte == b'\n').ok_or(2)? + 1);
    let bytes = row.strip_suffix(b"\n").ok_or(2)?;
    let member: Member = record(std::str::from_utf8(bytes).map_err(|_| 2)?)?;
    if member.kind != "member" || member.name != name || owner["fragment"] != member.fragment.as_str() {
        return Err(2);
    }
    let project = sealed::checked_document(&PROJECT, member.project.get(), sealed::Origin::Sealed, cancelled)?;
    portable(&project, cancelled)?;
    if project["name"] != name || project["root"] != owner["root"] {
        return Err(2);
    }
    let targets = project["targets"].as_object().ok_or(2)?;
    let declared = owner["targets"].as_array().ok_or(2)?;
    let mut remaining: HashSet<_> = targets.iter().map(|(key, _)| key).collect();
    if remaining.len() != declared.len() || !declared.iter().all(|target| target.as_str().is_some_and(|t| remaining.remove(t))) {
        return Err(2);
    }
    Ok((member, tail))
}

pub(crate) fn render(frames: &[u8], manifest: &JsonValue, name: &str, limit: usize, cancelled: &dyn Fn() -> bool) -> Result<String, i32> {
    let (member, tail) = checked_member(frames, manifest, name, cancelled)?;
    let table = super::closure_table(tail)?;
    let expanded = super::expand_closures(member.project.get(), table.as_ref())?;
    let mut document = super::super::write_project_text(expanded.as_deref().unwrap_or(member.project.get()), limit.checked_sub(1).ok_or(75)?, cancelled).map_err(super::render_status)?;
    document.push('\n');
    Ok(document)
}

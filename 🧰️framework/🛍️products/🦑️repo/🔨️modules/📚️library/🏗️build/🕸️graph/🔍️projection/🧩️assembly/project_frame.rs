//! 🏷️ Reads a project and its scoped notices from a source-bound generation frame index.

use super::{portable, record, sealed, Member, PROJECT};
use semio_framework_schema_validator::JsonValue;
use std::collections::HashSet;

pub(crate) fn render(frames: &[u8], manifest: &JsonValue, name: &str, limit: usize, cancelled: &dyn Fn() -> bool) -> Result<String, i32> {
    let owners = manifest["owners"].as_object().ok_or(2)?;
    let owner = owners.get(name).filter(|row| row["kind"] == "project").ok_or(75)?;
    let bytes = frames.strip_suffix(b"\n").ok_or(2)?;
    let member: Member = record(std::str::from_utf8(bytes).map_err(|_| 2)?)?;
    if member.kind != "member" || member.name != name || owner["fragment"] != member.fragment.as_str() {
        return Err(2);
    }
    let project = sealed::validated_document(&PROJECT, member.project.get(), cancelled)?;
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
    let mut document = super::super::write_project(&member.project, limit.checked_sub(1).ok_or(75)?, cancelled).map_err(super::render_status)?;
    document.push('\n');
    Ok(document)
}

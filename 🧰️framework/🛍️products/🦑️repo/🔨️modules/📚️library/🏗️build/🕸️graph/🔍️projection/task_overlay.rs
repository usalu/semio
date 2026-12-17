use super::{assembly::task_plan, sealed};
use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_repo_graph_generation_reader::HeadError;
use semio_framework_repo_task_model::run_many_request::pinned_plan::Plan;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
use std::{collections::BTreeSet, sync::LazyLock};

const SCHEMA: &str = include_str!("../🏭️native-producer/🧬️schema/task-overlay.json");
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("private task overlay schema"));
static AUTHORITY: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("private task overlay authority"));

fn hash(bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Result<String, HeadError> {
    let mut hash = Sha256::new();
    for block in bytes.chunks(65_536) {
        if cancelled() { return Err(HeadError::Cancelled); }
        hash.update(block);
    }
    Ok(hex_lower(&hash.finalize()))
}

fn status(code: i32) -> HeadError {
    match code { 130 => HeadError::Cancelled, 2 => HeadError::Corrupt, _ => HeadError::Unsupported }
}

/// 🫧️ Renders a privately assembled dry run while the caller can still verify its selection's source authority.
pub fn read_task_plan(manifest: &[u8], digest: &str, frames: &[u8], plan: &Plan, source_matches: &dyn Fn(&[u8]) -> bool, cancelled: &dyn Fn() -> bool)
    -> Result<String, HeadError> {
    if cancelled() { return Err(HeadError::Cancelled); }
    if !plan.dry_run || plan.report.is_some() || plan.git.is_some() { return Err(HeadError::Unsupported); }
    let single = plan.single.as_ref().ok_or(HeadError::Unsupported)?;
    let limits = &POLICY["$defs"]["limits"]["const"];
    let bound = |name: &str| limits[name].as_u64().unwrap_or_default() as usize;
    let maximum = bound("frameBytes");
    if manifest.len() > bound("manifestBytes") || frames.len() > maximum { return Err(HeadError::Unsupported); }
    if hash(manifest, cancelled)? != digest { return Err(HeadError::Corrupt); }
    let text = std::str::from_utf8(manifest).map_err(|_| HeadError::Corrupt)?;
    let checked = sealed::authenticated_document(text, cancelled).map_err(status)?;
    let manifest: Value = serde_json::from_slice(manifest).map_err(|_| HeadError::Corrupt)?;
    if manifest["version"] != 1 || manifest["owners"].as_object().is_none_or(|rows| rows.is_empty() || rows.len() > bound("owners")) {
        return Err(HeadError::Unsupported);
    }
    let authority = &manifest["taskOverlay"];
    let text = authority.to_string();
    sealed::checked_document(&AUTHORITY, &text, sealed::Origin::Unsealed, cancelled)
        .map_err(|code| if code == 130 { HeadError::Cancelled } else { HeadError::Unsupported })?;
    if authority["selection"] != plan.admission { return Err(HeadError::Changed); }
    let members = manifest["owners"].as_object().ok_or(HeadError::Corrupt)?;
    let names = authority["owners"].as_array().ok_or(HeadError::Corrupt)?;
    if names.len() != members.len() || names.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>()
        != members.keys().map(String::as_str).collect::<BTreeSet<_>>() { return Err(HeadError::Corrupt); }
    if !source_matches(text.as_bytes()) { return Err(if cancelled() { HeadError::Cancelled } else { HeadError::Changed }); }
    if manifest["assembly"]["sha256"] != hash(frames, cancelled)? || manifest["assembly"]["bytes"].as_u64() != Some(frames.len() as u64) {
        return Err(HeadError::Corrupt);
    }
    let document = task_plan::render_private(frames, &checked, single, plan.request.clone(), maximum, cancelled)
        .map_err(status)?;
    if !source_matches(text.as_bytes()) { return Err(if cancelled() { HeadError::Cancelled } else { HeadError::Changed }); }
    if cancelled() { return Err(HeadError::Cancelled); }
    Ok(document)
}

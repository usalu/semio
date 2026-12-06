//! 📋️ Projects catalogue names from the complete authenticated pinned record set.

use super::{graph::Assembly, maximum_snapshot_bytes, read_manifest, read_record_bounded, ReadError};
pub use super::{MANIFEST_SCHEMA, RECORD_POLICY};
use serde_json::Value;
use std::collections::BTreeSet;

/// 🔖️ Identifies the data projected from a complete pinned record set.
pub enum View<'a> { Projects, Targets, Project(&'a str), Graph(usize) }

/// 📃️ Holds a catalogue or authenticated JSON assembled in its published order.
pub enum Document { Names(Vec<String>), Json(Vec<u8>) }

/// 🧾️ Carries the projected data and withholding diagnosis from the same publication.
pub struct Catalogue {
    pub document: Document,
    pub unavailable: Value,
}

/// 🔑️ Verifies every record reachable from the pinned manifest before returning projected data.
pub fn project(digest:&str, selection:&Value, view:View<'_>, read:&dyn Fn(&str,u64)->Result<Vec<u8>,i32>,
    cancelled:&dyn Fn()->bool) -> Result<Catalogue,i32> {
    let status=|error| if error == ReadError::Cancelled { 130 } else { 75 };
    if cancelled() { return Err(130); }
    let maximum=maximum_snapshot_bytes();
    let graph_limit=match view { View::Graph(limit)=>Some(limit), _=>None };
    let frame_limit=graph_limit.map_or(maximum,|limit|maximum.min(limit.saturating_mul(2) as u64));
    let source=read(&format!("snapshots/{digest}.json"),frame_limit)?;
    let manifest=read_manifest(&source,digest,cancelled).map_err(status)?;
    if manifest.graph.get("admission").and_then(|row|row.get("selection")) != Some(selection) { return Err(75); }
    let mut graph=graph_limit.map(|limit|Assembly::start(&source,limit,cancelled)).transpose()?;
    let has_external=manifest.external_nodes.is_some();
    let mut remaining=maximum;
    let mut record=|digest:&str| {
        if cancelled() { return Err(130); }
        let bytes=read(&format!("snapshots/{digest}.gz"),frame_limit)?;
        let decoded=read_record_bounded(&bytes,digest,graph_limit.unwrap_or(usize::MAX),cancelled).map_err(status)?;
        remaining=remaining.checked_sub(decoded.len() as u64).ok_or(75)?;
        let value=serde_json::from_slice::<Value>(&decoded).map_err(|_|75)?;
        if cancelled() { return Err(130); }
        Ok((value,decoded))
    };
    let (mut owners,mut names)=(BTreeSet::new(),BTreeSet::new());
    let mut selected=None;
    for (name,digest) in manifest.projects {
        if name == "__proto__" || !owners.insert(name.clone()) { return Err(75); }
        let (value,decoded)=record(&digest)?;
        match view {
            View::Targets => for target in value.get("targets").and_then(Value::as_object).ok_or(75)?.keys() {
                if cancelled() { return Err(130); }
                names.insert(target.clone());
            },
            View::Graph(_) if value.is_object() => graph.as_mut().ok_or(75)?.project(&name,&decoded)?,
            View::Graph(_) => return Err(75),
            View::Project(requested) if requested==name => {
                if value["name"].as_str()!=Some(requested) { return Err(75); }
                selected=Some(decoded);
            }
            _ => {}
        }
    }
    if let Some(graph)=&mut graph { graph.dependencies()?; }
    for digest in manifest.dependencies {
        let (value,decoded)=record(&digest)?;
        if !value.is_array() { return Err(75); }
        if let Some(graph)=&mut graph { graph.edges(&decoded)?; }
    }
    if let Some(graph)=&mut graph {
        if has_external { graph.external_nodes()?; }
    }
    for digest in manifest.external_nodes.into_iter().flatten() {
        let (value,decoded)=record(&digest)?;
        if !value.is_object() { return Err(75); }
        if let Some(graph)=&mut graph { graph.external(&decoded)?; }
    }
    if cancelled() { return Err(130); }
    let unavailable=manifest.graph.get("unavailable").cloned().unwrap_or_else(||Value::Array(Vec::new()));
    let document=match view {
        View::Projects => Document::Names(owners.into_iter().collect()),
        View::Targets => Document::Names(names.into_iter().collect()),
        View::Project(_) => Document::Json(selected.ok_or(75)?),
        View::Graph(_) => Document::Json(graph.ok_or(75)?.finish(has_external)?),
    };
    Ok(Catalogue { document, unavailable })
}

#[cfg(test)]
#[path = "🧪️tests/catalogue.rs"]
mod tests;

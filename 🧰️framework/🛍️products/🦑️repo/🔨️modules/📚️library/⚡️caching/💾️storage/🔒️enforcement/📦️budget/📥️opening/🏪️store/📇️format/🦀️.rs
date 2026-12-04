//! 🪪️ Classifies the graph record format of an already observed backing file.

use crate::{StoreIdentity, StoreIdentityError};
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator, SchemaError};
use semio_framework_filesystem_workspace::{Workspace, IndexedRead};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

struct Format {
    protocol: JsonValue,
    marker: OwnedJsonSchemaValidator,
}

static FORMAT: LazyLock<Format> = LazyLock::new(|| {
    let source = include_str!("🧬️schema/🔣️.json");
    let schema = parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len()), &|| false).expect("graph format schema");
    Format {
        protocol: schema["$defs"]["Protocol"]["const"].clone(),
        marker: OwnedJsonSchemaValidator::compile_value(&schema["$defs"]["Marker"]).expect("graph marker schema"),
    }
});

/// 📇️ The format decision before opening a graph generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphFormatPlan { Keep, Initialize, Discard }

/// 📄️ The result of observing a stable format marker before acquiring maintenance authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphMarker { Missing, Current, Discard }

impl StoreIdentity {
    /// 🔏️ Reads the schema-declared marker through a held root and rechecks the backing before returning.
    pub fn read_graph_marker(&self, root: &Path, backing: &Path, cancelled: &dyn Fn() -> bool) -> Result<GraphMarker, StoreIdentityError> {
        self.recheck(root, backing, cancelled)?;
        let directory = Workspace::new(root).map_err(crate::observation_error)?;
        if directory.root_identity().map_err(crate::observation_error)? != self.root { return Err(StoreIdentityError::Changed); }
        let name = FORMAT.protocol["file"].as_str().expect("graph marker filename");
        let maximum = FORMAT.protocol["maximumBytes"].as_u64().expect("graph marker limit");
        let state = match directory.entry_facts(name, cancelled).map_err(crate::observation_error)? {
            None => GraphMarker::Missing,
            Some(entry) => {
                if entry.directory || entry.physical_identity().0 != self.root.0 || entry.byte_length() > maximum {
                    return Err(StoreIdentityError::Unavailable);
                }
                let mut bytes = Vec::with_capacity(entry.byte_length() as usize);
                let read = directory.observe_entry_bytes(name, maximum, &entry, cancelled, &mut |part| bytes.extend_from_slice(part)).map_err(crate::observation_error)?;
                if read != IndexedRead::Observed { return Err(StoreIdentityError::Changed); }
                let text = std::str::from_utf8(&bytes).map_err(|_| StoreIdentityError::Unavailable)?;
                match self.graph_format(Some(text), 0, &[], cancelled)? {
                    GraphFormatPlan::Discard => GraphMarker::Discard,
                    GraphFormatPlan::Keep => GraphMarker::Current,
                    GraphFormatPlan::Initialize => GraphMarker::Missing,
                }
            }
        };
        self.recheck(root, backing, cancelled)?;
        Ok(state)
    }

    /// 🔍️ Classifies a marker against the inode of the observed backing or examines an unmarked store.
    pub fn graph_format(&self, marker: Option<&str>, allocations: u64, names: &[&str], cancelled: &dyn Fn() -> bool) -> Result<GraphFormatPlan, StoreIdentityError> {
        if cancelled() { return Err(StoreIdentityError::Cancelled); }
        let protocol = &FORMAT.protocol;
        if let Some(text) = marker {
            let maximum = protocol["maximumBytes"].as_u64().expect("graph marker limit") as usize;
            if text.len() > maximum { return Err(StoreIdentityError::Unavailable); }
            let value = parse_bounded_buffer(text, JsonBufferBounds::for_bytes(maximum), &|| false)
                .map_err(|_| StoreIdentityError::Unavailable)?;
            if cancelled() { return Err(StoreIdentityError::Cancelled); }
            if !value.is_null() {
                match FORMAT.marker.validate_value_observing(&value, &Default::default(), cancelled) {
                    Err(SchemaError::Cancelled) => return Err(StoreIdentityError::Cancelled),
                    Err(SchemaError::Validation(_)) => return Ok(GraphFormatPlan::Discard),
                    Err(_) => return Err(StoreIdentityError::Unavailable),
                    Ok(_) => (),
                }
                let index = self.backing.1.to_string();
                let same = value["backing"].as_str().and_then(|name| name.split_once(':')).is_some_and(|(inode, _)| inode == index);
                return Ok(if same { GraphFormatPlan::Keep } else { GraphFormatPlan::Discard });
            }
        }
        let maximum = protocol["maximumEntries"].as_u64().expect("graph directory limit") as usize;
        if allocations != 0 || names.len() > maximum { return Ok(GraphFormatPlan::Discard); }
        let mut seen = BTreeSet::new();
        for name in names {
            if cancelled() { return Err(StoreIdentityError::Cancelled); }
            let known = ["freshFiles", "freshDirectories", "freshServices"].iter().any(|key|
                protocol[*key].as_array().expect("graph service names").iter().any(|entry| entry.as_str() == Some(*name)));
            if !known || !seen.insert(*name) { return Ok(GraphFormatPlan::Discard); }
        }
        Ok(GraphFormatPlan::Initialize)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

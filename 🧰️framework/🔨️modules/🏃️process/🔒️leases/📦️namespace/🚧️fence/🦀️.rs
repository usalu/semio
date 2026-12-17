//! 🚧️ Observes the machine-control record around native namespace admission.
use semio_framework_filesystem_workspace::{Error, ErrorKind, Workspace};
use serde_json::Value;
use std::path::{Component, Path};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("lease namespace fence schema")
});

/// 🚦️ Reports what prevented a fresh namespace admission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NamespaceFenceError { Pending, Changed, Invalid, Unavailable, Cancelled }

fn inaccessible(error: Error) -> NamespaceFenceError {
    match error.kind {
        ErrorKind::Cancelled => NamespaceFenceError::Cancelled,
        ErrorKind::Conflict => NamespaceFenceError::Changed,
        ErrorKind::Boundary | ErrorKind::NotFile | ErrorKind::InvalidPath | ErrorKind::TooLarge => NamespaceFenceError::Invalid,
        _ => NamespaceFenceError::Unavailable,
    }
}

fn path_text(path: &Path) -> Result<&str, NamespaceFenceError> {
    let normalized: std::path::PathBuf = path.components().collect();
    if !path.is_absolute() || normalized.as_os_str() != path.as_os_str() || path.components().any(|part| matches!(part, Component::ParentDir)) {
        return Err(NamespaceFenceError::Invalid);
    }
    path.to_str().filter(|text| text.encode_utf16().count() <= 256).ok_or(NamespaceFenceError::Invalid)
}

fn protocol(name: &str) -> &'static str {
    SCHEMA["definitions"]["Protocol"]["const"][name].as_str().expect("lease namespace fence protocol")
}

fn physical_generation(partition: &Path, cancelled: &dyn Fn() -> bool) -> Result<String, NamespaceFenceError> {
    let root = Workspace::new(partition).map_err(inaccessible)?;
    let segments = SCHEMA["definitions"]["Protocol"]["const"]["namespaceSegments"].as_array().expect("lease namespace segments");
    let volume_name = segments[0].as_str().expect("lease volume segment");
    let data_name = format!("{}/{}", volume_name, segments[1].as_str().expect("lease data segment"));
    let identity = |name| root.entry_facts(name, cancelled).map_err(inaccessible)?
        .filter(|entry| entry.directory).map(|entry| entry.physical_identity()).ok_or(NamespaceFenceError::Changed);
    let volume = identity(volume_name)?;
    let data = identity(&data_name)?;
    if volume.0 != data.0 { return Err(NamespaceFenceError::Changed); }
    let parts = [root.root_identity().map_err(inaccessible)?, volume, data].map(|(device, inode)| [device.to_string(), inode.to_string()]);
    let bytes = serde_json::to_vec(&parts).expect("serializable lease namespace generation");
    Ok(semio_framework_hash::sha256_hex(&bytes))
}

fn checked_record<'a>(value: &'a Value, bytes: &[u8], partition: &str) -> Result<(&'a str, &'a str), NamespaceFenceError> {
    let shape = &SCHEMA["definitions"]["Record"];
    let properties = &shape["properties"];
    let keys = shape["required"].as_array().expect("lease fence record keys");
    let fields = value.as_object().filter(|row| row.len() == keys.len()).ok_or(NamespaceFenceError::Invalid)?;
    let field = |key| fields.get(key).ok_or(NamespaceFenceError::Invalid);
    let hex = |key, length| field(key)?.as_str().filter(|text| text.len() == length && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))
        .ok_or(NamespaceFenceError::Invalid);
    if field("version")? != &properties["version"]["const"] || field("partition")?.as_str() != Some(partition) {
        return Err(NamespaceFenceError::Invalid);
    }
    let revision = field("revision")?.as_u64().ok_or(NamespaceFenceError::Invalid)?;
    if revision < properties["revision"]["minimum"].as_u64().expect("minimum revision") ||
        revision > properties["revision"]["maximum"].as_u64().expect("maximum revision") {
        return Err(NamespaceFenceError::Invalid);
    }
    let phase = field("phase")?.as_str().filter(|phase| matches!(*phase, "open" | "pending")).ok_or(NamespaceFenceError::Invalid)?;
    let generation = hex("generation", 64)?;
    hex("transition", 32)?;
    let mut canonical = String::from("{");
    for (index, key) in keys.iter().enumerate() {
        let name = key.as_str().expect("lease fence field name");
        if index != 0 { canonical.push(','); }
        canonical.push_str(&format!("{key}:{}", field(name)?));
    }
    canonical.push_str("}\n");
    if canonical.as_bytes() != bytes { return Err(NamespaceFenceError::Invalid); }
    Ok((phase, generation))
}

/// 🔎️ Checks the persisted fence before queuing and again under the actual backing guard.
pub fn require_namespace_open(control: &Path, partition: &Path, cancelled: &dyn Fn() -> bool) -> Result<(), NamespaceFenceError> {
    if cancelled() { return Err(NamespaceFenceError::Cancelled); }
    path_text(control)?;
    let partition_name = path_text(partition)?;
    let record = format!("{}{}{}", protocol("recordPrefix"), semio_framework_hash::sha256_hex(partition_name.as_bytes()), protocol("recordSuffix"));
    let pending = format!("{record}{}", protocol("pendingSuffix"));
    path_text(&control.join(&pending))?;
    let owner = Workspace::new(control).map_err(inaccessible)?;
    let original = owner.root_identity().map_err(inaccessible)?;
    let require_no_pending = || {
        if owner.entry_facts(&pending, cancelled).map_err(inaccessible)?.is_some() { return Err(NamespaceFenceError::Pending); }
        Ok(())
    };
    require_no_pending()?;
    let maximum = SCHEMA["definitions"]["Protocol"]["const"]["maximumRecordBytes"].as_u64().expect("lease fence record bound");
    let mut bytes = Vec::new();
    if owner.observe_owned_file_bytes(&record, maximum, Some(original.0), cancelled, &mut |chunk| bytes.extend_from_slice(chunk))
        .map_err(inaccessible)?.is_some() {
        let record: Value = serde_json::from_slice(&bytes).map_err(|_| NamespaceFenceError::Invalid)?;
        let (phase, generation) = checked_record(&record, &bytes, partition_name)?;
        if phase == "pending" { return Err(NamespaceFenceError::Pending); }
        if physical_generation(partition, cancelled)? != generation { return Err(NamespaceFenceError::Changed); }
    }
    require_no_pending()?;
    if Workspace::new(control).map_err(inaccessible)?.root_identity().map_err(inaccessible)? != original {
        return Err(NamespaceFenceError::Changed);
    }
    if cancelled() { return Err(NamespaceFenceError::Cancelled); }
    Ok(())
}

/// 📂️ Derives the canonical lease data path from the shared namespace protocol.
pub fn namespace_data_path(partition: &Path) -> std::path::PathBuf {
    SCHEMA["definitions"]["Protocol"]["const"]["namespaceSegments"].as_array().expect("lease namespace segments")
        .iter().fold(partition.to_owned(), |path, segment| path.join(segment.as_str().expect("lease namespace segment")))
}

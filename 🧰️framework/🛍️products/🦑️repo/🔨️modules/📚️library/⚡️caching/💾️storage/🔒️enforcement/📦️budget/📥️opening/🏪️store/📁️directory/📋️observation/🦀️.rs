//! 🐚️ Observes directory-partition identity and bounded original records through anchored handles.

use super::{DirectoryAttachment, DirectoryAttachmentError, StoreIdentity};
use DirectoryAttachmentError::{Cancelled, Changed, Invalid, Unavailable};
use semio_framework_filesystem_workspace::{EntryFacts, Error, ErrorKind, IndexedRead, Workspace};
use semio_framework_schema_validator::{JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator, SchemaError, parse_bounded_buffer};
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const DIRECTORY_SCHEMA: &str = include_str!("../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json");
const FIXED_SCHEMA: &str = include_str!("../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧬️schema/🔣️.json");
const MOUNT_SCHEMA: &str = include_str!("../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️.json");
const SAFE_INTEGER: u64 = 9_007_199_254_740_991;
const RECEIPT_LIMIT: u64 = 4096;
const PLATFORM: &str = if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" };
const TERMINAL_SUFFIXES: [&str; 3] = [".retire.json", ".retire.json.pending", ".retired"];

struct Contract {
    anchor: OwnedJsonSchemaValidator,
    receipt: OwnedJsonSchemaValidator,
    fields: JsonValue,
    publication: String,
    unit_bytes: u64,
}

static CONTRACT: LazyLock<Contract> = LazyLock::new(|| {
    let parse = |text: &str| decode(text.as_bytes(), text.len(), &|| false).expect("native storage schema");
    let directory = parse(DIRECTORY_SCHEMA);
    let fixed = parse(FIXED_SCHEMA);
    let mut mount = parse(MOUNT_SCHEMA);
    mount.as_object_mut().unwrap().remove("definitions");
    let definitions = &directory["definitions"];
    let mut anchor = definitions["Anchor"].clone();
    let mut references = parse("{}");
    references.as_object_mut().unwrap().insert("Identity", definitions["Identity"].clone());
    anchor.as_object_mut().unwrap().insert("definitions", references);
    let mut receipt = fixed["definitions"]["ImageReceipt"].clone();
    receipt.as_object_mut().unwrap().get_mut("properties").unwrap().as_object_mut().unwrap()
        .insert("mountDirectory", mount);
    let fields = definitions["Protocol"]["const"].clone();
    let protocol = &crate::reservation::storage_definitions()["ImageProtocol"]["const"];
    Contract {
        anchor: OwnedJsonSchemaValidator::compile_value(&anchor).expect("directory anchor schema"),
        receipt: OwnedJsonSchemaValidator::compile_value(&receipt).expect("fixed directory receipt schema"),
        fields,
        publication: protocol["publicationDirectory"].as_str().unwrap().to_owned(),
        unit_bytes: protocol["unitBytes"].as_u64().unwrap(),
    }
});

fn field(name: &str) -> &'static str { CONTRACT.fields[name].as_str().unwrap() }
fn anchor_maximum() -> u64 { CONTRACT.fields["maximumAnchorBytes"].as_u64().unwrap() }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Directory {
    dev: u64,
    ino: u64,
    mode: u32,
}

impl Directory {
    fn from_facts(facts: &EntryFacts) -> Result<Self, DirectoryAttachmentError> {
        if !facts.directory { return Err(Unavailable); }
        let (dev,ino) = facts.physical_identity();
        Ok(Self { dev, ino, mode: facts.native_mode() })
    }

    fn matches(self, value: &JsonValue) -> bool {
        value["dev"].as_str() == Some(self.dev.to_string().as_str()) &&
            value["ino"].as_str() == Some(self.ino.to_string().as_str()) &&
            value["mode"].as_u64() == Some(self.mode.into())
    }

    fn json(self) -> String {
        format!(r#"{{"dev":"{}","ino":"{}","mode":{}}}"#, self.dev, self.ino, self.mode)
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Snapshot {
    directory: Directory,
    root: Directory,
    placeholder: Directory,
    anchor: EntryFacts,
    receipt: EntryFacts,
}

#[derive(Debug)]
pub(super) struct Observation { directory: PathBuf, actual: Snapshot }

impl Observation {
    pub(super) fn recheck(&self, cancelled: &dyn Fn() -> bool) -> Result<(), DirectoryAttachmentError> {
        let (_, actual) = capture(&self.directory, cancelled)?;
        if actual == self.actual { Ok(()) } else { Err(Changed) }
    }
}

pub(super) fn observe(directory: &Path, requested: Option<(u64, u64)>, cancelled: &dyn Fn() -> bool) -> Result<DirectoryAttachment, DirectoryAttachmentError> {
    let (parent, actual) = capture(directory, cancelled)?;
    let anchor = read(&parent, field("anchor"), &actual.anchor, anchor_maximum(), cancelled)?;
    let receipt = read(&parent, field("receipt"), &actual.receipt, RECEIPT_LIMIT, cancelled)?;
    let root = directory.join(field("root"));
    let backing = directory.join(field("anchor"));
    let (device, inode) = actual.anchor.physical_identity();
    let size = actual.anchor.byte_length();
    if [device, inode, size].into_iter().any(|value| value > SAFE_INTEGER) {
        return Err(Invalid);
    }
    let anchor_value = decode(&anchor, anchor_maximum() as usize, cancelled)?;
    let receipt = decode(&receipt, RECEIPT_LIMIT as usize, cancelled)?;
    validate(&CONTRACT.anchor, &anchor_value, cancelled)?;
    validate(&CONTRACT.receipt, &receipt, cancelled)?;
    let filesystem_bytes = anchor_value["filesystemBytes"].as_u64().ok_or(Invalid)?;
    let maximum_physical_bytes = anchor_value["maximumPhysicalBytes"].as_u64().ok_or(Invalid)?;
    let unit = CONTRACT.unit_bytes;
    if requested.is_some_and(|expected| expected != (filesystem_bytes, maximum_physical_bytes)) ||
        filesystem_bytes % unit != 0 ||
        filesystem_bytes.checked_add(unit).is_none_or(|minimum| minimum > maximum_physical_bytes) ||
        size > maximum_physical_bytes ||
        receipt["filesystemBytes"].as_u64() != Some(filesystem_bytes) ||
        receipt["maximumPhysicalBytes"].as_u64() != Some(maximum_physical_bytes) {
        return Err(Invalid);
    }
    if receipt["platform"].as_str() != Some(PLATFORM) || receipt["dev"].as_u64() != Some(device) ||
        receipt["ino"].as_u64() != Some(inode) || receipt["size"].as_u64() != Some(size) ||
        !actual.placeholder.matches(&receipt["mountDirectory"]) ||
        !actual.placeholder.matches(&anchor_value["underlying"]) {
        return Err(Invalid);
    }
    let fold = match anchor_value["caseFold"].as_str() {
        Some("insensitive") if cfg!(any(windows, target_os = "macos")) => ",\"caseFold\":\"insensitive\"",
        Some(_) => return Err(DirectoryAttachmentError::Unsupported),
        None => "",
    };
    let canonical_anchor = format!("{{\"version\":1,\"kind\":\"{}\",\"filesystemBytes\":{filesystem_bytes},\"maximumPhysicalBytes\":{maximum_physical_bytes},\"underlying\":{}{fold}}}\n",
        field("kind"), actual.placeholder.json());
    let text = std::str::from_utf8(&anchor).map_err(|_| Invalid)?;
    if text.strip_prefix('\u{feff}').unwrap_or(text) != canonical_anchor { return Err(Invalid); }

    let mapping = format!(r#"{{"kind":"{}","anchor":[{device},{inode},{size}],"volume":{}}}"#, field("kind"), actual.root.json());
    let identity = StoreIdentity { root: (actual.root.dev, actual.root.ino), backing: (device, inode), backing_bytes: size };
    let journal_resource = format!("native-storage:[\"{PLATFORM}\",{device},{inode},{size},\"{}\"]", mapping.replace('"', "\\\""));
    let observed = Observation { directory: directory.to_path_buf(), actual };
    observed.recheck(cancelled)?;
    Ok(DirectoryAttachment {
        root, backing, identity, maximum_physical_bytes, filesystem_bytes,
        case_sensitive: fold.is_empty(), journal_resource, observed,
    })
}

fn original_path(directory: &Path) -> bool {
    let Ok(actual) = fs::canonicalize(directory) else { return false; };
    #[cfg(windows)]
    { directory.to_str().zip(actual.to_str()).is_some_and(|(expected,physical)| super::windows_path::same_visible_path(expected,physical)) }
    #[cfg(not(windows))]
    { actual.as_os_str() == directory.as_os_str() }
}

fn capture(directory: &Path, cancelled: &dyn Fn() -> bool) -> Result<(Workspace, Snapshot), DirectoryAttachmentError> {
    checkpoint(cancelled)?;
    if !directory.is_absolute() || directory.to_str().is_none_or(|text| text.encode_utf16().count() + 21 > 256) ||
        !original_path(directory) {
        return Err(Unavailable);
    }
    for suffix in TERMINAL_SUFFIXES {
        let mut sibling = directory.as_os_str().to_owned();
        sibling.push(suffix);
        match fs::symlink_metadata(sibling) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            _ => return Err(Unavailable),
        }
    }
    let workspace = Workspace::new(directory).map_err(io_error)?;
    #[cfg(windows)]
    if !workspace.root_has_ntfs_indices().map_err(io_error)? { return Err(DirectoryAttachmentError::Unsupported); }
    let anchor_directory = Directory::from_facts(&workspace.root_entry_facts(cancelled).map_err(io_error)?)?;
    for name in [CONTRACT.publication.as_str(), CONTRACT.fields["swap"]["intent"].as_str().unwrap(),
        CONTRACT.fields["swap"]["temporary"].as_str().unwrap()] {
        if workspace.entry_facts(name, cancelled).map_err(io_error)?.is_some() { return Err(Unavailable); }
    }
    let at = |name| -> Result<Directory, DirectoryAttachmentError> {
        let facts = workspace.entry_facts(name, cancelled).map_err(io_error)?.ok_or(Unavailable)?;
        Directory::from_facts(&facts)
    };
    let root = at(field("root"))?;
    let placeholder = at(field("volume"))?;
    if root.dev != placeholder.dev || root.dev != anchor_directory.dev || root.ino == placeholder.ino {
        return Err(Unavailable);
    }
    let entry = |name, maximum| {
        let facts = workspace.entry_facts(name, cancelled).map_err(io_error)?.ok_or(Unavailable)?;
        if facts.directory || facts.link_count() != 1 || facts.physical_identity().0 != anchor_directory.dev ||
            facts.byte_length() == 0 || facts.byte_length() > maximum {
            return Err(Unavailable);
        }
        Ok(facts)
    };
    let anchor = entry(field("anchor"), anchor_maximum())?;
    let receipt = entry(field("receipt"), RECEIPT_LIMIT)?;
    checkpoint(cancelled)?;
    Ok((workspace, Snapshot { directory: anchor_directory, root, placeholder, anchor, receipt }))
}

fn read(workspace: &Workspace, name: &str, facts: &EntryFacts, maximum: u64, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, DirectoryAttachmentError> {
    let mut bytes = Vec::with_capacity(facts.byte_length() as usize);
    let actual = workspace.observe_entry_bytes(name, maximum, facts, cancelled, &mut |part| bytes.extend_from_slice(part)).map_err(io_error)?;
    if actual != IndexedRead::Observed { return Err(Changed); }
    Ok(bytes)
}

fn checkpoint(cancelled: &dyn Fn() -> bool) -> Result<(), DirectoryAttachmentError> {
    if cancelled() { Err(Cancelled) } else { Ok(()) }
}

fn io_error(error: Error) -> DirectoryAttachmentError {
    if error.kind == ErrorKind::Cancelled { Cancelled } else { Unavailable }
}

fn decode(bytes: &[u8], maximum: usize, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, DirectoryAttachmentError> {
    let text = std::str::from_utf8(bytes).map_err(|_| Invalid)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let interrupted = Cell::new(false);
    let value = parse_bounded_buffer(text, JsonBufferBounds::for_bytes(maximum), &|| {
        interrupted.set(interrupted.get() || cancelled());
        interrupted.get()
    });
    if interrupted.get() { return Err(Cancelled); }
    value.map_err(|_| Invalid)
}

fn validate(schema: &OwnedJsonSchemaValidator, value: &JsonValue, cancelled: &dyn Fn() -> bool) -> Result<(), DirectoryAttachmentError> {
    schema.validate_value_observing(value, &Default::default(), cancelled).map(|_| ()).map_err(|error|
        if matches!(error, SchemaError::Cancelled) { Cancelled } else { Invalid })
}

#[cfg(all(test, unix))]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

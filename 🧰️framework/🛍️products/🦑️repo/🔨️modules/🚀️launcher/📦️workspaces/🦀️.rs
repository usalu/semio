//! 🏠️ Read-only admission of the managed package namespace for a warm launcher.
#![cfg_attr(windows, feature(windows_by_handle))]
use serde_json::Value;
use std::fs::{self, File, Metadata};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub fn clean_path(path: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => { clean.pop(); }
            component => clean.push(component),
        }
    }
    clean
}

struct Declaration {
    path: &'static str,
    digest: &'static str,
    schema: &'static str,
    validator: std::sync::OnceLock<semio_framework_schema_validator::OwnedJsonSchemaValidator>,
}

impl Declaration {
    fn matches(&self, bytes: &[u8]) -> bool {
        if semio_framework_hash::sha256_hex(bytes) == self.digest { return true; }
        let Ok(source) = std::str::from_utf8(bytes) else { return false; };
        self.validator.get_or_init(|| semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(self.schema)
            .expect("generated namespace declaration")).validate_json(source).is_ok()
    }

    fn accepts(&self, root: &Path) -> bool {
        bounded_file(&root.join(self.path), MAX_MANIFEST).is_some_and(|bytes| self.matches(&bytes))
    }
}

include!(concat!(env!("OUT_DIR"), "/ns.rs"));

#[path = "🔗️publication/🦀️.rs"]
mod publication;

/// 🌱️ Observes the complete local roster before publishing links on the calling thread.
pub fn prepare_local(root: &Path, cancelled: impl Fn() -> bool) -> Option<std::io::Result<()>> {
    let root = root.to_path_buf();
    let limit = std::time::Duration::from_millis(OBSERVATION_MS);
    match semio_framework_store_gate::read_progressing(limit, Some(&cancelled), move |checkpoint| {
        if !DOCUMENTS.first()?.accepts(&root) { return None; }
        Some(publication::Prepared::inspect(&root, checkpoint))
    }) {
        Ok(prepared) => prepared.map(|result| result.and_then(|plans| plans.publish(cancelled))),
        Err(error) => Some(Err(error)),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Namespace { Managed, Detached, Unmanaged, Cold }

pub fn path_limit() -> usize { MAX_PATH }

pub fn allowed_path(path: &Path) -> bool {
    path.to_str().is_some_and(|text| text.encode_utf16().count() <= MAX_PATH)
}

pub fn relative_name(text: &str) -> bool {
    text.split('/').all(|part| !part.is_empty() && !matches!(part, "." | "..")
        && !part.contains(['\\', ':', '\0', '\r', '\n']))
}

pub fn hex(text: &str, count: usize) -> bool {
    text.len() == count && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(unix)]
pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    left.dev() == right.dev() && left.ino() == right.ino()
}

#[cfg(windows)]
pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    left.volume_serial_number().zip(left.file_index()).is_some_and(|identity| {
        right.volume_serial_number().zip(right.file_index()) == Some(identity)
    })
}

pub fn bounded_file(path: &Path, maximum: u64) -> Option<Vec<u8>> {
    if !allowed_path(path) { return None; }
    let before = fs::symlink_metadata(path).ok()?;
    if !before.is_file() || before.len() > maximum { return None; }
    let file = File::open(path).ok()?;
    let opened = file.metadata().ok()?;
    if !opened.is_file() || !same_file(&before, &opened) || opened.len() != before.len() { return None; }
    let mut buffer = Vec::new();
    file.take(maximum + 1).read_to_end(&mut buffer).ok()?;
    let after = fs::symlink_metadata(path).ok()?;
    (buffer.len() as u64 == opened.len() && after.is_file() && same_file(&opened, &after)
        && opened.len() == after.len() && opened.modified().ok() == after.modified().ok()).then_some(buffer)
}

fn between(value: u64, schema: &Value, min: &str, max: &str) -> bool {
    schema[min].as_u64().is_none_or(|bound| value >= bound)
        && schema[max].as_u64().is_none_or(|bound| value <= bound)
}

fn ready_value(value: &Value, schema: &Value) -> bool {
    if let Some(expected) = schema.get("const") { return value == expected; }
    match schema["type"].as_str() {
        Some("object") => value.as_object().is_some_and(|values| {
            schema["required"].as_array().is_some_and(|keys| keys.iter().all(|key| key.as_str().is_some_and(|key| values.contains_key(key))))
                && schema["additionalProperties"] == false
                && values.iter().all(|(key, value)| ready_value(value, &schema["properties"][key]))
        }),
        Some("array") => value.as_array().is_some_and(|values| {
            between(values.len() as u64, schema, "minItems", "maxItems")
                && values.iter().all(|entry| ready_value(entry, &schema["items"]))
        }),
        Some("string") => value.as_str().is_some_and(|text| {
            between(text.encode_utf16().count() as u64, schema, "minLength", "maxLength")
                && match schema["pattern"].as_str() { None => true, Some("^[a-f0-9]{64}$") => hex(text, 64), _ => false }
        }),
        Some("integer") => value.as_u64().is_some_and(|number| between(number, schema, "minimum", "maximum")),
        _ => false,
    }
}

#[cfg(test)]
#[test]
fn namespace_metadata_observes_consumed_fields() {
    let rows: Value = serde_json::from_str(include_str!("🧫️fixtures/metadata.json")).unwrap();
    let declaration = DOCUMENTS.last().unwrap();
    for row in rows.as_array().unwrap() {
        assert_eq!(declaration.matches(row["source"].as_str().unwrap().as_bytes()), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[cfg(test)]
#[test]
fn namespace_policy_observes_runtime_contracts() {
    let cases: Value = serde_json::from_str(include_str!("🧫️fixtures/policy.json")).unwrap();
    let declaration = &DOCUMENTS[0];
    for case in cases.as_array().unwrap() {
        let mut policy: Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).unwrap();
        let mut field = &mut policy;
        for key in case["path"].as_array().unwrap() {
            field = &mut field[key.as_str().unwrap()];
        }
        *field = Value::Null;
        assert_eq!(declaration.matches(&serde_json::to_vec(&policy).unwrap()), case["accepted"].as_bool().unwrap(), "{}", case["id"]);
    }
}

#[cfg(windows)]
pub fn windows_spelling(path: &Path) -> Option<PathBuf> {
    let value = path.to_str()?;
    if let Some(rest) = value.strip_prefix(r"\\?\UNC\") { return Some(PathBuf::from(format!(r"\\{rest}"))); }
    Some(PathBuf::from(value.strip_prefix(r"\\?\").unwrap_or(value)))
}

fn same_path(left: &Path, right: &Path) -> bool {
    if cfg!(windows) {
        let normalize = |path: &Path| {
            let text = path.to_string_lossy().replace('/', "\\");
            if let Some(rest) = text.strip_prefix(r"\\?\UNC\") { return format!(r"\\{rest}").to_lowercase(); }
            text.strip_prefix(r"\\?\").unwrap_or(&text).to_lowercase()
        };
        normalize(left) == normalize(right)
    } else { left == right }
}

pub fn observe(root: &Path, declarations: &Path, store: impl FnOnce(&str) -> PathBuf, cancelled: &dyn Fn() -> bool) -> std::io::Result<Option<Namespace>> {
    let store = store(STORE);
    let declarations = declarations.to_path_buf();
    let root = root.to_path_buf();
    semio_framework_store_gate::read_with_deadline(std::time::Duration::from_millis(OBSERVATION_MS), Some(cancelled), move || classify(&root, &declarations, &store))
}

fn classify(root: &Path, declarations: &Path, store: &Path) -> Option<Namespace> {
    let endpoint = root.join(ENDPOINT);
    let facts = match fs::symlink_metadata(&endpoint) {
        Ok(facts) => facts,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(Namespace::Cold),
        Err(_) => return None,
    };
    let link = match fs::read_link(&endpoint) {
        Ok(link) => link,
        Err(_) => return facts.is_dir().then_some(Namespace::Unmanaged),
    };

    if !DOCUMENTS.iter().all(|declaration| declaration.accepts(declarations)) { return None; }
    let (target, attached) = match endpoint.canonicalize() {
        Ok(target) if target.is_dir() => (target, true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (clean_path(&root.join(link)), false),
        _ => return None,
    };
    let generation = target.parent()?;
    let shorthand = generation.file_name()?.to_str()?;
    let candidate = generation.parent()?;
    let canonical_or_clean = |path: &Path| path.canonicalize().unwrap_or_else(|_| clean_path(path));
    let correct_store = if attached { same_path(candidate, &store.canonicalize().ok()?) }
        else { same_path(&canonical_or_clean(candidate), &canonical_or_clean(&store)) };
    if !allowed_path(&target) || target.file_name()? != ENDPOINT || !hex(shorthand, PREFIX) || !correct_store { return None; }
    if !attached { return Some(Namespace::Detached); }
    let receipt_path = generation.join(RECEIPT);
    if fs::symlink_metadata(&receipt_path).is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) {
        return Some(Namespace::Detached);
    }
    let ready: Value = serde_json::from_slice(&bounded_file(&receipt_path, MAX_RECEIPT)?).ok()?;
    let schema = serde_json::from_str(READY).ok()?;
    if !ready_value(&ready, &schema) || ready["scope"] != "."
        || !ready["generation"].as_str()?.starts_with(shorthand)
    { return None; }
    let mut matching_binding = false;
    for binding in ready["bindings"].as_array()? {
        let from = Path::new(binding["sourceDirectory"].as_str()?);
        let to = Path::new(binding["targetDirectory"].as_str()?);
        if !from.is_absolute() || !to.is_absolute() { return None; }
        if same_path(from, &endpoint) {
            if matching_binding || !same_path(&to.canonicalize().ok()?, &target) { return None; }
            matching_binding = true;
        }
    }
    matching_binding.then_some(Namespace::Managed)
}

#[cfg(test)]
#[test]
fn bounded_namespace_reads_preserve_admission() {
    use std::{io::ErrorKind, sync::mpsc, time::Duration};
    let cases: Value = serde_json::from_str(include_str!("🧫️fixtures/namespace-read.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let (release, blocked) = mpsc::channel::<()>();
        let stalled = row["stalled"].as_bool().unwrap();
        let cancelled = row["cancelled"].as_bool().unwrap();
        let limit = Duration::from_millis(if stalled { 20 } else { 1000 });
        let result = semio_framework_store_gate::read_with_deadline(limit, Some(&|| cancelled), move || {
            if stalled { let _ = blocked.recv(); }
            7
        });
        let observed = match result {
            Ok(7) => "ready",
            Err(error) if error.kind() == ErrorKind::TimedOut => "timeout",
            Err(error) if error.kind() == ErrorKind::Interrupted => "cancelled",
            other => panic!("unexpected admission {other:?}"),
        };
        drop(release);
        assert_eq!(observed, row["expected"].as_str().unwrap());
    }
}

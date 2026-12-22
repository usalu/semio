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
    source: &'static str,
    paths: &'static str,
    validator: std::sync::OnceLock<semio_framework_schema_validator::OwnedJsonSchemaValidator>,
}

impl Declaration {
    fn matches(&self, bytes: &[u8]) -> bool {
        if semio_framework_hash::sha256_hex(bytes) == self.digest { return true; }
        let Ok(source) = std::str::from_utf8(bytes) else { return false; };
        self.validator.get_or_init(|| semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(self.schema)
            .expect("generated namespace declaration")).validate_json(source).is_ok() || self.compatible(source)
    }

    /// 🤝️ Whether the pinned subtrees of the live declaration are compatible with the ones this binary embeds: wording, descriptions and additive optional fields never drift the namespace.
    fn compatible(&self, live: &str) -> bool {
        let Ok(paths) = serde_json::from_str::<Vec<Vec<String>>>(self.paths) else { return false; };
        let (Some(known), Some(now)) = (compatibility::parse(self.source), compatibility::parse(live)) else { return false; };
        match (compatibility::project(&known, &paths), compatibility::project(&now, &paths)) {
            (Some(known), Some(now)) => compatibility::compatible_with(compatibility::policy(), &known, &now),
            _ => false,
        }
    }

    fn accepts(&self, root: &Path) -> bool {
        bounded_file(&root.join(self.path), MAX_MANIFEST).is_some_and(|bytes| self.matches(&bytes))
    }
}

#[path = "../../📚️library/🏗️build/⌨️command/🛂️admission/🤝️compatibility/🦀️.rs"]
mod compatibility;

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
pub enum Namespace { Managed, Detached, Drifted, Unmanaged, Cold }

/// 🔎️ The first declaration file of the checkout that no longer matches the pin compiled into this binary, `None` when every declaration is accepted.
pub fn rejected_declaration(declarations: &Path) -> Option<&'static str> {
    DOCUMENTS.iter().find(|declaration| !declaration.accepts(declarations)).map(|declaration| declaration.path)
}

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

#[cfg(not(any(unix, windows)))]
pub fn same_file(_left: &Metadata, _right: &Metadata) -> bool { false }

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

/// 🧾️ Whether a regular file holds exactly the expected bytes, read within their length.
pub fn exact_file(path: &Path, expected: &[u8]) -> bool {
    bounded_file(path, expected.len() as u64).is_some_and(|bytes| bytes == expected)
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

fn consumer_claim(source: &[u8], root: &Path, generation: &Value) -> Option<bool> {
    static VALIDATOR: std::sync::OnceLock<semio_framework_schema_validator::OwnedJsonSchemaValidator> = std::sync::OnceLock::new();
    let source = std::str::from_utf8(source).ok()?;
    VALIDATOR.get_or_init(|| semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(CONSUMER_RECORD)
        .expect("generated consumer record")).validate_json(source).ok()?;
    let consumer: Value = serde_json::from_str(source).ok()?;
    if !same_path(Path::new(consumer["root"].as_str()?), root) { return None; }
    let mut scopes = consumer["rows"].as_array()?.iter().filter(|row| row["scope"] == ".");
    let Some(row) = scopes.next() else { return Some(false); };
    if scopes.next().is_some() { return None; }
    Some(&row["generation"] == generation
        && row["links"].as_array()?.iter().filter(|link| *link == ENDPOINT).count() == 1)
}

fn observe_consumer(root: &Path, store: &Path, generation: &Value) -> Option<Namespace> {
    #[cfg(windows)]
    let root = &windows_spelling(root)?;
    let digest = semio_framework_hash::sha256_hex(root.to_str()?.as_bytes());
    let path = store.join(CONSUMER_DIRECTORY).join(format!("{}{CONSUMER_SUFFIX}", &digest[..CONSUMER_ID]));
    if fs::symlink_metadata(&path).is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) {
        return Some(Namespace::Detached);
    }
    let source = bounded_file(&path, MAX_CONSUMER)?;
    Some(if consumer_claim(&source, root, generation)? { Namespace::Managed } else { Namespace::Detached })
}

#[cfg(test)]
#[test]
fn embedded_declarations_keep_only_their_pinned_subtrees_and_stay_compatible() {
    let embedded: usize = DOCUMENTS.iter().map(|declaration| declaration.source.len() + declaration.schema.len()).sum();
    assert!(embedded < 131072, "{embedded} bytes of generated namespace metadata");
    for declaration in &DOCUMENTS {
        assert!(declaration.compatible(declaration.source), "{}", declaration.path);
        let known: Value = serde_json::from_str(declaration.source).unwrap();
        let paths: Vec<Vec<String>> = serde_json::from_str(declaration.paths).unwrap();
        assert_eq!(compatibility::project(&known, &paths), Some(known), "{}", declaration.path);
    }
}

#[cfg(test)]
#[test]
fn neutral_consumer_claims_match_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/neutral-consumer.json")).unwrap();
    let root = std::env::temp_dir();
    let generation = &fixture["generation"];
    for case in fixture["cases"].as_array().unwrap() {
        let mut record = serde_json::json!({"version":1,"purpose":"dependency-consumer","root":root,"atMs":0,
            "rows":[{"scope":".","generation":generation,"links":[ENDPOINT]}]});
        match case["name"].as_str().unwrap() {
            "exact" => {},
            "other-root" => record["root"] = serde_json::json!(root.join("other")),
            "other-generation" => record["rows"][0]["generation"] = serde_json::json!("b".repeat(64)),
            "missing-endpoint" => record["rows"][0]["links"] = serde_json::json!(["child/node_modules"]),
            "duplicate-scope" => {
                let row = record["rows"][0].clone();
                record["rows"].as_array_mut().unwrap().push(row);
            }
            "duplicate-endpoint" => record["rows"][0]["links"] = serde_json::json!([ENDPOINT,ENDPOINT]),
            "foreign-field" => record["foreign"] = Value::from(true),
            "no-root-scope" => record["rows"][0]["scope"] = Value::from("child"),
            name => panic!("Unknown neutral consumer case {name}"),
        }
        assert_eq!(consumer_claim(record.to_string().as_bytes(), &root, generation), case["agree"].as_bool(), "{case}");
    }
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
    if !DOCUMENTS.iter().all(|declaration| declaration.accepts(declarations)) {
        return attached.then_some(Namespace::Drifted);
    }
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
    let consumer_store = store.parent()?;
    let neutral = |base: &Path| base.join(CONSUMER_DIRECTORY).join(CONSUMER_NEUTRAL).join(ENDPOINT);
    let canonical_store = canonical_or_clean(consumer_store);
    let neutral_sources = [neutral(consumer_store), neutral(&canonical_store)];
    let mut matching_binding = None;
    for binding in ready["bindings"].as_array()? {
        let from = Path::new(binding["sourceDirectory"].as_str()?);
        let to = Path::new(binding["targetDirectory"].as_str()?);
        if !from.is_absolute() || !to.is_absolute() { return None; }
        let direct = same_path(from, &endpoint);
        let shared = neutral_sources.iter().any(|source| same_path(from, source));
        if direct || shared {
            if matching_binding.is_some() || !same_path(&to.canonicalize().ok()?, &target) { return None; }
            matching_binding = Some(shared);
        }
    }
    match matching_binding? {
        false => Some(Namespace::Managed),
        true => observe_consumer(root, consumer_store, &ready["generation"]),
    }
}

#[cfg(all(test, unix))]
#[test]
fn drift_classification_requires_the_owned_attached_endpoint() {
    use std::os::unix::fs::symlink;
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let base = base.join(format!("ns-drift-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    let cases: Vec<Value> = serde_json::from_str(include_str!("🧫️fixtures/drifted.json")).unwrap();
    let results: Vec<_> = cases.iter().map(|row| {
        let case = row["case"].as_str().unwrap();
        let root = base.join(case);
        fs::create_dir(&root).unwrap();
        let store = root.join(STORE);
        let image = if case == "foreign" { root.join("foreign") } else { store.clone() };
        let generation = if case == "wrong-generation" { "z".repeat(PREFIX) } else { "a".repeat(PREFIX) };
        let endpoint = if case == "wrong-name" { "elsewhere" } else { ENDPOINT };
        let target = image.join(generation).join(endpoint);
        if case != "detached" { fs::create_dir_all(&target).unwrap(); }
        symlink(&target, root.join(ENDPOINT)).unwrap();
        classify(&root, &base, &store)
    }).collect();
    fs::remove_dir_all(&base).unwrap();
    for (row, result) in cases.iter().zip(results) {
        assert_eq!(result, row["drifted"].as_bool().unwrap().then_some(Namespace::Drifted), "{}", row["id"]);
    }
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

#[cfg(test)]
#[test]
fn a_text_edit_of_a_pinned_declaration_is_compatible_and_a_behavioural_edit_is_not() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(8).unwrap();
    let declaration = DOCUMENTS.iter().find(|declaration| declaration.path.ends_with("🔗️consumers/🧬️schema/🔣️.json")).unwrap();
    let live = fs::read_to_string(root.join(declaration.path)).unwrap();
    assert!(declaration.matches(live.as_bytes()));
    let mut document: Value = serde_json::from_str(&live).unwrap();
    let set = |document: &mut Value, at: &str, value: Value| compatibility::edit(document, &serde_json::json!({"op": "set", "at": at, "value": value}));
    set(&mut document, "/$defs/Consumer/description", Value::String("reworded".to_owned()));
    assert!(declaration.matches(document.to_string().as_bytes()));
    set(&mut document, "/$defs/Consumer/properties/version/const", Value::from(99));
    assert!(!declaration.matches(document.to_string().as_bytes()));
}

#[cfg(test)]
#[test]
fn exact_files_match_shared_vectors() {
    let rows: Value = serde_json::from_str(include_str!("🧫️fixtures/exact-file.json")).unwrap();
    let directory = std::env::temp_dir().join(format!("exact-file-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    for (index, row) in rows.as_array().unwrap().iter().enumerate() {
        let path = directory.join(index.to_string());
        if let Some(content) = row["content"].as_str() { fs::write(&path, content).unwrap(); }
        assert_eq!(exact_file(&path, row["expected"].as_str().unwrap().as_bytes()), row["exact"] == true, "{row}");
    }
    fs::remove_dir_all(directory).unwrap();
}

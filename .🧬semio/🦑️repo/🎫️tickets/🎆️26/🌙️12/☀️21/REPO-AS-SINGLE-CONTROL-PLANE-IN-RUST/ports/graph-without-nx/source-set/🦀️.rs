//! 🧾️ The source set of one crate: the files a compilation reads, or the reason no static reading can name them.
//! @see the TypeScript route `cargoSourceSetV1` of the native manifests; both answer the shared mounted-sources corpus.

use semio_framework_hash::Sha256;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use semio_framework_toml_syntax as toml;
use serde_json::{json, Map, Value};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

#[path = "🔖️references/🦀️.rs"]
mod references;
use references::{references, Include, Module, References};

static POLICY: LazyLock<Policy> = LazyLock::new(Policy::read);

struct Policy {
    maximum_file_bytes: u64,
    maximum_source_bytes: u64,
    maximum_path_units: usize,
    assertion: String,
    generated: Vec<String>,
    opaque: Vec<String>,
    digest_hex: usize,
}

impl Policy {
    fn read() -> Policy {
        let parse = |text: &str| serde_json::from_str::<Value>(text).expect("source set policy");
        let schema = parse(include_str!("../🦀️native-manifests/🧬️schema/🔣️.json"));
        let limits = &schema["definitions"]["BuildScriptPolicy"]["const"];
        let closed = json!({"$ref": "#/definitions/BuildScriptAssertion", "definitions": schema["definitions"]});
        let caching = parse(include_str!("../../../../⚡️caching/🔣️policy.json"));
        let descriptor = parse(include_str!("../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧬️schema/🔣️.json"));
        let retirement = parse(include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🧬️schema/🔣️.json"));
        let preservation = &descriptor["definitions"]["RelativePreservationProtocol"]["const"];
        let number = |key: &str| limits[key].as_u64().expect("source set limit");
        let words = |value: &Value| value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
        Policy {
            maximum_file_bytes: number("maximumFileBytes"),
            maximum_source_bytes: number("maximumSourceBytes"),
            maximum_path_units: number("maximumPathUnits") as usize,
            assertion: closed.to_string(),
            generated: words(&caching["generatedDirectories"]),
            opaque: [&preservation["capsulePrefix"], &retirement["definitions"]["Policy"]["const"]["markerPrefix"]].iter().filter_map(|prefix| prefix.as_str().map(str::to_owned)).collect(),
            digest_hex: preservation["capsuleDigestHex"].as_u64().expect("opaque digest width") as usize,
        }
    }

    fn opaque(&self, name: &str) -> bool {
        self.opaque.iter().any(|prefix| name.strip_prefix(prefix.as_str()).is_some_and(|digest| digest.len() == self.digest_hex && digest.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))))
    }
}

const MEMO_ENTRIES: usize = 16384;

type Parsed = Result<Arc<References>, String>;

/// 🧠️ Parsed references by content digest, shared by every crate asked through it: at most `limit` entries, the oldest leaving first; sources themselves are not retained.
pub struct Memo {
    limit: usize,
    entries: Mutex<(HashMap<[u8; 32], Parsed>, VecDeque<[u8; 32]>)>,
}

impl Default for Memo {
    fn default() -> Memo { Memo::new(MEMO_ENTRIES) }
}

impl Memo {
    pub fn new(limit: usize) -> Memo { Memo { limit, entries: Mutex::default() } }

    pub fn len(&self) -> usize { self.entries.lock().expect("memo").0.len() }

    pub fn is_empty(&self) -> bool { self.len() == 0 }

    fn read(&self, file: &Path) -> Parsed {
        let bytes = fs::read(file).map_err(|error| error.to_string())?;
        let digest = Sha256::digest(&bytes);
        if let Some(known) = self.entries.lock().expect("memo").0.get(&digest) { return known.clone(); }
        let parsed = references(&String::from_utf8_lossy(&bytes)).map(Arc::new);
        let mut entries = self.entries.lock().expect("memo");
        let (known, order) = &mut *entries;
        if known.insert(digest, parsed.clone()).is_none() { order.push_back(digest); }
        while known.len() > self.limit {
            let Some(oldest) = order.pop_front() else { break };
            known.remove(&oldest);
        }
        parsed
    }
}

/// 🧾️ The Rust source set of the crate at `root` below `workspace`; a `compiled` set leaves out what only `cfg(test)` mounts.
pub fn cargo_source_set(workspace: &Path, root: &str, include_tests: bool, compiled: bool) -> Value {
    cargo_source_set_with(&Memo::default(), workspace, root, include_tests, compiled)
}

/// 🧾️ As [`cargo_source_set`], keeping parsed references across crates.
pub fn cargo_source_set_with(memo: &Memo, workspace: &Path, root: &str, include_tests: bool, compiled: bool) -> Value {
    let workspace = normalize(workspace);
    let unresolved = |reason: &str, message: Option<String>| {
        let mut set = json!({"version": 1, "root": root, "resolved": false, "reason": reason});
        if let Some(message) = message.filter(|message| !message.is_empty()) { set["message"] = json!(message); }
        set
    };
    let local = |message: String| message.replace(&format!("{}{}", workspace.display(), std::path::MAIN_SEPARATOR), "");
    let directory = normalize(&workspace.join(root));
    let manifest = directory.join("Cargo.toml");
    if !manifest.exists() { return unresolved("no-manifest", None); }
    let cargo = match fs::read_to_string(&manifest).map_err(|error| error.to_string()).and_then(|text| toml::parse(&text, &|| false).map_err(|error| error.to_string())) {
        Ok(cargo) => cargo,
        Err(error) => return unresolved("unparsable", Some(local(format!("{error}: {}", manifest.display())))),
    };
    let entries = entries(&cargo, &directory, include_tests);
    if entries.is_empty() { return unresolved("no-entries", None); }
    let build = &cargo["package"]["build"];
    let script = (!matches!(build, toml::Value::Flag(false))).then(|| resolve(&directory, build.text().unwrap_or("build.rs"))).filter(|script| script.exists());
    let answer = || -> Result<Value, (&'static str, Option<String>)> {
        let refused = |message: String| (reason(&message), Some(local(message)));
        if let Some(script) = &script {
            if !asserted(memo, &cargo, script, &workspace, &directory).map_err(refused)? { return Err(("build-script", None)); }
        }
        let read = walk(memo, &entries, &directory, compiled, None).map_err(refused)?;
        let place = |file: &PathBuf| format!("{{workspaceRoot}}/{}", relative(&workspace, file));
        let mut emitters = Vec::new();
        for file in read.iter().filter(|file| rust(file) && file.exists()) {
            if memo.read(file).map_err(refused)?.emitted > 0 { emitters.push(place(file)); }
        }
        let mut set = json!({"version": 1, "root": root, "resolved": true, "files": read.iter().map(place).collect::<Vec<_>>()});
        if !emitters.is_empty() { set["emitters"] = json!(emitters); }
        Ok(set)
    };
    answer().unwrap_or_else(|(reason, message)| unresolved(reason, message))
}

fn reason(message: &str) -> &'static str {
    [("Generated Rust modules", "macro-mount"), ("Conditional Rust mount", "conditional-mount"), ("Dynamic Rust include", "dynamic-include")].iter().find(|(prefix, _)| message.starts_with(prefix)).map_or("unparsable", |(_, reason)| reason)
}

fn entries(cargo: &toml::Value, directory: &Path, include_tests: bool) -> Vec<PathBuf> {
    let mut named = vec![cargo["lib"]["path"].text().unwrap_or("src/lib.rs"), "src/main.rs"];
    let targets: &[&str] = if include_tests { &["bin", "test", "bench", "example"] } else { &["bin"] };
    for kind in targets { named.extend(cargo[*kind].items().iter().filter_map(|target| target["path"].text())); }
    let build = &cargo["package"]["build"];
    if !matches!(build, toml::Value::Flag(false)) { named.push(build.text().unwrap_or("build.rs")); }
    let mut found: Vec<PathBuf> = named.iter().filter(|path| !path.is_empty()).map(|path| resolve(directory, path)).filter(|path| path.exists()).collect();
    let folders: &[&str] = if include_tests { &["src/bin", "tests", "examples", "benches"] } else { &["src/bin"] };
    for folder in folders {
        let folder = resolve(directory, folder);
        let mut children: Vec<_> = fs::read_dir(&folder).into_iter().flatten().filter_map(Result::ok).collect();
        children.sort_by_key(|child| child.file_name());
        for child in children {
            let path = folder.join(child.file_name());
            let path = if child.file_type().is_ok_and(|kind| kind.is_dir()) { path.join("main.rs") } else { path };
            if rust(&path) && path.exists() { found.push(path); }
        }
    }
    found
}

fn walk(memo: &Memo, entries: &[PathBuf], manifest: &Path, compiled: bool, allowed: Option<&HashSet<PathBuf>>) -> Result<Vec<PathBuf>, String> {
    let mut walk = Walk { memo, manifest, compiled, allowed, files: BTreeSet::new(), visited: HashSet::new() };
    for entry in entries { walk.visit(entry, parent(entry))?; }
    Ok(walk.files.into_iter().map(|(_, file)| file).collect())
}

struct Walk<'a> {
    memo: &'a Memo,
    manifest: &'a Path,
    compiled: bool,
    allowed: Option<&'a HashSet<PathBuf>>,
    files: BTreeSet<(Vec<u16>, PathBuf)>,
    visited: HashSet<(PathBuf, PathBuf)>,
}

impl Walk<'_> {
    fn add(&mut self, file: &Path) { self.files.insert((file.to_string_lossy().encode_utf16().collect(), file.to_path_buf())); }

    fn visit(&mut self, file: &Path, base: PathBuf) -> Result<(), String> {
        if self.allowed.is_some_and(|allowed| !allowed.contains(file)) { return Err(format!("Unlisted asserted build script Source: {}", file.display())); }
        self.add(file);
        if !file.exists() || !self.visited.insert((file.to_path_buf(), base.clone())) || !rust(file) { return Ok(()); }
        let found = self.memo.read(file).map_err(|error| format!("{error}: {}", file.display()))?;
        if self.compiled && found.file_test { return Ok(()); }
        let folder = parent(file);
        for (index, include) in found.includes.iter().enumerate() {
            if self.compiled && found.test_includes.contains(&index) { continue; }
            let target = resolve(&folder, &self.literal(include));
            self.visit(&target, parent(&target))?;
        }
        self.scope(&found.modules, &base, &folder, true)
    }

    fn literal(&self, include: &Include) -> String {
        match include {
            Include::Text(text) => text.clone(),
            Include::Manifest => self.manifest.to_string_lossy().into_owned(),
            Include::Parts(parts) => parts.iter().map(|part| self.literal(part)).collect(),
        }
    }

    fn scope(&mut self, modules: &[Module], base: &Path, folder: &Path, file_scope: bool) -> Result<(), String> {
        for module in modules {
            if self.compiled && module.test { continue; }
            if let Some(children) = &module.modules {
                self.scope(children, &resolve(base, module.path.as_deref().unwrap_or(&module.name)), folder, false)?;
                continue;
            }
            let candidates = match &module.path {
                None => vec![resolve(base, &format!("{}.rs", module.name)), resolve(base, &format!("{}/mod.rs", module.name))],
                Some(path) => vec![resolve(if file_scope { folder } else { base }, path)],
            };
            if !candidates.iter().any(|child| child.exists()) { candidates.iter().for_each(|child| self.add(child)); }
            for child in candidates.iter().filter(|child| child.exists()) {
                let named = module.path.is_none() && child.file_name().is_some_and(|name| name.to_string_lossy() == format!("{}.rs", module.name));
                let next = if named { parent(child).join(&module.name) } else { parent(child) };
                self.visit(child, next)?;
            }
        }
        Ok(())
    }
}

/// 🧷️ Whether an authored link-only assertion covers exactly the reviewed closure of the build script.
fn asserted(memo: &Memo, cargo: &toml::Value, script: &Path, workspace: &Path, manifest: &Path) -> Result<bool, String> {
    let assertion = plain(&cargo["package"]["metadata"]["semio"]["build-script"]);
    let dependencies = |owner: &toml::Value| owner["build-dependencies"].entries().next().is_some();
    if !OwnedJsonSchemaValidator::compile(&POLICY.assertion).expect("assertion schema").is_valid_json(&assertion.to_string()) || dependencies(cargo) || cargo["target"].entries().any(|(_, target)| dependencies(target)) { return Ok(false); }
    if assertion["script"].as_str() != Some(relative(workspace, script).as_str()) { return Ok(false); }
    let mut declared = HashSet::new();
    let mut bytes = 0;
    for row in assertion["files"].as_array().into_iter().flatten() {
        let (Some(path), Some(sha256)) = (row["path"].as_str(), row["sha256"].as_str()) else { return Ok(false) };
        let reserved = |part: &str| part.is_empty() || matches!(part, "." | ".." | ".🧬semio") || POLICY.generated.iter().any(|name| name == part) || POLICY.opaque(part);
        if path.contains([':', '\\', '\0']) || Path::new(path).is_absolute() || path.split('/').any(reserved) { return Ok(false); }
        let absolute = resolve(workspace, path);
        if absolute.to_string_lossy().encode_utf16().count() > POLICY.maximum_path_units || relative(workspace, &absolute) != path || declared.contains(&absolute) { return Ok(false); }
        let facts = fs::symlink_metadata(&absolute).map_err(|error| error.to_string())?;
        if !facts.is_file() || facts.len() > POLICY.maximum_file_bytes { return Ok(false); }
        bytes += facts.len();
        if bytes > POLICY.maximum_source_bytes { return Ok(false); }
        let source = fs::read(&absolute).map_err(|error| error.to_string())?;
        if source.len() as u64 != facts.len() || semio_framework_hash::sha256_hex(&source) != sha256 { return Ok(false); }
        declared.insert(absolute);
    }
    if !declared.contains(script) { return Ok(false); }
    let actual = walk(memo, &[script.to_path_buf()], manifest, true, Some(&declared))?;
    Ok(actual.len() == declared.len() && actual.iter().all(|file| declared.contains(file)))
}

fn plain(value: &toml::Value) -> Value {
    match value {
        toml::Value::Text(text) => json!(text),
        toml::Value::Flag(flag) => json!(flag),
        toml::Value::Integer(number) => json!(number),
        toml::Value::Float(number) => json!(number),
        toml::Value::Array(items) | toml::Value::Tables(items) => Value::Array(items.iter().map(plain).collect()),
        toml::Value::Table(..) | toml::Value::Inline(_) => Value::Object(value.entries().map(|(key, value)| (key.to_owned(), plain(value))).collect::<Map<_, _>>()),
        toml::Value::Absent | toml::Value::Date => Value::Null,
    }
}

fn rust(file: &Path) -> bool { file.as_os_str().to_string_lossy().ends_with(".rs") }

fn parent(file: &Path) -> PathBuf { file.parent().map_or_else(|| file.to_path_buf(), Path::to_path_buf) }

fn normalize(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut built, part| {
        match part {
            Component::CurDir => {}
            Component::ParentDir => { built.pop(); }
            other => built.push(other),
        }
        built
    })
}

fn resolve(base: &Path, path: &str) -> PathBuf { normalize(&base.join(path)) }

fn relative(from: &Path, to: &Path) -> String {
    let (from, to): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let shared = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    from[shared..].iter().map(|_| "..".to_owned()).chain(to[shared..].iter().map(|part| part.as_os_str().to_string_lossy().into_owned())).collect::<Vec<_>>().join("/")
}

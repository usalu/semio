//! 📋️ Selects the TypeScript files and their direct importers from the authored policy.

use semio_framework_hash::sha256_hex;
use serde_json::json;
pub use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const READ_BYTES: usize = 65536;

#[derive(Debug)]
pub struct Refusal {
    pub key: &'static str,
    pub fields: Value,
}

impl Refusal {
    pub fn new(key: &'static str, fields: Value) -> Self {
        Self { key, fields }
    }
}

fn check(cancelled: &dyn Fn() -> bool) -> Result<(), Refusal> {
    if cancelled() {
        return Err(Refusal::new("cancelled", Value::Null));
    }
    Ok(())
}

pub struct Options<'a> {
    pub paths: Vec<&'a str>,
    pub json: bool,
    pub no_importers: bool,
    pub declarations: bool,
    pub all_errors: bool,
    pub local: bool,
}

pub fn options<'a>(args: &'a [String], maximum: u64) -> Result<Options<'a>, Refusal> {
    let mut result = Options { paths: Vec::new(), json: false, no_importers: false, declarations: false, all_errors: false, local: false };
    let mut language = None;
    let mut tail = false;
    let mut words = args.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if tail || word == "-" || !word.starts_with('-') {
            result.paths.push(word);
        } else if word == "--" {
            tail = true;
        } else {
            match word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value))) {
                ("--lang", inline) => {
                    let value = inline.or_else(|| words.next()).filter(|value| !value.is_empty() && !value.starts_with("--"));
                    if value.is_none() {
                        return Err(Refusal::new("option.value", json!({"option":"--lang"})));
                    }
                    language = value;
                }
                ("--json", None) => result.json = true,
                ("--no-importers", None) => result.no_importers = true,
                ("--declarations", None) => result.declarations = true,
                ("--all-errors", None) => result.all_errors = true,
                ("--local", None) => result.local = true,
                ("--dry-run", None) => (),
                _ => return Err(Refusal::new("option.unknown", json!({"option":word}))),
            }
        }
    }
    if let Some(value) = language.filter(|value| !matches!(*value, "en" | "de")) {
        return Err(Refusal::new("language.unknown", json!({"value":value})));
    }
    if result.paths.is_empty() && !result.declarations {
        return Err(Refusal::new("usage", Value::Null));
    }
    if result.paths.len() as u64 > maximum {
        return Err(Refusal::new("files.too-many", json!({"maximum":maximum,"count":result.paths.len()})));
    }
    let mut seen = HashSet::new();
    result.paths.retain(|path| seen.insert(*path));
    Ok(result)
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn extension<'a>(path: &str, values: &'a Value) -> Option<&'a str> {
    strings(values).find(|suffix| path.ends_with(suffix))
}

fn checked(path: &str, policy: &Value) -> bool {
    extension(path, &policy["checkExtensions"]).is_some() ||
        extension(path, &policy["declarationExtensions"]).is_some()
}

pub fn slash(path: &Path) -> String {
    if cfg!(windows) { path.to_string_lossy().replace('\\', "/") } else { path.to_string_lossy().into_owned() }
}

fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort_unstable_by(|a,b| a.encode_utf16().cmp(b.encode_utf16()));
    values.dedup();
    values
}

fn read_failure(path: &Path) -> Refusal {
    Refusal::new("path.read", json!({"path": slash(path)}))
}

pub fn walk(
    directory: &Path, policy: &Value, cancelled: &dyn Fn() -> bool,
    visit: &mut dyn FnMut(PathBuf) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let mut stack = vec![fs::read_dir(directory).map_err(|_| read_failure(directory))?];
    while let Some(entries) = stack.last_mut() {
        check(cancelled)?;
        let Some(entry) = entries.next() else { stack.pop(); continue; };
        let row = entry.map_err(|_| read_failure(directory))?;
        let path = row.path();
        if strings(&policy["skipDirectories"]).any(|name| row.file_name() == name) {
            continue;
        }
        let kind = row.file_type().map_err(|_| read_failure(&path))?;
        if kind.is_dir() {
            stack.push(fs::read_dir(&path).map_err(|_| read_failure(&path))?);
        } else if kind.is_file() {
            visit(path)?;
        }
    }
    Ok(())
}

fn from_live(path: &Path, root: &Path, live: Option<&Path>) -> PathBuf {
    if let Some(relative) = live.and_then(|live| path.strip_prefix(live).ok()).filter(|path| !path.as_os_str().is_empty()) {
        return root.join(relative);
    }
    path.to_owned()
}

pub struct Touched {
    pub files: Vec<String>,
    pub pairs: Vec<(String, String)>,
}

pub fn touched(
    root: &Path, directory: &Path, paths: &[&str], live: Option<&Path>, policy: &Value,
    cancelled: &dyn Fn() -> bool,
) -> Result<Touched, Refusal> {
    let mut files = Vec::new();
    let mut pairs = HashMap::new();
    let live_physical = live.and_then(|path| fs::canonicalize(path).ok());
    for name in paths {
        check(cancelled)?;
        let input = Path::new(name);
        let path = if input.is_absolute() {
            from_live(&from_live(input, root, live), root, live_physical.as_deref())
        } else {
            let from_directory = directory.join(input);
            if from_directory.exists() { from_directory } else { root.join(input) }
        };
        let actual = fs::canonicalize(&path).map_err(|_| Refusal::new("path.missing", json!({"path":name})))?;
        actual.strip_prefix(root).map_err(|_| Refusal::new("path.outside", json!({"path":name})))?;
        let mut sources = false;
        let mut visit = |file: PathBuf| {
            let file = slash(file.strip_prefix(root).map_err(|_| Refusal::new("path.outside", json!({"path":name})))?);
            if checked(&file, policy) {
                sources = true;
                if let Some(suffix) = extension(&file, &policy["declarationExtensions"]) {
                    let script_extension = strings(&policy["scriptExtensions"]).next().unwrap();
                    let script = format!("{}{script_extension}", &file[..file.len() - suffix.len()]);
                    if root.join(&script).exists() { pairs.insert(file.clone(), script); }
                }
                files.push(file);
            } else if let Some(suffix) = extension(&file, &policy["scriptExtensions"]) {
                sources = true;
                let extension = strings(&policy["declarationExtensions"]).next().unwrap();
                let declaration = format!("{}{extension}", &file[..file.len() - suffix.len()]);
                if root.join(&declaration).exists() {
                    pairs.insert(declaration.clone(),file);
                    files.push(declaration);
                }
            }
            Ok(())
        };
        if actual.is_dir() { walk(&actual, policy, cancelled, &mut visit)?; }
        else { visit(actual)?; }
        if !sources {
            return Err(Refusal::new("path.nothing", json!({"path":name})));
        }
    }
    let mut pairs = pairs.into_iter().collect::<Vec<_>>();
    pairs.sort_by(|(left,_),(right,_)| left.encode_utf16().cmp(right.encode_utf16()));
    Ok(Touched { files: sorted(files), pairs })
}

fn key(path: &str) -> &str {
    [".d.mts", ".mts", ".mjs", ".tsx", ".ts", ".js", ".jsx", ".cjs", ".cts"].iter()
        .find_map(|suffix| path.strip_suffix(suffix)).unwrap_or(path)
}

fn import_key(path: &str, specifier: &str) -> String {
    let directory = path.rsplit_once('/').map_or("", |(dir, _)| dir);
    let joined = if cfg!(windows) { specifier.replace('\\', "/") } else { specifier.to_owned() };
    let mut parts = Vec::new();
    for part in directory.split('/').chain(joined.split('/')) {
        match part {
            "" | "." => (),
            ".." if parts.last().is_some_and(|last| *last != "..") => { parts.pop(); },
            _ => parts.push(part),
        }
    }
    if parts.is_empty() { return ".".to_owned(); }
    let mut name = parts.join("/");
    if specifier.ends_with('/') { name.push('/'); }
    key(&name).to_owned()
}

fn whitespace(c: char) -> bool {
    matches!(c, '\t'..='\r' | ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' |
        '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn import_start(text: &str) -> Option<usize> {
    let mut prefix = text.trim_end_matches(whitespace);
    let mut opens = 0;
    while let Some(before) = prefix.strip_suffix('(') {
        opens += 1;
        if opens > 2 { return None; }
        prefix = before.trim_end_matches(whitespace);
    }
    for (word, minimum, maximum) in [("import", 0, 2), ("from", 0, 1), ("require", 1, 2)] {
        if let Some(before) = prefix.strip_suffix(word) {
            let at_boundary = before.as_bytes().last().is_none_or(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_');
            return (at_boundary && (minimum..=maximum).contains(&opens)).then_some(before.len());
        }
    }
    None
}

fn imports(path: &str, text: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<String>, Refusal> {
    check(cancelled)?;
    let mut imports = Vec::new();
    let mut seen = HashSet::new();
    let mut candidates = ["\"./", "\"../", "'./", "'../", "`./", "`../"].map(|prefix| text.match_indices(prefix).peekable());
    let mut resume = 0;
    loop {
        let next = candidates.iter_mut().enumerate().filter_map(|(index, iterator)|
            iterator.peek().map(|(offset, _)| (*offset, index))).min();
        let Some((offset, index)) = next else { break; };
        candidates[index].next();
        check(cancelled)?;
        if offset < resume || import_start(&text[..offset]).is_none_or(|start| start < resume) { continue; }
        let specifier = &text[offset + 1..];
        let Some(end) = specifier.find(['\'', '"', '`', '\n']) else { continue; };
        if specifier.as_bytes()[end] == b'\n' { continue; }
        resume = offset + end + 2;
        let relative = import_key(path, &specifier[..end]);
        if seen.insert(relative.clone()) { imports.push(relative); }
    }
    Ok(imports)
}

struct IndexRow {
    millis: f64,
    bytes: u64,
    keys: Vec<String>,
}

pub fn read_bounded(path: &Path, maximum: usize, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, Refusal> {
    let file = File::open(path).map_err(|_| read_failure(path))?;
    let mut file = file.take((maximum + 1) as u64);
    let mut bytes = Vec::new();
    let mut chunk = [0; READ_BYTES];
    loop {
        check(cancelled)?;
        let count = file.read(&mut chunk).map_err(|_| read_failure(path))?;
        if count == 0 { return Ok(bytes); }
        if bytes.len() + count > maximum {
            return Err(Refusal::new("path.bound", json!({"path": slash(path), "maximum":maximum})));
        }
        bytes.extend_from_slice(&chunk[..count]);
    }
}

fn read_index(path: &Path, maximum: usize, cancelled: &dyn Fn() -> bool) -> HashMap<String, IndexRow> {
    let Ok(bytes) = read_bounded(path, maximum, cancelled) else { return HashMap::new(); };
    let Ok(document) = serde_json::from_slice::<HashMap<String, Value>>(&bytes) else { return HashMap::new(); };
    document.into_iter().filter_map(|(name, row)| {
        let keys = row[2].as_array()?.iter().map(|value| value.as_str().map(str::to_owned)).collect::<Option<_>>()?;
        Some((name, IndexRow { millis: row[0].as_f64()?, bytes: row[1].as_u64()?, keys }))
    }).collect()
}

struct IndexOutput<'a> {
    file: File,
    remaining: usize,
    cancelled: &'a dyn Fn() -> bool,
}

impl Write for IndexOutput<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if (self.cancelled)() { return Err(io::Error::other("typecheck cancelled")); }
        if bytes.len() > self.remaining { return Err(io::Error::other("typecheck index limit")); }
        let written = self.file.write(bytes)?;
        self.remaining -= written;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

fn publish_index(path: &Path, next: &BTreeMap<String, Value>, maximum: usize, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("index directory"))?;
    let temporary = path.with_extension(format!("{}.{}.tmp", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()));
    let file = OpenOptions::new().write(true).create_new(true).open(&temporary)?;
    let mut output = BufWriter::new(IndexOutput { file, remaining: maximum, cancelled });
    let written = serde_json::to_writer(&mut output, next).map_err(io::Error::other).and_then(|_| output.flush());
    drop(output);
    let result = written.and_then(|_| {
        if cancelled() { return Err(io::Error::other("typecheck cancelled")); }
        fs::rename(&temporary, path)
    });
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result
}

fn importers(root: &Path, wanted: &[String], cache: &Path, policy: &Value, cancelled: &dyn Fn() -> bool) -> Result<Vec<String>, Refusal> {
    let wanted = wanted.iter().map(|name| key(name)).collect::<HashSet<_>>();
    let index_path = cache.join("imports.json");
    let maximum_index = policy["limits"]["maximumIndexBytes"].as_u64().unwrap() as usize;
    let maximum_source = policy["limits"]["maximumSourceBytes"].as_u64().unwrap() as usize;
    let mut index = read_index(&index_path, maximum_index, cancelled);
    let mut changed = false;
    let mut next = BTreeMap::new();
    let mut found = Vec::new();
    for scan in strings(&policy["scanRoots"]) {
        let scan = root.join(scan);
        if !scan.exists() { continue; }
        let actual = fs::canonicalize(&scan).map_err(|_| read_failure(&scan))?;
        actual.strip_prefix(root).map_err(|_| read_failure(&actual))?;
        walk(&actual, policy, cancelled, &mut |path| {
            let name = slash(path.strip_prefix(root).map_err(|_| read_failure(&path))?);
            if !checked(&name, policy) || next.contains_key(&name) { return Ok(()); }
            let facts = fs::metadata(&path).map_err(|_| read_failure(&path))?;
            let elapsed = facts.modified().map_err(|_| read_failure(&path))?.duration_since(UNIX_EPOCH);
            let millis = match elapsed {
                Ok(elapsed) => elapsed.as_secs() as f64 * 1000. + f64::from(elapsed.subsec_nanos()) / 1e6,
                Err(error) => -(error.duration().as_secs_f64() * 1000.),
            };
            let bytes = facts.len();
            let known = index.remove(&name);
            let row = if let Some(known) = known.filter(|known| known.bytes == bytes && known.millis == millis) {
                known
            } else {
                changed = true;
                let content = read_bounded(&path, maximum_source, cancelled)?;
                IndexRow { millis, bytes, keys: imports(&name, &String::from_utf8_lossy(&content), cancelled)? }
            };
            if !wanted.contains(key(&name)) && row.keys.iter().any(|key| wanted.contains(key.as_str())) {
                found.push(name.clone());
            }
            next.insert(name, json!([row.millis,row.bytes,row.keys]));
            Ok(())
        })?;
    }
    check(cancelled)?;
    if changed || !index.is_empty() {
        let _ = publish_index(&index_path, &next, maximum_index, cancelled);
    }
    Ok(sorted(found))
}

pub fn cache(root: &Path, current: &Path, policy: &Value, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let root = root.to_str()?;
    let root = if cfg!(windows) {
        root.strip_prefix("\\\\?\\UNC\\").map(|tail| format!("\\\\{tail}"))
            .unwrap_or_else(|| root.strip_prefix("\\\\?\\").unwrap_or(root).to_owned())
    } else { root.to_owned() };
    let digest = sha256_hex(root.as_bytes());
    if let Some(path) = env(policy["cache"]["variable"].as_str()?).filter(|path| !path.is_empty()) {
        return Some(current.join(path).join(&digest[..12]));
    }
    let home = || std::env::home_dir();
    let parent = if cfg!(target_os = "macos") { home()?.join("Library").join("Caches") }
        else if cfg!(windows) { env("LOCALAPPDATA").map(PathBuf::from).or_else(|| Some(home()?.join("AppData").join("Local")))? }
        else { env("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| Some(home()?.join(".cache")))? };
    Some(parent.join("semio").join(policy["cache"]["directory"].as_str()?).join(&digest[..12]))
}

#[derive(Debug)]
pub struct Plan {
    pub touched: Vec<String>,
    pub importers: Vec<String>,
    pub truncated: bool,
    pub found: usize,
    pub project: String,
    pub files: Vec<String>,
}

pub fn project_of<'a>(file: &str, policy: &'a Value) -> &'a Value {
    policy["projects"].as_array().into_iter().flatten()
        .find(|project| strings(&project["roots"]).any(|root| file == root || file.strip_prefix(root).is_some_and(|tail| tail.starts_with('/'))))
        .unwrap_or(&policy["fallback"])
}

pub fn plan(
    root: &Path, directory: &Path, options: &Options<'_>, live: Option<&Path>, cache: &Path, policy: &Value,
    cancelled: &dyn Fn() -> bool,
) -> Result<Plan, Refusal> {
    let touched = touched(root, directory, &options.paths, live, policy, cancelled)?;
    plan_touched(root, touched.files, options.no_importers, cache, policy, cancelled)
}

pub fn plan_touched(
    root: &Path, touched: Vec<String>, no_importers: bool, cache: &Path, policy: &Value,
    cancelled: &dyn Fn() -> bool,
) -> Result<Plan, Refusal> {
    let mut imports = if touched.is_empty() || no_importers { Vec::new() }
        else { importers(root, &touched, cache, policy, cancelled)? };
    let found = imports.len();
    let truncated = found as u64 > policy["limits"]["maximumImporters"].as_u64().unwrap_or(0);
    if truncated { imports.clear(); }
    let files = sorted(touched.iter().chain(&imports).cloned().collect());
    let mut seen = HashSet::new();
    let mut projects = files.iter().map(|file| project_of(file, policy)["id"].as_str().unwrap_or("none")).filter(|project| seen.insert(*project))
        .collect::<Vec<_>>().join(",");
    if projects.is_empty() { projects.push_str("none"); }
    check(cancelled)?;
    Ok(Plan { touched, importers: imports, truncated, found, project: projects, files })
}

impl Plan {
    pub fn json(&self) -> String {
        let pretty = |files: &[String]| serde_json::to_string_pretty(files).unwrap().replace('\n', "\n  ");
        format!("{{\n  \"version\": 1,\n  \"touched\": {},\n  \"importers\": {},\n  \"truncated\": {},\n  \"project\": {},\n  \"files\": {}\n}}",
            pretty(&self.touched), pretty(&self.importers), self.truncated, serde_json::to_string(&self.project).unwrap(), pretty(&self.files))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn scratch() -> PathBuf {
        let path = std::env::temp_dir().join(format!("semio-typecheck-{}-{}", std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn native_plan_matches_neutral_typescript_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/native-plan.json")).unwrap();
        let mut policy: Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
        policy["projects"] = json!([{"id":"mini","roots":["lib"],"tsconfig":"tsconfig.json"}]);
        policy["scanRoots"] = json!(["lib"]);
        let root = scratch().canonicalize().unwrap();
        for (file, content) in fixture["files"].as_object().unwrap() {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content.as_str().unwrap()).unwrap();
        }
        let cache = root.join("cache");
        for row in fixture["cases"].as_array().unwrap() {
            let args = strings(&row["args"]).map(str::to_owned).collect::<Vec<_>>();
            let options = options(&args, 256).unwrap();
            policy["limits"]["maximumImporters"] = row["maximumImporters"].clone();
            let output = plan(&root, &root, &options, None, &cache, &policy, &|| false).unwrap();
            assert_eq!(serde_json::from_str::<Value>(&output.json()).unwrap(), row["expected"]);
        }
        let target = vec!["lib/leaf.ts".into()];
        fs::write(root.join("lib/first.ts"), "export const removed = true;").unwrap();
        assert_eq!(importers(&root, &target, &cache, &policy, &|| false).unwrap(), ["lib/require.ts", "lib/second.ts"]);
        let checkpoints = Cell::new(0);
        let stopped = || { checkpoints.set(checkpoints.get() + 1); checkpoints.get() >= 4 };
        assert_eq!(importers(&root, &target, &cache, &policy, &stopped).unwrap_err().key, "cancelled");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn extensionless_import_keys_match_the_authored_typescript_parser() {
        let corpus: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for row in corpus["imports"].as_array().unwrap() {
            let output = imports(row["file"].as_str().unwrap(), row["text"].as_str().unwrap(), &|| false).unwrap();
            assert_eq!(json!(output), row["keys"]);
        }
    }
}

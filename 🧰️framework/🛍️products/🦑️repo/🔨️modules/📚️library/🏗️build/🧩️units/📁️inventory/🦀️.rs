//! 📁️ Physical source names for the authored compilation-unit languages.

use semio_framework_repo_workspace::{Pattern, PatternSet};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::collections::{hash_map::Entry, HashMap};
use std::ffi::OsString;
use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::time::Duration;
use semio_framework_process_stdio::{read_stdin_prefix, WorkerOutput};
use std::path::Path;
use std::sync::LazyLock;

const CONTRACT: &str = include_str!("🔣️.json");
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(CONTRACT).unwrap());
static PORT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(CONTRACT).unwrap()["definitions"]["Worker"]["const"].clone());
static SELECTORS: LazyLock<Value> = LazyLock::new(|| parse(include_str!("../🔣️.json"))["sources"].clone());
static LOCAL: LazyLock<Value> = LazyLock::new(|| parse(include_str!("../../../../🤝️shared-worktree/🚧️boundary/🧬️schema/🔣️.json"))["definitions"]["LocalOnlyPolicy"]["const"].clone());
static LOCAL_NAMES: LazyLock<Vec<String>> = LazyLock::new(|| strings(&LOCAL["names"]).map(|name| name.replace('\u{fe0f}', "")).collect());
static FOLD: LazyLock<HashMap<char, String>> = LazyLock::new(|| {
    parse(include_str!("../../../../../../../🔨️modules/📁️filesystem/📂️paths/🔤️fold/🔣️.json"))["map"].as_array().unwrap().iter().map(|row| {
        (char::from_u32(row[0].as_u64().unwrap() as u32).unwrap(), row[1].as_str().unwrap().to_owned())
    }).collect()
});

fn parse(text: &str) -> Value { serde_json::from_str(text).expect("unit source inventory policy") }

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().unwrap().iter().map(|value| value.as_str().unwrap())
}

fn selected(selector: &Value, name: &str) -> bool {
    strings(&selector["names"]).any(|wanted| wanted == name)
        || strings(&selector["suffixes"]).any(|ending| name.ends_with(ending))
        || {
            let mut endings = strings(&selector["foldedSuffixes"]).peekable();
            endings.peek().is_some() && {
                let name = name.to_lowercase();
                endings.any(|ending| name.ends_with(ending))
            }
        }
}

fn local(relative: &str, name: &str) -> bool {
    let plain = name.contains('\u{fe0f}').then(|| name.replace('\u{fe0f}', ""));
    LOCAL_NAMES.iter().any(|entry| entry == plain.as_deref().unwrap_or(name))
        || strings(&LOCAL["rooted"]).any(|entry| relative == entry || relative.strip_prefix(entry).is_some_and(|tail| tail.starts_with('/')))
}

fn fold(name: &str) -> String {
    if name.is_ascii() { return name.to_ascii_lowercase(); }
    let mut result = String::new();
    for letter in name.chars() {
        if let Some(part) = FOLD.get(&letter) { result.push_str(part); }
        else { result.push(letter.to_ascii_lowercase()); }
    }
    result
}

fn physical(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 { return false; }
    }
    !metadata.is_symlink()
}

fn cancelled(check: &dyn Fn() -> bool) -> io::Result<()> {
    if check() { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

fn unsupported() -> io::Error { io::ErrorKind::Unsupported.into() }

#[derive(Default)]
struct Ignore { files: PatternSet, directories: PatternSet }

impl Ignore {
    fn read(root: &Path) -> io::Result<Self> {
        let mut rules = Self::default();
        let path = root.join(".gitignore");
        let metadata = match path.symlink_metadata() {
            Ok(value) => value,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(rules),
            Err(error) => return Err(error),
        };
        if !metadata.is_file() || !physical(&metadata) { return Err(unsupported()); }
        let mut text = String::new();
        File::open(path)?.take(1024 * 1024 + 1).read_to_string(&mut text)?;
        if text.len() > 1024 * 1024 { return Err(unsupported()); }
        for raw in text.lines() {
            let raw = raw.strip_suffix('\r').unwrap_or(raw);
            let mut line = raw.trim_end_matches(' ');
            if line.len() != raw.len() && line.bytes().rev().take_while(|&byte| byte == b'\\').count() % 2 == 1 {
                line = &raw[..line.len() + 1];
            }
            if line.is_empty() || line.starts_with('#') { continue; }
            let omit = !line.starts_with('!');
            if !omit { line = &line[1..]; }
            let dir = line.ends_with('/');
            line = line.strip_suffix('/').unwrap_or(line);
            let anchored = line.contains('/');
            line = line.strip_prefix('/').unwrap_or(line);
            if line.is_empty() { continue; }
            let owned;
            if !anchored {
                owned = format!("**/{line}");
                line = &owned;
            }
            let pattern = Pattern::compile_replica_ignore(line).ok_or_else(unsupported)?;
            if !dir { rules.files.push(pattern.clone(), omit); }
            rules.directories.push(pattern, omit);
        }
        Ok(rules)
    }

    fn excludes(&self, relative: &str, directory: bool) -> bool {
        if directory { self.directories.matches_normalized(relative) }
        else { self.files.matches_normalized(relative) }
    }
}

fn inspect(root: &Path, selector: &Value, check: &dyn Fn() -> bool, maximum: usize) -> io::Result<Vec<String>> {
    cancelled(check)?;
    let rules = Ignore::read(root)?;
    let mut found = Vec::new();
    let mut stack = vec![String::new()];
    let mut bytes = 0usize;
    while let Some(directory) = stack.pop() {
        cancelled(check)?;
        let absolute = root.join(&directory);
        let metadata = match absolute.symlink_metadata() {
            Ok(metadata) => metadata,
            Err(error) if !directory.is_empty() && error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if !metadata.is_dir() || !physical(&metadata) || absolute.canonicalize()? != absolute {
            if directory.is_empty() { return Err(unsupported()); }
            continue;
        }
        if !directory.is_empty() && absolute.join(".git").symlink_metadata().is_ok() { continue; }
        let mut names: HashMap<String, (String, bool)> = HashMap::new();
        for entry in fs::read_dir(absolute)? {
            cancelled(check)?;
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { return Err(unsupported()); };
            if name == ".git" { continue; }
            let relative = if directory.is_empty() { name.to_owned() } else { format!("{directory}/{name}") };
            if relative.len() > 256 && relative.encode_utf16().count() > 256 || local(&relative, name) { continue; }
            let kind = entry.file_type()?;
            #[cfg(windows)]
            let link = !physical(&entry.path().symlink_metadata()?);
            #[cfg(not(windows))]
            let link = kind.is_symlink();
            let is_directory = kind.is_dir() && !link;
            if !is_directory && !kind.is_file() && !link { continue; }
            match names.entry(fold(name)) {
                Entry::Vacant(slot) => { slot.insert((name.to_owned(), is_directory)); }
                Entry::Occupied(mut slot) => {
                    if rules.excludes(&relative, is_directory) { continue; }
                    let (prior, prior_dir) = slot.get();
                    let previous = if directory.is_empty() { prior.to_owned() } else { format!("{directory}/{prior}") };
                    if !rules.excludes(&previous, *prior_dir) { return Err(unsupported()); }
                    slot.insert((name.to_owned(), is_directory));
                }
            }
            if link || !(is_directory || selected(selector, name)) || rules.excludes(&relative, is_directory) { continue; }
            if is_directory { stack.push(relative); }
            else {
                bytes += relative.len() + 8;
                if bytes > maximum { return Err(unsupported()); }
                found.push(relative);
            }
        }
    }
    found.sort_unstable();
    cancelled(check)?;
    Ok(found)
}

/// 📂️ Enumerates the authored physical scope for a native owner without opening a Git index.
pub fn inventory_names(root:&Path,language:&str,check:&dyn Fn()->bool)->io::Result<Vec<String>>{
    let selector=SELECTORS.get(language).ok_or_else(unsupported)?;
    let maximum=PORT["maximumBytes"].as_u64().unwrap() as usize;
    inspect(root,selector,check,maximum)
}

/// 📤️ Serves a bounded names-only inventory rooted at the owned child process directory.
pub fn try_run(arguments: &[OsString], check: &dyn Fn() -> bool) -> Option<i32> {
    if arguments.len() != 1 || arguments[0] != PORT["argument"].as_str().unwrap() { return None; }
    let unavailable = PORT["unavailable"].as_i64().unwrap() as i32;
    let limit = PORT["maximumRequestBytes"].as_u64().unwrap();
    let deadline = Duration::from_millis(PORT["maximumInputMilliseconds"].as_u64().unwrap());
    let bytes = match read_stdin_prefix(limit + 1, deadline, check) {
        Err(_) if check() => return Some(130),
        Err(error) if error.kind() == io::ErrorKind::TimedOut => return Some(unavailable),
        Ok(bytes) if bytes.len() as u64 <= limit => bytes,
        _ => return Some(2),
    };
    if check() { return Some(130); }
    let Ok(payload) = std::str::from_utf8(&bytes) else { return Some(2); };
    if VALIDATOR.validate_json(payload).is_err() { return Some(2); }
    let request = parse(payload);
    let language = request["language"].as_str().unwrap();
    let maximum = PORT["maximumBytes"].as_u64().unwrap() as usize;
    let files = std::env::current_dir().and_then(|current| current.canonicalize()).and_then(|root| inventory_names(&root,language,check));
    Some(match files {
        Ok(files) => {
            let response = json!({"version":1,"files":files});
            let mut encoded = serde_json::to_vec(&response).unwrap();
            if check() { return Some(130); }
            if encoded.len() >= maximum { return Some(unavailable); }
            encoded.push(b'\n');
            match WorkerOutput::stdout(check).and_then(|output| output.send(encoded)) {
                Ok(()) => 0,
                Err(_) if check() => 130,
                Err(_) => unavailable,
            }
        }
        Err(_) if check() => 130,
        Err(_) => unavailable,
    })
}


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

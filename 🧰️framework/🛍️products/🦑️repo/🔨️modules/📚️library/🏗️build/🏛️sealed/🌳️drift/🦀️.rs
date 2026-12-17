//! 🌳️ Observes the current physical tree against admitted sealed receipts.

use semio_framework_hash::{sha256_hex, Sha256};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc, LazyLock};

#[path = "🔒️active/🦀️.rs"]
mod active;

#[cfg(unix)]
#[path = "../../../../../../../🔨️modules/📁️filesystem/🛡️durability/📂️open/🦀️.rs"]
mod physical;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("sealed schema"));
static LIMITS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("sealed policy"));

fn limit(key: &str) -> usize {
    SCHEMA["definitions"]["NativeDriftPolicy"]["const"][key].as_u64().expect("drift bound") as usize
}


#[derive(Clone, Copy)]
pub(super) struct BatchBounds {
    pub trees: usize,
    pub rows: usize,
    pub bytes: usize,
}

pub(super) fn batch_bounds() -> BatchBounds {
    let trees = SCHEMA["definitions"]["NativeDriftRequest"]["properties"]["trees"]["maxItems"]
        .as_u64().expect("drift array bound") as usize;
    BatchBounds { trees, rows: limit("maximumRows"), bytes: limit("maximumRequestBytes") }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "sealed drift request")
}

fn array(value: &Value) -> io::Result<&[Value]> {
    value.as_array().map(Vec::as_slice).ok_or_else(invalid)
}

fn word(value: &Value) -> io::Result<&str> {
    value.as_str().ok_or_else(invalid)
}

fn tuple<const N: usize>(value: &Value) -> io::Result<[&str; N]> {
    let values = array(value)?;
    if values.len() != N { return Err(invalid()); }
    let mut result = [""; N];
    for (slot, value) in result.iter_mut().zip(values) {
        *slot = word(value)?;
    }
    Ok(result)
}

fn digest_word(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn decimal(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

static MAXIMUM_PATH: LazyLock<usize> = LazyLock::new(|| LIMITS["maximumPathCharacters"].as_u64().expect("sealed path bound") as usize);

fn safe(path: &str) -> bool {
    (path.len() <= *MAXIMUM_PATH || path.chars().map(char::len_utf16).sum::<usize>() <= *MAXIMUM_PATH)
        && !path.bytes().any(|byte| matches!(byte, b'\\' | b':' | 0))
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

#[derive(Eq, Hash, PartialEq)]
enum Fact {
    File { digest: String, stamp: String },
    Directory { device: String, inode: String },
    Listing(String),
    Absent,
    Manager,
}

fn checks(tree: &Value, stamped_files: &[&str]) -> io::Result<Vec<(String, Fact)>> {
    if tree.as_object().is_none_or(|object| object.len() != 4) { return Err(invalid()); }
    let files = array(&tree["files"])?;
    let directories = array(&tree["directories"])?;
    let listings = array(&tree["listings"])?;
    let absent = array(&tree["absent"])?;
    let mut found = Vec::new();
    let mut add = |path: &str, fact| {
        if !safe(path) && !(path.is_empty() && matches!(fact, Fact::Directory {..})) {
            return Err(invalid());
        }
        found.push((path.into(), fact));
        Ok(())
    };
    for &name in stamped_files {
        if !files.iter().any(|file| file[0].as_str() == Some(name)) && !absent.iter().any(|value| value.as_str() == Some(name)) {
            add(name, Fact::Manager)?;
        }
    }
    for file in files {
        let [path, digest, stamp] = tuple(file)?;
        if !digest_word(digest) || stamp.is_empty() || stamp.len() > 200 { return Err(invalid()); }
        add(path, Fact::File { digest: digest.into(), stamp: stamp.into() })?;
    }
    for directory in directories {
        let [path, device, inode] = tuple(directory)?;
        if !decimal(device) || !decimal(inode) { return Err(invalid()); }
        add(path, Fact::Directory { device: device.into(), inode: inode.into() })?;
    }
    for listing in listings {
        let [path, digest] = tuple(listing)?;
        if !digest_word(digest) { return Err(invalid()); }
        add(path, Fact::Listing(digest.into()))?;
    }
    for path in absent {
        add(word(path)?, Fact::Absent)?;
    }
    Ok(found)
}

fn cancelled(stop: Option<&AtomicBool>) -> bool { stop.is_some_and(|flag| flag.load(Ordering::Acquire)) }

fn listing_digest(path: &Path, stop: Option<&AtomicBool>) -> Option<String> {
    if cancelled(stop) { return None; }
    let mut children = Vec::new();
    for entry in fs::read_dir(path).ok()? {
        if cancelled(stop) || children.len() >= limit("maximumListingEntries") { return None; }
        let entry = entry.ok()?;
        let kind = entry.file_type().ok()?;
        let kind = if kind.is_file() { "f" } else if kind.is_dir() { "d" } else { return None };
        children.push((entry.file_name().to_string_lossy().into_owned(), kind));
    }
    children.sort_unstable_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    Some(sha256_hex(&serde_json::to_vec(&children).ok()?))
}

fn read_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(physical::physical_flags(false, true));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "sealed regular file")); }
    Ok(file)
}

fn file_digest(path: &Path, size: u64, stop: Option<&AtomicBool>) -> Option<String> {
    if cancelled(stop) || size > LIMITS["maximumBytes"].as_u64()? { return None; }
    let mut file = read_file(path).ok()?.take(size.saturating_add(1));
    let mut hash = Sha256::new();
    let mut bytes = [0; 64 * 1024];
    let mut count = 0;
    loop {
        if cancelled(stop) { return None; }
        let read = file.read(&mut bytes).ok()?;
        if read == 0 { break; }
        hash.update(&bytes[..read]);
        count += read as u64;
    }
    (count == size).then(|| hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

struct Stamp {
    dev: u64,
    ino: u64,
    size: u64,
    links: u64,
    modified: i128,
    changed: i128,
}

impl Stamp {
    fn encoded(&self) -> String {
        format!("{}:{}:{}:{}:{}:{}", self.dev, self.ino, self.size, self.links, self.modified, self.changed)
    }
}

#[cfg(unix)]
fn stamp(_path: &Path, data: &Metadata) -> Option<Stamp> {
    use std::os::unix::fs::MetadataExt;
    let nanos = |seconds: i64, ns: i64| i128::from(seconds) * 1_000_000_000 + i128::from(ns);
    Some(Stamp {
        dev: data.dev(), ino: data.ino(), size: data.size(), links: data.nlink(),
        modified: nanos(data.mtime(), data.mtime_nsec()), changed: nanos(data.ctime(), data.ctime_nsec()),
    })
}

#[cfg(windows)]
#[path = "🪟️stamp/🦀️.rs"]
mod windows;
#[cfg(windows)]
use windows::stamp;

fn changed(root: &Path, path: &str, fact: &Fact, stop: Option<&AtomicBool>) -> bool {
    let path = root.join(path);
    match fact {
        Fact::File { digest, stamp: known } => {
            let Ok(data) = fs::symlink_metadata(&path) else { return true };
            data.file_type().is_symlink() || !data.is_file()
                || (!stamp(&path, &data).is_some_and(|seen| seen.encoded() == *known)
                    && file_digest(&path, data.len(), stop).as_ref() != Some(digest))
        }
        Fact::Directory { device, inode } => {
            let Ok(data) = fs::symlink_metadata(&path) else { return true };
            !data.is_dir() || !stamp(&path, &data).is_some_and(|seen| seen.dev.to_string() == *device && seen.ino.to_string() == *inode)
        }
        Fact::Listing(digest) => listing_digest(&path, stop).as_ref() != Some(digest),
        Fact::Absent => fs::symlink_metadata(&path).is_ok(),
        Fact::Manager => true,
    }
}

fn send_drift(send: &mpsc::Sender<Value>, index: usize, changed: &mut Vec<(usize, String)>) -> bool {
    changed.sort_unstable_by_key(|row| row.0);
    send.send(json!({"type":"drift","index":index,"changed":changed.iter().map(|row| &row.1).collect::<Vec<_>>()})).is_ok()
}

pub fn collect(root: PathBuf, input: impl Read, send: mpsc::Sender<Value>, stop: Option<Arc<AtomicBool>>) -> io::Result<()> {
    if !root.is_absolute() { return Err(invalid()); }
    let bounds = batch_bounds();
    let maximum = bounds.bytes;
    let check = || if cancelled(stop.as_deref()) { Err(io::Error::from(io::ErrorKind::Interrupted)) } else { Ok(()) };
    check()?;
    let active = active::ActiveWalk::acquire(root)?;
    let mut bytes = Vec::new();
    input.take(maximum as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > maximum { return Err(invalid()); }
    let request: Value = serde_json::from_slice(&bytes)?;
    if request.as_object().is_none_or(|object| object.len() != 2) { return Err(invalid()); }
    let trees = array(&request["trees"])?;
    let stamped = array(&request["stampedFiles"])?;
    let maximum_items = |property| SCHEMA["definitions"]["NativeDriftRequest"]["properties"][property]["maxItems"]
        .as_u64().expect("drift array bound") as usize;
    if trees.len() > bounds.trees || stamped.len() > maximum_items("stampedFiles") { return Err(invalid()); }
    let stamped = stamped.iter().map(word).collect::<io::Result<Vec<_>>>()?;
    if stamped.iter().any(|name| !safe(name)) { return Err(invalid()); }
    let mut pending = Vec::new();
    let mut by_fact: HashMap<_, Vec<_>> = HashMap::new();
    let mut total = 0;
    for (index, tree) in trees.iter().enumerate() {
        check()?;
        let group = checks(tree, &stamped)?;
        pending.push((group.len(), Vec::new()));
        total += group.len();
        if total > bounds.rows { return Err(invalid()); }
        for (order, fact) in group.into_iter().enumerate() {
            by_fact.entry(fact).or_default().push((index, order));
        }
    }
    for (index, (count, paths)) in pending.iter_mut().enumerate() {
        check()?;
        if *count == 0 && !send_drift(&send, index, paths) { return Ok(()); }
    }
    let mut work: Vec<_> = by_fact.into_iter().collect();
    work.sort_unstable_by_key(|(_, indices)| indices[0]);
    check()?;
    let worker_stop = stop.clone();
    for (indices, path) in super::read_parallel(work, limit("parallelism"), move |((path, fact), indices)| {
        let stop = worker_stop.as_deref();
        let path = (!cancelled(stop) && changed(active.root(), path, fact, stop)).then(|| if path.is_empty() { ".".into() } else { path.clone() });
        (indices.clone(), path)
    }) {
        check()?;
        for (index, order) in indices {
            let (remaining, paths) = &mut pending[index];
            if let Some(path) = &path { paths.push((order, path.clone())); }
            *remaining -= 1;
            if *remaining == 0 && !send_drift(&send, index, paths) { return Ok(()); }
        }
    }
    check()?;
    let _ = send.send(json!({"type":"complete","complete":true}));
    Ok(())
}

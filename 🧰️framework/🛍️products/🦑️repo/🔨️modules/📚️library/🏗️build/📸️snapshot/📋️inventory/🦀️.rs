#![cfg_attr(windows, feature(windows_by_handle))]

//! 📋️ Streams exact source observations for a retained snapshot capture.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs::{self, DirEntry, Metadata};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::{Duration, Instant};

/// 🪟️ Copies private source lanes through native platform operations.
#[path = "../🪟️copy/🦀️.rs"]
pub mod directory_clone;

/// 📑️ Publishes stable regular snapshot leaves in bounded batches.
#[cfg(any(unix,windows))]
#[path = "../🪟️copy/batch.rs"]
pub mod batch_copy;

#[path = "../📜️manifest/🦀️.rs"]
mod manifest;

mod materialized;

fn snapshot_request_bytes(maximum: u64, milliseconds: u64, stop: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    let bytes = semio_framework_process_stdio::read_stdin_prefix(maximum + 1, Duration::from_millis(milliseconds), stop)
        .map_err(|error| if stop() { 130 } else if error.kind() == io::ErrorKind::TimedOut { 75 } else { 1 })?;
    if bytes.len() as u64 > maximum { return Err(75); }
    Ok(bytes)
}


/// 🔬️ Observes the digests of selected physical source paths.
#[path = "../../📥️source/🔬️observation/🦀️.rs"]
pub mod source_digests;

#[cfg(target_os = "macos")]
#[path = "🍎️macos/🦀️.rs"]
mod macos;

type Identity = (u64, i128, u64, bool);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Directory, File, Other }

struct Entry<'a> {
    name: &'a str,
    kind: Kind,
    source: Option<&'a DirEntry>,
    fast: Option<Identity>,
}

struct DirectoryReader {
    bulk_directories: u64,
    #[cfg(target_os = "macos")]
    buffer: Vec<u8>,
}

impl DirectoryReader {
    fn new() -> Self {
        Self {
            bulk_directories: 0,
            #[cfg(target_os = "macos")]
            buffer: vec![0; 65536],
        }
    }

    fn visit(&mut self, directory: &Path, mut emit: impl FnMut(Entry<'_>) -> Result<(), i32>) -> Result<(), i32> {
        #[cfg(target_os = "macos")]
        if macos::visit(directory, &mut self.buffer, &mut emit)? { self.bulk_directories += 1; return Ok(()); }
        for source in fs::read_dir(directory).into_iter().flatten().flatten() {
            let Ok(file_type) = source.file_type() else { continue; };
            let name = source.file_name();
            let Some(name) = name.to_str() else { continue; };
            let kind = if file_type.is_dir() { Kind::Directory } else if file_type.is_file() { Kind::File } else { Kind::Other };
            emit(Entry { name, kind, source: Some(&source), fast: None })?;
        }
        Ok(())
    }
}


static SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).unwrap());
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema = CONTRACT.clone();
    schema["$ref"] = "#/definitions/Request".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("source snapshot inventory schema")
});
static REPLICA_STAGE: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema = CONTRACT.clone();
    schema["$ref"] = "#/definitions/ReplicaStagingName".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("replica staging name schema")
});
static DELTA_REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema = CONTRACT.clone();
    schema["$ref"] = "#/definitions/DeltaRequest".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("source snapshot delta schema")
});
static ROSTER: LazyLock<Value> = LazyLock::new(|| {
    let document: Value = serde_json::from_str(include_str!("../../🕸️graph/🧭️roster/🧬️schema/🔣️.json")).unwrap();
    document["$defs"]["NeverInput"]["const"].clone()
});
fn protocol() -> &'static Value { &CONTRACT["definitions"]["Protocol"]["const"] }

/// 🔑️ Binds the inventory process to the exact native repository binary.
pub fn configure(command: &mut Command, executable: &Path) {
    command.env(protocol()["environment"].as_str().unwrap(), executable);
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str)
}

struct Rules<'a> {
    exclusions: HashSet<&'a str>,
    heavy: HashSet<&'a str>,
}

impl Rules<'_> {
    fn excluded(&self, name: &str, directory: bool) -> bool {
        self.exclusions.contains(name) || if directory {
            strings(&ROSTER["directoryNames"]).any(|entry| name == entry)
                || strings(&ROSTER["directoryPrefixes"]).any(|entry| name.starts_with(entry))
        } else {
            strings(&ROSTER["fileInfixes"]).any(|entry| name.contains(entry))
                || (name.starts_with('.') && name.contains(".set-") && name.as_bytes().last().is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-') && serde_json::to_string(name).is_ok_and(|value| REPLICA_STAGE.validate_json(&value).is_ok()))
        }
    }
}

fn inside(relative: &str) -> bool {
    !relative.is_empty() && relative.split('/').all(|segment| {
        !matches!(segment, "" | "." | "..") && !segment.contains(['\\', ':', '\0'])
    })
}

struct Baseline<'a> {
    entries: HashMap<Cow<'a, str>, (Cow<'a, str>, AtomicBool)>,
    visited: AtomicUsize,
    maximum: usize,
}

impl<'a> Baseline<'a> {
    fn read(bytes: &'a [u8], adjustments: Option<&'a Value>) -> Result<Self, i32> {
        let mut entries = HashMap::new();
        let maximum = protocol()["maximumRows"].as_u64().unwrap() as usize;
        for (path, identity) in manifest::fingerprints(bytes).map_err(|_| 65)? {
            if entries.len() >= maximum { return Err(75); }
            if entries.insert(path, (identity, AtomicBool::new(false))).is_some() { return Err(65); }
        }
        if let Some(changes) = adjustments.and_then(Value::as_array) {
            let mut seen = HashSet::with_capacity(changes.len());
            for change in changes {
                let path = change[0].as_str().ok_or(2)?;
                if path.contains('\0') || path.split('/').any(|part| matches!(part, "" | "." | "..")) || !seen.insert(path) {
                    return Err(2);
                }
                if let Some(identity) = change[1].as_str() {
                    entries.insert(Cow::Borrowed(path), (Cow::Borrowed(identity), AtomicBool::new(false)));
                } else {
                    entries.remove(path);
                }
            }
            if entries.len() > maximum { return Err(75); }
        }
        Ok(Self { entries, visited: AtomicUsize::new(0), maximum })
    }

    fn unchanged(&self, path: &str, fingerprint: String) -> Result<bool, i32> {
        if self.visited.fetch_add(1, Ordering::Relaxed) >= self.maximum { return Err(75); }
        let Some((old, seen)) = self.entries.get(path) else { return Ok(false); };
        seen.store(true, Ordering::Relaxed);
        Ok(old == &fingerprint)
    }
}

struct Stream<'a, W> {
    baseline: Option<&'a Baseline<'a>>,
    output: W,
    bytes: u64,
    count: u64,
    deadline: Instant,
}

impl<W: Write> Stream<'_, W> {
    fn check(&self, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), i32> {
        if cancelled() { return Err(130); }
        if Instant::now() >= self.deadline { return Err(75); }
        Ok(())
    }

    fn emit(&mut self, root: &Path, entry: &Entry<'_>, path: &str) -> Result<(), i32> {
        let ((size, modified, inode, executable), link) = match entry.fast {
            Some(observation) => (observation, None),
            None => {
                let physical = root.join(path);
                let stat = match entry.source.map_or_else(|| fs::symlink_metadata(&physical), DirEntry::metadata) {
                    Ok(stat) => stat,
                    Err(_) => return Ok(()),
                };
                let link = if stat.file_type().is_symlink() {
                    match fs::read_link(&physical) {
                        Ok(target) => Some(target.to_string_lossy().into_owned()),
                        Err(_) => return Ok(()),
                    }
                } else { None };
                let Some(observation) = identity(&physical, &stat) else { return Err(75); };
                (observation, link)
            }
        };
        if let Some(baseline) = self.baseline {
            let mode = if executable { 'x' } else { '-' };
            if baseline.unchanged(path, format!("{size}:{modified}:{inode}:{mode}:{}", link.as_deref().unwrap_or("")))? { return Ok(()); }
        }
        let row = (path, size.to_string(), modified.to_string(), inode.to_string(), executable, link);
        self.record(&row)
    }

    fn record(&mut self, row: &impl serde::Serialize) -> Result<(), i32> {
        let mut bytes = serde_json::to_vec(row).map_err(|_| 2)?;
        bytes.push(b'\n');
        if bytes.len() as u64 > protocol()["maximumRecordBytes"].as_u64().unwrap() { return Err(75); }
        self.commit(&bytes, 1)
    }

    fn commit(&mut self, bytes: &[u8], rows: u64) -> Result<(), i32> {
        self.bytes += bytes.len() as u64;
        self.count += rows;
        if self.bytes > protocol()["maximumStreamBytes"].as_u64().unwrap() || self.count > protocol()["maximumRows"].as_u64().unwrap() {
            return Err(75);
        }
        self.output.write_all(bytes).map_err(|_| 1)
    }
}

#[cfg(unix)]
fn identity(_: &Path, metadata: &Metadata) -> Option<Identity> {
    use std::os::unix::fs::MetadataExt;
    Some((metadata.len(), i128::from(metadata.mtime()) * 1_000_000_000 + i128::from(metadata.mtime_nsec()), metadata.ino(), metadata.is_file() && metadata.mode() & 0o111 != 0))
}

#[cfg(windows)]
fn identity(path: &Path, _: &Metadata) -> Option<Identity> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x00200000;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x02000000;
    let file = fs::OpenOptions::new().access_mode(0).read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS).open(path).ok()?;
    let metadata = file.metadata().ok()?;
    let modified = (i128::from(metadata.last_write_time()) - 116_444_736_000_000_000) * 100;
    Some((metadata.file_size(), modified, metadata.file_index()?, false))
}

fn visit_children(reader: &mut DirectoryReader, root: &Path, directory: &str,
    skip_heavy: bool, rules: &Rules<'_>, output: &mut Stream<'_, impl Write>, cancelled: &(dyn Fn() -> bool + Sync)
) -> Result<Vec<String>, i32> {
    output.check(cancelled)?;
    let mut directories = Vec::new();
    reader.visit(&root.join(directory), |entry| {
        output.check(cancelled)?;
        if skip_heavy && rules.heavy.contains(entry.name) || rules.excluded(entry.name, entry.kind == Kind::Directory) { return Ok(()); }
        let relative = format!("{directory}/{}", entry.name);
        if entry.kind == Kind::Directory { directories.push(relative); }
        else { output.emit(root, &entry, &relative)?; }
        Ok(())
    })?;
    Ok(directories)
}

fn walk(reader: &mut DirectoryReader, root: &Path, relative: String, rules: &Rules<'_>, output: &mut Stream<'_, impl Write>, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), i32> {
    let mut directories = vec![relative];
    while let Some(directory) = directories.pop() {
        directories.extend(visit_children(reader, root, &directory, false, rules, output, cancelled)?);
    }
    Ok(())
}

enum Packet { Rows(Vec<u8>), Finished(u64), Failed(i32) }

struct PacketSink<'a>(&'a SyncSender<Packet>);

impl Write for PacketSink<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.send(Packet::Rows(bytes.to_vec())).map_err(io::Error::other)?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

fn visit_jobs(reader: &mut DirectoryReader, root: &Path, jobs: Vec<String>, rules: &Rules<'_>,
    output: &mut Stream<'_, impl Write>, cancelled: &(dyn Fn() -> bool + Sync)
) -> Result<(), i32> {
    let maximum = protocol()["maximumWorkers"].as_u64().unwrap() as usize;
    let workers = std::thread::available_parallelism().map_or(1, usize::from).min(maximum).min(jobs.len());
    if workers < 2 {
        for job in jobs { walk(reader, root, job, rules, output, cancelled)?; }
        return Ok(());
    }
    let next = AtomicUsize::new(0);
    let deadline = output.deadline;
    let baseline = output.baseline;
    std::thread::scope(|scope| {
        let (sender, receiver) = sync_channel(workers);
        for _ in 0..workers {
            let sender = sender.clone();
            let next = &next;
            let jobs = &jobs;
            scope.spawn(move || {
                let mut reader = DirectoryReader::new();
                let mut rows = Stream { baseline, output: BufWriter::with_capacity(65_536, PacketSink(&sender)), bytes: 0, count: 0, deadline };
                let result = (|| {
                    while let Some(path) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                        walk(&mut reader, root, path.clone(), rules, &mut rows, cancelled)?;
                    }
                    rows.output.flush().map_err(|_| 1)
                })();
                let _ = sender.send(match result { Ok(()) => Packet::Finished(reader.bulk_directories), Err(code) => Packet::Failed(code) });
            });
        }
        drop(sender);
        for packet in receiver {
            output.check(cancelled)?;
            match packet {
                Packet::Rows(bytes) => output.commit(&bytes, bytes.iter().filter(|&&byte| byte == b'\n').count() as u64)?,
                Packet::Finished(directories) => reader.bulk_directories += directories,
                Packet::Failed(code) => return Err(code),
            }
        }
        Ok(())
    })
}

fn scan(source: &Value, mut output: Stream<'_, impl Write>, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), i32> {
    let root = PathBuf::from(source["root"].as_str().ok_or(2)?);
    let roots = &source["roots"];
    let rust_roots = &source["rustRoots"];
    let root_inputs = &source["rootInputs"];
    if !root.is_absolute() || !root.is_dir() || !strings(roots).chain(strings(rust_roots)).chain(strings(root_inputs)).all(inside) { return Err(2); }
    let rules = Rules {
        exclusions: strings(&source["excludedSegments"]).collect(),
        heavy: strings(&source["heavyMembers"]).collect(),
    };
    writeln!(output.output, "{}", protocol()[if output.baseline.is_some() { "deltaReady" } else { "ready" }].as_str().unwrap()).map_err(|_| 1)?;
    let mut reader = DirectoryReader::new();
    let mut branches = Vec::new();
    for (selected, heavy) in [(roots, false), (rust_roots, true)] {
        for directory in strings(selected) {
            branches.extend(visit_children(&mut reader, &root, directory, heavy, &rules, &mut output, cancelled)?);
        }
    }
    for path in strings(root_inputs) {
        output.check(cancelled)?;
        let parent = Path::new(path).parent().ok_or(2)?;
        if strings(roots).any(|root| parent.starts_with(root)) { continue; }
        match fs::symlink_metadata(root.join(parent)) {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => (),
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            _ => return Err(75),
        }
        let metadata = match fs::symlink_metadata(root.join(path)) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => return Err(75),
        };
        if !metadata.is_file() && !metadata.file_type().is_symlink() { return Err(75); }
        let name = Path::new(path).file_name().and_then(|value| value.to_str()).ok_or(2)?;
        output.emit(&root, &Entry { name, kind: if metadata.is_file() { Kind::File } else { Kind::Other }, source: None, fast: None }, path)?;
    }
    let mut jobs = Vec::new();
    for branch in branches {
        jobs.extend(visit_children(&mut reader, &root, &branch, false, &rules, &mut output, cancelled)?);
    }
    visit_jobs(&mut reader, &root, jobs, &rules, &mut output, cancelled)?;
    reader.visit(&root, |entry| {
        output.check(cancelled)?;
        if entry.kind == Kind::File { output.emit(&root, &entry, entry.name)?; }
        Ok(())
    })?;
    output.check(cancelled)?;
    if let Some(baseline) = output.baseline {
        for (path, (_, seen)) in &baseline.entries {
            if !seen.load(Ordering::Relaxed) {
                output.check(cancelled)?;
                output.record(&(path.as_ref(), Option::<()>::None))?;
            }
        }
    }
    writeln!(output.output, "{}", json!({"version":1,"rows":output.count,"bulkDirectories":reader.bulk_directories})).and_then(|_| output.output.flush()).map_err(|_| 1)
}

/// 🚪️ Runs the finite physical scanner without opening a snapshot lane or writing any checkout files.
pub fn try_run(args: &[OsString], cancelled: &(dyn Fn() -> bool + Sync)) -> Option<i32> {
    let [argument] = args else { return None; };
    if let Some(code) = materialized::try_run(argument, cancelled) { return Some(code); }
    let delta = argument == protocol()["deltaArgument"].as_str().unwrap();
    if !delta && argument != protocol()["argument"].as_str().unwrap() { return manifest::try_run(argument, cancelled); }
    let schema = if delta { &DELTA_REQUEST } else { &REQUEST };
    let input_bytes = match snapshot_request_bytes(protocol()["maximumRequestBytes"].as_u64().unwrap(), protocol()["maximumMilliseconds"].as_u64().unwrap(), cancelled) {
        Ok(bytes) => bytes, Err(75) => return Some(2), Err(code) => return Some(code),
    };
    let Ok(text) = std::str::from_utf8(&input_bytes) else { return Some(2); };
    if schema.validate_json(text).is_err() { return Some(2); }
    let Ok(input) = serde_json::from_str::<Value>(text) else { return Some(2); };
    let bytes = if delta {
        match manifest::physical_cut(input["cut"].as_str().unwrap()) {
            Ok(raw) => Some(raw), Err(75) => return Some(75), Err(_) => return Some(65)
        }
    } else { None };
    let baseline = match bytes.as_deref().map(|bytes| Baseline::read(bytes, input.get("adjustments"))).transpose() {
        Ok(value) => value, Err(code) => return Some(code),
    };
    let output = Stream {
        baseline: baseline.as_ref(),
        output: BufWriter::with_capacity(65_536, io::stdout().lock()), bytes: 0, count: 0,
        deadline: Instant::now() + Duration::from_millis(protocol()["maximumMilliseconds"].as_u64().unwrap()),
    };
    Some(scan(&input, output, cancelled).err().unwrap_or(0))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

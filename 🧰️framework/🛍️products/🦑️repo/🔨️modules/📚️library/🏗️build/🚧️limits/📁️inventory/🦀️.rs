//! 📁️ Deterministic physical inventory shared by the limits report's file and crate checks.

use semio_framework_rust_syntax as rust_syntax;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

#[path = "../🧭️module-paths/🦀️.rs"]
pub mod module_paths;
#[path = "../🧾️rust-source/🦀️.rs"]
pub mod rust_source;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use std::ffi::OsString;
use std::fs::{self, Metadata, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Component, Path};
use std::sync::LazyLock;

const CONTRACT: &str = include_str!("🔣️.json");
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(CONTRACT).unwrap());
static PORT: LazyLock<Value> = LazyLock::new(|| parse(CONTRACT)["definitions"]["Worker"]["const"].clone());
static POLICY: LazyLock<Value> = LazyLock::new(|| parse(include_str!("../🔣️.json")));
fn parse(text: &str) -> Value { serde_json::from_str(text).expect("limits inventory declaration") }
fn policy() -> &'static Value { &POLICY }
fn bound(name: &str) -> usize { PORT[name].as_u64().unwrap() as usize }
fn unsupported() -> io::Error { io::ErrorKind::Unsupported.into() }

#[derive(Clone)]
pub struct Input { pub path: String, pub directory: bool }

#[derive(Default)]
pub struct Inventory { pub files: Vec<String>, pub manifests: Vec<String>, pub inputs: Vec<Input>, pub truncated: bool }

fn names(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().unwrap().iter().map(|one| one.as_str().unwrap())
}

pub fn relative(value: &str) -> Option<String> {
    #[cfg(windows)]
    let path = value.replace('\\', "/");
    #[cfg(windows)]
    let value = path.as_str();
    if value.starts_with('/') || value.contains([':', '\\', '\0']) || value.encode_utf16().count() > 256 { return None; }
    let parts: Vec<_> = value.split('/').filter(|part| !matches!(*part, "" | ".")).collect();
    (!parts.contains(&"..")).then(|| parts.join("/"))
}

fn checkpoint(cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    if cancelled() { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

fn physical(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 { return false; }
    }
    !metadata.is_symlink()
}

#[cfg(windows)]
fn comparable(path:&Path)->String {
    let text=path.to_string_lossy();
    if let Some(server)=text.strip_prefix(r"\\?\UNC\"){return format!(r"\\{server}");}
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned()
}

fn is_canonical(path:&Path)->io::Result<bool>{
    let real=path.canonicalize()?;
    #[cfg(windows)]
    {Ok(comparable(path)==comparable(&real))}
    #[cfg(not(windows))]
    {Ok(path==real)}
}

fn admitted(root: &Path, path: &str) -> io::Result<Option<Metadata>> {
    let candidate = root.join(path);
    let facts = match candidate.symlink_metadata() {
        Ok(facts) => facts,
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => return Ok(None),
        Err(error) => return Err(error),
    };
    if !physical(&facts) || !facts.is_file() && !facts.is_dir() || !is_canonical(&candidate)? {
        return Ok(None);
    }
    Ok(Some(facts))
}

/// 📖️ Opens a bounded physical publication without following its final path component.
pub fn open_file(path:&Path,maximum:u64)->Option<fs::File> {
    let before=path.symlink_metadata().ok()?;
    if !physical(&before)||!before.is_file()||before.len()>maximum{return None;}
    let mut options=OpenOptions::new();
    options.read(true);
    #[cfg(unix)] {use std::os::unix::fs::OpenOptionsExt; options.custom_flags(if cfg!(target_os="macos"){0x104}else{0x20800});}
    #[cfg(windows)] {use std::os::windows::fs::OpenOptionsExt;options.custom_flags(0x0020_0000);}
    let file=options.open(path).ok()?;
    let facts=file.metadata().ok()?;
    (physical(&facts)&&facts.is_file()&&facts.len()<=maximum).then_some(file)
}

/// 🔒️ Reads an admitted source within the file size bound.
pub fn read_file(root:&Path,path:&str,maximum:u64)->Option<Vec<u8>> {
    if !admitted(root,path).ok()??.is_file(){return None;}
    let mut bytes=Vec::new();
    open_file(&root.join(path),maximum)?.take(maximum+1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64<=maximum).then_some(bytes)
}

/// 📁️ Checks directory custody without traversing links or escaping the checkout.
pub fn physical_directory(root:&Path,path:&str)->bool {
    relative(path).and_then(|path|admitted(root,&path).ok().flatten()).is_some_and(|metadata|metadata.is_dir())
}

fn compare(a: &Input, b: &Input) -> std::cmp::Ordering {
    a.path.encode_utf16().chain(a.directory.then_some(b'/' as u16))
        .cmp(b.path.encode_utf16().chain(b.directory.then_some(b'/' as u16)))
}

pub fn collect(root: &Path, paths: &[&str], maximum: usize, cancelled: &dyn Fn() -> bool) -> io::Result<Inventory> {
    collect_progress(root,paths,maximum,cancelled,&mut |_|{})
}

/// 🚶️ Reports each bounded interval of physical inventory traversal to its caller.
pub fn collect_progress(root:&Path,paths:&[&str],maximum:usize,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(usize))->io::Result<Inventory>{
    let exclusions: HashSet<_> = names(&POLICY["excludedSegments"]).collect();
    let extensions: Vec<_> = names(&POLICY["lines"]["extensions"]).collect();
    let manifest = POLICY["lock"]["manifest"].as_str().unwrap();
    let source = |path: &str| extensions.iter().any(|ending| path.ends_with(ending)) && !path.ends_with(".d.ts") && !path.ends_with(".d.mts");
    let is_manifest = |path: &str| path.rsplit('/').next() == Some(manifest);
    let mut result = Inventory::default();
    let mut directories = HashSet::new();
    for path in paths.iter().filter_map(|path| relative(path)).collect::<BTreeSet<_>>() {
        checkpoint(cancelled)?;
        if path.split('/').any(|part| exclusions.contains(part)) || directories.contains("")
            || path.match_indices('/').any(|(at,_)| directories.contains(&path[..at])) { continue; }
        let Some(facts) = admitted(root,&path)? else { continue; };
        let directory = facts.is_dir();
        if directory { directories.insert(path.clone()); }
        else if !is_manifest(&path) && !source(&path) { continue; }
        result.inputs.push(Input { path, directory });
    }
    result.inputs.sort_by(compare);
    let mut stack: Vec<_> = result.inputs.iter().rev().cloned().collect();
    let mut visited=0;
    while let Some(row) = stack.pop() {
        checkpoint(cancelled)?;
        visited+=1;
        if visited%1024==0{progress(visited);}
        if row.directory {
            let Some(facts) = admitted(root,&row.path)? else { continue; };
            if !facts.is_dir() { continue; }
            let mut rows = Vec::new();
            for entry in fs::read_dir(root.join(&row.path))? {
                checkpoint(cancelled)?;
                let entry = entry?;
                let name = entry.file_name();
                let Some(name) = name.to_str() else { continue; };
                if exclusions.contains(name) || name.contains(['\\', ':']) { continue; }
                let kind = entry.file_type()?;
                if !kind.is_file() && !kind.is_dir() { continue; }
                #[cfg(windows)]
                if !physical(&entry.path().symlink_metadata()?) { continue; }
                let path=if row.path.is_empty() { name.to_owned() } else { format!("{}/{name}",row.path) };
                if path.encode_utf16().count()>256 { continue; }
                if kind.is_dir() || is_manifest(&path) || source(&path) { rows.push(Input {path,directory:kind.is_dir()}); }
            }
            rows.sort_by(compare);
            stack.extend(rows.into_iter().rev());
            continue;
        }
        let manifest = is_manifest(&row.path);
        if result.files.len() + result.manifests.len() >= maximum {
            result.truncated = true;
            break;
        }
        if manifest { result.manifests.push(row.path); }
        else { result.files.push(row.path); }
    }
    checkpoint(cancelled)?;
    Ok(result)
}

struct Bounded<W> { writer: W, written: usize, limit: usize }

impl<W: Write> Write for Bounded<W> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.len()>self.limit.saturating_sub(self.written) { return Err(unsupported()); }
        let written=self.writer.write(data)?;
        self.written+=written;
        Ok(written)
    }
    fn flush(&mut self) -> io::Result<()> { self.writer.flush() }
}

fn scan(request:&Value,cancelled:&dyn Fn()->bool) -> io::Result<usize> {
    let paths: Vec<String> = names(&request["paths"]).map(str::to_owned).collect();
    let idle = std::time::Duration::from_millis(bound("maximumIdleReadMilliseconds") as u64);
    let inventory = semio_framework_store_gate::read_progressing(idle, Some(cancelled), move |checkpoint| {
        let root = std::env::current_dir()?.canonicalize()?;
        let paths: Vec<_> = paths.iter().map(String::as_str).collect();
        collect(&root, &paths, POLICY["limits"]["maximumFiles"].as_u64().unwrap() as usize, checkpoint)
    })??;
    checkpoint(cancelled)?;
    let output=Path::new(request["output"].as_str().unwrap());
    let parent=output.parent().ok_or_else(unsupported)?;
    if !output.is_absolute() || output.components().any(|component| matches!(component,Component::ParentDir|Component::CurDir))
        || output.as_os_str().to_str().is_none_or(|path|path.encode_utf16().count()>256) || !is_canonical(parent)? {
        return Err(unsupported());
    }
    let file=OpenOptions::new().create_new(true).write(true).open(output)?;
    let result = write_inventory(file, &inventory, cancelled);
    if result.is_err() { let _ = fs::remove_file(output); }
    result
}

fn write_inventory(file: fs::File, inventory: &Inventory, cancelled: &dyn Fn() -> bool) -> io::Result<usize> {
    let mut writer=Bounded { writer:BufWriter::new(file), written:0, limit:bound("maximumInventoryBytes") };
    writer.write_all(b"{\"files\":")?;
    serde_json::to_writer(&mut writer,&inventory.files).map_err(io::Error::other)?;
    writer.write_all(b",\"manifests\":")?;
    serde_json::to_writer(&mut writer,&inventory.manifests).map_err(io::Error::other)?;
    writer.write_all(b",\"inputs\":[")?;
    for (at,input) in inventory.inputs.iter().enumerate() {
        checkpoint(cancelled)?;
        if at>0 {writer.write_all(b",")?;}
        serde_json::to_writer(&mut writer,&json!({"path":input.path,"directory":input.directory})).map_err(io::Error::other)?;
    }
    write!(writer,"],\"truncated\":{}}}",inventory.truncated)?;
    writer.flush()?;
    checkpoint(cancelled)?;
    Ok(writer.written)
}

fn failure_status(_error:&io::Error,cancelled:&dyn Fn()->bool,fallback:i32)->i32 {
    if cancelled() { 130 } else { fallback }
}

/// 📤️ Prints the receipt for a complete inventory in the caller's private spool.
pub fn try_run(arguments:&[OsString], cancelled:&dyn Fn()->bool)->Option<i32> {
    if arguments.len()!=1||arguments[0]!=PORT["argument"].as_str().unwrap() {return None;}
    let unavailable=PORT["unavailable"].as_i64().unwrap() as i32;
    let limit = std::time::Duration::from_millis(bound("maximumInputMilliseconds") as u64);
    let bytes = match semio_framework_process_stdio::read_stdin_prefix(bound("maximumRequestBytes") as u64 + 1, limit, &cancelled) {
        Ok(bytes) => bytes,
        Err(error) => return Some(match error.kind() {
            io::ErrorKind::Interrupted => failure_status(&error,&cancelled,2),
            io::ErrorKind::TimedOut => failure_status(&error,&cancelled,unavailable),
            _ => 2,
        }),
    };
    let Ok(payload) = String::from_utf8(bytes) else { return Some(2); };
    if payload.len()>bound("maximumRequestBytes")||VALIDATOR.validate_json(&payload).is_err(){return Some(unavailable);}
    Some(match scan(&parse(&payload),&cancelled){
        Ok(bytes) => {
            let receipt = format!("{}\n",json!({"version":1,"bytes":bytes}));
            let written = semio_framework_process_stdio::WorkerOutput::stdout(&cancelled).and_then(|out| out.send(receipt.into_bytes()));
            if cancelled() { 130 } else if written.is_ok() { 0 } else { 1 }
        }
        Err(error)=>failure_status(&error,&cancelled,unavailable),
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

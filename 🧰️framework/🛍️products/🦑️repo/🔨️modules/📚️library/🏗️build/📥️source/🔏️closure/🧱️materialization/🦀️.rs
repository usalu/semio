//! 🧱️ Bounded materialization of the authorized source inventory into the content store and its canonical manifest.

use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, SchemaError};
use serde_json::{json, value::RawValue, Value};
use std::collections::{BTreeMap, HashMap};
use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

const SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("source materialization contract"));
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("source materialization schema"));
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("source closure bounds"));

fn port() -> &'static Value { &CONTRACT["definitions"]["Port"]["const"] }
fn limit(name: &str) -> usize { POLICY["definitions"]["Policy"]["const"][name].as_u64().unwrap() as usize }
fn invalid(reason: &'static str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, reason) }
fn check(cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    if cancelled() { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

/// 🌱️ Binds the executable selected by the native launcher for the original build process.
pub fn configure(command: &mut std::process::Command, executable: &Path) {
    command.env(port()["environment"].as_str().unwrap(), executable);
}

/// 📥️ Materializes a bounded inventory and prints only the completed snapshot receipt.
pub fn try_run(args: &[std::ffi::OsString], cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if args.len() != 1 || args[0] != port()["argument"].as_str().unwrap() { return None; }
    let maximum = port()["maximumInventoryBytes"].as_u64().unwrap();
    let unavailable = port()["unavailable"].as_i64().unwrap() as i32;
    let limit = std::time::Duration::from_millis(port()["maximumInputMilliseconds"].as_u64().unwrap());
    let bytes = match semio_framework_process_stdio::read_stdin_prefix(maximum + 1, limit, cancelled) {
        Ok(bytes) => bytes,
        Err(error) => return Some(match error.kind() {
            _ if cancelled() => 130,
            io::ErrorKind::TimedOut => unavailable,
            _ => 2,
        }),
    };
    if bytes.len() as u64 > maximum { return Some(unavailable); }
    let Ok(source) = String::from_utf8(bytes) else { return Some(2); };
    if let Err(error) = VALIDATOR.validate_json(&source) {
        return Some(if matches!(error, SchemaError::LimitExceeded(_)) { unavailable } else { 2 });
    }
    Some(materialization_status(materialize(&source, cancelled), cancelled, unavailable))
}

fn materialization_status(result: io::Result<Value>, cancelled: &dyn Fn() -> bool, unavailable: i32) -> i32 {
    match result {
        Ok(receipt) => {
            let bytes = format!("{receipt}\n").into_bytes();
            let written = semio_framework_process_stdio::WorkerOutput::stdout(cancelled).and_then(|output| output.send(bytes));
            if cancelled() { 130 } else if written.is_ok() { 0 } else { 1 }
        }
        Err(_) if cancelled() => 130,
        Err(_) => unavailable,
    }
}

type Fields<'a> = BTreeMap<String, &'a RawValue>;

fn text<'a>(fields: &Fields<'a>, name: &str) -> io::Result<String> {
    serde_json::from_str(fields.get(name).ok_or_else(|| invalid("Incomplete source inventory"))?.get()).map_err(io::Error::other)
}

fn relative(value: &str) -> io::Result<&Path> {
    if value.contains([':', '\\', '\0']) || value.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return Err(invalid("Invalid relative inventory path"));
    }
    Ok(Path::new(value))
}

fn bounded(path: &Path) -> bool {
    path.to_str().is_some_and(|text| !text.contains('\0') && text.encode_utf16().count() <= 256)
        && path.is_absolute() && !path.components().any(|part| matches!(part, Component::ParentDir | Component::CurDir))
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Stamp {
    device: u64,
    inode: u64,
    mode: u64,
    links: u64,
    size: u64,
    changed: (i64, i64),
    modified: (i64, i64),
}

#[cfg(unix)]
fn unix_stamp(metadata: std::fs::Metadata) -> Stamp {
    use std::os::unix::fs::MetadataExt;
    Stamp { device: metadata.dev(), inode: metadata.ino(), mode: metadata.mode() as u64, links: metadata.nlink(), size: metadata.len(),
        changed: (metadata.ctime(), metadata.ctime_nsec()), modified: (metadata.mtime(), metadata.mtime_nsec()) }
}

#[cfg(windows)]
fn windows_stamp(file: &File) -> io::Result<Stamp> {
    use std::os::windows::io::{AsRawHandle, RawHandle};
    #[repr(C)]
    struct Info { attributes: u32, timestamps: [[u32; 2]; 3], volume: u32, size: [u32; 2], links: u32, index: [u32; 2] }
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetFileInformationByHandle(file: RawHandle, info: *mut Info) -> i32; }
    let mut data = std::mem::MaybeUninit::uninit();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), data.as_mut_ptr()) } == 0 { return Err(io::Error::last_os_error()); }
    let data = unsafe { data.assume_init() };
    let combine = |high_low: [u32; 2]| (u64::from(high_low[0]) << 32) + u64::from(high_low[1]);
    if data.attributes & 0x400 != 0 { return Err(invalid("Source reparse point refused")); }
    Ok(Stamp { device: data.volume.into(), inode: combine(data.index), mode: data.attributes.into(), links: data.links.into(), size: combine(data.size),
        changed: (i64::from(data.timestamps[0][1]), i64::from(data.timestamps[0][0])), modified: (i64::from(data.timestamps[2][1]), i64::from(data.timestamps[2][0])) })
}

fn named_stamp(path: &Path, directory: bool) -> io::Result<Stamp> {
    let metadata = path.symlink_metadata()?;
    if metadata.is_symlink() || if directory { !metadata.is_dir() } else { !metadata.is_file() } {
        return Err(invalid("Original source ancestry required"));
    }
    #[cfg(unix)] { Ok(unix_stamp(metadata)) }
    #[cfg(windows)] {
        use std::os::windows::fs::OpenOptionsExt;
        let file = OpenOptions::new().access_mode(0x80).custom_flags(0x0220_0000).open(path)?;
        windows_stamp(&file)
    }
}

fn file_stamp(file: &File) -> io::Result<Stamp> {
    let metadata = file.metadata()?;
    if !metadata.is_file() { return Err(invalid("Original regular source required")); }
    #[cfg(unix)] { Ok(unix_stamp(metadata)) }
    #[cfg(windows)] { windows_stamp(file) }
}

fn source_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os = "macos")] const NOFOLLOW_NONBLOCK: i32 = 0x0104;
        #[cfg(not(target_os = "macos"))] const NOFOLLOW_NONBLOCK: i32 = 0x20800;
        options.custom_flags(NOFOLLOW_NONBLOCK);
    }
    #[cfg(windows)] {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000);
    }
    options.open(path)
}

fn ancestry(path: &Path, known: &mut HashMap<PathBuf, (u64, u64)>, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let mut pending = Vec::new();
    for directory in path.ancestors() {
        if known.contains_key(directory) { break; }
        pending.push(directory);
    }
    for directory in pending.into_iter().rev() {
        check(cancelled)?;
        let stamp = named_stamp(directory, true)?;
        known.insert(directory.to_owned(), (stamp.device, stamp.inode));
    }
    Ok(())
}

struct Manifest {
    rows: Vec<String>,
}

fn content_path(directory: &Path, sha256: &str) -> PathBuf {
    directory.join("contents").join(&sha256[..2]).join(sha256)
}

/// 🗃️ Streams one source file into the content store while hashing it: a content the store already holds is only verified and its time renewed; a new one is written to a private temporary file, checked against the declared hash, made read-only and renamed into place, so a crash leaves nothing but a temporary file and a changed source leaves nothing at all.
fn store_image(mut file: &File, count: usize, expected: &str, directory: &Path, buffer: &mut [u8], cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let target = content_path(directory, expected);
    let held = target.metadata().map(|facts| facts.is_file() && facts.len() == count as u64).unwrap_or(false);
    let temporary_directory = directory.join("contents").join(".tmp");
    let temporary = temporary_directory.join(format!("{}-{}", std::process::id(), expected));
    let mut sink = if held {
        None
    } else {
        std::fs::create_dir_all(&temporary_directory)?;
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
        Some(BufWriter::with_capacity(buffer.len(), options.open(&temporary)?))
    };
    let result = (|| {
        let mut hash = Sha256::new();
        let mut left = count;
        while left > 0 {
            check(cancelled)?;
            let read = left.min(buffer.len());
            file.read_exact(&mut buffer[..read])?;
            hash.update(&buffer[..read]);
            if let Some(output) = sink.as_mut() { output.write_all(&buffer[..read])?; }
            left -= read;
        }
        if file.read(&mut [0])? != 0 { return Err(invalid("Source grew while read")); }
        if hex_lower(&hash.finalize()) != expected { return Err(invalid("Source changed after inventory")); }
        if let Some(output) = sink.as_mut() {
            output.flush()?;
            output.get_ref().sync_all()?;
        }
        Ok(())
    })();
    if result.is_err() || held {
        drop(sink);
        let _ = std::fs::remove_file(&temporary);
        if result.is_ok() { if let Ok(stored) = File::open(&target) { let _ = stored.set_modified(std::time::SystemTime::now()); } }
        return result;
    }
    drop(sink);
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o444))?;
    }
    std::fs::create_dir_all(target.parent().unwrap())?;
    if let Err(error) = std::fs::rename(&temporary, &target) {
        let _ = std::fs::remove_file(&temporary);
        if !target.is_file() { return Err(error); }
    }
    Ok(())
}

fn materialize(source: &str, cancelled: &dyn Fn() -> bool) -> io::Result<Value> {
    let request: Fields<'_> = serde_json::from_str(source).map_err(io::Error::other)?;
    let root = text(&request, "root")?;
    let entry = text(&request, "entry")?;
    relative(&entry)?;
    let output_name = text(&request, "output")?;
    let contents_name = text(&request, "contents")?;
    let (root_path, output_path, contents_path) = (Path::new(&root), Path::new(&output_name), Path::new(&contents_name));
    if !bounded(root_path) || !bounded(output_path) || !bounded(contents_path) { return Err(invalid("Bounded absolute inventory paths required")); }
    let rows: Vec<Fields<'_>> = serde_json::from_str(request["files"].get()).map_err(io::Error::other)?;
    let mut known = HashMap::new();
    ancestry(root_path, &mut known, cancelled)?;
    ancestry(output_path.parent().ok_or_else(|| invalid("Output owner required"))?, &mut known, cancelled)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
    let output = options.open(output_path)?;
    let result = (|| {
        let chunk = limit("readChunkBytes") / 3 * 3;
        let mut buffer = vec![0; chunk];
        let mut manifest = Manifest { rows: Vec::with_capacity(rows.len()) };
        let mut total = 0;
        let mut previous = String::new();
        let mut entry_seen = false;
        for row in rows.iter() {
            check(cancelled)?;
            let path = text(row, "path")?;
            let expected = text(row, "sha256")?;
            if expected.len() != 64 || !expected.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return Err(invalid("Invalid inventory digest")); }
            let name = root_path.join(relative(&path)?);
            if !bounded(&name) || path <= previous { return Err(invalid("Original sorted inventory required")); }
            entry_seen |= path == entry;
            ancestry(name.parent().unwrap(), &mut known, cancelled)?;
            let before = named_stamp(&name, false)?;
            let count = usize::try_from(before.size).map_err(io::Error::other)?;
            if before.links != 1 || count > limit("maximumFileBytes") || count > limit("maximumSourceBytes") - total {
                return Err(invalid("Bounded single-link source image required"));
            }
            let file = source_file(&name)?;
            if file_stamp(&file)? != before { return Err(invalid("Source descriptor changed")); }
            store_image(&file, count, &expected, contents_path, &mut buffer, cancelled)?;
            if file_stamp(&file)? != before || named_stamp(&name, false)? != before {
                return Err(invalid("Source changed after inventory"));
            }
            let imports: BTreeMap<String, String> = serde_json::from_str(row["imports"].get()).map_err(io::Error::other)?;
            manifest.rows.push(format!("{{\"path\":{},\"sha256\":{},\"size\":{},\"imports\":{}}}", json!(path), json!(expected), count, serde_json::to_string(&imports).map_err(io::Error::other)?));
            total += count;
            previous = path;
        }
        if !entry_seen { return Err(invalid("Original source inventory entry required")); }
        for (directory, identity) in known {
            check(cancelled)?;
            let stamp = named_stamp(&directory, true)?;
            if identity != (stamp.device, stamp.inode) { return Err(invalid("Source ancestry changed")); }
        }
        check(cancelled)?;
        let text = format!("{{\"version\":1,\"root\":{},\"entry\":{},\"files\":[{}]}}", json!(root), json!(entry), manifest.rows.join(","));
        if text.len() > limit("maximumSnapshotBytes") { return Err(invalid("Source manifest exceeds its bound")); }
        let mut sink = BufWriter::new(output);
        sink.write_all(text.as_bytes())?;
        sink.flush()?;
        sink.get_ref().sync_all()?;
        check(cancelled)?;
        if file_stamp(sink.get_ref())? != named_stamp(output_path, false)? { return Err(invalid("Snapshot output changed")); }
        let mut hash = Sha256::new();
        hash.update(text.as_bytes());
        Ok(json!({"version":1,"bytes":text.len(),"sha256":hex_lower(&hash.finalize())}))
    })();
    if result.is_err() { let _ = std::fs::remove_file(output_path); }
    result
}

#[cfg(test)]
#[test]
fn interruption_during_the_image_retires_partial_output() {
    use std::cell::Cell;
    use std::time::{SystemTime, UNIX_EPOCH};
    let test_root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let scratch = test_root.canonicalize().unwrap().join(format!("semio-m-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&scratch).unwrap();
    let bytes = vec![b'x'; 2 * 1024 * 1024];
    let mut sha = Sha256::new();
    sha.update(&bytes);
    let output = scratch.join("output.json");
    std::fs::write(scratch.join("entry.ts"), &bytes).unwrap();
    let request = json!({"version":1,"root":scratch,"entry":"entry.ts","output":output,"contents":scratch.join("store"),"files":[{"path":"entry.ts","sha256":hex_lower(&sha.finalize()),"imports":{}}]});
    let calls = Cell::new(0);
    let result = materialize(&request.to_string(), &|| {
        if output.metadata().is_err() { return false; }
        calls.set(calls.get() + 1);
        calls.get() > 5
    });
    let retired = !output.exists();
    std::fs::remove_dir_all(&scratch).unwrap();
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
    assert!(retired);
}

#[cfg(test)]
#[test]
fn materializer_interruption_status_uses_operator_cancellation() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/interruption-status.json")).unwrap();
    let unavailable = port()["unavailable"].as_i64().unwrap() as i32;
    for row in rows {
        let cancelled = || row["cancelled"].as_bool().unwrap();
        let result = Err(io::Error::from(io::ErrorKind::Interrupted));
        assert_eq!(materialization_status(result, &cancelled, unavailable), row["expected"].as_i64().unwrap() as i32);
    }
}

#[cfg(test)]
#[test]
fn manifest_and_contents_equal_the_shared_vector() {
    use std::time::{SystemTime, UNIX_EPOCH};
    let vector: Value = serde_json::from_str(include_str!("🧪️tests/manifest.json")).unwrap();
    let test_root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let scratch = test_root.canonicalize().unwrap().join(format!("semio-v-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&scratch).unwrap();
    let mut rows = Vec::new();
    for file in vector["files"].as_array().unwrap() {
        let path = file["path"].as_str().unwrap();
        let content = file["content"].as_str().unwrap();
        std::fs::write(scratch.join(path), content).unwrap();
        let mut sha = Sha256::new();
        sha.update(content.as_bytes());
        rows.push(json!({"path":path,"sha256":hex_lower(&sha.finalize()),"imports":file["imports"]}));
    }
    let contents = scratch.join("store");
    let request = |output: &str| json!({"version":1,"root":scratch,"entry":vector["entry"],"output":scratch.join(output),"contents":contents,"files":rows}).to_string();
    let receipt = materialize(&request("first.json"), &|| false).unwrap();
    let expected = vector["expected"].as_str().unwrap().replace("@ROOT@", scratch.to_str().unwrap());
    let written = std::fs::read_to_string(scratch.join("first.json")).unwrap();
    let second = materialize(&request("second.json"), &|| false).unwrap();
    let mut stored = 0;
    for row in &rows {
        let sha = row["sha256"].as_str().unwrap();
        let bytes = std::fs::read(content_path(&contents, sha)).unwrap();
        stored += 1;
        #[cfg(unix)] {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(content_path(&contents, sha)).unwrap().permissions().mode() & 0o222, 0);
        }
        let mut check = Sha256::new();
        check.update(&bytes);
        assert_eq!(hex_lower(&check.finalize()), sha);
    }
    let leftovers = std::fs::read_dir(contents.join("contents").join(".tmp")).map(|dir| dir.count()).unwrap_or(0);
    std::fs::write(scratch.join("z.ts"), "changed").unwrap();
    let changed = materialize(&request("third.json"), &|| false);
    let retired = !scratch.join("third.json").exists();
    std::fs::remove_dir_all(&scratch).unwrap();
    assert_eq!(written, expected);
    assert_eq!(receipt["sha256"], second["sha256"]);
    assert_eq!(receipt["bytes"].as_u64().unwrap() as usize, expected.len());
    assert_eq!(stored, 3);
    assert_eq!(leftovers, 0);
    assert!(changed.is_err());
    assert!(retired);
}

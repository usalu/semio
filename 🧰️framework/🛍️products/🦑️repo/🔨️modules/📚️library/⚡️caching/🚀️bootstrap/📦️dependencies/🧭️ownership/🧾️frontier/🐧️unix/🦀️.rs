use super::limit;
use semio_framework_hash::{hex_lower, Sha256};
use serde::{Deserialize, Serialize};
use serde_json::{value::RawValue, Value};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static GENERATION: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🧾️generation/🧬️schema/🔣️.json")).expect("dependency generation schema"));

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    version: u8,
    workspace: PathBuf,
    store: PathBuf,
    evidence: Evidence,
    manifest_texts: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    name: String,
    sha256: String,
    bytes: usize,
    rows: usize,
}

#[derive(Deserialize)]
struct Directory<'a>(
    &'a str,
    #[serde(borrow)] Cow<'a, str>,
    &'a str, &'a str, u32, &'a str, &'a str, u8, &'a str, &'a str, u8,
);

#[derive(Serialize)]
struct Reply<'a> {
    version: u8,
    sha256: &'a str,
    rows: Vec<&'a RawValue>,
    flags: Vec<(Cow<'a, str>, u8)>,
}

fn generation_bound(key: &str) -> usize {
    GENERATION["$defs"]["Protocol"]["const"][key].as_u64().expect("generation evidence bound") as usize
}

fn invalid() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidData)
}

fn checkpoint(stop: &impl Fn() -> bool) -> io::Result<()> {
    if stop() { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

fn absolute(path: &Path) -> bool {
    path.is_absolute() && path.to_str().is_some_and(|text| text.encode_utf16().count() <= limit("maximumPathUnits"))
}

fn relative(path: &str) -> bool {
    path == "." || !path.contains(['\0', '\\']) && path.split('/').all(|segment| !matches!(segment, "" | "." | ".."))
}

fn state_path(workspace: &Path, path: &str) -> io::Result<PathBuf> {
    if relative(path) { return Ok(workspace.join(path)); }
    if !path.split('/').all(|segment| segment == "..") { return Err(invalid()); }
    workspace.ancestors().nth(path.split('/').count()).map(Path::to_owned).ok_or_else(invalid)
}

fn read_evidence(root: &Path, evidence: &Evidence, stop: &impl Fn() -> bool) -> io::Result<Vec<u8>> {
    let policy = &GENERATION["$defs"]["Protocol"]["const"];
    let suffix = policy["frontierSuffix"].as_str().ok_or_else(invalid)?;
    if evidence.sha256.len() != 64 || !evidence.sha256.bytes().all(|n| n.is_ascii_digit() || (b'a'..=b'f').contains(&n))
        || evidence.name != format!("{}{suffix}", evidence.sha256)
        || evidence.bytes > generation_bound("maximumEvidenceBytes") || evidence.rows > generation_bound("maximumRows")
    { return Err(invalid()); }
    let path = root.join(policy["directory"].as_str().ok_or_else(invalid)?).join(&evidence.name);
    if !absolute(&path) || path.canonicalize()? != path { return Err(invalid()); }
    let before = path.symlink_metadata()?;
    if !before.is_file() || before.nlink() != 1 || before.len() != evidence.bytes as u64 { return Err(invalid()); }
    let nofollow_nonblock = if cfg!(target_os = "macos") {
        0x0104
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        0x08800
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        0x20800
    } else {
        return Err(invalid());
    };
    let mut file = OpenOptions::new().read(true).custom_flags(nofollow_nonblock).open(&path)?;
    let stable = |file: &File| -> io::Result<()> {
        if stamp(&file.metadata()?) != stamp(&before) || stamp(&path.symlink_metadata()?) != stamp(&before) {
            return Err(invalid());
        }
        Ok(())
    };
    stable(&file)?;
    let mut bytes = Vec::with_capacity(evidence.bytes);
    let mut hash = Sha256::new();
    let mut buffer = vec![0_u8; super::super::super::bound("Port", "frameBytes")];
    while bytes.len() <= evidence.bytes {
        checkpoint(stop)?;
        let count = file.read(&mut buffer)?;
        if count == 0 { break; }
        hash.update(&buffer[..count]);
        bytes.extend_from_slice(&buffer[..count]);
    }
    if bytes.len() != evidence.bytes || hex_lower(&hash.finalize()) != evidence.sha256 { return Err(invalid()); }
    stable(&file)?;
    Ok(bytes)
}

fn stamp(meta: &Metadata) -> (u64, u64, u32, u64, u64, i128, i128) {
    (meta.dev(), meta.ino(), meta.mode(), meta.nlink(), meta.len(),
        nanos(meta.mtime(), meta.mtime_nsec()), nanos(meta.ctime(), meta.ctime_nsec()))
}

fn nanos(seconds: i64, fraction: i64) -> i128 {
    i128::from(seconds) * 1_000_000_000 + i128::from(fraction)
}

fn observed(path: &Path) -> io::Result<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => Ok(None),
        Err(error) => Err(error),
    }
}

fn kind(meta: &Metadata) -> &'static str {
    if meta.is_symlink() { "symlink" } else if meta.is_dir() { "directory" } else if meta.is_file() { "file" } else { "other" }
}

fn state_holds(row: &[&RawValue], live: Option<&Metadata>, text_verified: bool) -> io::Result<bool> {
    let name: &str = serde_json::from_str(row.get(2).ok_or_else(invalid)?.get()).map_err(io::Error::other)?;
    if row.len() == 3 && name == "missing" { return Ok(live.is_none()); }
    if row.len() != 6 || !matches!(name, "directory" | "file" | "symlink" | "other") { return Err(invalid()); }
    let (dev, ino, mode): (&str, &str, u32) = (
        serde_json::from_str(row[3].get()).map_err(io::Error::other)?,
        serde_json::from_str(row[4].get()).map_err(io::Error::other)?,
        serde_json::from_str(row[5].get()).map_err(io::Error::other)?,
    );
    let Some(meta) = live else { return Ok(false); };
    Ok(text_verified && meta.is_file() || (kind(meta) == name && meta.dev().to_string() == dev && meta.ino().to_string() == ino && meta.mode() == mode))
}

fn directory_holds(row: &Directory<'_>, live: Option<&Metadata>) -> bool {
    let Some(meta) = live.filter(|meta| meta.is_dir()) else { return row.10 == 0 && !live.is_some_and(Metadata::is_symlink); };
    row.7 == 1 && meta.dev().to_string() == row.2 && meta.ino().to_string() == row.3 && meta.mode() == row.4
        && nanos(meta.mtime(), meta.mtime_nsec()).to_string() == row.5 && nanos(meta.ctime(), meta.ctime_nsec()).to_string() == row.6
}

fn select<'a>(request: &'a Request, bytes: &'a [u8], stop: &impl Fn() -> bool) -> io::Result<Reply<'a>> {
    let mut rows = Vec::new();
    let mut directories = Vec::new();
    let mut relists = BTreeSet::new();
    let mut count = 0;
    for frame in bytes.split_inclusive(|byte| *byte == b'\n') {
        checkpoint(stop)?;
        let line = frame.strip_suffix(b"\n").ok_or_else(invalid)?;
        count += 1;
        if count > request.evidence.rows { return Err(invalid()); }
        let raw: &RawValue = serde_json::from_slice(line).map_err(io::Error::other)?;
        if line.starts_with(b"[\"d\",") {
            let row: Directory<'_> = serde_json::from_str(raw.get()).map_err(io::Error::other)?;
            let path = request.workspace.join(row.1.as_ref());
            if row.0 != "d" || !relative(&row.1) || !absolute(&path) || row.7 > 1 || row.10 > 1
                || ![row.8, row.9].iter().all(|digest| digest.len() == 32)
            { return Err(invalid()); }
            if !directory_holds(&row, observed(&path)?.as_ref()) {
                relists.insert(row.1.clone());
                rows.push(raw);
            }
            directories.push((row.1, row.10));
        } else {
            let row: Vec<&RawValue> = serde_json::from_str(raw.get()).map_err(io::Error::other)?;
            if row.first().map(|field| field.get()) != Some("\"s\"") { return Err(invalid()); }
            let path: String = serde_json::from_str(row.get(1).ok_or_else(invalid)?.get()).map_err(io::Error::other)?;
            let full = state_path(&request.workspace, &path)?;
            if !absolute(&full) { return Err(invalid()); }
            if !state_holds(&row, observed(&full)?.as_ref(), request.manifest_texts.contains(&path))? { rows.push(raw); }
        }
        if rows.len() > generation_bound("maximumRelist") { return Err(invalid()); }
    }
    if count != request.evidence.rows { return Err(invalid()); }
    let flags = directories.into_iter().filter(|(path, _)| path != "." && relists.contains(path.rsplit_once('/').map_or(".", |(parent, _)| parent))).collect();
    Ok(Reply { version: 1, sha256: &request.evidence.sha256, rows, flags })
}

pub(super) fn run(stop: &impl Fn() -> bool) -> io::Result<()> {
    let bytes = super::super::read_request(io::stdin().lock(), stop).map_err(io::Error::other)?;
    let request: Request = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
    if request.version != 1 || !absolute(&request.workspace) || request.workspace.canonicalize()? != request.workspace
        || !absolute(&request.store) || request.store.canonicalize()? != request.store
        || request.manifest_texts.len() > generation_bound("maximumRows")
    { return Err(invalid()); }
    let identity = |root: &Path| -> io::Result<(u64, u64)> {
        let meta = root.symlink_metadata()?;
        if !meta.is_dir() { return Err(invalid()); }
        Ok((meta.dev(), meta.ino()))
    };
    let roots = (identity(&request.workspace)?, identity(&request.store)?);
    let source = read_evidence(&request.store, &request.evidence, stop)?;
    let result = select(&request, &source, stop)?;
    if (identity(&request.workspace)?, identity(&request.store)?) != roots { return Err(invalid()); }
    let text = serde_json::to_vec(&result).map_err(io::Error::other)?;
    if text.len() + 1 > limit("maximumReplyBytes") { return Err(invalid()); }
    let mut output = io::stdout().lock();
    for frame in text.chunks(super::super::super::bound("Port", "frameBytes")) {
        checkpoint(stop)?;
        output.write_all(frame)?;
    }
    output.write_all(b"\n")
}

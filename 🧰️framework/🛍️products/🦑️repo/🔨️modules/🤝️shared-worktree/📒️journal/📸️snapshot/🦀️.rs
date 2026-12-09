//! 📸️ The snapshots of a store: a full manifest and the cursors it covers as `snapshots/<origin>/<hlc>.json`, written as a stream in sorted order through a temporary file, read back entry by entry without holding the document, with the tombstone horizon; twins of `writeSnapshotV1`, `streamMembersV1`, `readNewestSnapshotV1`, `expiredTombstoneV1` and `expiredHorizonV1`.
//! @see ../🟦️.ts

use super::{check, event::{is_path, Cursor, Entry, Operation}, hlc::{is_hlc, is_origin, parse_hlc, require_origin}, store::{ensure_directory, rename_with_retry, stage, store_paths}, Cancelled, Error};
use serde_json::Value;
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, io::{Read, Write}, path::{Path, PathBuf}};

/// ⌛️ How long a delete tombstone is kept in the snapshots (90 days).
pub const TOMBSTONE_LIFETIME_MS: u64 = 90 * 86_400_000;
const SNAPSHOT_CHUNK: usize = 1 << 20;

/// 🎯️ What a snapshot needs of a manifest: the paths, a lookup and a store.
pub trait Manifest { fn keys(&self) -> Vec<String>; fn get(&self, path: &str) -> Option<Entry>; fn set(&mut self, path: &str, entry: Entry); }

impl Manifest for BTreeMap<String, Entry> {
    fn keys(&self) -> Vec<String> { self.keys().cloned().collect() }
    fn get(&self, path: &str) -> Option<Entry> { BTreeMap::get(self, path).cloned() }
    fn set(&mut self, path: &str, entry: Entry) { self.insert(path.to_owned(), entry); }
}

impl Manifest for HashMap<String, Entry> {
    fn keys(&self) -> Vec<String> { self.keys().cloned().collect() }
    fn get(&self, path: &str) -> Option<Entry> { HashMap::get(self, path).cloned() }
    fn set(&mut self, path: &str, entry: Entry) { self.insert(path.to_owned(), entry); }
}

/// 🕯️ Whether an entry is a delete tombstone that a snapshot written at `snapshot_hlc` no longer needs.
pub fn expired_tombstone(entry: &Entry, snapshot_hlc: &str) -> Result<bool, Error> { Ok(matches!(entry.operation, Operation::Delete) && expired_horizon(&entry.hlc, snapshot_hlc)?) }

/// 🦴️ Whether an entry hlc is older than the tombstone horizon of a snapshot written at `snapshot_hlc`.
pub fn expired_horizon(entry_hlc: &str, snapshot_hlc: &str) -> Result<bool, Error> { Ok(parse_hlc(entry_hlc)?.ms + TOMBSTONE_LIFETIME_MS < parse_hlc(snapshot_hlc)?.ms) }

/// 🔤️ Compares by UTF-16 code units, the order of JavaScript's `<`.
fn utf16(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn entry_text(entry: &Entry) -> String {
    let (hlc, quote) = (&entry.hlc, |text: &str| Value::String(text.to_owned()).to_string());
    match &entry.operation {
        Operation::Put { sha256, bytes, executable } => format!("{{\"hlc\":{},\"operation\":\"put\",\"sha256\":{},\"bytes\":{bytes},\"executable\":{executable}}}", quote(hlc), quote(sha256)),
        Operation::Link { target } => format!("{{\"hlc\":{},\"operation\":\"link\",\"target\":{}}}", quote(hlc), quote(target)),
        Operation::Delete => format!("{{\"hlc\":{},\"operation\":\"delete\"}}", quote(hlc)),
    }
}

fn cursors_text(cursors: &BTreeMap<String, Cursor>) -> String {
    let mut keys: Vec<&String> = cursors.keys().collect();
    keys.sort_by(|left, right| utf16(left, right));
    format!("{{{}}}", keys.iter().map(|key| format!("{}:{{\"segment\":{},\"bytes\":{}}}", Value::String((*key).clone()), cursors[*key].segment, cursors[*key].bytes)).collect::<Vec<_>>().join(","))
}

/// 📸️ Writes a full manifest and the cursors it covers as `snapshots/<origin>/<hlc>.json` and returns that file; the document is streamed in sorted order through a temporary file, so the manifest never exists as one string.
pub fn write_snapshot(store: &Path, origin: &str, hlc: &str, manifest: &dyn Manifest, cursors: &BTreeMap<String, Cursor>, cancelled: Cancelled<'_>) -> Result<PathBuf, Error> {
    require_origin(origin)?;
    if !is_hlc(hlc) { return Err(Error::Refused("snapshot", hlc.to_owned())); }
    if let Some(key) = cursors.keys().find(|key| !is_origin(key)) { return Err(Error::Refused("snapshot", key.clone())); }
    let (paths, directory) = (store_paths(store), store_paths(store).snapshots.join(origin));
    let target = directory.join(format!("{hlc}.json"));
    ensure_directory(store, &directory)?;
    ensure_directory(store, &paths.tmp)?;
    let temporary = stage(&paths.tmp, origin);
    let mut keys = manifest.keys();
    keys.sort_by(|left, right| utf16(left, right));
    let run = || -> Result<(), Error> {
        let mut file = fs::File::create(&temporary)?;
        let (mut text, mut first) = (format!("{{\"version\":1,\"hlc\":{},\"manifest\":{{", Value::String(hlc.to_owned())), true);
        for (index, path) in keys.iter().enumerate() {
            if index % 1024 == 0 { check(cancelled)?; }
            let Some(entry) = manifest.get(path) else { continue; };
            if Entry::from_value(&entry.to_value()).is_err() || !is_path(path) { return Err(Error::Refused("snapshot", path.clone())); }
            if expired_tombstone(&entry, hlc)? { continue; }
            text.push_str(&format!("{}{}:{}", if first { "" } else { "," }, Value::String(path.clone()), entry_text(&entry)));
            first = false;
            if text.len() >= SNAPSHOT_CHUNK { file.write_all(text.as_bytes())?; text.clear(); }
        }
        text.push_str(&format!("}},\"cursors\":{}}}", cursors_text(cursors)));
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        Ok(rename_with_retry(&temporary, &target)?)
    };
    run().inspect_err(|_| { let _ = fs::remove_file(&temporary); })?;
    Ok(target)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Expect { Key, Colon, Value, After }

fn blank(code: u8) -> bool { matches!(code, 32 | 10 | 13 | 9) }

/// 🌊️ Streams the members of a big JSON file without holding it: for every top-level member whose key is in `streamed` and whose value is an object, `visit(outer, Some(inner), text)` is called once per inner member with the raw JSON text of its value; every other top-level member is delivered once as `visit(key, None, text)`; `opened(outer)` is called when a streamed member starts, so an empty one is still noticed. Any valid JSON formatting is accepted; a malformed or non-object document is refused.
pub fn stream_members(file: &Path, streamed: &HashSet<&str>, visit: &mut dyn FnMut(&str, Option<&str>, &str), opened: &mut dyn FnMut(&str), chunk: usize, cancelled: Cancelled<'_>) -> Result<(), Error> {
    let fail = || Error::Refused("JSON object", file.display().to_string());
    let mut input = fs::File::open(file)?;
    let (mut started, mut done, mut inside, mut in_string, mut escaped, mut keying, mut active) = (false, false, false, false, false, false, false);
    let (mut nest, mut from, mut part, mut outer, mut inner, mut expect) = (0usize, 0usize, Vec::<u8>::new(), String::new(), String::new(), Expect::Key);
    let mut buffer = vec![0u8; chunk.max(1)];
    loop {
        check(cancelled)?;
        let count = input.read(&mut buffer)?;
        if count == 0 { break; }
        let piece = &buffer[..count];
        if active { from = 0; }
        for (at, code) in piece.iter().copied().enumerate() {
            if in_string {
                if escaped { escaped = false; } else if code == 92 { escaped = true; } else if code == 34 {
                    in_string = false;
                    if keying {
                        keying = false; active = false;
                        let mut raw = std::mem::take(&mut part);
                        raw.extend_from_slice(&piece[from..=at]);
                        let key: String = serde_json::from_slice(&raw).map_err(|_| fail())?;
                        if inside { inner = key; } else { outer = key; }
                        expect = Expect::Colon;
                    }
                }
                continue;
            }
            if done { if !blank(code) { return Err(fail()); } continue; }
            if !started { if blank(code) { continue; } if code != 123 { return Err(fail()); } started = true; expect = Expect::Key; continue; }
            match expect {
                Expect::Key => {
                    if blank(code) { continue; }
                    if code == 34 { in_string = true; keying = true; active = true; from = at; }
                    else if code == 125 { if inside { inside = false; expect = Expect::After; } else { done = true; } }
                    else { return Err(fail()); }
                    continue;
                }
                Expect::Colon => { if blank(code) { continue; } if code != 58 { return Err(fail()); } expect = Expect::Value; continue; }
                Expect::After => {
                    if blank(code) { continue; }
                    if code == 44 { expect = Expect::Key; } else if code == 125 { done = true; } else { return Err(fail()); }
                    continue;
                }
                Expect::Value => {}
            }
            if !active {
                if blank(code) { continue; }
                if !inside && code == 123 && streamed.contains(outer.as_str()) { inside = true; expect = Expect::Key; opened(&outer); continue; }
                active = true; from = at; nest = 0;
            }
            if code == 34 { in_string = true; continue; }
            if code == 123 || code == 91 { nest += 1; continue; }
            if (code == 125 || code == 93) && nest > 0 { nest -= 1; continue; }
            if nest == 0 && (code == 44 || code == 125) {
                let mut raw = std::mem::take(&mut part);
                raw.extend_from_slice(&piece[from..at]);
                active = false;
                let text = String::from_utf8(raw).map_err(|_| fail())?;
                if inside { visit(&outer, Some(&inner), text.trim()); } else { visit(&outer, None, text.trim()); }
                if code == 44 { expect = Expect::Key; } else if inside { inside = false; expect = Expect::After; } else { done = true; }
            }
        }
        if active { part.extend_from_slice(&piece[from..]); }
    }
    if done { Ok(()) } else { Err(fail()) }
}

/// 🎞️ The snapshot with the greatest hlc.
pub struct Newest<M> { pub hlc: String, pub manifest: M, pub cursors: BTreeMap<String, Cursor> }

fn cursor_of(value: &Value) -> Option<Cursor> {
    let object = value.as_object().filter(|object| object.len() == 2)?;
    let count = |name: &str| object.get(name).and_then(Value::as_u64);
    Some(Cursor { segment: count("segment")?, bytes: count("bytes")? })
}

fn read_one<M: Manifest>(file: &Path, hlc: &str, create: &dyn Fn() -> M, cancelled: Cancelled<'_>) -> Result<Newest<M>, Error> {
    let (mut manifest, mut top, mut failure) = (create(), serde_json::Map::new(), None::<Error>);
    let broken = || Error::Refused("snapshot", file.display().to_string());
    stream_members(file, &HashSet::from(["manifest"]), &mut |outer, inner, text| {
        if failure.is_some() { return; }
        let parsed: Result<Value, _> = serde_json::from_str(text);
        let Ok(value) = parsed else { failure = Some(broken()); return; };
        match inner {
            None => { top.insert(outer.to_owned(), value); }
            Some(path) => match Entry::from_value(&value) { Ok(entry) if is_path(path) => manifest.set(path, entry), _ => failure = Some(broken()) },
        }
    }, &mut |_| {}, 1 << 14, cancelled)?;
    if let Some(error) = failure { return Err(error); }
    let valid = top.len() == 3 && top.get("version") == Some(&Value::from(1)) && top.get("hlc").and_then(Value::as_str).is_some_and(is_hlc);
    let cursors = top.get("cursors").and_then(Value::as_object).filter(|_| valid).ok_or_else(broken)?;
    let mut parsed = BTreeMap::new();
    for (origin, value) in cursors { if !is_origin(origin) { return Err(broken()); } parsed.insert(origin.clone(), cursor_of(value).ok_or_else(broken)?); }
    if top["hlc"] != hlc { return Err(broken()); }
    Ok(Newest { hlc: hlc.to_owned(), manifest, cursors: parsed })
}

/// 🎞️ Reads the snapshot with the greatest hlc across all origins (or only those of `only_origin`), skipping unreadable ones; the manifest is streamed entry by entry into a fresh `create()`.
pub fn read_newest_snapshot<M: Manifest>(store: &Path, only_origin: Option<&str>, create: &dyn Fn() -> M, cancelled: Cancelled<'_>) -> Result<Option<Newest<M>>, Error> {
    let snapshots = store_paths(store).snapshots;
    let origins = match fs::read_dir(&snapshots) { Ok(listing) => listing, Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None), Err(error) => return Err(error.into()) };
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    for origin in origins.filter_map(Result::ok) {
        let name = origin.file_name().to_string_lossy().into_owned();
        if !is_origin(&name) || only_origin.is_some_and(|only| only != name) { continue; }
        let Ok(files) = fs::read_dir(origin.path()) else { continue; };
        for file in files.filter_map(Result::ok) {
            let file_name = file.file_name().to_string_lossy().into_owned();
            if let Some(hlc) = file_name.strip_suffix(".json").filter(|hlc| is_hlc(hlc)) { found.push((hlc.to_owned(), file.path())); }
        }
    }
    found.sort_by(|left, right| right.0.cmp(&left.0));
    for (hlc, file) in found {
        match read_one(&file, &hlc, create, cancelled) { Ok(newest) => return Ok(Some(newest)), Err(Error::Cancelled) => return Err(Error::Cancelled), Err(_) => continue }
    }
    Ok(None)
}

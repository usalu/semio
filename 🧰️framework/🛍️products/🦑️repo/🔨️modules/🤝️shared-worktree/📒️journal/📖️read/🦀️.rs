//! 📖️ Reading the journal: heads (`head.json` and the flat copy in `v1/heads`), event spans after a cursor.
//! @see ../🧬️schema/🔣️.json `StorePolicy`

use super::{check, event::{Cursor, Event, Head}, hlc, policy, store, Cancelled, Error};
use serde_json::Value;
use std::{collections::HashMap, fs, io::{self, Read, Seek, SeekFrom}, path::{Path, PathBuf}, sync::Mutex, thread, time::{Duration, Instant, UNIX_EPOCH}};

fn replaced(error: &io::Error) -> bool { matches!(error.raw_os_error(), Some(code) if code == if cfg!(target_os = "linux") { 116 } else { 70 } || code == 9) }

/// 🔄️ Runs a read again while it fails because the file was replaced under the reader (`ESTALE`, `EBADF`); a missing file is `None`.
pub fn through_replacement<T>(mut read: impl FnMut() -> io::Result<T>) -> io::Result<Option<T>> {
    for attempt in 0..policy("replacedAttempts") {
        match read() {
            Ok(value) => return Ok(Some(value)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) if replaced(&error) && attempt + 1 < policy("replacedAttempts") => thread::sleep(Duration::from_millis(policy("replacedDelayMilliseconds"))),
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

struct Known { signature: String, at: Instant, text: String, head: Head }

static HEADS: Mutex<Option<HashMap<(PathBuf, String), Known>>> = Mutex::new(None);

fn decode(text: &str) -> Result<Head, Error> { Head::from_value(&serde_json::from_str::<Value>(text).map_err(|error| Error::Refused("head", error.to_string()))?) }

fn signature(file: &Path) -> io::Result<String> {
    let info = fs::metadata(file)?;
    Ok(format!("{:?}:{}", info.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map(|elapsed| elapsed.as_nanos()), info.len()))
}

/// 👀️ Reads the published head of an origin (`None` before its first append); an unchanged file is not read again within `headRevalidateMilliseconds`.
pub fn read_head(store_root: &Path, origin: &str) -> Result<Option<Head>, Error> {
    hlc::require_origin(origin)?;
    let file = store::store_paths(store_root).origins.join(origin).join("head.json");
    let key = (store_root.to_owned(), origin.to_owned());
    let known = HEADS.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref().and_then(|map| map.get(&key)).map(|known| (known.signature.clone(), known.at, known.text.clone(), known.head.clone()));
    let read = through_replacement(|| { let current = signature(&file)?; if known.as_ref().is_some_and(|(seen, at, _, _)| *seen == current && at.elapsed() < Duration::from_millis(policy("headRevalidateMilliseconds"))) { Ok((current, None)) } else { Ok((current, Some(fs::read_to_string(&file)?))) } })?;
    let Some((current, text)) = read else { return Ok(known.filter(|_| file.exists()).map(|(_, _, _, head)| head)); };
    let Some(text) = text else { return Ok(known.map(|(_, _, _, head)| head)); };
    let head = match &known { Some((_, _, previous, head)) if *previous == text => head.clone(), _ => decode(&text)? };
    HEADS.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get_or_insert_with(HashMap::new).insert(key, Known { signature: current, at: Instant::now(), text, head: head.clone() });
    Ok(Some(head))
}

fn flat_name(origin: &str, head: &Head) -> String { format!("{origin}_{}_{}_{}_{}", head.segment, head.bytes, head.events, head.hlc) }

fn flat_head(name: &str) -> Option<(String, Head)> {
    let mut parts = name.splitn(5, '_');
    let (origin, segment, bytes, events, stamp) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let number = |text: &str| (!text.is_empty() && text.len() <= 16 && text.bytes().all(|byte| byte.is_ascii_digit())).then(|| text.parse::<u64>().ok()).flatten();
    if !hlc::is_origin(origin) || !hlc::is_hlc(stamp) { return None; }
    Some((origin.to_owned(), Head { segment: number(segment)?, bytes: number(bytes)?, events: number(events)?, hlc: stamp.to_owned() }))
}

static WRITTEN: Mutex<Option<HashMap<(PathBuf, String), String>>> = Mutex::new(None);

/// 🚩️ Publishes the flat copy of an origin's head: an empty file whose name is the head, created before the previous name of that origin is removed. A hint written after `head.json`; a failure is harmless.
pub fn publish_flat_head(store_root: &Path, origin: &str, head: &Head) -> Result<(), Error> {
    hlc::require_origin(origin)?;
    let heads = store::store_paths(store_root).heads;
    let name = flat_name(origin, head);
    let key = (store_root.to_owned(), origin.to_owned());
    let previous = WRITTEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref().and_then(|map| map.get(&key).cloned());
    store::ensure_directory(store_root, &heads)?;
    if previous.as_deref() != Some(&name) { match fs::OpenOptions::new().write(true).create_new(true).open(heads.join(&name)) { Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error.into()), _ => {} } }
    WRITTEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get_or_insert_with(HashMap::new).insert(key, name.clone());
    let stale: Vec<String> = match previous { Some(previous) => vec![previous], None => fs::read_dir(&heads)?.filter_map(Result::ok).filter_map(|entry| entry.file_name().into_string().ok()).filter(|entry| *entry != name && entry.starts_with(&format!("{origin}_")) && flat_head(entry).is_some_and(|(owner, _)| owner == origin)).collect() };
    for entry in stale { if entry != name { let _ = fs::remove_file(heads.join(entry)); } }
    Ok(())
}

struct Flat { signature: String, read_at: Instant, stage: usize, heads: HashMap<String, Head> }

static FLAT: Mutex<Option<HashMap<PathBuf, Flat>>> = Mutex::new(None);

/// 🪧️ Reads the flat heads of a store: every origin with an entry in `v1/heads` mapped to its head (the later one while a writer is between create and remove). One `stat` per call; the directory is listed again only when its signature changed, then once after each settle step, and every `flatRefreshMilliseconds`.
pub fn read_flat_heads(store_root: &Path) -> io::Result<HashMap<String, Head>> {
    let directory = store::store_paths(store_root).heads;
    let mut cache = FLAT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let cache = cache.get_or_insert_with(HashMap::new);
    let current = match signature(&directory) { Ok(current) => current, Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => { cache.remove(store_root); return Ok(HashMap::new()); } Err(error) => return Err(error) };
    let settle: Vec<u64> = super::DEFINITIONS["StorePolicy"]["const"]["flatSettleMilliseconds"].as_array().map(|steps| steps.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
    let known = cache.get(store_root);
    let same = known.is_some_and(|known| known.signature == current);
    if let Some(known) = known.filter(|_| same) {
        let wait = settle.get(known.stage).copied().unwrap_or_else(|| policy("flatRefreshMilliseconds"));
        if known.read_at.elapsed() < Duration::from_millis(wait) { return Ok(known.heads.clone()); }
    }
    let stage = if same { known.map_or(0, |known| (known.stage + 1).min(settle.len())) } else { 0 };
    let mut heads: HashMap<String, Head> = HashMap::new();
    for entry in fs::read_dir(&directory)?.filter_map(Result::ok) {
        let Some((origin, head)) = entry.file_name().to_str().and_then(flat_head) else { continue };
        if heads.get(&origin).is_none_or(|current| head.later_than(current)) { heads.insert(origin, head); }
    }
    cache.insert(store_root.to_owned(), Flat { signature: current, read_at: Instant::now(), stage, heads: heads.clone() });
    Ok(heads)
}

fn read_range(file: &Path, from: u64, to: u64) -> io::Result<Vec<u8>> {
    let mut handle = fs::File::open(file)?;
    let length = to.min(handle.metadata()?.len()).saturating_sub(from);
    let mut data = Vec::with_capacity(length as usize);
    handle.seek(SeekFrom::Start(from))?;
    handle.take(length).read_to_end(&mut data)?;
    Ok(data)
}

/// 📖️ The events behind a cursor and the cursor just behind each of them.
#[derive(Debug, PartialEq, Eq)]
pub struct Spans { pub events: Vec<Event>, pub ends: Vec<Cursor>, pub cursor: Cursor }

/// 📏️ Reads complete event lines after `after`, trusting only `head.bytes` of the head segment. With `segments` at most that many segments are read; with `max_events` it stops after that many events, the cursor right behind the last one; with `known` the head is not read again.
pub fn read_event_spans(store_root: &Path, origin: &str, after: Option<Cursor>, segments: Option<u64>, known: Option<Head>, max_events: Option<usize>, cancelled: Cancelled<'_>) -> Result<Spans, Error> {
    check(cancelled)?;
    let start = after.unwrap_or_default();
    let head = match known { Some(head) => Some(head), None => read_head(store_root, origin)? };
    let Some(head) = head.filter(|head| !(start.segment > head.segment || (start.segment == head.segment && start.bytes >= head.bytes))) else { return Ok(Spans { events: Vec::new(), ends: Vec::new(), cursor: start }); };
    let directory = store::store_paths(store_root).origins.join(origin).join("segments");
    let (mut events, mut ends, mut cursor) = (Vec::new(), Vec::new(), start);
    let last = segments.map_or(head.segment, |count| head.segment.min(start.segment + count - 1));
    for segment in start.segment..=last {
        check(cancelled)?;
        let from = if segment == start.segment { start.bytes } else { 0 };
        let limit = if segment == head.segment { head.bytes } else { u64::MAX };
        let data = if limit <= from { Vec::new() } else { let file = directory.join(store::segment_name(segment)); through_replacement(|| read_range(&file, from, limit))?.ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))? };
        let mut local = 0usize;
        while let Some(newline) = data[local..].iter().position(|byte| *byte == b'\n').map(|at| at + local) {
            check(cancelled)?;
            let line = String::from_utf8_lossy(&data[local..newline]);
            if !line.is_empty() {
                let value = serde_json::from_str::<Value>(&line);
                match value.as_ref().map_err(|error| Error::Refused("event", error.to_string())).and_then(Event::from_value) {
                    Ok(event) => events.push(event),
                    Err(error) => {
                        let newer = value.ok().is_some_and(|value| value.is_object() && value.get("version").is_some_and(|version| version.is_number()));
                        return Err(Error::Corrupt { origin: origin.to_owned(), segment: store::segment_name(segment), byte: from + local as u64, reason: error.message(super::Language::En), newer });
                    }
                }
                ends.push(Cursor { segment, bytes: from + newline as u64 + 1 });
                if max_events.is_some_and(|limit| events.len() >= limit) { return Ok(Spans { events, ends, cursor: Cursor { segment, bytes: from + newline as u64 + 1 } }); }
            }
            local = newline + 1;
        }
        cursor = Cursor { segment, bytes: from + local as u64 };
        if segment < head.segment && local < data.len() { break; }
        if segment == last && last < head.segment { cursor = Cursor { segment: segment + 1, bytes: 0 }; }
    }
    Ok(Spans { events, ends, cursor })
}

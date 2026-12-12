//! 📥️ Loads and saves the state of a replica: the tables of `state.ckp` and the replay of `state.wal`, twin of `loadCheckpoint`, `replayLog`, `storeEntry`, `apply` and `checkpointOf` of the daemon. The directory table of `🎣️tiers` is carried as raw parts until it is ported.
//! @see ../../🟦️.ts

use crate::{folds::{Folds, Queue, DIRECTORY_BUCKETS}, path::{Book, BookError, Columns as BookColumns, PAGE_BYTES, index_realm}, table::{Columns, Table, TableError}};
use semio_framework_replica_state::{checkpoint::{self, Checkpoint, Part}, part_type, wal::{self, Entry, Family, Record, Verdict}, Error as StateError};
use std::{collections::BTreeMap, path::Path};

/// 📝️ Opaque named values the daemon keeps beside the tables.
pub type Memo = BTreeMap<String, Vec<u8>>;

/// 🗂️ The directory table parts, kept as the bytes the checkpoint stored.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Dirs { pub mtime: Vec<u8>, pub present: Vec<u8>, pub members: Vec<u8> }

/// 🗃️ Every table of one replica.
pub struct Tables { pub book: Book, pub files: Table, pub manifest: Table, pub queue: Queue, pub folds: Folds, pub dirs: Dirs }

impl Default for Tables {
    fn default() -> Self { Self { book: Book::new(), files: Table::new(true), manifest: Table::new(false), queue: Queue::default(), folds: Folds::default(), dirs: Dirs::default() } }
}

/// ☠️ Why the state cannot be loaded.
#[derive(Debug)]
pub enum LoadError { Corrupt(String), State(StateError), Table(TableError), Book(BookError) }

impl From<StateError> for LoadError { fn from(error: StateError) -> Self { LoadError::State(error) } }
impl From<TableError> for LoadError { fn from(error: TableError) -> Self { LoadError::Table(error) } }
impl From<BookError> for LoadError { fn from(error: BookError) -> Self { LoadError::Book(error) } }

fn corrupt<T>(what: &str) -> Result<T, LoadError> { Err(LoadError::Corrupt(what.to_owned())) }

/// ✍️ Applies one path record to the tables.
pub fn store_entry(tables: &mut Tables, family: Family, path: &str, entry: Option<&Entry>) -> Result<(), LoadError> {
    if family == Family::Files {
        let Some(entry) = entry else {
            if let Some(id) = tables.book.find(path) { tables.files.clear_id(&tables.book, id); tables.folds.remove(&tables.book, id); }
            return Ok(());
        };
        let id = tables.book.intern(path)?;
        tables.files.write(&mut tables.book, id, entry)?;
        if matches!(entry.operation, wal::Operation::Delete) || index_realm(path) { tables.folds.remove(&tables.book, id); } else { tables.folds.add(&tables.book, id); }
        return Ok(());
    }
    let id = tables.book.intern(path)?;
    let Some(entry) = entry else { tables.queue.remove_id(id); return Ok(()); };
    tables.manifest.write(&mut tables.book, id, entry)?;
    tables.queue.add_id(id);
    Ok(())
}

/// ✍️ Applies one log record.
pub fn apply(tables: &mut Tables, memo: &mut Memo, record: &Record) -> Result<(), LoadError> {
    match record {
        Record::Memo { name, value: None } => { memo.remove(name); Ok(()) }
        Record::Memo { name, value: Some(value) } => { memo.insert(name.clone(), value.clone()); Ok(()) }
        Record::Path { family, path, entry } => store_entry(tables, *family, path, entry.as_ref()),
    }
}

/// 📜️ What the log held after a replay: its size and its good prefix.
#[derive(Debug, PartialEq, Eq)]
pub struct Replayed { pub size: usize, pub good: usize }

/// 🔁️ Replays `state.wal` onto the tables of the checkpoint of `generation`: a log older than its checkpoint is ignored, a newer one is corruption.
pub fn replay_log(file: &Path, generation: u32, tables: &mut Tables, memo: &mut Memo) -> Result<Replayed, LoadError> {
    let Some((data, scan)) = wal::read(file)? else { return Ok(Replayed { size: 0, good: 0 }); };
    if scan.verdict == Verdict::Corrupt { return corrupt("log"); }
    match scan.generation { None => return Ok(Replayed { size: data.len(), good: 0 }), Some(found) if found < generation => return Ok(Replayed { size: data.len(), good: 0 }), Some(found) if found > generation => return corrupt("log generation"), _ => {} }
    for payload in &scan.payloads { for record in wal::decode(payload)? { apply(tables, memo, &record)?; } }
    Ok(Replayed { size: data.len(), good: scan.good })
}

/// 🛟️ Replays the logs that extend the previous checkpoint of `generation`: `state.wal.prev` (generation G) and then `state.wal` (generation G, or G+1 after a rotation); a log of another generation is ignored and nothing after a torn log is applied (twin of `replayPrevious`).
pub fn replay_previous(previous: &Path, newest: &Path, generation: u32, tables: &mut Tables, memo: &mut Memo) -> Result<(), LoadError> {
    let mut complete = true;
    for (file, is_previous) in [(previous, true), (newest, false)] {
        let Some((_, scan)) = wal::read(file)? else { continue };
        if scan.verdict == Verdict::Corrupt { return corrupt("log"); }
        let wanted = if is_previous || scan.generation == Some(generation) { generation } else { generation + 1 };
        if scan.generation != Some(wanted) || !complete { continue; }
        for payload in &scan.payloads { for record in wal::decode(payload)? { apply(tables, memo, &record)?; } }
        if scan.verdict == Verdict::Torn { complete = false; }
    }
    Ok(())
}

fn floats(bytes: &[u8]) -> Vec<f64> { bytes.chunks_exact(8).map(|chunk| f64::from_le_bytes(chunk.try_into().expect("eight bytes"))).collect() }
fn words(bytes: &[u8]) -> Vec<u32> { bytes.chunks_exact(4).map(|chunk| u32::from_le_bytes(chunk.try_into().expect("four bytes"))).collect() }
fn signed(bytes: &[u8]) -> Vec<i32> { bytes.chunks_exact(4).map(|chunk| i32::from_le_bytes(chunk.try_into().expect("four bytes"))).collect() }
fn halves(bytes: &[u8]) -> Vec<u16> { bytes.chunks_exact(2).map(|chunk| u16::from_le_bytes(chunk.try_into().expect("two bytes"))).collect() }

fn targets_of(bytes: &[u8], into: &mut BTreeMap<u32, String>) -> Result<(), LoadError> {
    let mut position = 0;
    while position < bytes.len() {
        let head = bytes.get(position..position + 8).ok_or_else(|| LoadError::Corrupt("targets".into()))?;
        let (id, length) = (u32::from_le_bytes(head[..4].try_into().expect("four")), u32::from_le_bytes(head[4..].try_into().expect("four")) as usize);
        let text = bytes.get(position + 8..position + 8 + length).ok_or_else(|| LoadError::Corrupt("targets".into()))?;
        into.insert(id, String::from_utf8(text.to_vec()).map_err(|_| LoadError::Corrupt("targets".into()))?);
        position += 8 + length;
    }
    Ok(())
}

fn targets_blob(targets: impl IntoIterator<Item = (u32, String)>) -> Vec<u8> {
    let mut out = Vec::new();
    for (id, target) in targets { out.extend_from_slice(&id.to_le_bytes()); out.extend_from_slice(&(target.len() as u32).to_le_bytes()); out.extend_from_slice(target.as_bytes()); }
    out
}

/// 📸️ What `load_checkpoint` found.
pub struct Loaded { pub generation: u32, pub bytes: u64 }

/// 📸️ Reads `state.ckp` into `tables` and `memo`; `Ok(None)` when no checkpoint exists.
pub fn load_checkpoint(file: &Path, tables: &mut Tables, memo: &mut Memo) -> Result<Option<Loaded>, LoadError> {
    let Some((header, parts)) = checkpoint::read_checkpoint(file, &|name| name.starts_with("memo:") || part_type(name).is_some())? else { return Ok(None); };
    let mut raw: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (name, bytes) in parts {
        if let Some(memo_name) = name.strip_prefix("memo:") { memo.insert(memo_name.to_owned(), bytes); continue; }
        let width = semio_framework_replica_state::part_width(part_type(&name).unwrap_or("u8"));
        if bytes.len() % width != 0 { return corrupt(&format!("part {name}")); }
        raw.insert(name, bytes);
    }
    let get = |name: &str| raw.get(name).map(Vec::as_slice).ok_or_else(|| LoadError::Corrupt(format!("missing part {name}")));
    let rows = |name: &str, width: usize, stride: usize| get(name).map(|bytes| bytes.len() / width / stride);
    let meta = floats(get("meta")?);
    if meta.len() < 3 || rows("folds.dirs", 4, 1)? % 2 != 0 { return corrupt("meta"); }
    let (file_rows, queued, paths) = (meta[2] as usize, rows("queue.ids", 4, 1)?, header.paths as usize);
    for (names, wanted, width, stride) in [
        (&["book.starts"][..], paths, 8, 1), (&["book.lengths"][..], paths, 2, 1), (&["book.hashes", "book.folded"][..], paths, 4, 1),
        (&["files.flags"][..], file_rows, 1, 1), (&["files.ms", "files.bytes", "files.mtime", "files.seen"][..], file_rows, 8, 1), (&["files.counter"][..], file_rows, 4, 1), (&["files.origin"][..], file_rows, 2, 1), (&["files.sha"][..], file_rows, 1, 32),
        (&["queue.flags"][..], queued, 1, 1), (&["queue.ms", "queue.bytes"][..], queued, 8, 1), (&["queue.counter"][..], queued, 4, 1), (&["queue.origin"][..], queued, 2, 1), (&["queue.sha"][..], queued, 1, 32),
    ] {
        for name in names { if rows(name, width, stride)? != wanted { return corrupt(&format!("rows of {name}")); } }
    }
    if file_rows > paths || queued > paths { return corrupt("row counts"); }
    let pages_raw = get("book.pages")?;
    let mut pages: Vec<Vec<u8>> = pages_raw.chunks(PAGE_BYTES).map(|chunk| { let mut page = chunk.to_vec(); page.resize(PAGE_BYTES, 0); page }).collect();
    let used = if pages.is_empty() { PAGE_BYTES } else { pages_raw.len() - (pages.len() - 1) * PAGE_BYTES };
    let origins = String::from_utf8(get("origins")?.to_vec()).map_err(|_| LoadError::Corrupt("origins".into()))?;
    tables.book.adopt(BookColumns { starts: floats(get("book.starts")?), lengths: halves(get("book.lengths")?), hashes: words(get("book.hashes")?), folded: words(get("book.folded")?), pages: std::mem::take(&mut pages), used }, header.paths, if origins.is_empty() { Vec::new() } else { origins.split('\n').map(str::to_owned).collect() });
    let column = |table: &str| -> Result<Columns, LoadError> { Ok(Columns { flags: get(&format!("{table}.flags"))?.to_vec(), ms: floats(get(&format!("{table}.ms"))?), counter: words(get(&format!("{table}.counter"))?), origin: halves(get(&format!("{table}.origin"))?), bytes: floats(get(&format!("{table}.bytes"))?), sha: get(&format!("{table}.sha"))?.to_vec(), mtime: Vec::new(), seen: Vec::new() }) };
    let mut files = column("files")?;
    files.mtime = floats(get("files.mtime")?);
    files.seen = floats(get("files.seen")?);
    let fold: [u8; 32] = get("fold")?.try_into().map_err(|_| LoadError::Corrupt("fold".into()))?;
    let mut file_targets = BTreeMap::new();
    targets_of(get("files.targets")?, &mut file_targets)?;
    tables.files.adopt(&tables.book, files, file_targets, fold, meta[0] as i64);
    let ids = signed(get("queue.ids")?);
    if ids.iter().any(|id| *id < 0 || *id as usize >= paths) { return corrupt("queue.ids"); }
    tables.manifest.reserve(tables.files.flags.len());
    tables.manifest.adopt_rows(&ids, &column("queue")?);
    targets_of(get("queue.targets")?, &mut tables.manifest.targets)?;
    tables.queue.reserve(ids.iter().map(|id| *id as usize + 1).max().unwrap_or(0));
    for id in &ids { tables.queue.add_id(*id as u32); }
    let dense = |name: &str| -> Result<Vec<i32>, LoadError> {
        let (mut out, pairs) = (vec![0i32; DIRECTORY_BUCKETS], signed(get(name)?));
        for pair in pairs.chunks_exact(2) { if pair[0] < 0 || pair[0] as usize >= DIRECTORY_BUCKETS { return corrupt("folds"); } out[pair[0] as usize] = pair[1]; }
        Ok(out)
    };
    tables.folds.slots = signed(get("folds.slots")?);
    tables.folds.used = meta[1] as usize;
    tables.folds.dirs = dense("folds.dirs")?;
    tables.folds.parents = dense("folds.parents")?;
    tables.folds.revision += 1;
    if rows("dirs.present", 1, 1)? != rows("dirs.mtime", 8, 1)? { return corrupt("rows of dirs.present"); }
    tables.dirs = Dirs { mtime: get("dirs.mtime")?.to_vec(), present: get("dirs.present")?.to_vec(), members: get("dirs.members")?.to_vec() };
    Ok(Some(Loaded { generation: header.generation, bytes: 96 + header.payload_bytes }))
}

fn bytes_of<T: Copy>(values: &[T], encode: impl Fn(&T) -> Vec<u8>) -> Vec<u8> { values.iter().flat_map(encode).collect() }
fn f64_bytes(values: &[f64]) -> Vec<u8> { bytes_of(values, |value| value.to_le_bytes().to_vec()) }
fn u32_bytes(values: &[u32]) -> Vec<u8> { bytes_of(values, |value| value.to_le_bytes().to_vec()) }
fn u16_bytes(values: &[u16]) -> Vec<u8> { bytes_of(values, |value| value.to_le_bytes().to_vec()) }
fn i32_bytes(values: &[i32]) -> Vec<u8> { bytes_of(values, |value| value.to_le_bytes().to_vec()) }

fn sparse(dirs: &[i32]) -> Vec<i32> { dirs.iter().enumerate().filter(|(_, value)| **value != 0).flat_map(|(index, value)| [index as i32, *value]).collect() }

/// 📸️ The checkpoint of the whole local state at `generation`.
pub fn checkpoint_of(tables: &Tables, memo: &Memo, generation: u32) -> Checkpoint {
    let (book, files, manifest) = (&tables.book, &tables.files, &tables.manifest);
    let rows = files.flags.len().min(book.count as usize);
    let ids = tables.queue.held_snapshot();
    let held = files.columns(rows);
    let (mut flags, mut ms, mut counter, mut origin, mut bytes, mut sha, mut targets) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for id in &ids {
        let at = *id as usize;
        flags.push(manifest.flags[at]); ms.push(manifest.ms[at]); counter.push(manifest.counter[at]); origin.push(manifest.origin[at]); bytes.push(manifest.bytes[at]);
        sha.extend_from_slice(&manifest.sha[at * 32..at * 32 + 32]);
        if let Some(target) = manifest.targets.get(&(*id as u32)) { targets.push((*id as u32, target.clone())); }
    }
    let part = |name: &str, bytes: Vec<Vec<u8>>| Part { name: name.to_owned(), bytes };
    let one = |name: &str, bytes: Vec<u8>| part(name, vec![bytes]);
    let last = book.pages.len().checked_sub(1);
    let mut pages: Vec<Vec<u8>> = book.pages.iter().take(last.unwrap_or(0)).cloned().collect();
    if let Some(last) = last { pages.push(book.pages[last][..book.used].to_vec()); }
    let mut parts = vec![
        one("meta", f64_bytes(&[files.shared as f64, tables.folds.used as f64, rows as f64, 0.0])), one("origins", book.origins.join("\n").into_bytes()), one("fold", files.fold.to_vec()),
        one("book.starts", f64_bytes(&book.starts)), one("book.lengths", u16_bytes(&book.lengths)), one("book.hashes", u32_bytes(&book.hashes)), one("book.folded", u32_bytes(&book.folded)), part("book.pages", pages),
        one("files.flags", held.flags), one("files.ms", f64_bytes(&held.ms)), one("files.counter", u32_bytes(&held.counter)), one("files.origin", u16_bytes(&held.origin)), one("files.bytes", f64_bytes(&held.bytes)), one("files.sha", held.sha), one("files.mtime", f64_bytes(&held.mtime)), one("files.seen", f64_bytes(&held.seen)), one("files.targets", targets_blob(files.targets.clone())),
        one("queue.ids", i32_bytes(&ids)), one("queue.flags", flags), one("queue.ms", f64_bytes(&ms)), one("queue.counter", u32_bytes(&counter)), one("queue.origin", u16_bytes(&origin)), one("queue.bytes", f64_bytes(&bytes)), one("queue.sha", sha), one("queue.targets", targets_blob(targets)),
        one("folds.slots", i32_bytes(&tables.folds.slots)), one("folds.dirs", i32_bytes(&sparse(&tables.folds.dirs))), one("folds.parents", i32_bytes(&sparse(&tables.folds.parents))),
        one("dirs.mtime", tables.dirs.mtime.clone()), one("dirs.present", tables.dirs.present.clone()), one("dirs.members", tables.dirs.members.clone()),
    ];
    parts.extend(memo.iter().map(|(name, value)| one(&format!("memo:{name}"), value.clone())));
    Checkpoint { generation, paths: book.count, files: files.size as u32, queue: ids.len() as u32, parts }
}

/// 🪦️ The live mask of the path book: 1 for every id a file row, a manifest row, a queue entry or a case fold holds.
pub fn book_live(tables: &Tables) -> Vec<u8> {
    let mut keep = vec![0u8; tables.book.count as usize];
    tables.files.mark_live(&mut keep); tables.manifest.mark_live(&mut keep); tables.queue.mark_live(&mut keep); tables.folds.mark_live(&mut keep);
    keep
}

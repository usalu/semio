//! 🗂️ A table of path ids to manifest entries stored as typed columns (hlc as milliseconds, counter and origin index, sha256 as 32 raw bytes, sizes and times as numbers) with an incremental digest of the shared files; twin of `CompactTableV1`. The path book is passed to every call that needs a name or an origin.
//! @see ../🟦️.ts

use crate::{directories::FoldedDirectories, path::{Book, BookError}, terms::{bucket_of, buckets_hex, digest_hex, empty_buckets, fold_bucket, fold_term, manifest_term}};
use semio_framework_hash::hex_lower;
use semio_framework_replica_state::wal::{Entry, Operation};
use std::collections::BTreeMap;

/// ⏳️ A file seen less than this long after its modification may still change in the same clock tick.
pub const RACY_MILLISECONDS: f64 = 2000.0;

/// ☠️ Why a row cannot be written.
#[derive(Debug, PartialEq, Eq)]
pub enum TableError { Hlc(String), Link, Remap, Book(BookError) }

impl From<BookError> for TableError { fn from(error: BookError) -> Self { TableError::Book(error) } }

/// 🔤️ The operation of a live row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op { Put, Delete, Link }

/// 📊️ The columns of a table, owned.
#[derive(Default)]
pub struct Columns { pub flags: Vec<u8>, pub ms: Vec<f64>, pub counter: Vec<u32>, pub origin: Vec<u16>, pub bytes: Vec<f64>, pub sha: Vec<u8>, pub mtime: Vec<f64>, pub seen: Vec<f64> }

/// 🗂️ The table.
pub struct Table {
    pub flags: Vec<u8>,
    pub ms: Vec<f64>,
    pub counter: Vec<u32>,
    pub origin: Vec<u16>,
    pub bytes: Vec<f64>,
    pub sha: Vec<u8>,
    pub mtime: Vec<f64>,
    pub seen: Vec<f64>,
    pub targets: BTreeMap<u32, String>,
    pub directories: FoldedDirectories,
    pub size: usize,
    pub fold: [u8; 32],
    pub buckets: Vec<u8>,
    pub shared: i64,
    pub writes: u64,
    pub local: bool,
}

fn parse_hlc(hlc: &str) -> Option<(f64, u32)> {
    let bytes = hlc.as_bytes();
    if bytes.len() < 22 || bytes[13] != b'-' || bytes[20] != b'-' { return None; }
    let digits = |range: std::ops::Range<usize>| bytes[range].iter().try_fold(0u64, |value, byte| byte.is_ascii_digit().then(|| value * 10 + u64::from(byte - b'0')));
    Some((digits(0..13)? as f64, digits(14..20)? as u32))
}

impl Table {
    /// 🆕 An empty table; `local` tables keep modification times, the digest and the buckets.
    pub fn new(local: bool) -> Self {
        Self { flags: Vec::new(), ms: Vec::new(), counter: Vec::new(), origin: Vec::new(), bytes: Vec::new(), sha: Vec::new(), mtime: Vec::new(), seen: Vec::new(), targets: BTreeMap::new(), directories: FoldedDirectories::default(), size: 0, fold: [0; 32], buckets: empty_buckets(), shared: 0, writes: 0, local }
    }

    fn term(&self, book: &Book, id: u32) -> Option<[u8; 32]> {
        if !self.local || !self.live(id) { return None; }
        let operation = self.operation_at(id)?;
        let (name, value) = match operation { Op::Put => ("put", self.sha_at(id)), Op::Link => ("link", self.targets.get(&id).cloned().unwrap_or_default()), Op::Delete => ("delete", String::new()) };
        manifest_term(&book.name(id), name, &value)
    }

    fn swap(&mut self, book: &Book, before: Option<[u8; 32]>, after: Option<[u8; 32]>, id: u32) {
        if before.is_none() && after.is_none() { return; }
        let bucket = bucket_of(&book.name(id));
        if let Some(term) = before { fold_term(&mut self.fold, &term); fold_bucket(&mut self.buckets, bucket, &term); self.shared -= 1; }
        if let Some(term) = after { fold_term(&mut self.fold, &term); fold_bucket(&mut self.buckets, bucket, &term); self.shared += 1; }
    }

    /// 🔢️ Whether the row counts for the folded directory filter: live and no delete.
    pub fn counted(&self, id: u32) -> bool { let flag = self.flags[id as usize]; flag & 1 == 1 && flag & 6 != 4 }

    fn recount(&mut self, book: &Book, id: u32, was: bool) {
        if self.directories.ready && was != self.counted(id) { self.directories.note_id(book, id, if was { -1 } else { 1 }); }
    }

    /// 🪣️ How many live entries that are no delete lie below the directory with the folded name `key`, counted on the first question and kept by every write after it.
    pub fn folded_below(&mut self, book: &Book, key: &str) -> i32 {
        if !self.directories.ready {
            self.directories.begin();
            for id in 0..self.flags.len() as u32 { if self.counted(id) { self.directories.note_id(book, id, 1); } }
        }
        self.directories.count(key)
    }

    /// 🧮️ The order-independent digest of the shared files, kept incrementally.
    pub fn manifest_hex(&self) -> String { digest_hex(&self.fold) }

    /// 🪣️ The same digest split into 256 buckets by path.
    pub fn buckets_hex(&self) -> String { buckets_hex(&self.buckets) }

    fn grow(&mut self, need: usize, exact: Option<usize>) {
        if need <= self.flags.len() { return; }
        let length = exact.unwrap_or_else(|| need.max(self.flags.len() * 3 / 2 + 1).max(1024));
        self.flags.resize(length, 0); self.ms.resize(length, 0.0); self.counter.resize(length, 0); self.origin.resize(length, 0); self.bytes.resize(length, 0.0); self.sha.resize(length * 32, 0);
        if self.local { self.mtime.resize(length, 0.0); self.seen.resize(length, 0.0); }
    }

    /// 📏️ Makes room for `count` rows.
    pub fn reserve(&mut self, count: usize) { self.grow(count, Some(count)); }

    /// ✅ Whether `id` holds a live row.
    pub fn live(&self, id: u32) -> bool { (id as usize) < self.flags.len() && self.flags[id as usize] & 1 == 1 }

    /// 🔤️ The operation of a live row.
    pub fn operation_at(&self, id: u32) -> Option<Op> {
        if !self.live(id) { return None; }
        Some(match (self.flags[id as usize] >> 1) & 3 { 1 => Op::Put, 2 => Op::Delete, _ => Op::Link })
    }

    /// ⚙️ Whether the row is an executable file.
    pub fn executable_at(&self, id: u32) -> bool { self.flags[id as usize] & 8 != 0 }

    /// ⏳️ Whether the row was seen too soon after its modification to trust its times.
    pub fn racy_at(&self, id: u32) -> bool { self.flags[id as usize] & 16 == 0 || self.seen[id as usize] - self.mtime[id as usize] < RACY_MILLISECONDS }

    /// 🕰️ The hybrid logical clock of a row.
    pub fn hlc_at(&self, book: &Book, id: u32) -> String { format!("{:013}-{:06}-{}", self.ms[id as usize] as u64, self.counter[id as usize], book.origins[self.origin[id as usize] as usize]) }

    /// 🕰️ Whether two rows carry the same clock.
    pub fn same_hlc_as(&self, other: &Table, id: u32) -> bool { let at = id as usize; self.ms[at] == other.ms[at] && self.counter[at] == other.counter[at] && self.origin[at] == other.origin[at] }

    fn raw_sha(&self, id: u32) -> &[u8] { &self.sha[id as usize * 32..id as usize * 32 + 32] }

    /// 🔐️ The sha256 of a row as hex.
    pub fn sha_at(&self, id: u32) -> String { hex_lower(self.raw_sha(id)) }

    /// 🔐️ Whether the sha256 of a row equals `hex` (either case).
    pub fn sha_is(&self, id: u32, hex: &str) -> bool { hex.len() == 64 && self.sha_at(id).eq_ignore_ascii_case(hex) }

    /// 🫗️ The lowest live `put` id of each content hash of `wanted` that `accept` admits, in one pass over the hash column.
    pub fn holders_of<'a>(&self, wanted: impl IntoIterator<Item = &'a str>, accept: &dyn Fn(u32) -> bool) -> std::collections::HashMap<String, u32> {
        let mut keys: std::collections::HashMap<u32, Vec<(String, [u8; 32])>> = std::collections::HashMap::new();
        let mut found = std::collections::HashMap::new();
        let mut open = 0;
        for hex in wanted {
            let Some(bytes) = sha_bytes(hex) else { continue; };
            let key = u32::from_le_bytes(bytes[..4].try_into().expect("four bytes"));
            let list = keys.entry(key).or_default();
            if list.iter().any(|item| item.0 == hex) { continue; }
            list.push((hex.to_owned(), bytes));
            open += 1;
        }
        for id in 0..self.flags.len() as u32 {
            if open == 0 { break; }
            if self.flags[id as usize] & 7 != 3 { continue; }
            let sha = self.raw_sha(id);
            let Some(list) = keys.get(&u32::from_le_bytes(sha[..4].try_into().expect("four bytes"))) else { continue; };
            for (hex, bytes) in list {
                if !found.contains_key(hex) && sha == bytes && accept(id) { found.insert(hex.clone(), id); open -= 1; }
            }
        }
        found
    }

    /// 🧾️ The entry of a live row.
    pub fn entry_at(&self, book: &Book, id: u32) -> Entry {
        let at = id as usize;
        let operation = match (self.flags[at] >> 1) & 3 {
            1 => Operation::Put { sha256: self.raw_sha(id).try_into().expect("32 bytes"), bytes: self.bytes[at], executable: self.flags[at] & 8 != 0 },
            3 => Operation::Link { target: self.targets.get(&id).cloned().unwrap_or_default() },
            _ => Operation::Delete,
        };
        let local = self.local;
        Entry { hlc: self.hlc_at(book, id), operation, mtime_ms: local.then(|| self.mtime[at]), seen_ms: (local && self.flags[at] & 16 != 0).then(|| self.seen[at]), unverified: local && self.flags[at] & 32 == 0 }
    }

    /// ✍️ Writes the entry of a path id.
    pub fn write(&mut self, book: &mut Book, id: u32, entry: &Entry) -> Result<(), TableError> {
        self.writes += 1;
        self.grow(id as usize + 1, None);
        let (before, was) = (self.term(book, id), self.counted(id));
        let (ms, counter) = parse_hlc(&entry.hlc).ok_or_else(|| TableError::Hlc(entry.hlc.clone()))?;
        let origin = book.origin_of(&entry.hlc)?;
        let at = id as usize;
        let mut flag = 1u8;
        match &entry.operation {
            Operation::Put { sha256, bytes, executable } => {
                self.sha[at * 32..at * 32 + 32].copy_from_slice(sha256);
                self.bytes[at] = *bytes; self.targets.remove(&id);
                flag |= 2 | if *executable { 8 } else { 0 };
            }
            Operation::Link { target } => {
                if target.is_empty() { return Err(TableError::Link); }
                self.targets.insert(id, target.clone()); self.bytes[at] = 0.0; flag |= 6;
            }
            Operation::Delete => { self.targets.remove(&id); self.bytes[at] = 0.0; flag |= 4; }
        }
        if self.local {
            self.mtime[at] = entry.mtime_ms.unwrap_or(0.0);
            if let Some(seen) = entry.seen_ms { flag |= 16; self.seen[at] = seen; }
            if !entry.unverified { flag |= 32; }
        }
        if !self.live(id) { self.size += 1; }
        self.flags[at] = flag; self.ms[at] = ms; self.counter[at] = counter; self.origin[at] = origin;
        if self.local { let after = self.term(book, id); self.swap(book, before, after, id); self.recount(book, id, was); }
        Ok(())
    }

    /// 📋️ Copies the row `id` of another table.
    pub fn copy_row(&mut self, book: &Book, from: &Table, id: u32) {
        self.grow(id as usize + 1, None);
        let (before, was, at) = (self.term(book, id), self.counted(id), id as usize);
        if !self.live(id) { self.size += 1; }
        self.flags[at] = (from.flags[at] & !48) | if self.local && from.local { from.flags[at] & 48 } else { 0 };
        self.ms[at] = from.ms[at]; self.counter[at] = from.counter[at]; self.origin[at] = from.origin[at]; self.bytes[at] = from.bytes[at];
        self.sha[at * 32..at * 32 + 32].copy_from_slice(&from.sha[at * 32..at * 32 + 32]);
        match from.targets.get(&id) { Some(target) => { self.targets.insert(id, target.clone()); } None => { self.targets.remove(&id); } }
        if self.local && from.local { self.mtime[at] = from.mtime[at]; self.seen[at] = from.seen[at]; }
        if self.local { let after = self.term(book, id); self.swap(book, before, after, id); self.recount(book, id, was); }
    }

    /// 🗑️ Clears the row of `id`; `false` when it was not live.
    pub fn clear_id(&mut self, book: &Book, id: u32) -> bool {
        if !self.live(id) { return false; }
        self.writes += 1;
        let (before, was) = (self.term(book, id), self.counted(id));
        self.flags[id as usize] = 0; self.targets.remove(&id); self.size -= 1;
        self.swap(book, before, None, id);
        self.recount(book, id, was);
        true
    }

    /// 📊️ The columns of the first `rows` ids.
    pub fn columns(&self, rows: usize) -> Columns {
        let local = if self.local { rows } else { 0 };
        Columns { flags: self.flags[..rows].to_vec(), ms: self.ms[..rows].to_vec(), counter: self.counter[..rows].to_vec(), origin: self.origin[..rows].to_vec(), bytes: self.bytes[..rows].to_vec(), sha: self.sha[..rows * 32].to_vec(), mtime: self.mtime[..local].to_vec(), seen: self.seen[..local].to_vec() }
    }

    /// 📥️ Replaces the columns and the link targets by saved ones and rebuilds the size and the buckets (the targets first: a link term needs its target).
    pub fn adopt(&mut self, book: &Book, columns: Columns, targets: BTreeMap<u32, String>, fold: [u8; 32], shared: i64) {
        self.writes += 1;
        self.directories.reset();
        self.flags = columns.flags; self.ms = columns.ms; self.counter = columns.counter; self.origin = columns.origin; self.bytes = columns.bytes; self.sha = columns.sha; self.mtime = columns.mtime; self.seen = columns.seen;
        self.size = self.flags.iter().map(|flag| usize::from(flag & 1)).sum();
        self.targets = targets;
        self.fold = fold; self.shared = shared;
        self.buckets = empty_buckets();
        if self.local {
            for id in 0..self.flags.len() as u32 { if let Some(term) = self.term(book, id) { fold_bucket(&mut self.buckets, bucket_of(&book.name(id)), &term); } }
        }
    }

    /// 📥️ Writes saved rows to the given ids.
    pub fn adopt_rows(&mut self, ids: &[i32], columns: &Columns) {
        self.writes += 1;
        self.grow(ids.iter().map(|id| *id as usize + 1).max().unwrap_or(0), None);
        for (row, id) in ids.iter().enumerate() {
            let (id, at) = (*id as u32, *id as usize);
            if !self.live(id) { self.size += 1; }
            self.flags[at] = columns.flags[row]; self.ms[at] = columns.ms[row]; self.counter[at] = columns.counter[row]; self.origin[at] = columns.origin[row]; self.bytes[at] = columns.bytes[row];
            self.sha[at * 32..at * 32 + 32].copy_from_slice(&columns.sha[row * 32..row * 32 + 32]);
        }
    }

    /// 🪞️ Mirrors the live rows of `from` except those `skip` names.
    pub fn mirror(&mut self, from: &Table, skip: &dyn Fn(u32) -> bool) {
        self.writes += 1;
        let rows = from.flags.len();
        self.grow(rows, None);
        for id in 0..self.flags.len() as u32 {
            if skip(id) { continue; }
            let at = id as usize;
            if at >= rows || from.flags[at] & 1 == 0 {
                if self.flags[at] & 1 == 1 { self.flags[at] = 0; self.targets.remove(&id); self.size -= 1; }
                continue;
            }
            if self.flags[at] & 1 == 0 { self.size += 1; }
            self.flags[at] = from.flags[at] & !48; self.ms[at] = from.ms[at]; self.counter[at] = from.counter[at]; self.origin[at] = from.origin[at]; self.bytes[at] = from.bytes[at];
            self.sha[at * 32..at * 32 + 32].copy_from_slice(&from.sha[at * 32..at * 32 + 32]);
            match from.targets.get(&id) { Some(target) => { self.targets.insert(id, target.clone()); } None => { self.targets.remove(&id); } }
        }
    }

    /// 🪦️ Marks the ids of the live rows in `keep`.
    pub fn mark_live(&self, keep: &mut [u8]) { for (id, flag) in self.flags.iter().enumerate() { if flag & 1 == 1 { keep[id] = 1; } } }

    /// 🗜️ Moves every row to the id `map` gives it after `Book::compact`, for `rows` ids; a live row must map to an id.
    pub fn remap(&mut self, map: &[i32], rows: usize) -> Result<(), TableError> {
        self.writes += 1;
        let mut next = Columns { flags: vec![0; rows], ms: vec![0.0; rows], counter: vec![0; rows], origin: vec![0; rows], bytes: vec![0.0; rows], sha: vec![0; rows * 32], mtime: vec![0.0; if self.local { rows } else { 0 }], seen: vec![0.0; if self.local { rows } else { 0 }] };
        for id in 0..self.flags.len() {
            if self.flags[id] & 1 == 0 { continue; }
            let to = *map.get(id).filter(|to| **to >= 0).ok_or(TableError::Remap)? as usize;
            next.flags[to] = self.flags[id]; next.ms[to] = self.ms[id]; next.counter[to] = self.counter[id]; next.origin[to] = self.origin[id]; next.bytes[to] = self.bytes[id];
            next.sha[to * 32..to * 32 + 32].copy_from_slice(&self.sha[id * 32..id * 32 + 32]);
            if self.local { next.mtime[to] = self.mtime[id]; next.seen[to] = self.seen[id]; }
        }
        let targets = std::mem::take(&mut self.targets);
        self.flags = next.flags; self.ms = next.ms; self.counter = next.counter; self.origin = next.origin; self.bytes = next.bytes; self.sha = next.sha; self.mtime = next.mtime; self.seen = next.seen;
        for (id, target) in targets {
            let to = map.get(id as usize).copied().unwrap_or(-1);
            if to >= 0 && self.live(to as u32) { self.targets.insert(to as u32, target); }
        }
        Ok(())
    }

    /// 🧹️ Empties the table.
    pub fn clear(&mut self) {
        self.writes += 1;
        self.directories.reset();
        self.flags.fill(0); self.targets.clear(); self.size = 0; self.fold = [0; 32]; self.buckets = empty_buckets(); self.shared = 0;
    }

    /// 🔎️ The live entry of a path.
    pub fn get(&self, book: &Book, path: &str) -> Option<Entry> { book.find(path).filter(|id| self.live(*id)).map(|id| self.entry_at(book, id)) }

    /// ✍️ Interns a path and writes its entry.
    pub fn set(&mut self, book: &mut Book, path: &str, entry: &Entry) -> Result<(), TableError> { let id = book.intern(path)?; self.write(book, id, entry) }

    /// 🗑️ Deletes the entry of a path.
    pub fn delete(&mut self, book: &Book, path: &str) -> bool { book.find(path).is_some_and(|id| self.clear_id(book, id)) }

    /// 🔢️ The ids of the live rows, ascending.
    pub fn ids(&self) -> Vec<u32> { (0..self.flags.len() as u32).filter(|id| self.flags[*id as usize] & 1 == 1).collect() }

    /// 🔢️ How many live rows carry `operation`.
    pub fn count(&self, operation: Op) -> usize { self.ids().into_iter().filter(|id| self.operation_at(*id) == Some(operation)).count() }
}

fn sha_bytes(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) { return None; }
    let mut bytes = [0u8; 32];
    for (index, pair) in hex.as_bytes().chunks(2).enumerate() { bytes[index] = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?; }
    Some(bytes)
}

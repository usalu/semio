//! 📇️ The path table of one replica: every path ever seen gets one small integer id and all tables store their columns by that id. The paths live as UTF-8 in 1 MiB pages behind an open-addressing hash table of ids; twin of `ReplicaBookV1`.
//! @see ../🟦️.ts

use semio_framework_replica_boundary::fold::fold_name;
use std::collections::HashMap;

/// 📏️ The bytes of one page.
pub const PAGE_BYTES: usize = 1 << 20;

/// ☠️ Why a path or an origin cannot enter the book.
#[derive(Debug, PartialEq, Eq)]
pub enum BookError { Path, Origins }

/// 🔢️ The 32-bit FNV-1a hash over bytes.
pub fn fnv(bytes: &[u8]) -> u32 { bytes.iter().fold(2166136261u32, |hash, byte| (hash ^ u32::from(*byte)).wrapping_mul(16777619)) }

/// 🔢️ The 32-bit FNV-1a hash over the UTF-16 code units of a text (`hashText`).
pub fn hash_text(text: &str) -> u32 { text.encode_utf16().fold(2166136261u32, |hash, unit| (hash ^ u32::from(unit)).wrapping_mul(16777619)) }

const BASE: &str = ".cache/f/index-base";
const ENTRIES: &str = ".cache/f/index/";
const PACKS: &str = ".git/objects/pack/";

/// 🧭 Tells whether a replica path belongs to the virtual index realm.
pub fn index_realm(path: &str) -> bool { path == BASE || path.starts_with(ENTRIES) }

/// 🪜️ Directory paths prepared for `Book::below`: their UTF-8 bytes by FNV-1a hash, and whether the root is one of them.
pub struct Prefixes { hashes: HashMap<u32, Vec<Vec<u8>>>, root: bool }

/// 📇️ The path book.
pub struct Book {
    pub origins: Vec<String>,
    origin_ids: HashMap<String, u16>,
    last_origin: Option<u16>,
    pub count: u32,
    pub pages: Vec<Vec<u8>>,
    pub used: usize,
    pub starts: Vec<f64>,
    pub lengths: Vec<u16>,
    pub hashes: Vec<u32>,
    pub folded: Vec<u32>,
    slots: Vec<i32>,
    stage: Vec<u32>,
    pack_indexes: Vec<u32>,
}

impl Default for Book { fn default() -> Self { Self::new() } }

impl Book {
    /// 🆕 An empty book.
    pub fn new() -> Self {
        Self { origins: Vec::new(), origin_ids: HashMap::new(), last_origin: None, count: 0, pages: Vec::new(), used: PAGE_BYTES, starts: Vec::new(), lengths: Vec::new(), hashes: Vec::new(), folded: Vec::new(), slots: vec![0; 2048], stage: Vec::new(), pack_indexes: Vec::new() }
    }

    fn sparse(&mut self, id: u32, path: &str) {
        if index_realm(path) { self.stage.push(id); }
        if path.starts_with(PACKS) && path.ends_with(".idx") { self.pack_indexes.push(id); }
    }

    fn matches(&self, id: u32, bytes: &[u8]) -> bool {
        usize::from(self.lengths[id as usize]) == bytes.len() && self.bytes(id) == bytes
    }

    /// 📄️ The UTF-8 bytes of the path of `id`.
    pub fn bytes(&self, id: u32) -> &[u8] {
        let start = self.starts[id as usize] as usize;
        let (page, from) = (start / PAGE_BYTES, start % PAGE_BYTES);
        &self.pages[page][from..from + usize::from(self.lengths[id as usize])]
    }

    /// 📄️ The path of `id`.
    pub fn name(&self, id: u32) -> String { String::from_utf8_lossy(self.bytes(id)).into_owned() }

    fn locate(&self, hash: u32, bytes: &[u8]) -> usize {
        let mask = self.slots.len() - 1;
        let mut slot = hash as usize & mask;
        loop {
            let held = self.slots[slot];
            if held == 0 { return slot; }
            let id = (held - 1) as u32;
            if self.hashes[id as usize] == hash && self.matches(id, bytes) { return slot; }
            slot = (slot + 1) & mask;
        }
    }

    /// 🔎️ The id of a known path.
    pub fn find(&self, path: &str) -> Option<u32> {
        let bytes = path.as_bytes();
        let held = self.slots[self.locate(fnv(bytes), bytes)];
        (held != 0).then(|| (held - 1) as u32)
    }

    /// ➕️ The id of a path, interned on first sight.
    pub fn intern(&mut self, path: &str) -> Result<u32, BookError> {
        let bytes = path.as_bytes();
        let hash = fnv(bytes);
        let slot = self.locate(hash, bytes);
        if self.slots[slot] != 0 { return Ok((self.slots[slot] - 1) as u32); }
        if bytes.len() >= PAGE_BYTES || bytes.len() > usize::from(u16::MAX) { return Err(BookError::Path); }
        let id = self.count;
        if self.pages.is_empty() || self.used + bytes.len() > PAGE_BYTES { self.pages.push(vec![0; PAGE_BYTES]); self.used = 0; }
        let page = self.pages.len() - 1;
        self.pages[page][self.used..self.used + bytes.len()].copy_from_slice(bytes);
        self.starts.push((page * PAGE_BYTES + self.used) as f64);
        self.lengths.push(bytes.len() as u16);
        self.hashes.push(hash);
        self.folded.push(hash_text(&fold_name(path)));
        self.used += bytes.len();
        self.count = id + 1;
        self.slots[slot] = id as i32 + 1;
        if self.count as usize * 2 > self.slots.len() { self.rehash(self.slots.len() * 2); }
        self.sparse(id, path);
        Ok(id)
    }

    fn rehash(&mut self, size: usize) {
        let mut slots = vec![0i32; size];
        let mask = size - 1;
        for id in 0..self.count as usize {
            let mut slot = self.hashes[id] as usize & mask;
            while slots[slot] != 0 { slot = (slot + 1) & mask; }
            slots[slot] = id as i32 + 1;
        }
        self.slots = slots;
    }

    /// 📏️ Makes room for `count` paths.
    pub fn reserve(&mut self, count: usize) {
        let mut size = self.slots.len();
        while size < count * 2 + 2 { size *= 2; }
        if size > self.slots.len() { self.rehash(size); }
    }

    /// 🔠️ The hash of the folded name of `id`.
    pub fn fold_hash(&self, id: u32) -> u32 { self.folded[id as usize] }

    /// 🏷️ The id of an origin, added on first sight.
    pub fn origin(&mut self, name: &str) -> Result<u16, BookError> {
        if let Some(id) = self.origin_ids.get(name) { return Ok(*id); }
        if self.origins.len() >= 65536 { return Err(BookError::Origins); }
        let id = self.origins.len() as u16;
        self.origin_ids.insert(name.to_owned(), id);
        self.origins.push(name.to_owned());
        Ok(id)
    }

    /// 🏷️ The origin of a hybrid logical clock value (the text after its 21 leading characters).
    pub fn origin_of(&mut self, hlc: &str) -> Result<u16, BookError> {
        if let (Some(last), Some(tail)) = (self.last_origin, hlc.get(21..)) {
            if tail == self.origins[last as usize] { return Ok(last); }
        }
        let id = self.origin(hlc.get(21..).ok_or(BookError::Path)?)?;
        self.last_origin = Some(id);
        Ok(id)
    }

    /// 📥️ Replaces the book by saved columns.
    pub fn adopt(&mut self, columns: Columns, count: u32, origins: Vec<String>) {
        let size = (2048usize).max((count as usize * 2 + 2).next_power_of_two());
        self.starts = columns.starts; self.lengths = columns.lengths; self.hashes = columns.hashes; self.folded = columns.folded;
        self.pages = columns.pages; self.used = columns.used; self.count = count;
        self.origin_ids = origins.iter().enumerate().map(|(index, name)| (name.clone(), index as u16)).collect();
        self.origins = origins;
        self.last_origin = None;
        self.stage.clear();
        self.pack_indexes.clear();
        self.rehash(size);
        for id in 0..count {
            if self.lengths[id as usize] > 0 && self.bytes(id)[0] == b'.' { let name = self.name(id); self.sparse(id, &name); }
        }
    }

    /// 🗜️ Drops every path whose `keep` byte is 0, gives the others dense ids in their old order and answers the map from old to new id (`-1` when dropped).
    pub fn compact(&mut self, keep: &[u8]) -> Vec<i32> {
        let mut map = vec![-1i32; self.count as usize];
        let mut kept = 0u32;
        for (id, flag) in keep.iter().enumerate().take(self.count as usize) { if *flag == 1 { map[id] = kept as i32; kept += 1; } }
        let (mut starts, mut lengths, mut hashes, mut folded, mut pages, mut used) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::<Vec<u8>>::new(), PAGE_BYTES);
        for id in 0..self.count {
            if map[id as usize] < 0 { continue; }
            let length = usize::from(self.lengths[id as usize]);
            if pages.is_empty() || used + length > PAGE_BYTES { pages.push(vec![0; PAGE_BYTES]); used = 0; }
            let page = pages.len() - 1;
            let bytes = self.bytes(id).to_vec();
            pages[page][used..used + length].copy_from_slice(&bytes);
            starts.push((page * PAGE_BYTES + used) as f64); lengths.push(length as u16); hashes.push(self.hashes[id as usize]); folded.push(self.folded[id as usize]);
            used += length;
        }
        let origins = std::mem::take(&mut self.origins);
        self.adopt(Columns { starts, lengths, hashes, folded, pages, used }, kept, origins);
        map
    }

    /// 🗂️ The ids of the virtual stage base and entry registers in intern order.
    pub fn stage_ids(&self) -> &[u32] { &self.stage }

    /// 📦️ The interned Git pack-index ids in intern order.
    pub fn pack_index_ids(&self) -> &[u32] { &self.pack_indexes }

    /// 🪜️ Prepares directory paths for `below`.
    pub fn prefixes<'a>(paths: impl IntoIterator<Item = &'a str>) -> Prefixes {
        let mut prefixes = Prefixes { hashes: HashMap::new(), root: false };
        for path in paths {
            if path.is_empty() { prefixes.root = true; continue; }
            prefixes.hashes.entry(fnv(path.as_bytes())).or_default().push(path.as_bytes().to_vec());
        }
        prefixes
    }

    fn at(prefixes: &Prefixes, hash: u32, bytes: &[u8]) -> bool { prefixes.hashes.get(&hash).is_some_and(|list| list.iter().any(|item| item == bytes)) }

    /// 🪜️ Whether a directory above the path of `id` is one of `prefixes`; with `parent` only the directory that holds it.
    pub fn below(&self, id: u32, prefixes: &Prefixes, parent: bool) -> bool {
        let bytes = self.bytes(id);
        let (mut hash, mut last) = (2166136261u32, None::<(usize, u32)>);
        for (index, byte) in bytes.iter().enumerate() {
            if *byte == b'/' && index > 0 {
                if parent { last = Some((index, hash)); } else if Self::at(prefixes, hash, &bytes[..index]) { return true; }
            }
            hash = (hash ^ u32::from(*byte)).wrapping_mul(16777619);
        }
        parent && match last { None => prefixes.root, Some((end, hash)) => Self::at(prefixes, hash, &bytes[..end]) }
    }
}

/// 📇️ The saved columns of a book.
pub struct Columns { pub starts: Vec<f64>, pub lengths: Vec<u16>, pub hashes: Vec<u32>, pub folded: Vec<u32>, pub pages: Vec<Vec<u8>>, pub used: usize }

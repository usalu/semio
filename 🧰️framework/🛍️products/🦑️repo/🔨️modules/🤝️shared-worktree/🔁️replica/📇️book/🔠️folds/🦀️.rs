//! 🔠️ Finds the live path that equals a given one when case is ignored, without keeping a lower-cased copy of every path (a table of ids keyed by the folded-name hash stored in the book), and counts the live paths below and inside each directory in two hashed arrays; twin of `ReplicaFoldsV1`. The queue of pending store winners lives here too: one flag byte per path id, twin of `ReplicaQueueV1`.
//! @see ../🟦️.ts

use crate::path::Book;
use semio_framework_replica_boundary::fold::fold_name;

/// 🔠️ Hash buckets of the directory counters.
pub const DIRECTORY_BUCKETS: usize = 1 << 20;

/// 🔠️ The case-fold index.
pub struct Folds { pub slots: Vec<i32>, pub used: usize, pub revision: u64, pub dirs: Vec<i32>, pub parents: Vec<i32> }

impl Default for Folds { fn default() -> Self { Self { slots: vec![0; 2048], used: 0, revision: 0, dirs: vec![0; DIRECTORY_BUCKETS], parents: vec![0; DIRECTORY_BUCKETS] } } }

fn hash_units(units: impl Iterator<Item = u16>) -> u32 { units.fold(2166136261u32, |hash, unit| (hash ^ u32::from(unit)).wrapping_mul(16777619)) }

impl Folds {
    fn count(&mut self, book: &Book, id: u32, step: i32) {
        self.revision += 1;
        let mask = DIRECTORY_BUCKETS - 1;
        let (mut hash, mut parent) = (2166136261u32, 2166136261u32);
        for unit in book.name(id).encode_utf16() {
            if unit == 47 { self.dirs[hash as usize & mask] += step; parent = hash; }
            hash = (hash ^ u32::from(unit)).wrapping_mul(16777619);
        }
        self.parents[parent as usize & mask] += step;
    }

    fn slot(directory: &str) -> usize { hash_units(directory.encode_utf16()) as usize & (DIRECTORY_BUCKETS - 1) }

    /// 🔢️ How many live paths lie below a directory; a collision can only raise the count.
    pub fn below(&self, directory: &str) -> i32 { self.dirs[Self::slot(directory)] }

    /// 🏘️ The live paths directly inside a directory (`""` is the worktree root).
    pub fn inside(&self, directory: &str) -> i32 { self.parents[Self::slot(directory)] }

    /// 📏️ Makes room for `count` paths.
    pub fn reserve(&mut self, count: usize) {
        let mut size = self.slots.len();
        while size < count * 2 + 2 { size *= 2; }
        if size > self.slots.len() { self.slots = vec![0; size]; self.revision += 1; }
    }

    /// 🔎️ The live path that folds to the same name as `path`.
    pub fn find(&self, book: &Book, path: &str) -> Option<String> {
        let fold = fold_name(path);
        let (hash, mask) = (crate::path::hash_text(&fold), self.slots.len() - 1);
        let mut slot = hash as usize & mask;
        loop {
            let held = self.slots[slot];
            if held == 0 { return None; }
            if held > 0 && book.fold_hash((held - 1) as u32) == hash && fold_name(&book.name((held - 1) as u32)) == fold { return Some(book.name((held - 1) as u32)); }
            slot = (slot + 1) & mask;
        }
    }

    /// ➕️ Adds the path `id`.
    pub fn add(&mut self, book: &Book, id: u32) {
        loop {
            let (hash, mask) = (book.fold_hash(id), self.slots.len() - 1);
            let (mut fold, mut reusable, mut slot) = (None::<String>, None::<usize>, hash as usize & mask);
            loop {
                let held = self.slots[slot];
                if held == 0 { break; }
                if held < 0 { reusable.get_or_insert(slot); slot = (slot + 1) & mask; continue; }
                if book.fold_hash((held - 1) as u32) == hash {
                    if held - 1 == id as i32 { return; }
                    if *fold.get_or_insert_with(|| fold_name(&book.name(id))) == fold_name(&book.name((held - 1) as u32)) { self.slots[slot] = id as i32 + 1; self.count(book, id, 1); return; }
                }
                slot = (slot + 1) & mask;
            }
            if let Some(slot) = reusable { self.slots[slot] = id as i32 + 1; self.count(book, id, 1); return; }
            if (self.used + 1) * 2 > self.slots.len() { self.grow(book); continue; }
            self.used += 1;
            self.slots[slot] = id as i32 + 1;
            self.count(book, id, 1);
            return;
        }
    }

    /// ➖️ Removes the path `id`.
    pub fn remove(&mut self, book: &Book, id: u32) {
        let (hash, mask) = (book.fold_hash(id), self.slots.len() - 1);
        let mut slot = hash as usize & mask;
        loop {
            let held = self.slots[slot];
            if held == 0 { return; }
            if held == id as i32 + 1 { self.slots[slot] = -1; self.count(book, id, -1); return; }
            slot = (slot + 1) & mask;
        }
    }

    /// 🪦️ Marks every id the index holds in `keep`.
    pub fn mark_live(&self, keep: &mut [u8]) { for held in &self.slots { if *held > 0 { keep[(*held - 1) as usize] = 1; } } }

    /// 🗜️ Points every slot at the id `map` gives it after `Book::compact`.
    pub fn remap(&mut self, map: &[i32]) {
        self.revision += 1;
        for held in self.slots.iter_mut() { if *held > 0 { *held = map[(*held - 1) as usize] + 1; } }
    }

    fn grow(&mut self, book: &Book) {
        let old = std::mem::replace(&mut self.slots, Vec::new());
        self.slots = vec![0; old.len() * 2];
        self.used = 0;
        let mask = self.slots.len() - 1;
        for held in old.into_iter().filter(|held| *held > 0) {
            let mut slot = book.fold_hash((held - 1) as u32) as usize & mask;
            while self.slots[slot] != 0 { slot = (slot + 1) & mask; }
            self.slots[slot] = held;
            self.used += 1;
        }
    }
}

/// 📥️ The store winners that the tree does not hold yet: flag 1 is pending, flag 2 is parked (a manifest entry that lost the structural conflict rule), 0 is none.
#[derive(Default)]
pub struct Queue { pub flags: Vec<u8>, pub size: usize }

impl Queue {
    fn room(&mut self, id: u32) { if id as usize >= self.flags.len() { let length = (id as usize + 1).max(self.flags.len() * 3 / 2).max(1024); self.flags.resize(length, 0); } }

    /// 📏️ Makes room for `count` ids.
    pub fn reserve(&mut self, count: usize) { if count > self.flags.len() { self.flags.resize(count, 0); } }

    /// ✅ Whether `id` is pending.
    pub fn has_id(&self, id: u32) -> bool { self.flags.get(id as usize) == Some(&1) }

    /// ✅ Whether `id` is pending or parked.
    pub fn held_id(&self, id: u32) -> bool { self.flags.get(id as usize).is_some_and(|flag| *flag != 0) }

    /// 🅿️ Parks `id`.
    pub fn park_id(&mut self, id: u32) { self.room(id); if self.flags[id as usize] == 1 { self.size -= 1; } self.flags[id as usize] = 2; }

    /// ➕️ Makes `id` pending; `false` when it already was.
    pub fn add_id(&mut self, id: u32) -> bool { self.room(id); if self.flags[id as usize] == 1 { return false; } self.flags[id as usize] = 1; self.size += 1; true }

    /// ➖️ Removes `id`; `true` when it was pending.
    pub fn remove_id(&mut self, id: u32) -> bool {
        if self.flags.get(id as usize).is_none_or(|flag| *flag == 0) { return false; }
        let pending = self.flags[id as usize] == 1;
        self.flags[id as usize] = 0;
        if pending { self.size -= 1; }
        pending
    }

    /// 📸️ The pending or parked ids, ascending.
    pub fn held_snapshot(&self) -> Vec<i32> { self.flags.iter().enumerate().filter(|(_, flag)| **flag != 0).map(|(id, _)| id as i32).collect() }

    /// 📸️ The pending ids, ascending.
    pub fn snapshot(&self) -> Vec<u32> { self.flags.iter().enumerate().filter(|(_, flag)| **flag == 1).map(|(id, _)| id as u32).collect() }

    /// 🪦️ Marks every pending or parked id in `keep`.
    pub fn mark_live(&self, keep: &mut [u8]) { for (id, flag) in self.flags.iter().enumerate() { if *flag != 0 { keep[id] = 1; } } }

    /// 🗜️ Moves every pending or parked id to the id `map` gives it after `Book::compact`.
    pub fn remap(&mut self, map: &[i32], rows: usize) {
        let mut flags = vec![0u8; rows];
        for (id, flag) in self.flags.iter().enumerate() { if *flag != 0 { flags[map[id] as usize] = *flag; } }
        self.flags = flags;
    }
}

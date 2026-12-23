//! 🗂️ Node indices found by node id in constant expected time, in funded pages, grown and rehashed a chunk at a time.

use crate::paged_nodes::{PagedNodes, PAGE};

/// ⏭️ What one call of [`IdIndex::advance`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdStep {
    Ready,
    Grew(usize),
    Moved,
    Freed(usize),
    Needs(usize),
}

/// 🗂️ Open addressing over `hash << 32 | index + 1` slots, at most half full. Ids are read through the caller.
#[derive(Debug, Default)]
pub struct IdIndex {
    table: PagedNodes<u64>,
    old: PagedNodes<u64>,
    next: PagedNodes<u64>,
    moved: usize,
    len: usize,
    seed: u32,
}

/// #️⃣️ Seeded FNV-1a over the UTF-8 bytes of an id, finished by an avalanche so that every seed bit reaches the slot.
pub fn id_hash(seed: u32, key: &str) -> u32 {
    let mut hash = key.bytes().fold(0x811c_9dc5_u32 ^ seed, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    hash = (hash ^ (hash >> 16)).wrapping_mul(0x85eb_ca6b);
    hash = (hash ^ (hash >> 13)).wrapping_mul(0xc2b2_ae35);
    hash ^ (hash >> 16)
}

fn place(table: &mut PagedNodes<u64>, entry: u64) {
    let mask = table.len() - 1;
    let mut at = (entry >> 32) as usize & mask;
    while table.get(at).is_some_and(|&slot| slot != 0) {
        at = (at + 1) & mask;
    }
    if let Some(slot) = table.get_mut(at) {
        *slot = entry;
    }
}

impl IdIndex {
    /// 🌱️ An empty index whose slot order depends on `seed`; take one a document author cannot know, per job.
    pub fn new(seed: u32) -> Self {
        Self { seed, ..Self::default() }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn allocated_bytes(&self) -> usize {
        self.table.allocated_bytes() + self.old.allocated_bytes() + self.next.allocated_bytes()
    }

    fn moving(&self) -> bool {
        self.moved < self.old.len()
    }

    fn full(&self) -> bool {
        (self.len + 1) * 2 > self.table.len()
    }

    /// 🏃️ One bounded step towards room for one more id: a page allocated, [`PAGE`] slots rehashed or a page freed.
    pub fn advance(&mut self, granted: usize) -> IdStep {
        if self.moving() {
            let end = self.old.len().min(self.moved + PAGE);
            for at in self.moved..end {
                if let Some(&entry) = self.old.get(at).filter(|&&entry| entry != 0) {
                    place(&mut self.table, entry);
                }
            }
            self.moved = end;
            return IdStep::Moved;
        }
        match self.old.release(granted) {
            Ok(0) => {}
            Ok(bytes) => return IdStep::Freed(bytes),
            Err(bytes) => return IdStep::Needs(bytes),
        }
        if !self.full() {
            return IdStep::Ready;
        }
        let target = (self.table.len() * 2).max(PAGE);
        match self.next.grow(granted) {
            Err(bytes) => IdStep::Needs(bytes),
            Ok(bytes) => {
                while self.next.push(0).is_ok() {}
                if self.next.len() >= target {
                    self.old = std::mem::replace(&mut self.table, std::mem::take(&mut self.next));
                    self.moved = 0;
                }
                IdStep::Grew(bytes)
            }
        }
    }

    /// ➕️ Adds node `index` under `key`; `false` until [`Self::advance`] has answered [`IdStep::Ready`].
    pub fn insert(&mut self, key: &str, index: usize) -> bool {
        if self.moving() || self.full() {
            return false;
        }
        place(&mut self.table, u64::from(id_hash(self.seed, key)) << 32 | (index as u64 + 1));
        self.len += 1;
        true
    }

    /// 🔎️ The lowest node index with `key` which `accept` admits.
    pub fn find<'a>(&self, key: &str, id: impl Fn(usize) -> &'a str, accept: impl Fn(usize) -> bool) -> Option<usize> {
        let table = if self.moving() { &self.old } else { &self.table };
        let mask = table.len().checked_sub(1)?;
        let hash = id_hash(self.seed, key);
        let mut at = hash as usize & mask;
        let mut best: Option<usize> = None;
        loop {
            let &entry = table.get(at)?;
            if entry == 0 {
                return best;
            }
            if (entry >> 32) as u32 == hash {
                let index = (entry as u32 - 1) as usize;
                if best.is_none_or(|best| index < best) && id(index) == key && accept(index) {
                    best = Some(index);
                }
            }
            at = (at + 1) & mask;
        }
    }

    /// 🧹️ Frees one page or directory if `granted` covers it; zero means nothing is left.
    pub fn release(&mut self, granted: usize) -> Result<usize, usize> {
        self.len = 0;
        self.moved = self.old.len();
        for table in [&mut self.next, &mut self.old, &mut self.table] {
            let freed = table.release(granted)?;
            if freed > 0 {
                return Ok(freed);
            }
        }
        Ok(0)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

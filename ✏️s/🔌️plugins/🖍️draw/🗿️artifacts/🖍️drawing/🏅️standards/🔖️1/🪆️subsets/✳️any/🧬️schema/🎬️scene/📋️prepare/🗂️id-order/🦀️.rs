//! 🗂️ Node indices ordered by node id, so that an id is found in logarithmic time without allocating.

/// 🔢️ The most nodes one order holds.
pub const ID_ORDER_CAPACITY: usize = 1024;

/// 🗂️ The first `len` entries of `ids` are node indices ordered by `(id, index)`. Ids are read through the caller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdOrder {
    ids: [u16; ID_ORDER_CAPACITY],
    len: usize,
}
semio_framework_value::artifact_retire_leaf!(IdOrder);

impl IdOrder {
    pub const EMPTY: Self = Self { ids: [0; ID_ORDER_CAPACITY], len: 0 };

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 🏗️ Orders the nodes `0..count`, at most the capacity, in one call.
    pub fn fill<'a>(&mut self, count: usize, id: impl Fn(usize) -> &'a str) {
        self.fill_indices((0..count.min(ID_ORDER_CAPACITY)).map(|index| index as u16), id);
    }

    /// 📚️ Orders a filtered subset while keeping its original indices.
    pub fn fill_indices<'a>(&mut self, indices: impl Iterator<Item = u16>, id: impl Fn(usize) -> &'a str) {
        self.len = 0;
        for (index, slot) in indices.zip(&mut self.ids) {
            *slot = index;
            self.len += 1;
        }
        self.ids[..self.len].sort_unstable_by(|&a, &b| id(usize::from(a)).cmp(id(usize::from(b))).then(a.cmp(&b)));
    }

    /// 🔎️ The lowest node index with `key`, else the position at which a node with `key` belongs.
    pub fn search<'a>(&self, key: &str, id: impl Fn(usize) -> &'a str) -> Result<usize, usize> {
        self.search_by(|index| id(index).cmp(key))
    }

    /// 📖️ Looks up a key whose comparison can read borrowed text pieces.
    pub fn search_by(&self, mut compare: impl FnMut(usize) -> std::cmp::Ordering) -> Result<usize, usize> {
        let at = self.ids[..self.len].partition_point(|&index| compare(usize::from(index)).is_lt());
        match self.ids[..self.len].get(at).map(|&index| usize::from(index)) {
            Some(index) if compare(index).is_eq() => Ok(index),
            _ => Err(at),
        }
    }

    /// ➕️ Places node `index` at the position [`Self::search`] returned; nothing happens once the order is full.
    pub fn insert(&mut self, position: usize, index: usize) {
        if self.len >= ID_ORDER_CAPACITY || position > self.len {
            return;
        }
        self.ids.copy_within(position..self.len, position + 1);
        self.ids[position] = index as u16;
        self.len += 1;
    }

    /// 📚️ Every node index with `key`, ascending.
    pub fn matching<'a: 'k, 'k>(&'k self, key: &'k str, id: impl Fn(usize) -> &'a str + 'k) -> impl Iterator<Item = usize> + 'k {
        let at = self.ids[..self.len].partition_point(|&index| id(usize::from(index)) < key);
        self.ids[at..self.len].iter().map(|&index| usize::from(index)).take_while(move |&index| id(index) == key)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//! 📏️ Grant-driven overlap validation for closed worksheet rectangles.

use std::cmp::{Ordering, Reverse};
/// 🧮️ Describes allocation, copying and release effects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlapStorageEffect { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize }

/// 🚦️ Reports whether a row sweep found an overlap or has more rectangles to inspect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapStatus { Pending, Clear, Overlapping }

/// 💾️ Identifies the next allocation required before recording a rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapStorage { Nodes(usize), Expires(usize) }

#[derive(Clone, Copy)]
struct Node { bounds: [u32; 4], left: Option<usize>, right: Option<usize>, height: u32 }

/// 🧮️ Keeps pending row starts and the disjoint column intervals active at the current row.
#[derive(Default)]
pub struct ArrayOverlapSweep {
    nodes: Vec<Node>,
    pending: Option<usize>,
    active: Option<usize>,
    expires: Vec<Reverse<(u32, usize)>>,
    overlapping: bool,
}

fn bytes<T>(v: &Vec<T>) -> usize { v.capacity().saturating_mul(std::mem::size_of::<T>()) }
fn growth<T>(v: &Vec<T>, n: usize) -> OverlapStorageEffect {
    if n <= v.capacity() { return OverlapStorageEffect::default(); }
    OverlapStorageEffect { copy_bytes: v.len().saturating_mul(std::mem::size_of::<T>()), capacity_bytes: n.saturating_mul(std::mem::size_of::<T>()), release_bytes: bytes(v) }
}
fn reserve<T: Copy>(v: &mut Vec<T>, n: usize) -> Result<OverlapStorageEffect, std::collections::TryReserveError> {
    let mut effects = growth(v, n);
    if effects.capacity_bytes != 0 {
        let mut next = Vec::new();
        next.try_reserve_exact(n)?;
        next.extend_from_slice(v);
        effects.capacity_bytes = bytes(&next);
        *v = next;
    }
    Ok(effects)
}

impl ArrayOverlapSweep {
    /// 📏️ Quotes the next allocation needed to record one more rectangle.
    pub fn next_storage(&self) -> Option<OverlapStorage> {
        let n = self.nodes.len().saturating_add(1);
        if n > self.nodes.capacity() { return Some(OverlapStorage::Nodes(n.max(self.nodes.capacity().saturating_mul(2)))); }
        if n > self.expires.capacity() { return Some(OverlapStorage::Expires(n.max(self.expires.capacity().saturating_mul(2)))); }
        None
    }
    /// 🧾️ Quotes allocation, copying and release effects for an admission.
    pub fn storage_demand(&self, demand: OverlapStorage) -> OverlapStorageEffect {
        match demand { OverlapStorage::Nodes(n) => growth(&self.nodes, n), OverlapStorage::Expires(n) => growth(&self.expires, n) }
    }
    /// 💾️ Admits an allocation required by the next record.
    pub fn reserve(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> {
        match demand { OverlapStorage::Nodes(n) => reserve(&mut self.nodes, n), OverlapStorage::Expires(n) => reserve(&mut self.expires, n) }.map_err(|_| "array overlap storage unavailable")
    }
    /// 📉️ Quotes the next allocation released on cancellation.
    pub fn next_release_bytes(&self) -> usize { [bytes(&self.nodes), bytes(&self.expires)].into_iter().find(|&n| n != 0).unwrap_or(0) }
    /// ♻️ Releases one allocation if its full size is admitted.
    pub fn release_storage(&mut self, granted: usize) -> usize {
        let n = self.next_release_bytes();
        if n == 0 || n > granted { return 0; }
        if self.nodes.capacity() != 0 { self.nodes = Vec::new(); self.pending = None; self.active = None; }
        else { self.expires = Vec::new(); }
        n
    }
    fn height(&self, i: Option<usize>) -> u32 { i.map_or(0, |i| self.nodes[i].height) }
    fn update(&mut self, i: usize) { self.nodes[i].height = 1 + self.height(self.nodes[i].left).max(self.height(self.nodes[i].right)); }
    fn rotate_left(&mut self, i: usize) -> usize {
        let j = self.nodes[i].right.unwrap();
        self.nodes[i].right = self.nodes[j].left;
        self.nodes[j].left = Some(i);
        self.update(i); self.update(j); j
    }
    fn rotate_right(&mut self, i: usize) -> usize {
        let j = self.nodes[i].left.unwrap();
        self.nodes[i].left = self.nodes[j].right;
        self.nodes[j].right = Some(i);
        self.update(i); self.update(j); j
    }
    fn balance(&mut self, i: usize) -> usize {
        self.update(i);
        let difference = self.height(self.nodes[i].left) as i32 - self.height(self.nodes[i].right) as i32;
        if difference > 1 {
            let j = self.nodes[i].left.unwrap();
            if self.height(self.nodes[j].left) < self.height(self.nodes[j].right) { self.nodes[i].left = Some(self.rotate_left(j)); }
            return self.rotate_right(i);
        }
        if difference < -1 {
            let j = self.nodes[i].right.unwrap();
            if self.height(self.nodes[j].right) < self.height(self.nodes[j].left) { self.nodes[i].right = Some(self.rotate_right(j)); }
            return self.rotate_left(i);
        }
        i
    }
    fn compare(&self, a: usize, b: usize, active: bool) -> Ordering {
        if active { self.nodes[a].bounds[1].cmp(&self.nodes[b].bounds[1]) } else { self.nodes[a].bounds.cmp(&self.nodes[b].bounds) }
    }
    fn insert(&mut self, root: Option<usize>, item: usize, active: bool) -> usize {
        let Some(i) = root else { return item; };
        if self.compare(item, i, active).is_lt() { self.nodes[i].left = Some(self.insert(self.nodes[i].left, item, active)); }
        else { self.nodes[i].right = Some(self.insert(self.nodes[i].right, item, active)); }
        self.balance(i)
    }
    fn take_min(&mut self, i: usize) -> (Option<usize>, usize) {
        let Some(left) = self.nodes[i].left else { return (self.nodes[i].right, i); };
        let (root, minimum) = self.take_min(left);
        self.nodes[i].left = root;
        (Some(self.balance(i)), minimum)
    }
    fn remove(&mut self, root: Option<usize>, item: usize, active: bool) -> Option<usize> {
        let i = root?;
        match self.compare(item, i, active) {
            Ordering::Less => self.nodes[i].left = self.remove(self.nodes[i].left, item, active),
            Ordering::Greater => self.nodes[i].right = self.remove(self.nodes[i].right, item, active),
            Ordering::Equal => {
                let left = self.nodes[i].left;
                let Some(right) = self.nodes[i].right else { return left; };
                let (remaining, replacement) = self.take_min(right);
                self.nodes[replacement].left = left;
                self.nodes[replacement].right = remaining;
                return Some(self.balance(replacement));
            }
        }
        Some(self.balance(i))
    }
    /// 📥️ Records one validated rectangle after its storage has been admitted.
    pub fn record(&mut self, bounds: [u32; 4]) -> Option<bool> {
        let mut current = self.pending;
        while let Some(i) = current {
            match bounds.cmp(&self.nodes[i].bounds) {
                Ordering::Less => current = self.nodes[i].left,
                Ordering::Greater => current = self.nodes[i].right,
                Ordering::Equal => return Some(false),
            }
        }
        if self.next_storage().is_some() { return None; }
        let i = self.nodes.len();
        self.nodes.push(Node { bounds, left: None, right: None, height: 1 });
        self.pending = Some(self.insert(self.pending, i, false));
        Some(true)
    }
    /// ⏭️ Expires or examines at most one rectangle per unit, preserving sweep state between calls.
    pub fn advance(&mut self, maximum_work: usize) -> (usize, OverlapStatus) {
        use OverlapStatus as S;
        let mut work = 0;
        while work < maximum_work && !self.overlapping {
            let Some(mut i) = self.pending else { break; };
            while let Some(left) = self.nodes[i].left { i = left; }
            let [first_row, first_col, last_row, last_col] = self.nodes[i].bounds;
            work += 1;
            if self.expires.first().is_some_and(|Reverse((end_row, _))| *end_row < first_row) {
                let Reverse((_, expired)) = self.expires.swap_remove(0);
                if !self.expires.is_empty() {
                    let mut j = 0;
                    loop {
                        let left = 2 * j + 1;
                        if left >= self.expires.len() { break; }
                        let right = left + 1;
                        let child = if right < self.expires.len() && self.expires[right] > self.expires[left] { right } else { left };
                        if self.expires[j] >= self.expires[child] { break; }
                        self.expires.swap(j, child); j = child;
                    }
                }
                self.active = self.remove(self.active, expired, true);
                continue;
            }
            let mut current = self.active;
            let mut predecessor = None;
            while let Some(j) = current {
                if self.nodes[j].bounds[1] <= last_col { predecessor = Some(j); current = self.nodes[j].right; }
                else { current = self.nodes[j].left; }
            }
            if predecessor.is_some_and(|j| self.nodes[j].bounds[3] >= first_col) { self.overlapping = true; break; }
            self.pending = self.remove(self.pending, i, false);
            self.nodes[i].left = None; self.nodes[i].right = None; self.nodes[i].height = 1;
            self.active = Some(self.insert(self.active, i, true));
            self.expires.push(Reverse((last_row, i)));
            let mut j = self.expires.len() - 1;
            while j > 0 {
                let parent = (j - 1) / 2;
                if self.expires[parent] >= self.expires[j] { break; }
                self.expires.swap(parent, j); j = parent;
            }
        }
        let status = if self.overlapping { S::Overlapping } else if self.pending.is_none() { S::Clear } else { S::Pending };
        (work, status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn insert(sweep: &mut ArrayOverlapSweep, bounds: [u32; 4]) -> bool {
        while let Some(demand) = sweep.next_storage() {
            let quote = sweep.storage_demand(demand);
            let effects = sweep.reserve(demand).unwrap();
            assert_eq!(quote.copy_bytes, effects.copy_bytes);
            assert_eq!(quote.release_bytes, effects.release_bytes);
            assert!(effects.capacity_bytes >= quote.capacity_bytes);
        }
        sweep.record(bounds).unwrap()
    }

    #[test]
    fn sweep_matches_closed_rectangle_oracle() {
        let mut seed = 7u32;
        for count in 0..180 {
            let mut sweep = ArrayOverlapSweep::default();
            let mut rectangles: Vec<[u32; 4]> = Vec::new();
            let mut expected = false;
            for _ in 0..count {
                let mut next = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 16) % 80 };
                let (r, c, h, w) = (next(), next(), next() % 4, next() % 4);
                let bounds = [r, c, r + h, c + w];
                let duplicate = rectangles.contains(&bounds);
                assert_eq!(insert(&mut sweep, bounds), !duplicate);
                if duplicate { expected = true; continue; }
                expected |= rectangles.iter().any(|a| a[0] <= bounds[2] && bounds[0] <= a[2] && a[1] <= bounds[3] && bounds[1] <= a[3]);
                rectangles.push(bounds);
            }
            let mut result = OverlapStatus::Pending;
            for _ in 0..=2 * count {
                let (work, status) = sweep.advance(1);
                assert!(work <= 1);
                result = status;
                if status != OverlapStatus::Pending { break; }
            }
            assert_eq!(result == OverlapStatus::Overlapping || expected && rectangles.len() < count, expected);
        }
    }

    #[test]
    fn many_disjoint_rectangles_balance_and_expire() {
        for expire in [false, true] {
            let mut sweep = ArrayOverlapSweep::default();
            for i in (0..10000).rev() {
                let bounds = if expire { [i * 2, i % 101, i * 2, i % 101] } else { [1, i * 2, 1, i * 2] };
                assert!(insert(&mut sweep, bounds));
            }
            let mut result = OverlapStatus::Pending;
            for _ in 0..20000 {
                let (work, status) = sweep.advance(1);
                assert!(work <= 1);
                result = status;
                if status != OverlapStatus::Pending { break; }
            }
            assert_eq!(result, OverlapStatus::Clear);
        }
        let mut sweep = ArrayOverlapSweep::default();
        assert!(insert(&mut sweep, [1, 0, 3, 5]));
        assert!(insert(&mut sweep, [3, 5, 6, 8]));
        assert_eq!(sweep.advance(2).1, OverlapStatus::Overlapping);
    }

    #[test]
    fn storage_requires_admission_and_releases_one_buffer_per_turn() {
        let mut sweep = ArrayOverlapSweep::default();
        assert_eq!(sweep.record([1, 0, 1, 0]), None);
        assert!(insert(&mut sweep, [1, 0, 1, 0]));
        assert_eq!(sweep.record([1, 0, 1, 0]), Some(false));
        let mut released = 0;
        while sweep.next_release_bytes() > 0 {
            let bytes = sweep.next_release_bytes();
            assert_eq!(sweep.release_storage(bytes - 1), 0);
            assert_eq!(sweep.release_storage(bytes), bytes);
            released += bytes;
        }
        assert!(released > 0);
    }
}

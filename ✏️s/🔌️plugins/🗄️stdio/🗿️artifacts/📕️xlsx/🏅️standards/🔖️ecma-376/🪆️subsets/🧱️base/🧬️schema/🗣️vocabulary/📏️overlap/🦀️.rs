//! 📏️ Grant-driven overlap validation for closed worksheet rectangles.

use std::cmp::{Ordering, Reverse};
#[path = "growth.rs"]
pub mod growth;
/// 🧮️ Describes allocation, copying and release effects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlapStorageEffect { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize }

/// 🚦️ Reports whether a row sweep found an overlap or has more rectangles to inspect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapStatus { Pending, Clear, Overlapping }

/// 💾️ Identifies the next allocation required before recording a rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapStorage { Nodes(usize), Expires(usize) }

#[derive(Clone, Copy, Default)]
struct Node { bounds: [u32; 4], left: Option<usize>, right: Option<usize>, height: u32 }

/// 🚦 One pending-record step, including storage and unchanged-input refusals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapRecordStatus { Progress, NeedStorage(OverlapStorage), Mismatch, Duplicate, Inserted }

struct RecordJob { bounds: [u32; 4], current: Option<usize>, parent: Option<usize>, target: Option<usize>, right: bool, phase: u8 }
struct ActiveJob { item: usize, current: Option<usize>, parent: Option<usize>, target: Option<usize>, right: bool, phase: u8 }
struct RemovalJob { item: usize, active: bool, current: Option<usize>, parent: Option<usize>, target: Option<usize>, target_parent: Option<usize>, successor_parent: Option<usize>, right: bool, target_right: bool, phase: u8 }

/// 🧮️ Keeps pending row starts and the disjoint column intervals active at the current row.
#[derive(Default)]
pub struct ArrayOverlapSweep {
    nodes: Vec<Node>,
    pending: Option<usize>,
    record_job: Option<RecordJob>,
    walk: Option<usize>,
    selected: Option<usize>,
    search: Option<usize>,
    predecessor: Option<usize>,
    active: Option<usize>,
    active_job: Option<ActiveJob>,
    removal_job: Option<RemovalJob>,
    expires: Vec<Reverse<(u32, usize)>>,
    expired: Option<usize>,
    sift: Option<usize>,
    heap_up: Option<usize>,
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
    /// 📏 Bounds dynamic node and heap writes in one retained transition.
    pub fn transition_copy_bound() -> usize { 8 * std::mem::size_of::<Node>() + 2 * std::mem::size_of::<Reverse<(u32, usize)>>() }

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
    /// 📏️ Quotes fixed metadata overwritten when releasing the next allocation.
    pub fn next_release_copy_bytes(&self) -> usize {
        if self.nodes.capacity() != 0 { std::mem::size_of::<Vec<Node>>() + 9 * std::mem::size_of::<Option<usize>>() + std::mem::size_of::<Option<RecordJob>>() + std::mem::size_of::<Option<ActiveJob>>() + std::mem::size_of::<Option<RemovalJob>>() }
        else if self.expires.capacity() != 0 { std::mem::size_of::<Vec<Reverse<(u32, usize)>>>() }
        else { 0 }
    }
    /// ♻️ Releases one allocation if its full size is admitted.
    pub fn release_storage(&mut self, granted: usize) -> usize {
        let n = self.next_release_bytes();
        if n == 0 || n > granted { return 0; }
        if self.nodes.capacity() != 0 { self.nodes = Vec::new(); self.pending = None; self.record_job = None; self.walk = None; self.selected = None; self.search = None; self.predecessor = None; self.expired = None; self.sift = None; self.heap_up = None; self.active = None; self.active_job = None; self.removal_job = None; }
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
    /// 📥️ Records one validated rectangle after its storage has been admitted.
    pub fn record(&mut self, bounds: [u32; 4]) -> Option<bool> {
        loop {
            match self.record_step(bounds, usize::MAX).1 {
                OverlapRecordStatus::Progress => {}
                OverlapRecordStatus::NeedStorage(_) | OverlapRecordStatus::Mismatch => return None,
                OverlapRecordStatus::Duplicate => return Some(false),
                OverlapRecordStatus::Inserted => return Some(true),
            }
        }
    }

    /// ⏭️ Searches, inserts and rebalances with one fixed transition per work unit.
    pub fn record_step(&mut self, bounds: [u32; 4], maximum_work: usize) -> (usize, OverlapRecordStatus) {
        use OverlapRecordStatus as S;
        if self.active_job.is_some() || self.removal_job.is_some() || self.record_job.as_ref().is_some_and(|job| job.bounds != bounds) { return (0, S::Mismatch); }
        if maximum_work == 0 { return (0, S::Progress); }
        let mut work = 0;
        if self.record_job.is_none() {
            self.walk = None; self.selected = None; self.search = None; self.predecessor = None;
            self.record_job = Some(RecordJob { bounds, current: self.pending, parent: None, target: None, right: false, phase: 0 });
            work += 1;
        }
        while work < maximum_work {
            let job = self.record_job.as_ref().expect("record job");
            match job.phase {
                0 => {
                    if let Some(i) = job.current {
                        let direction = bounds.cmp(&self.nodes[i].bounds);
                        if direction == Ordering::Equal { self.record_job = None; return (work + 1, S::Duplicate); }
                        let right = direction == Ordering::Greater;
                        let next = if right { self.nodes[i].right } else { self.nodes[i].left };
                        let job = self.record_job.as_mut().expect("record job");
                        job.parent = Some(i); job.right = right; job.current = next;
                    } else { self.record_job.as_mut().expect("record job").phase = 1; }
                }
                1 => {
                    if let Some(demand) = self.next_storage() { return (work, S::NeedStorage(demand)); }
                    let index = self.nodes.len();
                    self.nodes.push(Node { bounds, left: None, right: None, height: 1 });
                    let job = self.record_job.as_mut().expect("record job");
                    if let Some(parent) = job.parent {
                        if job.right { self.nodes[parent].right = Some(index); } else { self.nodes[parent].left = Some(index); }
                    } else { self.pending = Some(index); }
                    job.target = job.parent; job.phase = 2;
                }
                2 => {
                    if job.target.is_none() { self.record_job = None; return (work + 1, S::Inserted); }
                    let job = self.record_job.as_mut().expect("record job");
                    job.current = self.pending; job.parent = None; job.phase = 3;
                }
                3 => {
                    let i = job.current.expect("target remains in pending tree");
                    let target = job.target.expect("rebalance target");
                    match self.nodes[target].bounds.cmp(&self.nodes[i].bounds) {
                        Ordering::Equal => self.record_job.as_mut().expect("record job").phase = 4,
                        direction => {
                            let right = direction == Ordering::Greater;
                            let next = if right { self.nodes[i].right } else { self.nodes[i].left };
                            let job = self.record_job.as_mut().expect("record job");
                            job.parent = Some(i); job.right = right; job.current = next;
                        }
                    }
                }
                4 => {
                    let target = job.target.expect("rebalance target");
                    let parent = job.parent; let right = job.right;
                    let balanced = self.balance(target);
                    if let Some(parent) = parent {
                        if right { self.nodes[parent].right = Some(balanced); } else { self.nodes[parent].left = Some(balanced); }
                    } else { self.pending = Some(balanced); }
                    let job = self.record_job.as_mut().expect("record job");
                    job.target = parent; job.phase = 2;
                }
                _ => unreachable!(),
            }
            work += 1;
        }
        (work, S::Progress)
    }

    fn advance_active_job(&mut self) {
        let job = self.active_job.as_ref().expect("active insertion");
        match job.phase {
            0 => {
                if let Some(i) = job.current {
                    let right = self.nodes[job.item].bounds[1] >= self.nodes[i].bounds[1];
                    let next = if right { self.nodes[i].right } else { self.nodes[i].left };
                    let job = self.active_job.as_mut().expect("active insertion");
                    job.parent = Some(i); job.right = right; job.current = next;
                } else { self.active_job.as_mut().expect("active insertion").phase = 1; }
            }
            1 => {
                let item = job.item; let parent = job.parent; let right = job.right;
                if let Some(parent) = parent {
                    if right { self.nodes[parent].right = Some(item); } else { self.nodes[parent].left = Some(item); }
                } else { self.active = Some(item); }
                let job = self.active_job.as_mut().expect("active insertion");
                job.target = parent; job.phase = 2;
            }
            2 => {
                if job.target.is_none() {
                    let item = job.item;
                    self.expires.push(Reverse((self.nodes[item].bounds[2], item)));
                    self.heap_up = Some(self.expires.len() - 1);
                    self.active_job = None;
                } else {
                    let job = self.active_job.as_mut().expect("active insertion");
                    job.current = self.active; job.parent = None; job.phase = 3;
                }
            }
            3 => {
                let i = job.current.expect("active target remains in tree");
                let target = job.target.expect("active rebalance target");
                match self.nodes[target].bounds[1].cmp(&self.nodes[i].bounds[1]) {
                    Ordering::Equal => self.active_job.as_mut().expect("active insertion").phase = 4,
                    direction => {
                        let right = direction == Ordering::Greater;
                        let next = if right { self.nodes[i].right } else { self.nodes[i].left };
                        let job = self.active_job.as_mut().expect("active insertion");
                        job.parent = Some(i); job.right = right; job.current = next;
                    }
                }
            }
            4 => {
                let target = job.target.expect("active rebalance target");
                let parent = job.parent; let right = job.right;
                let balanced = self.balance(target);
                if let Some(parent) = parent {
                    if right { self.nodes[parent].right = Some(balanced); } else { self.nodes[parent].left = Some(balanced); }
                } else { self.active = Some(balanced); }
                let job = self.active_job.as_mut().expect("active insertion");
                job.target = parent; job.phase = 2;
            }
            _ => unreachable!(),
        }
    }

    fn start_removal(&mut self, item: usize, active: bool) {
        self.removal_job = Some(RemovalJob { item, active, current: if active { self.active } else { self.pending }, parent: None, target: None, target_parent: None, successor_parent: None, right: false, target_right: false, phase: 0 });
    }

    fn removal_root(&self, active: bool) -> Option<usize> { if active { self.active } else { self.pending } }

    fn connect_removal(&mut self, active: bool, parent: Option<usize>, right: bool, replacement: Option<usize>) {
        if let Some(parent) = parent {
            if right { self.nodes[parent].right = replacement; } else { self.nodes[parent].left = replacement; }
        } else if active { self.active = replacement; } else { self.pending = replacement; }
    }

    fn advance_removal_job(&mut self) {
        let job = self.removal_job.as_ref().expect("removal job");
        match job.phase {
            0 => {
                let i = job.current.expect("removal item remains in tree");
                match self.compare(job.item, i, job.active) {
                    Ordering::Equal => {
                        let job = self.removal_job.as_mut().expect("removal job");
                        job.target_parent = job.parent; job.target_right = job.right; job.phase = 1;
                    }
                    direction => {
                        let right = direction == Ordering::Greater;
                        let next = if right { self.nodes[i].right } else { self.nodes[i].left };
                        let job = self.removal_job.as_mut().expect("removal job");
                        job.parent = Some(i); job.right = right; job.current = next;
                    }
                }
            }
            1 => {
                let item = job.item; let active = job.active; let parent = job.target_parent; let right = job.target_right;
                let left = self.nodes[item].left; let child_right = self.nodes[item].right;
                if left.is_none() || child_right.is_none() {
                    self.connect_removal(active, parent, right, left.or(child_right));
                    self.nodes[item].left = None; self.nodes[item].right = None; self.nodes[item].height = 1;
                    let job = self.removal_job.as_mut().expect("removal job");
                    job.target = parent; job.phase = 4;
                } else {
                    let job = self.removal_job.as_mut().expect("removal job");
                    job.current = child_right; job.successor_parent = Some(item); job.phase = 2;
                }
            }
            2 => {
                let i = job.current.expect("successor");
                if let Some(left) = self.nodes[i].left {
                    let job = self.removal_job.as_mut().expect("removal job");
                    job.successor_parent = Some(i); job.current = Some(left);
                } else { self.removal_job.as_mut().expect("removal job").phase = 3; }
            }
            3 => {
                let item = job.item; let successor = job.current.expect("successor");
                let parent = job.target_parent; let right = job.target_right; let active = job.active;
                let successor_parent = job.successor_parent.expect("successor parent");
                let rebalance = if successor_parent != item {
                    self.nodes[successor_parent].left = self.nodes[successor].right;
                    self.nodes[successor].right = self.nodes[item].right;
                    Some(successor_parent)
                } else { Some(successor) };
                self.nodes[successor].left = self.nodes[item].left;
                self.connect_removal(active, parent, right, Some(successor));
                self.nodes[item].left = None; self.nodes[item].right = None; self.nodes[item].height = 1;
                let job = self.removal_job.as_mut().expect("removal job");
                job.target = rebalance; job.phase = 4;
            }
            4 => {
                if job.target.is_none() {
                    let item = job.item; let active = job.active;
                    self.removal_job = None;
                    if !active { self.active_job = Some(ActiveJob { item, current: self.active, parent: None, target: None, right: false, phase: 0 }); }
                } else {
                    let root = self.removal_root(job.active);
                    let job = self.removal_job.as_mut().expect("removal job");
                    job.current = root; job.parent = None; job.phase = 5;
                }
            }
            5 => {
                let i = job.current.expect("rebalance target remains in tree");
                let target = job.target.expect("rebalance target");
                match self.compare(target, i, job.active) {
                    Ordering::Equal => self.removal_job.as_mut().expect("removal job").phase = 6,
                    direction => {
                        let right = direction == Ordering::Greater;
                        let next = if right { self.nodes[i].right } else { self.nodes[i].left };
                        let job = self.removal_job.as_mut().expect("removal job");
                        job.parent = Some(i); job.right = right; job.current = next;
                    }
                }
            }
            6 => {
                let target = job.target.expect("rebalance target"); let parent = job.parent; let right = job.right; let active = job.active;
                let balanced = self.balance(target);
                self.connect_removal(active, parent, right, Some(balanced));
                let job = self.removal_job.as_mut().expect("removal job");
                job.target = parent; job.phase = 4;
            }
            _ => unreachable!(),
        }
    }

    /// ⏭️ Charges tree edges, predecessor comparisons, heap sift levels and rectangle operations.
    pub fn advance(&mut self, maximum_work: usize) -> (usize, OverlapStatus) {
        use OverlapStatus as S;
        let mut work = 0;
        if self.record_job.is_some() { return (0, S::Pending); }
        while work < maximum_work && !self.overlapping {
            if self.removal_job.is_some() {
                self.advance_removal_job();
                work += 1;
                continue;
            }
            if self.active_job.is_some() {
                self.advance_active_job();
                work += 1;
                continue;
            }
            if let Some(j) = self.heap_up {
                if j == 0 { self.heap_up = None; }
                else {
                    let parent = (j - 1) / 2;
                    if self.expires[parent] < self.expires[j] {
                        self.expires.swap(parent, j);
                        self.heap_up = Some(parent);
                    } else { self.heap_up = None; }
                }
                work += 1;
                continue;
            }
            if let Some(expired) = self.expired {
                if let Some(j) = self.sift {
                    let left = 2 * j + 1;
                    if left < self.expires.len() {
                        let right = left + 1;
                        let child = if right < self.expires.len() && self.expires[right] > self.expires[left] { right } else { left };
                        if self.expires[j] < self.expires[child] {
                            self.expires.swap(j, child);
                            self.sift = Some(child);
                        } else { self.sift = None; }
                    } else { self.sift = None; }
                    work += 1;
                    continue;
                }
                self.expired = None;
                self.start_removal(expired, true);
                work += 1;
                continue;
            }
            if let Some(i) = self.selected {
                if let Some(j) = self.search {
                    let last_col = self.nodes[i].bounds[3];
                    if self.nodes[j].bounds[1] <= last_col {
                        self.predecessor = Some(j);
                        self.search = self.nodes[j].right;
                    } else {
                        self.search = self.nodes[j].left;
                    }
                    work += 1;
                    continue;
                }
                self.selected = None;
                let first_col = self.nodes[i].bounds[1];
                let predecessor = self.predecessor.take();
                work += 1;
                if predecessor.is_some_and(|j| self.nodes[j].bounds[3] >= first_col) { self.overlapping = true; break; }
                self.start_removal(i, false);
                continue;
            }
            let Some(i) = self.walk.or(self.pending) else { break; };
            if let Some(left) = self.nodes[i].left {
                self.walk = Some(left);
                work += 1;
                continue;
            }
            self.walk = None;
            let first_row = self.nodes[i].bounds[0];
            work += 1;
            if self.expires.first().is_some_and(|Reverse((end_row, _))| *end_row < first_row) {
                let Reverse((_, expired)) = self.expires.swap_remove(0);
                self.expired = Some(expired);
                self.sift = (!self.expires.is_empty()).then_some(0);
                continue;
            }
            self.selected = Some(i);
            self.search = self.active;
            self.predecessor = None;
        }
        let status = if self.overlapping { S::Overlapping } else if self.pending.is_none() && self.heap_up.is_none() && self.active_job.is_none() && self.removal_job.is_none() { S::Clear } else { S::Pending };
        (work, status)
    }
}

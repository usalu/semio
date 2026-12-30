use std::mem::size_of;

const ROOT: u32 = u32::MAX;
const DEPTH: usize = 33;

#[derive(Default)]
struct Item {
    children: Vec<Item>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Owner {
    document: u64,
    revision: u64,
}

#[derive(Clone, Copy)]
struct Frame {
    parent: u32,
    next: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Turn {
    DifferentOwner,
    Need { spent: usize, work: usize, bytes: usize },
    Advanced { work: usize, retained: usize },
    Finished { work: usize, limited: bool },
    AllocationFailed { work: usize },
}

struct Index {
    owner: Owner,
    frames: [Frame; DEPTH + 1],
    height: usize,
    rows: Vec<[u32; 2]>,
    max_rows: u32,
    result: Option<bool>,
}

impl Index {
    fn new(owner: Owner, max_rows: u32) -> Self {
        Self {
            owner,
            frames: [Frame { parent: ROOT, next: 0 }; DEPTH + 1],
            height: 1,
            rows: Vec::new(),
            max_rows,
            result: None,
        }
    }

    fn finish(&mut self, work: usize, limited: bool) -> Turn {
        self.result = Some(limited);
        Turn::Finished { work, limited }
    }

    fn advance(&mut self, owner: Owner, root: &[Item], work: usize, bytes: usize) -> Turn {
        if owner != self.owner {
            return Turn::DifferentOwner;
        }
        if let Some(limited) = self.result {
            return Turn::Finished { work: 0, limited };
        }
        let needed = self.height;
        if work < needed {
            return Turn::Need { spent: 0, work: needed, bytes: 0 };
        }
        let frame = self.frames[needed - 1];
        let mut children = root;
        for ancestor in &self.frames[..needed - 1] {
            let Some(parent) = children.get((ancestor.next - 1) as usize) else {
                return Turn::DifferentOwner;
            };
            children = &parent.children;
        }
        let Some(item) = children.get(frame.next as usize) else {
            self.height -= 1;
            return if self.height == 0 {
                self.finish(needed, false)
            } else {
                Turn::Advanced { work: needed, retained: 0 }
            };
        };
        if needed > DEPTH || self.rows.len() == self.max_rows as usize {
            return self.finish(needed, true);
        }
        let old_capacity = self.rows.capacity();
        if self.rows.len() == old_capacity {
            let goal = old_capacity.saturating_mul(2).max(16).min(self.max_rows as usize);
            let Some(required) = goal.checked_mul(size_of::<[u32; 2]>()) else {
                return Turn::AllocationFailed { work: needed };
            };
            if bytes < required {
                return Turn::Need { spent: needed, work: needed, bytes: required };
            }
            if self.rows.try_reserve_exact(goal - old_capacity).is_err() {
                return Turn::AllocationFailed { work: needed };
            }
        }
        let row = self.rows.len() as u32;
        self.rows.push([frame.parent, frame.next]);
        self.frames[needed - 1].next += 1;
        if !item.children.is_empty() {
            self.frames[needed] = Frame { parent: row, next: 0 };
            self.height += 1;
        }
        Turn::Advanced {
            work: needed,
            retained: (self.rows.capacity() - old_capacity) * size_of::<[u32; 2]>(),
        }
    }

    fn path(&self, owner: Owner, index: usize) -> Option<([u32; DEPTH], usize)> {
        if owner != self.owner {
            return None;
        }
        let mut path = [0; DEPTH];
        let mut row = index;
        let mut start = path.len();
        loop {
            let [parent, slot] = *self.rows.get(row)?;
            start = start.checked_sub(1)?;
            path[start] = slot;
            if parent == ROOT {
                return Some((path, start));
            }
            row = parent as usize;
        }
    }
}

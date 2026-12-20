use super::*;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};

struct Port {
    owner: OwnerObservation,
    parents: BTreeMap<u32, Birth>,
    children: BTreeMap<u32, Vec<u32>>,
    reads: RefCell<BTreeMap<u32, VecDeque<Vec<u32>>>>,
    rss: BTreeMap<u32, u64>,
    calls: Cell<usize>,
}

impl Processes for Port {
    fn owner_matches(&self, owner: OwnerObservation) -> bool { self.owner == owner }
    fn birth(&self, pid: u32) -> Option<Birth> { self.parents.get(&pid).copied() }
    fn children(&self, pid: u32, limit: usize) -> Option<Vec<u32>> {
        self.calls.set(self.calls.get() + 1);
        let mut reads = self.reads.borrow_mut();
        let rows = reads.get_mut(&pid).and_then(|row| row.pop_front())
            .or_else(|| self.children.get(&pid).cloned()).unwrap_or_default();
        (rows.len() <= limit).then_some(rows)
    }
    fn rss(&self, pid: u32) -> Option<u64> { self.rss.get(&pid).copied() }
}

fn port() -> Port {
    Port {
        owner: OwnerObservation { pid: 10, start_ms: 1, boot_at_ms: 1, now_ms: 20 },
        parents: [(11, Birth { parent: 10, start_ms: 10 }), (12, Birth { parent: 11, start_ms: 11 })].into(),
        children: [(10, vec![11]), (11, vec![12])].into(),
        rss: [(11, 100), (12, 30)].into(),
        reads: RefCell::default(),
        calls: Cell::new(0),
    }
}

#[test]
fn peer_and_every_descendant_revalidate_before_any_sum_survives() {
    let mut native = port();
    let mut tree = OwnedChildTree::default();
    let owner = native.owner;
    assert_eq!(tree.sample(owner, 10, 4, &native, || false), Some(130));
    assert_eq!(native.calls.get(), 6);
    native.reads.borrow_mut().insert(11, [vec![12], vec![]].into());
    assert_eq!(tree.sample(owner, 10, 4, &native, || false), None);
    native.parents.insert(11, Birth { parent: 10, start_ms: 15 });
    assert_eq!(tree.sample(owner, 10, 4, &native, || false), None);
    native.children.insert(10, vec![11, 12]);
    assert_eq!(OwnedChildTree::default().sample(owner, 10, 4, &native, || false), None);
    assert_eq!(OwnedChildTree::default().sample(owner, 16, 4, &native, || false), None);
    let known = port();
    assert_eq!(OwnedChildTree::default().sample(owner, 10, 1, &known, || false), None);
    assert_eq!(OwnedChildTree::default().sample(owner, 10, 4, &known, || known.calls.get() >= 3), None);
    assert_eq!(OwnedChildTree::default().sample(OwnerObservation { start_ms: 2, ..owner }, 10, 4, &known, || false), None);
}


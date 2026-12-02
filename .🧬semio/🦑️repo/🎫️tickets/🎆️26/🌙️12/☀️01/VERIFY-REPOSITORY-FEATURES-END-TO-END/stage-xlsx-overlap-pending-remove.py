"""🧩 Stage resumable pending AVL removal over the charged overlap sweep."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-heap-up.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    source=runpy.run_path(str(prior))["source"]
finally:
    sys.argv=args

def once(text,old,new):
    assert text.count(old)==1,old[:120]
    return text.replace(old,new,1)

anchor="/// 🧮️ Keeps pending row starts and the disjoint column intervals active at the current row."
addition="""struct PendingRemove {
    target: usize,
    cursor: usize,
    parents: [usize; AVL_DEPTH],
    right: [bool; AVL_DEPTH],
    depth: usize,
    boundary: usize,
    successor: Option<usize>,
    subtree: Option<usize>,
    phase: u8,
}

impl PendingRemove {
    fn new(target: usize, root: usize) -> Self {
        Self { target, cursor: root, parents: [0; AVL_DEPTH], right: [false; AVL_DEPTH], depth: 0, boundary: 0, successor: None, subtree: None, phase: 0 }
    }
}

"""
source=once(source,anchor,addition+anchor)
source=once(source,"    pub heap_up_levels: usize,\n}", "    pub heap_up_levels: usize,\n    pub pending_descents: usize,\n    pub pending_targets: usize,\n    pub successor_descents: usize,\n    pub successor_detaches: usize,\n    pub successor_balances: usize,\n    pub successor_ready: usize,\n    pub replacement_balances: usize,\n    pub pending_balances: usize,\n    pub pending_finishes: usize,\n}")
source=once(source,"self.active_finishes + self.heap_insertions + self.heap_up_levels", "self.active_finishes + self.heap_insertions + self.heap_up_levels + self.pending_descents + self.pending_targets + self.successor_descents + self.successor_detaches + self.successor_balances + self.successor_ready + self.replacement_balances + self.pending_balances + self.pending_finishes")
source=once(source,"    pending: Option<usize>,\n    walk: Option<usize>,", "    pending: Option<usize>,\n    pending_remove: Option<PendingRemove>,\n    walk: Option<usize>,")
source=once(source,"self.pending = None; self.walk = None;", "self.pending = None; self.pending_remove = None; self.walk = None;")
source=once(source,"    /// 📥️ Records one validated rectangle after its storage has been admitted.\n    pub fn record(&mut self, bounds: [u32; 4]) -> Option<bool> {", "    /// 🚦 Indicates whether the pending tree is stable for a new record.\n    pub fn record_ready(&self) -> bool { self.pending_remove.is_none() }\n\n    /// 📥️ Records one validated rectangle after its storage has been admitted.\n    pub fn record(&mut self, bounds: [u32; 4]) -> Option<bool> {\n        if !self.record_ready() { return None; }")
old="""        while receipt.total() < maximum_work && !self.overlapping {
            if let Some(cursor) = &mut self.active_insert {"""
new="""        while receipt.total() < maximum_work && !self.overlapping {
            if let Some(cursor) = &mut self.pending_remove {
                match cursor.phase {
                    0 => {
                        let current = cursor.cursor;
                        match self.nodes[cursor.target].bounds.cmp(&self.nodes[current].bounds) {
                            Ordering::Equal => {
                                if let Some(right) = self.nodes[current].right {
                                    cursor.boundary = cursor.depth;
                                    cursor.cursor = right;
                                    cursor.phase = 1;
                                } else {
                                    cursor.subtree = self.nodes[current].left;
                                    cursor.phase = 4;
                                }
                                receipt.pending_targets += 1;
                            }
                            direction => {
                                let right = direction == Ordering::Greater;
                                cursor.parents[cursor.depth] = current;
                                cursor.right[cursor.depth] = right;
                                cursor.depth += 1;
                                cursor.cursor = if right { self.nodes[current].right } else { self.nodes[current].left }.expect("pending target remains in tree");
                                receipt.pending_descents += 1;
                            }
                        }
                    }
                    1 => {
                        let current = cursor.cursor;
                        if let Some(left) = self.nodes[current].left {
                            cursor.parents[cursor.depth] = current;
                            cursor.right[cursor.depth] = false;
                            cursor.depth += 1;
                            cursor.cursor = left;
                            receipt.successor_descents += 1;
                        } else {
                            cursor.successor = Some(current);
                            cursor.subtree = self.nodes[current].right;
                            cursor.phase = 2;
                            receipt.successor_detaches += 1;
                        }
                    }
                    2 if cursor.depth > cursor.boundary => {
                        cursor.depth -= 1;
                        let parent = cursor.parents[cursor.depth];
                        self.nodes[parent].left = cursor.subtree;
                        let balanced = self.balance(parent);
                        self.pending_remove.as_mut().expect("pending removal").subtree = Some(balanced);
                        receipt.successor_balances += 1;
                    }
                    2 => { cursor.phase = 3; receipt.successor_ready += 1; }
                    3 => {
                        let successor = cursor.successor.expect("pending successor");
                        self.nodes[successor].left = self.nodes[cursor.target].left;
                        self.nodes[successor].right = cursor.subtree;
                        let balanced = self.balance(successor);
                        let cursor = self.pending_remove.as_mut().expect("pending removal");
                        cursor.subtree = Some(balanced);
                        cursor.phase = 4;
                        receipt.replacement_balances += 1;
                    }
                    4 if cursor.depth > 0 => {
                        cursor.depth -= 1;
                        let parent = cursor.parents[cursor.depth];
                        if cursor.right[cursor.depth] { self.nodes[parent].right = cursor.subtree; } else { self.nodes[parent].left = cursor.subtree; }
                        let balanced = self.balance(parent);
                        self.pending_remove.as_mut().expect("pending removal").subtree = Some(balanced);
                        receipt.pending_balances += 1;
                    }
                    4 => {
                        let target = cursor.target;
                        self.pending = cursor.subtree;
                        self.pending_remove = None;
                        self.nodes[target].left = None; self.nodes[target].right = None; self.nodes[target].height = 1;
                        self.active_insert = Some(ActiveInsert::new(target, self.active));
                        receipt.pending_finishes += 1;
                    }
                    _ => unreachable!("pending removal phase"),
                }
                continue;
            }
            if let Some(cursor) = &mut self.active_insert {"""
source=once(source,old,new)
old="""                self.pending = self.remove(self.pending, i, false);
                self.nodes[i].left = None; self.nodes[i].right = None; self.nodes[i].height = 1;
                self.active_insert = Some(ActiveInsert::new(i, self.active));"""
new="""                self.pending_remove = Some(PendingRemove::new(i, self.pending.expect("selected pending root")));"""
source=once(source,old,new)
source=once(source,"self.pending.is_none() && self.active_insert.is_none()", "self.pending.is_none() && self.pending_remove.is_none() && self.active_insert.is_none()")
source=once(source,"for _ in 0..2_000_000 {","for _ in 0..4_000_000 {")
if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique pending AVL removal anchors verified")

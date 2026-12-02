"""🧩 Stage resumable active AVL insertion on the charged overlap sweep."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-receipt.py"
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
insert="""const AVL_DEPTH: usize = usize::BITS as usize * 2;

struct ActiveInsert {
    item: usize,
    next: Option<usize>,
    parents: [usize; AVL_DEPTH],
    right: [bool; AVL_DEPTH],
    depth: usize,
    subtree: Option<usize>,
    descending: bool,
}

impl ActiveInsert {
    fn new(item: usize, root: Option<usize>) -> Self {
        Self { item, next: root, parents: [0; AVL_DEPTH], right: [false; AVL_DEPTH], depth: 0, subtree: None, descending: true }
    }
}

"""
source=once(source,anchor,insert+anchor)
source=once(source,"    pub rectangle_applications: usize,\n}", "    pub rectangle_applications: usize,\n    pub active_descents: usize,\n    pub active_seeds: usize,\n    pub active_balances: usize,\n    pub active_finishes: usize,\n    pub heap_insertions: usize,\n}")
source=once(source,"self.selections + self.rectangle_applications", "self.selections + self.rectangle_applications + self.active_descents + self.active_seeds + self.active_balances + self.active_finishes + self.heap_insertions")
source=once(source,"    active: Option<usize>,\n    expires: Vec<Reverse<(u32, usize)>>,", "    active: Option<usize>,\n    active_insert: Option<ActiveInsert>,\n    ready_expiry: Option<usize>,\n    expires: Vec<Reverse<(u32, usize)>>,")
source=once(source,"self.sift = None; self.active = None;", "self.sift = None; self.active = None; self.active_insert = None; self.ready_expiry = None;")
old="""        while receipt.total() < maximum_work && !self.overlapping {
            if let Some(expired) = self.expired {"""
new="""        while receipt.total() < maximum_work && !self.overlapping {
            if let Some(cursor) = &mut self.active_insert {
                if cursor.descending {
                    if let Some(parent) = cursor.next {
                        let right = self.nodes[cursor.item].bounds[1] >= self.nodes[parent].bounds[1];
                        cursor.parents[cursor.depth] = parent;
                        cursor.right[cursor.depth] = right;
                        cursor.depth += 1;
                        cursor.next = if right { self.nodes[parent].right } else { self.nodes[parent].left };
                        receipt.active_descents += 1;
                    } else {
                        cursor.subtree = Some(cursor.item);
                        cursor.descending = false;
                        receipt.active_seeds += 1;
                    }
                } else if cursor.depth != 0 {
                    cursor.depth -= 1;
                    let parent = cursor.parents[cursor.depth];
                    let right = cursor.right[cursor.depth];
                    let subtree = cursor.subtree;
                    if right { self.nodes[parent].right = subtree; } else { self.nodes[parent].left = subtree; }
                    let balanced = self.balance(parent);
                    self.active_insert.as_mut().expect("active insertion").subtree = Some(balanced);
                    receipt.active_balances += 1;
                } else {
                    self.active = cursor.subtree;
                    self.ready_expiry = Some(cursor.item);
                    self.active_insert = None;
                    receipt.active_finishes += 1;
                }
                continue;
            }
            if let Some(item) = self.ready_expiry.take() {
                self.expires.push(Reverse((self.nodes[item].bounds[2], item)));
                let mut j = self.expires.len() - 1;
                while j > 0 {
                    let parent = (j - 1) / 2;
                    if self.expires[parent] >= self.expires[j] { break; }
                    self.expires.swap(parent, j); j = parent;
                }
                receipt.heap_insertions += 1;
                continue;
            }
            if let Some(expired) = self.expired {"""
source=once(source,old,new)
old="""                let [_, first_col, last_row, _] = self.nodes[i].bounds;
                let predecessor = self.predecessor.take();"""
new="""                let first_col = self.nodes[i].bounds[1];
                let predecessor = self.predecessor.take();"""
source=once(source,old,new)
old="""                self.active = Some(self.insert(self.active, i, true));
                self.expires.push(Reverse((last_row, i)));
                let mut j = self.expires.len() - 1;
                while j > 0 {
                    let parent = (j - 1) / 2;
                    if self.expires[parent] >= self.expires[j] { break; }
                    self.expires.swap(parent, j); j = parent;
                }
                continue;"""
new="""                self.active_insert = Some(ActiveInsert::new(i, self.active));
                continue;"""
source=once(source,old,new)
source=once(source,"else if self.pending.is_none() { S::Clear }", "else if self.pending.is_none() && self.active_insert.is_none() && self.ready_expiry.is_none() { S::Clear }")
source=once(source,"for _ in 0..1_000_000 {","for _ in 0..2_000_000 {")
if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique active AVL insertion anchors verified")

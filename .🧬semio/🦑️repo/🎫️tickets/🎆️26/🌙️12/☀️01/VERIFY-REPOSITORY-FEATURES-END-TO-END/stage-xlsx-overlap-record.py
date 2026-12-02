"""🧩 Stage a budgeted pending-record route over the shared AVL overlap draft."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-active-remove.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    source=runpy.run_path(str(prior))["source"]
finally:
    sys.argv=args

def once(text,old,new):
    assert text.count(old)==1,old[:120]
    return text.replace(old,new,1)

anchor="/// 💾️ Identifies the next allocation required before recording a rectangle."
addition="""/// 🚦 Reports the independently admitted pending-record operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapRecordStatus { Progress, NeedBudget, NeedStorage(OverlapStorage), Busy, Mismatch, Duplicate, Inserted }

"""
source=once(source,anchor,addition+anchor)
source=once(source,"    pub active_removal_finishes: usize,\n}", "    pub active_removal_finishes: usize,\n    pub record_starts: usize,\n    pub record_scans: usize,\n    pub record_births: usize,\n    pub record_descents: usize,\n    pub record_seeds: usize,\n    pub record_balances: usize,\n    pub record_finishes: usize,\n}")
source=once(source,"self.pending_finishes + self.active_removal_finishes", "self.pending_finishes + self.active_removal_finishes + self.record_starts + self.record_scans + self.record_births + self.record_descents + self.record_seeds + self.record_balances + self.record_finishes")
anchor="struct TreeRemove {"
addition="""struct RecordJob {
    bounds: [u32; 4],
    scan: Option<usize>,
    insertion: Option<ActiveInsert>,
}

"""
source=once(source,anchor,addition+anchor)
source=once(source,"    pending: Option<usize>,\n    tree_remove: Option<TreeRemove>,", "    pending: Option<usize>,\n    record_job: Option<RecordJob>,\n    tree_remove: Option<TreeRemove>,")
source=once(source,"self.pending = None; self.tree_remove = None;", "self.pending = None; self.record_job = None; self.tree_remove = None;")
source=once(source,"    pub fn record_ready(&self) -> bool { self.tree_remove.as_ref().is_none_or(|cursor| cursor.active) }", "    pub fn record_ready(&self) -> bool { self.record_job.is_none() && self.tree_remove.as_ref().is_none_or(|cursor| cursor.active) }")
anchor="    /// ⏭️ Charges tree edges, predecessor comparisons, heap sift levels and rectangle operations."
addition="""    /// 📍 Reports whether a budgeted pending record retains its original rectangle.
    pub fn record_in_progress(&self) -> bool { self.record_job.is_some() }

    /// ⏭️ Advances the same pending rectangle without recursively searching or inserting.
    pub fn record_step(&mut self, bounds: [u32; 4], maximum_work: usize) -> (OverlapWork, OverlapRecordStatus) {
        use OverlapRecordStatus as R;
        let mut receipt = OverlapWork::default();
        if self.record_job.as_ref().is_some_and(|job| job.bounds != bounds) { return (receipt, R::Mismatch); }
        if self.record_job.is_none() && !self.record_ready() { return (receipt, R::Busy); }
        if maximum_work == 0 { return (receipt, R::NeedBudget); }
        if self.record_job.is_none() {
            self.record_job = Some(RecordJob { bounds, scan: self.pending, insertion: None });
            receipt.record_starts += 1;
        }
        while receipt.total() < maximum_work {
            let job = self.record_job.as_ref().expect("pending record");
            if let Some(index) = job.scan {
                let direction = bounds.cmp(&self.nodes[index].bounds);
                receipt.record_scans += 1;
                match direction {
                    Ordering::Equal => { self.record_job = None; return (receipt, R::Duplicate); }
                    Ordering::Less => self.record_job.as_mut().expect("pending record").scan = self.nodes[index].left,
                    Ordering::Greater => self.record_job.as_mut().expect("pending record").scan = self.nodes[index].right,
                }
                continue;
            }
            if job.insertion.is_none() {
                if let Some(demand) = self.next_storage() { return (receipt, R::NeedStorage(demand)); }
                self.walk = None;
                self.selected = None;
                self.search = None;
                self.predecessor = None;
                let index = self.nodes.len();
                self.nodes.push(Node { bounds, left: None, right: None, height: 1 });
                self.record_job.as_mut().expect("pending record").insertion = Some(ActiveInsert::new(index, self.pending));
                receipt.record_births += 1;
                continue;
            }
            let cursor = self.record_job.as_mut().expect("pending record").insertion.as_mut().expect("record insertion");
            if cursor.descending {
                if let Some(parent) = cursor.next {
                    let right = self.nodes[cursor.item].bounds >= self.nodes[parent].bounds;
                    cursor.parents[cursor.depth] = parent;
                    cursor.right[cursor.depth] = right;
                    cursor.depth += 1;
                    cursor.next = if right { self.nodes[parent].right } else { self.nodes[parent].left };
                    receipt.record_descents += 1;
                } else {
                    cursor.subtree = Some(cursor.item);
                    cursor.descending = false;
                    receipt.record_seeds += 1;
                }
            } else if cursor.depth != 0 {
                cursor.depth -= 1;
                let parent = cursor.parents[cursor.depth];
                if cursor.right[cursor.depth] { self.nodes[parent].right = cursor.subtree; } else { self.nodes[parent].left = cursor.subtree; }
                let balanced = self.balance(parent);
                self.record_job.as_mut().expect("pending record").insertion.as_mut().expect("record insertion").subtree = Some(balanced);
                receipt.record_balances += 1;
            } else {
                self.pending = cursor.subtree;
                self.record_job = None;
                receipt.record_finishes += 1;
                return (receipt, R::Inserted);
            }
        }
        (receipt, R::Progress)
    }

"""
source=once(source,anchor,addition+anchor)
source=once(source,"""        let mut receipt = OverlapWork::default();
        while receipt.total() < maximum_work && !self.overlapping {""","""        let mut receipt = OverlapWork::default();
        if self.record_job.is_some() { return (receipt, S::Pending); }
        while receipt.total() < maximum_work && !self.overlapping {""")
if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique bounded pending record anchors verified")

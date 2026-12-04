"""🧩 Stage stackless, one-edge pending AVL record against live overlap and group."""
from pathlib import Path
import sys
ticket=Path(__file__).parent
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
overlap_path=next(root.rglob("🗣️vocabulary/📏️overlap/🦀️.rs"))
group_path=next(root.rglob("🧮️array-groups/🦀️.rs"))
original=overlap_path.read_text()
source=original
def once(old,new):
 global source
 assert source.count(old)==1,old[:120]
 source=source.replace(old,new,1)
a="/// 🧮️ Keeps pending row starts and the disjoint column intervals active at the current row."
b='''/// 🚦 One pending-record step, including storage and unchanged-input refusals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapRecordStatus { Progress, NeedStorage(OverlapStorage), Mismatch, Duplicate, Inserted }

struct RecordJob { bounds: [u32; 4], current: Option<usize>, parent: Option<usize>, target: Option<usize>, right: bool, phase: u8 }

'''
once(a,b+a)
once("    pending: Option<usize>,\n    walk: Option<usize>,","    pending: Option<usize>,\n    record_job: Option<RecordJob>,\n    walk: Option<usize>,")
once("std::mem::size_of::<Vec<Node>>() + 9 * std::mem::size_of::<Option<usize>>()","std::mem::size_of::<Vec<Node>>() + 9 * std::mem::size_of::<Option<usize>>() + std::mem::size_of::<Option<RecordJob>>()")
once("self.nodes = Vec::new(); self.pending = None;","self.nodes = Vec::new(); self.pending = None; self.record_job = None;")
start=source.index("    pub fn record(&mut self, bounds: [u32; 4]) -> Option<bool> {")
end=source.index("    /// ⏭️ Charges tree edges",start)
new='''    pub fn record(&mut self, bounds: [u32; 4]) -> Option<bool> {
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
        if self.record_job.as_ref().is_some_and(|job| job.bounds != bounds) { return (0, S::Mismatch); }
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

'''
source=source[:start]+new+source[end:]
a="""        let mut work = 0;
        while work < maximum_work && !self.overlapping {"""
b="""        let mut work = 0;
        if self.record_job.is_some() { return (0, S::Pending); }
        while work < maximum_work && !self.overlapping {"""
once(a,b)
group=group_path.read_text()
a="rectangle_overlap::{ArrayOverlapSweep, OverlapStatus};"
b="rectangle_overlap::{ArrayOverlapSweep, OverlapRecordStatus, OverlapStatus};"
assert group.count(a)==1;group=group.replace(a,b)
a='''            if let Some(demand) = self.overlap.next_storage() { return Ok((0, S::NeedStorage(demand))); }
            let recorded = self.overlap.record(bounds).ok_or("array overlap storage was not admitted")?;
            self.candidate = None;'''
b='''            let (work, status) = self.overlap.record_step(bounds, maximum_work);
            let recorded = match status {
                OverlapRecordStatus::Progress => return Ok((work, S::Progress)),
                OverlapRecordStatus::NeedStorage(demand) => return Ok((work, S::NeedStorage(demand))),
                OverlapRecordStatus::Mismatch => return Err("array overlap record state changed"),
                OverlapRecordStatus::Duplicate => false,
                OverlapRecordStatus::Inserted => true,
            };
            self.candidate = None;'''
assert group.count(a)==1;group=group.replace(a,b)
a='''            return Ok((1, S::Progress));
        }
        let dispatch'''
b='''            return Ok((work, S::Progress));
        }
        let dispatch'''
assert group.count(a)==1;group=group.replace(a,b)
if len(sys.argv)>1:
 d=Path(sys.argv[1]);d.mkdir(parents=True,exist_ok=True)
 (d/"overlap.rs").write_text(source);(d/"group.rs").write_text(group)
else: print("stackless overlap record staging ready")

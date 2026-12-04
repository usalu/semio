"""🧩 Stage stackless one-edge active AVL insertion against live overlap."""
from pathlib import Path
import sys
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
path=next(root.rglob("🗣️vocabulary/📏️overlap/🦀️.rs"))
original=path.read_text();source=original
def once(a,b):
 global source
 assert source.count(a)==1,a[:120]
 source=source.replace(a,b,1)
a="struct RecordJob { bounds: [u32; 4], current: Option<usize>, parent: Option<usize>, target: Option<usize>, right: bool, phase: u8 }"
b=a+"\nstruct ActiveJob { item: usize, current: Option<usize>, parent: Option<usize>, target: Option<usize>, right: bool, phase: u8 }"
once(a,b)
once("    active: Option<usize>,\n    expires:", "    active: Option<usize>,\n    active_job: Option<ActiveJob>,\n    expires:")
once("+ std::mem::size_of::<Option<RecordJob>>()", "+ std::mem::size_of::<Option<RecordJob>>() + std::mem::size_of::<Option<ActiveJob>>()")
once("self.heap_up = None; self.active = None;", "self.heap_up = None; self.active = None; self.active_job = None;")
once('''        if self.record_job.as_ref().is_some_and(|job| job.bounds != bounds) { return (0, S::Mismatch); }''',
'''        if self.active_job.is_some() || self.record_job.as_ref().is_some_and(|job| job.bounds != bounds) { return (0, S::Mismatch); }''')
a='''        while work < maximum_work && !self.overlapping {
            if let Some(j) = self.heap_up {'''
b='''        while work < maximum_work && !self.overlapping {
            if self.active_job.is_some() {
                self.advance_active_job();
                work += 1;
                continue;
            }
            if let Some(j) = self.heap_up {'''
once(a,b)
a='''                let [_, first_col, last_row, _] = self.nodes[i].bounds;'''
b='''                let first_col = self.nodes[i].bounds[1];'''
once(a,b)
a='''                self.active = Some(self.insert(self.active, i, true));
                self.expires.push(Reverse((last_row, i)));
                self.heap_up = Some(self.expires.len() - 1);'''
b='''                self.active_job = Some(ActiveJob { item: i, current: self.active, parent: None, target: None, right: false, phase: 0 });'''
once(a,b)
once("else if self.pending.is_none() && self.heap_up.is_none() { S::Clear }","else if self.pending.is_none() && self.heap_up.is_none() && self.active_job.is_none() { S::Clear }")
anchor="    /// ⏭️ Charges tree edges, predecessor comparisons, heap sift levels and rectangle operations."
new='''    fn advance_active_job(&mut self) {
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

'''
once(anchor,new+anchor)
start=source.index("    fn insert(&mut self, root: Option<usize>, item: usize, active: bool)")
end=source.index("    fn take_min(",start)
source=source[:start]+source[end:]
once("for _ in 0..1_000_000 {","for _ in 0..5_000_000 {")
if len(sys.argv)>1:Path(sys.argv[1]).write_text(source)
else: print("stackless active insertion staging ready")

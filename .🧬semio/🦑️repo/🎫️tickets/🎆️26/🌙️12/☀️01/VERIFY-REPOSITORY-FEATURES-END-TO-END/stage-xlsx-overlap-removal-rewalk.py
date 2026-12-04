"""🧩 Stage stackless AVL removals for pending and active overlap trees."""
from pathlib import Path
import sys
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
path=next(root.rglob("🗣️vocabulary/📏️overlap/🦀️.rs"))
original=path.read_text();source=original
def once(a,b):
 global source
 assert source.count(a)==1,a[:140]
 source=source.replace(a,b,1)
a="struct ActiveJob { item: usize, current: Option<usize>, parent: Option<usize>, target: Option<usize>, right: bool, phase: u8 }"
b=a+"\nstruct RemovalJob { item: usize, active: bool, current: Option<usize>, parent: Option<usize>, target: Option<usize>, target_parent: Option<usize>, successor_parent: Option<usize>, right: bool, target_right: bool, phase: u8 }"
once(a,b)
once("    active_job: Option<ActiveJob>,\n    expires:", "    active_job: Option<ActiveJob>,\n    removal_job: Option<RemovalJob>,\n    expires:")
once("+ std::mem::size_of::<Option<ActiveJob>>()", "+ std::mem::size_of::<Option<ActiveJob>>() + std::mem::size_of::<Option<RemovalJob>>()")
once("self.active = None; self.active_job = None;", "self.active = None; self.active_job = None; self.removal_job = None;")
once("if self.active_job.is_some() || self.record_job.as_ref()", "if self.active_job.is_some() || self.removal_job.is_some() || self.record_job.as_ref()")
start=source.index("    fn take_min(")
end=source.index("    /// 📥️ Records one validated rectangle",start)
source=source[:start]+source[end:]
anchor="    /// ⏭️ Charges tree edges, predecessor comparisons, heap sift levels and rectangle operations."
new='''    fn start_removal(&mut self, item: usize, active: bool) {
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

'''
once(anchor,new+anchor)
once('''        while work < maximum_work && !self.overlapping {
            if self.active_job.is_some() {''','''        while work < maximum_work && !self.overlapping {
            if self.removal_job.is_some() {
                self.advance_removal_job();
                work += 1;
                continue;
            }
            if self.active_job.is_some() {''')
once('''                self.active = self.remove(self.active, expired, true);
                self.expired = None;
                work += 1;''','''                self.expired = None;
                self.start_removal(expired, true);
                work += 1;''')
once('''                self.pending = self.remove(self.pending, i, false);
                self.nodes[i].left = None; self.nodes[i].right = None; self.nodes[i].height = 1;
                self.active_job = Some(ActiveJob { item: i, current: self.active, parent: None, target: None, right: false, phase: 0 });''','''                self.start_removal(i, false);''')
once("self.heap_up.is_none() && self.active_job.is_none() { S::Clear }","self.heap_up.is_none() && self.active_job.is_none() && self.removal_job.is_none() { S::Clear }")
once("for _ in 0..5_000_000 {","for _ in 0..15_000_000 {")
if len(sys.argv)>1:Path(sys.argv[1]).write_text(source)
else: print("stackless removal staging ready")

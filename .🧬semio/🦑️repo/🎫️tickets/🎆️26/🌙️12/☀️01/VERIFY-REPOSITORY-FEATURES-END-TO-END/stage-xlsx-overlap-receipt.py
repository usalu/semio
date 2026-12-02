"""🧩 Stage typed semantic receipts for the composed overlap sweep."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-expiry.py"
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
addition="""/// 🧾 Counts semantic overlap transitions without claiming bounded AVL or heap insertion work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlapWork {
    pub left_edges: usize,
    pub predecessor_nodes: usize,
    pub heap_levels: usize,
    pub expiry_removals: usize,
    pub selections: usize,
    pub rectangle_applications: usize,
}

impl OverlapWork {
    /// ➕ Returns the units charged across all categories.
    pub fn total(self) -> usize {
        self.left_edges + self.predecessor_nodes + self.heap_levels + self.expiry_removals + self.selections + self.rectangle_applications
    }
}

"""
source=once(source,anchor,addition+anchor)
old="""    pub fn advance(&mut self, maximum_work: usize) -> (usize, OverlapStatus) {
        use OverlapStatus as S;
        let mut work = 0;
        while work < maximum_work && !self.overlapping {"""
new="""    pub fn advance(&mut self, maximum_work: usize) -> (usize, OverlapStatus) {
        let (receipt, status) = self.advance_charged(maximum_work);
        (receipt.total(), status)
    }

    /// 🧮 Reports each semantic transition charged by this sweep turn.
    pub fn advance_charged(&mut self, maximum_work: usize) -> (OverlapWork, OverlapStatus) {
        use OverlapStatus as S;
        let mut receipt = OverlapWork::default();
        while receipt.total() < maximum_work && !self.overlapping {"""
source=once(source,old,new)
source=once(source,"""                    work += 1;
                    continue;
                }
                self.active = self.remove(self.active, expired, true);""","""                    receipt.heap_levels += 1;
                    continue;
                }
                self.active = self.remove(self.active, expired, true);""")
source=once(source,"""                self.expired = None;
                work += 1;
                continue;""","""                self.expired = None;
                receipt.expiry_removals += 1;
                continue;""")
source=once(source,"""                    work += 1;
                    continue;
                }
                self.selected = None;""","""                    receipt.predecessor_nodes += 1;
                    continue;
                }
                self.selected = None;""")
source=once(source,"""                let predecessor = self.predecessor.take();
                work += 1;""","""                let predecessor = self.predecessor.take();
                receipt.rectangle_applications += 1;""")
source=once(source,"""                self.walk = Some(left);
                work += 1;""","""                self.walk = Some(left);
                receipt.left_edges += 1;""")
source=once(source,"""            let first_row = self.nodes[i].bounds[0];
            work += 1;""","""            let first_row = self.nodes[i].bounds[0];
            receipt.selections += 1;""")
source=once(source,"""        (work, status)
    }
}""","""        (receipt, status)
    }
}""")
if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique overlap receipt anchors verified")

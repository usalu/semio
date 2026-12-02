"""🧩 Stage one-level heap insertion on the resumable overlap sweep."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-active-insert.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    source=runpy.run_path(str(prior))["source"]
finally:
    sys.argv=args

def once(text,old,new):
    assert text.count(old)==1,old[:120]
    return text.replace(old,new,1)

source=once(source,"    pub heap_insertions: usize,\n}", "    pub heap_insertions: usize,\n    pub heap_up_levels: usize,\n}")
source=once(source,"self.active_finishes + self.heap_insertions", "self.active_finishes + self.heap_insertions + self.heap_up_levels")
source=once(source,"    ready_expiry: Option<usize>,\n    expires: Vec<Reverse<(u32, usize)>>,", "    ready_expiry: Option<usize>,\n    heap_up: Option<usize>,\n    expires: Vec<Reverse<(u32, usize)>>,")
source=once(source,"self.active_insert = None; self.ready_expiry = None;", "self.active_insert = None; self.ready_expiry = None; self.heap_up = None;")
old="""            if let Some(item) = self.ready_expiry.take() {
                self.expires.push(Reverse((self.nodes[item].bounds[2], item)));
                let mut j = self.expires.len() - 1;
                while j > 0 {
                    let parent = (j - 1) / 2;
                    if self.expires[parent] >= self.expires[j] { break; }
                    self.expires.swap(parent, j); j = parent;
                }
                receipt.heap_insertions += 1;
                continue;
            }"""
new="""            if let Some(j) = self.heap_up {
                let parent = (j - 1) / 2;
                if self.expires[parent] < self.expires[j] {
                    self.expires.swap(parent, j);
                    self.heap_up = (parent != 0).then_some(parent);
                } else {
                    self.heap_up = None;
                }
                receipt.heap_up_levels += 1;
                continue;
            }
            if let Some(item) = self.ready_expiry.take() {
                self.expires.push(Reverse((self.nodes[item].bounds[2], item)));
                let j = self.expires.len() - 1;
                self.heap_up = (j != 0).then_some(j);
                receipt.heap_insertions += 1;
                continue;
            }"""
source=once(source,old,new)
source=once(source,"self.active_insert.is_none() && self.ready_expiry.is_none() { S::Clear }", "self.active_insert.is_none() && self.ready_expiry.is_none() && self.heap_up.is_none() { S::Clear }")
if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique heap insertion anchors verified")

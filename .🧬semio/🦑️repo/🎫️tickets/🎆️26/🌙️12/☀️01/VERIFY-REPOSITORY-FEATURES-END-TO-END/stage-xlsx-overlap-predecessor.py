"""🧩 Stage charged predecessor descent on top of the retained leftmost walk."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-left-walk.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    source=runpy.run_path(str(prior))["source"]
finally:
    sys.argv=args

def once(text,old,new):
    assert text.count(old)==1,old[:120]
    return text.replace(old,new,1)

if "    selected: Option<usize>," not in source:
    source=once(source,"    walk: Option<usize>,\n    active: Option<usize>,", "    walk: Option<usize>,\n    selected: Option<usize>,\n    search: Option<usize>,\n    predecessor: Option<usize>,\n    active: Option<usize>,")
    source=once(source,"self.pending = None; self.walk = None; self.active = None;", "self.pending = None; self.walk = None; self.selected = None; self.search = None; self.predecessor = None; self.active = None;")
    source=once(source,"        self.walk = None;\n        let i = self.nodes.len();", "        self.walk = None;\n        self.selected = None;\n        self.search = None;\n        self.predecessor = None;\n        let i = self.nodes.len();")
    source=once(source,"    /// ⏭️ Charges each pending-tree left edge and each rectangle operation separately.","    /// ⏭️ Charges each pending-tree edge, predecessor comparison and rectangle operation.")
    old="""        while work < maximum_work && !self.overlapping {
                let Some(i) = self.walk.or(self.pending) else { break; };"""
    new="""        while work < maximum_work && !self.overlapping {
                if let Some(i) = self.selected {
                    if let Some(j) = self.search {
                        let last_col = self.nodes[i].bounds[3];
                        if self.nodes[j].bounds[1] <= last_col {
                            self.predecessor = Some(j);
                            self.search = self.nodes[j].right;
                        } else {
                            self.search = self.nodes[j].left;
                        }
                        work += 1;
                        continue;
                    }
                    self.selected = None;
                    let [_, first_col, last_row, _] = self.nodes[i].bounds;
                    let predecessor = self.predecessor.take();
                    work += 1;
                    if predecessor.is_some_and(|j| self.nodes[j].bounds[3] >= first_col) { self.overlapping = true; break; }
                    self.pending = self.remove(self.pending, i, false);
                    self.nodes[i].left = None; self.nodes[i].right = None; self.nodes[i].height = 1;
                    self.active = Some(self.insert(self.active, i, true));
                    self.expires.push(Reverse((last_row, i)));
                    let mut j = self.expires.len() - 1;
                    while j > 0 {
                        let parent = (j - 1) / 2;
                        if self.expires[parent] >= self.expires[j] { break; }
                        self.expires.swap(parent, j); j = parent;
                    }
                    continue;
                }
                let Some(i) = self.walk.or(self.pending) else { break; };"""
    source=once(source,old,new)
    start=source.index("            let mut current = self.active;",source.index("    pub fn advance(&mut self, maximum_work"))
    end=source.index("\n        }\n        let status",start)
    source=source[:start]+"""            self.selected = Some(i);
                self.search = self.active;
                self.predecessor = None;"""+source[end:]
    source=once(source,"            let [first_row, first_col, last_row, last_col] = self.nodes[i].bounds;", "            let first_row = self.nodes[i].bounds[0];")
    source=once(source,"for _ in 0..200_000 {","for _ in 0..500_000 {")
if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique predecessor traversal anchors verified")

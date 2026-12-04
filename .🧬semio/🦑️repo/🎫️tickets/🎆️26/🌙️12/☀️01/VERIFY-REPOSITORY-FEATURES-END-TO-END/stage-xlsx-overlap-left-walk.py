"""🧩 Stage charged leftmost traversal in the current array overlap sweep."""
from pathlib import Path
import sys
ticket=Path(__file__).resolve().parent
matches=list(Path.cwd().glob("✏️s/**/📕️xlsx/**/🗣️vocabulary/📏️overlap/🦀️.rs"))
assert len(matches)==1
source=matches[0].read_text()

def once(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new,1)

if "    walk: Option<usize>," not in source:
    source=once(source,"    pending: Option<usize>,\n    active: Option<usize>,","    pending: Option<usize>,\n    walk: Option<usize>,\n    active: Option<usize>,")
    source=once(source,"self.nodes = Vec::new(); self.pending = None; self.active = None;","self.nodes = Vec::new(); self.pending = None; self.walk = None; self.active = None;")
    source=once(source,"        let i = self.nodes.len();\n        self.nodes.push(Node", "        self.walk = None;\n        let i = self.nodes.len();\n        self.nodes.push(Node")
    source=once(source,"    /// ⏭️ Expires or examines at most one rectangle per unit, preserving sweep state between calls.","    /// ⏭️ Charges each pending-tree left edge and each rectangle operation separately.")
    source=once(source,"""            let Some(mut i) = self.pending else { break; };
                while let Some(left) = self.nodes[i].left { i = left; }
                let [first_row, first_col, last_row, last_col] = self.nodes[i].bounds;""","""            let Some(i) = self.walk.or(self.pending) else { break; };
                if let Some(left) = self.nodes[i].left {
                    self.walk = Some(left);
                    work += 1;
                    continue;
                }
                self.walk = None;
                let [first_row, first_col, last_row, last_col] = self.nodes[i].bounds;""")
    source=once(source,"for _ in 0..=2 * count {","for _ in 0..=2 * count * (count + 1) {")
    source=once(source,"for _ in 0..20000 {","for _ in 0..200_000 {")
    source=once(source,'        assert_eq!(sweep.advance(2).1, OverlapStatus::Overlapping);', '        while sweep.advance(1).1 == OverlapStatus::Pending {}\n        assert_eq!(sweep.advance(1).1, OverlapStatus::Overlapping);')

if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique overlap sweep anchors verified")

"""🧩 Stage one-level expiry heap repair on top of overlap traversal drafts."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-predecessor.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    source=runpy.run_path(str(prior))["source"]
finally:
    sys.argv=args

def once(text,old,new):
    assert text.count(old)==1,old[:120]
    return text.replace(old,new,1)

if "    expired: Option<usize>," not in source:
    source=once(source,"    expires: Vec<Reverse<(u32, usize)>>,\n    overlapping: bool,", "    expires: Vec<Reverse<(u32, usize)>>,\n    expired: Option<usize>,\n    sift: Option<usize>,\n    overlapping: bool,")
    source=once(source,"self.predecessor = None; self.active = None;", "self.predecessor = None; self.expired = None; self.sift = None; self.active = None;")
    source=once(source,"    /// ⏭️ Charges each pending-tree edge, predecessor comparison and rectangle operation.","    /// ⏭️ Charges tree edges, predecessor comparisons, heap sift levels and rectangle operations.")
    old="""        while work < maximum_work && !self.overlapping {
                if let Some(i) = self.selected {"""
    new="""        while work < maximum_work && !self.overlapping {
                if let Some(expired) = self.expired {
                    if let Some(j) = self.sift {
                        let left = 2 * j + 1;
                        if left < self.expires.len() {
                            let right = left + 1;
                            let child = if right < self.expires.len() && self.expires[right] > self.expires[left] { right } else { left };
                            if self.expires[j] < self.expires[child] {
                                self.expires.swap(j, child);
                                self.sift = Some(child);
                            } else { self.sift = None; }
                        } else { self.sift = None; }
                        work += 1;
                        continue;
                    }
                    self.active = self.remove(self.active, expired, true);
                    self.expired = None;
                    work += 1;
                    continue;
                }
                if let Some(i) = self.selected {"""
    source=once(source,old,new)
    old="""                let Reverse((_, expired)) = self.expires.swap_remove(0);
                    if !self.expires.is_empty() {
                        let mut j = 0;
                        loop {
                            let left = 2 * j + 1;
                            if left >= self.expires.len() { break; }
                            let right = left + 1;
                            let child = if right < self.expires.len() && self.expires[right] > self.expires[left] { right } else { left };
                            if self.expires[j] >= self.expires[child] { break; }
                            self.expires.swap(j, child); j = child;
                        }
                    }
                    self.active = self.remove(self.active, expired, true);
                    continue;"""
    new="""                let Reverse((_, expired)) = self.expires.swap_remove(0);
                    self.expired = Some(expired);
                    self.sift = (!self.expires.is_empty()).then_some(0);
                    continue;"""
    source=once(source,old,new)
    source=once(source,"for _ in 0..500_000 {","for _ in 0..1_000_000 {")
if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique expiry heap anchors verified")

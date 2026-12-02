"""🧩 Reuse indexed AVL removal for pending and expired active nodes."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-pending-remove.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    source=runpy.run_path(str(prior))["source"]
finally:
    sys.argv=args

def once(text,old,new):
    assert text.count(old)==1,old[:120]
    return text.replace(old,new,1)

source=source.replace("PendingRemove","TreeRemove").replace("pending_remove","tree_remove")
source=source.replace("pending_descents","removal_descents").replace("pending_targets","removal_targets").replace("pending_balances","removal_balances")
source=source.replace("expiry_removals","expiry_removal_starts")
source=once(source,"    pub pending_finishes: usize,\n}", "    pub pending_finishes: usize,\n    pub active_removal_finishes: usize,\n}")
source=once(source,"self.removal_balances + self.pending_finishes", "self.removal_balances + self.pending_finishes + self.active_removal_finishes")
source=once(source,"struct TreeRemove {\n    target: usize,", "struct TreeRemove {\n    target: usize,\n    active: bool,")
source=once(source,"    fn new(target: usize, root: usize) -> Self {\n        Self { target, cursor:", "    fn new(target: usize, root: usize, active: bool) -> Self {\n        Self { target, active, cursor:")
source=once(source,"    pub fn record_ready(&self) -> bool { self.tree_remove.is_none() }", "    pub fn record_ready(&self) -> bool { self.tree_remove.as_ref().is_none_or(|cursor| cursor.active) }")
source=once(source,"""                        match self.nodes[cursor.target].bounds.cmp(&self.nodes[current].bounds) {""","""                        let direction = if cursor.active {
                            self.nodes[cursor.target].bounds[1].cmp(&self.nodes[current].bounds[1])
                        } else {
                            self.nodes[cursor.target].bounds.cmp(&self.nodes[current].bounds)
                        };
                        match direction {""")
old="""                        let target = cursor.target;
                        self.pending = cursor.subtree;
                        self.tree_remove = None;
                        self.nodes[target].left = None; self.nodes[target].right = None; self.nodes[target].height = 1;
                        self.active_insert = Some(ActiveInsert::new(target, self.active));
                        receipt.pending_finishes += 1;"""
new="""                        let target = cursor.target;
                        let active = cursor.active;
                        let subtree = cursor.subtree;
                        self.tree_remove = None;
                        if active {
                            self.active = subtree;
                            receipt.active_removal_finishes += 1;
                        } else {
                            self.pending = subtree;
                            self.nodes[target].left = None; self.nodes[target].right = None; self.nodes[target].height = 1;
                            self.active_insert = Some(ActiveInsert::new(target, self.active));
                            receipt.pending_finishes += 1;
                        }"""
source=once(source,old,new)
old="""                self.active = self.remove(self.active, expired, true);
                self.expired = None;
                receipt.expiry_removal_starts += 1;"""
new="""                self.tree_remove = Some(TreeRemove::new(expired, self.active.expect("expired active root"), true));
                self.expired = None;
                receipt.expiry_removal_starts += 1;"""
source=once(source,old,new)
source=once(source,"TreeRemove::new(i, self.pending.expect(\"selected pending root\"))","TreeRemove::new(i, self.pending.expect(\"selected pending root\"), false)")
assert source.count("    fn take_min(")==1
start=source.index("    fn take_min(")
end=source.index("    /// 🚦 Indicates whether the pending tree",start)
source=source[:start]+source[end:]
if len(sys.argv)>1: Path(sys.argv[1]).write_text(source)
else: print("unique shared AVL removal anchors verified")

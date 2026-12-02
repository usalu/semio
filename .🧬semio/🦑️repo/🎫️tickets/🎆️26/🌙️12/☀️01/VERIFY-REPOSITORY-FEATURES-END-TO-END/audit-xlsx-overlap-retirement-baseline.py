"""🧪 Check actual staged overlap owner fields after vacancy cancellation."""
from pathlib import Path
p=Path(__file__).resolve().parent
s=(p/'audit-xlsx-overlap-lifecycle.py').read_text()
anchor='    vacancy=vacancy[vacancy.index("/// 📐️ Validates"):]'
assert s.count(anchor)==1
addition = """
    probe='''    pub fn overlap_is_baseline(&self) -> bool {
        let o=&self.groups.overlap;
        o.pending.is_none() && o.active.is_none() && o.expired.is_none() && o.sift.is_none()
        && o.record_job.is_none() && o.tree_remove.is_none() && o.active_insert.is_none()
        && o.walk.is_none() && o.selected.is_none() && o.search.is_none() && o.predecessor.is_none()
        && o.ready_expiry.is_none() && o.heap_up.is_none() && o.next_release_bytes()==0
    }
'''
    assert vacancy.count('    pub fn retirement_ready(&self) -> bool {')==1
    vacancy=vacancy.replace('    pub fn retirement_ready(&self) -> bool {',probe+'    pub fn retirement_ready(&self) -> bool {',1)
    law=law.replace('assert!(cursor.take_retirement_diagnostic().is_none());assert!(cursor.retirement_ready());','assert!(cursor.take_retirement_diagnostic().is_none());assert!(cursor.retirement_ready());assert!(cursor.overlap_is_baseline());')
"""
s=s.replace(anchor,anchor+'\n'+addition,1)
exec(compile(s,str(p/'audit-xlsx-overlap-retirement-baseline.py'),'exec'),{'__file__':str(p/'audit-xlsx-overlap-retirement-baseline.py'),'__name__':'__main__'})

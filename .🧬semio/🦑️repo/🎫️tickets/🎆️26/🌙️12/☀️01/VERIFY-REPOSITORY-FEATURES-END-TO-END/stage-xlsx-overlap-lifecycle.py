"""🧩 Stage explicit inline lifecycle frontiers for the composed overlap owner."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-record-integration.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    result=runpy.run_path(str(prior))
    overlap,group=result["overlap"],result["group"]
finally:
    sys.argv=args
vacancy_path=next(Path.cwd().glob("✏️s/**/📕️xlsx/**/💡️inferences/🧭️cell-address/🧮️array-groups/🕳️vacancy/🦀️.rs"))
vacancy=vacancy_path.read_text()

def once(text,old,new):
    assert text.count(old)==1,old[:120]
    return text.replace(old,new,1)

anchor="/// 💾️ Identifies the next allocation required before recording a rectangle."
addition="""/// ♻ Identifies one live inline cursor owner at the overlap retirement frontier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapInlineOwner { Record, Removal, Insertion, Coordinates }

/// 📏 Quotes the inline owner selected for one retirement turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlapInlineDemand { pub owner: OverlapInlineOwner, pub copy_bytes: usize }

"""
overlap=once(overlap,anchor,addition+anchor)
overlap=once(overlap,"    overlapping: bool,\n}", "    overlapping: bool,\n    retiring: bool,\n}")
overlap=once(overlap,"    pub fn reserve(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> {\n        match demand", "    pub fn reserve(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> {\n        if self.retiring { return Err(\"array overlap is retiring\"); }\n        match demand")
overlap=once(overlap,"    pub fn next_release_bytes(&self) -> usize { [bytes(&self.nodes), bytes(&self.expires)].into_iter().find(|&n| n != 0).unwrap_or(0) }","    pub fn next_release_bytes(&self) -> usize { if self.retiring && !self.inline_retirement_ready() { return 0; } [bytes(&self.nodes), bytes(&self.expires)].into_iter().find(|&n| n != 0).unwrap_or(0) }")
overlap=once(overlap,"    pub fn record_ready(&self) -> bool { self.record_job.is_none() && self.tree_remove.as_ref().is_none_or(|cursor| cursor.active) }","    pub fn record_ready(&self) -> bool { !self.retiring && self.record_job.is_none() && self.tree_remove.as_ref().is_none_or(|cursor| cursor.active) }")
overlap=once(overlap,"        let mut receipt = OverlapWork::default();\n        if self.record_job.as_ref()", "        let mut receipt = OverlapWork::default();\n        if self.retiring { return (receipt, R::Busy); }\n        if self.record_job.as_ref()")
overlap=once(overlap,"        if self.record_job.is_some() { return (receipt, S::Pending); }","        if self.retiring || self.record_job.is_some() { return (receipt, S::Pending); }")
anchor="    /// 📍 Reports whether a budgeted pending record retains its original rectangle."
addition="""    /// 🛑 Prevents new work while inline owners and buffers retire.
    pub fn begin_inline_retirement(&mut self) { self.retiring = true; }

    /// 📏 Reports the next inline owner and its fixed semantic copy quote.
    pub fn next_inline_retirement(&self) -> Option<OverlapInlineDemand> {
        if !self.retiring { return None; }
        let (owner, copy_bytes) = if self.record_job.is_some() {
            (OverlapInlineOwner::Record, std::mem::size_of::<Option<RecordJob>>())
        } else if self.tree_remove.is_some() {
            (OverlapInlineOwner::Removal, std::mem::size_of::<Option<TreeRemove>>())
        } else if self.active_insert.is_some() {
            (OverlapInlineOwner::Insertion, std::mem::size_of::<Option<ActiveInsert>>())
        } else if [self.walk, self.selected, self.search, self.predecessor, self.ready_expiry, self.heap_up, self.expired, self.sift].into_iter().any(|value| value.is_some()) {
            (OverlapInlineOwner::Coordinates, 8 * std::mem::size_of::<Option<usize>>())
        } else { return None };
        Some(OverlapInlineDemand { owner, copy_bytes })
    }

    /// ✅ Reports that no staged inline cursor or saved coordinate remains live.
    pub fn inline_retirement_ready(&self) -> bool { self.retiring && self.next_inline_retirement().is_none() }

    /// ♻ Clears one exactly selected inline owner after its full copy quote is admitted.
    pub fn retire_inline(&mut self, demand: OverlapInlineDemand, copy_bytes: usize) -> Result<Option<usize>, &'static str> {
        if self.next_inline_retirement() != Some(demand) { return Err("overlap retirement demand changed"); }
        if copy_bytes < demand.copy_bytes { return Ok(None); }
        match demand.owner {
            OverlapInlineOwner::Record => self.record_job = None,
            OverlapInlineOwner::Removal => self.tree_remove = None,
            OverlapInlineOwner::Insertion => self.active_insert = None,
            OverlapInlineOwner::Coordinates => {
                self.walk = None; self.selected = None; self.search = None; self.predecessor = None;
                self.ready_expiry = None; self.heap_up = None; self.expired = None; self.sift = None;
            }
        }
        Ok(Some(demand.copy_bytes))
    }

"""
overlap=once(overlap,anchor,addition+anchor)
vacancy=once(vacancy,"    /// ✅️ Reports completed validation while overlap storage retires.", """    /// 📏 Quotes the fixed inline vacancy owner for a staged construction transfer.
    pub fn birth_copy_bytes() -> usize { std::mem::size_of::<Self>() }

    /// 🌱 Constructs the vacancy only when its whole fixed owner quote is admitted.
    pub fn new_funded(target: Rectangle, copy_bytes: usize) -> Option<Self> {
        if copy_bytes < Self::birth_copy_bytes() { return None; }
        Some(Self::new(target))
    }

    /// ✅️ Reports completed validation while overlap storage retires.""")
vacancy=once(vacancy,"    pub fn begin_retirement(&mut self) { self.closing = true; self.retiring = true; }","    pub fn begin_retirement(&mut self) { self.closing = true; self.retiring = true; self.groups.overlap.begin_inline_retirement(); }")
vacancy=once(vacancy,"    /// 📨️ Transfers the held diagnostic for separately admitted framework retirement.","""    /// 📏 Quotes one inline owner before any overlap buffer is released.
    pub fn next_inline_retirement(&self) -> Option<super::OverlapInlineDemand> { self.groups.overlap.next_inline_retirement() }

    /// ♻ Clears the selected inline owner under its fixed quote.
    pub fn retire_inline(&mut self, demand: super::OverlapInlineDemand, copy_bytes: usize) -> Result<Option<usize>, &'static str> {
        if !self.retiring { return Err("array vacancy retirement has not started"); }
        self.groups.overlap.retire_inline(demand, copy_bytes)
    }

    /// 📨️ Transfers the held diagnostic for separately admitted framework retirement.""")
vacancy=once(vacancy,"self.retiring && self.groups.failure.is_none() && self.next_release_bytes() == 0","self.retiring && self.groups.failure.is_none() && self.groups.overlap.inline_retirement_ready() && self.next_release_bytes() == 0")
group=once(group,"rectangle_overlap::{ArrayOverlapSweep, OverlapRecordStatus, OverlapStatus};","rectangle_overlap::{ArrayOverlapSweep, OverlapInlineDemand, OverlapRecordStatus, OverlapStatus};")
if len(sys.argv)>1:
    dest=Path(sys.argv[1])
    dest.mkdir(parents=True,exist_ok=True)
    (dest/"overlap.rs").write_text(overlap)
    (dest/"array-groups.rs").write_text(group)
    (dest/"vacancy.rs").write_text(vacancy)
else: print("unique overlap lifecycle frontier anchors verified")

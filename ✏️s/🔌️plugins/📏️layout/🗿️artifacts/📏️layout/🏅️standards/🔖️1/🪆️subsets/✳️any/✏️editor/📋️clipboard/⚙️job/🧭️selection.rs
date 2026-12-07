//! 🧭️ Staged paged selection ordering and original-window frame scan.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value_sort::{HeapSortCursor, HeapSortWork};
use semio_s_artifact_layout_layout_clipboard_core::{MAX_ITEMS, PageScan, PageStep, admit_scan_turn};
use semio_s_artifact_layout_layout_model::{LayerLockScan, LayerLockStep, snapshot::LayoutSnapshot};
use super::index::ClipboardIndex;

#[derive(semio_framework_value::RetireOwned)]
pub struct PagedSelection {
    page_scan: PageScan,
    source: Option<OriginalSourceBinding>,
    page: Option<usize>,
    page_credit: bool,
    expected: Option<usize>,
    ordered: ClipboardIndex<MAX_ITEMS>,
    selected: ClipboardIndex<MAX_ITEMS>,
    donor: Option<usize>,
    sort: Option<[u64; 8]>,
    left: Option<usize>,
    right: Option<usize>,
    swapped: bool,
    swap_credit: bool,
    placement_credit: bool,
    placed: bool,
    phase: u8,
    unique_at: usize,
    unique: usize,
    previous: Option<usize>,
    frame: usize,
    low: usize,
    high: usize,
    probe: Option<usize>,
    comparison_offset: usize,
    comparison: Option<u8>,
    matched: usize,
    lock: Option<LayerLockScan>,
    cut: bool,
}

impl PagedSelection {
    /// 🌱️ Begins a separately funded original selection plan.
    pub fn new(cut: bool) -> Self {
        Self { page_scan: Default::default(), source: None, page: None, page_credit: false, expected: None, ordered: ClipboardIndex::new(16), selected: ClipboardIndex::new(16), donor: None, sort: None, left: None, right: None, swapped: false, swap_credit: false, placement_credit: false, placed: false, phase: 0, unique_at: 0, unique: 0, previous: None, frame: 0, low: 0, high: 0, probe: None, comparison_offset: 0, comparison: None, matched: 0, lock: None, cut }
    }
    /// ✅️ Reports the completed scan state.
    pub fn complete(&self) -> bool { self.phase == 6 }
    /// 📄️ Returns the invoking window's original page index.
    pub fn page(&self) -> Option<usize> { self.page }
    /// 🪪️ Checks the original job, generation, payload and clock authority.
    pub fn matches_source(&self, cx: &StepContext<'_>) -> bool { self.source.is_some_and(|source| source.matches(cx)) }
    /// 📏️ Returns the selected frame count.
    pub fn len(&self) -> usize { self.selected.len() }
    /// 📖️ Reads one selected original frame index under its own work grant.
    pub fn read(&self, index: usize, output: &mut Option<usize>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { if !self.matches_source(cx) { return Err(ValueError::invariant("Clipboard selection source changed").into()); } self.selected.read(index, output, cx) }
    fn credit(cx: &mut StepContext<'_>, stage: &'static str) -> Result<bool, OriginalTurnFailure> {
        Ok(admit_scan_turn(cx, stage, 8 * std::mem::size_of::<usize>() + 2 * std::mem::size_of::<Option<usize>>() + std::mem::size_of::<Option<[u64; 8]>>() + 4)? )
    }
    fn compare(&mut self, left: &str, right: &str, cx: &mut StepContext<'_>) -> Result<Option<std::cmp::Ordering>, OriginalTurnFailure> {
        if let Some(value) = self.comparison { return Ok(Some(match value { 0 => std::cmp::Ordering::Less, 1 => std::cmp::Ordering::Equal, _ => std::cmp::Ordering::Greater })); }
        if !Self::credit(cx, "clipboard-compare-byte")? { return Ok(None); }
        let a = left.as_bytes().get(self.comparison_offset);
        let b = right.as_bytes().get(self.comparison_offset);
        let result = match (a, b) {
            (Some(a), Some(b)) if a == b => { self.comparison_offset += 1; return Ok(None); },
            (Some(a), Some(b)) => a.cmp(b),
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (Some(_), None) => std::cmp::Ordering::Greater,
        };
        self.comparison_offset = 0;
        self.comparison = Some(match result { std::cmp::Ordering::Less => 0, std::cmp::Ordering::Equal => 1, std::cmp::Ordering::Greater => 2 });
        Ok(Some(result))
    }
    /// ⏭️ Drives one funded scan, index operation, or sort transition.
    pub fn step(&mut self, document: &LayoutSnapshot, page_id: &str, ids: &[String], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.source.is_none() {
            if !Self::credit(cx, "clipboard-selection-source")? { return Ok(false); }
            self.source = Some(OriginalSourceBinding::borrow(cx)); return Ok(false);
        }
        if !self.matches_source(cx) { return Err(ValueError::invariant("Clipboard selection source changed").into()); }
        if self.complete() { return Ok(true); }
        if page_id.is_empty() || ids.is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard selection or page is empty").into()); }
        if page_id.len() > 4096 || ids.len() > MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard selection exceeds capacity").into()); }
        if self.expected.is_some_and(|expected| expected != ids.len()) { return Err(ValueError::invariant("Clipboard original selection changed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if self.phase == 0 {
            if !self.page_credit { if !Self::credit(cx, "clipboard-page-credit")? { return Ok(false); } self.page_credit = true; self.expected = Some(ids.len()); return Ok(false); }
            match self.page_scan.step_funded(document, page_id, cx)? {
                Some(PageStep::Found(page)) => { self.page = Some(page); self.phase = 1; },
                Some(PageStep::Missing) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard window page is missing").into()),
                _ => {},
            }
            return Ok(false);
        }
        if self.phase == 1 {
            if self.ordered.len() == ids.len() {
                if !Self::credit(cx, "clipboard-order-start")? { return Ok(false); }
                self.sort = Some(HeapSortCursor::new(ids.len()).snapshot()); self.phase = 2; return Ok(false);
            }
            if self.donor.is_none() {
                if ids[self.ordered.len()].is_empty() || ids[self.ordered.len()].len() > 4096 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard selection identity exceeds capacity").into()); }
                if !Self::credit(cx, "clipboard-order-donor")? { return Ok(false); }
                self.donor = Some(self.ordered.len()); return Ok(false);
            }
            self.ordered.append(&mut self.donor, cx)?; return Ok(false);
        }
        if self.phase == 2 {
            let mut cursor = HeapSortCursor::from_snapshot(self.sort.ok_or_else(|| ValueError::invariant("Clipboard order cursor is absent"))?).map_err(|_| ValueError::invariant("Clipboard order cursor is invalid"))?;
            let comparison = match cursor.next() {
                HeapSortWork::Compare { left, right } => {
                    if self.left.is_none() { self.ordered.read(left, &mut self.left, cx)?; return Ok(false); }
                    if self.right.is_none() { self.ordered.read(right, &mut self.right, cx)?; return Ok(false); }
                    let Some(order) = self.compare(&ids[self.left.unwrap()], &ids[self.right.unwrap()], cx)? else { return Ok(false); };
                    Some(order)
                },
                HeapSortWork::Swap { left, right } => {
                    if !self.swap_credit { if !Self::credit(cx, "clipboard-order-swap-credit")? { return Ok(false); } self.swap_credit = true; return Ok(false); }
                    if !self.swapped { self.swapped = self.ordered.swap(left, right, cx)?; return Ok(false); }
                    None
                },
                HeapSortWork::Advance => None,
                HeapSortWork::Complete => { if !Self::credit(cx, "clipboard-order-complete")? { return Ok(false); } self.phase = 3; return Ok(false); },
            };
            if !Self::credit(cx, "clipboard-order-advance")? { return Ok(false); }
            cursor.advance(comparison).map_err(|_| ValueError::invariant("Clipboard sort action is invalid"))?;
            self.sort = Some(cursor.snapshot()); self.left = None; self.right = None; self.swapped = false; self.swap_credit = false; self.comparison = None; return Ok(false);
        }
        if self.phase == 3 {
            if self.unique_at == ids.len() {
                if !Self::credit(cx, "clipboard-unique-complete")? { return Ok(false); }
                self.phase = 4; self.high = ids.len(); return Ok(false);
            }
            if self.probe.is_none() { self.ordered.read(self.unique_at, &mut self.probe, cx)?; return Ok(false); }
            let current = self.probe.unwrap();
            let distinct = if let Some(previous) = self.previous {
                let Some(order) = self.compare(&ids[previous], &ids[current], cx)? else { return Ok(false); };
                order != std::cmp::Ordering::Equal
            } else { true };
            if !Self::credit(cx, "clipboard-unique")? { return Ok(false); }
            self.probe = None; self.comparison = None;
            if distinct { self.unique += 1; }
            self.previous = Some(current); self.unique_at += 1; return Ok(false);
        }
        let page = document.pages.get(self.page.ok_or_else(|| ValueError::invariant("Clipboard original page is absent"))?).ok_or_else(|| ValueError::invariant("Clipboard original page disappeared"))?;
        if self.phase == 4 {
            let Some(frame) = page.frames.get(self.frame) else {
                if !self.cut && self.matched != self.unique { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard selection is missing").into()); }
                if !Self::credit(cx, "clipboard-selection-complete")? { return Ok(false); }
                self.phase = 6; return Ok(true);
            };
            if self.low == self.high {
                if !Self::credit(cx, "clipboard-frame-next")? { return Ok(false); }
                self.frame += 1; self.low = 0; self.high = ids.len(); return Ok(false);
            }
            let mid = self.low + (self.high - self.low) / 2;
            if self.probe.is_none() { self.ordered.read(mid, &mut self.probe, cx)?; return Ok(false); }
            let Some(order) = self.compare(&ids[self.probe.unwrap()], frame.id(), cx)? else { return Ok(false); };
            if !Self::credit(cx, "clipboard-frame-compare")? { return Ok(false); }
            self.probe = None; self.comparison = None;
            match order {
                std::cmp::Ordering::Less => self.low = mid + 1,
                std::cmp::Ordering::Greater => self.high = mid,
                std::cmp::Ordering::Equal => { self.matched += 1; self.phase = 5; },
            }
            return Ok(false);
        }
        let frame = page.frames.get(self.frame).ok_or_else(|| ValueError::invariant("Clipboard frame disappeared"))?;
        if self.placed {
            if !Self::credit(cx, "clipboard-frame-accepted")? { return Ok(false); }
            self.placed = false; self.placement_credit = false; self.lock = None; self.frame += 1; self.low = 0; self.high = ids.len(); self.phase = 4; return Ok(false);
        }
        if self.cut && frame.locked() {
            if !Self::credit(cx, "clipboard-frame-locked")? { return Ok(false); }
            self.frame += 1; self.low = 0; self.high = ids.len(); self.phase = 4; return Ok(false);
        }
        if self.cut && self.lock.is_none() {
            if !Self::credit(cx, "clipboard-lock-start")? { return Ok(false); }
            self.lock = Some(Default::default()); return Ok(false);
        }
        if self.cut && self.donor.is_none() {
            if frame.layer_id().len() > 4096 || page.parent_page_id.as_ref().is_some_and(|id| id.len() > 4096) { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard layer identity exceeds capacity").into()); }
            if !Self::credit(cx, "clipboard-lock-scan")? { return Ok(false); }
            match self.lock.as_mut().unwrap().step(document, page, frame.layer_id()) {
                LayerLockStep::Locked => { self.lock = None; self.frame += 1; self.low = 0; self.high = ids.len(); self.phase = 4; },
                LayerLockStep::Editable => self.donor = Some(self.frame),
                _ => {},
            }
            return Ok(false);
        }
        if self.donor.is_none() {
            if !Self::credit(cx, "clipboard-frame-donor")? { return Ok(false); }
            self.donor = Some(self.frame); return Ok(false);
        }
        if !self.placement_credit {
            if !Self::credit(cx, "clipboard-frame-placement-credit")? { return Ok(false); }
            self.placement_credit = true; return Ok(false);
        }
        if self.selected.append(&mut self.donor, cx)? { self.placed = true; }
        Ok(false)
    }
}

#[cfg(test)]
#[path = "🧪️selection.rs"]
mod tests;

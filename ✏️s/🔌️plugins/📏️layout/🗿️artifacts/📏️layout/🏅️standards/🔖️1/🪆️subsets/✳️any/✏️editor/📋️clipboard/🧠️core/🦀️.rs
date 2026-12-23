//! 🧠️ Bounded original Clipboard selection and dependency scans.
use semio_s_artifact_layout_layout_model::{Frame, snapshot::LayoutSnapshot};
#[path = "🧳️packet.rs"]
pub mod packet;

pub const MAX_ITEMS: usize = 1024;

pub fn admit_scan_turn(cx: &mut semio_framework_job::StepContext<'_>, stage: &'static str, bytes: usize) -> Result<bool, semio_framework_value::ValueError> {
    use semio_framework_value::{RetainedCloneProgress, RetirementDemand, retained_clone::retained_clone_grant_admits};
    if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
    if !retained_clone_grant_admits(cx.retained_grant(), RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(false); }
    cx.set_stage(stage);
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(true)
}

#[derive(semio_framework_value::RetireOwned)]
pub struct SelectionOrder {
    slots: [u16; MAX_ITEMS],
    expected: Option<usize>,
    initialized: usize,
    cursor: Option<[u64; 8]>,
    complete: bool,
}

impl Default for SelectionOrder {
    fn default() -> Self { Self { slots: [0; MAX_ITEMS], expected: None, initialized: 0, cursor: None, complete: false } }
}

impl SelectionOrder {
    pub fn indices(&self) -> &[u16] { &self.slots[..self.expected.unwrap_or(0)] }

    pub fn step_funded(&mut self, ids: &[String], cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<bool>, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        use semio_framework_value_sort::{HeapSortCursor, HeapSortWork};
        if ids.is_empty() || ids.len() > MAX_ITEMS || self.expected.is_some_and(|count| count != ids.len()) { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard selection exceeds capacity")); }
        if self.complete { return Ok(Some(true)); }
        let bytes = std::mem::size_of::<Option<[u64; 8]>>() + 4 * std::mem::size_of::<usize>() + 2 * std::mem::size_of::<u16>() + std::mem::size_of::<Option<bool>>();
        if !admit_scan_turn(cx, "clipboard-selection-order", bytes)? { return Ok(None); }
        if self.expected.is_none() { self.expected = Some(ids.len()); return Ok(Some(false)); }
        if self.initialized < ids.len() {
            let id = &ids[self.initialized];
            if id.is_empty() || id.len() > 4096 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard selection identity exceeds capacity")); }
            self.slots[self.initialized] = self.initialized as u16;
            self.initialized += 1;
            return Ok(Some(false));
        }
        if self.cursor.is_none() { self.cursor = Some(HeapSortCursor::new(ids.len()).snapshot()); return Ok(Some(false)); }
        let mut cursor = HeapSortCursor::from_snapshot(self.cursor.unwrap()).map_err(|_| ValueError::invariant("Clipboard selection order state is invalid"))?;
        let comparison = match cursor.next() {
            HeapSortWork::Advance => None,
            HeapSortWork::Compare { left, right } => Some(ids[self.slots[left] as usize].cmp(&ids[self.slots[right] as usize])),
            HeapSortWork::Swap { left, right } => { self.slots.swap(left, right); None },
            HeapSortWork::Complete => { self.complete = true; return Ok(Some(true)); },
        };
        cursor.advance(comparison).map_err(|_| ValueError::invariant("Clipboard selection order action is invalid"))?;
        self.cursor = Some(cursor.snapshot());
        Ok(Some(false))
    }
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub enum FrameReferenceKind { Story, Link }

#[derive(semio_framework_value::RetireOwned)]
pub struct FrameReferenceOrder {
    slots: [u16; MAX_ITEMS],
    kind: FrameReferenceKind,
    at: usize,
    count: usize,
    cursor: Option<[u64; 8]>,
    unique_at: usize,
    pub unique: usize,
    pub complete: bool,
}

impl FrameReferenceOrder {
    pub fn new(kind: FrameReferenceKind) -> Self { Self { slots: [0; MAX_ITEMS], kind, at: 0, count: 0, cursor: None, unique_at: 0, unique: 0, complete: false } }

    fn reference<'a>(kind: FrameReferenceKind, page: &'a semio_s_artifact_layout_layout_model::Page, selected: &[usize], slot: u16) -> Result<Option<&'a str>, semio_framework_value::ValueError> {
        let index = *selected.get(slot as usize).ok_or_else(|| semio_framework_value::ValueError::invariant("Clipboard frame reference slot is absent"))?;
        let frame = page.frames.get(index).ok_or_else(|| semio_framework_value::ValueError::invariant("Clipboard frame reference is absent"))?;
        Ok(match (kind, frame) { (FrameReferenceKind::Story, Frame::Text { story_id, .. }) => Some(story_id.as_str()), (FrameReferenceKind::Link, Frame::Image { link_id, .. } | Frame::Card { link_id: Some(link_id), .. }) => Some(link_id.as_str()), _ => None })
    }

    pub fn step(&mut self, page: &semio_s_artifact_layout_layout_model::Page, selected: &[usize], cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        use semio_framework_value_sort::{HeapSortCursor, HeapSortWork};
        if self.complete { return Ok(true); }
        if selected.len() > MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard frame references exceed capacity")); }
        let bytes = std::mem::size_of::<Option<[u64; 8]>>() + 6 * std::mem::size_of::<usize>() + 2 * std::mem::size_of::<u16>() + std::mem::size_of::<bool>();
        if !admit_scan_turn(cx, "clipboard-reference-index", bytes)? { return Ok(false); }
        if self.at < selected.len() {
            if let Some(id) = Self::reference(self.kind, page, selected, self.at as u16)? {
                if id.is_empty() || id.len() > 4096 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard content reference exceeds capacity")); }
                self.slots[self.count] = self.at as u16; self.count += 1;
            }
            self.at += 1; return Ok(false);
        }
        if self.cursor.is_none() { self.cursor = Some(HeapSortCursor::new(self.count).snapshot()); return Ok(false); }
        let mut cursor = HeapSortCursor::from_snapshot(self.cursor.unwrap()).map_err(|_| ValueError::invariant("Clipboard reference order state is invalid"))?;
        let kind = self.kind;
        let reference = |slot| Self::reference(kind, page, selected, slot)?.ok_or_else(|| ValueError::invariant("Clipboard sorted reference is absent"));
        let comparison = match cursor.next() {
            HeapSortWork::Advance => None,
            HeapSortWork::Compare { left, right } => Some(reference(self.slots[left])?.cmp(reference(self.slots[right])?)),
            HeapSortWork::Swap { left, right } => { self.slots.swap(left, right); None },
            HeapSortWork::Complete => {
                if self.unique_at < self.count {
                    let index = self.unique_at;
                    if index == 0 || reference(self.slots[index])? != reference(self.slots[index - 1])? { self.unique += 1; }
                    self.unique_at += 1; return Ok(false);
                }
                self.complete = true; return Ok(true);
            },
        };
        cursor.advance(comparison).map_err(|_| ValueError::invariant("Clipboard reference ordering action is invalid"))?;
        self.cursor = Some(cursor.snapshot());
        Ok(false)
    }

    pub fn contains(&self, page: &semio_s_artifact_layout_layout_model::Page, selected: &[usize], id: &str) -> Result<bool, semio_framework_value::ValueError> {
        if !self.complete { return Err(semio_framework_value::ValueError::invariant("Clipboard reference order is not ready")); }
        let mut low = 0; let mut high = self.count;
        while low < high {
            let mid = low + (high - low) / 2;
            let key = Self::reference(self.kind, page, selected, self.slots[mid])?.ok_or_else(|| semio_framework_value::ValueError::invariant("Clipboard sorted reference is absent"))?;
            match key.cmp(id) { std::cmp::Ordering::Less => low = mid + 1, std::cmp::Ordering::Greater => high = mid, std::cmp::Ordering::Equal => return Ok(true) }
        }
        Ok(false)
    }
}

#[derive(Default, semio_framework_value::RetireOwned)]
pub struct ContentScan { at: usize, matched: usize }

pub enum ContentStep { Progress, Found(usize), Complete }

impl ContentScan {
    pub fn step(&mut self, document: &LayoutSnapshot, page: &semio_s_artifact_layout_layout_model::Page, selected: &[usize], order: &FrameReferenceOrder, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<ContentStep>, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if !order.complete { return Err(ValueError::invariant("Clipboard dependency index is not ready")); }
        if !admit_scan_turn(cx, "clipboard-content", std::mem::size_of::<Self>() + std::mem::size_of::<Option<ContentStep>>())? { return Ok(None); }
        if order.unique == 0 { return Ok(Some(ContentStep::Complete)); }
        let id = match order.kind { FrameReferenceKind::Story => document.stories.get(self.at).map(|row| row.id.as_str()), FrameReferenceKind::Link => document.links.get(self.at).map(|row| row.id.as_str()) };
        let Some(id) = id else {
            if self.matched != order.unique { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard frame content is missing")); }
            return Ok(Some(ContentStep::Complete));
        };
        let index = self.at; self.at += 1;
        if order.contains(page, selected, id)? { self.matched += 1; Ok(Some(ContentStep::Found(index))) } else { Ok(Some(ContentStep::Progress)) }
    }
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub enum StyleReferenceKind { Paragraph, Character }

#[derive(semio_framework_value::RetireOwned)]
pub struct StyleReferenceIndex {
    slots: [u64; MAX_ITEMS],
    kind: StyleReferenceKind,
    pub count: usize,
    pending: Option<u64>,
    low: usize,
    high: usize,
    shift: usize,
    shifting: bool,
}

impl StyleReferenceIndex {
    pub fn new(kind: StyleReferenceKind) -> Self { Self { slots: [0; MAX_ITEMS], kind, count: 0, pending: None, low: 0, high: 0, shift: 0, shifting: false } }

    fn reference<'a>(kind: StyleReferenceKind, document: &'a LayoutSnapshot, key: u64) -> Result<Option<&'a str>, semio_framework_value::ValueError> {
        let story = (key >> 32) as usize;
        let run = (key & u64::from(u32::MAX)) as usize;
        let row = document.stories.get(story).and_then(|story| story.style_runs.get(run)).ok_or_else(|| semio_framework_value::ValueError::invariant("Clipboard style reference is absent"))?;
        Ok(match kind { StyleReferenceKind::Paragraph => row.paragraph_style_id.as_deref(), StyleReferenceKind::Character => row.character_style_id.as_deref() })
    }

    pub fn step(&mut self, document: &LayoutSnapshot, story: usize, run: usize, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let source = document.stories.get(story).ok_or_else(|| ValueError::invariant("Clipboard original story is absent"))?;
        if source.style_runs.len() > MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard story runs exceed capacity")); }
        let story = u32::try_from(story).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard story index exceeds capacity"))?;
        let run = u32::try_from(run).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard style-run index exceeds capacity"))?;
        let key = (u64::from(story) << 32) | u64::from(run);
        if self.pending.is_some_and(|pending| pending != key) { return Err(ValueError::invariant("Clipboard style insertion changed original input")); }
        let Some(id) = Self::reference(self.kind, document, key)? else { return Ok(true) };
        if id.is_empty() || id.len() > 4096 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard style reference exceeds capacity")); }
        let bytes = std::mem::size_of::<Option<u64>>() + 6 * std::mem::size_of::<usize>() + 2 * std::mem::size_of::<u64>() + std::mem::size_of::<bool>() + std::mem::size_of::<u8>();
        if !admit_scan_turn(cx, "clipboard-style-index", bytes)? { return Ok(false); }
        if self.pending.is_none() { self.pending = Some(key); self.low = 0; self.high = self.count; self.shifting = false; return Ok(false); }
        if !self.shifting {
            if self.low < self.high {
                let mid = self.low + (self.high - self.low) / 2;
                let old = Self::reference(self.kind, document, self.slots[mid])?.ok_or_else(|| ValueError::invariant("Clipboard indexed style is absent"))?;
                match old.cmp(id) {
                    std::cmp::Ordering::Less => self.low = mid + 1,
                    std::cmp::Ordering::Greater => self.high = mid,
                    std::cmp::Ordering::Equal => { self.pending = None; return Ok(true); },
                }
                return Ok(false);
            }
            if self.count == MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard styles exceed capacity")); }
            self.shift = self.count; self.shifting = true; return Ok(false);
        }
        if self.shift > self.low { self.slots[self.shift] = self.slots[self.shift - 1]; self.shift -= 1; return Ok(false); }
        self.slots[self.low] = key; self.count += 1; self.pending = None; self.shifting = false; Ok(true)
    }

    pub fn contains(&self, document: &LayoutSnapshot, id: &str) -> Result<bool, semio_framework_value::ValueError> {
        if self.pending.is_some() { return Err(semio_framework_value::ValueError::invariant("Clipboard style index has an unfinished insertion")); }
        let mut low = 0; let mut high = self.count;
        while low < high {
            let mid = low + (high - low) / 2;
            let key = Self::reference(self.kind, document, self.slots[mid])?.ok_or_else(|| semio_framework_value::ValueError::invariant("Clipboard indexed style is absent"))?;
            match key.cmp(id) { std::cmp::Ordering::Less => low = mid + 1, std::cmp::Ordering::Greater => high = mid, std::cmp::Ordering::Equal => return Ok(true) }
        }
        Ok(false)
    }
}

#[derive(Default, semio_framework_value::RetireOwned)]
pub struct StyleScan { at: usize, matched: usize }

impl StyleScan {
    pub fn step(&mut self, document: &LayoutSnapshot, index: &StyleReferenceIndex, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<ContentStep>, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if index.pending.is_some() { return Err(ValueError::invariant("Clipboard style index is unfinished")); }
        if !admit_scan_turn(cx, "clipboard-styles", std::mem::size_of::<Self>() + std::mem::size_of::<Option<ContentStep>>())? { return Ok(None); }
        if index.count == 0 { return Ok(Some(ContentStep::Complete)); }
        let id = match index.kind { StyleReferenceKind::Paragraph => document.paragraph_styles.get(self.at).map(|row| row.id.as_str()), StyleReferenceKind::Character => document.character_styles.get(self.at).map(|row| row.id.as_str()) };
        let Some(id) = id else {
            if self.matched != index.count { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard text style is missing")); }
            return Ok(Some(ContentStep::Complete));
        };
        let at = self.at; self.at += 1;
        if index.contains(document, id)? { self.matched += 1; Ok(Some(ContentStep::Found(at))) } else { Ok(Some(ContentStep::Progress)) }
    }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct ClipboardReferences {
    pub stories: FrameReferenceOrder,
    pub links: FrameReferenceOrder,
    story_scan: ContentScan,
    link_scan: ContentScan,
    paragraph_scan: StyleScan,
    character_scan: StyleScan,
    story_current: Option<usize>,
    run: usize,
    side: u8,
    stories_done: bool,
    links_done: bool,
    paragraph_done: bool,
    character_done: bool,
    pub paragraph: StyleReferenceIndex,
    pub character: StyleReferenceIndex,
    pub complete: bool,
}

impl ClipboardReferences {
    pub fn new() -> Self {
        Self { stories: FrameReferenceOrder::new(FrameReferenceKind::Story), links: FrameReferenceOrder::new(FrameReferenceKind::Link), story_scan: Default::default(), link_scan: Default::default(), paragraph_scan: Default::default(), character_scan: Default::default(), story_current: None, run: 0, side: 0, stories_done: false, links_done: false, paragraph_done: false, character_done: false, paragraph: StyleReferenceIndex::new(StyleReferenceKind::Paragraph), character: StyleReferenceIndex::new(StyleReferenceKind::Character), complete: false }
    }

    pub fn step(&mut self, document: &LayoutSnapshot, page: &semio_s_artifact_layout_layout_model::Page, selected: &[usize], cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if self.complete { return Ok(true); }
        if !self.stories.complete { self.stories.step(page, selected, cx)?; return Ok(false); }
        if !self.stories_done {
            let Some(story_index) = self.story_current else {
                match self.story_scan.step(document, page, selected, &self.stories, cx)? {
                    Some(ContentStep::Found(index)) => self.story_current = Some(index),
                    Some(ContentStep::Complete) => self.stories_done = true,
                    _ => {},
                }
                return Ok(false);
            };
            let story = document.stories.get(story_index).ok_or_else(|| ValueError::invariant("Clipboard original story disappeared"))?;
            if story.style_runs.len() > MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard story runs exceed capacity")); }
            let Some(run) = story.style_runs.get(self.run) else {
                if !admit_scan_turn(cx, "clipboard-story-complete", std::mem::size_of::<Option<usize>>() + std::mem::size_of::<usize>() + std::mem::size_of::<u8>())? { return Ok(false); }
                self.story_current = None; self.run = 0; self.side = 0; return Ok(false);
            };
            if self.side == 0 {
                if run.paragraph_style_id.is_none() {
                    if !admit_scan_turn(cx, "clipboard-style-reference", std::mem::size_of::<u8>())? { return Ok(false); }
                    self.side = 1;
                } else if self.paragraph.step(document, story_index, self.run, cx)? { self.side = 1; }
            } else if run.character_style_id.is_none() {
                if !admit_scan_turn(cx, "clipboard-style-reference", std::mem::size_of::<usize>() + std::mem::size_of::<u8>())? { return Ok(false); }
                self.run += 1; self.side = 0;
            } else if self.character.step(document, story_index, self.run, cx)? { self.run += 1; self.side = 0; }
            return Ok(false);
        }
        if !self.links.complete { self.links.step(page, selected, cx)?; return Ok(false); }
        if !self.links_done {
            if matches!(self.link_scan.step(document, page, selected, &self.links, cx)?, Some(ContentStep::Complete)) { self.links_done = true; }
            return Ok(false);
        }
        if !self.paragraph_done {
            if matches!(self.paragraph_scan.step(document, &self.paragraph, cx)?, Some(ContentStep::Complete)) { self.paragraph_done = true; }
            return Ok(false);
        }
        if !self.character_done {
            if matches!(self.character_scan.step(document, &self.character, cx)?, Some(ContentStep::Complete)) { self.character_done = true; }
            return Ok(false);
        }
        if !admit_scan_turn(cx, "clipboard-dependencies-complete", std::mem::size_of::<bool>())? { return Ok(false); }
        self.complete = true; Ok(true)
    }
}

#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PageScan { index: usize }

pub enum PageStep { Progress, Found(usize), Missing }

impl PageScan {
    pub fn step_funded(&mut self, document: &LayoutSnapshot, id: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<PageStep>, semio_framework_value::ValueError> {
        if !admit_scan_turn(cx, "clipboard-page", std::mem::size_of::<Self>() + std::mem::size_of::<Option<PageStep>>())? { return Ok(None); }
        Ok(Some(self.step(document, id)))
    }

    pub fn step(&mut self, document: &LayoutSnapshot, id: &str) -> PageStep {
        let Some(page) = document.pages.get(self.index) else { return PageStep::Missing };
        let index = self.index;
        self.index += 1;
        if page.id == id { PageStep::Found(index) } else { PageStep::Progress }
    }
}

#[derive(Default, semio_framework_value::RetireOwned)]
pub struct SelectionScan { frame: usize }

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub enum SelectionStep { Progress, Selected(usize), Complete }

impl SelectionScan {
    pub fn step_funded<T: AsRef<str>>(&mut self, page: &semio_s_artifact_layout_layout_model::Page, ids: &[T], cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<SelectionStep>, semio_framework_value::ValueError> {
        if !admit_scan_turn(cx, "clipboard-selection", std::mem::size_of::<Self>() + std::mem::size_of::<Option<SelectionStep>>())? { return Ok(None); }
        Ok(Some(self.step(page, ids)))
    }

    pub fn step_indexed_funded(&mut self, page: &semio_s_artifact_layout_layout_model::Page, ids: &[String], order: &SelectionOrder, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<SelectionStep>, semio_framework_value::ValueError> {
        if !order.complete || order.expected != Some(ids.len()) { return Err(semio_framework_value::ValueError::invariant("Clipboard selection order is unavailable")); }
        if !admit_scan_turn(cx, "clipboard-selection", std::mem::size_of::<Self>() + std::mem::size_of::<Option<SelectionStep>>())? { return Ok(None); }
        let Some(frame) = page.frames.get(self.frame) else { return Ok(Some(SelectionStep::Complete)) };
        let index = self.frame;
        self.frame += 1;
        let found = order.indices().binary_search_by(|slot| ids[*slot as usize].as_str().cmp(frame.id())).is_ok();
        Ok(Some(if found { SelectionStep::Selected(index) } else { SelectionStep::Progress }))
    }

    pub fn step<T: AsRef<str>>(&mut self, page: &semio_s_artifact_layout_layout_model::Page, ids: &[T]) -> SelectionStep {
        let Some(frame) = page.frames.get(self.frame) else { return SelectionStep::Complete };
        let index = self.frame;
        self.frame += 1;
        if ids.binary_search_by(|id| id.as_ref().cmp(frame.id())).is_ok() { SelectionStep::Selected(index) } else { SelectionStep::Progress }
    }
}

fn lock_step_funded(scan: &mut semio_s_artifact_layout_layout_model::LayerLockScan, document: &LayoutSnapshot, page: &semio_s_artifact_layout_layout_model::Page, layer_id: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_s_artifact_layout_layout_model::LayerLockStep>, semio_framework_value::ValueError> {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    if layer_id.len() > 4096 || page.parent_page_id.as_ref().is_some_and(|id| id.len() > 4096) { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard layer identity exceeds capacity")); }
    if !admit_scan_turn(cx, "clipboard-locks", std::mem::size_of::<semio_s_artifact_layout_layout_model::LayerLockScan>() + std::mem::size_of::<Option<semio_s_artifact_layout_layout_model::LayerLockStep>>())? { return Ok(None); }
    Ok(Some(scan.step(document, page, layer_id)))
}

#[derive(semio_framework_value::RetireOwned)]
pub struct SelectionPlan {
    page_scan: PageScan,
    pub page: Option<usize>,
    order: SelectionOrder,
    unique_at: usize,
    unique: usize,
    scan: SelectionScan,
    pending: Option<SelectionStep>,
    counted: bool,
    matched: usize,
    lock: Option<semio_s_artifact_layout_layout_model::LayerLockScan>,
    lock_result: Option<bool>,
    selected: [usize; MAX_ITEMS],
    count: usize,
    cut: bool,
    pub complete: bool,
}

impl SelectionPlan {
    pub fn new(cut: bool) -> Self {
        Self { page_scan: Default::default(), page: None, order: Default::default(), unique_at: 0, unique: 0, scan: Default::default(), pending: None, counted: false, matched: 0, lock: None, lock_result: None, selected: [0; MAX_ITEMS], count: 0, cut, complete: false }
    }

    pub fn selected(&self) -> &[usize] { &self.selected[..self.count] }

    pub fn step(&mut self, document: &LayoutSnapshot, page_id: &str, ids: &[String], cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        use semio_s_artifact_layout_layout_model::LayerLockStep;
        if self.complete { return Ok(true); }
        if page_id.is_empty() || ids.is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard selection or page is empty")); }
        if page_id.len() > 4096 || ids.len() > MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard selection or page exceeds capacity")); }
        if self.page.is_none() {
            match self.page_scan.step_funded(document, page_id, cx)? {
                Some(PageStep::Found(index)) => self.page = Some(index),
                Some(PageStep::Missing) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard window page is missing")),
                _ => {},
            }
            return Ok(false);
        }
        if !self.order.complete { self.order.step_funded(ids, cx)?; return Ok(false); }
        if self.unique_at < ids.len() {
            if !admit_scan_turn(cx, "clipboard-selection-unique", 2 * std::mem::size_of::<usize>())? { return Ok(false); }
            let index = self.unique_at;
            let slots = self.order.indices();
            if index == 0 || ids[slots[index] as usize] != ids[slots[index - 1] as usize] { self.unique += 1; }
            self.unique_at += 1;
            return Ok(false);
        }
        let page = document.pages.get(self.page.unwrap()).ok_or_else(|| ValueError::invariant("Clipboard original page disappeared"))?;
        if self.pending.is_none() {
            match self.scan.step_indexed_funded(page, ids, &self.order, cx)? {
                Some(SelectionStep::Progress) | None => {},
                other => self.pending = other,
            }
            return Ok(false);
        }
        let bytes = 4 * std::mem::size_of::<usize>() + std::mem::size_of::<Option<SelectionStep>>() + std::mem::size_of::<Option<semio_s_artifact_layout_layout_model::LayerLockScan>>() + std::mem::size_of::<Option<bool>>();
        match self.pending.unwrap() {
            SelectionStep::Complete => {
                if !self.cut && self.matched != self.unique { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard selection is missing")); }
                if !admit_scan_turn(cx, "clipboard-selection-complete", bytes)? { return Ok(false); }
                self.pending = None; self.complete = true; Ok(true)
            },
            SelectionStep::Selected(index) => {
                let frame = page.frames.get(index).ok_or_else(|| ValueError::invariant("Clipboard original frame disappeared"))?;
                if !self.counted {
                    if !admit_scan_turn(cx, "clipboard-selection-count", bytes)? { return Ok(false); }
                    self.counted = true; self.matched += 1; return Ok(false);
                }
                if self.cut && frame.locked() {
                    if !admit_scan_turn(cx, "clipboard-selection-locked", bytes)? { return Ok(false); }
                    self.pending = None; self.counted = false; return Ok(false);
                }
                if self.cut && self.lock.is_none() {
                    if !admit_scan_turn(cx, "clipboard-locks", bytes)? { return Ok(false); }
                    self.lock = Some(Default::default()); return Ok(false);
                }
                if self.cut && self.lock_result.is_none() {
                    match lock_step_funded(self.lock.as_mut().unwrap(), document, page, frame.layer_id(), cx)? {
                        Some(LayerLockStep::Locked) => self.lock_result = Some(false),
                        Some(LayerLockStep::Editable) => self.lock_result = Some(true),
                        _ => {},
                    }
                    return Ok(false);
                }
                if !admit_scan_turn(cx, "clipboard-selection-record", bytes)? { return Ok(false); }
                if !self.cut || self.lock_result == Some(true) {
                    if self.count == MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard selection exceeds capacity")); }
                    self.selected[self.count] = index; self.count += 1;
                }
                self.pending = None; self.counted = false; self.lock = None; self.lock_result = None; Ok(false)
            },
            SelectionStep::Progress => Err(ValueError::invariant("Clipboard selection retained an empty scan turn")),
        }
    }
}


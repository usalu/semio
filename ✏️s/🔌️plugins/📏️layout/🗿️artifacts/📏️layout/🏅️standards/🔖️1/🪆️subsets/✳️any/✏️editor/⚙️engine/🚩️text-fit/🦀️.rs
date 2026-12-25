//! 🚩️ Which text frames end their thread before their story does, and which stories hold characters no font covers, answered
//! by the layout canvas and export share. One check runs per frame in bounded slices; its answer is kept until the pages,
//! stories or styles change.
use crate::scene::paragraph::{LayoutParagraphState, LayoutParagraphTurn};
use semio_framework_job::{allocate_operation_id, default_now_us, root_cancel_token, Generation, StepBudget, StepContext};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Frame;
use std::cell::RefCell;
use std::mem::ManuallyDrop;

/// ⏱️ The time one call spends before it reports how far the check is.
const SLICE_US: u64 = 40_000;
const TURN_FUEL: u64 = 1 << 20;
const TURN_US: u64 = 1_000_000;
const RETIRE_BODY_BYTES: usize = 4096;
const RETIRE_TURNS: usize = 1 << 22;
const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

/// 🖼️ A frame on a page that has no room left for the rest of its story.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OversetFrame {
    pub page_index: usize,
    pub frame_id: String,
}

/// 🔲️ The characters of one story that are painted as the missing-glyph box, at the first frame that shows one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UncoveredText {
    pub page_index: usize,
    pub frame_id: String,
    pub story_id: String,
    pub characters: String,
}

/// 🔢️ The most distinct characters one story's finding names.
const UNCOVERED_CHARACTERS: usize = 32;

/// 📶️ How far the check of one document is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextFit {
    Checking { done: usize, total: usize },
    Checked(Vec<OversetFrame>),
    /// 🧱️ The text frames of the document cannot be laid out, for the named reason.
    Failed(String),
}

struct Run {
    document: Box<LayoutSnapshot>,
    text: ManuallyDrop<LayoutParagraphState>,
    page: usize,
    parent: bool,
    frame: usize,
    open: bool,
    found: Vec<OversetFrame>,
    uncovered: Vec<UncoveredText>,
}

struct Check {
    seen: LayoutSnapshot,
    run: Option<Run>,
    result: TextFit,
    uncovered: Vec<UncoveredText>,
}

thread_local! {
    static CHECK: RefCell<Option<Check>> = const { RefCell::new(None) };
}

/// 🧮️ One funded effect under a turn of its own.
fn funded<R>(run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> Result<R, String> {
    let now = default_now_us().ok_or("layout-text-fit-clock")?;
    let budget = StepBudget::from_duration(TURN_FUEL, now, TURN_US, GRANT).ok_or("layout-text-fit-budget")?;
    let mut sequence = 0;
    let mut progress = Default::default();
    let mut cx = StepContext::new(allocate_operation_id(), Generation(1), budget, root_cancel_token(), default_now_us, &mut sequence, &mut progress);
    let (value, work) = cx.with_original_effect(GRANT, |_, effect| run(effect)).map_err(|error| error.to_string())?.ok_or("layout-text-fit-turn")?;
    cx.consume_work(work);
    Ok(value)
}

/// ♻️ Returns everything the paragraph owner retains.
fn retire(text: LayoutParagraphState) {
    let mut owner = match ControlledRetirement::new(text) {
        Ok(owner) => owner,
        Err((_, text)) => return ControlledRetirement::retain(text).abandon(),
    };
    for _ in 0..RETIRE_TURNS {
        if owner.terminal_is_empty() {
            return;
        }
        let stepped = funded(|effect| {
            let _ = owner.step(RETIRE_BODY_BYTES, effect);
            crate::scene::metadata_index::record_native_step(effect)
        });
        if !matches!(stepped, Ok(Ok(()))) {
            break;
        }
    }
    if !owner.terminal_is_empty() {
        owner.abandon();
    }
}

/// 🧹️ A copy the shared layout accepts: a text frame without its story stands as a plain frame, and a thread ends where its
/// next frame is no text frame.
fn layoutable(document: &LayoutSnapshot) -> Box<LayoutSnapshot> {
    let mut copy = Box::new(document.clone());
    let stories: std::collections::HashSet<&str> = document.stories.iter().map(|story| story.id.as_str()).collect();
    let lists = copy.pages.iter_mut().map(|page| &mut page.frames).chain(copy.parent_pages.iter_mut().map(|page| &mut page.frames));
    for frames in lists {
        for frame in frames.iter_mut() {
            let Frame::Text { id, layer_id, bounds, locked, visible, story_id, .. } = frame else { continue };
            if !stories.contains(story_id.as_str()) {
                *frame = Frame::Rect { id: std::mem::take(id), layer_id: std::mem::take(layer_id), bounds: bounds.clone(), locked: *locked, visible: *visible, fill: None, stroke: None };
            }
        }
        let texts: std::collections::HashSet<String> = frames.iter().filter(|frame| matches!(frame, Frame::Text { .. })).map(|frame| frame.id().to_owned()).collect();
        for frame in frames.iter_mut() {
            let Frame::Text { thread_next, .. } = frame else { continue };
            if thread_next.as_ref().is_some_and(|next| !texts.contains(next)) {
                *thread_next = None;
            }
        }
    }
    copy
}

fn frames_of(document: &LayoutSnapshot, page: usize, parent: bool) -> &[Frame] {
    let Some(page) = document.pages.get(page) else { return &[] };
    if !parent {
        return &page.frames;
    }
    page.parent_page_id.as_ref().and_then(|id| document.parent_pages.iter().find(|parent| parent.id == *id)).map_or(&[][..], |parent| parent.frames.as_slice())
}

impl Run {
    fn new(document: &LayoutSnapshot) -> Self {
        Self { document: layoutable(document), text: ManuallyDrop::new(LayoutParagraphState::new()), page: 0, parent: true, frame: 0, open: false, found: Vec::new(), uncovered: Vec::new() }
    }

    /// 👣️ One bounded turn; `true` once every thread was answered.
    fn advance(&mut self) -> Result<bool, String> {
        let document = &*self.document;
        let text = &mut *self.text;
        if !text.flow_projection_ready() {
            funded(|effect| {
                let result = text.prepare_flow_projection(document, effect);
                crate::scene::metadata_index::record_native_step(effect)?;
                result
            })?
            .map_err(|error| error.to_string())?;
            return Ok(false);
        }
        if self.open {
            let turn = funded(|effect| {
                let result = text.advance_one_funded(document, None, effect);
                crate::scene::metadata_index::record_native_step(effect)?;
                result
            })?
            .map_err(|error| error.to_string())?;
            if let LayoutParagraphTurn::Glyph(row) = turn {
                if text.glyph(row.source, row.glyph).map_err(|error| error.to_string())?.glyph == 0 {
                    let cluster = text.glyph_cluster(document, row.source, row.glyph).map_err(|error| error.to_string())?;
                    if let Some(frame @ Frame::Text { story_id, .. }) = frames_of(document, self.page, self.parent).get(self.frame) {
                        note_uncovered(&mut self.uncovered, self.page, frame.id(), story_id, cluster.text);
                    }
                }
            }
            if let LayoutParagraphTurn::Complete = turn {
                let tail = matches!(frames_of(document, self.page, self.parent).get(self.frame), Some(Frame::Text { thread_next: None, .. }));
                if tail && text.overset_bounds(document, None, self.page, self.parent, self.frame)?.is_some() {
                    if let Some(frame) = frames_of(document, self.page, self.parent).get(self.frame) {
                        self.found.push(OversetFrame { page_index: self.page, frame_id: frame.id().to_owned() });
                    }
                }
                self.open = false;
                self.frame += 1;
            }
            return Ok(false);
        }
        if self.page >= document.pages.len() {
            return Ok(true);
        }
        match frames_of(document, self.page, self.parent).get(self.frame) {
            Some(Frame::Text { .. }) => {
                text.begin_addressed_frame(document, self.page, self.parent, self.frame, false)?;
                self.open = true;
            }
            Some(_) => self.frame += 1,
            None => {
                self.frame = 0;
                if !self.parent {
                    self.page += 1;
                }
                self.parent = !self.parent;
            }
        }
        Ok(false)
    }
}

/// ➕️ Adds the characters of one boxed cluster to its story's finding.
fn note_uncovered(found: &mut Vec<UncoveredText>, page_index: usize, frame_id: &str, story_id: &str, cluster: &str) {
    let at = found.iter().position(|finding| finding.story_id == story_id).unwrap_or_else(|| {
        found.push(UncoveredText { page_index, frame_id: frame_id.to_owned(), story_id: story_id.to_owned(), characters: String::new() });
        found.len() - 1
    });
    let characters = &mut found[at].characters;
    for scalar in cluster.chars() {
        if characters.chars().count() < UNCOVERED_CHARACTERS && !characters.contains(scalar) {
            characters.push(scalar);
        }
    }
}

impl Check {
    fn new(document: &LayoutSnapshot) -> Self {
        let mut seen = document.clone();
        seen.links.clear();
        Self { seen, run: Some(Run::new(document)), result: TextFit::Checking { done: 0, total: document.pages.len() }, uncovered: Vec::new() }
    }

    fn answers(&self, document: &LayoutSnapshot) -> bool {
        self.seen.pages == document.pages && self.seen.parent_pages == document.parent_pages && self.seen.stories == document.stories && self.seen.paragraph_styles == document.paragraph_styles && self.seen.character_styles == document.character_styles
    }

    fn finish(&mut self, result: TextFit) {
        if let Some(run) = self.run.take() {
            retire(ManuallyDrop::into_inner(run.text));
        }
        self.result = result;
    }

    fn slice(&mut self) {
        let end = default_now_us().map(|now| now.saturating_add(SLICE_US));
        while let Some(run) = self.run.as_mut() {
            match run.advance() {
                Ok(false) => {}
                Ok(true) => {
                    let found = std::mem::take(&mut run.found);
                    self.uncovered = std::mem::take(&mut run.uncovered);
                    return self.finish(TextFit::Checked(found));
                }
                Err(reason) => return self.finish(TextFit::Failed(reason)),
            }
            if default_now_us().zip(end).is_none_or(|(now, end)| now >= end) {
                break;
            }
        }
        if let Some(run) = self.run.as_ref() {
            self.result = TextFit::Checking { done: run.page, total: run.document.pages.len() };
        }
    }
}

/// 🚩️ The overset frames of `document`, or how far the check is; call again with the same document to carry it on.
pub fn text_fit(document: &LayoutSnapshot) -> TextFit {
    CHECK.with_borrow_mut(|slot| {
        if !slot.as_ref().is_some_and(|check| check.answers(document)) {
            if let Some(mut previous) = slot.take() {
                previous.finish(TextFit::Failed(String::new()));
            }
            *slot = Some(Check::new(document));
        }
        let check = slot.as_mut().expect("the check was just admitted");
        check.slice();
        check.result.clone()
    })
}

/// 🔲️ The boxed characters of the document the last finished [`text_fit`] check answered, one finding per story.
pub fn uncovered_text(document: &LayoutSnapshot) -> Vec<UncoveredText> {
    CHECK.with_borrow(|slot| slot.as_ref().filter(|check| check.answers(document)).map_or_else(Vec::new, |check| check.uncovered.clone()))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

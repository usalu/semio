//! 📍️ Which frame holds a byte of a story, answered by the layout canvas and export share, in bounded funded turns.
use crate::scene::paragraph::{LayoutGlyphPlace, LayoutParagraphState, LayoutParagraphTurn};
use semio_framework_value::retirement::RetireOwned;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Frame;

/// 🖼️ The frame that shows a byte of a story: its page, and the box `[x, y, width, height]` in page units around the line
/// of the byte's glyph.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameHolding {
    pub page_index: usize,
    pub frame_id: String,
    pub parent: bool,
    pub area: [f64; 4],
}

#[derive(semio_framework_value::RetireOwned)]
pub struct Owners {
    text: LayoutParagraphState,
    story_id: String,
}

/// 🔎️ Walks the frames of one story page by page, parent frames first, until one holds the byte.
pub struct FrameHoldingWork {
    owners: Owners,
    byte: usize,
    page: usize,
    parent: bool,
    frame: usize,
    open: bool,
    span: Option<(usize, usize)>,
    area: Option<[f64; 4]>,
    found: Option<Option<FrameHolding>>,
}

impl RetireOwned for FrameHoldingWork {
    type RetirementCursor = <Owners as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        self.owners.retirement_seed()
    }
    fn retirement_birth_bytes(&self) -> Option<usize> {
        self.owners.retirement_birth_bytes()
    }
    fn controlled_retirement_supported() -> bool {
        true
    }
}

/// 📦️ The upright box around the line of one glyph, turned with its frame.
fn line_box(place: &LayoutGlyphPlace) -> [f64; 4] {
    let (sin, cos) = f64::from(place.rotation).sin_cos();
    let [cx, cy] = place.center.map(f64::from);
    let (left, top) = (place.left, place.baseline - place.size * 0.8);
    let corners = [[left, top], [left + place.advance, top], [left + place.advance, top + place.size], [left, top + place.size]].map(|[x, y]| [cx + (x - cx) * cos - (y - cy) * sin, cy + (x - cx) * sin + (y - cy) * cos]);
    let low = corners.iter().fold([f64::INFINITY; 2], |low, point| [low[0].min(point[0]), low[1].min(point[1])]);
    let high = corners.iter().fold([f64::NEG_INFINITY; 2], |high, point| [high[0].max(point[0]), high[1].max(point[1])]);
    [low[0], low[1], high[0] - low[0], high[1] - low[1]]
}

impl FrameHoldingWork {
    pub fn new(story_id: &str, byte: usize) -> Self {
        Self { owners: Owners { text: LayoutParagraphState::new(), story_id: story_id.into() }, byte, page: 0, parent: true, frame: 0, open: false, span: None, area: None, found: None }
    }

    /// 👣️ One turn over the same `snapshot`; `Some(None)` when no frame shows the byte, because it is overset or unplaced.
    pub fn advance(&mut self, snapshot: &LayoutSnapshot, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Option<FrameHolding>>, semio_framework_job::OriginalTurnFailure> {
        if self.found.is_some() || cx.should_yield() || cx.is_cancelled() {
            return Ok(self.found.clone());
        }
        let text = &mut self.owners.text;
        if !text.flow_projection_ready() {
            cx.set_stage("layout.find.text-flow");
            let grant = cx.retained_grant();
            if let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
                let result = text.prepare_flow_projection(snapshot, effect);
                crate::scene::metadata_index::record_native_step(effect)?;
                result
            })? {
                cx.consume_work(work);
                cx.consume_retained(text.flow_projection_last_receipt())?;
                result?;
            }
            return Ok(None);
        }
        if self.open {
            cx.set_stage("layout.find.paragraph");
            let grant = cx.retained_grant();
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
                let result = text.advance_one_funded(snapshot, None, effect);
                crate::scene::metadata_index::record_native_step(effect)?;
                result
            })?
            else {
                return Ok(None);
            };
            cx.consume_work(work);
            cx.consume_retained(text.last_receipt())?;
            match result? {
                LayoutParagraphTurn::Pending => {}
                LayoutParagraphTurn::Glyph(row) => {
                    let place = text.glyph_place(snapshot, row).map_err(invalid)?;
                    let (start, end) = self.span.unwrap_or((place.range.start, place.range.end));
                    self.span = Some((start.min(place.range.start), end.max(place.range.end)));
                    if self.area.is_none() && place.range.end > self.byte {
                        self.area = Some(line_box(&place));
                    }
                }
                LayoutParagraphTurn::Complete => {
                    self.open = false;
                    let holds = self.span.take().is_some_and(|(start, end)| start <= self.byte && self.byte < end);
                    match self.area.take().filter(|_| holds) {
                        Some(area) => {
                            let page = &snapshot.pages[self.page];
                            let frames = self.frames(snapshot);
                            self.found = Some(frames.get(self.frame).map(|frame| FrameHolding { page_index: self.page, frame_id: frame.id().into(), parent: self.parent && page.parent_page_id.is_some(), area }));
                        }
                        None => self.frame += 1,
                    }
                }
            }
            return Ok(self.found.clone());
        }
        if self.page >= snapshot.pages.len() {
            self.found = Some(None);
        } else if let Some(frame) = self.frames(snapshot).get(self.frame) {
            let shown = frame.visible() && matches!(frame, Frame::Text { story_id, .. } if *story_id == self.owners.story_id);
            if shown {
                self.owners.text.begin_addressed_frame(snapshot, self.page, self.parent, self.frame, false).map_err(invalid)?;
                self.open = true;
            } else {
                self.frame += 1;
            }
        } else {
            self.frame = 0;
            if !self.parent {
                self.page += 1;
            }
            self.parent = !self.parent;
        }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(self.found.clone())
    }

    fn frames<'a>(&self, snapshot: &'a LayoutSnapshot) -> &'a [Frame] {
        let Some(page) = snapshot.pages.get(self.page) else { return &[] };
        if !self.parent {
            return &page.frames;
        }
        page.parent_page_id.as_ref().and_then(|id| snapshot.parent_pages.iter().find(|parent| parent.id == *id)).map_or(&[][..], |parent| parent.frames.as_slice())
    }
}

fn invalid(code: &'static str) -> semio_framework_value::ValueError {
    semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, code)
}

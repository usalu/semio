//! 🖊️ The stroke coverage of a pixel selection outline: the grown coverage minus the shrunk coverage, with everything
//! outside the canvas unselected, so an edge of the canvas that the selection touches is stroked too. Inside strokes
//! `width` pixels into the selection, outside `width` pixels around it, centred half of both with the odd pixel outside.
//! Grow and shrink are the square filters of the selection refinement, so corners stay sharp like the shape miters.
//!
//! 🔗 Photoshop stroke positions: <https://helpx.adobe.com/photoshop/using/filling-stroking-selections-layers-paths.html>

use semio_framework_pixels::editing::{validate_extent, PixelProgress};
use semio_s_artifact_raster_raster_selection::refinement::{RasterRefinement, RasterRefinementJob, RasterSelectionBounds, RASTER_SELECTION_RADIUS_MAXIMUM};
use semio_s_artifact_raster_raster_selection::RasterSelectionSpan;

/// 📏️ Widest stroke in pixels: the largest radius one grow or shrink takes.
pub const STROKE_WIDTH_MAXIMUM: u32 = RASTER_SELECTION_RADIUS_MAXIMUM;
const PHASE_UNITS: usize = 1000;

/// 🧭️ Where a stroke lies against the outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokePosition {
    Inside,
    Center,
    Outside,
}

impl StrokePosition {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "inside" => Some(Self::Inside),
            "center" => Some(Self::Center),
            "outside" => Some(Self::Outside),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Inside => "inside",
            Self::Center => "center",
            Self::Outside => "outside",
        }
    }

    /// ↔️ Pixels the stroke reaches outward and inward.
    pub const fn radii(self, width: u32) -> (u32, u32) {
        match self {
            Self::Inside => (0, width),
            Self::Center => (width - width / 2, width / 2),
            Self::Outside => (width, 0),
        }
    }
}

enum Stage {
    Restore { span: usize, offset: usize, bounds: Option<RasterSelectionBounds> },
    Pad(usize),
    Grow,
    Shrink,
    Subtract(usize),
    Encode(usize),
    Done,
}

/// 🧵️ One cancellable stroke of a selection given as coverage runs, answered as coverage runs.
pub struct SelectionStrokePipeline {
    width: usize,
    height: usize,
    outward: u32,
    inward: u32,
    source: Vec<u8>,
    outer: Vec<u8>,
    inner: Vec<u8>,
    grow: Option<RasterRefinementJob>,
    shrink: Option<RasterRefinementJob>,
    rows: Vec<RasterSelectionSpan>,
    stage: Stage,
    completed: usize,
}

fn reserved(length: usize) -> Result<Vec<u8>, &'static str> {
    let mut plane = Vec::new();
    plane.try_reserve_exact(length).map_err(|_| "raster.selection.reservation-failed")?;
    plane.resize(length, 0);
    Ok(plane)
}

impl SelectionStrokePipeline {
    pub fn new(width: u32, height: u32, stroke_width: u32, position: StrokePosition) -> Result<Self, &'static str> {
        if !(1..=STROKE_WIDTH_MAXIMUM).contains(&stroke_width) {
            return Err("raster.outline.settings-invalid");
        }
        let count = validate_extent(width, height).map_err(|_| "raster.selection.extent-invalid")?;
        let (outward, inward) = position.radii(stroke_width);
        Ok(Self { width: width as usize, height: height as usize, outward, inward, source: reserved(count)?, outer: Vec::new(), inner: Vec::new(), grow: None, shrink: None, rows: Vec::new(), stage: Stage::Restore { span: 0, offset: 0, bounds: None }, completed: 0 })
    }

    fn padded_index(&self, index: usize) -> usize {
        (index / self.width + 1) * (self.width + 2) + index % self.width + 1
    }

    fn admit(&mut self, bounds: RasterSelectionBounds) -> Result<(), &'static str> {
        let (width, height) = (self.width as u32 + 2, self.height as u32 + 2);
        let padded = RasterSelectionBounds { left: bounds.left + 1, top: bounds.top + 1, right: bounds.right + 1, bottom: bounds.bottom + 1 };
        let area = width as usize * height as usize;
        self.outer = reserved(area)?;
        self.inner = reserved(area)?;
        if self.outward > 0 {
            self.grow = Some(RasterRefinementJob::new(width, height, padded, RasterRefinement::Grow, self.outward)?);
        }
        if self.inward > 0 {
            self.shrink = Some(RasterRefinementJob::new(width, height, padded, RasterRefinement::Shrink, self.inward)?);
        }
        Ok(())
    }

    /// ⏱️ Performs at most `maximum_work` units; `span` answers the selection run at an index, the same run every call.
    pub fn advance(&mut self, span: &dyn Fn(usize) -> Option<RasterSelectionSpan>, maximum_work: usize, continue_work: &mut dyn FnMut() -> bool) -> Result<PixelProgress, &'static str> {
        let count = self.width * self.height;
        let mut work = 0;
        while work < maximum_work && !matches!(self.stage, Stage::Done) && continue_work() {
            let (phase, done, total) = match std::mem::replace(&mut self.stage, Stage::Done) {
                Stage::Restore { span: at, offset, mut bounds } => match span(at) {
                    Some(run) => {
                        let (start, length) = (run.start as usize, run.length as usize);
                        if start.checked_add(length).is_none_or(|end| end > count) || run.coverage > 255 {
                            return Err("raster.selection.extent-invalid");
                        }
                        let take = (length - offset).min(maximum_work - work);
                        self.source[start + offset..start + offset + take].fill(run.coverage as u8);
                        if run.coverage > 0 {
                            RasterSelectionBounds::include_span(&mut bounds, start + offset, take, self.width);
                        }
                        work += take.max(1);
                        let (next, resume) = if offset + take == length { (at + 1, 0) } else { (at, offset + take) };
                        self.stage = Stage::Restore { span: next, offset: resume, bounds };
                        (0, start + offset + take, count)
                    }
                    None => {
                        self.admit(bounds.ok_or("raster.selection.empty")?)?;
                        work += 1;
                        self.stage = Stage::Pad(0);
                        (1, 0, 1)
                    }
                },
                Stage::Pad(cursor) => {
                    let end = count.min(cursor + (maximum_work - work));
                    for index in cursor..end {
                        let target = self.padded_index(index);
                        self.outer[target] = self.source[index];
                        self.inner[target] = self.source[index];
                    }
                    work += end - cursor;
                    self.stage = if end == count { Stage::Grow } else { Stage::Pad(end) };
                    (1, end, 4 * count)
                }
                Stage::Grow => match self.grow.as_mut() {
                    Some(job) => {
                        let progress = job.advance(&mut self.outer, maximum_work - work, continue_work)?;
                        work += job.last_work_units().max(1);
                        self.stage = if progress.done { Stage::Shrink } else { Stage::Grow };
                        (1, progress.total + 2 * progress.completed, 4 * progress.total)
                    }
                    None => {
                        self.stage = Stage::Shrink;
                        (1, 2, 4)
                    }
                },
                Stage::Shrink => match self.shrink.as_mut() {
                    Some(job) => {
                        let progress = job.advance(&mut self.inner, maximum_work - work, continue_work)?;
                        work += job.last_work_units().max(1);
                        self.stage = if progress.done { Stage::Subtract(0) } else { Stage::Shrink };
                        (1, 3 * progress.total + progress.completed, 4 * progress.total)
                    }
                    None => {
                        self.stage = Stage::Subtract(0);
                        (1, 1, 1)
                    }
                },
                Stage::Subtract(cursor) => {
                    let end = count.min(cursor + (maximum_work - work));
                    for index in cursor..end {
                        let from = self.padded_index(index);
                        self.source[index] = self.outer[from].saturating_sub(self.inner[from]);
                    }
                    work += end - cursor;
                    self.stage = if end == count {
                        (self.outer, self.inner, self.grow, self.shrink) = (Vec::new(), Vec::new(), None, None);
                        Stage::Encode(0)
                    } else {
                        Stage::Subtract(end)
                    };
                    (2, 0, 1)
                }
                Stage::Encode(cursor) => {
                    let end = count.min(cursor + (maximum_work - work));
                    for index in cursor..end {
                        let coverage = u32::from(self.source[index]);
                        if coverage == 0 {
                            continue;
                        }
                        match self.rows.last_mut() {
                            Some(row) if row.coverage == coverage && (row.start + row.length) as usize == index => row.length += 1,
                            _ => {
                                self.rows.try_reserve(1).map_err(|_| "raster.selection.reservation-failed")?;
                                self.rows.push(RasterSelectionSpan { start: index as u32, length: 1, coverage });
                            }
                        }
                    }
                    work += end - cursor;
                    self.stage = if end == count { Stage::Done } else { Stage::Encode(end) };
                    (2, end, count)
                }
                Stage::Done => (3, 0, 1),
            };
            self.completed = self.completed.max(phase * PHASE_UNITS + done.min(total) * PHASE_UNITS / total.max(1));
        }
        let done = matches!(self.stage, Stage::Done);
        Ok(PixelProgress { completed: if done { 3 * PHASE_UNITS } else { self.completed }, total: 3 * PHASE_UNITS, done })
    }

    /// 📤️ Moves the stroke runs out once the pipeline is done.
    pub fn take_rows(&mut self) -> Vec<RasterSelectionSpan> {
        std::mem::take(&mut self.rows)
    }
}

//! 📄️ Frames a retained rectangle and drives its canonical SVG document writer.

use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind};
use semio_plugin::__job::{close_original_effect_step, InteractiveJobCloseStep, OriginalConstructionDemand, OriginalTurnFailure, StepContext};
use semio_plugin::MediaConstruction;
use semio_s_artifact_procedural_2d_io_text::drawing_frame::DrawingExtent;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, PathSegment};
use semio_s_artifact_stdio_semio_drawing_svg_export::{RetainedSvgInput, RetainedSvgStroke, RetainedSvgWriter};
use std::pin::Pin;

pub struct SvgRectangle {
    canvas: DrawCanvas,
    origin: SemioPoint2,
    segments: [PathSegment; 5],
    stroke: Option<(SemioRgba, f64)>,
}

impl SvgRectangle {
    /// 📐️ Frames the actual authored rectangle using the same margin as drawing composition.
    pub fn frame(
        [x, y, width, height]: [f64; 4], [a, b, c, d, e, f]: [f64; 6],
        opacity: f64, stroke: Option<(SemioRgba, f64)>,
    ) -> Result<Self, ValueError> {
        let far_x = x + width;
        let far_y = y + height;
        let corners = [[x, y], [far_x, y], [far_x, far_y], [x, far_y]]
            .map(|[x, y]| SemioPoint2 { x: a * x + c * y + e, y: b * x + d * y + f });
        let mut extent = DrawingExtent::default();
        let invalid = |message| ValueError::literal(ValueRefusalKind::InvalidValue, message);
        for point in &corners { extent.include([point.x, point.y]).map_err(invalid)?; }
        let frame = extent.frame().map_err(invalid)?;
        let [first, second, third, fourth] = corners;
        Ok(Self {
            canvas: DrawCanvas { width: frame.canvas[0], height: frame.canvas[1], background: None },
            origin: SemioPoint2 { x: frame.translation[0], y: frame.translation[1] },
            segments: [
                PathSegment::MoveTo { to: first },
                PathSegment::LineTo { to: second },
                PathSegment::LineTo { to: third },
                PathSegment::LineTo { to: fourth },
                PathSegment::Close,
            ],
            stroke: stroke.map(|(mut color, width)| { color.a *= opacity as f32; (color, width) }),
        })
    }

    fn input(&self) -> RetainedSvgInput<'_> {
        RetainedSvgInput {
            canvas: &self.canvas, group_translation: &self.origin, layer_id: "generation", segments: &self.segments,
            stroke: self.stroke.as_ref().map(|(color, width)| RetainedSvgStroke { color, width: *width }),
        }
    }
}

#[derive(Default)]
pub struct SvgFileDocument {
    writer: Option<Pin<Box<RetainedSvgWriter>>>,
    birth: MediaConstruction,
}

impl SvgFileDocument {
    /// 📌️ Admits a stable writer allocation before any path or XML cursor binds to it.
    pub fn acquire(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.writer.is_some() && self.birth.terminal_is_empty() { return Ok(true); }
        let capacity = size_of::<RetainedSvgWriter>();
        let copy = capacity + size_of::<Option<Pin<Box<RetainedSvgWriter>>>>();
        self.birth.built(cx, &mut self.writer, OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: capacity, release_bytes: 0, depth: 1 }, || {
            let layout = std::alloc::Layout::new::<RetainedSvgWriter>();
            let backing = std::ptr::NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<std::mem::MaybeUninit<RetainedSvgWriter>>())
                .ok_or_else(|| ValueError::literal(ValueRefusalKind::AllocationFailed, "SVG document writer allocation refused"))?;
            let backing = unsafe { Box::from_raw(backing.as_ptr()) };
            let writer = Box::into_pin(Box::write(backing, RetainedSvgWriter::new()));
            Ok((writer, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() }))
        })
    }

    /// 📤️ Advances one admitted document construction or output page write.
    pub fn emit(&mut self, rectangle: &SvgRectangle, page: &mut Vec<u8>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, OriginalRetirementFailure> {
        let writer = self.writer.as_mut().ok_or_else(|| ValueError::invariant("SVG output requires its pinned document writer"))?;
        let body = effect.grant().maximum_copy_bytes;
        if body == 0 { return Ok(Default::default()); }
        match writer.as_mut().advance(&rectangle.input(), page, maximum, body, effect) {
            RetainedWorkPoll::Pending { .. } => Ok(Default::default()),
            RetainedWorkPoll::Complete(turn) => turn.result.map(|step| step.progress()),
        }
    }

    pub fn finished(&self) -> bool { self.writer.as_ref().is_some_and(|writer| writer.is_done()) }

    pub fn terminal_is_empty(&self) -> bool { self.writer.is_none() && self.birth.terminal_is_empty() }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.birth.terminal_is_empty() { return self.birth.close_demand(body); }
        match &self.writer {
            Some(writer) if !writer.terminal_is_empty() => writer.as_ref().close_demand(body.max(1)).map(|(demand, _)| demand),
            Some(_) => Ok(release_demand()),
            None => Ok(RetirementDemand::default()),
        }
    }

    /// ♻️ Returns the owned rows and finally the writer backing through the original close.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if let Some(progress) = self.birth.close_step(cx)? { return Ok(InteractiveJobCloseStep::Pending { progress }); }
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        if body == 0 { return Ok(InteractiveJobCloseStep::Blocked); }
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if let Some(writer) = self.writer.as_mut() {
                if !writer.terminal_is_empty() { return writer.as_mut().close_step(body, effect); }
            }
            let result = (|| {
                if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                drop(self.writer.take());
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
            })();
            RetirementPollExit::settle(effect, result)
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked,
            _ if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }
}

fn release_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<Pin<Box<RetainedSvgWriter>>>>(), release_bytes: size_of::<RetainedSvgWriter>(), depth: 1, ..Default::default() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

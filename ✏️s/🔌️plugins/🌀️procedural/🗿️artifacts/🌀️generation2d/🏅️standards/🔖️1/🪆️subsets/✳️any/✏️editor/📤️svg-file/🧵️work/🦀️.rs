//! 🧵️ Retained, revision-bound SVG export continuation of the committed drawing.

use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_os_flow::RectangleView;
use semio_plugin::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_plugin::retained_command::ArtifactCommandInputs;
use semio_plugin::{ArtifactInstanceOperationOwnerHandle, EditorApp, Fault, FaultCode, FaultOrigin};
use semio_s_artifact_procedural_2d_model::GENERATION2D_IO_EXPORT;
use semio_s_artifact_procedural_2d_svg_publication::{document::{SvgFileDocument, SvgRectangle}, pages::SvgPages, selector::{FlowOutputSelector, OutputSelection}};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;

use super::super::Generation2dPlayApp;
use super::source::{EvaluationTurn, SvgEvaluationLease};

type Inputs<'a> = ArtifactCommandInputs<'a, EditorApp<Generation2dPlayApp>>;

const FRAME_WORK: u64 = 64;
const EVALUATION_FAILED: &str = "Evaluation of the committed drawing failed";
const NO_DRAWING: &str = "The committed document evaluates to no drawing";
const UNSUPPORTED: &str = "This drawing geometry or style cannot be exported as SVG";
const TOO_LARGE: &str = "The SVG drawing exceeds its document limit";

pub(super) enum SvgTurn {
    Pending,
    Output(String),
}

#[derive(Default)]
pub(super) struct SvgWork {
    lease: SvgEvaluationLease,
    selector: FlowOutputSelector,
    drawing: Option<RectangleView>,
    rectangle: Option<SvgRectangle>,
    document: SvgFileDocument,
    pages: SvgPages,
    writer_ready: bool,
    closing: bool,
}

fn refusal(reason: &'static str) -> OriginalTurnFailure {
    Fault::new(FaultOrigin::App, FaultCode::new(GENERATION2D_IO_EXPORT), reason).into()
}

fn header(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

impl SvgWork {
    /// 🪞️ Advances selection of the committed drawing, its framing, the writer birth, then emission and transfer of the page.
    pub(super) fn advance(&mut self, input: &Inputs<'_>, owner: &ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<SvgTurn, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return Err(ValueError::invariant("SVG work is closing").into());
        }
        if cx.should_yield() { return Ok(SvgTurn::Pending); }
        if self.drawing.is_none() {
            let drawing = match self.lease.select(&mut self.selector, input, owner, cx)? {
                EvaluationTurn::Pending | EvaluationTurn::Ready(OutputSelection::Progress) => return Ok(SvgTurn::Pending),
                EvaluationTurn::Failed => return Err(refusal(EVALUATION_FAILED)),
                EvaluationTurn::Ready(OutputSelection::Complete(None)) => return Err(refusal(NO_DRAWING)),
                EvaluationTurn::Ready(OutputSelection::Unsupported) => return Err(refusal(UNSUPPORTED)),
                EvaluationTurn::Ready(OutputSelection::Complete(Some(drawing))) => drawing.rectangle,
            };
            let bytes = size_of::<Option<RectangleView>>();
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(header(bytes)) { return Ok(SvgTurn::Pending); }
            cx.consume_work(1);
            self.drawing = Some(drawing);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            return Ok(SvgTurn::Pending);
        }
        if !self.writer_ready {
            let Self { lease, drawing, rectangle, document, writer_ready, .. } = self;
            return match lease.with_channels(input, owner, cx, |_, cx| {
                if rectangle.is_some() {
                    *writer_ready = document.acquire(cx)?;
                    return Ok(());
                }
                let bytes = size_of::<Option<SvgRectangle>>();
                if cx.fuel_remaining() < FRAME_WORK || !cx.retained_work_can_enter(header(bytes)) { return Ok(()); }
                cx.consume_work(u128::from(FRAME_WORK));
                let view = drawing.as_ref().ok_or_else(|| ValueError::invariant("SVG export lost its drawing projection"))?;
                let stroke = view.stroke.map(|stroke| {
                    let [r, g, b, a] = stroke.color.map(|channel| channel as f32);
                    (SemioRgba { r, g, b, a }, stroke.width)
                });
                *rectangle = Some(SvgRectangle::frame([view.x, view.y, view.width, view.height], [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], 1.0, stroke)?);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                Ok(())
            })? {
                EvaluationTurn::Failed => Err(refusal(EVALUATION_FAILED)),
                _ => Ok(SvgTurn::Pending),
            };
        }
        let Self { rectangle, document, pages, .. } = self;
        let rectangle = rectangle.as_ref().ok_or_else(|| ValueError::invariant("SVG export lost its framed drawing"))?;
        let finished = document.finished();
        if let Some(svg) = pages.advance(finished, cx, |page, maximum, effect| document.emit(rectangle, page, maximum, effect))? {
            return Ok(SvgTurn::Output(svg));
        }
        if pages.full() && !document.finished() { return Err(refusal(TOO_LARGE)); }
        Ok(SvgTurn::Pending)
    }

    pub(super) fn begin_close(&mut self) {
        self.closing = true;
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.closing && self.document.terminal_is_empty() && self.pages.terminal_is_empty() && self.lease.terminal_is_empty()
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.document.terminal_is_empty() { return self.document.close_demand(body); }
        if !self.pages.terminal_is_empty() { return self.pages.close_demand(body); }
        self.lease.close_demand(body)
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.document.terminal_is_empty() { return self.document.close_step(cx); }
        if !self.pages.terminal_is_empty() { return self.pages.close_step(cx); }
        self.lease.close_step(cx)
    }
}

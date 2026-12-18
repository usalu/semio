//! 🧵️ Generates the SVG file from the exact published drawing of the mounted document.

use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_os_flow::RectangleView;
use semio_plugin::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_plugin::{ArtifactMediaExportJobRequest, EditorApp};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;

use super::super::Generation2dPlayApp;
use semio_s_artifact_procedural_2d_svg_publication::selector::{FlowOutputSelector, OutputSelection};
use super::{document::{SvgFileDocument, SvgRectangle}, job::{SvgFilePreparation, SvgFileProgram}, source::{EvaluationTurn, SvgEvaluationLease}};

type App = EditorApp<Generation2dPlayApp>;
type Request = ArtifactMediaExportJobRequest<App>;
const FRAME_WORK: u64 = 64;
const EVALUATION_FAILED: &str = "Evaluation of the committed drawing failed";

#[derive(Default)]
pub(super) struct MountedSvgProgram {
    evaluation: SvgEvaluationLease,
    selector: FlowOutputSelector,
    drawing: Option<RectangleView>,
    rectangle: Option<SvgRectangle>,
    document: SvgFileDocument,
}

impl SvgFileProgram<App> for MountedSvgProgram {
    fn prepare(&mut self, request: &Request, cx: &mut StepContext<'_>) -> Result<SvgFilePreparation, OriginalTurnFailure> {
        if self.drawing.is_none() {
            let drawing = match self.evaluation.select(&mut self.selector, request, cx)? {
                EvaluationTurn::Pending | EvaluationTurn::Ready(OutputSelection::Progress) => return Ok(SvgFilePreparation::Pending),
                EvaluationTurn::Failed => return Ok(SvgFilePreparation::Refused(EVALUATION_FAILED)),
                EvaluationTurn::Ready(OutputSelection::Complete(None)) => return Ok(SvgFilePreparation::Refused("The committed document evaluates to no drawing")),
                EvaluationTurn::Ready(OutputSelection::Unsupported) => return Ok(SvgFilePreparation::Refused("This drawing geometry or style cannot be exported as SVG")),
                EvaluationTurn::Ready(OutputSelection::Complete(Some(drawing))) => drawing.rectangle,
            };
            let bytes = size_of::<Option<RectangleView>>();
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) {
                return Ok(SvgFilePreparation::Pending);
            }
            cx.consume_work(1);
            self.drawing = Some(drawing);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            return Ok(SvgFilePreparation::Pending);
        }
        let Self { evaluation, drawing, rectangle, document, .. } = self;
        Ok(match evaluation.with_channels(request, cx, |_, cx| {
            if rectangle.is_some() {
                return Ok(if document.acquire(cx)? { SvgFilePreparation::Ready } else { SvgFilePreparation::Pending });
            }
            let bytes = size_of::<Option<SvgRectangle>>();
            if cx.fuel_remaining() < FRAME_WORK || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) {
                return Ok(SvgFilePreparation::Pending);
            }
            cx.consume_work(u128::from(FRAME_WORK));
            let view = drawing.as_ref().ok_or_else(|| ValueError::invariant("SVG publication lost its drawing projection"))?;
            let stroke = view.stroke.map(|stroke| {
                let [r, g, b, a] = stroke.color.map(|channel| channel as f32);
                (SemioRgba { r, g, b, a }, stroke.width)
            });
            *rectangle = Some(SvgRectangle::frame([view.x, view.y, view.width, view.height], view.transform, view.opacity, stroke)?);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            Ok(SvgFilePreparation::Pending)
        })? {
            EvaluationTurn::Pending => SvgFilePreparation::Pending,
            EvaluationTurn::Ready(result) => result,
            EvaluationTurn::Failed => SvgFilePreparation::Refused(EVALUATION_FAILED),
        })
    }

    fn finished(&self) -> bool { self.document.finished() }

    fn emit(&mut self, page: &mut Vec<u8>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, OriginalRetirementFailure> {
        let rectangle = self.rectangle.as_ref().ok_or_else(|| ValueError::invariant("SVG publication lost its framed drawing"))?;
        self.document.emit(rectangle, page, maximum, effect)
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.document.terminal_is_empty() { return self.document.close_demand(body); }
        self.evaluation.close_demand(body)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.document.terminal_is_empty() { return self.document.close_step(cx); }
        self.evaluation.close_step(cx)
    }

    fn terminal_is_empty(&self) -> bool {
        self.document.terminal_is_empty() && self.evaluation.terminal_is_empty()
    }
}

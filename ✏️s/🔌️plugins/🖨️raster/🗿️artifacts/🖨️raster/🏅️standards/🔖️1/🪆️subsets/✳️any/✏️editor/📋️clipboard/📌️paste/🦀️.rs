//! 📌️ Resolves, decodes and places one original Raster workspace clipboard fragment.
use semio_s_artifact_raster_raster_editor_clipboard::{fragment::RASTER_CLIPBOARD_SCHEMA, geometry::{ClipboardGeometry, GEOMETRY_MAXIMUM_BYTES}, placement::{pasted_affine, source_pixel_affine}, system_png::{self, CLIPBOARD_PNG_MAX_BYTES, CLIPBOARD_PNG_SCHEMA, png_input_length}, wire};
use crate::{RasterPlayApp, reserved_import::{import_labels, RasterImportJob, base64_ingress::{Base64Ingress, PngIngress}}};
use semio_framework::kernel::PastePlacement;
use crate::commands::paint_stroke::{RASTER_IMPORT_ANIMATED_PNG_FAULT, raster_fault};
use semio_framework_job::{
    InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor,
    JobOutcomeKind, JobOutcomeView, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalConstructionFailure,
    OriginalJobReturnClaim, OriginalTurnFailure, OriginalTurnPrimary, StepContext, admit_original_construction_settled,
    close_original_effect_step,
};
use semio_framework_value::{DslValue, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_plugin::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest, EditorApp, app::ArtifactReservedWork};
use semio_s_artifact_raster_raster_model::RasterTransform;
use std::mem::size_of;

type App = EditorApp<RasterPlayApp>;
type Request = ArtifactReservedToolJobRequest<App>;

const MAX_PNG_BYTES: usize = wire::mounted_png_ceiling(CLIPBOARD_PNG_MAX_BYTES, crate::raster_mounted_owner_policy().turn_release_share());

struct PasteInput {
    geometry: Option<ClipboardGeometry>,
    placement: PastePlacement,
}

#[derive(Default)]
pub(crate) struct PasteWork {
    birth: OriginalConstructionAdmission,
    failure: Option<OriginalConstructionFailure>,
    failure_close: RetainedCloneClose,
    input: Option<PasteInput>,
    ingress: Base64Ingress,
    png: PngIngress,
    layer: RasterImportJob,
    closing: bool,
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

fn input(request: &Request) -> Result<(&DslValue, &DslValue, &DslValue), ValueError> {
    let Some(ArtifactReservedToolInput::Action { args: Some(args), .. }) = &request.input else {
        return Err(invalid("Raster paste requires a clipboard fragment"));
    };
    let fragment = args.get("fragment").ok_or_else(|| invalid("the clipboard has no Raster item"))?;
    if !matches!(fragment.get("schema").and_then(DslValue::as_str), Some(RASTER_CLIPBOARD_SCHEMA | CLIPBOARD_PNG_SCHEMA))
        || fragment.get("mediaType").and_then(|media| media.get("class")).and_then(DslValue::as_str) != Some("twoD")
        || fragment.get("mediaType").and_then(|media| media.get("form")).and_then(DslValue::as_str) != Some("raster")
    {
        return Err(invalid("the clipboard item is incompatible with Raster"));
    }
    let bytes = if fragment.get("schema").and_then(DslValue::as_str) == Some(CLIPBOARD_PNG_SCHEMA) {
        system_png::validate(fragment, MAX_PNG_BYTES)?
    } else {
        fragment.get("packBytes").ok_or_else(|| invalid("the clipboard item has no PNG bytes"))?
    };
    if png_input_length(bytes).is_none_or(|length| !(8..=MAX_PNG_BYTES).contains(&length)) {
        return Err(invalid("clipboard PNG length is outside its mounted wire budget"));
    }
    Ok((args, fragment, bytes))
}

impl PasteWork {
    fn prepare(&mut self, args: &DslValue, fragment: &DslValue, _bytes: &DslValue, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let system_png = fragment.get("schema").and_then(DslValue::as_str) == Some(CLIPBOARD_PNG_SCHEMA);
        let text = fragment.get("dslText").and_then(DslValue::as_str)
            .filter(|text| text.len() <= GEOMETRY_MAXIMUM_BYTES)
            .ok_or_else(|| invalid("the clipboard item has invalid Raster geometry"))?;
        let copy = size_of::<Option<PasteInput>>();
        let work = (text.len() + 1) as u64;
        admit_original_construction_settled(cx, &mut self.birth, &mut self.input, OriginalConstructionDemand {
            items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1,
        }, work, |_, _| {
            let result = (|| {
                let geometry = if system_png { None } else { Some(ClipboardGeometry::parse(text)?) };
                let placement = PastePlacement::from_action_args(args).map_err(|_| invalid("Raster paste placement is invalid"))?;
                Ok((PasteInput { geometry, placement }, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
            })();
            RetainedWorkOutcome { result, work: work.into() }
        })?;
        Ok(())
    }

    fn decode(&mut self, request: &mut Request, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.set_stage("raster-paste-decode");
        if self.png.started() { return self.png.advance_clipboard_decoder(cx); }
        if self.input.is_none() {
            let (args, fragment, bytes) = input(request)?;
            self.prepare(args, fragment, bytes, cx)?;
            return Ok(false);
        }
        if !self.ingress.started() {
            let Some(ArtifactReservedToolInput::Action { args: Some(DslValue::Object(args)), .. }) = &mut request.input else { return Err(invalid("Raster paste requires a clipboard fragment").into()); };
            let Some(DslValue::Object(fragment)) = args.iter_mut().find(|(key, _)| key == "fragment").map(|(_, value)| value) else { return Err(invalid("the clipboard has no Raster item").into()); };
            let bytes = fragment.iter_mut().find(|(key, _)| key == "packBytes").map(|(_, value)| value).ok_or_else(|| invalid("the clipboard item has no PNG bytes"))?;
            match bytes {
                DslValue::Bytes(bytes) => { self.png.begin_borrowed_bytes(bytes, cx)?; }
                DslValue::String(text) => { self.ingress.begin(text, cx)?; }
                _ => return Err(invalid("the clipboard item has no PNG bytes").into()),
            }
        } else if self.ingress.step(cx)? {
            self.png.step(&mut self.ingress.bytes, cx)?;
        }
        Ok(false)
    }

    /// 🎞️ Answers an animated PNG with its authored refusal instead of the generic decode failure, keeping the failure's spent effects and refusals.
    fn refuse_animation(&self, failure: OriginalTurnFailure) -> OriginalTurnFailure {
        if !self.png.animated() { return failure; }
        OriginalTurnFailure { primary: OriginalTurnPrimary::Fault(raster_fault(RASTER_IMPORT_ANIMATED_PNG_FAULT)), ..failure }
    }

    fn step_value<'a>(&'a mut self, request: &mut Request, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if cx.should_yield() { return Ok(None); }
        if !self.png.ready() {
            self.decode(request, cx).map_err(|failure| self.refuse_animation(failure))?;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        let input = self.input.as_ref().ok_or_else(|| invalid("Raster paste lost its input"))?;
        let properties = self.png.properties.ok_or_else(|| invalid("Raster paste lost its decoded properties"))?;
        let dimensions = [properties.width, properties.height];
        let (affine, origin) = if let Some(geometry) = input.geometry {
            if dimensions != geometry.dimensions { return Err(invalid("Raster clipboard geometry disagrees with the PNG").into()); }
            (geometry.transform, geometry.origin.map(i64::from))
        } else {
            (source_pixel_affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], dimensions, dimensions)
                .ok_or_else(|| invalid("system PNG dimensions are invalid"))?, [0, 0])
        };
        let transform = pasted_affine(&input.placement, affine, origin, dimensions[0], dimensions[1])
            .ok_or_else(|| invalid("Raster paste placement exceeds the coordinate range"))?;
        cx.set_stage("raster-paste-layer");
        if !self.layer.advance_decoded_candidate(&mut self.png, import_labels(request.ui_axes).pasted_image.as_str(), RasterTransform::from_affine(transform), request.snapshot.layers.len(), cx)? {
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        if !request.completion.has_mounted_consumer() { return Err(invalid("Raster paste completion consumer is absent").into()); }
        if !self.layer.complete_layer_emit(request, cx)? {
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into)
    }
}

impl ArtifactReservedWork<App> for PasteWork {
    fn step<'a>(&'a mut self, request: &'a mut Request, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(request, cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            _ => descriptor.complete(None, None),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.layer.begin_close();
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        for admission in [&self.birth, &self.ingress.construction, &self.png.construction] {
            if !admission.terminal_is_empty() { return Ok(admission.close_demand()); }
        }
        if self.failure.is_some() || !self.failure_close.is_empty() {
            return self.failure_close.next_owner_demands::<OriginalConstructionFailure>(self.failure.is_some(), &None, body);
        }
        if !self.png.empty() { return self.png.close_demands(body); }
        if !self.ingress.empty() { return self.ingress.close_demands(body); }
        self.layer.close_demands(body)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        if !self.birth.terminal_is_empty() || !self.ingress.construction.terminal_is_empty() || !self.png.construction.terminal_is_empty() {
            let admission = if !self.birth.terminal_is_empty() { &mut self.birth } else if !self.ingress.construction.terminal_is_empty() { &mut self.ingress.construction } else { &mut self.png.construction };
            if admission.failure_untaken() {
                let quote = admission.take_failure_demand();
                let moved = admission.take_failure_into_step(&mut self.failure, cx)?;
                let progress = if moved { RetainedCloneProgress { copied_items: quote.items, copied_bytes: quote.copy_bytes, ..Default::default() } } else { Default::default() };
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            let step = admission.retire_step(cx)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
        }
        let step = if self.failure.is_some() || !self.failure_close.is_empty() {
            close_original_effect_step(cx, demand, |effect| {
                if self.failure_close.is_empty() {
                    let turn = self.failure_close.begin_granted(&mut self.failure, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
                } else {
                    self.failure_close.step_granted(body, effect)
                }
            })?
        } else if !self.png.empty() {
            close_original_effect_step(cx, demand, |effect| self.png.close_step(body, effect))?
        } else if !self.ingress.empty() {
            close_original_effect_step(cx, demand, |effect| self.ingress.close_step(body, effect))?
        } else {
            self.layer.close_step(cx)?
        };
        Ok(match step {
            InteractiveJobCloseStep::Complete { progress } if !self.terminal_is_empty() => InteractiveJobCloseStep::Pending { progress },
            step => step,
        })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.birth.terminal_is_empty() && self.ingress.construction.terminal_is_empty() && self.png.construction.terminal_is_empty()
            && self.failure.is_none() && self.failure_close.is_empty()
            && self.png.empty() && self.ingress.empty()
            && self.layer.terminal_is_empty()
    }
}

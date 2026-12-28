//! ✂️ Original reserved Copy/Cut work over one retained Raster layer.
use crate::{CopyImageWork, RasterClipboardApp, crop::CropBounds, fragment, layer::ClipboardLayerLookup, metadata::ClipboardGeometryText, mutation, placement::source_pixel_affine, publication::ClipboardPublication, source, spans::CutSpans};
use semio_framework_job::{InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalConstructionAdmission, OriginalConstructionFailure, OriginalJobReturnClaim, OriginalTurnFailure, StepContext};
use semio_framework_pixels::editing::PixelRect;
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_plugin_decl_app::tool_contract::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest, ArtifactReservedWork};
use semio_plugin_decl_clipboard_staging::ClipboardMetadataText;
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use std::mem::{ManuallyDrop, size_of};

type Turn<'a> = Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure>;

#[derive(Default, semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owned {
    schema: Option<String>,
    text: Option<String>,
    source: Option<String>,
    label: Option<String>,
    png: Option<Vec<u8>>,
    fragment: Option<semio_framework::kernel::ClipboardFragment>,
    layer_id: Option<String>,
    filter: Option<String>,
    selection: Option<Option<RasterSelectionSpans>>,
    spans: Option<CutSpans>,
    mutations: Option<Vec<RasterMutation>>,
}

/// 🧵️ The `copy` and `cut` job of the selected pixel layer. `TURN_RELEASE` is the mounting editor's per-turn release share.
/// All original sources and candidates remain in the request or in paid stage owners.
pub struct CopyCutWork<A: RasterClipboardApp, const TURN_RELEASE: usize> {
    lookup: Option<ClipboardLayerLookup>,
    crop: CropBounds,
    copy: Option<CopyImageWork>,
    geometry: Option<ClipboardGeometryText>,
    schema: ClipboardMetadataText,
    source: ClipboardMetadataText,
    label: ClipboardMetadataText,
    filter: ClipboardMetadataText,
    publication: ClipboardPublication<A>,
    mutation_admission: OriginalConstructionAdmission,
    mutation_failure: Option<OriginalConstructionFailure>,
    owned: ManuallyDrop<Option<Owned>>,
    retirement: RetainedCloneClose,
    phase: u8,
    closing: bool,
}

impl<A: RasterClipboardApp, const TURN_RELEASE: usize> Default for CopyCutWork<A, TURN_RELEASE> {
    fn default() -> Self {
        Self {
            lookup: None,
            crop: CropBounds::default(),
            copy: None,
            geometry: None,
            schema: ClipboardMetadataText::new(fragment::RASTER_CLIPBOARD_SCHEMA),
            source: ClipboardMetadataText::new("raster"),
            label: ClipboardMetadataText::new("Raster"),
            filter: ClipboardMetadataText::new("clear"),
            publication: ClipboardPublication::default(),
            mutation_admission: OriginalConstructionAdmission::default(),
            mutation_failure: None,
            owned: ManuallyDrop::new(Some(Owned::default())),
            retirement: RetainedCloneClose::default(),
            phase: 0,
            closing: false,
        }
    }
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

fn selected_id<A: RasterClipboardApp>(request: &ArtifactReservedToolJobRequest<A>) -> Result<&str, ValueError> {
    let Some(ArtifactReservedToolInput::Action { interaction, .. }) = request.input.as_ref() else { return Err(invalid("clipboard requires an action")); };
    let ids = &interaction.get().selection.get("layers").ok_or_else(|| invalid("raster.selection.none"))?.ids;
    if ids.is_empty() { return Err(invalid("raster.selection.none")); }
    if ids.len() != 1 { return Err(invalid("raster.clipboard.one-layer-required")); }
    Ok(ids[0].as_str())
}

fn cut<A: RasterClipboardApp>(request: &ArtifactReservedToolJobRequest<A>) -> Result<bool, ValueError> {
    match request.tool_id.as_str() {
        "copy" => Ok(false),
        "cut" => Ok(true),
        _ => Err(invalid("clipboard work requires copy or cut")),
    }
}

impl<A: RasterClipboardApp, const TURN_RELEASE: usize> CopyCutWork<A, TURN_RELEASE> {
    fn data(&mut self) -> Result<&mut Owned, ValueError> {
        self.owned.as_mut().ok_or_else(|| ValueError::invariant("clipboard owned state is absent"))
    }

    fn step_value<'a>(&'a mut self, request: &mut ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>) -> Turn<'a> {
        if cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if cx.should_yield() { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
        let is_cut = cut(request)?;
        let target = selected_id(request)?;
        cx.set_stage(match self.phase {
            0 | 1 => "raster-clipboard-layer",
            2 => "raster-clipboard-crop",
            3 | 4 => "raster-clipboard-png",
            5..=9 => "raster-clipboard-fragment",
            10..=14 => "raster-clipboard-clear",
            _ => "raster-clipboard-publish",
        });
        match self.phase {
            0 => {
                let bytes = size_of::<ClipboardLayerLookup>() + size_of::<Option<ClipboardLayerLookup>>();
                let grant = cx.retained_grant();
                if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                self.lookup = Some(ClipboardLayerLookup::new(request.snapshot.as_ref(), target));
                self.phase = 1;
            }
            1 => {
                if self.lookup.as_mut().expect("clipboard lookup was created").advance(request.snapshot.as_ref(), target, cx)? { self.phase = 2; }
            }
            2 => {
                let (node, affine, locked, _) = self.lookup.as_ref().expect("clipboard lookup was created").result(request.snapshot.as_ref())?
                    .ok_or_else(|| ValueError::invariant("clipboard lookup is not complete"))?;
                if is_cut && locked { return Err(invalid("raster.clipboard.locked-layer").into()); }
                let view = source::borrow(request.snapshot.as_ref(), node, request.config.pixel_selection.as_ref())?;
                let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { width, height, .. } = node else { return Err(invalid("raster.clipboard.pixel-layer-required").into()); };
                let affine = source_pixel_affine(affine, [width.unwrap_or(view.width), height.unwrap_or(view.height)], [view.width, view.height])
                    .ok_or_else(|| invalid("clipboard source transform is invalid"))?;
                let bounds = if let Some(spans) = view.spans {
                    if !self.crop.complete(spans) {
                        if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| self.crop.advance(spans, view.width, view.height, effect))? {
                            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result, work })?;
                        }
                        return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                    }
                    self.crop.result().ok_or_else(|| invalid("raster.clipboard.selection-empty"))?
                } else {
                    PixelRect { x: 0, y: 0, width: view.width, height: view.height }
                };
                let bytes = size_of::<CopyImageWork>() + size_of::<ClipboardGeometryText>() + 2 * size_of::<usize>();
                let grant = cx.retained_grant();
                if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
                let image = CopyImageWork::new(view.pixels, view.width, view.height, bounds, view.spans, semio_framework::kernel::CLIPBOARD_FRAGMENT_MAX_WIRE_BYTES, semio_framework::kernel::CLIPBOARD_METADATA_MAX_WIRE_BYTES, TURN_RELEASE)?;
                let geometry = ClipboardGeometryText::new(bounds.width, bounds.height, [bounds.x, bounds.y], affine, crate::geometry::ClipboardLayerStyle::of(node)?)?;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                self.copy = Some(image);
                self.geometry = Some(geometry);
                self.phase = 3;
            }
            3 => {
                let (node, _, _, _) = self.lookup.as_ref().expect("clipboard lookup was created").result(request.snapshot.as_ref())?
                    .ok_or_else(|| ValueError::invariant("clipboard lookup is not complete"))?;
                let view = source::borrow(request.snapshot.as_ref(), node, request.config.pixel_selection.as_ref())?;
                let copy = self.copy.as_mut().expect("clipboard image work was created");
                let body = cx.retained_grant().maximum_copy_bytes.min(4096);
                if let Some((turn, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| copy.advance(view.pixels, view.spans, body, effect))? {
                    let step = semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: turn, work })?;
                    if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = 4; }
                }
            }
            4 => {
                let bytes = size_of::<Vec<u8>>();
                let grant = cx.retained_grant();
                if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                let (png, _) = self.copy.as_mut().expect("clipboard image work was created").take_output(grant)
                    .ok_or_else(|| ValueError::invariant("clipboard PNG output is absent"))?;
                self.data()?.png = Some(png);
                self.phase = 5;
            }
            5 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if self.schema.take_step(&mut data.schema, cx)? { self.phase = 6; }
            }
            6 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if self.source.take_step(&mut data.source, cx)? { self.phase = 7; }
            }
            7 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if self.label.take_step(&mut data.label, cx)? { self.phase = 8; }
            }
            8 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if self.geometry.as_mut().expect("clipboard geometry was created").take(&mut data.text, cx)? { self.phase = 9; }
            }
            9 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if fragment::assemble(&mut data.schema, &mut data.text, &mut data.source, &mut data.label, &mut data.png, &mut data.fragment, cx)? {
                    self.phase = if is_cut { 10 } else { 15 };
                }
            }
            10 => {
                let bytes = size_of::<String>() + target.len();
                let grant = cx.retained_grant();
                if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_capacity_bytes < target.len() { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
                let mut id = String::new();
                id.try_reserve_exact(target.len()).map_err(|_| invalid("clipboard layer ID allocation failed"))?;
                id.push_str(target);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: id.capacity(), ..Default::default() })?;
                cx.consume_fuel(1);
                self.data()?.layer_id = Some(id);
                self.phase = 11;
            }
            11 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if self.filter.take_step(&mut data.filter, cx)? { self.phase = 12; }
            }
            12 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if request.config.pixel_selection.is_none() {
                    let bytes = size_of::<Option<Option<RasterSelectionSpans>>>();
                    let grant = cx.retained_grant();
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                    cx.consume_fuel(1);
                    data.selection = Some(None);
                    self.phase = 14;
                } else {
                    let bytes = size_of::<CutSpans>() + size_of::<Option<CutSpans>>();
                    let grant = cx.retained_grant();
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                    cx.consume_fuel(1);
                    data.spans = Some(CutSpans::default());
                    self.phase = 13;
                }
            }
            13 => {
                let source = &request.config.pixel_selection.as_ref().expect("selection was checked").spans;
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                let spans = data.spans.as_mut().expect("cut coverage was created");
                if spans.ready() {
                    let bytes = size_of::<Option<RasterSelectionSpans>>() + size_of::<bool>();
                    let grant = cx.retained_grant();
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                    cx.consume_fuel(1);
                    let (selection, _) = spans.take(grant).ok_or_else(|| ValueError::invariant("cut selection output is absent"))?;
                    data.selection = Some(Some(selection));
                    self.phase = 14;
                } else if let Some((turn, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| spans.advance(source, effect))? {
                    let progress = turn?;
                    semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(progress)), work })?;
                }
            }
            14 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if mutation::assemble(&mut data.layer_id, &mut data.filter, &mut data.selection, &mut data.mutations, &mut self.mutation_admission, cx)? { self.phase = 15; }
            }
            15 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if self.publication.stage(&mut data.fragment, cx)? { self.phase = if is_cut { 16 } else { 17 }; }
            }
            16 => {
                let data = self.owned.as_mut().expect("clipboard owned state is present");
                if self.publication.attach_cut(&mut data.mutations, cx)? { self.phase = 17; }
            }
            17 => {
                if self.publication.publish(&request.completion, cx)? { self.phase = 18; }
            }
            _ => return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into),
        }
        JobOutcomeBorrow::admit_yield(cx).map_err(Into::into)
    }
}

fn continue_close(step: InteractiveJobCloseStep, done: bool) -> InteractiveJobCloseStep {
    if done { step } else { match step {
        InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
        other => other,
    } }
}

impl<A: RasterClipboardApp, const TURN_RELEASE: usize> ArtifactReservedWork<A> for CopyCutWork<A, TURN_RELEASE> {
    fn step<'a>(&'a mut self, request: &'a mut ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(request, cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            _ => Err(ValueError::invariant("clipboard copy has no other outcome")),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(copy) = self.copy.as_mut() { copy.cancel(); }
        if let Some(geometry) = self.geometry.as_mut() { geometry.begin_close(); }
        self.schema.begin_close();
        self.source.begin_close();
        self.label.begin_close();
        self.filter.begin_close();
        self.publication.begin_close();
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.mutation_admission.terminal_is_empty() {
            if self.mutation_admission.failure_untaken() {
                let demand = self.mutation_admission.take_failure_demand();
                return Ok(RetirementDemand { copy_bytes: demand.copy_bytes, depth: demand.depth, ..Default::default() });
            }
            return Ok(self.mutation_admission.close_demand());
        }
        if !self.schema.terminal_is_empty() { return self.schema.close_demand(body); }
        if !self.source.terminal_is_empty() { return self.source.close_demand(body); }
        if !self.label.terminal_is_empty() { return self.label.close_demand(body); }
        if !self.filter.terminal_is_empty() { return self.filter.close_demand(body); }
        if let Some(geometry) = self.geometry.as_ref() { return geometry.close_demands(body); }
        if let Some(copy) = self.copy.as_ref() { return copy.close_demands(body); }
        if !self.publication.terminal_is_empty() { return self.publication.close_demands(body); }
        if self.mutation_failure.is_some() {
            return self.retirement.next_owner_demands::<OriginalConstructionFailure>(true, &None, body);
        }
        self.retirement.next_owner_demands::<Owned>(self.owned.is_some(), &None, body)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        if !self.mutation_admission.terminal_is_empty() {
            if self.mutation_admission.failure_untaken() {
                let demand = self.mutation_admission.take_failure_demand();
                let moved = self.mutation_admission.take_failure_into_step(&mut self.mutation_failure, cx)?;
                let progress = if moved { RetainedCloneProgress { copied_items: demand.items, copied_bytes: demand.copy_bytes, ..Default::default() } } else { Default::default() };
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            let step = self.mutation_admission.retire_step(cx)?;
            return Ok(continue_close(step, self.terminal_is_empty()));
        }
        if !self.schema.terminal_is_empty() {
            let step = self.schema.close_step(cx)?;
            return Ok(continue_close(step, self.terminal_is_empty()));
        }
        if !self.source.terminal_is_empty() {
            let step = self.source.close_step(cx)?;
            return Ok(continue_close(step, self.terminal_is_empty()));
        }
        if !self.label.terminal_is_empty() {
            let step = self.label.close_step(cx)?;
            return Ok(continue_close(step, self.terminal_is_empty()));
        }
        if !self.filter.terminal_is_empty() {
            let step = self.filter.close_step(cx)?;
            return Ok(continue_close(step, self.terminal_is_empty()));
        }
        if let Some(geometry) = self.geometry.as_mut() {
            let step = geometry.close_step(cx)?;
            if geometry.terminal_is_empty() { self.geometry.take(); }
            return Ok(continue_close(step, self.terminal_is_empty()));
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        if self.copy.is_some() {
            let demand = self.copy.as_ref().expect("copy owner was checked").close_demands(body)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| self.copy.as_mut().expect("copy owner was checked").close_step(body, effect))?;
            if self.copy.as_ref().is_some_and(|copy| copy.terminal_is_empty()) { self.copy.take(); }
            return Ok(continue_close(step, self.terminal_is_empty()));
        }
        if !self.publication.terminal_is_empty() {
            let step = self.publication.close_step(cx)?;
            return Ok(continue_close(step, self.terminal_is_empty()));
        }
        let demand = self.close_demands(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
            if self.mutation_failure.is_some() {
                let turn = self.retirement.begin_granted(&mut self.mutation_failure, effect);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                    work: turn.work,
                });
            }
            let turn = self.retirement.begin_granted(&mut self.owned, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                work: turn.work,
            })
        })?;
        Ok(continue_close(step, self.terminal_is_empty()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.mutation_admission.terminal_is_empty() && self.mutation_failure.is_none()
            && self.schema.terminal_is_empty() && self.source.terminal_is_empty()
            && self.label.terminal_is_empty() && self.filter.terminal_is_empty()
            && self.geometry.is_none() && self.copy.is_none() && self.publication.terminal_is_empty()
            && self.owned.is_none() && self.retirement.is_empty()
    }
}

impl<A: RasterClipboardApp, const TURN_RELEASE: usize> Drop for CopyCutWork<A, TURN_RELEASE> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "clipboard Copy/Cut requires funded retirement");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.owned); } }
    }
}

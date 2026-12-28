//! 📌️ Resolves, decodes and places one original Raster workspace or system clipboard fragment as a new top layer.
use crate::{RasterClipboardApp, fragment::RASTER_CLIPBOARD_SCHEMA, geometry::{ClipboardGeometry, GEOMETRY_MAXIMUM_BYTES}, placement::{pasted_affine, source_pixel_affine}, system_png::{self, CLIPBOARD_PNG_MAX_BYTES, CLIPBOARD_PNG_SCHEMA, png_input_length}, wire};
use semio_framework::{Fault, FaultOrigin};
use semio_framework::kernel::{Effect, PastePlacement};
use semio_framework_job::{
    InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor,
    JobOutcomeKind, JobOutcomeView, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalConstructionFailure,
    OriginalJobReturnClaim, OriginalTurnFailure, OriginalTurnPrimary, StepContext, admit_original_construction_settled, close_original_effect_step,
};
use semio_framework_value::{DslValue, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_plugin_decl_app::{app_emission::EphemeralEmit, tool_contract::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest, ArtifactReservedWork}};
use semio_plugin_decl_emission::{ArtifactMutationOutcome, Emit, InteractionWrite};
use semio_s_artifact_raster_raster_import_ingress::{Base64Ingress, Candidate, InlineText, PngIngress, RasterCandidateBuilder, image_storage::admit_new_image};
use semio_s_artifact_raster_raster_model::{RasterImagePayload, RasterLayerMask, RasterLayerNode, RasterTransform, SemioImageSnapshot};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use std::marker::PhantomData;
use std::mem::size_of;

type Pending<A> = (ArtifactMutationOutcome<RasterMutation, <A as semio_plugin_decl_app::ArtifactApp>::ConfigMutation, <A as semio_plugin_decl_app::ArtifactApp>::DraftMutation>, EphemeralEmit<A>);

const ARRAY_CHUNK: usize = 4096;

/// 🕹️ The editor's layer selection domain and granularity, as its interaction topology declares them.
const SELECTION_DOMAIN: &str = "layers";
const SELECTION_GRANULARITY: &str = "layer";

/// 🎯️ The layer a paste creates, which its emission selects.
fn pasted_layer_id(mutations: Option<&[RasterMutation]>) -> Option<&str> {
    mutations?.iter().find_map(|mutation| match mutation {
        RasterMutation::CreateLayer(create) => Some(semio_s_artifact_raster_raster_model::layer_node_id(&create.layer)),
        _ => None,
    })
}

struct PasteInput {
    geometry: Option<ClipboardGeometry>,
    placement: PastePlacement,
}

/// 📌️ The `paste` job: the document changes only by the one emission this job publishes after every stage succeeded, so a
/// refused, failed or cancelled paste leaves it unchanged. `TURN_RELEASE` is the mounting editor's per-turn release share.
pub struct PasteWork<A: RasterClipboardApp, const TURN_RELEASE: usize> {
    construction: OriginalConstructionAdmission,
    failure: Option<OriginalConstructionFailure>,
    retirement: RetainedCloneClose,
    input: Option<PasteInput>,
    collected: Option<Vec<u8>>,
    ingress: Base64Ingress,
    png: PngIngress,
    builder: RasterCandidateBuilder,
    candidate: Option<Candidate>,
    asset: Option<RasterImagePayload>,
    mutations: Option<Vec<RasterMutation>>,
    emission: Option<Pending<A>>,
    decoded: bool,
    completed: bool,
    closing: bool,
    app: PhantomData<fn() -> A>,
}

impl<A: RasterClipboardApp, const TURN_RELEASE: usize> Default for PasteWork<A, TURN_RELEASE> {
    fn default() -> Self {
        Self {
            construction: Default::default(), failure: None, retirement: Default::default(), input: None, collected: None,
            ingress: Default::default(), png: Default::default(), builder: Default::default(), candidate: None, asset: None,
            mutations: None, emission: None, decoded: false, completed: false, closing: false, app: PhantomData,
        }
    }
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

/// 🏷️ Gives a refusal raised as a bare raster identifier that identifier as its code, not only a carrier code.
fn coded_refusal(mut failure: OriginalTurnFailure) -> OriginalTurnFailure {
    if let OriginalTurnPrimary::Value(error) = &failure.primary {
        if error.message.starts_with("raster.") {
            let code = error.message.to_string();
            failure.primary = Fault::new(FaultOrigin::App, code.clone(), code).into();
        }
    }
    failure
}

fn lost() -> ValueError {
    ValueError::invariant("Raster paste lost its staged owner")
}

fn input<A: RasterClipboardApp>(request: &ArtifactReservedToolJobRequest<A>, maximum: usize) -> Result<(&DslValue, &str), ValueError> {
    let Some(ArtifactReservedToolInput::Action { args: Some(args), .. }) = &request.input else {
        return Err(invalid("raster.clipboard.item-missing"));
    };
    let fragment = args.get("fragment").ok_or_else(|| invalid("raster.clipboard.item-missing"))?;
    if !matches!(fragment.get("schema").and_then(DslValue::as_str), Some(RASTER_CLIPBOARD_SCHEMA | CLIPBOARD_PNG_SCHEMA))
        || fragment.get("mediaType").and_then(|media| media.get("class")).and_then(DslValue::as_str) != Some("twoD")
        || fragment.get("mediaType").and_then(|media| media.get("form")).and_then(DslValue::as_str) != Some("raster")
    {
        return Err(invalid("raster.clipboard.item-invalid"));
    }
    let bytes = if fragment.get("schema").and_then(DslValue::as_str) == Some(CLIPBOARD_PNG_SCHEMA) {
        system_png::validate(fragment, maximum)?
    } else {
        fragment.get("packBytes").ok_or_else(|| invalid("raster.clipboard.item-invalid"))?
    };
    if png_input_length(bytes).is_none_or(|length| !(8..=maximum).contains(&length)) {
        return Err(invalid("raster.clipboard.png-too-large"));
    }
    let text = fragment.get("dslText").and_then(DslValue::as_str)
        .filter(|text| text.len() <= GEOMETRY_MAXIMUM_BYTES)
        .ok_or_else(|| invalid("raster.clipboard.item-invalid"))?;
    Ok((args, text))
}

fn pack_bytes<A: RasterClipboardApp>(request: &mut ArtifactReservedToolJobRequest<A>) -> Result<&mut DslValue, ValueError> {
    let Some(ArtifactReservedToolInput::Action { args: Some(DslValue::Object(args)), .. }) = &mut request.input else {
        return Err(invalid("raster.clipboard.item-missing"));
    };
    let Some(DslValue::Object(fragment)) = args.iter_mut().find(|(key, _)| key == "fragment").map(|(_, value)| value) else {
        return Err(invalid("raster.clipboard.item-missing"));
    };
    fragment.iter_mut().find(|(key, _)| key == "packBytes").map(|(_, value)| value).ok_or_else(|| invalid("raster.clipboard.item-invalid"))
}

impl<A: RasterClipboardApp, const TURN_RELEASE: usize> PasteWork<A, TURN_RELEASE> {
    fn prepare(&mut self, request: &ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let (args, text) = input(request, wire::mounted_png_ceiling(CLIPBOARD_PNG_MAX_BYTES, TURN_RELEASE))?;
        let system = args.get("fragment").and_then(|fragment| fragment.get("schema")).and_then(DslValue::as_str) == Some(CLIPBOARD_PNG_SCHEMA);
        let copy = size_of::<Option<PasteInput>>();
        let work = (text.len() + 1) as u64;
        admit_original_construction_settled(cx, &mut self.construction, &mut self.input, OriginalConstructionDemand {
            items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1,
        }, work, |_, _| {
            let result = (|| {
                let geometry = if system { None } else { Some(ClipboardGeometry::parse(text)?) };
                let placement = PastePlacement::from_action_args(args).map_err(|_| invalid("raster.clipboard.item-invalid"))?;
                Ok((PasteInput { geometry, placement }, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
            })();
            RetainedWorkOutcome { result, work: work.into() }
        })?;
        Ok(())
    }

    /// 📥️ Moves the fragment's image bytes, however the host carried them (bytes, base64 text or integers), into the ingress.
    fn receive(&mut self, request: &mut ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.ingress.started() { self.ingress.step(cx, semio_s_artifact_raster_raster_import_ingress::MAXIMUM_ENCODED_BYTES, semio_s_artifact_raster_raster_import_ingress::base64_refusal)?; return Ok(()); }
        let copy = size_of::<Vec<u8>>();
        let demand = OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1 };
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() };
        match pack_bytes(request)? {
            DslValue::Bytes(source) => {
                self.ingress.begin_bytes(source, cx)?;
            }
            DslValue::String(text) => { self.ingress.begin(text, cx)?; }
            DslValue::Array(source) => {
                if self.ingress.bytes_pending() {
                    let collected = self.collected.as_mut().ok_or_else(lost)?;
                    if self.ingress.begin_bytes(collected, cx)? { self.collected = None; }
                    return Ok(());
                }
                let length = source.len();
                let Some(done) = self.collected.as_ref().map(Vec::len) else {
                    admit_original_construction_settled(cx, &mut self.construction, &mut self.collected, OriginalConstructionDemand { capacity_bytes: length, ..demand }, 1, |_, _| {
                        let mut bytes = Vec::new();
                        let result = bytes.try_reserve_exact(length)
                            .map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "clipboard image allocation refused"))
                            .map(|()| {
                                let progress = RetainedCloneProgress { retained_capacity_bytes: bytes.capacity(), ..receipt };
                                (bytes, progress)
                            });
                        RetainedWorkOutcome { result, work: 1 }
                    })?;
                    return Ok(());
                };
                if done < length {
                    let count = (length - done).min(ARRAY_CHUNK).min(cx.retained_grant().maximum_copy_bytes / 2);
                    if count == 0 { return Ok(()); }
                    let collected = &mut self.collected;
                    let mut output = None;
                    admit_original_construction_settled(cx, &mut self.construction, &mut output, OriginalConstructionDemand { copy_bytes: count, ..demand }, 1, |_, _| {
                        let target = collected.as_mut().expect("collected clipboard bytes exist");
                        let result = source[done..done + count].iter().try_for_each(|value| {
                            let byte = value.as_u64().and_then(|value| u8::try_from(value).ok()).ok_or_else(|| invalid("raster.clipboard.item-invalid"))?;
                            target.push(byte);
                            Ok::<_, ValueError>(())
                        }).map(|()| ((), RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() }));
                        RetainedWorkOutcome { result, work: 1 }
                    })?;
                } else {
                    let collected = self.collected.as_mut().ok_or_else(lost)?;
                    if self.ingress.begin_bytes(collected, cx)? { self.collected = None; }
                }
            }
            _ => return Err(invalid("raster.clipboard.item-invalid").into()),
        }
        Ok(())
    }

    fn decode(&mut self, request: &mut ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.set_stage("raster-paste-decode");
        if !self.png.started() && self.ingress.output().is_none() { return self.receive(request, cx); }
        if let Err(failure) = self.png.step(self.ingress.output_mut().ok_or_else(lost)?, cx) {
            if self.png.failure.is_some() {
                return Err(OriginalTurnFailure { primary: invalid("raster.clipboard.item-invalid").into(), ..failure });
            }
            return Err(failure);
        }
        Ok(())
    }

    fn layer(&mut self, request: &ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.set_stage("raster-paste-layer");
        if self.candidate.is_none() {
            let input = self.input.as_ref().ok_or_else(lost)?;
            let properties = self.png.properties.ok_or_else(lost)?;
            let dimensions = [properties.width, properties.height];
            let (affine, origin) = if let Some(geometry) = input.geometry {
                if dimensions != geometry.dimensions { return Err(invalid("raster.clipboard.item-invalid").into()); }
                (geometry.transform, geometry.origin.map(i64::from))
            } else {
                (source_pixel_affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], dimensions, dimensions)
                    .ok_or_else(|| invalid("raster.clipboard.item-invalid"))?, [0, 0])
            };
            let transform = pasted_affine(&input.placement, affine, origin, dimensions[0], dimensions[1])
                .ok_or_else(|| invalid("raster.clipboard.placement-out-of-range"))?;
            let german = request.ui_axes.is_some_and(|(locale, _)| locale.as_str().starts_with("de"));
            let carried = input.geometry.map(|geometry| geometry.style.name).filter(|name| !name.as_str().is_empty());
            self.builder.name = Some(carried.unwrap_or_else(|| InlineText::truncated(if german { "Eingefügtes Bild" } else { "Pasted Image" })));
            self.builder.transform = RasterTransform::from_affine(transform);
            self.builder.step(&mut self.png, &mut self.candidate, cx)?;
        } else if self.asset.is_none() {
            let demand = RasterImagePayload::owned_birth_demands();
            let bytes = size_of::<Option<SemioImageSnapshot>>() + size_of::<RasterImagePayload>();
            let candidate = self.candidate.as_mut().ok_or_else(lost)?;
            admit_original_construction_settled(cx, &mut self.construction, &mut self.asset, OriginalConstructionDemand { items: 1, copy_bytes: bytes + demand.copy_bytes, capacity_bytes: demand.capacity_bytes, release_bytes: 0, depth: demand.depth }, RasterImagePayload::owned_birth_work() + 1, |scope, _| {
                let Some(image) = candidate.1.take() else { return RetainedWorkOutcome { result: Err(lost()), work: 1 }; };
                let original = scope.retained_grant();
                let turn = RasterImagePayload::from_owned(image, RetainedCloneGrant { maximum_copy_bytes: original.maximum_copy_bytes - bytes, ..original });
                RetainedWorkOutcome { work: turn.work + 1, result: match turn.result { Ok((asset, mut progress)) => { progress.copied_bytes += bytes; Ok((asset, progress)) } Err((error, image)) => { candidate.1 = Some(image); Err(error) } } }
            })?;
        } else {
            let index = request.snapshot.layers.len();
            let rows = 2 * size_of::<RasterMutation>();
            let node = size_of::<RasterLayerNode>();
            let bytes = size_of::<Candidate>() + size_of::<Option<RasterImagePayload>>() + rows + node;
            let style = self.input.as_ref().ok_or_else(lost)?.geometry.map(|geometry| geometry.style);
            let carried_mask = style.and_then(|style| style.mask)
                .filter(|mask| mask.image_key.is_none_or(|key| request.snapshot.assets.get(key.as_str()).is_some()));
            let effects = style.and_then(|style| style.effects).and_then(|effects| effects.style());
            let key_bytes = carried_mask.and_then(|mask| mask.image_key).map_or(0, |key| key.as_str().len()) + effects.as_ref().map_or(0, |effects| effects.heap_bytes());
            let (candidate, asset, decoded) = (&mut self.candidate, &mut self.asset, &mut self.decoded);
            admit_original_construction_settled(cx, &mut self.construction, &mut self.mutations, OriginalConstructionDemand { items: 1, copy_bytes: bytes, capacity_bytes: rows + node + key_bytes, release_bytes: 0, depth: 1 }, 1, |_, _| {
                let (asset_id, _, mut layer) = candidate.take().expect("paste candidate was checked");
                let asset = asset.take().expect("paste asset was checked");
                if let (Some(style), RasterLayerNode::Pixel { opacity, blend_mode, mask, style: worn, .. }) = (style, &mut layer) {
                    *worn = effects;
                    *opacity = style.opacity;
                    *blend_mode = style.blend_mode;
                    *mask = carried_mask.map(|carried| {
                        let [x, y, a, b, c, d] = carried.transform;
                        RasterLayerMask {
                            enabled: carried.enabled, linked: carried.linked, invert: carried.invert, width: carried.width, height: carried.height,
                            image_key: carried.image_key.map(|key| key.as_str().to_owned()), transform: RasterTransform { x, y, a, b, c, d },
                        }
                    });
                }
                let rows_value = vec![
                    RasterMutation::AddLayerAsset(semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::mutation::AddLayerAsset { asset_id, asset }),
                    RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::mutation::CreateLayer { parent_id: None, index, layer: Box::new(layer) }),
                ];
                *decoded = true;
                RetainedWorkOutcome { result: Ok((rows_value, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: rows + node + key_bytes, ..Default::default() })), work: 1 }
            })?;
        }
        Ok(())
    }

    fn step_value<'a>(&'a mut self, request: &mut ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if cx.should_yield() { return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into); }
        if !self.decoded {
            if self.input.is_none() {
                self.prepare(request, cx)?;
            } else if !self.png.ready() && self.candidate.is_none() {
                self.decode(request, cx)?;
            } else {
                self.layer(request, cx)?;
            }
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        cx.set_stage("raster-paste-publish");
        if !self.completed {
            if !request.completion.has_mounted_consumer() { return Err(invalid("Raster paste completion consumer is absent").into()); }
            if self.emission.is_none() {
                let bytes = size_of::<Option<Vec<RasterMutation>>>() + size_of::<Option<Pending<A>>>();
                let layer = pasted_layer_id(self.mutations.as_deref()).ok_or_else(lost)?;
                let properties = self.png.properties.ok_or_else(lost)?;
                let locale = request.ui_axes.map_or("en", |(locale, _)| locale.as_str());
                let notice = admit_new_image(&request.snapshot, properties.width, properties.height, locale)?;
                let notice_bytes = notice.as_ref().map_or(0, |message| message.capacity() + size_of::<Effect>());
                let selection_bytes = notice_bytes + size_of::<InteractionWrite>() + size_of::<semio_framework::InteractionTarget>() + SELECTION_DOMAIN.len() + SELECTION_GRANULARITY.len() + layer.len();
                let mutations = &mut self.mutations;
                admit_original_construction_settled(cx, &mut self.construction, &mut self.emission, OriginalConstructionDemand { items: 1, copy_bytes: bytes, capacity_bytes: selection_bytes, release_bytes: 0, depth: 1 }, 1, |_, actual| {
                    let taken = mutations.take();
                    let result = taken.ok_or_else(lost).map(|artifact_mutations| {
                        let interaction_writes = pasted_layer_id(Some(&artifact_mutations)).map(|layer| InteractionWrite::replace(SELECTION_DOMAIN, SELECTION_GRANULARITY, Some(layer.to_owned()))).into_iter().collect();
                        let effects = notice.map(|message| Effect::Notify { message }).into_iter().collect();
                        *actual = Some(selection_bytes);
                        let emit = Emit { artifact_mutations, interaction_writes, effects, ui_scope: semio_framework::kernel::UiDirtyScope::Full, ..Default::default() };
                        ((Ok(emit), EphemeralEmit::default()), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: selection_bytes, ..Default::default() })
                    });
                    RetainedWorkOutcome { result, work: 1 }
                })?;
                return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
            }
            if !request.completion.complete_emit_original(&mut self.emission, &mut self.completed, cx)? {
                return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
            }
        }
        JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into)
    }

    fn admission(&self) -> Option<&OriginalConstructionAdmission> {
        [&self.construction, &self.ingress.construction, &self.png.construction, &self.builder.construction].into_iter().find(|admission| !admission.terminal_is_empty())
    }
}

impl<A: RasterClipboardApp, const TURN_RELEASE: usize> ArtifactReservedWork<A> for PasteWork<A, TURN_RELEASE> {
    fn step<'a>(&'a mut self, request: &'a mut ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(request, cx).map_err(coded_refusal))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            _ => Err(ValueError::invariant("clipboard paste has no other outcome")),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(admission) = self.admission() {
            if admission.failure_untaken() {
                let demand = admission.take_failure_demand();
                return Ok(RetirementDemand { copy_bytes: demand.copy_bytes, depth: demand.depth, ..Default::default() });
            }
            return Ok(admission.close_demand());
        }
        if !self.builder.empty() { return self.builder.close_demands(body); }
        if !self.png.empty() { return self.png.close_demands(body); }
        if !self.ingress.empty() { return self.ingress.close_demands(body); }
        if self.failure.is_some() { return self.retirement.next_owner_demands::<OriginalConstructionFailure>(true, &None, body); }
        if self.collected.is_some() { return self.retirement.next_owner_demands::<Vec<u8>>(true, &None, body); }
        if self.candidate.is_some() { return self.retirement.next_owner_demands::<Candidate>(true, &None, body); }
        if self.asset.is_some() { return self.retirement.next_owner_demands::<RasterImagePayload>(true, &None, body); }
        if self.mutations.is_some() { return self.retirement.next_owner_demands::<Vec<RasterMutation>>(true, &None, body); }
        self.retirement.next_owner_demands::<Pending<A>>(self.emission.is_some(), &None, body)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        if let Some(admission) = [&mut self.construction, &mut self.ingress.construction, &mut self.png.construction, &mut self.builder.construction].into_iter().find(|admission| !admission.terminal_is_empty()) {
            if admission.failure_untaken() {
                let demand = admission.take_failure_demand();
                let moved = admission.take_failure_into_step(&mut self.failure, cx)?;
                let progress = if moved { RetainedCloneProgress { copied_items: demand.items, copied_bytes: demand.copy_bytes, ..Default::default() } } else { Default::default() };
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            return Ok(InteractiveJobCloseStep::Pending { progress: admission.retire_step(cx)?.progress() });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
            if !self.builder.empty() { return self.builder.close_step(body, effect); }
            if !self.png.empty() { return self.png.close_step(body, effect); }
            if !self.ingress.empty() { return self.ingress.close_step(body, effect); }
            let turn = if self.failure.is_some() {
                self.retirement.begin_granted(&mut self.failure, effect)
            } else if self.collected.is_some() {
                self.retirement.begin_granted(&mut self.collected, effect)
            } else if self.candidate.is_some() {
                self.retirement.begin_granted(&mut self.candidate, effect)
            } else if self.asset.is_some() {
                self.retirement.begin_granted(&mut self.asset, effect)
            } else if self.mutations.is_some() {
                self.retirement.begin_granted(&mut self.mutations, effect)
            } else {
                self.retirement.begin_granted(&mut self.emission, effect)
            };
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                work: turn.work,
            })
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Complete { progress } if !self.terminal_is_empty() => InteractiveJobCloseStep::Pending { progress },
            step => step,
        })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.admission().is_none() && self.failure.is_none() && self.retirement.is_empty()
            && self.collected.is_none() && self.ingress.empty() && self.png.empty() && self.builder.empty()
            && self.candidate.is_none() && self.asset.is_none() && self.mutations.is_none() && self.emission.is_none()
    }
}

impl<A: RasterClipboardApp, const TURN_RELEASE: usize> Drop for PasteWork<A, TURN_RELEASE> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || !self.closing || self.terminal_is_empty(), "clipboard Paste requires funded retirement");
    }
}

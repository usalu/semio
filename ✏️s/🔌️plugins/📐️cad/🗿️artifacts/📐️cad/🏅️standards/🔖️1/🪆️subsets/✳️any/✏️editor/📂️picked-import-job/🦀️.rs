//! 📂️ The reserved job of a file the shell picked for Import CAD File: it borrows the file's pages from the paged original-media route, admits the whole file once, reads it in funded slices that report progress and stop on cancel, and only then decodes and publishes it.

use super::*;
use semio_framework_job::{JobOutcomeBorrow, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::original_media::OriginalMediaLoan;
use semio_plugin::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest, EphemeralEmit};
use semio_s_artifact_cad_cad_io::import_admission::{admit_cad_import_bytes, cad_import_target_pane, plan_cad_import_objects, CadImportFormat, CadImportRefusal, CadImportRun, CadImportStep, CAD_IMPORT_SNIFF_BYTES};
use semio_s_artifact_cad_cad_io::import_objects::CadObjectImport;
use semio_s_artifact_cad_cad_io::spatial::{pages_copy::SpatialPagedVecPreparation, probe::SpatialSchemaProbe};

type Request = ArtifactReservedToolJobRequest<EditorApp<CadPlayApp>>;

/// 🧵️ The staged work of one picked CAD file: admit, read slice by slice, decode once, qualify the existing pane children the object lands on through the shared child-edit work, publish.
pub(super) struct CadPickedImportWork {
    run: CadImportRun,
    pane: Option<CadPaneId>,
    ready: Option<(CadImportFormat, Vec<u8>)>,
    /// 🧵️ The read file's parts while they are converted one per turn.
    converting: Option<(CadImportFormat, CadObjectImport)>,
    json_route: Option<bool>,
    sniff_offset: usize,
    sniff_bom: u8,
    copy: Option<SpatialPagedVecPreparation>,
    flat: std::mem::ManuallyDrop<Option<Vec<u8>>>,
    probe: Option<SpatialSchemaProbe>,
    modelspace: Option<bool>,
    archive_media: std::mem::ManuallyDrop<Option<(String, semio_framework::Media)>>,
    archive_published: bool,
    edit: CadChildEditWork,
    staged: bool,
    supplied: bool,
    completed: bool,
    closing: bool,
    rejection: std::mem::ManuallyDrop<Option<semio_plugin::app::ArtifactToolCompletionRejection<EditorApp<CadPlayApp>>>>,
    retirement: semio_framework_value::retained_clone::RetainedCloneClose,
}

impl Default for CadPickedImportWork {
    fn default() -> Self {
        Self { run: CadImportRun::default(), pane: None, ready: None, converting: None, json_route: None, sniff_offset: 0, sniff_bom: 0, copy: None, flat: Default::default(), probe: None, modelspace: None, archive_media: Default::default(), archive_published: false, edit: CadChildEditWork::new("importCadFile"), staged: false, supplied: false, completed: false, closing: false, rejection: Default::default(), retirement: Default::default() }
    }
}

fn invalid(reason: &'static str) -> OriginalTurnFailure {
    ValueError::literal(ValueRefusalKind::InvalidValue, reason).into()
}

fn pay(cx: &mut StepContext<'_>, copied: usize, capacity: usize, work: u64) -> Result<bool, OriginalTurnFailure> {
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: capacity, ..Default::default() };
    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < work || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
    cx.retained_progress().checked_add(progress)?; cx.consume_retained(progress)?; cx.consume_fuel(work); Ok(true)
}

impl CadPickedImportWork {
    fn advance(&mut self, request: &mut Request, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'_>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into);
        }
        if cx.should_yield() {
            return Ok(None);
        }
        if self.completed {
            return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
        }
        let Some(ArtifactReservedToolInput::OriginalPicker { input }) = request.input.as_mut() else {
            return Err(invalid("the picked CAD file lost its original-media input"));
        };
        let live = OriginalMediaLoan { operation_id: input.loan().operation_id, generation: input.loan().generation, instance_id: request.app_instance_id, document_id: &request.parent_document_id, base_revision: &request.canonical_base_revision };
        if input.loan() != live {
            return Err(invalid("the picked CAD file changed its document identity"));
        }
        let received = match input.current_input(live, cx) {
            Ok(Some(received)) => received,
            Ok(None) => return Ok(None),
            Err(error) => {
                self.closing = true;
                return Err(error);
            }
        };
        if self.ready.is_none() && self.converting.is_none() && !self.supplied {
            let Some(pages) = received.bytes.original() else {
                return Err(invalid("the picked CAD file lost its original pages"));
            };
            if self.pane.is_none() {
                self.pane = Some(cad_import_target_pane(received.target).ok_or_else(|| invalid("the picked CAD file names no pane"))?);
            }
            if self.json_route.is_none() {
                if !pay(cx, size_of::<usize>() + size_of::<u8>() + size_of::<Option<bool>>(), 0, 1)? { return Ok(None); }
                if self.sniff_offset >= pages.len().min(CAD_IMPORT_SNIFF_BYTES) { self.json_route = Some(false); }
                else {
                    let byte = *pages.contiguous_at(self.sniff_offset).and_then(|part| part.first()).ok_or_else(|| invalid("the picked file lost its original sniff byte"))?;
                    if self.sniff_offset == 0 && byte == 0xef { self.sniff_bom = 1; self.sniff_offset += 1; }
                    else if self.sniff_bom == 1 || self.sniff_bom == 2 {
                        if byte == if self.sniff_bom == 1 { 0xbb } else { 0xbf } { self.sniff_bom += 1; self.sniff_offset += 1; }
                        else { self.json_route = Some(false); }
                    }
                    else if byte.is_ascii_whitespace() { self.sniff_offset += 1; }
                    else if matches!(byte, b'{' | b'[') {
                        self.json_route = Some(admit_cad_import_bytes(&[byte], pages.len()).map_err(|refusal| refusal.fault())? == CadImportFormat::Scene);
                    } else { self.json_route = Some(false); }
                }
                return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
            }
            if self.json_route == Some(true) {
                if self.archive_media.is_some() || self.archive_published {
                    if !request.completion.complete_archive_media_original(&mut self.archive_media, &mut self.archive_published, cx)? { return Ok(None); }
                    if !pay(cx, size_of::<bool>(), 0, 1)? { return Ok(None); }
                    self.completed = true;
                    return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
                }
                if self.modelspace == Some(false) && self.probe.is_none() {
                    if self.flat.is_some() || !self.retirement.is_empty() {
                        let body = cx.retained_grant().maximum_copy_bytes;
                        let demand = self.retirement.next_owner_demands::<Vec<u8>>(self.flat.is_some(), &None, body)?;
                        cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                            if self.retirement.is_empty() {
                                let turn = self.retirement.begin_granted(&mut self.flat, effect);
                                semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(semio_framework_value::RetainedCloneStep::Complete(Default::default()))).map_err(Into::into), work: turn.work })
                            } else { self.retirement.step_granted(body, effect) }
                        }))?;
                        return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                    }
                    if !pay(cx, size_of::<Option<bool>>(), 0, 1)? { return Ok(None); }
                    self.json_route = Some(false);
                    return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                }
                if self.flat.is_none() {
                    if self.copy.is_none() {
                        if !pay(cx, size_of::<Option<SpatialPagedVecPreparation>>(), 0, 1)? { return Ok(None); }
                        self.copy = Some(SpatialPagedVecPreparation::new(pages, cx)?);
                        return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                    }
                    self.copy.as_mut().ok_or_else(|| invalid("the picked page copy is missing"))?.advance(pages, &mut self.flat, cx)?;
                    return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                }
                if let Some(copy) = self.copy.as_mut() {
                    if !cx.with_original_retirement(|cx| copy.close_step(cx))? { return Ok(None); }
                    if !pay(cx, size_of::<Option<SpatialPagedVecPreparation>>(), 0, 1)? { return Ok(None); }
                    self.copy = None;
                    return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                }
                if self.modelspace.is_none() {
                    let bytes = self.flat.as_deref().ok_or_else(|| invalid("the picked JSON lost its backing"))?;
                    if self.probe.is_none() {
                        if !pay(cx, size_of::<Option<SpatialSchemaProbe>>(), 0, 1)? { return Ok(None); }
                        self.probe = Some(SpatialSchemaProbe::for_picker(bytes, (live.operation_id, live.generation), cx));
                        return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                    }
                    let probe = self.probe.as_mut().ok_or_else(|| invalid("the picked JSON lost its probe"))?;
                    if !probe.advance(bytes, (live.operation_id, live.generation), cx)? { return Ok(None); }
                    let result = probe.is_modelspace(cx).ok_or_else(|| invalid("the picked JSON probe lost its verdict"))?;
                    if !pay(cx, size_of::<Option<bool>>(), 0, 1)? { return Ok(None); }
                    self.modelspace = Some(result);
                    return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                }
                if let Some(probe) = self.probe.as_mut() {
                    if !cx.with_original_retirement(|cx| probe.close_step(cx))? { return Ok(None); }
                    if !pay(cx, size_of::<Option<SpatialSchemaProbe>>(), 0, 1)? { return Ok(None); }
                    self.probe = None;
                    return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                }
                if self.archive_media.is_none() && !self.archive_published {
                    let schema = "spatial.modelspace";
                    let port = "spatial:in";
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<(String, semio_framework::Media)>>() + size_of::<Option<Vec<u8>>>() + schema.len() + port.len(), retained_capacity_bytes: schema.len() + port.len(), ..Default::default() };
                    let grant = cx.retained_grant();
                    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || grant.maximum_depth == 0 || !progress.fits(grant) { return Ok(None); }
                    cx.retained_progress().checked_add(progress)?;
                    let Some((result, work)) = cx.with_original_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                        if !effect.performed(1)? { return Ok(None); }
                        let port = port.to_owned(); let schema = schema.to_owned();
                        let actual = RetainedCloneProgress { retained_capacity_bytes: port.capacity() + schema.capacity(), ..progress };
                        *self.archive_media = Some((port, semio_framework::Media { media_type: semio_framework::MediaType { class: semio_framework::MediaClass::ThreeD, form: semio_framework::MediaForm::Value }, payload: semio_framework::MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Bytes(self.flat.take().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "the picked JSON lost its backing"))?) } }));
                        Ok(Some(actual))
                    })? else { return Ok(None); };
                    let Some(actual) = result? else { return Ok(None); };
                    cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX)); cx.consume_retained(actual)?;
                    return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                }
                return Err(invalid("the picked modelspace lost its archive media"));
            }
            let resident = semio_framework_trace::guest_linear_memory_bytes().unwrap_or(0);
            let ceiling = semio_framework_trace::guest_linear_memory_refusal_ceiling_bytes();
            let slices = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).max(1);
            match self.run.step(pages, resident, ceiling, slices, false).map_err(|refusal| refusal.fault())? {
                CadImportStep::Reading { units, received: bytes_in, .. } => {
                    cx.set_stage(if bytes_in == 0 { "cad-import-admit" } else { "cad-import-read" });
                    cx.consume_fuel(units.max(1) as u64);
                }
                CadImportStep::Complete { format, bytes } => {
                    cx.consume_fuel(1);
                    self.ready = Some((format, bytes));
                }
                CadImportStep::Cancelled => return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into),
            }
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        let pane = self.pane.ok_or_else(|| invalid("the picked import names no pane"))?;
        let owned = request.parent_document_id.len() + request.authoring_seed.len();
        let copied = 2 * size_of::<AppOperationContext>() + 2 * size_of::<ChildContentView>() + owned;
        let demand = RetirementDemand { copy_bytes: copied, capacity_bytes: owned, release_bytes: owned, depth: 1 };
        if !self.staged {
            let tool = CAD_RETAINED_TOOL_IDS.iter().position(|id| *id == "importCadFile").ok_or_else(|| invalid("the CAD import tool is not a retained tool"))?;
            self.staged = self.edit.stage_tool(tool, cx)?;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        if !self.supplied {
            if let Some((format, bytes)) = self.ready.take_if(|(format, _)| *format != CadImportFormat::Scene) {
                cx.set_stage("cad-import-decode");
                let plan = plan_cad_import_objects(format, &semio_framework_value::DslValue::Bytes(bytes)).map_err(|refusal| refusal.fault())?;
                self.converting = Some((format, plan));
                cx.consume_fuel(1);
                return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
            }
            if let Some((format, import)) = self.converting.as_mut() {
                let (converted, parts) = import.progress();
                if converted < parts {
                    cx.set_stage("cad-import-convert");
                    let refused = CadImportRefusal::Unreadable(*format);
                    import.step().ok_or_else(|| refused.fault())?;
                    cx.consume_fuel(1);
                    return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
                }
            }
            if !cx.retained_work_can_enter(demand) {
                return Ok(None);
            }
            let operation = AppOperationContext { retained: request.retained, app_instance_id: request.app_instance_id, parent_document_id: request.parent_document_id.clone(), operation_id: cx.operation().0, generation: cx.generation().0, canonical_base_revision: request.canonical_base_revision, authoring_seed: request.authoring_seed.clone() };
            let capacity = operation.parent_document_id.capacity() + operation.authoring_seed.capacity();
            let doc = ArtifactView::with_children(request.snapshot.as_ref(), request.history.as_ref(), request.children.clone()).bound_to_operation(operation);
            cx.set_stage("cad-import-place");
            let emit = match (self.converting.take(), self.ready.take()) {
                (Some((format, import)), _) => import_cad_file::import_objects_emit(format, import.into_objects(), pane, &doc, request.ui_axes),
                (None, Some((format, bytes))) => import_cad_file::import_value_emit(format, &semio_framework_value::DslValue::Bytes(bytes), pane, &doc, request.ui_axes).map(|(emit, _)| emit),
                (None, None) => return Err(invalid("the picked file was not read before its edit is decided")),
            };
            drop(doc);
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: capacity, released_bytes: capacity })?;
            self.edit.supply(emit?)?;
            self.supplied = true;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        if !self.edit.has_operation() {
            if !self.edit.admit_operation(request, cx)? { return Ok(None); }
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        cx.set_stage("cad-import-qualify");
        let mut qualified = Ok(None);
        let mut progressed = false;
        for _ in 0..64 {
            let before = (cx.fuel_remaining(), cx.retained_progress());
            let source = ChildEditSource::Request { read: &request.snapshot_read, children: &request.children };
            qualified = self.edit.advance(&source, cx);
            if !matches!(qualified, Ok(None)) {
                break;
            }
            progressed |= before != (cx.fuel_remaining(), cx.retained_progress());
            if cx.should_yield() || cx.is_cancelled() || before == (cx.fuel_remaining(), cx.retained_progress()) {
                break;
            }
        }
        let Some(emit) = qualified? else {
            return if progressed { JobOutcomeBorrow::admit_yield(cx).map_err(Into::into) } else { Ok(None) };
        };
        if let Err(rejected) = request.completion.complete(Ok(emit), EphemeralEmit::default()) {
            *self.rejection = Some(rejected);
            return Err(invalid("the picked CAD file's completion was rejected"));
        }
        self.completed = true;
        JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into)
    }

    fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.flat.is_some() { return self.retirement.next_owner_demands::<Vec<u8>>(true, &None, body); }
        if self.archive_media.is_some() { return self.retirement.next_owner_demands::<(String, semio_framework::Media)>(true, &None, body); }
        self.retirement.next_owner_demands::<semio_plugin::app::ArtifactToolCompletionRejection<EditorApp<CadPlayApp>>>(self.rejection.is_some(), &None, body)
    }
}

impl semio_plugin::plugin_app_close_prelude::ArtifactReservedWork<EditorApp<CadPlayApp>> for CadPickedImportWork {
    fn step<'a>(&'a mut self, request: &'a mut Request, cx: &mut StepContext<'_>, _: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.advance(request, cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, ValueError> {
        use semio_framework_job::JobOutcomeKind;
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete if self.completed => descriptor.complete(None, None),
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "the picked CAD file's outcome is not owned")),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(probe) = self.probe.as_ref() { return if probe.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: size_of::<Option<SpatialSchemaProbe>>(), depth: 1, ..Default::default() }) } else { probe.close_demands(body) }; }
        if let Some(copy) = self.copy.as_ref() { return Ok(if copy.terminal_is_empty() { RetirementDemand { copy_bytes: size_of::<Option<SpatialPagedVecPreparation>>(), depth: 1, ..Default::default() } } else { copy.close_demands() }); }
        if self.edit.terminal_is_empty() { self.demands(body) } else { self.edit.close_demands(body) }
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, OriginalTurnFailure> {
        self.closing = true;
        self.ready = None;
        self.converting = None;
        if self.probe.is_some() || self.copy.is_some() {
            let before = cx.retained_progress();
            if let Some(probe) = self.probe.as_mut() {
                if probe.terminal_is_empty() {
                    let demand = RetirementDemand { copy_bytes: size_of::<Option<SpatialSchemaProbe>>(), depth: 1, ..Default::default() };
                    return semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| { if !effect.performed(1)? { return Ok::<_, ValueError>(semio_framework_value::RetainedCloneStep::Progress(Default::default())); } self.probe = None; Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) });
                }
                cx.with_original_retirement(|cx| probe.close_step(cx))?;
            } else if let Some(copy) = self.copy.as_mut() {
                if copy.terminal_is_empty() {
                    let demand = RetirementDemand { copy_bytes: size_of::<Option<SpatialPagedVecPreparation>>(), depth: 1, ..Default::default() };
                    return semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| { if !effect.performed(1)? { return Ok::<_, ValueError>(semio_framework_value::RetainedCloneStep::Progress(Default::default())); } self.copy = None; Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) });
                }
                cx.with_original_retirement(|cx| copy.close_step(cx))?;
            }
            let after = cx.retained_progress();
            return Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes } });
        }
        if !self.edit.terminal_is_empty() {
            return Ok(match self.edit.close_step(cx)? {
                semio_framework_job::InteractiveJobCloseStep::Complete { progress } => semio_framework_job::InteractiveJobCloseStep::Pending { progress },
                step => step,
            });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.demands(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = if self.flat.is_some() { self.retirement.begin_granted(&mut self.flat, effect) } else if self.archive_media.is_some() { self.retirement.begin_granted(&mut self.archive_media, effect) } else { self.retirement.begin_granted(&mut self.rejection, effect) };
                semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(semio_framework_value::RetainedCloneStep::Complete(Default::default()))).map_err(Into::into), work: turn.work })
            } else {
                self.retirement.step_granted(body, effect)
            }
        })?;
        Ok(if self.terminal_is_empty() { semio_framework_job::InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.probe.is_none() && self.copy.is_none() && self.flat.is_none() && self.archive_media.is_none() && self.edit.terminal_is_empty() && self.rejection.is_none() && self.retirement.is_empty()
    }
}

//! 🎞️ Original snapshot-backed Energy elevation media export.

use super::{EditorApp, EnergyModelEditor};
use crate::file_transfer::ModelPreview;
use semio_framework::{InteractiveJobClassification, MediaClass, MediaError, MediaForm, MediaType, ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalConstructionDemand, OriginalJobReturnClaim, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, ValueError, retained_clone::RetainedCloneClose};
use semio_plugin::{ArtifactMediaExportJobRequest, ArtifactOwnedToolJobFactory, ArtifactReservedJob, ArtifactReservedToolJob, ArtifactToolPublicationContract, ArtifactToolPublicationLane, MediaConstruction};
use semio_plugin::app::{ArtifactMediaExportRequestRetirement, ArtifactMediaExportResult, ArtifactOutputChunks};

const TOOL: &str = "export-media:image:out";
const PORT: &str = "image:out";
const SCHEMA: &str = "2d.image";
const MIME: &str = "image/svg+xml";
type App = EditorApp<EnergyModelEditor>;
type Request = ArtifactMediaExportJobRequest<App>;
type Output = Result<ArtifactMediaExportResult, MediaError>;

fn demand(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

pub(super) fn io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: crate::ENERGY_MODEL_DOCUMENT_SCHEMA.into(),
        artifact_media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
        ports: vec![semio_plugin::MediaPortSpec { id: PORT.into(), label: semio_plugin::LocalizedLabel::native("Elevation", "Ansicht"), direction: semio_plugin::MediaPortDirection::Out, media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, kind_id: Some(SCHEMA.into()), required: false, multiplicity: semio_framework::PortMultiplicity::Many }, semio_plugin::native_snapshot_export::snapshot_pack_output_port(), semio_plugin::MediaPortSpec { id: crate::file_transfer::weather::PORT.into(), label: semio_plugin::LocalizedLabel::native("Embedded EPW", "Eingebettete EPW-Datei"), direction: semio_plugin::MediaPortDirection::Out, media_type: MediaType { class: MediaClass::Data, form: MediaForm::Document }, kind_id: Some(crate::file_transfer::weather::SCHEMA.into()), required: false, multiplicity: semio_framework::PortMultiplicity::Many }],
        export_formats: Vec::new(),
        import_formats: Vec::new(),
        artifact: semio_plugin::ArtifactPresentation { id: "data.model".into(), name: "Energy Model".into(), dimension: "data".into(), component_kind: "energy".into() },
    }
}

#[derive(Default, semio_framework_value::RetireOwned)]
struct Buffers {
    preview: ModelPreview,
    source: Option<OriginalSourceBinding>,
    page: Option<Vec<u8>>,
    result: Option<Output>,
    encoded: bool,
}

/// 🖼️ Exports the mounted original snapshot without cloning its geometry.
pub(super) struct Export {
    request: Option<Request>,
    retirement: Option<ArtifactMediaExportRequestRetirement<App>>,
    buffers: Option<Buffers>,
    buffer_close: RetainedCloneClose,
    published: bool,
    closing: bool,
}

impl Export {
    pub(super) fn admit(request: &mut Option<Request>, output: &mut Option<Box<dyn ArtifactReservedJob + Send>>, construction: &mut MediaConstruction, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if output.is_none() || construction.settling() {
            let source = request.as_ref().ok_or_else(|| ValueError::invariant("energy media source is absent"))?;
            if source.port != PORT || source.tool_id != TOOL || !std::ptr::eq(source.snapshot_read.get(), source.snapshot.as_ref()) || source.operation_context.parent_document_id != source.parent_document_id || source.operation_context.canonical_base_revision != source.canonical_base_revision {
                return Err(ValueError::invariant("energy media source differs from its original request").into());
            }
            let bytes = size_of::<Self>();
            construction.built(cx, output, OriginalConstructionDemand { items: 1, copy_bytes: bytes, capacity_bytes: bytes, release_bytes: 0, depth: 1 }, || Ok((Box::new(Self { request: None, retirement: None, buffers: None, buffer_close: Default::default(), published: false, closing: false }), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, ..Default::default() })))?;
            return Ok(false);
        }
        let owner = (output.as_deref_mut().unwrap() as &mut dyn std::any::Any).downcast_mut::<Self>().ok_or_else(|| ValueError::invariant("energy media requires its original body"))?;
        if owner.request.is_some() { return Ok(request.is_none()); }
        let bytes = size_of::<Request>() + size_of::<Buffers>();
        if !cx.retained_work_can_enter(demand(bytes)) { return Ok(false); }
        owner.request = Some(request.take().ok_or_else(|| ValueError::invariant("energy media source is absent"))?);
        owner.buffers = Some(Buffers::default());
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(true)
    }

    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'_>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if self.published { return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into); }
        if cx.should_yield() { return Ok(None); }
        let request = self.request.as_ref().ok_or_else(|| ValueError::invariant("energy media source is absent"))?;
        if request.source_identity != (cx.operation(), cx.generation()) { return Err(ValueError::invariant("energy media operation changed").into()); }
        let buffers = self.buffers.as_mut().ok_or_else(|| ValueError::invariant("energy media buffers are absent"))?;
        if let Some(binding) = buffers.source {
            if !binding.matches(cx) { return Err(ValueError::invariant("energy media original source changed").into()); }
        } else {
            let bytes = size_of::<Option<OriginalSourceBinding>>();
            if !cx.retained_work_can_enter(demand(bytes)) { return Ok(None); }
            buffers.source = Some(OriginalSourceBinding::borrow(cx));
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(None);
        }
        cx.set_stage("energy-svg-export");
        if buffers.result.is_some() {
            request.completion.complete_original(&mut buffers.result, &mut self.published, cx)?;
        } else if buffers.page.is_some() {
            request.output_chunks.push_original(&mut buffers.page, Some(&request.output_credit), cx)?;
        } else if buffers.preview.page_ready() {
            buffers.page = buffers.preview.take_paid_page(cx)?;
        } else if !buffers.encoded {
            buffers.encoded = buffers.preview.advance_paid(request.snapshot_read.get(), cx)?;
        } else if !request.output_chunks.is_sealed() {
            request.output_chunks.seal_original(cx)?;
        } else {
            let capacity = SCHEMA.len() + MIME.len();
            let bytes = size_of::<Output>() + capacity;
            if !cx.retained_work_can_enter(RetirementDemand { capacity_bytes: capacity, ..demand(bytes) }) { return Ok(None); }
            request.output_credit.credit_original(SCHEMA.len())?;
            buffers.result = Some(Ok(ArtifactMediaExportResult { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, schema: SCHEMA.into(), mime_type: MIME.into(), chunks: request.output_chunks.clone() }));
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: capacity, ..Default::default() })?;
            cx.consume_fuel(1);
        }
        Ok(None)
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.buffers.is_some() || !self.buffer_close.is_empty() { return self.buffer_close.next_owner_demands::<Buffers>(self.buffers.is_some(), &None, body); }
        if self.request.is_some() { return Ok(demand(size_of::<Request>() + size_of::<ArtifactMediaExportRequestRetirement<App>>())); }
        match &self.retirement { Some(retirement) if !retirement.terminal_is_empty() => retirement.retirement_demands(body), _ => Ok(demand(0)) }
    }
}

impl ArtifactReservedJob for Export {}
impl InteractiveJob for Export {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> { InteractiveJobStep::from_callback(self.advance(cx)) }
    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> { match descriptor.kind() { JobOutcomeKind::Cancelled => descriptor.cancelled(), JobOutcomeKind::Yield => descriptor.yielded(), _ => descriptor.complete(None, None) } }
    fn begin_close(&mut self) { self.closing = true; }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demands(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.depth) }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        let body = cx.retained_grant().maximum_copy_bytes;
        let quote = self.close_demands(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, quote, |effect| {
            if !self.buffer_close.is_empty() { return self.buffer_close.step_granted(body, effect); }
            if self.buffers.is_some() {
                let turn = self.buffer_close.begin_granted(&mut self.buffers, effect);
                return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) });
            }
            if let Some(retirement) = self.retirement.as_mut() { if !retirement.terminal_is_empty() { return retirement.close_step(effect); } }
            let result = (|| {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                if let Some(request) = self.request.take() { self.retirement = Some(ArtifactMediaExportRequestRetirement::new(request)); } else { self.retirement = None; }
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() }))
            })();
            RetirementPollExit::settle(effect, result)
        })?;
        Ok(match step { InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked, _ if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() }, _ => InteractiveJobCloseStep::Pending { progress: step.progress() } })
    }
    fn terminal_is_empty(&self) -> bool { self.request.is_none() && self.retirement.is_none() && self.buffers.is_none() && self.buffer_close.is_empty() }
}

pub(super) struct Factory([ToolFactoryKey; 1]);
impl Factory { pub(super) fn new(controller: &str) -> Self { Self([ToolFactoryKey::new(controller, TOOL)]) } }
impl ToolJobFactory for Factory {
    type Payload = ArtifactReservedToolJob;
    type Job = ArtifactReservedToolJob;
    fn keys(&self) -> &[ToolFactoryKey] { &self.0 }
    fn payload_schema_id(&self) -> &str { SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::resumable(4096, 4096, 262_144, ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES, 4000, 64, 1) }
    semio_plugin::retained_command::reserved_tool_job_factory_admission!();
}
impl ArtifactOwnedToolJobFactory for Factory {
    type Owner = App;
    const TOOL_IDS: &'static [&'static str] = &[TOOL];
    const DOCUMENT_SCHEMA: &'static str = <App as semio_plugin::ArtifactApp>::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: TOOL, lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

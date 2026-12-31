//! 🖼️ Retained, single-original photo preparation; publication waits for the mounted instance owner.

use super::{config, model, RemodelingViewCommand, RemodelingViewer, PREPARE_PHOTO_PREVIEW};
use model::preview_cache::{ModelPreviewCache, PreviewCacheEntry, PreviewClaim, PreviewDocumentStamp, PreviewInsert, PreviewReserve, PreviewSettlement};
use semio_framework::kernel::UiDirtyScope;
use semio_framework_pixels::image_decoding::{PagedImageLimits, PagedRasterFormat};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use semio_plugin::{Emit, ViewerApp};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingDurableArtifact, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::OriginalPreviewJob;
use std::{cmp::Ordering, mem::size_of};

fn can_supply_decode(demand: RetirementDemand, source_stock: RetainedCloneGrant, operation_stock: RetainedCloneGrant) -> bool {
    use semio_framework_value::retained_clone::retained_clone_grant_admits;
    retained_clone_grant_admits(source_stock, demand) && retained_clone_grant_admits(operation_stock, demand)
}

type App = ViewerApp<RemodelingViewer>;
const MAXIMUM_ID_BYTES: usize = 256;
const MAXIMUM_BYTES: usize = 32 * 1024 * 1024;
const MAXIMUM_PIXELS: usize = 16 * 1024 * 1024;
const MAXIMUM_CHUNKS: usize = 8192;
const MAXIMUM_WORKING_BYTES: usize = 64 * 1024 * 1024;
const EDGE: u32 = 96;
const LOOKUP_WORK: u64 = MAXIMUM_ID_BYTES as u64 + 1;
const MAXIMUM_TURN_WORK: u64 = 65_536;

fn search_step(low: &mut usize, high: &mut usize, middle: usize, order: Ordering) -> bool {
    match order { Ordering::Less => *low = middle + 1, Ordering::Greater => *high = middle, Ordering::Equal => return true }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Start, Asset, Content, Reserve, Decode, Take, Name, ScopeBirth, ScopeVec, ScopeName, Ready, Evict, Complete }

type PreparedPhoto = PreviewCacheEntry;

/// 🧳️ Holds one exact original decode and its unpaid-free terminal custody.
pub(super) struct PhotoPreviewWork {
    phase: Phase,
    low: usize,
    high: usize,
    asset: Option<usize>,
    content: Option<usize>,
    job: Option<OriginalPreviewJob>,
    prepared: Option<ControlledRetirement<PreparedPhoto>>,
    scope: Option<ControlledRetirement<UiDirtyScope>>,
    closing: bool,
    ticket: Option<u64>,
    settlement: PreviewSettlement,
}

impl PhotoPreviewWork {
    /// 🌱️ Creates an empty allocation-free worker for one captured command.
    pub(super) fn new() -> Self { Self { phase: Phase::Start, low: 0, high: 0, asset: None, content: None, job: None, prepared: None, scope: None, closing: false, ticket: None, settlement: PreviewSettlement::Cancelled } }
    fn metadata_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 4 * size_of::<usize>() + size_of::<Phase>(), depth: 1, ..Default::default() } }
    fn pending(stage: &'static str) -> ArtifactCommandWorkStep<App> { ArtifactCommandWorkStep::Pending { stage, preview: &[] } }
    fn complete(&mut self) -> ArtifactCommandWorkStep<App> { self.phase = Phase::Complete; ArtifactCommandWorkStep::Complete(Emit { ui_scope: semio_framework::kernel::UiDirtyScope::None, ..Default::default() }) }
    fn artifact<'a>(&self, snapshot: &'a RemodelingSnapshot) -> Option<&'a RemodelingDurableArtifact> {
        snapshot.durable_artifacts.get_index(self.content?).map(|(_, content)| content)
    }
    fn claim<'a>(&self, input: &'a ArtifactCommandInputs<'_, App>) -> Option<(PreviewClaim<'a>, &'a semio_plugin::ViewModel)> {
        let RemodelingViewCommand::PreparePhotoPreview { window_id, .. } = input.command else { return None };
        let context = input.context?;
        let window = context.window_config.as_ref()?;
        let view = context.view_state.as_deref()?;
        if window.window_id() != window_id || window.window_kind_id != model::WINDOW_KIND_ID { return None; }
        let source_id = input.snapshot.assets.get_index(self.asset?)?.1.child_id.as_str();
        Some((PreviewClaim { window_id, source_id, document: PreviewDocumentStamp { generation: input.operation.generation, revision: input.operation.canonical_base_revision, provisional: context.provisional_generation() }, request_epoch: window.revision() }, view))
    }
    fn take_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        let (mut demand, work) = self.job.as_ref().and_then(OriginalPreviewJob::result_demand).ok_or_else(|| ValueError::invariant("prepared PNG is absent"))?;
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<ControlledRetirement<PreparedPhoto>>>() + size_of::<PreparedPhoto>()).ok_or_else(|| ValueError::invariant("preview handoff extent overflow"))?;
        Ok((demand, work.checked_add(1).ok_or_else(|| ValueError::invariant("preview handoff work overflow"))?))
    }
    fn name_demand(&self, snapshot: &RemodelingSnapshot) -> Result<(RetirementDemand, u64), ValueError> {
        let source = &snapshot.assets.get_index(self.asset.ok_or_else(|| ValueError::invariant("preview asset is absent"))?).ok_or_else(|| ValueError::invariant("preview asset rank changed"))?.1.child_id;
        if source.is_empty() || source.len() > MAXIMUM_ID_BYTES { return Err(ValueError::invariant("preview source is outside its bound")); }
        Ok((RetirementDemand { copy_bytes: size_of::<String>() + source.len(), capacity_bytes: source.len(), depth: 1, ..Default::default() }, source.len() as u64 + 1))
    }
    fn close_quote(&self, body: usize) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.ticket.is_some() { let (mut demand, work) = ModelPreviewCache::settle_ticket_demand(); demand.copy_bytes = demand.copy_bytes.saturating_add(size_of::<Option<u64>>()); return Ok(Some((demand, work.saturating_add(1)))); }
        if let Some(scope) = &self.scope {
            if !scope.terminal_is_empty() { return Ok(Some((scope.next_demand(body)?, scope.next_computational_work(body)?))); }
            return Ok(Some((RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<UiDirtyScope>>>(), depth: 1, ..Default::default() }, 1)));
        }
        if let Some(prepared) = &self.prepared {
            if !prepared.terminal_is_empty() { return Ok(Some((prepared.next_demand(body)?, prepared.next_computational_work(body)?))); }
            return Ok(Some((RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<PreparedPhoto>>>(), depth: 1, ..Default::default() }, 1)));
        }
        if let Some(job) = &self.job {
            return Ok(Some(job.close_demand(body)?.unwrap_or((RetirementDemand { copy_bytes: size_of::<Option<OriginalPreviewJob>>(), depth: 1, ..Default::default() }, 1))));
        }
        Ok(None)
    }
}

impl ArtifactCommandWork<App> for PhotoPreviewWork {
    fn tool_id(&self) -> &'static str { PREPARE_PHOTO_PREVIEW }
    fn extent(&self, command: &RemodelingViewCommand, _: &RemodelingSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        (!self.closing && self.phase != Phase::Complete && matches!(command, RemodelingViewCommand::PreparePhotoPreview { .. })).then_some(1)
    }
    fn publishes_checkpoints(&self) -> bool { false }
    fn admitted_work_demands(&self, input: &ArtifactCommandInputs<'_, App>, cx: &StepContext<'_>) -> Result<RetirementDemand, ValueError> {
        let demand = self.work_demands(input, cx.retained_grant().maximum_copy_bytes)?;
        if self.phase == Phase::Decode && !can_supply_decode(demand, cx.original_source_total_grant(), cx.original_total_retained_grant()) {
            return Ok(Self::metadata_demand());
        }
        Ok(demand)
    }
    fn work_demands(&self, input: &ArtifactCommandInputs<'_, App>, _: usize) -> Result<RetirementDemand, ValueError> {
        if self.phase == Phase::Decode {
            let Some(job) = self.job.as_ref() else { return Ok(RetirementDemand { copy_bytes: size_of::<Option<OriginalPreviewJob>>(), depth: 1, ..Default::default() }) };
            if job.is_ready() { return Ok(RetirementDemand { copy_bytes: size_of::<Phase>(), depth: 1, ..Default::default() }); }
            let content = self.artifact(input.snapshot).ok_or_else(|| ValueError::invariant("preview original content changed"))?;
            return match job.demand(&content.chunks) {
                Ok(Some((_, work))) if work > MAXIMUM_TURN_WORK => Ok(Self::metadata_demand()),
                Ok(quote) => Ok(quote.map_or(Default::default(), |quote| quote.0)),
                Err(error) if error.kind == ValueRefusalKind::InvalidValue => Ok(Self::metadata_demand()),
                Err(error) => Err(error),
            };
        }
        if self.phase == Phase::Reserve || self.phase == Phase::Ready {
            let Some((claim, view)) = self.claim(input) else { return Ok(Self::metadata_demand()) };
            let quote = if self.phase == Phase::Reserve { ModelPreviewCache::reserve_demand(&claim, view) } else { ModelPreviewCache::insert_demand(&claim, view) };
            return Ok(quote.map_or(Self::metadata_demand(), |quote| RetirementDemand { copy_bytes: quote.0.copy_bytes.saturating_add(Self::metadata_demand().copy_bytes).saturating_add(if self.phase == Phase::Ready { size_of::<UiDirtyScope>() } else { 0 }), ..quote.0 }));
        }
        if self.phase == Phase::ScopeBirth { return Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<UiDirtyScope>>>() + size_of::<UiDirtyScope>(), depth: 1, ..Default::default() }); }
        if self.phase == Phase::ScopeVec { return Ok(RetirementDemand { copy_bytes: 2 * size_of::<Vec<String>>() + size_of::<String>(), capacity_bytes: size_of::<String>(), depth: 1, ..Default::default() }); }
        if self.phase == Phase::ScopeName { return Ok(RetirementDemand { copy_bytes: size_of::<String>() + model::BODY_KEY.len(), capacity_bytes: model::BODY_KEY.len(), depth: 1, ..Default::default() }); }
        if self.phase == Phase::Evict {
            let (mut demand, _) = ModelPreviewCache::evict_unprotected_max_demand();
            demand.copy_bytes = demand.copy_bytes.saturating_add(size_of::<Phase>());
            return Ok(demand);
        }
        if self.phase == Phase::Take { return Ok(self.take_demand()?.0); }
        if self.phase == Phase::Name { return Ok(self.name_demand(input.snapshot)?.0); }
        Ok(Self::metadata_demand())
    }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> { self.step_with_instance_owner(input, None, cx) }
    fn step_with_instance_owner(&mut self, input: &ArtifactCommandInputs<'_, App>, owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "photo preview cancelled").into()); }
        if self.closing || self.phase == Phase::Complete { return Err(ValueError::invariant("photo preview is closing or complete").into()); }
        if cx.should_yield() { return Ok(Self::pending("photo-preview-yield")); }
        input.snapshot_read.validate_current(input.snapshot, cx)?;
        let RemodelingViewCommand::PreparePhotoPreview { window_id, asset_id } = input.command else { return Err(ValueError::invariant("photo preview command changed").into()) };
        if window_id.is_empty() || window_id.len() > MAXIMUM_ID_BYTES || asset_id.is_empty() || asset_id.len() > MAXIMUM_ID_BYTES { return Ok(self.complete()); }
        let Some(context) = input.context else { return Ok(self.complete()) };
        let Some(window) = context.window_config.as_ref() else { return Ok(self.complete()) };
        if context.view_state.is_none() { return Ok(self.complete()); }
        if window.window_id() != window_id || window.window_kind_id != model::WINDOW_KIND_ID { return Ok(self.complete()); }
        if !window.get::<config::RemodelingViewerWindowConfigOwner>().is_some_and(|state| state.show.photos) { return Ok(self.complete()); }
        match self.phase {
            Phase::Start => {
                if !cx.charge_work_unit() || !cx.charge_retained_item(Self::metadata_demand().copy_bytes, 0, 0)? { return Ok(Self::pending("photo-preview-start")); }
                self.low = 0; self.high = input.snapshot.assets.len(); self.phase = Phase::Asset;
            }
            Phase::Asset | Phase::Content => {
                if self.low == self.high { return Ok(self.complete()); }
                if !cx.charge_work_units(LOOKUP_WORK) || !cx.charge_retained_item(Self::metadata_demand().copy_bytes, 0, 0)? { return Ok(Self::pending("photo-preview-lookup")); }
                let middle = self.low + (self.high - self.low) / 2;
                let order = if self.phase == Phase::Asset {
                    input.snapshot.assets.get_index(middle).ok_or_else(|| ValueError::invariant("photo asset rank changed"))?.0.as_str().cmp(asset_id.as_str())
                } else {
                    let source = &input.snapshot.assets.get_index(self.asset.ok_or_else(|| ValueError::invariant("photo asset rank absent"))?).ok_or_else(|| ValueError::invariant("photo asset rank changed"))?.1.child_id;
                    if source.is_empty() || source.len() > MAXIMUM_ID_BYTES { return Ok(self.complete()); }
                    input.snapshot.durable_artifacts.get_index(middle).ok_or_else(|| ValueError::invariant("photo content rank changed"))?.0.as_str().cmp(source.as_str())
                };
                if search_step(&mut self.low, &mut self.high, middle, order) {
                    if self.phase == Phase::Asset { self.asset = Some(middle); self.low = 0; self.high = input.snapshot.durable_artifacts.len(); self.phase = Phase::Content; }
                    else { self.content = Some(middle); self.phase = Phase::Reserve; }
                }
            }
            Phase::Reserve => {
                let Some(owner) = owner else { return Ok(Self::pending("photo-preview-owner")) };
                let Some((claim, view)) = self.claim(input) else { return Ok(self.complete()) };
                let Some((demand, work)) = ModelPreviewCache::reserve_demand(&claim, view) else { return Ok(self.complete()) };
                let ticket = input.operation.operation_id;
                let Some(status) = owner.with_original_mut::<ModelPreviewCache, _>(|cache| {
                    if cx.retained_grant().maximum_items < 2 || cx.fuel_remaining() < work.saturating_add(1) || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: demand.copy_bytes.saturating_add(Self::metadata_demand().copy_bytes), ..demand }) { return Ok(None); }
                    if !cx.charge_retained_item(Self::metadata_demand().copy_bytes, 0, 0)? { return Ok(None); }
                    let grant = cx.retained_grant();
                    let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                        let result = cache.try_reserve(&claim, ticket, view, claim.document, claim.source_id, effect);
                        if matches!(&result, Ok(PreviewReserve::Reserved(_))) { self.ticket = Some(ticket); }
                        result
                    })? else { return Ok(None) };
                    cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                    let result = result?;
                    if let PreviewReserve::Reserved(progress) = &result { cx.consume_retained(*progress)?; }
                    Ok(Some(result))
                })? else { return Ok(Self::pending("photo-preview-owner")) };
                match status {
                    None | Some(PreviewReserve::Denied) => return Ok(Self::pending("photo-preview-reserve")),
                    Some(PreviewReserve::Stale | PreviewReserve::NotOffered) => { self.ticket = None; return Ok(self.complete()); },
                    Some(PreviewReserve::Reserved(_)) => { self.ticket = Some(ticket); self.phase = Phase::Decode; }
                }
            }
            Phase::Decode => {
                let content = self.artifact(input.snapshot).ok_or_else(|| ValueError::invariant("photo content changed"))?;
                if self.job.is_none() {
                    let format = match content.mime.as_deref() { Some("image/png") => PagedRasterFormat::Png, Some("image/jpeg") => PagedRasterFormat::Jpeg, _ => { self.settlement = PreviewSettlement::Missing; return Ok(self.complete()); } };
                    if content.kind != "image" || content.chunks.is_empty() || content.chunks.len() > MAXIMUM_CHUNKS { self.settlement = PreviewSettlement::Missing; return Ok(self.complete()); }
                    let bytes = size_of::<Option<OriginalPreviewJob>>();
                    if !cx.charge_work_unit() || !cx.charge_retained_item(bytes, 0, 0)? { return Ok(Self::pending("photo-preview-birth")); }
                    let limits = PagedImageLimits { max_bytes: MAXIMUM_BYTES, max_pixels: MAXIMUM_PIXELS, max_chunks: MAXIMUM_CHUNKS, max_working_bytes: MAXIMUM_WORKING_BYTES };
                    self.job = Some(OriginalPreviewJob::new(&content.chunks, format, limits, EDGE));
                    return Ok(Self::pending("photo-preview-source"));
                }
                let job = self.job.as_mut().expect("preview job exists");
                if job.is_ready() {
                    if !cx.charge_work_unit() || !cx.charge_retained_item(size_of::<Phase>(), 0, 0)? { return Ok(Self::pending("photo-preview-ready")); }
                    self.phase = Phase::Take; return Ok(Self::pending("photo-preview-ready"));
                }
                let demand = match job.demand(&content.chunks) {
                    Ok(Some((_, work))) if work > MAXIMUM_TURN_WORK => { self.settlement = PreviewSettlement::Missing; return Ok(self.complete()); },
                    Ok(Some((demand, _))) => demand,
                    Ok(None) => return Err(ValueError::invariant("photo preview job stalled").into()),
                    Err(error) if error.kind == ValueRefusalKind::InvalidValue => { self.settlement = PreviewSettlement::Missing; return Ok(self.complete()); },
                    Err(error) => return Err(error.into()),
                };
                if !can_supply_decode(demand, cx.original_source_total_grant(), cx.original_total_retained_grant()) {
                    self.settlement = PreviewSettlement::Missing;
                    return Ok(self.complete());
                }
                if !cx.retained_work_can_enter(demand) { return Ok(Self::pending("photo-preview-funding")); }
                let grant = cx.retained_grant();
                let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| job.advance(&content.chunks, effect))? else { return Ok(Self::pending("photo-preview-funding")) };
                cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                match result {
                    Ok(Some(progress)) => {
                        cx.consume_retained(progress)?;
                        if performed == 0 && progress == RetainedCloneProgress::default() { let (stage, _, _) = job.progress(); return Ok(Self::pending(stage)); }
                    },
                    Ok(None) => { let (stage, _, _) = job.progress(); return Ok(Self::pending(stage)); },
                    Err(error) => {
                        cx.consume_retained(error.retained_progress())?;
                        if error.kind == ValueRefusalKind::InvalidValue { self.settlement = PreviewSettlement::Missing; return Ok(self.complete()); }
                        return Err(error.into());
                    }
                }
                let (stage, _, _) = job.progress();
                return Ok(ArtifactCommandWorkStep::Progress { stage, preview: &[] });
            }
            Phase::Take => {
                let (demand, work) = self.take_demand()?;
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(Self::pending("photo-preview-handoff")); }
                let extra = size_of::<Option<ControlledRetirement<PreparedPhoto>>>() + size_of::<PreparedPhoto>();
                let job = self.job.as_mut().ok_or_else(|| ValueError::invariant("preview job is absent"))?;
                let prepared = &mut self.prepared;
                let grant = cx.retained_grant();
                let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                    if !effect.funds(demand, work)? { return Ok(None); }
                    if !effect.performed(1)? { return Err(ValueError::invariant("preview handoff lost original Work")); }
                    let nested = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
                    let Some((png, mut progress)) = job.take_result(&mut effect.nested(nested))? else { return Ok(None) };
                    *prepared = Some(ControlledRetirement::retain(PreparedPhoto { document_generation: input.operation.generation, source: String::new(), png }));
                    progress.copied_bytes += extra;
                    Ok(Some(progress))
                })? else { return Ok(Self::pending("photo-preview-handoff")) };
                cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                match result { Ok(Some(progress)) => cx.consume_retained(progress)?, Ok(None) => return Ok(Self::pending("photo-preview-handoff")), Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()); } }
                self.phase = Phase::Name;
            }
            Phase::Name => {
                let (demand, work) = self.name_demand(input.snapshot)?;
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(Self::pending("photo-preview-identity")); }
                let source = &input.snapshot.assets.get_index(self.asset.ok_or_else(|| ValueError::invariant("preview asset is absent"))?).ok_or_else(|| ValueError::invariant("preview asset rank changed"))?.1.child_id;
                let entry = self.prepared.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(|| ValueError::invariant("prepared preview custody is absent"))?;
                if !entry.source.is_empty() { return Err(ValueError::invariant("preview source already assigned").into()); }
                let grant = cx.retained_grant();
                let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect: &mut RetainedAllocationEffect<'_>| -> Result<Option<RetainedCloneProgress>, ValueError> {
                    if !effect.funds(demand, work)? { return Ok(None); }
                    if effect.actual().is_some() { return Err(ValueError::invariant("preview source allocation marker is occupied")); }
                    if !effect.performed(work)? { return Err(ValueError::invariant("preview source copy lost original Work")); }
                    *effect.actual() = Some(0);
                    entry.source.try_reserve_exact(source.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview source allocation failed"))?;
                    let capacity = entry.source.capacity(); *effect.actual() = Some(capacity);
                    entry.source.push_str(source);
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() };
                    if capacity > grant.maximum_capacity_bytes { return Err(ValueError::invariant("preview source allocation exceeded its grant").with_retained_progress(progress)); }
                    Ok(Some(progress))
                })? else { return Ok(Self::pending("photo-preview-identity")) };
                cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                match result { Ok(Some(progress)) => cx.consume_retained(progress)?, Ok(None) => return Ok(Self::pending("photo-preview-identity")), Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()); } }
                self.phase = Phase::ScopeBirth;
            }
            Phase::ScopeBirth => {
                let bytes = size_of::<Option<ControlledRetirement<UiDirtyScope>>>() + size_of::<UiDirtyScope>();
                if !cx.charge_retained_item(bytes, 0, 0)? { return Ok(Self::pending("photo-preview-refresh")); }
                self.scope = Some(ControlledRetirement::retain(UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }));
                self.phase = Phase::ScopeVec;
            }
            Phase::ScopeVec | Phase::ScopeName => {
                let vector = self.phase == Phase::ScopeVec;
                let demand = if vector { RetirementDemand { copy_bytes: 2 * size_of::<Vec<String>>() + size_of::<String>(), capacity_bytes: size_of::<String>(), depth: 1, ..Default::default() } } else { RetirementDemand { copy_bytes: size_of::<String>() + model::BODY_KEY.len(), capacity_bytes: model::BODY_KEY.len(), depth: 1, ..Default::default() } };
                let work = if vector { 1 } else { model::BODY_KEY.len() as u64 + 1 };
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(Self::pending("photo-preview-refresh")); }
                let scope = self.scope.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(|| ValueError::invariant("preview refresh custody is absent"))?;
                let UiDirtyScope::Partial { window_bodies, .. } = scope else { return Err(ValueError::invariant("preview refresh scope changed").into()) };
                let grant = cx.retained_grant();
                let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                    if !effect.funds(demand, work)? { return Ok(None); }
                    if effect.actual().is_some() { return Err(ValueError::invariant("preview refresh allocation marker is occupied")); }
                    if !effect.performed(work)? { return Err(ValueError::invariant("preview refresh lost original Work")); }
                    *effect.actual() = Some(0);
                    let capacity = if vector {
                        window_bodies.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview refresh list allocation failed"))?;
                        let capacity = window_bodies.capacity() * size_of::<String>();
                        window_bodies.push(String::new()); capacity
                    } else {
                        let body = window_bodies.first_mut().ok_or_else(|| ValueError::invariant("preview refresh body is absent"))?;
                        body.try_reserve_exact(model::BODY_KEY.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview refresh name allocation failed"))?;
                        let capacity = body.capacity(); body.push_str(model::BODY_KEY); capacity
                    };
                    *effect.actual() = Some(capacity);
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() };
                    if capacity > grant.maximum_capacity_bytes { return Err(ValueError::invariant("preview refresh allocation exceeded its grant").with_retained_progress(progress)); }
                    Ok(Some(progress))
                })? else { return Ok(Self::pending("photo-preview-refresh")) };
                cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                match result { Ok(Some(progress)) => cx.consume_retained(progress)?, Ok(None) => return Ok(Self::pending("photo-preview-refresh")), Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()); } }
                self.phase = if vector { Phase::ScopeName } else { Phase::Ready };
            }
            Phase::Ready => {
                let Some(owner) = owner else { return Ok(Self::pending("photo-preview-owner")) };
                let Some(ticket) = self.ticket else { return Err(ValueError::invariant("preview ticket is absent").into()) };
                let Some((claim, view)) = self.claim(input) else { self.settlement = PreviewSettlement::Cancelled; return Ok(self.complete()) };
                let Some((demand, work)) = ModelPreviewCache::insert_demand(&claim, view) else { self.settlement = PreviewSettlement::Cancelled; return Ok(self.complete()) };
                let extra = Self::metadata_demand().copy_bytes.saturating_add(size_of::<UiDirtyScope>());
                let Some(status) = owner.with_original_mut::<ModelPreviewCache, _>(|cache| {
                    if cx.retained_grant().maximum_items < 2 || cx.fuel_remaining() < work.saturating_add(1) || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: demand.copy_bytes.saturating_add(extra), ..demand }) { return Ok(None); }
                    if !self.scope.as_ref().is_some_and(ControlledRetirement::original_is_untouched) { return Err(ValueError::invariant("preview refresh custody is not transferable").into()); }
                    if !cx.charge_retained_item(extra, 0, 0)? { return Ok(None); }
                    let slot = self.prepared.as_mut().and_then(ControlledRetirement::original_slot_mut).ok_or_else(|| ValueError::invariant("prepared preview custody cannot transfer"))?;
                    let grant = cx.retained_grant();
                    let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| cache.insert(slot, &claim, ticket, view, claim.document, claim.source_id, effect))? else { return Ok(None) };
                    cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                    let result = result?;
                    if let PreviewInsert::Inserted(progress) = &result { cx.consume_retained(*progress)?; }
                    Ok(Some(result))
                })? else { return Ok(Self::pending("photo-preview-owner")) };
                match status {
                    None | Some(PreviewInsert::Denied) => return Ok(Self::pending("photo-preview-cache")),
                    Some(PreviewInsert::Full) => { self.phase = Phase::Evict; return Ok(Self::pending("photo-preview-cache")); },
                    Some(PreviewInsert::Stale) => { self.settlement = PreviewSettlement::Cancelled; return Ok(self.complete()); },
                    Some(PreviewInsert::AlreadyPresent) => { self.settlement = PreviewSettlement::Cancelled; return Ok(self.complete()); },
                    Some(PreviewInsert::Invalid) => { self.settlement = PreviewSettlement::Missing; return Ok(self.complete()); },
                    Some(PreviewInsert::Inserted(_)) => {
                        self.ticket = None;
                        let scope = self.scope.as_mut().and_then(ControlledRetirement::take_original).ok_or_else(|| ValueError::invariant("preview refresh scope could not transfer"))?;
                        self.phase = Phase::Complete;
                        return Ok(ArtifactCommandWorkStep::Complete(Emit { ui_scope: scope, ..Default::default() }));
                    }
                }
            }
            Phase::Evict => {
                let Some(owner) = owner else { return Ok(Self::pending("photo-preview-owner")) };
                let Some(ticket) = self.ticket else { return Err(ValueError::invariant("preview eviction lost its ticket").into()) };
                let Some(status) = owner.with_original_mut::<ModelPreviewCache, _>(|cache| {
                    if cache.is_closing() || !cache.is_ticket_current(ticket) { return Ok(Some(false)); }
                    if cache.eviction_pending() { return Ok(None); }
                    let Some((demand, work)) = cache.evict_unprotected_demand(ticket) else { return Ok(Some(false)) };
                    if cx.retained_grant().maximum_items < 2 || cx.fuel_remaining() < work.saturating_add(1) || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: demand.copy_bytes.saturating_add(size_of::<Phase>()), ..demand }) { return Ok(None); }
                    if !cx.charge_retained_item(size_of::<Phase>(), 0, 0)? { return Ok(None); }
                    let grant = cx.retained_grant();
                    let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| cache.begin_evict_unprotected(ticket, effect))? else { return Ok(None) };
                    cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                    let result = result?;
                    if let Some(progress) = result { cx.consume_retained(progress)?; return Ok(Some(true)); }
                    Ok((performed != 0).then_some(false))
                })? else { return Ok(Self::pending("photo-preview-owner")) };
                match status {
                    None => return Ok(Self::pending("photo-preview-eviction")),
                    Some(false) => { self.settlement = PreviewSettlement::Missing; return Ok(self.complete()); },
                    Some(true) => { self.phase = Phase::Ready; return Ok(Self::pending("photo-preview-eviction")); }
                }
            }
            Phase::Complete => unreachable!(),
        }
        Ok(Self::pending("photo-preview-lookup"))
    }
    fn begin_close(&mut self) { self.closing = true; }
    fn terminal_is_empty(&self) -> bool { self.job.is_none() && self.prepared.is_none() && self.scope.is_none() && self.ticket.is_none() }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_quote(0)?.map_or(0, |quote| quote.0.copy_bytes)) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_quote(body)?.map_or(0, |quote| quote.0.capacity_bytes)) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_quote(0)?.map_or(0, |quote| quote.0.release_bytes)) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_quote(0)?.map_or(0, |quote| quote.0.depth)) }
    fn close_step_with_instance_owner(&mut self, owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if let Some(ticket) = self.ticket {
            let Some(owner) = owner else { return Ok(InteractiveJobCloseStep::Blocked) };
            let (demand, work) = ModelPreviewCache::settle_ticket_demand();
            let Some(settled) = owner.with_original_mut::<ModelPreviewCache, _>(|cache| {
                if cache.is_closing() || !cache.is_ticket_current(ticket) { return Ok(Some((true, RetainedCloneProgress::default()))); }
                if cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand) { return Ok(None); }
                let grant = cx.retained_grant();
                let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| cache.settle_by_ticket(ticket, self.settlement, effect))? else { return Ok(None) };
                cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                let progress = result?.unwrap_or_default();
                cx.consume_retained(progress)?;
                Ok(Some((performed != 0, progress)))
            })? else { return Ok(InteractiveJobCloseStep::Blocked) };
            let Some((settled, progress)) = settled else { return Ok(InteractiveJobCloseStep::Blocked) };
            if settled {
                let bytes = size_of::<Option<u64>>();
                if !cx.charge_retirement_retained_item(bytes, 0, 0)? { return Ok(InteractiveJobCloseStep::Pending { progress }); }
                self.ticket = None;
                let header = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
                return Ok(InteractiveJobCloseStep::Pending { progress: progress.checked_add(header)? });
            }
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        self.close_step(cx)
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let body = cx.retained_grant().maximum_copy_bytes;
        if let Some(scope) = self.scope.as_mut() {
            if !scope.terminal_is_empty() {
                let demand = scope.next_demand(body)?;
                return semio_plugin::__job::close_original_source_effect_step(cx, demand, |effect| scope.step(body, effect));
            }
            let bytes = size_of::<Option<ControlledRetirement<UiDirtyScope>>>();
            if !cx.charge_retirement_retained_item(bytes, 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
            self.scope.take();
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } });
        }
        if let Some(prepared) = self.prepared.as_mut() {
            if !prepared.terminal_is_empty() {
                let demand = prepared.next_demand(body)?;
                return semio_plugin::__job::close_original_source_effect_step(cx, demand, |effect| prepared.step(body, effect));
            }
            let bytes = size_of::<Option<ControlledRetirement<PreparedPhoto>>>();
            if !cx.charge_retirement_retained_item(bytes, 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
            self.prepared.take();
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } });
        }
        let Some(job) = self.job.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() }) };
        if let Some((demand, _)) = job.close_demand(body)? {
            return semio_plugin::__job::close_original_source_effect_step(cx, demand, |effect| job.close_step(body, effect).expect("quoted preview child"));
        }
        let bytes = size_of::<Option<OriginalPreviewJob>>();
        if !cx.charge_retirement_retained_item(bytes, 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
        self.job.take();
        Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } })
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_ordinal_lookup_matches_neutral_vectors() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🖼️photo-search.json")).unwrap();
        let keys: Vec<&str> = fixture["keys"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        for row in fixture["cases"].as_array().unwrap() {
            let target = row["key"].as_str().unwrap();
            let (mut low, mut high, mut found, mut turns) = (0usize, keys.len(), None, 0usize);
            while low < high {
                let middle = low + (high - low) / 2;
                if search_step(&mut low, &mut high, middle, keys[middle].cmp(target)) { found = Some(middle); break; }
                turns += 1;
                assert!(turns <= keys.len());
            }
            assert_eq!(found, row["ordinal"].as_u64().map(|n| n as usize));
        }
    }

    #[test]
    fn decoder_budget_distinguishes_a_narrow_turn_from_exhausted_stock() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🖼️photo-search.json")).unwrap();
        for row in fixture["funding"].as_array().unwrap() {
            let bytes = |key: &str| row[key].as_u64().unwrap() as usize;
            let grant = |key: &str| RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: bytes(key), maximum_release_bytes: 0, maximum_depth: 1 };
            let demand = RetirementDemand { capacity_bytes: bytes("demand"), depth: 1, ..Default::default() };
            let outcome = if !can_supply_decode(demand, grant("source"), grant("operation")) { "missing" } else if demand.capacity_bytes > bytes("turn") { "yield" } else { "advance" };
            assert_eq!(outcome, row["expected"].as_str().unwrap(), "{}", row["id"]);
        }
    }
}

//! 📤️ Retained GLB download from one current certified preview solid.
use super::*;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedWorkPoll, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};
use semio_s_spatial_kernel_semio_session::NativeGlbExport;

const CHUNK: usize = ArtifactOutputChunks::CHUNK_BYTES;

#[derive(semio_framework_value::RetireOwned)]
struct Owners {
    handle: String,
    export: Option<NativeGlbExport>,
    chunks: Option<ArtifactOutputChunks>,
    pending: Option<Vec<u8>>,
}

#[derive(Clone, Copy)]
enum Phase { Select, Plan, Allocate, Write, Flush, Seal, Publish, Done }

pub(super) struct PreviewGlbWork {
    owner: ArtifactInstanceOperationOwnerHandle,
    owners: ControlledRetirement<Owners>,
    phase: Phase,
    received: bool,
    closing: bool,
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, message)
}

pub(super) fn select<'a>(phase: u8, active: &str, key: &str, handles: &'a [(String, String)]) -> Option<&'a str> {
    let first = handles.first()?.1.as_str();
    (phase == 3 && !active.is_empty() && active == key && handles.iter().all(|(_, handle)| handle == first)).then_some(first)
}

impl PreviewGlbWork {
    pub(super) fn new(owner: ArtifactInstanceOperationOwnerHandle) -> Self {
        Self { owner, owners: ControlledRetirement::retain(Owners { handle: String::new(), export: None, chunks: None, pending: None }), phase: Phase::Select, received: false, closing: false }
    }

    fn pending() -> ArtifactCommandWorkStep<ModuleApp> {
        ArtifactCommandWorkStep::Pending { stage: "glb-export", preview: br#"{"en":"Exporting GLB","de":"GLB wird exportiert"}"# }
    }

    fn current<'a>(owner: &'a ModuleGeometryOwner) -> Result<&'a str, Fault> {
        let preview = owner.preview.as_ref().ok_or_else(|| Fault::from("Run the preview before exporting GLB"))?;
        select(owner.preview_phase, &owner.active_preview_key, &preview.key, &preview.handles).filter(|handle| handle.len() == 64)
            .ok_or_else(|| Fault::from("GLB export requires one current preview solid"))
    }

    fn source_demand(&self, owners: &Owners, copy: usize) -> Result<RetirementDemand, ValueError> {
        self.owner.with_mut::<ModuleGeometryOwner, _>(|owner| {
            if Self::current(owner)? != owners.handle { return Err(Fault::from("GLB preview changed during export")); }
            owner.session.glb_export_demand(&owners.handle, owners.export.as_ref().ok_or_else(|| Fault::from("GLB export is missing"))?, copy).map_err(module_value_fault)
        }).map_err(|_| invalid("GLB export source is unavailable"))
    }

    fn next_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        let owners = self.owners.original().ok_or_else(|| invalid("GLB export owners are closing"))?;
        match self.phase {
            Phase::Select => Ok(RetirementDemand { copy_bytes: 64, capacity_bytes: 64, depth: 1, ..Default::default() }),
            Phase::Plan => self.owner.with_mut::<ModuleGeometryOwner, _>(|owner| {
                if Self::current(owner)? != owners.handle { return Err(Fault::from("GLB preview changed during export")); }
                owner.session.certified_solid_depth(&owners.handle).map_err(module_value_fault)
            }).map(|depth| RetirementDemand { copy_bytes: std::mem::size_of::<NativeGlbExport>(), depth: depth.max(1), ..Default::default() }).map_err(|_| invalid("GLB export source is unavailable")),
            Phase::Allocate => Ok(RetirementDemand { capacity_bytes: CHUNK, depth: 1, ..Default::default() }),
            Phase::Write => self.source_demand(owners, copy).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.saturating_add(1 + std::mem::size_of::<usize>()); demand }),
            Phase::Flush => if owners.pending.as_ref().is_some_and(Vec::is_empty) { Ok(RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() }) } else { Ok(owners.chunks.as_ref().ok_or_else(|| invalid("GLB output sink is missing"))?.next_original_push_demands().unwrap_or_else(ArtifactOutputChunks::original_push_demands)) },
            Phase::Seal => { let source = self.source_demand(owners, copy)?; let mut demand = ArtifactOutputChunks::original_seal_demands(); demand.depth = demand.depth.max(source.depth); Ok(demand) },
            Phase::Publish => { let source = self.source_demand(owners, copy)?; Ok(RetirementDemand { copy_bytes: 256, capacity_bytes: 64, depth: source.depth.max(1), ..Default::default() }) },
            Phase::Done => Ok(Default::default()),
        }
    }
}

impl ArtifactCommandWork<ModuleApp> for PreviewGlbWork {
    fn tool_id(&self) -> &'static str { ACTION_EXPORT_PREVIEW_GLB }
    fn extent(&self, _: &Command, _: &ModuleRenderPayload, _: &InteractionState, _: Option<&ArtifactOwnedToolJobContext<ModuleApp>>) -> Option<usize> { Some(1) }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }

    fn receive_original_output_chunks(&mut self, chunks: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.received {
            if chunks.is_some() { return Err(invalid("GLB output sink was replaced").into()); }
            return Ok(true);
        }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<ArtifactOutputChunks>>(), depth: 1, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) { return Ok(false); }
        self.owners.original_mut().ok_or_else(|| invalid("GLB export owners are closing"))?.chunks = Some(chunks.take().ok_or_else(|| invalid("GLB output sink is missing"))?);
        self.received = true;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(true)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, ModuleApp>, copy: usize) -> Result<RetirementDemand, ValueError> { self.next_demand(copy) }

    fn step(&mut self, _: &ArtifactCommandInputs<'_, ModuleApp>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<ModuleApp>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() || cx.should_yield() { return Ok(Self::pending()); }
        let demand = self.next_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) { return Ok(Self::pending()); }
        if matches!(self.phase, Phase::Seal | Phase::Publish) {
            self.source_demand(self.owners.original().ok_or_else(|| invalid("GLB export owners are closing"))?, cx.retained_grant().maximum_copy_bytes)?;
        }
        let owners = self.owners.original_mut().ok_or_else(|| invalid("GLB export owners are closing"))?;
        match self.phase {
            Phase::Select => {
                let handle = self.owner.with_mut::<ModuleGeometryOwner, _>(|owner| {
                    let source = Self::current(owner)?; let mut handle = String::new();
                    handle.try_reserve_exact(source.len()).map_err(|_| Fault::from("GLB source allocation failed"))?;
                    handle.push_str(source); Ok(handle)
                }).map_err(OriginalTurnFailure::from)?;
                let capacity = handle.capacity(); owners.handle = handle; self.phase = Phase::Plan;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 64, retained_capacity_bytes: capacity, ..Default::default() })?; cx.consume_fuel(1);
            }
            Phase::Plan => {
                let export = self.owner.with_mut::<ModuleGeometryOwner, _>(|owner| {
                    if Self::current(owner)? != owners.handle { return Err(Fault::from("GLB preview changed during export")); }
                    owner.session.plan_glb_export(&owners.handle, SOLID_EXPORT_DEFLECTION).map_err(module_value_fault)
                }).map_err(OriginalTurnFailure::from)?;
                owners.export = Some(export); self.phase = Phase::Allocate;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
            }
            Phase::Allocate => {
                let mut pending = Vec::new(); pending.try_reserve_exact(CHUNK).map_err(|_| invalid("GLB output allocation failed"))?;
                let capacity = pending.capacity(); owners.pending = Some(pending); self.phase = Phase::Write;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() })?; cx.consume_fuel(1);
            }
            Phase::Write => {
                let mut byte = [0]; let grant = cx.retained_grant();
                let result = cx.with_original_effect(grant, |_, effect| self.owner.with_mut::<ModuleGeometryOwner, _>(|owner| {
                    if Self::current(owner)? != owners.handle { return Err(Fault::from("GLB preview changed during export")); }
                    Ok(owner.session.step_glb_export(&owners.handle, owners.export.as_mut().ok_or_else(|| Fault::from("GLB export is missing"))?, &mut byte, effect))
                }))?;
                if let Some((result, work)) = result {
                    cx.consume_work(work); let (written, mut progress) = result.map_err(OriginalTurnFailure::from)?.map_err(OriginalTurnFailure::from)?;
                    if written { owners.pending.as_mut().ok_or_else(|| invalid("GLB output chunk is missing"))?.push(byte[0]); progress.copied_bytes += 1 + std::mem::size_of::<usize>(); }
                    if owners.pending.as_ref().is_some_and(|chunk| chunk.len() == CHUNK) || owners.export.as_ref().is_some_and(NativeGlbExport::ready) { self.phase = Phase::Flush; }
                    cx.consume_retained(progress)?;
                }
            }
            Phase::Flush => {
                let finished = owners.export.as_ref().is_some_and(NativeGlbExport::ready);
                if owners.pending.as_ref().is_some_and(Vec::is_empty) {
                    self.phase = if finished { Phase::Seal } else { Phase::Write };
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?; cx.consume_fuel(1);
                }
                else if owners.chunks.as_ref().ok_or_else(|| invalid("GLB output sink is missing"))?.push_original(&mut owners.pending, None, cx)? { self.phase = if finished { Phase::Seal } else { Phase::Allocate }; }
            }
            Phase::Seal => { if owners.chunks.as_ref().ok_or_else(|| invalid("GLB output sink is missing"))?.seal_original(cx)? { self.phase = Phase::Publish; } }
            Phase::Publish => {
                let (download, capacity) = self.owner.with_mut::<ModuleGeometryOwner, _>(|owner| {
                    if Self::current(owner)? != owners.handle { return Err(Fault::from("GLB preview changed during export")); }
                    owner.session.glb_export_demand(&owners.handle, owners.export.as_ref().ok_or_else(|| Fault::from("GLB export is missing"))?, cx.retained_grant().maximum_copy_bytes).map_err(module_value_fault)?;
                    let filename = "preview.glb".to_owned(); let mime = "model/gltf-binary".to_owned(); let encoding = "identity".to_owned();
                    let capacity = filename.capacity() + mime.capacity() + encoding.capacity();
                    let download = ArtifactDownloadOutput::new(filename, mime, Some(encoding), owners.chunks.take().ok_or_else(|| Fault::from("GLB output sink is missing"))?)?;
                    Ok((download, capacity))
                }).map_err(OriginalTurnFailure::from)?;
                self.phase = Phase::Done;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })?; cx.consume_fuel(1);
                return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() });
            }
            Phase::Done => return Err(invalid("GLB export is already complete").into()),
        }
        let stage = owners.export.as_ref().map_or("glb-export", NativeGlbExport::phase);
        Ok(ArtifactCommandWorkStep::Progress { stage, preview: br#"{"en":"Exporting GLB","de":"GLB wird exportiert"}"# })
    }

    fn begin_close(&mut self) { self.closing = true; }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { self.owners.next_copy_byte_demand() }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> { self.owners.next_capacity_byte_demand(copy) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { self.owners.next_release_byte_demand() }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { self.owners.next_depth_demand() }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.owners.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let grant = cx.retained_grant();
        let Some((poll, work)) = cx.with_original_effect(grant, |_, effect| self.owners.step(grant.maximum_copy_bytes, effect))? else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }) };
        cx.consume_work(work);
        let progress = match poll { RetainedWorkPoll::Pending { .. } => Default::default(), RetainedWorkPoll::Complete(turn) => turn.result.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error)?.progress() };
        cx.consume_retained(progress)?;
        Ok(if self.owners.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
    }
    fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️glb-preview/🦀️.rs"]
mod tests;

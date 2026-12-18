//! 📥️ Retains the exact committed 3D evaluation channels for incremental export.
use super::*;
use semio_os_flow::{FlowEvalSession, neural::EvalChannels};
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose, retirement::arc_custody::original::SharedOriginalStorage};

type Channels = SharedOriginalStorage<EvalChannels>;

pub(super) enum EvaluationTurn<T> { Pending, Ready(T), Failed }

#[derive(Default)]
pub(super) struct StlEvaluationLease { channels: Option<Channels>, close: RetainedCloneClose }

impl StlEvaluationLease {
    /// 📌️ Captures a paid alias of the exact settled typed baseline.
    pub(super) fn acquire(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<EvaluationTurn<()>, OriginalTurnFailure> {
        with_document_evaluation(input, owner, cx, |session, cx| {
            let demand = session.eval_channels_lease_demand()?;
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < session.eval_channels_lease_work_demand()? { return Ok(()); }
            let grant = cx.retained_grant();
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| session.retain_eval_channels_original(&mut self.channels, effect))? else { return Ok(()); };
            cx.consume_work(work);
            let step = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
            cx.consume_retained(step.progress())?;
            if work != turn.work { return Err(ValueError::invariant("STL evaluation alias Work did not match its original receipt").into()); }
            Ok(())
        })
    }

    /// 🎯️ Advances typed graph selection only against the retained current baseline.
    pub(super) fn select(&mut self, selector: &mut preview_eval::DirectExportSelector, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<EvaluationTurn<preview_eval::DirectExportSelection>, OriginalTurnFailure> {
        if self.channels.is_none() {
            return Ok(match self.acquire(input, owner, cx)? { EvaluationTurn::Failed => EvaluationTurn::Failed, _ => EvaluationTurn::Pending });
        }
        let widget = match input.command { Generation3dCommand::ExportDocument(payload) => payload.widget_id.as_deref(), _ => return Err(ValueError::invariant("STL selection requires export command").into()) };
        self.with_channels(input, owner, cx, |channels, _, cx| selector.step(&input.snapshot.host_snapshot, channels, widget, cx))
    }

    /// 🔎️ Projects held channels only while the same session and committed proof still own them.
    pub(super) fn with_channels<T>(&self, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>, capture: impl FnOnce(&EvalChannels, &mut FlowEvalSession, &mut StepContext<'_>) -> Result<T, OriginalTurnFailure>) -> Result<EvaluationTurn<T>, OriginalTurnFailure> {
        let channels = self.channels.as_ref().ok_or_else(|| ValueError::invariant("STL selection requires retained evaluation channels"))?;
        with_document_evaluation(input, owner, cx, |session, cx| {
            if !session.owns_eval_channels(channels) { return Err(ValueError::invariant("STL selection lost its captured evaluation baseline").into()); }
            capture(channels.get(), session, cx)
        })
    }

    pub(super) fn is_acquired(&self) -> bool { self.channels.is_some() }
    pub(super) fn terminal_is_empty(&self) -> bool { self.channels.is_none() && self.close.is_empty() }
    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.close.next_owner_demands::<Channels>(self.channels.is_some(), &None, body) }
    /// ♻️ Returns the captured alias, including its final owner when necessary.
    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            let turn = self.close.begin_granted(&mut self.channels, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked,
            _ if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }
}

/// 🧭️ Finds the selected handle in the original session cache one compared byte per turn.
#[derive(Default)]
pub(super) struct StlMeshSlot { binding: Option<(u64, u64)>, slot: usize, byte: usize, selected: Option<usize>, finished: bool }

impl StlMeshSlot {
    pub(super) fn selected(&self) -> bool { self.selected.is_some() }
    pub(super) fn finished(&self) -> bool { self.finished }
    pub(super) fn step(&mut self, lease: &StlEvaluationLease, selector: &preview_eval::DirectExportSelector, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<EvaluationTurn<()>, OriginalTurnFailure> {
        let widget = match input.command { Generation3dCommand::ExportDocument(payload) => payload.widget_id.as_deref(), _ => return Err(ValueError::invariant("STL slot requires export command").into()) };
        lease.with_channels(input, owner, cx, |channels, session, cx| {
            let handle = selector.handle(&input.snapshot.host_snapshot, channels, widget)?.ok_or_else(|| ValueError::invariant("STL selected handle disappeared"))?;
            let source = (session.preview_mesh_cache_identity(), session.preview_mesh_epoch());
            if self.binding.is_some_and(|held| held != source) { return Err(ValueError::invariant("STL preview mesh epoch changed").into()); }
            if self.finished { return Ok(()); }
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Self>() + 1, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) || cx.should_yield() { return Ok(()); }
            cx.consume_fuel(1);
            self.binding = Some(source);
            if self.slot >= session.preview_mesh_slot_count() { self.finished = true; }
            else if let Some((candidate, _)) = session.preview_mesh_at_slot(self.slot, source.1)? {
                let end = handle.len().min(candidate.len());
                if self.byte == end {
                    if handle.len() == candidate.len() { self.selected = Some(self.slot); self.finished = true; }
                    else { self.slot += 1; self.byte = 0; }
                } else if handle.as_bytes()[self.byte] == candidate.as_bytes()[self.byte] { self.byte += 1; }
                else { self.slot += 1; self.byte = 0; }
            } else { self.slot += 1; self.byte = 0; }
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            Ok(())
        })
    }

    /// 📖️ Borrows only the chosen original mesh under the same retained cache epoch.
    pub(super) fn with_mesh<T>(&self, lease: &StlEvaluationLease, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>, capture: impl FnOnce(&semio_plugin::MeshData, semio_s_artifact_procedural_3d_mesh_bridge::stl_cursor::MeshSource, &mut StepContext<'_>) -> Result<T, OriginalTurnFailure>) -> Result<EvaluationTurn<T>, OriginalTurnFailure> {
        let (cache, epoch) = self.binding.ok_or_else(|| ValueError::invariant("STL preview cache was not bound"))?;
        let slot = self.selected.ok_or_else(|| ValueError::invariant("STL preview slot was not selected"))?;
        lease.with_channels(input, owner, cx, |_, session, cx| {
            if session.preview_mesh_cache_identity() != cache || session.preview_mesh_epoch() != epoch { return Err(ValueError::invariant("STL preview mesh epoch changed").into()); }
            let (_, mesh) = session.preview_mesh_at_slot(slot, epoch)?.ok_or_else(|| ValueError::invariant("STL original preview mesh disappeared"))?;
            capture(mesh, semio_s_artifact_procedural_3d_mesh_bridge::stl_cursor::MeshSource { cache, epoch }, cx)
        })
    }
}

/// 🔐️ Revalidates the committed original snapshot and the session proof under one owner lock.
pub(super) fn with_document_evaluation<T>(input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>, capture: impl FnOnce(&mut FlowEvalSession, &mut StepContext<'_>) -> Result<T, OriginalTurnFailure>) -> Result<EvaluationTurn<T>, OriginalTurnFailure> {
    cx.original_source_parent()?;
    if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(RetirementDemand { depth: 1, ..Default::default() }) { return Ok(EvaluationTurn::Pending); }
    let operation = input.operation;
    let current = input.snapshot_read.source.is_some_and(|source| source.matches(cx))
        && input.snapshot_read.original.and_then(|read| read.try_borrow().ok()).is_some_and(|read| read.as_ref().is_some_and(|read| std::ptr::eq(read.get(), input.snapshot) && read.commit_authority_matches(operation.generation, operation.canonical_base_revision)))
        && input.context.is_some_and(|context| context.canonical_base_revision == operation.canonical_base_revision);
    if !current { return Err(ValueError::invariant("STL original snapshot authority changed").into()); }
    cx.consume_work(1);
    match owner.with_mut::<Generation3dInstanceOperationOwner, _>(|owner| {
        if owner.closing { return Err(ValueError::literal(ValueRefusalKind::Canceled, "STL evaluation source is closing").into()); }
        if owner.export_proof.failed(operation.generation, operation.canonical_base_revision) { return Ok(EvaluationTurn::Failed); }
        if !owner.export_proof.authorizes(operation.generation, operation.canonical_base_revision) { return Ok(EvaluationTurn::Pending); }
        let session = owner.eval_session.as_mut().ok_or_else(|| ValueError::invariant("STL evaluation session disappeared"))?;
        capture(session, cx).map(EvaluationTurn::Ready)
    }) {
        Ok(result) => result,
        Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(EvaluationTurn::Pending),
        Err(fault) => Err(fault.into()),
    }
}

//! 📤️ The exact mounted projection worker and its bounded original output.
use crate::EnvelopeJobs;
use semio_framework_job::{OperationId, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin_composition_publication::MountedTypedCommandFullOperationStage;
use semio_plugin_decl_app::{ArtifactApp, tool_contract::{ProjectionCaptureMailbox, PROJECTION_CAPTURE_TOOL_ID}};
use semio_plugin_instance_jobs::jobs_components::ToolOperations;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure;
use semio_plugin_reactor_app::{ProjectionCapturePageProgress, ProjectionCaptureState, ProjectionCaptureStatus};
use semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation;
use std::mem::size_of;
use store::{ArtifactStore, MemberFactory, ReferenceSpaceMember};

fn matches_worker<A: ArtifactApp>(worker: &MountedTypedCommandFullOperation<A>, mount: OperationId, cx: &StepContext<'_>) -> bool {
    worker.operation.operation == mount && worker.verb == PROJECTION_CAPTURE_TOOL_ID && worker.source_identity.matches(cx)
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> EnvelopeJobs<A, M> {
    fn projection_output_identity(&self, cx: &StepContext<'_>) -> Result<(u64, [u8; 16], [u8; 32]), ValueError> {
        self.projection_capture_identity(cx)
            .ok_or_else(|| ValueError::invariant("projection output changed its original Source"))
    }

    fn require_projection_output_current(&self, store: &ArtifactStore<A::Snapshot, A::Mutation>, cx: &StepContext<'_>) -> Result<(OperationId, u64, [u8; 32]), ValueError> {
        let (operation, session, receipt) = self.projection_output_identity(cx)?;
        let mount = self.projection.mount.ok_or_else(|| ValueError::invariant("projection has no mounted worker"))?;
        if !store.mounted_projection_receipt_is_current(&self.projection.registry, mount.0, &session, &receipt) {
            return Err(ValueError::invariant("projection output changed its mounted Store receipt"));
        }
        Ok((mount, operation, receipt))
    }

    /// 🧷️ The exact mounted projection worker this Source owns, for the turn's one publication unit to select first.
    pub fn projection_capture_worker(&self, cx: &StepContext<'_>) -> Option<OperationId> {
        if !self.owns_projection_capture_source(cx) { return None; }
        self.projection.mount
    }

    /// ⏭️ Transfers the original projection payload or returns its exact worker for another turn.
    pub fn advance_projection_capture_output(&mut self, tools: &mut ToolOperations<A>, store: &ArtifactStore<A::Snapshot, A::Mutation>, cx: &mut StepContext<'_>) -> Result<Option<OperationId>, PluginLifecycleFailure> {
        let (mount, operation, receipt) = self.require_projection_output_current(store, cx)?;
        let worker = tools.tool_operations.get_mut(mount.0).filter(|worker| matches_worker(worker, mount, cx))
            .ok_or_else(|| ValueError::invariant("projection lost its exact mounted worker"))?;
        if self.projection.mailbox.is_none() {
            if self.projection.payload.is_none() && worker.projection_payload_ready(cx) {
                worker.take_projection_payload(&mut self.projection.payload, cx)?;
                return Ok(None);
            }
            if self.projection.payload.is_some() {
                if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 { return Ok(None); }
                let Some((mailbox, progress)) = ProjectionCaptureMailbox::admit(operation, receipt, &mut self.projection.payload, cx.retained_grant())? else { return Ok(None); };
                self.projection.mailbox = Some(mailbox);
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                return Ok(None);
            }
        }
        Ok(Some(mount))
    }

    /// 🧾️ Returns the issued preparation or retirement receipt for this worker alone.
    pub fn take_projection_capture_receipt(&mut self, tools: &mut ToolOperations<A>, reserved: Option<OperationId>, cx: &StepContext<'_>) -> Option<(OperationId, RetainedCloneGrant, RetainedCloneProgress, bool)> {
        let (operation, _, _) = self.projection_output_identity(cx).ok()?;
        let mount = self.projection_capture_mount_id(operation, cx).or(reserved)?;
        if tools.detached_retirement_receipt.as_ref().is_some_and(|(id, _, _)| *id == mount) {
            return tools.detached_retirement_receipt.take().map(|(id, grant, progress)| (id, grant, progress, true));
        }
        let worker = tools.tool_operations.get_mut(mount.0).filter(|worker| {
            matches_worker(worker, mount, cx) || (worker.operation.operation == mount && worker.source_identity.matches(cx)
                && worker.stage == MountedTypedCommandFullOperationStage::Retiring && worker.verb.is_empty())
        })?;
        if let Some((grant, progress)) = worker.original_retirement_receipt.take() {
            return Some((mount, grant, progress, true));
        }
        worker.publication_ownership_progress.take().map(|(grant, progress)| (mount, grant, progress, false))
    }

    /// 📊️ Copies the selected capture's status and its exact terminal receipt into the caller's slot.
    pub fn poll_projection_capture(&self, tools: &ToolOperations<A>, store: &ArtifactStore<A::Snapshot, A::Mutation>, operation: u64, output: &mut Option<ProjectionCaptureStatus>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let (expected, _, _) = self.projection_output_identity(cx)?;
        if operation != expected || output.is_some() { return Err(ValueError::invariant("projection status changed its request or receiver").into()); }
        let (state, completed, total, bytes) = if let Some(mailbox) = self.projection.mailbox.as_ref() {
            let (_, _, receipt) = self.require_projection_output_current(store, cx)?;
            let (id, issued, length) = mailbox.identity().ok_or_else(|| ValueError::invariant("projection mailbox lost its original payload"))?;
            if id != operation || issued != &receipt { return Err(ValueError::invariant("projection mailbox changed its receipt").into()); }
            (ProjectionCaptureState::Ready, length as u64, length as u64, issued.as_slice())
        } else if let Some(mount) = self.projection.mount {
            let worker = tools.tool_operations.get(mount.0).filter(|worker| matches_worker(worker, mount, cx))
                .ok_or_else(|| ValueError::invariant("projection lost its status worker"))?;
            if let Some(fault) = worker.terminal_fault.as_ref() {
                let detail = fault.bytes.get(..fault.len).ok_or_else(|| ValueError::invariant("projection fault exceeds its bounded output"))?;
                (ProjectionCaptureState::Fault, 0, 0, detail)
            } else if worker.user_cancel_requested {
                (ProjectionCaptureState::Cancelled, 0, 0, &[][..])
            } else {
                (ProjectionCaptureState::Running, worker.progress.unwrap_or(0), 0, &[][..])
            }
        } else {
            (ProjectionCaptureState::Pending, 0, 0, &[][..])
        };
        let grant = cx.retained_grant();
        let progress = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: size_of::<Option<ProjectionCaptureStatus>>() + bytes.len(),
            retained_capacity_bytes: bytes.len(),
            ..Default::default()
        };
        if cx.should_yield() || cx.fuel_remaining() == 0 || grant.maximum_depth == 0 || !progress.fits(grant) { return Ok(false); }
        let Some((transfer, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<Vec<u8>>, ValueError> {
            if !effect.performed(1)? { return Ok(None); }
            let mut retained = Vec::new();
            retained.try_reserve_exact(bytes.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "projection status allocation refused"))?;
            retained.extend_from_slice(bytes);
            Ok(Some(retained))
        })? else { return Ok(false); };
        cx.consume_fuel(work as u64);
        let Some(retained) = transfer.map_err(|error| OriginalTurnFailure::debit_original(error, cx))? else { return Ok(false); };
        let (receipt, fault) = if state == ProjectionCaptureState::Fault { (Vec::new(), retained) } else { (retained, Vec::new()) };
        cx.consume_retained(progress)?;
        *output = Some(ProjectionCaptureStatus { operation, state, completed, total, receipt, fault });
        Ok(true)
    }

    /// 📄️ Advances one original byte span in the caller's exact page receiver.
    pub fn read_projection_capture_page(&mut self, store: &ArtifactStore<A::Snapshot, A::Mutation>, operation: u64, offset: u64, maximum_bytes: u32, output: &mut Vec<u8>, cx: &mut StepContext<'_>) -> Result<ProjectionCapturePageProgress, OriginalTurnFailure> {
        let (_, expected, receipt) = self.require_projection_output_current(store, cx)?;
        if operation != expected { return Err(ValueError::invariant("projection page changed its operation").into()); }
        let mailbox = self.projection.mailbox.as_mut().filter(|mailbox| mailbox.identity().is_some_and(|(id, issued, _)| id == operation && issued == &receipt))
            .ok_or_else(|| ValueError::invariant("projection page has no matching retained payload"))?;
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 { return Ok(ProjectionCapturePageProgress::default()); }
        let Some((page, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| mailbox.read_page(operation, offset, maximum_bytes, output, effect))?
            else { return Ok(ProjectionCapturePageProgress::default()); };
        cx.consume_fuel(work as u64);
        let (step, progress) = page.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
        cx.consume_retained(progress)?;
        Ok(ProjectionCapturePageProgress { complete: step.complete, terminal: step.terminal })
    }
}

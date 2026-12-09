//! 🗂️ Mounted state and preparation: the mounted state, the child end and failure helpers, the close constants and the state construction, progress, domain preparation and visual drive. See [`super`].

use super::*;

/// 📈️ Writes one field under an original grant and retains its ID across solver previews.
pub(super) fn publish_visual_field(
    fields: &mut semio_s_fem_analyses_model::AssemblyOrder<NodeLiveField>,
    index: usize,
    id: &str,
    mut field: NodeLiveField,
    cx: &mut StepContext<'_>,
) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let append = index == fields.len();
    let invalid = |detail| ValueError::literal(ValueRefusalKind::InvariantViolated, detail);
    if append && fields.capacity() == fields.len() {
        let target = fields.whole_page_capacity(index + 1);
        semio_s_fem_sparse::reserve_funded_page(fields, target, cx)
            .map_err(|_| invalid("fem2d.visual-field-capacity"))?;
        return Ok(false);
    }
    let depth = if append { fields.next_push_depth_demand() } else { fields.next_get_depth_demand(index) }
        .map_err(|_| invalid("fem2d.visual-field-address"))?;
    let bytes = if append { id.len() } else { 0 };
    let demand = RetirementDemand { copy_bytes: 2 * size_of::<NodeLiveField>() + bytes, capacity_bytes: bytes, depth: depth.max(1), ..Default::default() };
    if !semio_s_fem_payload_turns::numerical_grant_covers(grant, demand) {
        return Ok(false);
    }
    let Some((result, work)) = cx.with_original_effect(grant, |_, effect| -> Result<RetainedCloneProgress, ValueError> {
        if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if append {
            if bytes != 0 { *effect.actual() = Some(0); }
            field.node_id.try_reserve_exact(bytes).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "fem2d.visual-field-id-allocation"))?;
            field.node_id.push_str(id);
            progress.retained_capacity_bytes = field.node_id.capacity();
            if progress.retained_capacity_bytes != 0 { *effect.actual() = Some(progress.retained_capacity_bytes); }
            fields.push_reserved(field).map_err(|_| invalid("fem2d.visual-field-page"))?;
        } else {
            let target = fields.get_mut(index).ok_or_else(|| invalid("fem2d.visual-field-missing"))?;
            if target.node_id != id { return Err(invalid("fem2d.visual-field-id-changed")); }
            std::mem::swap(&mut field.node_id, &mut target.node_id);
            *target = field;
        }
        Ok(progress)
    })? else {
        return Ok(false);
    };
    let step = semio_framework_job::receive_original_retained_work(cx, semio_framework_value::RetainedWorkOutcome {
        result: result.map(semio_framework_value::RetainedCloneStep::Progress),
        work,
    })?;
    Ok(step.progress().copied_items == 1)
}

//#region 🧰️FixedArena
pub(super) struct MountedState {
    pub(super) identity: MountedIdentity,
    pub(super) source: Option<ResolvedResultSource>,
    pub(super) family: semio_s_fem_app_surface::ResultMode,
    pub(super) mode_index: usize,
    pub(super) eigen: Option<MountedEigen>,
    pub(super) eigenvalue: Option<f64>,
    pub(super) mode_shape_peak: f64,
    pub(super) eigen_outcome: semio_s_fem_analyses::EigenOutcome,
    pub(super) snapshot: Option<store::os_store::snapshot_read::SnapshotRead<Fem2dSnapshot>>,
    pub(super) snapshot_return: Option<store::os_store::snapshot_read::SnapshotReadReturn>,
    pub(super) cancel: semio_framework_job::CancelToken,
    pub(super) supersede_epoch: u64,
    pub(super) stage: MountedStage,
    pub(super) admitted_items: usize,
    pub(super) graph_plans: Vec<FemStagePlan>,
    pub(super) graph: Option<FemJobGraph>,
    pub(super) domain: Option<PlanarDomain>,
    pub(super) region_cursor: usize,
    pub(super) domain_outer_cursor: usize,
    pub(super) domain_hole_cursor: usize,
    pub(super) domain_hole_point_cursor: usize,
    pub(super) domain_close_lane: u8,
    pub(super) mesh: Option<MeshJob>,
    pub(super) model_build: Option<MountedModelBuild>,
    pub(super) assembly_build: Option<AssemblyJobConstruction>,
    pub(super) assembly: Option<AssemblyJob<'static>>,
    pub(super) csr_build: Option<AssemblyCsrBuild>,
    pub(super) load_build: Option<MountedLoadBuild>,
    pub(super) pcg_build: Option<PcgJobConstruction>,
    pub(super) rejected_pcg_matrix: Option<Csr>,
    pub(super) pcg: Option<PcgJob>,
    pub(super) visual: Fem2dLiveVisual,
    pub(super) visual_region_owner: Option<(String, RegionVisualQuality)>,
    pub(super) visual_job_candidate: Option<Fem2dVisualJob>,
    pub(super) visual_rejected: Option<Fem2dVisualJob>,
    pub(super) visual_current: Option<Fem2dMountedVisualLease>,
    pub(super) visual_displaced: Option<Fem2dMountedVisualLease>,
    pub(super) visual_dirty: bool,
    pub(super) visual_field_cursor: usize,
    pub(super) reaction_entry: usize,
    pub(super) visual_pcg_complete: bool,
    pub(super) preview_sequence: u64,
    pub(super) close_cursor: u8,
    pub(super) fault: Option<Vec<u8>>,
}

/// 📋️ Copies a lent payload's pages when it fits the bound; the child job keeps owning the payload.
fn lent_bytes(payload: &RetainedJobPayload, maximum_bytes: usize) -> Option<Vec<u8>> {
    (payload.len() <= maximum_bytes).then(|| (0..payload.page_count()).map(|page| payload.page(page)).collect::<Option<Vec<&[u8]>>>().map(|pages| pages.concat())).flatten()
}

fn retained_payload_byte(payload: &RetainedJobPayload, index: usize) -> Option<u8> {
    let mut offset = index;
    for page in 0..payload.page_count() {
        let bytes = payload.page(page)?;
        if offset < bytes.len() {
            return bytes.get(offset).copied();
        }
        offset -= bytes.len();
    }
    None
}

/// 🧭️ How one child job step ended, copied out before the lent outcome borrow is released.
pub(super) enum ChildEnd {
    Yield,
    Preview { bytes: Option<Vec<u8>>, quality: Option<u8> },
    Checkpoint(Option<Vec<u8>>),
    Complete(Option<Vec<u8>>),
    Fault(Option<Vec<u8>>),
    Cancelled,
}

pub(super) fn child_end(result: Result<Option<JobOutcomeBorrow<'_>>, semio_framework_job::OriginalTurnFailure>) -> Result<ChildEnd, semio_framework_job::OriginalTurnFailure> {
    Ok(match result? {
        None | Some(JobOutcomeBorrow::Yield { .. }) => ChildEnd::Yield,
        Some(JobOutcomeBorrow::PreviewReady { payload, .. }) => ChildEnd::Preview { bytes: lent_bytes(payload, SESSION_MAXIMUM_OUTPUT_BYTES), quality: retained_payload_byte(payload, 8) },
        Some(JobOutcomeBorrow::CheckpointReady { state, .. }) => ChildEnd::Checkpoint(lent_bytes(state, SESSION_MAXIMUM_OUTPUT_BYTES)),
        Some(JobOutcomeBorrow::Complete { output, .. }) => ChildEnd::Complete(output.and_then(|payload| lent_bytes(payload, SESSION_MAXIMUM_OUTPUT_BYTES))),
        Some(JobOutcomeBorrow::Fault { detail, .. }) => ChildEnd::Fault(lent_bytes(detail, SESSION_MAXIMUM_FAULT_BYTES)),
        Some(JobOutcomeBorrow::Cancelled { .. }) => ChildEnd::Cancelled,
    })
}

/// 🎟️ One close unit's receipt: `items` released owners and `bytes` of released backing.
pub(super) fn session_child_failure(step: InteractiveJobCloseStep) -> Option<PluginLifecycleStep> {
    match step {
        InteractiveJobCloseStep::Blocked => Some(PluginLifecycleStep::Blocked { reason: "mounted FEM child close is blocked" }),
        InteractiveJobCloseStep::Pending { .. } | InteractiveJobCloseStep::Complete { .. } => None,
    }
}

pub(super) fn session_pending(items: usize, bytes: usize) -> PluginLifecycleStep {
    PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: items, released_bytes: bytes, ..Default::default() })
}

const fn largest(sizes: &[usize]) -> usize {
    let mut index = 0;
    let mut largest = 0;
    while index < sizes.len() {
        if sizes[index] > largest {
            largest = sizes[index];
        }
        index += 1;
    }
    largest
}

/// 📏️ The largest logical element one close unit retires; every quote of the next close turn is bounded by it.
pub(super) const SESSION_CLOSE_COPY_BYTES: usize = 4096;

/// 🪜️ The deepest retained frontier one close unit reaches: session owner, job, writer and payload.
pub(super) const SESSION_CLOSE_DEPTH: usize = 3;

/// 📏️ The largest single owner release one close unit performs; every quote of the next close turn is bounded by it.
pub(super) const SESSION_CLOSE_RELEASE_BYTES: usize = largest(&[
    SESSION_OWNER_PAGE_BYTES,
    INPUT_BYTES,
    size_of::<FemJobGraph>(),
    size_of::<MeshJob>(),
    size_of::<MountedModelBuild>(),
    size_of::<AssemblyJobConstruction>(),
    size_of::<AssemblyJob<'static>>(),
    size_of::<AssemblyCsrBuild>(),
    size_of::<PcgJobConstruction>(),
    size_of::<PcgJob>(),
    size_of::<MountedLoadBuild>(),
    size_of::<store::os_store::snapshot_read::SnapshotRead<Fem2dSnapshot>>(),
    size_of::<store::os_store::snapshot_read::SnapshotReadReturn>(),
    size_of::<PendingSnapshotAdmission>(),
    size_of::<PendingSnapshotFault>(),
]);

/// 🏁️ Distinguishes a completed nonconvergent solve from an in-progress preview.
pub(super) fn final_visual_state(converged: bool) -> FemVisualState {
    if converged { FemVisualState::ValidatedFinal } else { FemVisualState::FaultedCancelled }
}

/// 🏷️ A run that ended by cancellation (superseded by a newer revision or a document replacement) is not a fault: only its detail's `-cancelled` suffix tells them apart.
pub(super) fn terminal_visual_state(detail: &[u8]) -> FemVisualState {
    if detail.ends_with(b"-cancelled") { FemVisualState::Cancelled } else { FemVisualState::FaultedCancelled }
}

impl MountedState {
    pub(super) fn child_close_demands(&self, demand: &mut RetirementDemand) -> Result<(), ValueError> {
        if let Some(child) = self.graph.as_ref() { merge_close_demand(demand, semio_s_fem_sparse::numerical_close_demand(child)?); }
        if let Some(child) = self.mesh.as_ref() { merge_close_demand(demand, semio_s_fem_sparse::numerical_close_demand(child)?); }
        if let Some(child) = self.pcg.as_ref() { merge_close_demand(demand, semio_s_fem_sparse::numerical_close_demand(child)?); }
        if let Some(child) = self.pcg_build.as_ref() { merge_close_demand(demand, child.close_demand()?); }
        if let Some(eigen) = self.eigen.as_ref() { eigen.close_demands(demand)?; }
        Ok(())
    }

    pub(super) fn new(identity: MountedIdentity, snapshot: store::os_store::snapshot_read::SnapshotRead<Fem2dSnapshot>, admitted_items: usize) -> Self {
        Self {
            identity,
            source: None,
            family: semio_s_fem_app_surface::ResultMode::Static,
            mode_index: 0,
            eigen: None,
            eigenvalue: None,
            mode_shape_peak: 0.0,
            eigen_outcome: semio_s_fem_analyses::EigenOutcome::Solved,
            snapshot: Some(snapshot),
            snapshot_return: None,
            cancel: semio_framework_job::root_cancel_token(),
            supersede_epoch: semio_plugin::supersede_epoch(identity.app_instance_id),
            stage: MountedStage::PrepareGraph,
            admitted_items,
            graph_plans: Vec::new(),
            graph: None,
            domain: None,
            region_cursor: 0,
            domain_outer_cursor: 0,
            domain_hole_cursor: 0,
            domain_hole_point_cursor: 0,
            domain_close_lane: 0,
            mesh: None,
            model_build: None,
            assembly_build: None,
            assembly: None,
            csr_build: None,
            load_build: None,
            pcg_build: None,
            rejected_pcg_matrix: None,
            pcg: None,
            visual: Fem2dLiveVisual::default(),
            visual_region_owner: None,
            visual_job_candidate: None,
            visual_rejected: None,
            visual_current: None,
            visual_displaced: None,
            visual_dirty: true,
            visual_field_cursor: 0,
            reaction_entry: 0,
            visual_pcg_complete: false,
            preview_sequence: 0,
            close_cursor: 0,
            fault: None,
        }
    }

    pub(super) fn fail(&mut self, detail: impl Into<Vec<u8>>) -> JobStep {
        let mut detail = detail.into();
        if detail.capacity() > SESSION_MAXIMUM_FAULT_BYTES {
            detail = b"fem2d.session-fault-capacity".to_vec();
        }
        self.fault = Some(detail.clone());
        self.visual.state = terminal_visual_state(&detail);
        self.stage = MountedStage::Fault;
        JobStep::Failed(detail)
    }

    pub(super) fn progress(&self, _label: &'static [u8]) -> JobStep {
        JobStep::Running(None)
    }

    /// 📡️ The progress frame a still-running step reports to the host: the stage ordinal with its completed and total counts, the solver iteration and its cap while the solve runs and zero counts in every other stage.
    pub(super) fn progress_frame(&self) -> Vec<u8> {
        let (completed, total) = match self.stage {
            MountedStage::Pcg | MountedStage::SyncPcgVisual | MountedStage::RecoverReactions => (self.visual.progress_completed as u64, self.visual.progress_total as u64),
            _ => (0, 0),
        };
        let mut frame = Vec::with_capacity(SESSION_PROGRESS_FRAME_BYTES);
        frame.push(SESSION_PROGRESS_FRAME_VERSION);
        frame.push(self.stage as u8);
        frame.extend_from_slice(&completed.to_le_bytes());
        frame.extend_from_slice(&total.to_le_bytes());
        frame
    }

    pub(super) fn prepare_domain_one(&mut self) -> Result<bool, &'static [u8]> {
        let snapshot = self.snapshot.as_ref().ok_or(b"fem2d.session-snapshot-missing" as &'static [u8])?;
        let Some(region) = snapshot.regions.get(self.region_cursor) else { return Ok(true) };
        if self.domain.is_none() {
            let mut outer = Vec::new();
            outer.try_reserve_exact(region.outline.len()).map_err(|_| b"fem2d.session-domain-outer-allocation" as &'static [u8])?;
            let mut holes = Vec::new();
            holes.try_reserve_exact(region.holes.len()).map_err(|_| b"fem2d.session-domain-holes-allocation" as &'static [u8])?;
            if outer.capacity() * size_of::<[f64; 2]>() > SESSION_OWNER_PAGE_BYTES || holes.capacity() * size_of::<Vec<[f64; 2]>>() > SESSION_OWNER_PAGE_BYTES {
                return Err(b"fem2d.session-domain-page-capacity");
            }
            self.domain = Some(PlanarDomain { outer, holes });
            return Ok(false);
        }
        let domain = self.domain.as_mut().expect("domain initialized above");
        if let Some(point) = region.outline.get(self.domain_outer_cursor).copied() {
            domain.outer.push(point);
            self.domain_outer_cursor += 1;
            return Ok(false);
        }
        if self.domain_hole_cursor < region.holes.len() {
            if self.domain_hole_cursor == domain.holes.len() {
                let mut hole = Vec::new();
                hole.try_reserve_exact(region.holes[self.domain_hole_cursor].len()).map_err(|_| b"fem2d.session-domain-hole-allocation" as &'static [u8])?;
                if hole.capacity() * size_of::<[f64; 2]>() > SESSION_OWNER_PAGE_BYTES {
                    return Err(b"fem2d.session-domain-hole-page-capacity");
                }
                domain.holes.push(hole);
                return Ok(false);
            }
            if let Some(point) = region.holes[self.domain_hole_cursor].get(self.domain_hole_point_cursor).copied() {
                domain.holes[self.domain_hole_cursor].push(point);
                self.domain_hole_point_cursor += 1;
                return Ok(false);
            }
            self.domain_hole_cursor += 1;
            self.domain_hole_point_cursor = 0;
            return Ok(false);
        }
        Ok(true)
    }

    fn publish_visual_candidate(&mut self, candidate: Fem2dMountedVisualLease) -> Result<(), Fem2dMountedVisualLease> {
        if self.visual_displaced.is_some() {
            return Err(candidate);
        }
        self.visual_displaced = self.visual_current.take();
        self.visual_current = Some(candidate);
        Ok(())
    }

    fn visual_freshness(&self) -> Fem2dVisualFreshness {
        Fem2dVisualFreshness {
            app_instance_id: self.identity.app_instance_id,
            model_revision: self.identity.base_revision.0,
            document_generation: self.identity.generation.0,
            operation: self.identity.operation.0,
            numerical_preview_sequence: self.preview_sequence,
            surface_generation: self.identity.generation.0,
            renderer_scene_generation: self.identity.generation.0,
        }
    }

    pub(super) fn drive_visual_one(&mut self, cx: &mut StepContext<'_>) -> Option<JobStep> {
        if cx.should_yield() {
            return Some(JobStep::Running(None));
        }
        if let Some(rejected) = self.visual_rejected.as_mut() {
            cx.consume_fuel(1);
            let (terminal, _, _) = rejected.close_step(SESSION_OWNER_PAGE_BYTES);
            if terminal {
                self.visual_rejected = None;
            }
            return Some(self.progress(b"fem2d.visual-rejected-close"));
        }
        if let Some(displaced) = self.visual_displaced.as_mut() {
            cx.consume_fuel(1);
            let (terminal, _, _) = displaced.close_step(SESSION_OWNER_PAGE_BYTES);
            if terminal {
                self.visual_displaced = None;
            }
            return Some(self.progress(b"fem2d.visual-displaced-close"));
        }
        if self.visual_dirty && self.visual_job_candidate.is_some() {
            cx.consume_fuel(1);
            self.visual_rejected = self.visual_job_candidate.take();
            return Some(self.progress(b"fem2d.visual-candidate-displaced"));
        }
        if self.visual_dirty && self.visual_job_candidate.is_none() {
            cx.consume_fuel(1);
            self.visual_job_candidate = Some(Fem2dVisualJob::new(self.visual_freshness()));
            self.visual_dirty = false;
            return Some(self.progress(b"fem2d.visual-candidate-open"));
        }
        let freshness = self.visual_freshness();
        let candidate = self.visual_job_candidate.as_mut()?;
        let Some(snapshot) = self.snapshot.as_ref() else { return Some(self.fail(b"fem2d.visual-snapshot-owner".to_vec())) };
        cx.consume_fuel(1);
        match candidate.step_one(snapshot, &self.visual, freshness) {
            Ok(false) => Some(self.progress(b"fem2d.visual-candidate")),
            Ok(true) => {
                let Some(lease) = candidate.take_complete() else { return Some(self.fail(b"fem2d.visual-complete-owner".to_vec())) };
                let live = current_identity(self.identity) == Some(self.identity) && snapshot.commit_authority_matches(self.identity.generation.0, self.identity.canonical_base_revision) && !self.cancel.is_cancelled_now();
                if !live {
                    self.visual_displaced = Some(lease);
                    self.visual_job_candidate = None;
                    return Some(self.progress(b"fem2d.visual-stale-close"));
                }
                if !lease.matches_freshness(freshness) {
                    self.visual_displaced = Some(lease);
                    self.visual_job_candidate = None;
                    return Some(self.progress(b"fem2d.visual-generation-stale-close"));
                }
                if let Err(exact_candidate) = self.publish_visual_candidate(lease) {
                    self.visual_displaced = Some(exact_candidate);
                    return Some(self.progress(b"fem2d.visual-publication-full"));
                }
                self.visual_job_candidate = None;
                Some(self.progress(b"fem2d.visual-published"))
            }
            Err(detail) if detail.as_slice() == b"fem2d.visual-snapshot-slots-full" => {
                match job_bridge_and_live_mount::advance_visual_slot_retirement(self.identity.app_instance_id, cx) {
                    None => Some(self.fail(b"fem2d.visual-snapshot-capacity".to_vec())),
                    Some(Err(_)) => Some(self.fail(b"fem2d.visual-retirement-blocked".to_vec())),
                    Some(_) => Some(self.progress(b"fem2d.visual-snapshot-wait")),
                }
            }
            Err(detail) => Some(self.fail(detail)),
        }
    }

}
//#endregion 🧰️FixedArena

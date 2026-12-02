//! 🔁️ Mounted state step: the stepping of the mounted state through the model build, mesh, assembly and solve stages. See [`super`].

use semio_s_fem_payload_turns::NumericalStep;
use semio_s_fem_app_surface::ResultMode;
use super::*;

//#region 🧰️FixedArena
impl MountedState {
    pub(super) fn step(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        if semio_plugin::supersede_epoch(self.identity.app_instance_id) != self.supersede_epoch || self.snapshot.as_ref().is_some_and(|snapshot| !snapshot.commit_authority_matches(self.identity.generation.0, self.identity.canonical_base_revision)) {
            self.cancel.cancel_now();
        }
        if self.cancel.is_cancelled_now() {
            self.stage = MountedStage::Closing;
            return Ok(self.fail(b"fem2d.session-cancelled".to_vec()));
        }
        if cx.should_yield() {
            return Ok(JobStep::Running(None));
        }
        (|| {
            if cx.should_yield() {
                return Ok(JobStep::Running(None));
            }
            if let Some(step) = self.drive_visual_one(cx) {
                return Ok(step);
            }
            Ok(match self.stage {
                MountedStage::PrepareGraph => self.stage_prepare_graph(cx)?,
                MountedStage::Graph => match child_end(match self.graph.as_mut(){Some(graph)=>graph.step_plain(cx),None=>return Ok(self.fail(b"fem2d.session-stage-owner-absent".to_vec()))})? {
                    ChildEnd::Complete(output) => {
                        self.stage = MountedStage::PrepareDomain;
                        match output {
                            Some(bytes) => JobStep::Running(Some(bytes)),
                            None => self.fail(b"fem2d.graph-output-capacity".to_vec()),
                        }
                    }
                    ChildEnd::Preview { bytes: payload, .. } | ChildEnd::Checkpoint(payload) => match payload {
                        Some(bytes) => JobStep::Running(Some(bytes)),
                        None => self.fail(b"fem2d.graph-output-capacity".to_vec()),
                    },
                    ChildEnd::Yield => self.progress(b"fem2d.graph-yield"),
                    ChildEnd::Cancelled => self.fail(b"fem2d.graph-cancelled".to_vec()),
                    ChildEnd::Fault(detail) => self.fail(detail.unwrap_or_else(|| b"fem2d.graph-fault-capacity".to_vec())),
                },
                MountedStage::PrepareDomain => self.stage_prepare_domain(cx)?,
                MountedStage::Mesh => self.stage_mesh(cx)?,
                MountedStage::BuildModel => self.stage_build_model(cx)?,
                MountedStage::RetireRegion => {
                    cx.consume_fuel(1);
                    let builder = self.model_build.as_mut().expect("region retirement retains model");
                    if !builder.close_step(SESSION_OWNER_PAGE_BYTES).0 { return Ok(self.progress(b"fem2d.region-mesh-close")); }
                    if let Some(mesh) = self.mesh.as_mut() {
                        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: SESSION_OWNER_PAGE_BYTES, maximum_capacity_bytes: SESSION_OWNER_PAGE_BYTES, maximum_release_bytes: SESSION_OWNER_PAGE_BYTES, maximum_depth: SESSION_CLOSE_DEPTH };
                        match cx.with_retained_loan(grant, |same| mesh.close_step(same))? {
                            InteractiveJobCloseStep::Complete { .. } => {}
                            InteractiveJobCloseStep::Pending { .. } => return Ok(self.progress(b"fem2d.region-job-close")),
                            _ => return Ok(self.fail(b"fem2d.region-job-close-refused".to_vec())),
                        }
                    }
                    self.mesh = None;
                    self.region_cursor += 1;
                    self.domain_outer_cursor = 0;
                    self.domain_hole_cursor = 0;
                    self.domain_hole_point_cursor = 0;
                    self.stage = MountedStage::PrepareDomain;
                    self.progress(b"fem2d.region-next")
                }
                MountedStage::PrepareAssembly => match self.assembly_build.as_mut().expect("assembly construction retained").step_one() {
                    Ok(false) => {
                        cx.consume_fuel(1);
                        self.progress(b"fem2d.assembly-preparing")
                    }
                    Ok(true) => {
                        self.assembly = self.assembly_build.as_mut().and_then(AssemblyJobConstruction::take_complete);
                        if self.assembly.is_none() {
                            return Ok(self.fail(b"fem2d.assembly-construction-false-terminal".to_vec()));
                        }
                        self.stage = MountedStage::Assembly;
                        cx.consume_fuel(1);
                        self.progress(b"fem2d.assembly-admitted")
                    }
                    Err(error) => self.fail(error.to_string().into_bytes()),
                },
                MountedStage::Assembly => match child_end(match self.assembly.as_mut(){Some(assembly)=>assembly.step_plain(cx),None=>return Ok(self.fail(b"fem2d.session-stage-owner-absent".to_vec()))})? {
                    ChildEnd::Complete(output) => {
                        if self.family == ResultMode::Modal {
                            if !self.begin_free_matrix() { return Ok(self.fail(b"fem2d.assembly-false-terminal".to_vec())); }
                        } else {
                            self.load_build = Some(MountedLoadBuild::new(self.source));
                            self.stage = MountedStage::BuildLoads;
                        }
                        match output {
                            Some(bytes) => JobStep::Running(Some(bytes)),
                            None => self.progress(b"fem2d.assembly-complete"),
                        }
                    }
                    ChildEnd::Preview { bytes: payload, .. } | ChildEnd::Checkpoint(payload) => match payload {
                        Some(bytes) => JobStep::Running(Some(bytes)),
                        None => self.progress(b"fem2d.assembly-yield"),
                    },
                    ChildEnd::Yield => self.progress(b"fem2d.assembly-yield"),
                    ChildEnd::Cancelled => self.fail(b"fem2d.assembly-cancelled".to_vec()),
                    ChildEnd::Fault(detail) => self.fail(detail.unwrap_or_else(|| b"fem2d.assembly-fault-capacity".to_vec())),
                },
                MountedStage::BuildLoads => {
                    let before = cx.fuel_remaining();
                    let built = self.load_build.as_mut().expect("load owner retained").step_one(self.snapshot.as_ref().expect("snapshot retained"), self.assembly.as_ref().expect("assembly retained"), cx);
                    if before == cx.fuel_remaining() { cx.consume_fuel(1); }
                    match built {
                        Ok(false) => self.progress(b"fem2d.load-building"),
                        Ok(true) => {
                            if !self.begin_free_matrix() { return Ok(self.fail(b"fem2d.assembly-false-terminal".to_vec())); }
                            self.progress(b"fem2d.loads-complete")
                        }
                        Err(detail) => self.fail(detail),
                    }
                }
                MountedStage::BuildCsr => self.stage_build_csr(cx)?,
                MountedStage::PreparePcg => match self.pcg_build.as_mut().expect("PCG builder retained").step_funded(cx)? {
                    false => {
                        self.progress(b"fem2d.pcg-preparing")
                    }
                    true => {
                        self.pcg = self.pcg_build.as_mut().and_then(PcgJobConstruction::take_complete);
                        if self.pcg.is_none() {
                            return Ok(self.fail(b"fem2d.pcg-false-terminal".to_vec()));
                        }
                        self.stage = MountedStage::Pcg;
                        self.progress(b"fem2d.pcg-admitted")
                    }
                },
                MountedStage::Pcg => self.stage_pcg(cx)?,
                MountedStage::RecoverReactions => {
                    let loads = self.load_build.as_mut().expect("physical RHS retained for equilibrium");
                    match loads.reactions.admit_in(loads.full.len(), cx) {
                        Ok(true) => cx.consume_fuel(1),
                        Ok(false) => return Ok(self.progress(b"fem2d.reaction-admitting")),
                        Err(_) => return Ok(self.fail(b"fem2d.reaction-capacity".to_vec())),
                    }
                    if loads.reactions.len() < loads.full.len() {
                        let value = -loads.full.get(loads.reactions.len()).expect("full RHS scalar retained");
                        if loads.reactions.push(value).is_err() { return Ok(self.fail(b"fem2d.reaction-capacity".to_vec())); }
                        return Ok(self.progress(b"fem2d.reaction-initializing"));
                    }
                    let csr = self.csr_build.as_ref().expect("full stiffness retained");
                    if let Some((row, column, coefficient)) = csr.visual_full_entry(self.reaction_entry) {
                        let displacement = csr.visual_compact_index(column).and_then(|index| self.pcg.as_ref()?.visual_scalar(index)).map_or(0.0, |scalar| scalar.displacement);
                        if loads.reactions.add_at(row, coefficient * displacement).is_err() { return Ok(self.fail(b"fem2d.reaction-index".to_vec())); }
                        self.reaction_entry += 1;
                    } else { self.stage = MountedStage::SyncPcgVisual; }
                    self.progress(b"fem2d.reaction-recovering")
                }
                MountedStage::SyncPcgVisual => self.stage_sync_pcg_visual(cx)?,
                MountedStage::PrepareBuckling => self.stage_prepare_buckling(cx)?,
                MountedStage::Eigen => self.step_eigen(cx)?,
                MountedStage::CommitReady => {
                    let validation = current_identity(self.identity);
                    let store_is_current = self.snapshot.as_ref().is_some_and(|snapshot| snapshot.commit_authority_matches(self.identity.generation.0, self.identity.canonical_base_revision));
                    if validation != Some(self.identity) || !store_is_current || self.cancel.is_cancelled_now() {
                        return Ok(self.fail(b"fem2d.session-stale-commit".to_vec()));
                    }
                    self.visual.validated_final = self.visual.converged;
                    if self.visual.validated_final {
                        MOUNTED.with(|registry| {
                            let mut registry = registry.borrow_mut();
                            let Some(slot) = registry.current.iter().position(|current| current.is_some_and(|current| current.identity == self.identity)) else { return };
                            if let Some(current) = registry.current[slot].as_mut().filter(|current| current.identity == self.identity) { current.previous_valid = None; }
                        });
                    }
                    self.visual.state = final_visual_state(self.visual.validated_final);
                    self.visual_dirty = true;
                    self.stage = MountedStage::PublishFinalVisual;
                    cx.consume_fuel(1);
                    self.progress(b"fem2d.final-visual-requested")
                }
                MountedStage::PublishFinalVisual => {
                    let validation = current_identity(self.identity);
                    let store_is_current = self.snapshot.as_ref().is_some_and(|snapshot| snapshot.commit_authority_matches(self.identity.generation.0, self.identity.canonical_base_revision));
                    if validation != Some(self.identity) || !store_is_current || self.cancel.is_cancelled_now() {
                        return Ok(self.fail(b"fem2d.session-stale-final-visual".to_vec()));
                    }
                    self.stage = MountedStage::Complete;
                    let mut output = Vec::with_capacity(32);
                    output.extend_from_slice(&self.identity.operation.0.to_le_bytes());
                    output.extend_from_slice(&self.identity.base_revision.0.to_le_bytes());
                    output.extend_from_slice(&self.identity.generation.0.to_le_bytes());
                    output.extend_from_slice(&(self.admitted_items as u64).to_le_bytes());
                    cx.consume_fuel(1);
                    JobStep::Done(output)
                }
                MountedStage::Complete => JobStep::Done(Vec::new()),
                MountedStage::Fault => JobStep::Failed(self.fault.clone().unwrap_or_else(|| b"fem2d.session-fault".to_vec())),
                MountedStage::Closing | MountedStage::Empty => JobStep::Failed(b"fem2d.session-closed".to_vec()),
            })
        })()
    }

    /// 🧱️ Runs the `prepare graph` stage of `step`.
    fn stage_prepare_graph(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        Ok({
            const PLANS: [FemStagePlan; 8] = [
                FemStagePlan { stage: FemJobStage::ValidateReferences, units: 1 },
                FemStagePlan { stage: FemJobStage::BuildDofMap, units: 1 },
                FemStagePlan { stage: FemJobStage::OrderEquations, units: 1 },
                FemStagePlan { stage: FemJobStage::Assemble, units: 1 },
                FemStagePlan { stage: FemJobStage::Factor, units: 1 },
                FemStagePlan { stage: FemJobStage::Solve, units: 1 },
                FemStagePlan { stage: FemJobStage::Recover, units: 1 },
                FemStagePlan { stage: FemJobStage::Finalize, units: 1 },
            ];
            if self.graph_plans.capacity() == 0 {
                if self.graph_plans.try_reserve_exact(PLANS.len()).is_err() || self.graph_plans.capacity() * size_of::<FemStagePlan>() > SESSION_OWNER_PAGE_BYTES {
                    return Ok(self.fail(b"fem2d.graph-plan-allocation".to_vec()));
                }
            } else if let Some(plan) = PLANS.get(self.graph_plans.len()).cloned() {
                self.graph_plans.push(plan);
            } else {
                self.graph = Some(FemJobGraph::new(self.identity.operation(cx.operation(), cx.generation()), std::mem::take(&mut self.graph_plans), 1));
                self.stage = MountedStage::Graph;
            }
            cx.consume_fuel(1);
            self.progress(b"fem2d.graph-admitted")
        })
    }

    /// 🪵️ Runs the `prepare domain` stage of `step`.
    fn stage_prepare_domain(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        Ok({
            match self.prepare_domain_one() {
                Ok(false) => {
                    cx.consume_fuel(1);
                    self.progress(b"fem2d.domain")
                }
                Ok(true) => {
                    let snapshot = self.snapshot.as_ref().expect("preflight retains snapshot");
                    if let (Some(region), Some(domain)) = (snapshot.regions.get(self.region_cursor), self.domain.take()) {
                        if self.visual.region_quality.insert(region.id.clone(), RegionVisualQuality::Unmeshed).is_err() {
                            return Ok(self.fail(b"fem2d.visual-region-capacity".to_vec()));
                        }
                        self.visual.state = FemVisualState::Unmeshed;
                        self.visual_dirty = true;
                        self.mesh = Some(MeshJob::new_bounded(domain, MeshOpts { max_edge: region.mesh_size, min_angle_deg: 20.0 }, self.identity.operation(cx.operation(), cx.generation()), SESSION_MAXIMUM_MESH_POINTS, SESSION_MAXIMUM_MESH_TRIANGLES));
                        self.stage = MountedStage::Mesh;
                    } else {
                        self.stage = MountedStage::BuildModel;
                    }
                    cx.consume_fuel(1);
                    self.progress(b"fem2d.domain-complete")
                }
                Err(detail) => self.fail(detail.to_vec()),
            }
        })
    }

    /// 🔩️ Runs the `mesh` stage of `step`.
    fn stage_mesh(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        Ok({
            match child_end(match self.mesh.as_mut(){Some(mesh)=>mesh.step_plain(cx),None=>return Ok(self.fail(b"fem2d.session-stage-owner-absent".to_vec()))})? {
                ChildEnd::Complete(output) => {
                    if let Some(region) = self.snapshot.as_ref().and_then(|snapshot| snapshot.regions.get(self.region_cursor)) {
                        if !self.visual.region_quality.update(&region.id, RegionVisualQuality::Final) {
                            return Ok(self.fail(b"fem2d.visual-region-capacity".to_vec()));
                        }
                        self.visual.state = FemVisualState::Refined;
                        self.visual_dirty = true;
                    }
                    let completed_mesh = self.mesh.as_mut().and_then(MeshJob::take_completed_mesh);
                    if let Some(builder) = self.model_build.as_mut() {
                        let Some(mesh) = completed_mesh else { return Ok(self.fail(b"fem2d.mesh-terminal-owner".to_vec())); };
                        builder.attach_region(self.region_cursor, mesh);
                    } else {
                        self.model_build = Some(MountedModelBuild::new(completed_mesh));
                    }
                    self.stage = MountedStage::BuildModel;
                    match output {
                        Some(bytes) => JobStep::Running(Some(bytes)),
                        None => self.progress(b"fem2d.mesh-complete"),
                    }
                }
                ChildEnd::Preview { bytes: payload, quality } => {
                    if let Some(region) = self.snapshot.as_ref().and_then(|snapshot| snapshot.regions.get(self.region_cursor)) {
                        let quality = match quality {
                            Some(0) => RegionVisualQuality::Coarse,
                            Some(1) => RegionVisualQuality::Refined,
                            Some(2) => RegionVisualQuality::Final,
                            _ => RegionVisualQuality::Unmeshed,
                        };
                        if !self.visual.region_quality.update(&region.id, quality) {
                            return Ok(self.fail(b"fem2d.visual-region-capacity".to_vec()));
                        }
                        self.visual.state = match quality {
                            RegionVisualQuality::Unmeshed => FemVisualState::Unmeshed,
                            RegionVisualQuality::Coarse => FemVisualState::Coarse,
                            RegionVisualQuality::Refined | RegionVisualQuality::Final => FemVisualState::Refined,
                        };
                        self.visual_dirty = true;
                    }
                    match payload {
                        Some(bytes) => JobStep::Running(Some(bytes)),
                        None => self.progress(b"fem2d.mesh-preview"),
                    }
                }
                ChildEnd::Checkpoint(payload) => match payload {
                    Some(bytes) => JobStep::Running(Some(bytes)),
                    None => self.progress(b"fem2d.mesh-yield"),
                },
                ChildEnd::Yield => self.progress(b"fem2d.mesh-yield"),
                ChildEnd::Cancelled => self.fail(b"fem2d.mesh-cancelled".to_vec()),
                ChildEnd::Fault(detail) => {
                    let code = self.mesh.as_ref().map(|mesh| mesh.fault_code()).filter(|code| !code.is_empty());
                    let detail = detail.filter(|detail| !detail.is_empty()).or_else(|| code.map(|code| [b"fem2d.".as_slice(), code].concat())).unwrap_or_else(|| b"fem2d.mesh-fault-unspecified".to_vec());
                    self.fail(detail)
                }
            }
        })
    }

    /// ⚙️ Runs the `build model` stage of `step`.
    fn stage_build_model(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        Ok({
            let snapshot = self.snapshot.as_ref().expect("preflight retains snapshot");
            if self.model_build.is_none() {
                self.model_build = Some(MountedModelBuild::new(None));
                cx.consume_fuel(1);
                return Ok(self.progress(b"fem2d.model-admitted"));
            }
            match self.model_build.as_mut().expect("model builder admitted above").step_one(snapshot) {
                Ok(false) => {
                    cx.consume_fuel(1);
                    self.progress(b"fem2d.model-building")
                }
                Ok(true) => {
                    if self.region_cursor + 1 < snapshot.regions.len() {
                        self.model_build.as_mut().expect("completed region retains builder").close_lane = 7;
                        self.stage = MountedStage::RetireRegion;
                        cx.consume_fuel(1);
                        return Ok(self.progress(b"fem2d.region-complete"));
                    }
                    let model = self.model_build.as_mut().and_then(MountedModelBuild::take_complete).expect("complete model transfers exactly once");
                    self.assembly_build = Some(AssemblyJobConstruction::new_mounted_symmetric(model, self.identity.operation(cx.operation(), cx.generation())));
                    self.stage = MountedStage::PrepareAssembly;
                    self.visual.state = FemVisualState::Assembling;
                    cx.consume_fuel(1);
                    self.progress(b"fem2d.model-built")
                }
                Err(error) => self.fail(error),
            }
        })
    }

    /// 🧲️ Runs the `build csr` stage of `step`.
    fn begin_free_matrix(&mut self) -> bool {
        let assembly = self.assembly.take().expect("assembly owner retained");
        match AssemblyCsrBuild::new_free(assembly) {
            Ok(builder) => {
                self.csr_build = Some(builder);
                self.stage = MountedStage::BuildCsr;
                true
            }
            Err(assembly) => {
                self.assembly = Some(assembly);
                false
            }
        }
    }

    fn stage_build_csr(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        Ok({
            let grant = cx.retained_grant();
            let build = self.csr_build.as_mut().expect("CSR builder retained");
            let stepped = match cx.with_original_effect(grant, |_, effect| build.step_one_in(effect))? {
                None => Ok((false, Default::default())),
                Some((result, performed)) => { semio_framework_job::receive_original_retained_work(cx, semio_framework_value::RetainedWorkOutcome { result: Ok::<_, semio_framework_value::ValueError>(semio_framework_value::RetainedCloneStep::Progress(Default::default())), work: performed })?; result }
            };
            match stepped.and_then(|(complete, progress)| {
                cx.consume_retained(progress).map_err(|_| b"fem2d.csr-grant" as &'static [u8])?;
                Ok(complete)
            }) {
                Ok(false) => {
                    cx.consume_fuel(1);
                    self.progress(b"fem2d.csr-building")
                }
                Ok(true) => {
                    let Some((matrix, progress)) = self.csr_build.as_mut().and_then(|build| build.take_complete(cx.retained_grant())) else { return Ok(self.progress(b"fem2d.csr-transfer-pending")); };
                    if cx.consume_retained(progress).is_err() { return Ok(self.fail(b"fem2d.csr-transfer-grant".to_vec())); }
                    if self.family == ResultMode::Modal {
                        return Ok(self.begin_eigen(matrix));
                    }
                    let rhs = std::mem::take(&mut self.load_build.as_mut().expect("assembled loads retained").free);
                    self.pcg_build = match PcgJobConstruction::new_with_mounted_rhs(self.identity.operation(cx.operation(), cx.generation()), matrix, rhs) {
                        Ok(builder) => Some(builder.with_preconditioner(semio_s_fem_sparse_pcg::PcgPreconditioner::SymmetricGaussSeidel)),
                        Err((matrix, rhs)) => { self.rejected_pcg_matrix = Some(matrix); self.load_build.as_mut().expect("load owner retained").free = rhs; return Ok(self.fail(b"fem2d.pcg-rhs-shape".to_vec())); }
                    };
                    self.stage = MountedStage::PreparePcg;
                    cx.consume_fuel(1);
                    self.progress(b"fem2d.csr-complete")
                }
                Err(detail) => self.fail(detail.to_vec()),
            }
        })
    }

    /// 🪛️ Runs the `pcg` stage of `step`.
    fn stage_pcg(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        Ok({
            match child_end(match self.pcg.as_mut(){Some(pcg)=>pcg.step_plain(cx),None=>return Ok(self.fail(b"fem2d.session-stage-owner-absent".to_vec()))})? {
                ChildEnd::Complete(output) => {
                    if let Some(job) = self.pcg.as_ref() {
                        let (completed, total, residual, tolerance, converged) = job.visual_progress();
                        self.visual.progress_completed = completed;
                        self.visual.progress_total = total;
                        self.visual.residual_norm = residual;
                        self.visual.tolerance = tolerance;
                        self.visual.converged = converged;
                        self.visual.state = if converged { FemVisualState::SolvingConverged } else { FemVisualState::SolvingUnconverged };
                    }
                    self.visual_field_cursor = 0;
                    self.visual_pcg_complete = true;
                    if self.family == ResultMode::Buckling {
                        if !self.visual.converged {
                            return Ok(self.fail(b"fem2d.buckling-reference-did-not-converge".to_vec()));
                        }
                        self.stage = MountedStage::PrepareBuckling;
                    } else {
                        self.stage = MountedStage::RecoverReactions;
                    }
                    match output {
                        Some(bytes) => JobStep::Running(Some(bytes)),
                        None => self.progress(b"fem2d.pcg-complete"),
                    }
                }
                ChildEnd::Preview { bytes: payload, .. } | ChildEnd::Checkpoint(payload) => {
                    if let Some(job) = self.pcg.as_ref() {
                        let (completed, total, residual, tolerance, converged) = job.visual_progress();
                        self.visual.progress_completed = completed;
                        self.visual.progress_total = total;
                        self.visual.residual_norm = residual;
                        self.visual.tolerance = tolerance;
                        self.visual.converged = converged;
                        self.visual.state = if converged { FemVisualState::SolvingConverged } else { FemVisualState::SolvingUnconverged };
                    }
                    self.visual_field_cursor = 0;
                    self.visual_pcg_complete = false;
                    if self.family == ResultMode::Static { self.stage = MountedStage::SyncPcgVisual; }
                    match payload {
                        Some(bytes) => JobStep::Running(Some(bytes)),
                        None => self.progress(b"fem2d.pcg-output-capacity"),
                    }
                }
                ChildEnd::Yield => self.progress(b"fem2d.pcg-yield"),
                ChildEnd::Cancelled => self.fail(b"fem2d.pcg-cancelled".to_vec()),
                ChildEnd::Fault(detail) => self.fail(detail.unwrap_or_else(|| b"fem2d.pcg-fault-capacity".to_vec())),
            }
        })
    }

    /// 🎛️ Transfers the converged reference stiffness on its own funded turn.
    fn stage_prepare_buckling(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<Csr>(), depth: 1, ..Default::default() };
        if !semio_s_fem_payload_turns::numerical_grant_covers(grant, demand) {
            return Ok(self.progress(b"fem2d.buckling-reference-transfer"));
        }
        let Some(matrix) = self.pcg.as_mut().and_then(PcgJob::take_completed_matrix) else {
            return Ok(self.fail(b"fem2d.buckling-reference-matrix".to_vec()));
        };
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(self.begin_eigen(matrix))
    }

    fn begin_eigen(&mut self, matrix: Csr) -> JobStep {
        if !MountedEigen::admits(matrix.n, self.mode_index) {
            self.rejected_pcg_matrix = Some(matrix);
            return self.fail(b"fem2d.eigen-storage-or-mode-limit".to_vec());
        }
        self.eigen = Some(MountedEigen::new(matrix));
        self.stage = MountedStage::Eigen;
        self.progress(b"fem2d.eigen-stiffness-ready")
    }

    /// 🔧️ Runs the `sync pcg visual` stage of `step`.
    fn stage_sync_pcg_visual(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        Ok({
            let Some(node) = self.csr_build.as_ref().and_then(|assembly| assembly.model_node(self.visual_field_cursor)) else {
                self.visual_dirty = true;
                self.stage = if self.visual_pcg_complete { MountedStage::CommitReady } else { MountedStage::Pcg };
                cx.consume_fuel(1);
                return Ok(self.progress(b"fem2d.visual-field-page-complete"));
            };
            let scalar = |dof| self.csr_build.as_ref().and_then(|assembly| assembly.visual_equation_indices(&node.id, dof)).and_then(|(_, free)| free).and_then(|index| self.pcg.as_ref()?.visual_scalar(index));
            let tx = scalar(semio_s_fem_model::Dof::Tx);
            let ty = scalar(semio_s_fem_model::Dof::Ty);
            let reaction = |dof| self.csr_build.as_ref().and_then(|assembly| assembly.visual_equation_indices(&node.id, dof)).and_then(|(full, _)| self.load_build.as_ref()?.reactions.get(full)).unwrap_or(0.0);
            let field = NodeLiveField {
                node_id: String::new(),
                displacement: [tx.map_or(0.0, |scalar| scalar.displacement), ty.map_or(0.0, |scalar| scalar.displacement)],
                residual: [tx.map_or(0.0, |scalar| scalar.residual), ty.map_or(0.0, |scalar| scalar.residual)],
                reaction: [reaction(semio_s_fem_model::Dof::Tx), reaction(semio_s_fem_model::Dof::Ty)],
                contour: tx.map_or(0.0, |scalar| scalar.contour).max(ty.map_or(0.0, |scalar| scalar.contour)),
                mode_shape: [0.0; 2],
            };
            if !publish_visual_field(&mut self.visual.fields, self.visual_field_cursor, &node.id, field, cx)? {
                return Ok(self.progress(b"fem2d.visual-field-admission"));
            }
            self.visual_field_cursor += 1;
            self.progress(b"fem2d.visual-field-entry")
        })
    }

}
//#endregion 🧰️FixedArena

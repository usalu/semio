//! 🔶️ The CSR build, the assembly run loop and the one-shot assembled system.

use super::*;

// #region 🔖️Assembly
/// 🧵️ Retained completed-assembly to CSR conversion: the owning assembly stays borrowable for result recovery while its triplets
/// move through one funded `CsrTripletBuild`, which advances every sort comparison, duplicate merge, row count and output entry
/// in a distinct worker opportunity.
pub struct AssemblyCsrBuild {
    pub(super) assembly: Option<AssemblyJob<'static>>,
    pub(super) csr: CsrTripletBuild,
    pub(super) expansion: Option<FreeExpansion>,
    pub(super) row_hint: std::cell::Cell<usize>,
}

impl AssemblyCsrBuild {
    /// 🏗️ Borrows a retained analysis node for bounded result recovery.
    pub fn model_node(&self, index: usize) -> Option<&Node> { self.assembly.as_ref()?.model_node(index) }
    /// 🧱️ Borrows a retained analysis element for bounded result recovery.
    pub fn model_element(&self, index: usize) -> Option<&Elements> { self.assembly.as_ref()?.model_element(index) }
    /// 🧭️ Borrows equation indices from the original retained assembly owner.
    pub fn visual_equation_indices(&self, node_id: &str, dof: Dof) -> Option<(usize, Option<usize>)> { self.assembly.as_ref()?.visual_equation_indices(node_id, dof) }
    pub fn new(mut assembly: AssemblyJob<'static>) -> Result<Self, AssemblyJob<'static>> {
        if assembly.state.stage != AssemblyJobStage::Complete { return Err(assembly); }
        let entries = std::mem::take(&mut assembly.state.merged_full);
        let csr = CsrTripletBuild::new(assembly.plan.ndof, entries);
        Ok(Self { assembly: Some(assembly), csr, expansion: None, row_hint: std::cell::Cell::new(0) })
    }
    /// 🧮️ Transfers the original unconstrained free×free triplets into the same conversion cursor. A symmetric assembly holds only the upper
    /// triangle of the full stiffness: it is merged into a full-order upper CSR first, then funded-expanded into the free matrix.
    pub fn new_free(mut assembly: AssemblyJob<'static>) -> Result<Self, AssemblyJob<'static>> {
        if assembly.state.stage != AssemblyJobStage::Complete { return Err(assembly); }
        if assembly.state.symmetric {
            let entries = std::mem::take(&mut assembly.state.merged_full);
            let csr = CsrTripletBuild::new(assembly.plan.ndof, entries);
            return Ok(Self { assembly: Some(assembly), csr, expansion: None, row_hint: std::cell::Cell::new(0) });
        }
        let entries = std::mem::take(&mut assembly.state.merged_free);
        let csr = CsrTripletBuild::new(assembly.plan.free_new.len(), entries);
        Ok(Self { assembly: Some(assembly), csr, expansion: None, row_hint: std::cell::Cell::new(0) })
    }
    fn is_symmetric(&self) -> bool { self.assembly.as_ref().is_some_and(|assembly| assembly.state.symmetric) }
    pub fn next_demands(&self) -> Result<RetirementDemand, &'static [u8]> {
        match (&self.expansion, &self.assembly) {
            (Some(expansion), Some(assembly)) => expansion.next_demands(&assembly.plan.compact_of_new),
            _ => self.csr.next_demands(),
        }
    }
    pub fn step_one_funded(&mut self, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), &'static [u8]> {
        match semio_framework_value::AuthoringWallet::new(grant, 64).run(grant, 64, |effect| self.step_one_in(effect)).map_err(|_| &b"fem.triplet-csr-quote"[..])? {
            Some(done) => done.output,
            None => Ok((false, RetainedCloneProgress::default())),
        }
    }
    pub fn step_one_in(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), &'static [u8]> {
        if !self.is_symmetric() { return self.csr.step_one_in(effect); }
        if let (Some(expansion), Some(assembly)) = (self.expansion.as_mut(), self.assembly.as_ref()) {
            return expansion.step_one_in(&assembly.plan.compact_of_new, effect);
        }
        let (complete, progress) = self.csr.step_one_in(effect)?;
        if complete {
            let upper = self.csr.matrix.take().ok_or(&b"fem.triplet-csr-missing-matrix"[..])?;
            let order = self.assembly.as_ref().map_or(0, |assembly| assembly.plan.free_new.len());
            self.expansion = Some(FreeExpansion::new(order, upper));
        }
        Ok((false, progress))
    }
    pub fn take_demands(&self) -> Option<RetirementDemand> {
        match &self.expansion {
            Some(expansion) => expansion.take_demands(),
            None if self.is_symmetric() => None,
            None => self.csr.take_demands(),
        }
    }
    pub fn take_complete(&mut self, grant: RetainedCloneGrant) -> Option<(Csr, RetainedCloneProgress)> {
        let symmetric = self.is_symmetric();
        match self.expansion.as_mut() {
            Some(expansion) => expansion.take_complete(grant),
            None if symmetric => None,
            None => self.csr.take_complete(grant),
        }
    }
    /// 📐 Returns the full equation count, including constrained equations.
    pub fn visual_full_order(&self) -> Option<usize> { Some(self.assembly.as_ref()?.visual_full_order()) }
    /// ⚖️ Borrows one original full-system triplet for reaction recovery. A symmetric build walks the merged upper triangle first, then its
    /// mirror image; the mirror of a diagonal entry is a structural zero, so recovery sums every coefficient of the full matrix exactly once.
    pub fn visual_full_entry(&self, index: usize) -> Option<(usize, usize, f64)> {
        let Some(upper) = self.expansion.as_ref().and_then(|expansion| expansion.upper.as_ref()) else {
            let entry = self.assembly.as_ref()?.state.merged_full.get(index)?;
            return Some((entry.row as usize, entry.col as usize, entry.value));
        };
        let count = upper.entries_len();
        let (mirror, entry) = if index < count { (false, index) } else { (true, index - count) };
        if entry >= count { return None; }
        let mut row = self.row_hint.get().min(upper.n.saturating_sub(1));
        if upper.indptr(row)? as usize > entry { row = 0; }
        while upper.indptr(row + 1)? as usize <= entry {
            row += 1;
            if row >= upper.n { return None; }
        }
        self.row_hint.set(row);
        let (column, value) = (upper.index(entry)? as usize, upper.value(entry)?);
        Some(match (mirror, row == column) { (false, _) => (row, column, value), (true, true) => (row, column, 0.0), (true, false) => (column, row, value) })
    }
    pub fn visual_compact_index(&self, new_index: usize) -> Option<usize> { self.assembly.as_ref()?.plan.compact_of_new.get(new_index).copied().flatten() }
    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if let Some(assembly) = self.assembly.as_mut() {
            let step = assembly.close_retained_step(maximum_bytes);
            if !step.0 { return step; }
            self.assembly = None;
            return (false, 1, 0);
        }
        if let Some(expansion) = self.expansion.as_mut() {
            let step = expansion.close_step(maximum_bytes);
            if !step.0 { return step; }
        }
        self.csr.close_step(maximum_bytes)
    }
}

impl AssemblyJob<'_> {
    /// 🧹️ Pays back the one lent completion payload so the finished matrices can be taken.
    pub fn retire_outcome(&mut self, cx: &mut StepContext<'_>) {
        self.desk.retire_all(cx);
    }

    fn run(&mut self, context: &mut StepContext<'_>) -> NumericalRun {
        if context.is_cancelled() {
            return NumericalRun::Cancelled;
        }
        if context.operation() != self.operation.operation || context.generation() != self.operation.generation {
            return NumericalRun::Fault;
        }
        context.set_stage(self.state.pending_build.as_ref().map_or_else(|| self.state.stage.label(), |build| build.stage.label()));
        if context.should_yield() {
            return NumericalRun::Yield;
        }
        if let Some((kind, publication)) = self.publication.as_mut() {
            let kind = *kind;
            let before = context.original_work_units_spent();
            let result = publication.advance(&mut self.desk.lent, context);
            if context.original_work_units_spent() == before { context.consume_fuel(1); }
            return match result {
                Ok(false) => NumericalRun::Yield,
                Ok(true) => {
                    self.publication = None;
                    let Some(payload) = self.desk.lent.take() else { return NumericalRun::Fault };
                    match kind {
                        AssemblyPublicationKind::Checkpoint => self.desk.lend_checkpoint(payload, self.state.element_cursor as u64),
                        AssemblyPublicationKind::Preview => {
                            self.state.preview_cursor = self.state.element_cursor;
                            self.desk.lend_preview(payload)
                        }
                        AssemblyPublicationKind::Complete => self.desk.lend_complete(payload),
                    }
                }
                Err(_) => NumericalRun::Fault,
            };
        }
        let retained = matches!(&self.model, AnalysisModelOwner::Owned(_) | AnalysisModelOwner::Mounted(_));
        loop {
            context.consume_fuel(1);
            let due = self.state.checkpoint_due || self.state.preview_due;
            if self.state.checkpoint_due {
                self.state.checkpoint_due = false;
                if !retained {
                    self.publication = Some((AssemblyPublicationKind::Checkpoint, NumericalBytesPublication::new(JobPayloadStream::CheckpointState, self.checkpoint_bytes())));
                    return NumericalRun::Yield;
                }
            } else if self.state.preview_due {
                self.state.preview_due = false;
                if !retained {
                    self.publication = Some((AssemblyPublicationKind::Preview, NumericalBytesPublication::new(JobPayloadStream::Preview, encode_value(&self.preview()))));
                    return NumericalRun::Yield;
                }
            }
            if due && context.should_yield() {
                return NumericalRun::Yield;
            }
            if self.state.stage == AssemblyJobStage::Complete {
                if retained {
                    return NumericalRun::Complete;
                }
                self.publication = Some((AssemblyPublicationKind::Complete, NumericalBytesPublication::new(JobPayloadStream::CommitOutput, encode_value(&self.preview()))));
                return NumericalRun::Yield;
            }
            match self.state.stage {
                AssemblyJobStage::ElementTriplets => {
                    if !self.reclaim_element_owner() {
                        if self.state.pending.is_none() {
                            if self.state.element_cursor == self.state.total_elements {
                                if self.state.symmetric && self.state.partitions.len() == 1 {
                                    std::mem::swap(&mut self.state.merged_full, &mut self.state.partitions[0].full);
                                    self.state.stage = AssemblyJobStage::Complete;
                                } else {
                                    self.state.stage = AssemblyJobStage::MergeFull;
                                }
                            } else {
                                let result = if matches!(&self.model, AnalysisModelOwner::Owned(_) | AnalysisModelOwner::Mounted(_)) { self.advance_element_build(context.retained_grant().maximum_depth).map(|_| ()) } else { self.begin_borrowed_element() };
                                if result.is_err() {
                                    return NumericalRun::Fault;
                                }
                            }
                        } else {
                            if self.assemble_cell().is_err() {
                                return NumericalRun::Fault;
                            }
                        }
                    }
                }
                AssemblyJobStage::MergeFull => match self.advance_partition_merge(true) {
                    Ok(None) => {
                        self.state.merge_scan_partition = 0;
                        self.state.merge_candidate = None;
                        self.state.stage = AssemblyJobStage::MergeFree;
                    }
                    Ok(Some(_)) => {}
                    Err(_) => return NumericalRun::Fault,
                },
                AssemblyJobStage::MergeFree => match self.advance_partition_merge(false) {
                    Ok(None) => self.state.stage = AssemblyJobStage::Complete,
                    Ok(Some(_)) => {}
                    Err(_) => return NumericalRun::Fault,
                },
                AssemblyJobStage::Complete => {}
            }
            if context.is_cancelled() {
                return NumericalRun::Cancelled;
            }
            if !retained && (self.state.preview_due || self.state.checkpoint_due || self.state.stage == AssemblyJobStage::Complete) || context.should_yield() {
                break;
            }
        }
        if !retained && self.state.preview_due {
            self.state.preview_due = false;
            self.publication = Some((AssemblyPublicationKind::Preview, NumericalBytesPublication::new(JobPayloadStream::Preview, encode_value(&self.preview()))));
            NumericalRun::Yield
        } else {
            NumericalRun::Yield
        }
    }

    fn close_frontier(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if let Some(demand) = self.desk.retirement_demands() {
            return demand.map(Some);
        }
        if let Some(demand) = self.publication.as_ref().and_then(|(_, publication)| publication.close_demand()) {
            return demand.map(Some);
        }
        Ok(None)
    }

    fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(self.close_frontier()?.unwrap_or_else(|| numerical_rung_demand(self.close_lane > 11)))
    }
}

impl InteractiveJob for AssemblyJob<'_> {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_plain(cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, ValueError> {
        self.desk.borrow_outcome(descriptor)
    }

    fn begin_close(&mut self) {}

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() {
            return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
        }
        let demand = self.close_demand()?;
        numerical_close_effect(cx, self, demand, Self::close_granted, Self::terminal_is_empty)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, ValueError> { Ok(self.close_demand()?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.depth) }

    fn terminal_is_empty(&self) -> bool {
        self.close_lane > 11 && self.desk.terminal_is_empty() && self.publication.is_none()
    }
}

impl NumericalStep for AssemblyJob<'_> {
    fn step_plain<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.desk.retire_due(cx, self.operation) {
            self.desk.retire_delivered(cx)?;
            return Ok(None);
        }
        let run = match self.desk.take_pending() {
            Some(run) => run,
            None => self.run(cx),
        };
        Ok(self.desk.admit(cx, run)?)
    }
}

impl AssemblyJob<'_> {
    /// 🎟️ One close turn under an explicit grant: the owners of a child job and the original-context `close_step`
    /// both admit it through the job's own quote.
    pub fn close_granted(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<InteractiveJobCloseStep, ValueError> {
        let grant = effect.grant();
        let frontier = self.close_frontier()?;
        if self.terminal_is_empty() {
            return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
        }
        if !numerical_close_gate(grant, frontier) {
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
        }
        let step = if let Some(step) = self.desk.close_step(effect) {
            step?
        } else if let Some(step) = self.publication.as_mut().and_then(|(_, publication)| publication.close_step(effect)) {
            let step = step?;
            if self.publication.as_ref().is_some_and(|(_, publication)| publication.close_demand().is_none()) {
                self.publication = None;
            }
            step
        } else if self.publication.take().is_some() {
            InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } }
        } else {
            numerical_ladder_turn(self.close_retained_step(grant.maximum_release_bytes))
        };
        step.admit(grant, self.terminal_is_empty())
    }
}

/// 🧮️ The shared, once-per-model assembly: DOF map, RCM permutation, free/constrained partition
/// (partitioned BEFORE assembly per the design — only free×free entries feed the LDLT factor), and
/// both the free-free `LdltFactor` (for solves) and the full `Csr` (for reactions/residuals).
pub struct AssembledSystem {
    pub dof_map: DofMap,
    pub inv_perm: AssemblyOrder<usize>,
    pub ndof: usize,
    pub free_new: AssemblyOrder<usize>,
    pub compact_of_new: AssemblyOrder<Option<usize>>,
    pub k_factor: LdltFactor,
    pub k_full: Csr,
}

impl AssembledSystem {
    pub fn n_free(&self) -> usize {
        self.free_new.len()
    }
}

pub(crate) fn element_contribution(plan: &AssemblyPlan, model: &AnalysisModel, element_index: usize) -> Result<PendingElementAssembly, FemError> {
    let element = model.elements.get(element_index).ok_or(FemError::Singular)?;
    let node_ids = element.node_ids();
    let dofs = element.dofs_per_node();
    let indices_old = element_global_indices(&plan.dof_map, &node_ids, dofs).ok_or(FemError::Singular)?;
    let indices_new = indices_old.iter().map(|&old| plan.inv_perm[old]).collect::<Vec<_>>();
    let context = ElementContext { positions: positions_of(&plan.node_slot, &model.nodes, &node_ids) };
    let stiffness = element.stiffness_global(&context);
    let side = indices_new.len();
    Ok(PendingElementAssembly { element_index, side, cell_cursor: 0, reclaim_lane: 0, complete: false, indices_new, positions: context.positions, stiffness: stiffness.data })
}

/// ❄️ Assembles mathematical stiffness contributions in deterministic element/cell order without native execution authority.
pub fn assemble_system(model: &AnalysisModel) -> Result<AssembledSystem, FemError> {
    let plan = AssemblyPlan::prepare(model)?;
    let mut full = Coo::new(plan.ndof);
    let mut free = Coo::new(plan.free_new.len());
    for element_index in 0..model.elements.len() {
        let contribution = element_contribution(&plan, model, element_index)?;
        for (cell, &value) in contribution.stiffness.iter().enumerate() {
            if value == 0.0 { continue; }
            let row = contribution.indices_new[cell / contribution.side];
            let column = contribution.indices_new[cell % contribution.side];
            full.add(row, column, value);
            if let (Some(row), Some(column)) = (plan.compact_of_new[row], plan.compact_of_new[column]) { free.add(row, column, value); }
        }
    }
    let k_full = full.to_csr();
    let k_factor = ldlt_factor(&free.to_csc_sym_upper()).map_err(|_| FemError::Singular)?;
    let AssemblyPlan { dof_map, inv_perm, ndof, free_new, compact_of_new, .. } = plan;
    Ok(AssembledSystem { dof_map, inv_perm, ndof, free_new, compact_of_new, k_factor, k_full })
}

/// 🌬️ Per-node gravity pattern for an element's own `dofs_per_node()` layout — `[gx,gy,gz]` placed at
/// each node's active `Tx/Ty/Tz` slots, `0.0` at any `Rx/Ry/Rz` slots, repeated node-major.
fn gravity_pattern(node_count: usize, dofs: &[Dof], gravity: [f64; 3]) -> VecD {
    let mut out = VecD::zeros(node_count * dofs.len());
    for n in 0..node_count {
        for (i, &dof) in dofs.iter().enumerate() {
            let g = match dof {
                Dof::Tx => gravity[0],
                Dof::Ty => gravity[1],
                Dof::Tz => gravity[2],
                Dof::Rx | Dof::Ry | Dof::Rz => 0.0,
            };
            out.set(n * dofs.len() + i, g);
        }
    }
    out
}

/// 🌬️ Assembles one load case's RHS in ORIGINAL (old) DOF-index space — nodal loads, member-UDL
/// equivalent loads, thermal loads and (if `self_weight`) `element.mass() · gravity_pattern` self-weight loads.
pub fn case_rhs_old(model: &AnalysisModel, dof_map: &DofMap, case: &LoadCase, gravity: [f64; 3]) -> VecD {
    let ndof = dof_map.len();
    let mut f = VecD::zeros(ndof);

    let node_slot = node_index_of(&model.nodes);
    for element in &model.elements {
        let node_ids = element.node_ids();
        let dofs = element.dofs_per_node();
        let Some(indices) = element_global_indices(dof_map, &node_ids, dofs) else { continue };
        let ctx = ElementContext { positions: positions_of(&node_slot, &model.nodes, &node_ids) };

        if let Some((_, udl)) = case.member_loads.iter().find(|(id, _)| id.as_str() == element.id()) {
            if let Some(fe) = element.equivalent_nodal_loads(&ctx, udl) {
                for (local_row, &global_row) in indices.iter().enumerate() {
                    f.add_at(global_row, fe.get(local_row));
                }
            }
        }

        for thermal in case.thermal.iter().filter(|thermal| thermal.element_id == element.id()) {
            if let Some(fe) = element.thermal_nodal_loads(&ctx, thermal.strain) {
                for (local_row, &global_row) in indices.iter().enumerate() {
                    f.add_at(global_row, fe.get(local_row));
                }
            }
        }

        if case.self_weight {
            if let Some(me) = element.mass(&ctx) {
                let gpat = gravity_pattern(node_ids.len(), dofs, gravity);
                let fw = me.mul_vec(&gpat);
                for (local_row, &global_row) in indices.iter().enumerate() {
                    f.add_at(global_row, fw.get(local_row));
                }
            }
        }
    }

    for load in &case.nodal_loads {
        if let Some(idx) = dof_map.get(&load.node_id, load.dof) {
            f.add_at(idx, load.value);
        }
    }

    f
}
// #endregion 🔖️Assembly

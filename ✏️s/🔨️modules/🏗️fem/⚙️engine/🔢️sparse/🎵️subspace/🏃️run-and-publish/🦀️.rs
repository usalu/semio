//! 🏃️ The subspace job run loop, its interactive step, close turns and the one-shot `subspace_iteration`.

use super::*;

// #region 🔖️SubspaceIteration
impl SubspaceIterationJob {
    fn run(&mut self, context: &mut StepContext<'_>) -> Result<NumericalRun, OriginalTurnFailure> {
        if context.is_cancelled() { return Ok(NumericalRun::Cancelled); }
        if context.should_yield() { return Ok(NumericalRun::Yield); }
        let before = context.original_work_units_spent();
        self.branch = 0;
        let result = self.run_admitted(context);
        let spent = context.original_work_units_spent().saturating_sub(before).max(1);
        let pace = &mut self.state.pace;
        match self.branch { 1 => pace.checkpoint_spent += spent, 2 => pace.preview_spent += spent, _ => pace.work += spent }
        if matches!(result, Ok(NumericalRun::Yield)) && context.original_work_units_spent() == before { context.consume_fuel(1); }
        result
    }

    fn run_admitted(&mut self, context: &mut StepContext<'_>) -> Result<NumericalRun, OriginalTurnFailure> {
        if self.terminal_published { return Ok(NumericalRun::Yield); }
        if context.is_cancelled() {
            return Ok(NumericalRun::Cancelled);
        }
        if context.operation() != self.operation.operation || context.generation() != self.operation.generation {
            return Ok(NumericalRun::Fault);
        }
        if context.retained_grant().maximum_items==0{return Ok(NumericalRun::Yield)}
        if self.state.admission_fault {
            return Ok(NumericalRun::Fault);
        }
        if !self.state.factor_validation_complete{
            context.set_stage("fem.subspace.validate-factor-owner");if context.should_yield(){return Ok(NumericalRun::Yield)}
            let column=self.state.factor_validation_cursor;let entry=self.state.work.second;
            if column==self.state.n{self.state.factor_validation_complete=true;return Ok(NumericalRun::Yield)}
            let depth=match self.state.k_factor.column_entry_depth_demand(column,entry).and_then(|path|self.state.k_factor.diagonal_depth_demand(column).map(|diagonal|path.max(diagonal)+1)){Ok(depth)=>depth,Err(_)=>return Ok(NumericalRun::Fault)};
            if context.retained_grant().maximum_depth<depth{return Ok(NumericalRun::Yield)}
            if self.state.k_factor.diagonal(column).is_none_or(|value|!value.is_finite()||value<=0.0){return Ok(NumericalRun::Fault)}
            if let Some((row,value))=self.state.k_factor.column_entry(column,entry){if !value.is_finite()||row as usize<=column||row as usize>=self.state.n{return Ok(NumericalRun::Fault)}self.state.work.second+=1;}else{self.state.work.second=0;self.state.factor_validation_cursor+=1;}
            return Ok(NumericalRun::Yield);
        }
        if (self.state.checkpoint_due && self.state.pace.checkpoint_affordable()) || self.checkpoint_writer.is_some() {
            self.branch = 1;
            context.set_stage("fem.subspace.checkpoint-page");
            if self.checkpoint_writer.is_some() && self.checkpoint_cursor.field == u16::MAX {
                if !numerical_finish_writer(&mut self.checkpoint_writer, &mut self.desk.lent, context)? { return Ok(NumericalRun::Yield); }
                let payload = self.desk.lent.take().expect("finished numerical writer retained its original payload");
                self.checkpoint_cursor = NumericalPageCursor::new();
                let pace = &mut self.state.pace;
                pace.checkpoint_cost = std::mem::take(&mut pace.checkpoint_spent);
                pace.checkpoint_mark = pace.work;
                return Ok(self.desk.lend_checkpoint(payload, self.state.iteration as u64));
            }

            if context.should_yield() {
                return Ok(NumericalRun::Yield);
            }
            if self.checkpoint_writer.as_ref().is_none_or(|writer| !writer.is_initialized()) {
                if numerical_open_writer(&mut self.checkpoint_writer, JobPayloadStream::CheckpointState, context)? { self.state.checkpoint_due = false; self.checkpoint_cursor = NumericalPageCursor::new(); }
                return Ok(NumericalRun::Yield);
            }
            let Some(writer) = self.checkpoint_writer.as_mut() else {
                return Ok(NumericalRun::Fault);
            };
            if writer.staged_page_len().is_none() {
                numerical_begin_page(writer, context)?;
                return Ok(NumericalRun::Yield);
            }
            let complete = Self::advance_checkpoint_entry(&self.state, &mut self.checkpoint_cursor, writer, context)?;
            if !complete {
                return Ok(NumericalRun::Yield);
            }
            return Ok(NumericalRun::Yield);
        }
        if self.state.preview_due && (self.state.pace.preview_affordable() || self.preview_writer.is_some()) {
            self.branch = 2;
            context.set_stage("fem.subspace.preview-entry");
            if self.preview_writer.as_ref().is_some_and(|writer| writer.staged_page_len().is_none()) && self.state.publication_stage == 4 {
                if !numerical_finish_writer(&mut self.preview_writer, &mut self.desk.lent, context)? { return Ok(NumericalRun::Yield); }
                self.state.preview_due = false;
                let payload = self.desk.lent.take().expect("finished numerical writer retained its original payload");
                let pace = &mut self.state.pace;
                pace.preview_cost = std::mem::take(&mut pace.preview_spent);
                pace.preview_mark = pace.work;
                return Ok(self.desk.lend_preview(payload));
            }

            if context.should_yield() {
                return Ok(NumericalRun::Yield);
            }
            if self.preview_writer.as_ref().is_none_or(|writer| !writer.is_initialized()) {
                if numerical_open_writer(&mut self.preview_writer, JobPayloadStream::Preview, context)? { self.preview_page_cursor = 0; }
                return Ok(NumericalRun::Yield);
            }
            let Some(writer) = self.preview_writer.as_mut() else {
                return Ok(NumericalRun::Fault);
            };
            if writer.staged_page_len().is_none() && self.state.publication_stage < 4 {
                numerical_begin_page(writer, context)?;
                return Ok(NumericalRun::Yield);
            }
            let complete = Self::advance_preview_entry(&mut self.state, self.operation, writer, context)?;
            if !complete {
                return Ok(NumericalRun::Yield);
            }
            return Ok(NumericalRun::Yield);
        }
        let boundary=self.state.work.stage==SubspaceStage::ReserveIteration&&self.state.work.reserve==0&&self.state.retiring_work.is_none();
        if boundary&&!self.state.converged&&(self.state.iteration>=self.state.max_iter||(self.state.iteration>0&&self.state.final_theta.len()<self.state.p))&&self.state.m<subspace_column_ceiling(self.state.n,self.state.p){
            let copy=2*size_of::<semio_s_fem_algebra::PagedMatD>()+size_of::<PagedList<f64,SPARSE_INDEX_SPACE>>()+size_of::<SubspaceWork>();let grant=context.retained_grant();
            if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(NumericalRun::Yield)}
            let mut displaced=SubspaceWork::empty();
            displaced.candidate_x=std::mem::replace(&mut self.state.x,semio_s_fem_algebra::PagedMatD::empty());
            displaced.theta=std::mem::replace(&mut self.state.final_theta,PagedList::empty());
            self.state.retiring_work=Some(displaced);
            self.state.m=self.state.m.saturating_mul(2).min(subspace_column_ceiling(self.state.n,self.state.p));
            self.state.iteration=0;self.state.initialization_cursor=0;
            context.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;
            return Ok(NumericalRun::Yield);
        }
        if !self.publishes && (self.state.converged || (self.state.exhausted() && self.state.retiring_work.is_none())) {
            self.terminal_published = true;
            return Ok(NumericalRun::Complete);
        }
        if self.state.converged || (self.state.exhausted() && self.state.retiring_work.is_none()) {
            context.set_stage("fem.subspace.terminal-page");
            if self.terminal_writer.as_ref().is_some_and(|writer| writer.staged_page_len().is_none()) && self.state.publication_stage == 4 {
                let mut demand = RetainedPayloadBuilder::take_finished_demand();
                demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "numerical terminal metadata overflow"))?;
                if !semio_s_fem_payload_turns::numerical_grant_covers(context.retained_grant(), demand) { return Ok(NumericalRun::Yield); }
                if !numerical_finish_writer(&mut self.terminal_writer, &mut self.desk.lent, context)? { return Ok(NumericalRun::Yield); }
                self.terminal_published = true;
                context.consume_retained(RetainedCloneProgress { copied_bytes: size_of::<bool>(), ..Default::default() })?;
                let payload = self.desk.lent.take().expect("finished numerical writer retained its original payload");
                return Ok(self.desk.lend_complete(payload));
            }

            if context.should_yield() {
                return Ok(NumericalRun::Yield);
            }
            if self.terminal_writer.as_ref().is_none_or(|writer| !writer.is_initialized()) {
                if self.terminal_writer.is_none() { self.state.publication_stage = 0; self.state.publication_first = 0; self.state.publication_second = 0; self.terminal_page_cursor = 0; }
                if numerical_open_writer(&mut self.terminal_writer, JobPayloadStream::CommitOutput, context)? { self.state.publication_stage = 0; self.state.publication_first = 0; self.state.publication_second = 0; self.terminal_page_cursor = 0; }
                return Ok(NumericalRun::Yield);
            }
            let Some(writer) = self.terminal_writer.as_mut() else {
                return Ok(NumericalRun::Fault);
            };
            if writer.staged_page_len().is_none() && self.state.publication_stage < 4 {
                numerical_begin_page(writer, context)?;
                return Ok(NumericalRun::Yield);
            }
            let complete = Self::advance_preview_entry(&mut self.state, self.operation, writer, context)?;
            if !complete {
                return Ok(NumericalRun::Yield);
            }
            return Ok(NumericalRun::Yield);
        }
        context.set_stage(match self.state.work.stage {
            SubspaceStage::ReserveIteration => "fem.subspace.reserve-iteration",
            SubspaceStage::ApplyOperatorColumnRow => "fem.subspace.apply-operator-column-row",
            SubspaceStage::FactorForwardEntry => "fem.subspace.factor-forward-entry",
            SubspaceStage::FactorDiagonalEntry => "fem.subspace.factor-diagonal-entry",
            SubspaceStage::FactorBackwardEntry => "fem.subspace.factor-backward-entry",
            SubspaceStage::OrthogonalizePairElement => "fem.subspace.orthogonalize-pair-element",
            SubspaceStage::NormalizeColumnElement => "fem.subspace.normalize-column-element",
            SubspaceStage::ProjectedMatrixCellEntry => "fem.subspace.projected-matrix-cell-entry",
            SubspaceStage::JacobiFindPairCell => "fem.subspace.jacobi-find-pair-cell",
            SubspaceStage::JacobiRotateCell => "fem.subspace.jacobi-rotate-cell",
            SubspaceStage::JacobiConvergenceCell => "fem.subspace.jacobi-convergence-cell",
            SubspaceStage::ModeSortCompare => "fem.subspace.mode-sort-compare",
            SubspaceStage::ModePermuteElement => "fem.subspace.mode-permute-element",
            SubspaceStage::ResidualColumnRow => "fem.subspace.residual-column-row",
            SubspaceStage::ConvergenceMode => "fem.subspace.convergence-mode",
            SubspaceStage::PublishIteration => "fem.subspace.publish-iteration",
            SubspaceStage::NormInverseInitialize=>"fem.subspace.norm-inverse-initialize",
            SubspaceStage::NormInverseAccumulate=>"fem.subspace.norm-inverse-accumulate",
            SubspaceStage::NormRightRows=>"fem.subspace.norm-right-rows",
            SubspaceStage::ShiftOperatorColumnRow=>"fem.subspace.shift-operator-column-row",
            SubspaceStage::CertifyNonPositive=>"fem.subspace.certify-non-positive",
        });
        if context.should_yield() {
            return Ok(NumericalRun::Yield);
        }
        let arithmetic=!matches!(self.state.work.stage,SubspaceStage::ReserveIteration|SubspaceStage::PublishIteration);
        if arithmetic{
            let depth=match self.arithmetic_depth_demand(){Ok(depth)=>depth,Err(_)=>return Ok(NumericalRun::Fault)};
            let grant=context.retained_grant();
            if grant.maximum_depth<depth||grant.maximum_copy_bytes<2*size_of::<f64>(){return Ok(NumericalRun::Yield)}
        }
        let result = match self.state.work.stage {
            SubspaceStage::ReserveIteration => self.reserve_iteration_owner(context),
            SubspaceStage::ApplyOperatorColumnRow => {
                self.state.advance_apply_operator();
                Ok(())
            }
            SubspaceStage::FactorForwardEntry => {
                self.state.advance_factor_forward();
                Ok(())
            }
            SubspaceStage::FactorDiagonalEntry => {
                self.state.advance_factor_diagonal();
                Ok(())
            }
            SubspaceStage::FactorBackwardEntry => {
                self.state.advance_factor_backward();
                Ok(())
            }
            SubspaceStage::OrthogonalizePairElement => {
                self.state.advance_orthogonalize();
                Ok(())
            }
            SubspaceStage::NormalizeColumnElement => {
                self.state.advance_normalize()
            }
            SubspaceStage::ProjectedMatrixCellEntry => {
                self.state.advance_projected();
                Ok(())
            }
            SubspaceStage::JacobiFindPairCell => {
                self.state.advance_jacobi_pair();
                Ok(())
            }
            SubspaceStage::JacobiRotateCell => {
                self.state.advance_jacobi_rotation();
                Ok(())
            }
            SubspaceStage::JacobiConvergenceCell => {
                self.state.advance_jacobi_convergence();
                Ok(())
            }
            SubspaceStage::ModeSortCompare => {
                self.state.advance_mode_sort()
            }
            SubspaceStage::ModePermuteElement => {
                self.state.advance_mode_permute()
            }
            SubspaceStage::ResidualColumnRow => {
                self.state.advance_residual();
                Ok(())
            }
            SubspaceStage::ConvergenceMode => {
                self.state.advance_convergence();
                Ok(())
            }
            SubspaceStage::PublishIteration => self.publish_iteration(context),
            SubspaceStage::NormInverseInitialize=>self.state.advance_inverse_norm_initialize(),
            SubspaceStage::NormInverseAccumulate=>self.state.advance_inverse_norm_accumulate(),
            SubspaceStage::NormRightRows=>self.state.advance_right_norm(),
            SubspaceStage::ShiftOperatorColumnRow=>{self.state.advance_shift_operator();Ok(())},
            SubspaceStage::CertifyNonPositive=>self.state.advance_non_positive_certificate(),
        };
        if result.is_err() {
            return Ok(NumericalRun::Fault);
        }
        if arithmetic&&context.consume_retained(RetainedCloneProgress{copied_bytes:2*size_of::<f64>(),..Default::default()}).is_err(){return Ok(NumericalRun::Fault)}        if context.is_cancelled() {
            return Ok(NumericalRun::Cancelled);
        }
        Ok(NumericalRun::Yield)
    }



    fn rung_demand(&self)->Result<RetirementDemand,ValueError>{subspace_checkpoint_retirement_demands(&self.state)}

    fn close_frontier(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if let Some(demand) = self.desk.retirement_demands() {
            return demand.map(Some);
        }
        for slot in [&self.checkpoint_writer, &self.preview_writer, &self.terminal_writer] {
            if let Some(demand) = numerical_writer_demand(slot) {
                return demand.map(Some);
            }
        }
        Ok(None)
    }

    fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        match self.close_frontier()?{Some(demand)=>Ok(demand),None=>self.rung_demand()}
    }

    fn close_turn(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<InteractiveJobCloseStep, ValueError> {
        let grant = effect.grant();
        if let Some(step) = self.desk.close_step(effect) {
            return step;
        }
        if let Some(step) = numerical_writer_close(&mut self.checkpoint_writer, effect) {
            return step;
        }
        if let Some(step) = numerical_writer_close(&mut self.preview_writer, effect) {
            return step;
        }
        if let Some(step) = numerical_writer_close(&mut self.terminal_writer, effect) {
            return step;
        }
        let maximum_bytes = grant.maximum_release_bytes;
        let (mut complete, mut items, mut bytes) = self.close_retained_step(maximum_bytes);
        for _ in 1..SUBSPACE_CLOSE_RUNGS_PER_TURN {
            if complete || (items == 0 && bytes == 0) || bytes >= maximum_bytes { break; }
            let (next_complete, next_items, next_bytes) = self.close_retained_step(maximum_bytes - bytes);
            if next_items == 0 && next_bytes == 0 { break; }
            complete = next_complete;
            items = items.max(next_items);
            bytes += next_bytes;
        }
        Ok(numerical_ladder_turn((complete, items, bytes)))
    }
}

/// 🏃️ Most single-owner close rungs one subspace close turn runs back to back under the same release grant, so retiring a factor with tens of thousands of retained entries no longer costs one host turn per entry.
const SUBSPACE_CLOSE_RUNGS_PER_TURN: usize = 4096;

impl InteractiveJob for SubspaceIterationJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_plain(cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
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
        self.checkpoint_writer.is_none() && self.preview_writer.is_none() && self.terminal_writer.is_none() && self.desk.terminal_is_empty() && self.close_terminal_is_empty()
    }
}

impl NumericalStep for SubspaceIterationJob {
    fn step_plain<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.desk.retire_due(cx, self.operation) {
            self.desk.retire_delivered(cx)?;
            return Ok(None);
        }
        let run = match self.desk.take_pending() {
            Some(run) => run,
            None => run_turn(cx, |cx| self.run(cx))?,
        };
        Ok(self.desk.admit(cx, run)?)
    }
}

impl SubspaceIterationJob {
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
        self.close_turn(effect)?.admit(grant, self.terminal_is_empty())
    }
}

/// ❄️ Runs the shared mathematical state to its terminal under the interactive rules (iteration bound, subspace ceiling) and returns it, converged or not.
fn subspace_state(k_factor: &LdltFactor, b: &Csr, n: usize, p: usize, max_iter: usize, bounded: bool) -> SubspaceCheckpoint {
    let operation = Operation::new(semio_framework_job::OperationId(0), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), 0);
    let mut state = SubspaceCheckpoint::new(operation, k_factor.clone(), b.clone(), n, p, max_iter);
    assert!(!state.admission_fault, "subspace mathematical shape refused");
    for column in 0..n {
        assert!(state.k_factor.diagonal(column).is_some_and(|value| value.is_finite() && value > 0.0), "subspace elastic diagonal refused");
        for entry in 0..state.k_factor.column_entries_len(column).expect("subspace factor column") {
            let (row, value) = state.k_factor.column_entry(column, entry).expect("subspace factor entry");
            assert!(value.is_finite() && row as usize > column && (row as usize) < n, "subspace elastic column refused");
        }
    }
    let ceiling = subspace_column_ceiling(n, p);
    while !state.converged {
        let exhausted = state.iteration >= state.max_iter;
        let deficit = state.iteration > 0 && state.final_theta.len() < state.p && state.m < state.n;
        if (exhausted || deficit) && state.m < ceiling {
            state.m = state.m.saturating_mul(2).min(ceiling);
            state.iteration = 0;
            state.initialization_cursor = 0;
        } else if exhausted {
            if bounded { break; }
            panic!("subspace mathematical convergence exhausted");
        }
        state.advance_mathematical().expect("subspace mathematical transition refused");
    }
    state
}

/// ❄️ Finds generalized positive eigenpairs through the shared mathematical state without native authority.
pub fn subspace_iteration(k_factor: &LdltFactor, b: &Csr, n: usize, p: usize, max_iter: usize) -> EigenPairs {
    let state = subspace_state(k_factor, b, n, p, max_iter, false);
    EigenPairs { values: state.final_theta.iter().take(p).copied().collect(), vectors: (0..p.min(state.final_theta.len()).min(state.x.cols)).map(|column| mat_col(&state.x, column)).collect() }
}

/// 🧭️ The typed outcome the shared mathematical state reaches for `index` under the interactive bounds, the pure reference of what the mounted job reports.
pub fn subspace_outcome(k_factor: &LdltFactor, b: &Csr, n: usize, p: usize, max_iter: usize, index: usize, geometric: bool) -> EigenOutcome {
    subspace_state(k_factor, b, n, p, max_iter, true).outcome(index, geometric)
}
// #endregion 🔖️SubspaceIteration

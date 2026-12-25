//! 🚦️ Job run and interactive job: the bounded search loop run, the interactive job implementation with its close and the remaining job operations. See [`super`].

use super::*;

//#region 🧩️Job
impl<T: Topology + Clone> WfcJob<T> {
    /// ⏭️ Runs one bounded span of the search loop; a materialized payload is staged, never lent from here.
    pub(super) fn run(&mut self, context: &mut StepContext<'_>) -> WfcRun {
        loop {
            if context.stage() != self.state.stage.label() {
                context.set_stage(self.state.stage.label());
            }
            match self.state.stage {
                WfcStage::InitializeDomains => self.initialize_one(),
                WfcStage::FindMinimumEntropySlot => self.find_slot(),
                WfcStage::ChooseCandidate => self.choose_one(),
                WfcStage::PropagateCompatibilityEdge => self.propagate_one(),
                WfcStage::DetectContradiction => self.detect(),
                WfcStage::BacktrackTrailEntry => self.backtrack_one(),
                WfcStage::CommitSlot => {
                    if !(self.publish_intermediate && self.checkpoint_due() && self.begin_checkpoint(false).is_ok()) {
                        self.state.stage = WfcStage::FindMinimumEntropySlot;
                    }
                    if self.publish_intermediate {
                        self.preview_units = self.preview_units.max(PREVIEW_UNIT_INTERVAL);
                    }
                }
                WfcStage::MaterializeCheckpoint => {
                    let terminal = self.checkpoint_build.as_ref().expect("checkpoint build").terminal;
                    let checkpoint = self.checkpoint_one();
                    if !matches!(checkpoint, Ok(None)) {
                        self.checkpoint_build = None;
                        let bytes = checkpoint.ok().flatten();
                        if terminal {
                            self.final_checkpoint = bytes;
                            if let Err(code) = self.begin_commit() {
                                return self.stage_fault(code.as_bytes().to_vec());
                            }
                        } else {
                            self.state.stage = WfcStage::FindMinimumEntropySlot;
                            if let Some(bytes) = bytes {
                                self.publication = Some(Publication::new(PublicationKind::Checkpoint(self.state.observations), bytes, Vec::new()));
                                return WfcRun::Staged;
                            }
                        }
                    }
                }
                WfcStage::MaterializeCommit => {
                    let commit = match self.commit_one() {
                        Ok(commit) => commit,
                        Err(_) => return self.stage_fault(WFC_INTERNAL_ERROR.as_bytes().to_vec()),
                    };
                    if let Some(output) = commit {
                        self.state.stage = WfcStage::Complete;
                        self.publication = Some(Publication::new(PublicationKind::Commit, self.final_checkpoint.take().unwrap_or_default(), output));
                        return WfcRun::Staged;
                    }
                }
                WfcStage::Complete => {
                    if let Some(failure) = self.failure() {
                        return self.stage_fault(failure.kind.code().as_bytes().to_vec());
                    }
                    if !self.publish_intermediate || self.begin_checkpoint(true).is_err() {
                        if let Err(code) = self.begin_commit() {
                            return self.stage_fault(code.as_bytes().to_vec());
                        }
                    }
                }
            }
            context.consume_fuel(1);
            self.preview_units = self.preview_units.saturating_add(1);
            if context.is_cancelled() {
                return WfcRun::Cancelled;
            }
            let now_us = context.now_us();
            let spent = context.fuel_exhausted() || now_us.is_none_or(|now_us| now_us >= context.deadline_us());
            if let Some(now_ms) = now_us.map(|now_us| now_us / 1_000).filter(|now_ms| self.publish_intermediate && self.preview_stage() && self.preview_now(*now_ms, spent)) {
                return self.emit_preview(context, now_ms);
            }
            if spent {
                return WfcRun::Yield;
            }
        }
    }
}

impl<T: Topology + Clone + Send> WfcJob<T> {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    pub fn step_value<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) && !context.is_cancelled() && context.operation() == self.operation.operation && context.generation() == self.operation.generation {
            return self.retire_delivered_publication(context);
        }
        if context.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(context).map_err(Into::into);
        }
        if context.operation() != self.operation.operation || context.generation() != self.operation.generation {
            if self.publication.as_ref().is_some_and(|publication| !publication.is_fault()) {
                return self.retire_delivered_publication(context);
            }
            if self.publication.is_none() {
                self.stage_fault(WFC_JOB_SUPERSEDED.as_bytes().to_vec());
            }
        }
        if self.publication.is_some() {
            return self.drive_publication(context);
        }
        match self.run(context) {
            WfcRun::Yield | WfcRun::Staged => Ok(None),
            WfcRun::Cancelled => JobOutcomeBorrow::admit_cancelled(context).map_err(Into::into),
        }
    }
}

impl<T: Topology + Clone + Send> InteractiveJob for WfcJob<T> {
    fn step<'a>(&'a mut self,context:&mut semio_framework_job::StepContext<'_>,_return_claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            _ => self.publication.as_ref().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "wfc outcome has no staged publication"))?.borrow_outcome(descriptor),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        if self.publication.is_some() { return close_publication_step(&mut self.publication,cx); }
        semio_framework_job::close_original_granted_step(cx,|grant|{
            let work=1;
            let result=(|| {
            self.closing = true;
            let demand = match self.close_demands() {
                Ok(demand) => demand,
                Err(error) => return Err(error),
            };
            if self.terminal_is_empty() {
                return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
            }
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth {
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
            }
            let one = RetainedCloneProgress { copied_items: 1, ..Default::default() };
            if let Some(bytes) = self.final_checkpoint.take() {
                let released_bytes = bytes.capacity();
                drop(bytes);
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { released_bytes, ..one } });
            }
            macro_rules! pop_owner {
                ($owners:expr) => {
                    if $owners.pop().is_some() {
                        return Ok(InteractiveJobCloseStep::Pending { progress: one });
                    }
                };
            }
            if let Some(domains) = self.initial_domains.as_mut() {
                pop_owner!(domains);
                self.initial_domains = None;
                return Ok(InteractiveJobCloseStep::Pending { progress: one });
            }
            pop_owner!(self.fixed);
            pop_owner!(self.state.domains);
            pop_owner!(self.state.domain_counts);
            pop_owner!(self.state.domain_weight_sums);
            pop_owner!(self.state.domain_weighted_log_sums);
            if self.state.queue.pop_front().is_some() {
                return Ok(InteractiveJobCloseStep::Pending { progress: one });
            }
            pop_owner!(self.state.queued_marks);
            pop_owner!(self.state.trail);
            pop_owner!(self.state.decisions);
            pop_owner!(self.state.support);
            pop_owner!(self.state.propagation_wave);
            pop_owner!(self.state.backtrack_path);
            pop_owner!(self.state.observed);
            pop_owner!(self.state.scope);
            pop_owner!(self.state.scope_marks);
            pop_owner!(self.state.unreported);
            pop_owner!(self.state.unreported_marks);
            if self.state.entropy_heap.release_one() || self.checkpoint_build.take().is_some() || self.commit_build.take().is_some() || self.completed_commit.take().is_some() {
                return Ok(InteractiveJobCloseStep::Pending { progress: one });
            }
            Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() })
            })();
            semio_framework_value::RetainedWorkOutcome { result, work }
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing
            && self.publication.is_none()
            && self.initial_domains.is_none()
            && self.fixed.is_empty()
            && self.state.domains.is_empty()
            && self.state.domain_counts.is_empty()
            && self.state.domain_weight_sums.is_empty()
            && self.state.domain_weighted_log_sums.is_empty()
            && self.state.queue.is_empty()
            && self.state.queued_marks.is_empty()
            && self.state.trail.is_empty()
            && self.state.decisions.is_empty()
            && self.state.entropy_heap.is_empty()
            && self.state.support.is_empty()
            && self.state.propagation_wave.is_empty()
            && self.state.backtrack_path.is_empty()
            && self.state.observed.is_empty()
            && self.state.scope.is_empty()
            && self.state.scope_marks.is_empty()
            && self.state.unreported.is_empty()
            && self.state.unreported_marks.is_empty()
            && self.checkpoint_build.is_none()
            && self.final_checkpoint.is_none()
            && self.commit_build.is_none()
            && self.completed_commit.is_none()
    }
}

impl<T: Topology + Clone + Send> WfcJob<T> {
    /// 🤝️ Closes the lent payload turn by turn from the next step's own wallet before the search resumes.
    pub(super) fn retire_delivered_publication<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        close_publication_step(&mut self.publication,context)?;
        Ok(None)
    }

    pub(super) fn drive_publication<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        self.publication.as_mut().expect("a staged wfc publication").poll(context)
    }

    /// 📏️ Quotes the next close turn: the staged publication, the final checkpoint bytes, or one popped owner.
    pub(super) fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        if self.publication.is_some() {
            return publication_retirement_demands(&self.publication);
        }
        if let Some(bytes) = self.final_checkpoint.as_ref() {
            return Ok(RetirementDemand { release_bytes: bytes.capacity(), depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { depth: usize::from(!self.terminal_is_empty()), ..Default::default() })
    }
}
//#endregion 🧩️Job

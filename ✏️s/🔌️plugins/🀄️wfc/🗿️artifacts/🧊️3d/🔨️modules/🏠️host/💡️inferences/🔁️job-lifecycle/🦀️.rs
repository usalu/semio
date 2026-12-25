//! 🔁️ Job lifecycle of the WFC 3D inference: the checkpoint, progress and publication members and the `InteractiveJob` implementation. See [`super`].

use super::*;

impl Wfc3dInferenceJob {
    /// ⏭️ Consumes the child's end: its commit is taken, its sealed state payload stays lent from the child until close.
    fn finish_child(&mut self, context: &mut semio_framework_job::StepContext<'_>, _end: InferenceChildEnd) -> Wfc3dInferenceJobRun {
        self.child_commit = self.child.as_mut().expect("WFC child").take_completed_commit();
        self.cursor = 0;
        self.stage = Wfc3dInferenceStage::MapCommit;
        self.announce_stage(context)
    }

    /// ⏭️ Runs the bounded compile, map and encode spans; a child or restore turn is requested, never taken here.
    pub(crate) fn run(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Wfc3dInferenceJobRun {
        loop {
            context.set_stage(match self.stage {
                Wfc3dInferenceStage::Tiles => "wfc3d.infer.tiles",
                Wfc3dInferenceStage::Relations => "wfc3d.infer.relations",
                Wfc3dInferenceStage::Rules => "wfc3d.infer.rules",
                Wfc3dInferenceStage::Model => "wfc3d.infer.model",
                Wfc3dInferenceStage::Compile => "wfc3d.infer.compile",
                Wfc3dInferenceStage::Slots => "wfc3d.infer.slots",
                Wfc3dInferenceStage::Edges => "wfc3d.infer.edges",
                Wfc3dInferenceStage::Topology => "wfc3d.infer.topology",
                Wfc3dInferenceStage::Fixed => "wfc3d.infer.fixed",
                Wfc3dInferenceStage::Restore => "wfc3d.infer.restore",
                Wfc3dInferenceStage::Solve => "wfc3d.infer.solve",
                Wfc3dInferenceStage::MapCommit => "wfc3d.infer.map-commit",
                Wfc3dInferenceStage::EncodeCommit => "wfc3d.infer.encode-commit",
                Wfc3dInferenceStage::Complete => "wfc3d.infer.complete",
            });
            match self.stage {
                Wfc3dInferenceStage::Tiles
                | Wfc3dInferenceStage::Relations
                | Wfc3dInferenceStage::Rules
                | Wfc3dInferenceStage::Model
                | Wfc3dInferenceStage::Compile
                | Wfc3dInferenceStage::Slots
                | Wfc3dInferenceStage::Edges
                | Wfc3dInferenceStage::Topology
                | Wfc3dInferenceStage::Fixed => {
                    if let Err(error) = self.advance_compile() {
                        return self.stage_fault(error.into_bytes());
                    }
                }
                Wfc3dInferenceStage::Restore => {
                    if let Some(refusal) = self.restore.as_ref().and_then(|restore| restore.refusal()) {
                        self.restore_refusal = Some(refusal);
                        if let Some(restore) = self.restore.as_mut() { restore.begin_close(); }
                        if let Err(error) = self.start_child() {
                            return self.stage_fault(error.into_bytes());
                        }
                        return self.announce_stage(context);
                    }
                    if self.restore_done {
                        let child = self.restore.as_mut().expect("restore job").take_job();
                        self.child = child.map(|child| self.publishing(child));
                        if let Some(restore) = self.restore.as_mut() { restore.begin_close(); }
                        self.restore_done = false;
                        self.model = None;
                        self.topology = None;
                        self.fixed.clear();
                        self.stage = Wfc3dInferenceStage::Solve;
                        return self.announce_stage(context);
                    }
                    return Wfc3dInferenceJobRun::StepRestore;
                }
                Wfc3dInferenceStage::Solve => {
                    let Some(end) = self.child_end.take() else {
                        return Wfc3dInferenceJobRun::StepChild;
                    };
                    return self.finish_child(context, end);
                }
                Wfc3dInferenceStage::MapCommit => {
                    if let Err(error) = self.map_one() {
                        return self.stage_fault(error.into_bytes());
                    }
                }
                Wfc3dInferenceStage::EncodeCommit => return Wfc3dInferenceJobRun::StepOutput,
                Wfc3dInferenceStage::Complete => unreachable!("complete returns immediately"),
            }
            context.consume_fuel(1);
            self.preview_units = self.preview_units.saturating_add(1);
            if context.is_cancelled() {
                return Wfc3dInferenceJobRun::Cancelled;
            }
            if context.now_us().is_some_and(|now_us| self.preview_due(now_us / 1_000, context.should_yield())) {
                return self.stage_preview(context);
            }
            if context.should_yield() {
                return Wfc3dInferenceJobRun::Yield;
            }
        }
    }

    /// 🤝️ Closes the lent preview or fault turn by turn from the next step's own wallet.
    fn retire_delivered<'a>(&'a mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        semio_s_plugin_wfc_engine::job::close_publication_step(&mut self.publication, context)?;
        Ok(None)
    }

    /// 📏️ Quotes the next close turn in the order the ladder spends them.
    fn close_demands(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let nested = |mut demand: semio_framework_value::RetirementDemand| -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "inference close depth overflow"))?;
            Ok(demand)
        };
        if self.publication.is_some() { return semio_s_plugin_wfc_engine::job::publication_retirement_demands(&self.publication); }
        if let Some(output) = self.output.as_ref() {
            return if output.terminal_is_empty() { Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }) } else { nested(output.retirement_demands()?) };
        }
        if let Some(payload) = self.output_payload.as_ref() {
            return if payload.terminal_is_empty() { Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }) } else { nested(payload.retirement_demands()?) };
        }
        if let Some(restore) = self.restore.as_ref() {
            if restore.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }); }
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: restore.next_close_copy_byte_demand()?, capacity_bytes: restore.next_close_capacity_byte_demand(0)?, release_bytes: restore.next_close_release_byte_demand()?, depth: restore.next_close_depth_demand()?.saturating_add(1) });
        }
        if let Some(child) = self.child.as_ref() {
            if child.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }); }
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: child.next_close_copy_byte_demand()?, capacity_bytes: child.next_close_capacity_byte_demand(0)?, release_bytes: child.next_close_release_byte_demand()?, depth: child.next_close_depth_demand()?.saturating_add(1) });
        }
        if let Some(chunk) = self.output_chunk.as_ref() { return Ok(semio_framework_value::RetirementDemand { release_bytes: chunk.capacity(), depth: 1, ..Default::default() }); }
        Ok(semio_framework_value::RetirementDemand::default())
    }
}

impl Wfc3dInferenceJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    pub(super) fn step_value<'a>(&'a mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::JobOutcomeBorrow;
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
            return self.retire_delivered(context);
        }
        if context.is_cancelled() || (self.closing && self.restore.is_none() && self.child.is_none()) {
            return Ok(JobOutcomeBorrow::admit_cancelled(context)?);
        }
        if context.operation() != self.operation.operation || context.generation() != self.operation.generation {
            self.stage_fault(b"stale-wfc3d-inference-operation".to_vec());
        }
        if self.publication.is_some() {
            self.lent = Wfc3dInferenceJobLent::Own;
            return self.publication.as_mut().expect("a staged inference publication").poll(context);
        }
        if self.output_payload.is_some() {
            return Ok(JobOutcomeBorrow::admit_complete(context, self.child.as_ref().and_then(|child| child.commit_state()), self.output_payload.as_ref())?);
        }
        match self.run(context) {
            Wfc3dInferenceJobRun::Yield | Wfc3dInferenceJobRun::Staged => Ok(None),
            Wfc3dInferenceJobRun::Cancelled => Ok(JobOutcomeBorrow::admit_cancelled(context)?),
            Wfc3dInferenceJobRun::StepRestore => {
                let result = self.restore.as_mut().expect("restore job").step_value(context)?;
                if matches!(result, Some(JobOutcomeBorrow::Complete { .. })) {
                    self.restore_done = true;
                    return Ok(None);
                }
                self.lent = Wfc3dInferenceJobLent::Restore;
                Ok(result)
            }
            Wfc3dInferenceJobRun::StepOutput => { self.encode_turn(context)?; Ok(None) }
            Wfc3dInferenceJobRun::StepChild => {
                let result = self.child.as_mut().expect("WFC child").step_value(context)?;
                let end = if matches!(result, Some(JobOutcomeBorrow::Complete { .. })) {
                    Some(InferenceChildEnd::Complete)
                } else {
                    None
                };
                if let Some(end) = end {
                    self.child_end = Some(end);
                    return Ok(None);
                }
                self.lent = Wfc3dInferenceJobLent::Child;
                Ok(result)
            }
        }
    }
}

/// 🪙️ Runs one payload close turn inside one actual original effect and charges its performed work to the job turn.
fn close_effect<E: Into<semio_framework_job::OriginalTurnPrimary>>(
    cx: &mut semio_framework_job::StepContext<'_>,
    grant: semio_framework_job::RetainedCloneGrant,
    run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneStep, E>,
) -> Result<semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_job::OriginalTurnFailure> {
    match cx.with_original_effect(grant, |_, effect| run(effect)) {
        Ok(Some((turn, performed))) => {
            cx.consume_work(performed);
            semio_framework_job::receive_original_retained_work(cx, semio_framework_value::RetainedWorkOutcome { result: turn.result, work: 0 })
        }
        Ok(None) => Ok(semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default::default())),
        Err(error) => Err(semio_framework_job::OriginalTurnFailure::debit_original(error, cx)),
    }
}

impl InteractiveJob for Wfc3dInferenceJob {
    fn step<'a>(&'a mut self, context:&mut semio_framework_job::StepContext<'_>, _claim:&mut semio_framework_job::OriginalJobReturnClaim)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
        use semio_framework_job::JobOutcomeKind;
        let absent = || semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "inference outcome has no retained owner");
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(self.child.as_ref().and_then(|child| child.commit_state()), self.output_payload.as_ref()),
            _ => match self.lent {
                Wfc3dInferenceJobLent::Own => self.publication.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
                Wfc3dInferenceJobLent::Restore => self.restore.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
                Wfc3dInferenceJobLent::Child => self.child.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
            },
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(restore) = self.restore.as_mut() {
            restore.begin_close();
        }
        if let Some(child) = self.child.as_mut() {
            child.begin_close();
        }
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::close_original_nested_step(cx,|cx,grant|{
            use semio_framework_job::{InteractiveJobCloseStep, RetainedCloneProgress};
            let demand = match self.close_demands() {
                Ok(demand) => demand,
                Err(error) => return Err(semio_framework_job::OriginalTurnFailure::debit_original(error,cx)),
            };
            if self.terminal_is_empty() {
                return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
            }
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth {
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
            }
            let one = RetainedCloneProgress { copied_items: 1, ..Default::default() };
            let child_grant = semio_framework_job::RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
            if self.publication.is_some() {
                let step = semio_s_plugin_wfc_engine::job::close_publication_step(&mut self.publication, cx)?;
                return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
            }
            if let Some(output) = self.output.as_mut() {
                if output.terminal_is_empty() {
                    cx.consume_fuel(1);
                    self.output = None;
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let step = close_effect(cx, child_grant, |effect| output.close_step(effect))?;
                return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
            }
            if let Some(payload) = self.output_payload.as_mut() {
                if payload.terminal_is_empty() {
                    cx.consume_fuel(1);
                    self.output_payload = None;
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let step = close_effect(cx, child_grant, |effect| payload.close_step(effect))?;
                return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
            }
            if let Some(restore) = self.restore.as_mut() {
                if restore.terminal_is_empty() {
                    cx.consume_fuel(1);
                    self.restore = None;
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let step = cx.with_retained_loan(child_grant, |same| restore.close_step(same))?;
                return Ok(match step {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    step => step,
                });
            }
            if let Some(child) = self.child.as_mut() {
                if child.terminal_is_empty() {
                    cx.consume_fuel(1);
                    self.child = None;
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let step = cx.with_retained_loan(child_grant, |same| child.close_step(same))?;
                return Ok(match step {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    step => step,
                });
            }
            if let Some(chunk) = self.output_chunk.take() {
                let released_bytes = chunk.capacity(); cx.consume_fuel(1); drop(chunk);
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { released_bytes, ..one } });
            }
            Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() })
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.depth)
    }

    /// 🚪️ Ownership ONLY — deliberately NOT gated on a closing flag: the retained session calls `begin_close`
    /// itself, and a flag-gated predicate would spin its own close ladder forever.
    fn terminal_is_empty(&self) -> bool {
        self.publication.is_none() && self.output.is_none() && self.output_payload.is_none() && self.restore.is_none() && self.child.is_none() && self.output_chunk.is_none()
    }
}

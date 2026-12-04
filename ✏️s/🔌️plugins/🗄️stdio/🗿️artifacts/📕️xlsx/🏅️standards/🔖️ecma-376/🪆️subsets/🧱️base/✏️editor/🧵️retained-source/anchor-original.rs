//! 🧷 Runs the funded worksheet insertion staging under its originating Store turn.
use super::{OriginalWorksheetRead,anchor_staging::ArrayAnchorStaging,effect::run_work,insertion_revision::{InsertionRevisionTarget,birth::InsertionFutureBirth}};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{close_original_source_effect_step,InteractiveJobCloseStep,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    array_anchor::ArrayAnchorParts,revision::{RevisionPollTurn,XmlNode},
};
use std::{mem::size_of,sync::{Arc,Mutex}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;

/// 🎟 Keeps an authenticated placement and its resident assembly slot across Store work turns.
#[derive(Default)]
pub struct OriginalAnchorStaging {
    target: Option<InsertionRevisionTarget>,
    staging: ArrayAnchorStaging,
    settled: bool,
}

impl OriginalAnchorStaging {
    /// 📏 Quotes retention of the authenticated target before assembly starts.
    pub fn receive_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<InsertionRevisionTarget>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 📥 Admits the target chosen by the completed original worksheet preview.
    pub fn receive(&mut self, target: &InsertionRevisionTarget, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.target.is_some() || !target.assembly_issuer(read, cx) || !read.current() {
            return Err(ValueError::invariant("anchor staging requires its current original insertion target").into());
        }
        let demand = Self::receive_demand();
        let complete = run_work(cx, demand, |effect| {
            let result = (|| {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.target = Some(*target);
                self.settled = false;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
                }))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        self.settled = complete;
        Ok(complete)
    }

    /// 🎫 Reports whether the original target has been admitted.
    pub fn is_admitted(&self) -> bool { self.target.is_some() }

    /// 🧱 Reports whether the assembly cursor holds the input or staged XML.
    pub fn has_started(&self) -> bool { self.staging.has_started() }

    /// 📐 Quotes the next assembly action or reports that the original node is staged.
    pub fn demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        let target = self.target.as_ref().ok_or_else(missing)?;
        self.staging.demand(target.assembly_site()).map(|slot| slot.map(|mut demand| {
            demand.copy_bytes += size_of::<bool>();
            demand
        }))
    }

    /// ⏭ Performs one paid forward action under the original worksheet read.
    pub fn advance(&mut self, read: &OriginalWorksheetRead, parts: &mut Option<ArrayAnchorParts>, row: &mut Option<XmlNode>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let target = self.target.as_ref().ok_or_else(missing)?;
        if !self.settled || !target.assembly_issuer(read, cx) || !read.current() || cx.original_retirement_active() {
            return Err(ValueError::invariant("anchor assembly requires its current original issuer").into());
        }
        let Some(demand) = self.demand()? else { return Ok(true); };
        let site = target.assembly_site();
        run_work(cx, demand, |effect| {
            let mut turn = self.staging.advance(site, parts, row, effect);
            if turn.work != 0 {
                self.settled = false;
                match &mut turn.result {
                    Ok(RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) =>
                        progress.copied_bytes += size_of::<bool>(),
                    Err(error) => {
                        let mut progress = error.retained_progress();
                        progress.copied_bytes += size_of::<bool>();
                        *error = std::mem::replace(error, missing()).with_retained_progress(progress);
                    }
                }
            }
            turn
        })?;
        self.settled = true;
        Ok(self.demand()?.is_none())
    }

    /// 🔎 Borrows only the immutable, fully staged original node.
    pub fn staged_node(&self) -> Option<&XmlNode> {
        if self.settled && self.demand().ok()?.is_none() { self.staging.staged_node() } else { None }
    }

    /// 📤 Transfers the staged node only through the revision worker's original owner checks.
    pub fn advance_revision_birth(
        &mut self,birth:&mut InsertionFutureBirth,target:&mut Option<InsertionRevisionTarget>,
        read:&mut Option<OriginalWorksheetRead>,control:&mut Option<Arc<Mutex<RevisionPollTurn>>>,
        generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>,
    )->Result<bool,OriginalTurnFailure>{
        if birth.is_published(){
            return birth.publish(target,read,self.boxed_slot(),control,generation,revision,owner,cx);
        }
        if !self.settled || self.target.as_ref()!=target.as_ref() || self.demand()?.is_some(){
            return Err(ValueError::invariant("insertion revision requires its original completed anchor").into());
        }
        let node=self.boxed_slot();
        if birth.is_vacant(){birth.publish(target,read,node,control,generation,revision,owner,cx)}
        else{birth.allocate(target,read,node,control,generation,revision,owner,cx)?;Ok(false)}
    }

    pub(super) fn boxed_slot(&mut self) -> &mut Option<Box<Option<XmlNode>>> { self.staging.boxed_slot() }

    pub(super) fn returns_original_box(&self, target: &InsertionRevisionTarget, node: &Option<XmlNode>) -> bool {
        self.target.as_ref() == Some(target) && self.staging.returns_original_box(node)
    }

    /// 📉 Quotes the next reverse action or original target-slot retirement.
    pub fn close_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        Ok(self.staging.close_demand()?.or_else(|| self.target.map(|_| Self::receive_demand())))
    }

    /// ♻️ Returns one component under the original issuer, even after its generation expires.
    pub fn close(&mut self, read: &OriginalWorksheetRead, parts: &mut Option<ArrayAnchorParts>, row: &mut Option<XmlNode>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let Some(demand) = self.close_demand()? else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); };
        let target = self.target.as_ref().ok_or_else(missing)?;
        if !cx.original_retirement_active() || !target.assembly_issuer(read, cx) {
            return Err(ValueError::invariant("anchor staging close requires its original issuer").into());
        }
        let close_stage = self.staging.close_demand()?.is_some();
        close_original_source_effect_step(cx, demand, |effect| {
            let turn = if close_stage {
                self.staging.close(parts, row, effect)
            } else {
                let result = (|| {
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.target = None;
                    self.settled = false;
                    Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                        copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
                    }))
                })();
                RetainedWorkOutcome { result, work: effect.performed_work() }
            };
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result, work: turn.work })
        })
    }
}

fn missing() -> ValueError { ValueError::invariant("original anchor staging has no admitted target") }

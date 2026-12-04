//! 🧵 Stages the authored fields of a retained relationship edit.

use super::super::{relationship_authored::{authored_relationship_quote, project_authored_relationship, OpcRelationshipRowDraft, OpcStagedRelationshipRow}, relationship_growth::OpcRelationshipGrowth, relationship_insert::OpcRelationshipInsert, relationship_modify::OpcRelationshipModify, relationship_post::OpcRelationshipPostCheck, relationship_preflight::{OpcRelationshipPreflight, OpcRelationshipPreflightSource}};
use super::{changed, granted, progress, PhysicalEdit};
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::RetainedCloneRef};
use semio_s_artifact_stdio_zip_opc::opc::OpcRelationshipOwners;

#[derive(Default)]
pub(super) struct AuthoredPlan {
    draft: Option<OpcRelationshipRowDraft>,
    staged: Option<OpcStagedRelationshipRow>,
    growth: Option<OpcRelationshipGrowth>,
    rebound: bool,
}

enum Action {
    ReceiveDraft,
    CopyDraft,
    TakeDraft,
    BeginGrowth,
    Grow,
    Rebind,
    BeginInsert,
    BeginModify,
}

impl AuthoredPlan {
    pub fn empty(&self) -> bool { self.draft.is_none() && self.staged.is_none() && self.growth.is_none() && !self.rebound }

    fn next(&self, verification: &OpcRelationshipPostCheck) -> Result<Action, ValueError> {
        if self.staged.is_none() {
            return Ok(match &self.draft {
                None => Action::ReceiveDraft,
                Some(draft) if draft.ready() => Action::TakeDraft,
                Some(_) => Action::CopyDraft,
            });
        }
        use super::super::relationship_preflight::OpcRelationshipRowEdit;
        Ok(match verification.selection_ready()?.edit {
            OpcRelationshipRowEdit::Modify(_) => Action::BeginModify,
            OpcRelationshipRowEdit::Insert(_) => match &self.growth {
                Some(growth) if !growth.installed() => Action::Grow,
                Some(_) if !self.rebound => Action::Rebind,
                None if verification.insertion_requires_growth()? => Action::BeginGrowth,
                _ => Action::BeginInsert,
            },
            _ => return Err(changed()),
        })
    }

    pub fn quote<D: OpcRelationshipPreflightSource>(&self, verification: &OpcRelationshipPostCheck) -> Result<(RetirementDemand, u64), ValueError> {
        let local = match self.next(verification)? {
            Action::ReceiveDraft | Action::TakeDraft => (OpcRelationshipRowDraft::custody_demand(), 1),
            Action::CopyDraft => self.draft.as_ref().ok_or_else(changed)?.next_quote()?,
            Action::BeginGrowth => return Ok((OpcRelationshipGrowth::birth_demand(), 1)),
            Action::Grow => return self.growth.as_ref().ok_or_else(changed)?.quote(),
            Action::Rebind => return Ok((rebind_demand(), 1)),
            Action::BeginInsert => (OpcRelationshipInsert::birth_demand(), 1),
            Action::BeginModify => (OpcRelationshipModify::birth_demand(), 1),
        };
        sum_quote(authored_relationship_quote::<D>()?, local)
    }

    pub fn advance<D: OpcRelationshipPreflightSource>(
        &mut self, verification: &mut OpcRelationshipPostCheck, scan: &OpcRelationshipPreflight,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &mut OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<PhysicalEdit>, RetainedCloneStep), ValueError> {
        let action = self.next(verification)?;
        match action {
            Action::BeginGrowth => {
                let step = OpcRelationshipGrowth::begin(verification, scan, diff, before, post, &mut self.growth, effect)?;
                return Ok((None, RetainedCloneStep::Progress(step.progress())));
            }
            Action::Grow => {
                let step = self.growth.as_mut().ok_or_else(changed)?.advance(post, effect)?;
                return Ok((None, RetainedCloneStep::Progress(step.progress())));
            }
            Action::Rebind => {
                let demand = rebind_demand();
                if !granted(effect, demand, 1, 1)? { return Ok((None, RetainedCloneStep::Progress(Default::default()))); }
                let bound = verification.rebind_growth(self.growth.as_ref().ok_or_else(changed)?, post, effect)?;
                if bound.is_some() { self.rebound = true; }
                return Ok((None, RetainedCloneStep::Progress(bound.map_or_else(Default::default, |_| progress(demand)))));
            }
            _ => {}
        }

        let Some((source, projection)) = project_authored_relationship(scan, diff, before, effect).result? else {
            return Ok((None, RetainedCloneStep::Progress(Default::default())));
        };
        let report_error = |error: ValueError| {
            let paid = joined_progress(projection, error.retained_progress());
            error.with_retained_progress(paid)
        };
        let (owner, paid) = match action {
            Action::ReceiveDraft => (None, OpcRelationshipRowDraft::receive(&source, &mut self.draft, effect).map_err(report_error)?.progress()),
            Action::CopyDraft => (None, self.draft.as_mut().ok_or_else(changed)?.advance(&source, effect).map_err(report_error)?.progress()),
            Action::TakeDraft => (None, OpcRelationshipRowDraft::take(&mut self.draft, &source, &mut self.staged, effect).map_err(report_error)?.progress()),
            Action::BeginInsert => {
                let mut output = None;
                let step = OpcRelationshipInsert::begin(verification, scan, diff, before, &source, post, &mut self.staged, &mut output, effect).map_err(report_error)?;
                (output.map(PhysicalEdit::Insert), step.progress())
            }
            Action::BeginModify => {
                let owner = OpcRelationshipModify::begin(scan, verification, diff, before, post, &source, &mut self.staged, effect)
                    .result.map_err(report_error)?;
                let admission = if owner.is_some() { progress(OpcRelationshipModify::birth_demand()) } else { Default::default() };
                (owner.map(PhysicalEdit::Modify), admission)
            }
            _ => return Err(changed()),
        };
        Ok((owner, RetainedCloneStep::Progress(joined_progress(projection, paid))))
    }

    pub fn close_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if let Some(draft) = &self.draft { return Ok(Some(draft.close_quote()?.0)); }
        if let Some(staged) = &self.staged { return staged.close_quote().map(Some); }
        if let Some(growth) = &self.growth {
            let (demand, work) = growth.discard_quote()?;
            return Ok((work != 0).then_some(demand));
        }
        Ok(None)
    }

    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let step = if self.draft.is_some() { OpcRelationshipRowDraft::close(&mut self.draft, effect)? }
        else if self.staged.is_some() { OpcStagedRelationshipRow::close(&mut self.staged, effect)? }
        else { self.growth.as_mut().ok_or_else(changed)?.discard(effect)? };
        Ok(RetainedCloneStep::Progress(step.progress()))
    }
}

fn rebind_demand() -> RetirementDemand {
    let mut demand = OpcRelationshipPostCheck::rebind_demand();
    demand.copy_bytes += size_of::<bool>();
    demand
}

fn joined_progress(a: RetainedCloneProgress, b: RetainedCloneProgress) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: a.copied_items.max(b.copied_items).min(1), ..a.saturating_add(b) }
}

fn sum_quote(a: (RetirementDemand, u64), b: (RetirementDemand, u64)) -> Result<(RetirementDemand, u64), ValueError> {
    Ok((RetirementDemand {
        copy_bytes: a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(changed)?,
        capacity_bytes: a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(changed)?,
        release_bytes: a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(changed)?,
        depth: a.0.depth.max(b.0.depth),
    }, a.1.checked_add(b.1).ok_or_else(changed)?))
}

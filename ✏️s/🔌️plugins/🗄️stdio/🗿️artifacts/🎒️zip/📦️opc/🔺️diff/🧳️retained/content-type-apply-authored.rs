//! 🧵 Stages a bounded authored tuple and the capacity needed for its private Post.

use super::super::{OpcContentTypes, content_type_edit::OpcContentTypePhysicalEdit, content_type_growth::OpcContentTypeGrowth, content_type_post::OpcContentTypePostCheck, content_type_projection::{authored_content_type_quote, project_authored_content_type}, content_type_row::{OpcContentTypeRowDraft, OpcStagedContentTypeRow}, retained_content_type::{OpcContentTypeIndexEdit, OpcContentTypePreflight, OpcContentTypePreflightSource}};
use super::{changed, granted, progress};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::RetainedCloneRef};
use std::mem::size_of;

#[derive(Default)]
pub(super) struct AuthoredPlan {
    draft: Option<OpcContentTypeRowDraft>,
    staged: Option<OpcStagedContentTypeRow>,
    growth: Option<OpcContentTypeGrowth>,
    rebound: bool,
    pub(super) edit: Option<OpcContentTypePhysicalEdit>,
}

enum Action {
    ReceiveDraft,
    CopyDraft,
    TakeDraft,
    BeginGrowth,
    Grow,
    Rebind,
    BeginEdit,
}

impl AuthoredPlan {
    fn next(&self, check: &OpcContentTypePostCheck, post: &OpcContentTypes) -> Result<Action, ValueError> {
        if self.staged.is_none() {
            return Ok(match &self.draft {
                None => Action::ReceiveDraft,
                Some(draft) if draft.ready() => Action::TakeDraft,
                Some(_) => Action::CopyDraft,
            });
        }
        let (list, edit) = check.selection_ready()?;
        Ok(match &self.growth {
            Some(growth) if !growth.installed() => Action::Grow,
            Some(_) if !self.rebound => Action::Rebind,
            None if matches!(edit, OpcContentTypeIndexEdit::Insert(_))
                && OpcContentTypePhysicalEdit::insertion_needs_capacity(post, list) => Action::BeginGrowth,
            _ => Action::BeginEdit,
        })
    }

    pub(super) fn quote<D: OpcContentTypePreflightSource>(&self, check: &OpcContentTypePostCheck, post: &OpcContentTypes) -> Result<(RetirementDemand, u64), ValueError> {
        let local = match self.next(check, post)? {
            Action::Grow => return self.growth.as_ref().ok_or_else(changed)?.quote(),
            Action::Rebind => return Ok((rebind_demand(), 1)),
            Action::BeginGrowth => return Ok((OpcContentTypeGrowth::birth_demand(), 1)),
            Action::ReceiveDraft | Action::TakeDraft => (OpcContentTypeRowDraft::custody_demand(), 1),
            Action::CopyDraft => self.draft.as_ref().ok_or_else(changed)?.next_quote()?,
            Action::BeginEdit => (OpcContentTypePhysicalEdit::birth_demand(), 1),
        };
        sum_quote(authored_content_type_quote::<D>()?, local)
    }

    pub(super) fn advance<D: OpcContentTypePreflightSource>(
        &mut self, check: &mut OpcContentTypePostCheck, scan: &OpcContentTypePreflight,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &mut OpcContentTypes, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let action = self.next(check, post)?;
        match action {
            Action::BeginGrowth => {
                let step = OpcContentTypeGrowth::begin(check, scan, diff, before, post, &mut self.growth, effect)?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            Action::Grow => {
                let step = self.growth.as_mut().ok_or_else(changed)?.advance(post, effect)?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            Action::Rebind => {
                let demand = rebind_demand();
                if !granted(effect, demand, 1, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let rebound = check.rebind_growth(self.growth.as_ref().ok_or_else(changed)?, post, effect)?;
                if rebound.is_some() { self.rebound = true; }
                return Ok(RetainedCloneStep::Progress(rebound.map_or_else(Default::default, |_| progress(demand))));
            }
            _ => {}
        }

        let projected = project_authored_content_type(scan, diff, before, effect).result?;
        let Some((source, projection)) = projected else { return Ok(RetainedCloneStep::Progress(Default::default())); };
        let local = match action {
            Action::ReceiveDraft => OpcContentTypeRowDraft::receive(&source, &mut self.draft, effect),
            Action::CopyDraft => self.draft.as_mut().ok_or_else(changed)?.advance(&source, effect),
            Action::TakeDraft => OpcContentTypeRowDraft::take(&mut self.draft, &source, &mut self.staged, effect),
            Action::BeginEdit => OpcContentTypePhysicalEdit::begin(check, scan, diff, before, &source, post, &mut self.staged, &mut self.edit, effect),
            _ => return Err(changed()),
        };
        let local = local.map_err(|error| {
            let paid = joined_progress(projection, error.retained_progress());
            error.with_retained_progress(paid)
        })?;
        Ok(RetainedCloneStep::Progress(joined_progress(projection, local.progress())))
    }

    pub(super) fn empty(&self) -> bool {
        self.draft.is_none() && self.staged.is_none() && self.growth.is_none() && self.edit.is_none() && !self.rebound
    }

    pub(super) fn release_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if let Some(draft) = &self.draft {
            return Ok(Some(if draft.is_closing() { draft.close_quote()?.0 } else { draft_start_close() }));
        }
        if let Some(staged) = &self.staged { return staged.close_quote().map(Some); }
        if let Some(edit) = &self.edit {
            let (demand, work) = edit.release_demand()?;
            if work != 0 { return Ok(Some(demand)); }
        }
        if let Some(growth) = &self.growth {
            let (demand, work) = growth.discard_quote()?;
            return Ok((work != 0).then_some(demand));
        }
        Ok(None)
    }

    pub(super) fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let step = if let Some(draft) = &mut self.draft {
            if draft.is_closing() { OpcContentTypeRowDraft::close(&mut self.draft, effect)? }
            else { draft.begin_close(effect)? }
        } else if self.staged.is_some() {
            OpcStagedContentTypeRow::close(&mut self.staged, effect)?
        } else if self.edit.as_ref().is_some_and(|edit| edit.release_demand().is_ok_and(|(_, work)| work != 0)) {
            self.edit.as_mut().ok_or_else(changed)?.release(effect)?
        } else {
            self.growth.as_mut().ok_or_else(changed)?.discard(effect)?
        };
        Ok(RetainedCloneStep::Progress(step.progress()))
    }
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
        ..Default::default()
    }, a.1.checked_add(b.1).ok_or_else(changed)?))
}

fn rebind_demand() -> RetirementDemand {
    let mut demand = OpcContentTypePostCheck::rebind_demand();
    demand.copy_bytes += size_of::<bool>();
    demand
}

fn draft_start_close() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }
}

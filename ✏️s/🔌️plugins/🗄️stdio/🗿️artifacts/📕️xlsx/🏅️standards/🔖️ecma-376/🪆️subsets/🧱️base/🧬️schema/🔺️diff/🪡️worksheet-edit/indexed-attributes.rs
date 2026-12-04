//! 🧵 Applies the successor attribute patch within a private indexed worksheet candidate.
use crate::{
    authored_insertion::compound_anchor::{BoundCompoundWorksheetAnchor, BoundCompoundWorksheetCell},
    indexed_insertion::{IndexedRetirementChild, WorksheetIndexedCommit, WorksheetIndexedRetirement},
    retained_attributes::{RetainedXmlAttributeAction, RetainedXmlAttributeEdit},
};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits},
};
use semio_framework_value_edit::{IndexedCollectionCommit, IndexedEditKind, IndexedEditPlan, IndexedEditShape, IndexedEditStep};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
use std::mem::{ManuallyDrop, size_of};

/// 🛡 Owns a private candidate attribute vector until it is handed back under the original Source.
pub struct WorksheetIndexedAttributes {
    issuer: OriginalSourceTurnIssuerIdentity,
    target: usize,
    successor: usize,
    original: (u64, usize, usize, usize),
    diff: (u64, usize, usize, usize),
    action: RetainedXmlAttributeAction,
    plan: IndexedEditPlan,
    commit: IndexedCollectionCommit<XmlAttr>,
    post: ManuallyDrop<Option<Vec<XmlAttr>>>,
    closing: bool,
}

impl WorksheetIndexedAttributes {
    /// 📦 Quotes taking the original private vector and installing the fixed owners.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<Self>>() + size_of::<Vec<XmlAttr>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// 🌱 Takes a proved successor's attribute vector from the already captured worksheet candidate.
    pub(super) fn receive(
        source: &BoundCompoundWorksheetAnchor<'_, '_>, proof: &RetainedXmlAttributeEdit,
        candidate: &mut Vec<XmlAttr>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            if output.is_some() || effect.work_source_turn().is_none_or(|turn| turn.issuer() != source.issuer) {
                return Err(changed());
            }
            let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { attrs, .. } = source.successor.get() else {
                return Err(changed());
            };
            if attrs.len() != candidate.len() {
                return Err(changed());
            }
            let action = proof.anchor_action(source.successor, source.anchor)?;
            let append = match (action, &source.structural) {
                (RetainedXmlAttributeAction::Append(index), BoundCompoundWorksheetCell::Remove(_)) if index == candidate.len() => true,
                (RetainedXmlAttributeAction::Remove(index), BoundCompoundWorksheetCell::Insert(_)) if index < candidate.len() => false,
                _ => return Err(changed()),
            };
            let plan = IndexedEditPlan::new(IndexedEditShape {
                base_len: candidate.len(), removed: usize::from(!append), modified: 0, added: usize::from(append),
            });
            if !effect.performed(1)? {
                return Ok(None);
            }
            *output = Some(Self {
                issuer: source.issuer, target: std::ptr::from_ref(&*candidate) as usize, successor: source.successor_index,
                original: source.successor.reference_identity(), diff: source.anchor.reference_identity(),
                action, plan, commit: IndexedCollectionCommit::new(),
                post: ManuallyDrop::new(Some(std::mem::take(candidate))), closing: false,
            });
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes validating the authored attribute index with the same original sources.
    pub fn prepare_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        let mut demand = self.plan.demand()?;
        demand.depth = demand.depth.checked_add(1).ok_or_else(changed)?;
        Ok((demand, self.plan.work_demand().checked_add(1).ok_or_else(changed)?))
    }

    /// ⏭ Builds the exact one-attribute indexed plan under its original issuer.
    pub fn prepare(
        &mut self, source: &BoundCompoundWorksheetAnchor<'_, '_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<IndexedEditStep> {
        let before = effect.performed_work();
        let result = (|| {
            let (demand, work) = self.prepare_quote()?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(1)? {
                return Ok(IndexedEditStep::Progress(Default::default()));
            }
            self.check(source, effect)?;
            if self.closing {
                return Err(changed());
            }
            let (expected, index) = match self.action {
                RetainedXmlAttributeAction::Append(index) => (IndexedEditKind::Added, index),
                RetainedXmlAttributeAction::Remove(index) => (IndexedEditKind::Removed, index),
            };
            let mut grant = effect.grant();
            grant.maximum_depth -= 1;
            self.plan.advance(&mut effect.nested_within(grant, work - 1), |kind, ordinal| RetainedWorkOutcome {
                result: if kind == expected && ordinal == 0 { Ok(index) } else { Err(changed()) },
                work: 1,
            }).result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ⏳ Reports whether the private attribute edit is in the paid close phase.
    pub fn is_closing(&self) -> bool { self.closing }

    /// ✅ Reports when the next admitted native turn can start the private attribute commit.
    pub fn ready(&self) -> bool {
        self.plan.ready() && !self.closing
    }

    /// ⏳ Reports whether the selected native commit turn still needs exact recovery.
    pub fn commit_pending(&self) -> bool {
        self.commit.advance_pending()
    }

    /// ✅ Reports that the prepared attribute vector is available for handback after closure.
    pub fn committed(&self) -> bool {
        self.commit.complete()
    }

    /// 📏 Quotes the next native commit turn, excluding the paid projection of its added attribute.
    pub fn commit_quote(
        &self, source: &BoundCompoundWorksheetAnchor<'_, '_>, proof: &RetainedXmlAttributeEdit, body: usize, maximum: u64,
    ) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing || self.original != source.successor.reference_identity() || self.diff != source.anchor.reference_identity() {
            return Err(changed());
        }
        let addition = proof.checked_anchor_append(source.successor, source.anchor)?;
        let demand = self.commit.demand(&self.plan, &self.post, addition, body, maximum)?;
        let work = self.commit.advance_work_demand(&self.plan, &self.post, addition, body, maximum)?;
        Ok((demand, work))
    }

    /// 🪪 Lends the committer after authenticating the same original proof and paid append reference.
    pub fn commit_parts<'work, 'authored>(
        &'work mut self, source: &BoundCompoundWorksheetAnchor<'_, 'authored>, proof: &RetainedXmlAttributeEdit,
        paid_append: Option<RetainedCloneRef<'authored, XmlAttr>>, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<WorksheetIndexedCommit<'work, 'authored, XmlAttr>, ValueError> {
        self.check(source, effect)?;
        let expected = proof.checked_anchor_append(source.successor, source.anchor)?;
        if self.closing || expected.map(RetainedCloneRef::reference_identity) != paid_append.map(RetainedCloneRef::reference_identity) {
            return Err(changed());
        }
        Ok(WorksheetIndexedCommit {
            issuer: self.issuer, plan: &self.plan, cursor: &mut self.commit, addition: paid_append, candidate: &mut self.post,
        })
    }

    /// 🎫 Reports the original loan requirements for the native attribute child.
    pub fn commit_control(&self) -> (bool, bool) {
        (self.commit.requires_original_birth(), self.commit.requires_original_control())
    }

    /// 👶 Advances an original retirement birth selected by the native attribute commit.
    pub fn commit_original_birth_step(
        &mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>,
        grant: semio_framework_value::retained_clone::RetainedCloneGrant,
    ) -> semio_framework_value::OriginalRetirementPoll {
        self.commit.close_original_birth_step(original, grant)
    }

    /// 📏 Quotes sealing the attribute plan and native cursor before handback.
    pub fn close_begin_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 3 * size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Requests paid closure after any pending native commit effect has settled.
    pub fn begin_close(
        &mut self, source: &BoundCompoundWorksheetAnchor<'_, '_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::close_begin_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            self.check(source, effect)?;
            if self.closing || self.commit.advance_pending() || !effect.performed(1)? {
                return Ok(None);
            }
            self.commit.begin_close();
            self.plan.begin_close();
            self.closing = true;
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ✅ Reports child closure without trying to quote a pending native recovery.
    pub fn retirement_complete(&self) -> bool {
        self.closing && self.commit.terminal_is_empty() && self.plan.terminal_is_empty()
    }

    /// 📏 Quotes the next selected native retirement turn before opening its effect.
    pub fn retirement_quote(&self, body: usize) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if !self.closing {
            return Err(changed());
        }
        if !self.commit.terminal_is_empty() {
            return Ok(Some((self.commit.close_demand(body)?, self.commit.close_work_demand(body)?)));
        }
        if !self.plan.terminal_is_empty() {
            return Ok(Some((self.plan.close_demand(body)?, self.plan.close_work_demand(body)?)));
        }
        Ok(None)
    }

    /// 🧹 Lends the next original retirement front, with the native committer closed before the plan.
    pub fn retirement(
        &mut self, source: &BoundCompoundWorksheetAnchor<'_, '_>, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<Option<WorksheetIndexedRetirement<'_, XmlAttr>>, ValueError> {
        self.check(source, effect)?;
        if !self.closing {
            return Err(changed());
        }
        let child = if !self.commit.terminal_is_empty() {
            IndexedRetirementChild::Commit(&mut self.commit)
        } else if !self.plan.terminal_is_empty() {
            IndexedRetirementChild::Plan(&mut self.plan)
        } else {
            return Ok(None);
        };
        Ok(Some(WorksheetIndexedRetirement { issuer: self.issuer, child }))
    }

    /// 🎫 Reports the original loan requirements for the selected retirement child.
    pub fn retirement_control(&self) -> Result<(bool, bool), ValueError> {
        if !self.closing {
            return Err(changed());
        }
        Ok(if !self.commit.terminal_is_empty() {
            (self.commit.requires_original_birth(), self.commit.requires_original_control())
        } else if !self.plan.terminal_is_empty() {
            (self.plan.requires_original_birth(), self.plan.requires_original_control())
        } else {
            (false, false)
        })
    }

    /// 👶 Advances the exact selected retirement alias before its Work route can run.
    pub fn retirement_original_birth_step(
        &mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>,
        grant: semio_framework_value::retained_clone::RetainedCloneGrant,
    ) -> semio_framework_value::OriginalRetirementPoll {
        if !self.commit.terminal_is_empty() {
            self.commit.close_original_birth_step(original, grant)
        } else {
            semio_framework_value::RetainedWorkPoll::Complete(self.plan.close_original_birth_step(original, grant))
        }
    }

    /// 📏 Quotes returning a surviving vector to the candidate after both native owners close.
    pub fn handback_demand() -> RetirementDemand {
        Self::birth_demand()
    }

    /// 📤 Returns the completed or canceled private vector to the same original candidate slot.
    pub(super) fn handback(
        owner: &mut Option<Self>, source: &BoundCompoundWorksheetAnchor<'_, '_>,
        candidate: &mut Vec<XmlAttr>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(bool, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::handback_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            let state = owner.as_ref().ok_or_else(changed)?;
            state.check(source, effect)?;
            if !state.closing || !state.commit.terminal_is_empty() || !state.plan.terminal_is_empty()
                || state.target != std::ptr::from_ref(&*candidate) as usize || candidate.capacity() != 0
            {
                return Err(changed());
            }
            if !effect.performed(1)? {
                return Ok(None);
            }
            let mut state = owner.take().expect("checked indexed attribute owner");
            let applied = state.commit.complete() && state.post.is_some();
            if let Some(attrs) = state.post.take() {
                *candidate = attrs;
            }
            Ok(Some((applied, Self::progress(demand))))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn check(&self, source: &BoundCompoundWorksheetAnchor<'_, '_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.issuer != source.issuer || self.successor != source.successor_index
            || self.original != source.successor.reference_identity() || self.diff != source.anchor.reference_identity()
            || effect.work_source_turn().is_none_or(|turn| turn.issuer() != self.issuer)
        {
            return Err(changed());
        }
        Ok(())
    }

    fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
    }
}

impl Drop for WorksheetIndexedAttributes {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.post.is_none(), "worksheet attribute edit requires paid candidate handback");
    }
}

fn changed() -> ValueError {
    ValueError::invariant("indexed worksheet attribute edit lost its original sources or candidate")
}

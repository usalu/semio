//! 🪢 Retains the paid worksheet commit sources across suspended native turns.
use super::{authored_insertion::BoundWorksheetEdit, indexed_insertion::{WorksheetIndexedCommit, WorksheetIndexedEdit}, sparse_swap::{WorksheetChildrenStorage, WorksheetChildrenTarget}, swap_transaction::WorksheetSwapTransaction};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{OriginalEffectReply, OriginalSourceTurnIssuerIdentity, RetainedCloneRef, RetainedOwnedProjectionAdmission, retained_clone_grant_admits},
};
use semio_framework_value_edit::IndexedEditKind;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type ReferenceIdentity = (u64, usize, usize, usize);

/// 🧳 Owns the exact original worksheet and edited-node aliases for commit and recovery.
pub struct WorksheetCommitSources {
    pub(super) issuer: OriginalSourceTurnIssuerIdentity,
    parent_identity: ReferenceIdentity,
    node_identity: ReferenceIdentity,
    kind: IndexedEditKind,
    pub(super) target: WorksheetChildrenTarget,
    index: usize,
    parent: RetainedOwnedProjectionAdmission<XmlNode>,
    addition: RetainedOwnedProjectionAdmission<XmlNode>,
    closing: bool,
}

impl WorksheetCommitSources {
    /// 📏 Quotes the resident original source bindings.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Binds the parent and edited-node references authorized by the worksheet part lookup.
    pub fn receive(
        sources: &BoundWorksheetEdit<'_, '_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            let issuer = sources.capture_context(effect)?.turn.issuer();
            if output.is_some() { return Err(changed()); }
            if !effect.performed(1)? { return Ok(None); }
            *output = Some(Self {
                issuer, parent_identity: sources.parent.reference_identity(), node_identity: sources.node.reference_identity(), kind:sources.kind, target: sources.target, index: sources.index,
                parent: Default::default(), addition: Default::default(), closing: false,
            });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the selected original alias, using its actual retained source.
    pub fn demand(&self, sources: &BoundWorksheetEdit<'_, '_>) -> Result<Option<RetirementDemand>, ValueError> {
        self.selected(sources)?.map(|(alias, source)| alias.demand(source)).transpose()
    }

    pub fn work_demand(&self, sources: &BoundWorksheetEdit<'_, '_>) -> Result<u64, ValueError> {
        match self.selected(sources)? {
            Some((alias, source)) => alias.work_demand(source)?.checked_add(1).ok_or_else(changed),
            None => Ok(0),
        }
    }

    /// 📥 Admits the next original alias without building a replacement tree.
    pub fn admit(
        &mut self, sources: &BoundWorksheetEdit<'_, '_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let Some(demand) = self.demand(sources)? else { return Ok(None); };
            if !retained_clone_grant_admits(effect.grant(), demand)
                || effect.remaining_work_units()? < self.work_demand(sources)? || !effect.performed(1)?
            {
                return Ok(None);
            }
            self.check_issuer(effect)?;
            let (alias, source) = if self.parent.terminal_is_empty() {
                (&mut self.parent, sources.parent)
            } else {
                (&mut self.addition, sources.node)
            };
            let mut answer = None;
            let completion = alias.admit(source, effect, OriginalEffectReply::borrow(&mut answer)?)?;
            drop(completion);
            match answer.ok_or_else(changed)?? {
                RetainedCloneStep::Complete(progress) => Ok(Some(progress)),
                RetainedCloneStep::Progress(progress) => Err(changed().with_retained_progress(progress)),
            }
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📖 Reborrows the exact issued references without re-running worksheet discovery.
    pub fn borrow(
        &self, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<(RetainedCloneRef<'_, XmlNode>, RetainedCloneRef<'_, XmlNode>), ValueError> {
        self.check_issuer(effect)?;
        self.resident_sources()
    }

    fn resident_sources(&self) -> Result<(RetainedCloneRef<'_, XmlNode>, RetainedCloneRef<'_, XmlNode>), ValueError> {
        if self.closing { return Err(changed()); }
        let parent = self.parent.borrow()?;
        let addition = self.addition.borrow()?;
        if parent.reference_identity() != self.parent_identity || addition.reference_identity() != self.node_identity {
            return Err(changed());
        }
        Ok((parent, addition))
    }

    /// 📍 Returns the authenticated child index.
    pub fn index(&self) -> usize { self.index }
    pub fn is_removal(&self)->bool{self.kind==IndexedEditKind::Removed}
    pub fn is_replacement(&self)->bool{self.kind==IndexedEditKind::Modified}

    /// 📏 Borrows resident sources for an immutable quote without opening an effect.
    pub fn inspect(&self) -> Result<(RetainedCloneRef<'_, XmlNode>, RetainedCloneRef<'_, XmlNode>), ValueError> { self.resident_sources() }

    /// 📏 Quotes the indexed commit using the admitted original aliases before Store opens the turn.
    pub fn commit_demand(&self, insertion: &WorksheetIndexedEdit, body: usize, maximum: u64) -> Result<RetirementDemand, ValueError> {
        let (parent, addition) = self.resident_sources()?;
        insertion.commit_demand(parent, addition, body, maximum)
    }

    /// ⛽ Quotes native commit Work before the Store turn is opened.
    pub fn commit_work_demand(&self, insertion: &WorksheetIndexedEdit, body: usize, maximum: u64) -> Result<u64, ValueError> {
        let (parent, addition) = self.resident_sources()?;
        insertion.commit_work_demand(parent, addition, body, maximum)
    }

    /// 🔒 Uses the resident aliases for the native reply or recovery without repeating discovery.
    pub fn commit_parts<'work, 'source>(
        &'source self, insertion: &'work mut WorksheetIndexedEdit, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<WorksheetIndexedCommit<'work, 'source>, ValueError> {
        let (parent, addition) = self.borrow(effect)?;
        insertion.commit_parts(parent, addition, effect)
    }

    /// 📦 Quotes transfer of the finished candidate into its receipt-bound swap.
    pub fn stage_swap_demand() -> RetirementDemand { WorksheetSwapTransaction::birth_demand() }

    pub const fn stage_swap_work() -> u64 { WorksheetIndexedEdit::stage_swap_work() + 1 }

    /// 🧷 Stages publication into the Store’s private post using the same physical target.
    pub fn stage_swap<S: WorksheetChildrenStorage>(
        &self, insertion: &mut WorksheetIndexedEdit, original: RetainedCloneRef<'_, S>, post: &mut S,
        output: &mut Option<WorksheetSwapTransaction>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        match self.borrow(effect) {
            Ok((parent, _)) => WorksheetSwapTransaction::stage(output, WorksheetIndexedEdit::stage_swap_work(), effect, |swap, effect| {
                insertion.stage_swap(original, parent, post, self.target, swap, effect)
            }),
            Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 },
        }
    }

    pub fn begin_close_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🛑 Seals the alias owner for retirement after commit and recovery have settled.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::begin_close_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            self.check_issuer(effect)?;
            if self.closing || !effect.performed(1)? { return Ok(None); }
            self.closing = true;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ♻️ Returns the ordered native alias frontier after the edit has settled.
    pub fn retirement(
        &mut self, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<Option<&mut RetainedOwnedProjectionAdmission<XmlNode>>, ValueError> {
        self.check_issuer(effect)?;
        if !self.closing { return Err(changed()); }
        Ok(self.retirement_alias_mut())
    }

    /// 📏 Lends the selected alias for quoting its original close without releasing it.
    pub fn retirement_alias(&self)->Option<&RetainedOwnedProjectionAdmission<XmlNode>>{
        self.retiring_addition().map(|addition|if addition{&self.addition}else{&self.parent})
    }

    fn retirement_alias_mut(&mut self)->Option<&mut RetainedOwnedProjectionAdmission<XmlNode>>{
        self.retiring_addition().map(|addition|if addition{&mut self.addition}else{&mut self.parent})
    }

    /// 👶 Advances the selected native alias's original birth while it remains owned.
    pub fn retirement_birth(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:semio_framework_value::retained_clone::RetainedCloneGrant)->Option<semio_framework_value::OriginalRetirementPoll>{
        let alias=self.retirement_alias_mut()?;
        alias.requires_original_birth().then(||alias.close_original_birth_step(original,grant))
    }

    fn retiring_addition(&self)->Option<bool>{
        if !self.closing{return None;}
        if !self.addition.terminal_is_empty(){return Some(true);}
        (!self.parent.terminal_is_empty()).then_some(false)
    }

    pub fn terminal_is_empty(&self) -> bool { self.parent.terminal_is_empty() && self.addition.terminal_is_empty() }

    fn selected<'source>(
        &self, sources: &BoundWorksheetEdit<'source, 'source>,
    ) -> Result<Option<(&RetainedOwnedProjectionAdmission<XmlNode>, RetainedCloneRef<'source, XmlNode>)>, ValueError> {
        if self.closing || sources.parent.reference_identity() != self.parent_identity || sources.node.reference_identity() != self.node_identity || sources.kind!=self.kind {
            return Err(changed());
        }
        if self.parent.terminal_is_empty() { return Ok(Some((&self.parent, sources.parent))); }
        if self.addition.terminal_is_empty() { return Ok(Some((&self.addition, sources.node))); }
        Ok(None)
    }

    fn check_issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().ok_or_else(changed)?.issuer() != self.issuer { return Err(changed()); }
        Ok(())
    }
}

fn changed() -> ValueError { ValueError::invariant("worksheet commit requires its original admitted source aliases") }

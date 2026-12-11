//! 📚 Binds a typed workbook-root child edit to the indexed XML commit owners.

use super::{candidate_slot::WorksheetCandidateAllocation, indexed_insertion::WorksheetIndexedEdit, sparse_swap::{WorksheetChildrenStorage, WorksheetChildrenTarget}, swap_transaction::WorksheetSwapTransaction};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::{diff::retained_children_clone::RetainedXmlChildrenClone, snapshot::XmlNode};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

/// 🧮 Identifies the selected physical workbook-root child operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbookRootChildEdit { Insert(usize), Replace(usize), Remove(usize) }

/// 🪪 Holds exact original workbook and child authority for one indexed edit.
pub struct WorkbookRootChildPlan {
    issuer: OriginalSourceTurnIssuerIdentity,
    snapshot: Identity,
    root: Identity,
    previous: Option<Identity>,
    authored: Option<Identity>,
    part: usize,
    edit: WorkbookRootChildEdit,
}

impl WorkbookRootChildPlan {
    /// 📏 Quotes fixed source binding and selected physical coordinates.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📥 Admits the exact original root and, where required, its selected old child.
    pub fn receive<S: WorksheetChildrenStorage>(
        snapshot: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>,
        previous: Option<RetainedCloneRef<'_, XmlNode>>, authored: Option<RetainedCloneRef<'_, XmlNode>>,
        part: usize, edit: WorkbookRootChildEdit, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if output.is_some() { return Err(changed()); }
            if !funded(effect, demand, 2)? || !effect.performed(1)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
            validate(snapshot, root, previous, authored, part, edit)?;
            if !effect.performed(1)? { return Ok(None); }
            *output = Some(Self {
                issuer, snapshot: snapshot.reference_identity(), root: root.reference_identity(),
                previous: previous.map(RetainedCloneRef::reference_identity), authored: authored.map(RetainedCloneRef::reference_identity),
                part, edit,
            });
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📍 Returns the existing typed root-vector target for the tracked swap.
    pub fn target(&self) -> WorksheetChildrenTarget { WorksheetChildrenTarget::Root { part: self.part } }

    /// 📏 Quotes the existing indexed edit birth and one source validation.
    pub fn indexed_demand() -> RetirementDemand { WorksheetIndexedEdit::birth_demand() }

    /// ⛽ Quotes indexed birth plus the checked original binding.
    pub fn indexed_work() -> u64 { WorksheetIndexedEdit::birth_work() + 1 }

    /// 🌱 Hands the exact original root and child to the shared indexed planner.
    pub fn begin_indexed<S: WorksheetChildrenStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>,
        previous: Option<RetainedCloneRef<'_, XmlNode>>, authored: Option<RetainedCloneRef<'_, XmlNode>>,
        capture: &mut RetainedXmlChildrenClone, candidate: &mut Option<WorksheetCandidateAllocation>,
        output: &mut Option<WorksheetIndexedEdit>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            if effect.grant().maximum_items < WorksheetIndexedEdit::birth_item_demand() || !funded(effect, Self::indexed_demand(), Self::indexed_work())? || !effect.performed(1)? { return Ok(None); }
            self.check(snapshot, root, previous, authored, effect)?;
            let turn = match self.edit {
                WorkbookRootChildEdit::Insert(index) => WorksheetIndexedEdit::receive(root, authored.ok_or_else(changed)?, capture, candidate, index, output, effect),
                WorkbookRootChildEdit::Replace(index) => WorksheetIndexedEdit::receive_replacement(root, authored.ok_or_else(changed)?, capture, candidate, index, output, effect),
                WorkbookRootChildEdit::Remove(index) => WorksheetIndexedEdit::receive_removal(root, previous.ok_or_else(changed)?, capture, candidate, index, output, effect),
            };
            turn.result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📏 Quotes the shared tracked swap transaction after indexed retirement.
    pub fn transaction_demand() -> RetirementDemand { WorksheetSwapTransaction::birth_demand() }

    /// ⛽ Quotes root authentication and the complete tracked swap admission.
    pub fn transaction_work() -> u64 { WorksheetIndexedEdit::stage_swap_work() + 2 }

    /// 🧾 Stages the exact indexed candidate in the original-Post transaction.
    pub fn stage_transaction<S: WorksheetChildrenStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>,
        previous: Option<RetainedCloneRef<'_, XmlNode>>, authored: Option<RetainedCloneRef<'_, XmlNode>>,
        indexed: &mut WorksheetIndexedEdit, post: &mut S, output: &mut Option<WorksheetSwapTransaction>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            if !funded(effect, Self::transaction_demand(), Self::transaction_work())? || !effect.performed(1)? { return Ok(None); }
            self.check(snapshot, root, previous, authored, effect)?;
            WorksheetSwapTransaction::stage(output, WorksheetIndexedEdit::stage_swap_work(), effect, |swap, effect| {
                indexed.stage_swap(snapshot, root, post, self.target(), swap, effect)
            }).result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📏 Quotes release of the fixed source binding after its children are retired.
    pub fn close_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 🧹 Releases the binding with the original Work issuer.
    pub fn close(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            let Some(current) = owner.as_ref() else { return Ok(Some(RetainedCloneProgress::default())); };
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(current.issuer) { return Err(changed()); }
            let demand = Self::close_demand();
            if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(None); }
            *owner = None;
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    fn check<S: WorksheetChildrenStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>,
        previous: Option<RetainedCloneRef<'_, XmlNode>>, authored: Option<RetainedCloneRef<'_, XmlNode>>,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || snapshot.reference_identity() != self.snapshot || root.reference_identity() != self.root
            || previous.map(RetainedCloneRef::reference_identity) != self.previous
            || authored.map(RetainedCloneRef::reference_identity) != self.authored { return Err(changed()); }
        validate(snapshot, root, previous, authored, self.part, self.edit)
    }
}

fn validate<S: WorksheetChildrenStorage>(
    snapshot: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>,
    previous: Option<RetainedCloneRef<'_, XmlNode>>, authored: Option<RetainedCloneRef<'_, XmlNode>>,
    part: usize, edit: WorkbookRootChildEdit,
) -> Result<(), ValueError> {
    let expected = snapshot.get().worksheet_root(part).ok_or_else(changed)?;
    if snapshot.source_identity() != root.source_identity() || !std::ptr::eq(expected, root.get()) { return Err(changed()); }
    let XmlNode::Element { children, .. } = expected else { return Err(changed()); };
    let (index, needs_previous, needs_authored) = match edit {
        WorkbookRootChildEdit::Insert(index) => (index, false, true),
        WorkbookRootChildEdit::Replace(index) => (index, true, true),
        WorkbookRootChildEdit::Remove(index) => (index, true, false),
    };
    if needs_previous != previous.is_some() || needs_authored != authored.is_some() { return Err(changed()); }
    if let Some(previous) = previous {
        if previous.source_identity() != snapshot.source_identity() || !children.get(index).is_some_and(|node| std::ptr::eq(node, previous.get())) { return Err(changed()); }
    } else if index > children.len() { return Err(changed()); }
    if authored.is_some_and(|node| !matches!(node.get(), XmlNode::Element { .. })) { return Err(changed()); }
    Ok(())
}

fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}
fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}
fn changed() -> ValueError { ValueError::invariant("workbook root child edit changed its original source or coordinate") }

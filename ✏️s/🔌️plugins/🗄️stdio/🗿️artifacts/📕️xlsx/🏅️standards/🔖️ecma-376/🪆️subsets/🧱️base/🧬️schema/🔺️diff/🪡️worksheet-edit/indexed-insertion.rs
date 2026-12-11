//! ➕ Binds one exact worksheet addition to the shared retained collection edit.
use super::{
    authored_insertion::compound_anchor::{BoundCompoundWorksheetAnchor, BoundCompoundWorksheetCell},
    indexed_attributes::WorksheetIndexedAttributes,
    retained_attributes::RetainedXmlAttributeEdit,
};
use super::{candidate_slot::WorksheetCandidateAllocation, sparse_swap::{WorksheetChildrenStorage, WorksheetChildrenSwap, WorksheetChildrenTarget}};
use semio_framework_value::{
    OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedClone, RetainedCloneGrant, RetainedCloneRef, retained_clone_grant_admits},
};
use semio_framework_value_edit::{IndexedCollectionCommit, IndexedEditKind, IndexedEditPlan, IndexedEditShape, IndexedEditStep, indexed_edit::{Done, Reply}};
use semio_s_artifact_stdio_xml::schema::{diff::retained_children_clone::RetainedXmlChildrenClone, snapshot::{XmlAttr, XmlNode}};
use std::mem::{ManuallyDrop, size_of};

type ReferenceIdentity = (u64, usize, usize, usize);

#[derive(Clone, Copy, PartialEq, Eq)]
enum SuccessorAttributes { Available, Held(usize), Applied, Abandoned }

#[derive(Clone, Copy, PartialEq, Eq)]
enum WorksheetIndexedMode { Insertion, Removal, Replacement }
impl WorksheetIndexedMode { fn has_addition(self)->bool{!matches!(self,Self::Removal)} fn has_removal(self)->bool{!matches!(self,Self::Insertion)} }

/// 🧮 Authorizes one addition against the original parent and owns the private candidate slot.
pub struct WorksheetIndexedEdit {
    issuer: OriginalSourceTurnIssuerIdentity,
    parent: ReferenceIdentity,
    addition: ReferenceIdentity,
    mode: WorksheetIndexedMode,
    candidate: ManuallyDrop<Option<Box<Option<Vec<XmlNode>>>>>,
    index: usize,
    plan: IndexedEditPlan,
    commit: IndexedCollectionCommit<XmlNode>,
    closing: bool,
    successor_attributes: SuccessorAttributes,
}

impl Drop for WorksheetIndexedEdit {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.candidate.is_none(), "worksheet edit requires paid candidate handback");
    }
}

impl WorksheetIndexedEdit {
    /// 📏 Quotes capture handback and the fixed indexed edit owners.
    pub fn birth_demand() -> RetirementDemand {
        let mut demand = RetainedXmlChildrenClone::output_demand();
        demand.copy_bytes += size_of::<Option<Self>>() + size_of::<Option<WorksheetCandidateAllocation>>();
        demand
    }

    /// 📦 Quotes the captured vector and indexed owner moves.
    pub const fn birth_item_demand() -> usize { 2 }

    pub const fn birth_work() -> u64 { 3 }

    /// 🌱 Takes the original clone into the Store's stable candidate slot and binds the authored addition.
    pub fn receive(
        parent: RetainedCloneRef<'_, XmlNode>, addition: RetainedCloneRef<'_, XmlNode>, capture: &mut RetainedXmlChildrenClone,
        candidate: &mut Option<WorksheetCandidateAllocation>, index: usize, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::receive_edit(parent,addition,WorksheetIndexedMode::Insertion,capture,candidate,index,output,effect)
    }

    /// 🌿 Binds the exact original child at the removed coordinate to the same private collection.
    pub fn receive_removal(
        parent:RetainedCloneRef<'_,XmlNode>,removed:RetainedCloneRef<'_,XmlNode>,capture:&mut RetainedXmlChildrenClone,
        candidate:&mut Option<WorksheetCandidateAllocation>,index:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>,
    )->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        Self::receive_edit(parent,removed,WorksheetIndexedMode::Removal,capture,candidate,index,output,effect)
    }

    /// 🔁 Binds an authored replacement to the exact original child coordinate in this parent.
    pub fn receive_replacement(
        parent:RetainedCloneRef<'_,XmlNode>,authored:RetainedCloneRef<'_,XmlNode>,capture:&mut RetainedXmlChildrenClone,
        candidate:&mut Option<WorksheetCandidateAllocation>,index:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>,
    )->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        Self::receive_edit(parent,authored,WorksheetIndexedMode::Replacement,capture,candidate,index,output,effect)
    }

    fn receive_edit(
        parent:RetainedCloneRef<'_,XmlNode>,node:RetainedCloneRef<'_,XmlNode>,mode:WorksheetIndexedMode,capture:&mut RetainedXmlChildrenClone,
        candidate:&mut Option<WorksheetCandidateAllocation>,index:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>,
    )->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if effect.grant().maximum_items < Self::birth_item_demand() || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::birth_work() { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            let issuer = issuer(effect)?;
            let XmlNode::Element { children, .. } = parent.get() else { return Err(changed()); };
            let length = children.len();
            let valid=match mode{WorksheetIndexedMode::Insertion=>index<=length,WorksheetIndexedMode::Removal=>children.get(index).is_some_and(|original|std::ptr::eq(original,node.get())),WorksheetIndexedMode::Replacement=>children.get(index).is_some_and(|original|matches!(original,XmlNode::Element{..}))};
            if output.is_some() || !candidate.as_ref().is_some_and(|candidate| candidate.vacant_for(issuer)) || !valid || !matches!(node.get(), XmlNode::Element { .. })
                || !capture.matches_original(parent, effect)? || !capture.handback_ready()
            {
                return Err(changed());
            }
            if !effect.performed(1)? { return Ok(None); }
            let slot = candidate.as_mut().expect("checked vacant worksheet slot").children_mut();
            let Some(mut progress) = capture.take_output(slot, effect).result? else { return Ok(None); };
            *output = Some(Self {
                issuer, parent: parent.reference_identity(), addition: node.reference_identity(), mode,
                candidate: ManuallyDrop::new(Some(candidate.take().expect("retained candidate admitted").into_box())), index,
                plan: IndexedEditPlan::new(IndexedEditShape { base_len: length, removed: usize::from(mode.has_removal()), modified: 0, added: usize::from(mode.has_addition()) }),
                commit: IndexedCollectionCommit::new(), closing: false, successor_attributes: SuccessorAttributes::Available,
            });
            progress.copied_items += 1;
            progress.copied_bytes = demand.copy_bytes;
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ✅ Reports an admitted indexed plan still bound to its private candidate.
    pub fn preparation_is_ready(&self)->bool{self.candidate.is_some()&&self.plan.ready()&&!self.closing}

    /// 📐 Quotes the shared planner under one level of original worksheet authority.
    pub fn prepare_demand(&self) -> Result<RetirementDemand, ValueError> {
        let mut demand = self.plan.demand()?;
        demand.depth += 1;
        Ok(demand)
    }

    pub fn prepare_work_demand(&self) -> u64 { self.plan.work_demand() + 1 }

    /// ⏭ Enters one exact original planner turn with the authored addition coordinate.
    pub fn prepare(&mut self, parent: RetainedCloneRef<'_, XmlNode>, addition: RetainedCloneRef<'_, XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<IndexedEditStep> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), self.prepare_demand()?)
                || effect.remaining_work_units()? < self.prepare_work_demand() || !effect.performed(1)?
            {
                return Ok(IndexedEditStep::Progress(Default::default()));
            }
            self.check_parent(parent, effect)?;
            if addition.reference_identity() != self.addition { return Err(changed()); }
            let mut grant = effect.grant();
            grant.maximum_depth -= 1;
            let maximum = self.plan.work_demand();
            let index = self.index;
            let mode=self.mode;
            self.plan.advance(&mut effect.nested_within(grant, maximum), |kind, ordinal| {
                let supported=match kind{IndexedEditKind::Added=>mode.has_addition(),IndexedEditKind::Removed=>mode.has_removal(),_=>false};
                let result = if supported && ordinal == 0 { Ok(index) } else { Err(changed()) };
                RetainedWorkOutcome { result, work: 1 }
            }).result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes moving one private sibling attribute vector before structural commit begins.
    pub fn successor_attribute_birth_demand() -> RetirementDemand {
        let mut demand = WorksheetIndexedAttributes::birth_demand();
        demand.copy_bytes += size_of::<SuccessorAttributes>();
        demand
    }

    /// 📥 Temporarily lends the exact captured successor to the native attribute edit.
    pub fn receive_successor_attributes(
        &mut self, sources: &BoundCompoundWorksheetAnchor<'_, '_>, proof: &RetainedXmlAttributeEdit,
        output: &mut Option<WorksheetIndexedAttributes>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::successor_attribute_birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 3 || !effect.performed(1)? {
                return Ok(None);
            }
            if self.successor_attributes != SuccessorAttributes::Available || self.commit.started() || self.closing {
                return Err(changed());
            }
            let attrs = self.successor_attributes_mut(sources, effect)?;
            let turn = WorksheetIndexedAttributes::receive(sources, proof, attrs, output, effect);
            if let Some(mut progress) = turn.result? {
                self.successor_attributes = SuccessorAttributes::Held(sources.successor_index);
                progress.copied_bytes = demand.copy_bytes;
                return Ok(Some(progress));
            }
            Ok(None)
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📤 Returns the completed attributes before structural movement or cancels the private candidate.
    pub fn handback_successor_attributes(
        &mut self, sources: &BoundCompoundWorksheetAnchor<'_, '_>,
        owner: &mut Option<WorksheetIndexedAttributes>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(bool, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::successor_attribute_birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 3 || !effect.performed(1)? {
                return Ok(None);
            }
            if self.successor_attributes != SuccessorAttributes::Held(sources.successor_index) {
                return Err(changed());
            }
            let attrs = self.successor_attributes_mut(sources, effect)?;
            let turn = WorksheetIndexedAttributes::handback(owner, sources, attrs, effect);
            if let Some((applied, mut progress)) = turn.result? {
                self.successor_attributes = if applied { SuccessorAttributes::Applied } else { SuccessorAttributes::Abandoned };
                progress.copied_bytes = demand.copy_bytes;
                return Ok(Some((applied, progress)));
            }
            Ok(None)
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn successor_attributes_mut(
        &mut self, sources: &BoundCompoundWorksheetAnchor<'_, '_>, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<&mut Vec<XmlAttr>, ValueError> {
        self.check_parent(sources.parent, effect)?;
        let structural = match &sources.structural {
            BoundCompoundWorksheetCell::Insert(node) if self.mode==WorksheetIndexedMode::Insertion => node.reference_identity(),
            BoundCompoundWorksheetCell::Remove(node) if self.mode==WorksheetIndexedMode::Removal => node.reference_identity(),
            _ => return Err(changed()),
        };
        let XmlNode::Element { children, .. } = sources.parent.get() else { return Err(changed()) };
        if self.issuer != sources.issuer || self.index != sources.structural_index || self.addition != structural
            || children.get(sources.successor_index).is_none_or(|node| !std::ptr::eq(node, sources.successor.get()))
        {
            return Err(changed());
        }
        let candidate = self.candidate.as_deref_mut().and_then(Option::as_mut).ok_or_else(changed)?;
        let Some(XmlNode::Element { attrs, .. }) = candidate.get_mut(sources.successor_index) else {
            return Err(changed());
        };
        Ok(attrs)
    }

    /// 📏 Quotes the next native commit from the resident original sources without a mutable turn.
    pub fn commit_demand(
        &self, parent: RetainedCloneRef<'_, XmlNode>, addition: RetainedCloneRef<'_, XmlNode>, body: usize, maximum: u64,
    ) -> Result<RetirementDemand, ValueError> {
        self.check_commit_sources(parent, addition)?;
        let candidate = self.candidate.as_deref().ok_or_else(changed)?;
        self.commit.demand(&self.plan, candidate, self.mode.has_addition().then_some(addition), body, maximum)
    }

    /// ⛽ Quotes the Work for the exact selected native commit step.
    pub fn commit_work_demand(
        &self, parent: RetainedCloneRef<'_, XmlNode>, addition: RetainedCloneRef<'_, XmlNode>, body: usize, maximum: u64,
    ) -> Result<u64, ValueError> {
        self.check_commit_sources(parent, addition)?;
        let candidate = self.candidate.as_deref().ok_or_else(changed)?;
        self.commit.advance_work_demand(&self.plan, candidate, self.mode.has_addition().then_some(addition), body, maximum)
    }

    /// 🔒 Lends the committer only with the same parent, authored XML and private destination.
    pub fn commit_parts<'work, 'source>(
        &'work mut self, parent: RetainedCloneRef<'_, XmlNode>, addition: RetainedCloneRef<'source, XmlNode>,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<WorksheetIndexedCommit<'work, 'source>, ValueError> {
        if self.issuer != issuer(effect)? { return Err(changed()); }
        self.check_commit_sources(parent, addition)?;
        let candidate = self.candidate.as_deref_mut().ok_or_else(changed)?;
        Ok(WorksheetIndexedCommit { issuer: self.issuer, plan: &self.plan, cursor: &mut self.commit, addition: self.mode.has_addition().then_some(addition), candidate })
    }

    /// ♻ Quotes the start of paid planner and committer retirement.
    pub fn begin_close_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 3 * size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🛑 Seals both owners for close while the original worksheet remains available.
    pub fn begin_close(
        &mut self, parent: RetainedCloneRef<'_, XmlNode>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::begin_close_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            self.check_parent(parent, effect)?;
            if self.closing || self.commit_pending() || matches!(self.successor_attributes, SuccessorAttributes::Held(_)) || !effect.performed(1)? { return Ok(None); }
            self.plan.begin_close();
            self.commit.begin_close();
            self.closing = true;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ⛽ Quotes the same unfinished retirement child that the next original turn will drive.
    pub fn retirement_demands(&self, body: usize) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        match self.retirement_stage()? {
            IndexedRetirementStage::Commit => Ok(Some((self.commit.close_demand(body)?, self.commit.close_work_demand(body)?))),
            IndexedRetirementStage::Plan => Ok(Some((self.plan.close_demand(body)?, self.plan.close_work_demand(body)?))),
            IndexedRetirementStage::Finished => Ok(None),
        }
    }

    fn retirement_stage(&self) -> Result<IndexedRetirementStage, ValueError> {
        if !self.closing { return Err(changed()); }
        if !self.commit.terminal_is_empty() { return Ok(IndexedRetirementStage::Commit); }
        if !self.plan.terminal_is_empty() { return Ok(IndexedRetirementStage::Plan); }
        Ok(IndexedRetirementStage::Finished)
    }

    /// 🫴 Lends the first unfinished close frontier under the original worksheet authority.
    pub fn retirement(
        &mut self, parent: RetainedCloneRef<'_, XmlNode>, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<Option<WorksheetIndexedRetirement<'_>>, ValueError> {
        self.check_parent(parent, effect)?;
        self.selected_retirement()
    }

    fn selected_retirement(&mut self)->Result<Option<WorksheetIndexedRetirement<'_>>,ValueError>{
        let child = match self.retirement_stage()? {
            IndexedRetirementStage::Commit => IndexedRetirementChild::Commit(&mut self.commit),
            IndexedRetirementStage::Plan => IndexedRetirementChild::Plan(&mut self.plan),
            IndexedRetirementStage::Finished => return Ok(None),
        };
        Ok(Some(WorksheetIndexedRetirement { issuer: self.issuer, child }))
    }

    /// 📏 Quotes movement of the completed private vector into the reversible swap.
    pub fn stage_swap_demand() -> RetirementDemand { WorksheetChildrenSwap::birth_demand() }

    pub const fn stage_swap_work() -> u64 { 3 }

    /// 🧷 Stages the exact completed vector after both indexed owners have retired.
    pub fn stage_swap<S: WorksheetChildrenStorage>(
        &mut self, snapshot: RetainedCloneRef<'_, S>, parent: RetainedCloneRef<'_, XmlNode>,
        post: &mut S, target: WorksheetChildrenTarget, output: &mut Option<WorksheetChildrenSwap>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::stage_swap_demand())
                || effect.remaining_work_units()? < Self::stage_swap_work() || !effect.performed(1)?
            {
                return Ok(None);
            }
            self.check_parent(parent, effect)?;
            if !self.edit_retired() || !self.commit.complete() { return Err(changed()); }
            let candidate = self.candidate.as_deref_mut().ok_or_else(changed)?;
            WorksheetChildrenSwap::receive(snapshot, parent, post, target, candidate, output, effect).result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes movement of the private slot and any unpublished vector it still owns.
    pub fn candidate_handback_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<Box<Option<Vec<XmlNode>>>>>(), depth: 1, ..Default::default() }
    }

    /// 📤 Returns the remaining allocation to the original caller for controlled retirement.
    pub fn handback_candidate(
        &mut self, parent: RetainedCloneRef<'_, XmlNode>, output: &mut Option<Box<Option<Vec<XmlNode>>>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::candidate_handback_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            self.check_parent(parent, effect)?;
            if !self.edit_retired() || output.is_some() { return Err(changed()); }
            if self.candidate.is_none() || !effect.performed(1)? { return Ok(None); }
            *output = self.candidate.take();
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 👶 Reports the selected commit's original-controller birth.
    pub fn commit_requires_original_birth(&self) -> bool { self.commit.requires_original_birth() }
    /// 🪪 Reports whether the selected or pending commit requires its original controller.
    pub fn commit_requires_original_control(&self) -> bool { self.commit.requires_original_control() }
    /// 🌱 Advances the selected commit's original-controller birth.
    pub fn commit_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll { self.commit.close_original_birth_step(original, grant) }

    /// ⏳ Reports unfinished commit work that must recover before close starts.
    pub fn commit_pending(&self) -> bool { self.commit.advance_pending() }

    pub fn commit_complete(&self) -> bool { self.commit.complete() }

    pub fn terminal_is_empty(&self) -> bool { self.edit_retired() && self.candidate.is_none() }

    pub fn retirement_started(&self)->bool{self.closing}

    pub fn retirement_control(&self)->Result<(bool,bool),ValueError>{
        Ok(match self.retirement_stage()?{
            IndexedRetirementStage::Commit=>(self.commit.requires_original_birth(),self.commit.requires_original_control()),
            IndexedRetirementStage::Plan=>(self.plan.requires_original_birth(),self.plan.requires_original_control()),
            IndexedRetirementStage::Finished=>(false,false),
        })
    }

    pub fn retirement_original_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if let Ok(Some(mut retirement))=self.selected_retirement(){
            if retirement.requires_original_birth(){return retirement.close_original_birth_step(original,grant);}
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(changed().into()),work:0})
    }

    pub fn edit_retired(&self) -> bool {
        self.closing && self.commit.terminal_is_empty() && self.plan.terminal_is_empty()
    }

    fn check_commit_sources(&self, parent: RetainedCloneRef<'_, XmlNode>, addition: RetainedCloneRef<'_, XmlNode>) -> Result<(), ValueError> {
        if self.closing || !self.plan.ready() || self.commit.complete()
            || matches!(self.successor_attributes, SuccessorAttributes::Held(_) | SuccessorAttributes::Abandoned)
            || parent.reference_identity() != self.parent || addition.reference_identity() != self.addition
        {
            return Err(changed());
        }
        Ok(())
    }

    fn check_parent(&self, parent: RetainedCloneRef<'_, XmlNode>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.issuer == issuer(effect)? && self.parent == parent.reference_identity() { Ok(()) } else { Err(changed()) }
    }
}

/// 🪪 Holds the proved destination and added-node reference for a native commit turn.
pub struct WorksheetIndexedCommit<'work, 'source, T: RetainedClone = XmlNode> {
    pub(super) issuer: OriginalSourceTurnIssuerIdentity,
    pub(super) plan: &'work IndexedEditPlan,
    pub(super) cursor: &'work mut IndexedCollectionCommit<T>,
    pub(super) addition: Option<RetainedCloneRef<'source, T>>,
    pub(super) candidate: &'work mut Option<Vec<T>>,
}

impl<T: RetainedClone> WorksheetIndexedCommit<'_, '_, T> {
    /// 📏 Quotes the actual retained indexed collection commit.
    pub fn demand(&self, body: usize, maximum: u64) -> Result<RetirementDemand, ValueError> {
        self.cursor.demand(self.plan, self.candidate, self.addition, body, maximum)
    }

    pub fn requires_original_birth(&self) -> bool { self.cursor.requires_original_birth() }

    pub fn requires_original_control(&self) -> bool { self.cursor.requires_original_control() }

    /// 🌱 Drives the selected recursive XML owner birth with the originating loan.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        self.cursor.close_original_birth_step(original, grant)
    }

    /// 🛠 Applies or recovers one selected native turn without substituting the original node.
    pub fn advance_into<'reply>(
        &mut self, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>,
        recover: bool, original: Option<&mut OriginalRetirementCloseLoan<'_>>,
    ) -> Result<Done<'reply>, ValueError> {
        if issuer(effect)? != self.issuer || (original.is_none() && self.requires_original_control()) { return Err(changed()); }
        let addition = self.addition;
        match (recover, original) {
            (false, None) => self.cursor.advance_into(self.plan, self.candidate, addition, body, maximum, effect, reply),
            (true, None) => self.cursor.recover_advance_into(self.plan, self.candidate, addition, body, maximum, effect, reply),
            (false, Some(loan)) => self.cursor.advance_original_into(loan, self.plan, self.candidate, addition, body, maximum, effect, reply),
            (true, Some(loan)) => self.cursor.recover_advance_original_into(loan, self.plan, self.candidate, addition, body, maximum, effect, reply),
        }
    }
}

enum IndexedRetirementStage { Commit, Plan, Finished }

/// 🧹 Selects the committer before the plan and keeps pending recovery on that child.
pub(super) enum IndexedRetirementChild<'work, T: RetainedClone> {
    Commit(&'work mut IndexedCollectionCommit<T>),
    Plan(&'work mut IndexedEditPlan),
}

/// 🧼 Lends the original retirement front without exposing either cursor to the caller.
pub struct WorksheetIndexedRetirement<'work, T: RetainedClone = XmlNode> {
    pub(super) issuer: OriginalSourceTurnIssuerIdentity,
    pub(super) child: IndexedRetirementChild<'work, T>,
}

impl<T: RetainedClone> WorksheetIndexedRetirement<'_, T> {
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match &self.child {
            IndexedRetirementChild::Commit(cursor) => cursor.close_demand(body),
            IndexedRetirementChild::Plan(plan) => plan.close_demand(body),
        }
    }

    pub fn work_demand(&self, body: usize) -> Result<u64, ValueError> {
        match &self.child {
            IndexedRetirementChild::Commit(cursor) => cursor.close_work_demand(body),
            IndexedRetirementChild::Plan(plan) => plan.close_work_demand(body),
        }
    }

    pub fn requires_original_birth(&self) -> bool {
        match &self.child {
            IndexedRetirementChild::Commit(cursor) => cursor.requires_original_birth(),
            IndexedRetirementChild::Plan(plan) => plan.requires_original_birth(),
        }
    }

    pub fn requires_original_control(&self) -> bool {
        match &self.child {
            IndexedRetirementChild::Commit(cursor) => cursor.requires_original_control(),
            IndexedRetirementChild::Plan(plan) => plan.requires_original_control(),
        }
    }

    /// 🌱 Drives the selected child's original retirement birth.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        match &mut self.child {
            IndexedRetirementChild::Commit(cursor) => cursor.close_original_birth_step(original, grant),
            IndexedRetirementChild::Plan(plan) => RetainedWorkPoll::Complete(plan.close_original_birth_step(original, grant)),
        }
    }

    /// ♻️ Returns one retired step through the actual selected child's reply.
    pub fn close_into<'reply>(
        &mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>,
        recover: bool, original: Option<&mut OriginalRetirementCloseLoan<'_>>,
    ) -> Result<Done<'reply>, ValueError> {
        if issuer(effect)? != self.issuer || (original.is_none() && self.requires_original_control()) { return Err(changed()); }
        match (&mut self.child, recover, original) {
            (IndexedRetirementChild::Commit(cursor), false, None) => cursor.close_into(body, effect, reply),
            (IndexedRetirementChild::Commit(cursor), true, None) => cursor.recover_close_into(body, effect, reply),
            (IndexedRetirementChild::Commit(cursor), false, Some(loan)) => cursor.close_original_into(loan, body, effect, reply),
            (IndexedRetirementChild::Commit(cursor), true, Some(loan)) => cursor.recover_close_original_into(loan, body, effect, reply),
            (IndexedRetirementChild::Plan(plan), false, None) => plan.close_into(body, effect, reply),
            (IndexedRetirementChild::Plan(plan), true, None) => plan.recover_close_into(body, effect, reply),
            (IndexedRetirementChild::Plan(plan), false, Some(loan)) => plan.close_original_into(loan, body, effect, reply),
            (IndexedRetirementChild::Plan(plan), true, Some(loan)) => plan.recover_close_original_into(loan, body, effect, reply),
        }
    }
}

fn issuer(effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
    Ok(effect.work_source_turn().ok_or_else(changed)?.issuer())
}

fn changed() -> ValueError { ValueError::invariant("indexed worksheet insertion requires its original sources and candidate") }

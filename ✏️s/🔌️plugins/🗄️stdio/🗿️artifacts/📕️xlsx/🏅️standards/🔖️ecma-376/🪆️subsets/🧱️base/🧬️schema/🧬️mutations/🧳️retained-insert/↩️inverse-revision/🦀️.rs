//! ↩️ Source-bound post-insertion revision inputs for an authored numeric inverse.

use super::{ScalarAddressBinding, ScalarVacancyProof, xlsx_inferences::cell_address::XlsxCellVacancyAddress, xlsx_model::vocabulary::revision::{WorksheetChildInsertion, RevisionHashStream, RevisionPollTurn, poll_original_insertion_revision_seeded_guarded}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::{mem::size_of, sync::Mutex};

/// ↩️ Holds the exact numeric cell path, row retention, and original issued sources.
#[derive(Clone, Copy)]
pub struct ScalarInverseTarget {
    root: (u64, usize, usize, usize),
    inserted: (u64, usize, usize, usize),
    site: WorksheetChildInsertion,
    path: [usize; 3],
    keep_row: bool,
    unanchor: Option<usize>,
}

impl ScalarInverseTarget {
    /// 📏️ Quotes fixed insertion-site and original source binding metadata.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<Self>>() + size_of::<[usize; 3]>(), depth: 1, ..Default::default() } }
    /// 📥️ Binds a proved vacancy and the exact separately staged numeric cell or row.
    pub fn receive(proof: &ScalarVacancyProof, root: RetainedCloneRef<'_, XmlNode>, inserted: RetainedCloneRef<'_, XmlNode>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("scalar inverse target slot is occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 8 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(8)? { return Err(ValueError::invariant("scalar inverse target exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let site = proof.verified_site(root).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
        let path = match site.insertion {
            WorksheetChildInsertion::Row { sheet_data, row } => [sheet_data, row, 0],
            WorksheetChildInsertion::Cell { sheet_data, row, cell } => [sheet_data, row, cell],
        };
        *output = Some(Self { root: root.reference_identity(), inserted: inserted.reference_identity(), site: site.insertion, path, keep_row: site.keep_row, unanchor: None });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    /// 🧷 Binds the proven compound insertion and exact successor anchor removal.
    pub fn receive_with_unanchor(proof:&ScalarVacancyProof, binding:&ScalarAddressBinding, root:RetainedCloneRef<'_,XmlNode>, address:RetainedCloneRef<'_,XlsxCellVacancyAddress>, inserted:RetainedCloneRef<'_,XmlNode>, output:&mut Option<Self>, effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if output.is_some(){return Err(ValueError::invariant("scalar inverse target slot is occupied"));}let demand=Self::receive_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<8{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(8)?{return Err(ValueError::invariant("scalar inverse target exceeded Work"));}let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
        let site=proof.verified_site(root).map_err(|e|ValueError::invariant(e).with_retained_progress(receipt))?;if binding.site(root,address)!=Some(site){return Err(ValueError::invariant("scalar inverse binding changed").with_retained_progress(receipt));}let successor=binding.unanchor_successor(root,address).ok_or_else(||ValueError::invariant("scalar inverse unanchor not proved").with_retained_progress(receipt))?;
        let WorksheetChildInsertion::Cell{sheet_data,row,cell}=site.insertion else{return Err(ValueError::invariant("scalar inverse unanchor requires a cell").with_retained_progress(receipt));};
        *output=Some(Self{root:root.reference_identity(),inserted:inserted.reference_identity(),site:site.insertion,path:[sheet_data,row,cell],keep_row:site.keep_row,unanchor:Some(successor)});Ok(RetainedCloneStep::Complete(receipt))
    }

    /// 📍️ Borrows the exact post-insertion physical cell path and row retention decision.
    pub fn inverse_inputs(&self) -> ([usize; 3], bool) { (self.path, self.keep_row) }

    /// 🧮️ Runs the real retained revision driver over the bound original and staged insertion.
    /// The caller must establish that the staged node is the selected numeric insertion and keep
    /// its owner and the original source live; numeric cells have no shared-string revision suffix.
    pub async fn poll<S, F, V>(self, owner: S, select: F, turns: &Mutex<RevisionPollTurn>, validate: V) -> (S, Self, Result<ScalarInverseRevision, &'static str>)
    where S: Send + Sync, F: for<'a> FnOnce(&'a S) -> Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneRef<'a, XmlNode>)> + Send, V: Fn(&S) -> bool + Send {
        if self.unanchor.is_some() { return (owner, self, Err("compound insertion revision requires the bounded cursor")); }
        let expected = self;
        let (owner, _, result) = poll_original_insertion_revision_seeded_guarded(owner, move |source| {
            let (root, inserted) = select(source)?;
            if root.reference_identity() != expected.root || inserted.reference_identity() != expected.inserted { return None; }
            Some((root.get(), inserted.get()))
        }, self.path, RevisionHashStream::default(), turns, validate, self.site).await;
        (owner, self, result.map(|stream| ScalarInverseRevision { target: self, stream }))
    }
}

/// 🔐️ Exact post-insertion numeric revision returned by the retained driver.
#[derive(Clone, Copy)]
pub struct ScalarInverseRevision { target: ScalarInverseTarget, stream: RevisionHashStream }

impl ScalarInverseRevision {
    /// 📍️ Borrows the verified physical inverse path, row-retention decision and hash.
    pub fn inverse_inputs(&self) -> ([usize; 3], bool, u64) { (self.target.path, self.target.keep_row, self.stream.hash_value()) }
    /// 🪪️ Checks both original issued XML sources before staging the inverse address.
    pub fn matches(&self, root: RetainedCloneRef<'_, XmlNode>, inserted: RetainedCloneRef<'_, XmlNode>) -> bool {
        self.target.root == root.reference_identity() && self.target.inserted == inserted.reference_identity()
    }
}

/// 🧮️ Bounded inverse hashing over the exact issued published numeric insertion.
pub struct ScalarInverseCursor {
    target: ScalarInverseTarget,
    hash: RevisionHashStream,
    address: super::xlsx_model::vocabulary::revision::RevisionAddressCursor,
    frames: [super::xlsx_model::vocabulary::revision::RevisionTreeFrame; 4],
    complete: bool,
}

impl ScalarInverseCursor {
    /// 📏️ Quotes fixed cursor and frame custody without allocating.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() } }

    /// 📥️ Starts with the exact source-bound inverse target.
    pub fn receive(target: ScalarInverseTarget, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("scalar inverse cursor slot is occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar inverse cursor receive exceeded Work")); }
        *output = Some(Self { target, hash: Default::default(), address: Default::default(), frames: Default::default(), complete: false });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// ⛽️ Quotes the fixed source validation and bounded numeric traversal work.
    pub const fn advance_work() -> u64 { 18 }

    /// 📏️ Quotes bounded metadata and frame writes for the requested traversal work.
    pub fn advance_demand(maximum: usize) -> Result<RetirementDemand, ValueError> {
        let copied = maximum.checked_mul(size_of::<super::xlsx_model::vocabulary::revision::RevisionTreeFrame>()).and_then(|v| v.checked_add(size_of::<Self>())).ok_or_else(|| ValueError::invariant("scalar inverse cursor quote overflow"))?;
        Ok(RetirementDemand { copy_bytes: copied, depth: 1, ..Default::default() })
    }

    /// 📏️ Quotes the complete next funded traversal turn.
    pub fn next_demand() -> Result<(RetirementDemand, u64), ValueError> { Ok((Self::advance_demand(16)?, Self::advance_work())) }

    /// ⏭️ Reborrows the original worksheet and exact published node for a bounded hash turn.
    pub fn advance(&mut self, root: RetainedCloneRef<'_, XmlNode>, inserted: RetainedCloneRef<'_, XmlNode>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<RetainedCloneStep> {
        use super::xlsx_model::vocabulary::revision::{RevisionTreeStatus, WorksheetInsertionView};
        let before = effect.performed_work();
        let result = (|| {
            if self.target.root != root.reference_identity() || self.target.inserted != inserted.reference_identity() { return Err(ValueError::invariant("scalar inverse cursor source changed")); }
            if self.complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let budget = maximum.saturating_sub(2).min(16).min(usize::try_from(effect.remaining_work_units()?.saturating_sub(2)).unwrap_or(usize::MAX));
            if budget < 16 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let demand = Self::advance_demand(budget)?;
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(2)? { return Err(ValueError::invariant("scalar inverse source check exceeded Work")); }
            let view = match self.target.unanchor { Some(index) => WorksheetInsertionView::with_unanchored_successor(root.get(), inserted.get(), self.target.site, index), None => WorksheetInsertionView::new(root.get(), inserted.get(), self.target.site) }.map_err(ValueError::invariant)?;
            let (work, status) = match self.address.advance_in(&mut self.hash, &view, &self.target.path, &mut self.frames, budget) {
                Ok(result) => result,
                Err(error) => { let _ = effect.performed(budget as u64)?; return Err(ValueError::invariant(error).with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })); }
            };
            if work > budget || !effect.performed(work as u64)? { return Err(ValueError::invariant("scalar inverse traversal exceeded Work")); }
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: Self::advance_demand(work)?.copy_bytes, ..Default::default() };
            if matches!(status, RevisionTreeStatus::NeedFrames(_) | RevisionTreeStatus::NeedBudget(_)) {
                return Err(ValueError::invariant("numeric inverse exceeds its bounded constructed cell traversal").with_retained_progress(receipt));
            }
            self.complete = matches!(status, RevisionTreeStatus::Complete);
            Ok(if self.complete { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🔐️ Returns the completed numeric revision under the same issued node sources.
    pub fn revision(&self, root: RetainedCloneRef<'_, XmlNode>, inserted: RetainedCloneRef<'_, XmlNode>) -> Option<ScalarInverseRevision> {
        (self.complete && self.target.root == root.reference_identity() && self.target.inserted == inserted.reference_identity()).then_some(ScalarInverseRevision { target: self.target, stream: self.hash })
    }

    /// ♻️ Returns the allocation-free completed or cancelled cursor under a paid effect.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar inverse cursor retirement exceeded Work")); }
        *output = None;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

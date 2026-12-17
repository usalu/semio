//! 📦 Owned original parents for a movable post-insertion cell-revision future.

use super::{NumericPreview, OriginalTurnFailure, OriginalWorksheetRead, RetirementDemand, StepContext, ValueError, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, receive_original_retained_work, size_of};
use super::{DestinationProof, stable_preview::StableNumericPreview};
use semio_plugin::retained_command::__job::OriginalSourceBinding;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::revision::{poll_original_insertion_revision_seeded_guarded, RevisionHashStream, RevisionPollTurn, WorksheetChildInsertion, XmlNode}};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::{array_creation_transfer::ArrayCreationTransfer, insertion_revision::InsertionRevisionOutput};
use std::{future::{Future, poll_fn}, sync::{Arc, Mutex}, task::Poll};

/// 📦 Original parent owners moved together into the cell revision instead of borrowed from its caller.
/// The preview must have been boxed before issuing the destination witness.
pub struct CellRevisionParents {
    proof: Option<InsertionRevisionOutput>,
    witness: Option<DestinationProof>,
    preview: Option<StableNumericPreview>,
    creation: Option<ArrayCreationTransfer>,
    owner: Option<Arc<XlsxSnapshot>>,
    generation: u64,
    revision: [u8; 32],
    site: WorksheetChildInsertion,
    path: [usize; 3],
    settled: bool,
}

impl Drop for CellRevisionParents {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.is_empty(), "cell revision parents need paid handback");
    }
}

/// 🧺 Original slots used for a paid transfer or return of the parent owners.
pub struct CellRevisionParentSlots<'a> {
    pub proof: &'a mut Option<InsertionRevisionOutput>,
    pub witness: &'a mut Option<DestinationProof>,
    pub preview: &'a mut Option<StableNumericPreview>,
    pub creation: &'a mut Option<ArrayCreationTransfer>,
    pub owner: &'a mut Option<Arc<XlsxSnapshot>>,
}

impl CellRevisionParents {
    /// 📏 Quotes movement of all original parent slots into the pending revision.
    pub fn transfer_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<InsertionRevisionOutput>>() + size_of::<Option<DestinationProof>>() + size_of::<Option<StableNumericPreview>>() + size_of::<Option<ArrayCreationTransfer>>() + size_of::<Option<Arc<XlsxSnapshot>>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 📥 Admits the exact already-boxed preview and its original insertion and cache proofs.
    pub fn receive(slots: CellRevisionParentSlots<'_>, generation: u64, revision: [u8; 32], output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(ValueError::invariant("owned cell revision slot occupied").into()); }
        let proof = slots.proof.as_ref().ok_or_else(|| ValueError::invariant("insertion proof missing"))?;
        let witness = slots.witness.as_ref().ok_or_else(|| ValueError::invariant("destination witness missing"))?;
        let preview = slots.preview.as_ref().and_then(StableNumericPreview::get).ok_or_else(|| ValueError::invariant("stable numeric preview missing"))?;
        let creation = slots.creation.as_ref().ok_or_else(|| ValueError::invariant("creation proof missing"))?;
        let owner = slots.owner.as_ref().ok_or_else(|| ValueError::invariant("snapshot owner missing"))?;
        let (site, path) = authenticate_parents(proof, witness, preview, creation, owner, generation, revision, cx)?;
        let demand = Self::transfer_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let proof = slots.proof.as_ref().expect("proof checked");
            let witness = slots.witness.as_ref().expect("witness checked");
            let preview = slots.preview.as_ref().and_then(StableNumericPreview::get).expect("preview checked");
            let creation = slots.creation.as_ref().expect("creation checked");
            let owner = slots.owner.as_ref().expect("owner checked");
            if authenticate_parents(proof, witness, preview, creation, owner, generation, revision, cx)? != (site, path) { return Err(ValueError::invariant("owned cell revision selection changed")); }
            *output = Some(Self { proof: slots.proof.take(), witness: slots.witness.take(), preview: slots.preview.take(), creation: slots.creation.take(), owner: slots.owner.take(), generation, revision, site, path, settled: false });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }

    pub(super) fn current(&self, cx: &StepContext<'_>) -> Result<&OriginalWorksheetRead, ValueError> {
        if !self.settled { return Err(ValueError::invariant("owned cell revision receipt requires retirement")); }
        let proof = self.proof.as_ref().ok_or_else(|| ValueError::invariant("insertion proof missing"))?;
        let witness = self.witness.as_ref().ok_or_else(|| ValueError::invariant("destination witness missing"))?;
        let preview = self.preview.as_ref().and_then(StableNumericPreview::get).ok_or_else(|| ValueError::invariant("stable numeric preview missing"))?;
        let creation = self.creation.as_ref().ok_or_else(|| ValueError::invariant("creation proof missing"))?;
        let owner = self.owner.as_ref().ok_or_else(|| ValueError::invariant("snapshot owner missing"))?;
        if authenticate_parents(proof, witness, preview, creation, owner, self.generation, self.revision, cx)? != (self.site, self.path) { return Err(ValueError::invariant("owned cell revision source changed")); }
        proof.authenticated_read(self.generation, self.revision, owner, cx)
    }

    fn tree(&self) -> Option<(&XmlNode, &XmlNode)> { self.proof.as_ref()?.cell_revision_tree() }
    fn tree_current(&self) -> bool { self.settled && self.proof.as_ref().is_some_and(InsertionRevisionOutput::cell_revision_current) }
    fn is_empty(&self) -> bool { self.proof.is_none() && self.witness.is_none() && self.preview.is_none() && self.creation.is_none() && self.owner.is_none() }

    /// 🔎 Borrows the current original read before parents enter the pinned future.
    pub fn original_read(&self, cx: &StepContext<'_>) -> Result<&OriginalWorksheetRead, ValueError> { self.current(cx) }

    /// ♻️ Borrows the same original read during stale-safe parent retirement.
    pub fn original_retirement_read(&self, cx: &StepContext<'_>) -> Result<&OriginalWorksheetRead, ValueError> {
        self.proof.as_ref().ok_or_else(|| ValueError::invariant("insertion proof missing"))?.retirement_read(cx)
    }

    /// 🔐 Rechecks the original read and stable parent identities.
    pub fn authenticate(&self, cx: &StepContext<'_>) -> Result<[usize; 3], ValueError> { self.current(cx)?; Ok(self.path) }

    /// ♻️ Returns every original parent into empty slots under original retirement.
    pub fn handback(input: &mut Option<Self>, slots: CellRevisionParentSlots<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = input.as_ref() else { return Ok(true) };
        value.proof.as_ref().ok_or_else(|| ValueError::invariant("insertion proof missing"))?.retirement_read(cx)?;
        if slots.proof.is_some() || slots.witness.is_some() || slots.preview.is_some() || slots.creation.is_some() || slots.owner.is_some() { return Err(ValueError::invariant("owned cell revision handback slots occupied").into()); }
        let demand = Self::transfer_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mut value = input.take().expect("parent checked");
            *slots.proof = value.proof.take(); *slots.witness = value.witness.take(); *slots.preview = value.preview.take(); *slots.creation = value.creation.take(); *slots.owner = value.owner.take();
            drop(value);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(input.is_none())
    }
}

/// 🔐 Detached issuer identity for polling while the future owns the original parents.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct OwnedRevisionAuthority {
    binding: OriginalSourceBinding,
    lease: (usize, u16, u64),
    snapshot: usize,
    preview: usize,
    formula: (usize, usize),
    path: [usize; 3],
    site: WorksheetChildInsertion,
    generation: u64,
    revision: [u8; 32],
}

impl OwnedRevisionAuthority {
    pub(super) fn receive(parents: &CellRevisionParents, cx: &StepContext<'_>) -> Result<Self, ValueError> {
        parents.current(cx)?;
        let witness = parents.witness.as_ref().ok_or_else(|| ValueError::invariant("destination witness missing"))?;
        Ok(Self { binding: witness.facts().binding, lease: witness.facts().lease, snapshot: witness.facts().snapshot, preview: witness.facts().preview, formula: witness.facts().formula, path: parents.path, site: parents.site, generation: parents.generation, revision: parents.revision })
    }

    pub(super) fn current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx) { return Err(ValueError::invariant("owned cell revision issuer changed")); }
        Ok(())
    }

    pub(super) fn retirement(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        self.current(cx)?;
        if !cx.original_retirement_active() { return Err(ValueError::invariant("owned cell revision requires original retirement")); }
        Ok(())
    }

    pub(super) fn same(&self, other: &Self) -> bool { self == other }

    pub(super) fn matches(&self, parents: &CellRevisionParents) -> bool {
        parents.witness.as_ref().is_some_and(|witness| witness.facts().binding == self.binding && witness.facts().lease == self.lease && witness.facts().snapshot == self.snapshot && witness.facts().preview == self.preview && witness.facts().formula == self.formula)
            && parents.path == self.path && parents.site == self.site && parents.generation == self.generation && parents.revision == self.revision
    }
}

fn authenticate_parents(proof: &InsertionRevisionOutput, witness: &DestinationProof, preview: &NumericPreview, creation: &ArrayCreationTransfer, owner: &Arc<XlsxSnapshot>, generation: u64, revision: [u8; 32], cx: &StepContext<'_>) -> Result<(WorksheetChildInsertion, [usize; 3]), ValueError> {
    let read = proof.authenticated_read(generation, revision, owner, cx)?;
    if !witness.matches(read, generation, revision, owner, preview, cx) || proof.staged_formula_identity(generation, revision, owner, cx)? != witness.facts().formula { return Err(ValueError::invariant("owned cell revision witness changed")); }
    let original = preview.original_creation_preview(read, generation, revision, owner, cx)?;
    if !creation.authenticate(proof, original, generation, revision, owner, cx)? { return Err(ValueError::invariant("owned cell revision creation changed")); }
    let (_, node, site) = proof.authenticate(generation, revision, owner, cx)?;
    let location = witness.facts();
    let path = match (location.row, site) {
        (None, WorksheetChildInsertion::Row { sheet_data, row }) if sheet_data == location.sheet_data && row == location.child => [sheet_data, row, 0],
        (Some(expected), WorksheetChildInsertion::Cell { sheet_data, row, cell }) if sheet_data == location.sheet_data && row == expected && cell == location.child => [sheet_data, row, cell],
        _ => return Err(ValueError::invariant("owned cell revision site changed")),
    };
    let cell = match site { WorksheetChildInsertion::Cell { .. } => node, WorksheetChildInsertion::Row { .. } => match node { XmlNode::Element { children, .. } if children.len() == 1 => &children[0], _ => return Err(ValueError::invariant("inserted row changed")) } };
    let XmlNode::Element { attrs, .. } = cell else { return Err(ValueError::invariant("inserted cell changed")) };
    let [address] = attrs.as_slice() else { return Err(ValueError::invariant("inserted cell attributes changed")) };
    if address.name != "r" || address.value != witness.reference() { return Err(ValueError::invariant("inserted cell reference changed")); }
    Ok((site, path))
}

/// 📦 Returns the same parent owners and result when the owned future completes or is cancelled.
pub struct OwnedCellRevisionOutput {
    pub(super) parents: Option<CellRevisionParents>,
    pub(super) control: Option<Arc<Mutex<RevisionPollTurn>>>,
    result: Option<Result<RevisionHashStream, &'static str>>,
    pub(super) published: bool,
    settled: bool,
}

impl Drop for OwnedCellRevisionOutput {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.parents.is_none() && self.control.is_none(), "owned cell revision output needs paid handback");
    }
}

impl OwnedCellRevisionOutput {
    /// 📏 Quotes publication of the successfully settled owned revision.
    pub fn publish_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<bool>(), depth: 1, ..Default::default() } }

    /// 📤 Publishes the already-returned successful revision under its original issuer.
    pub fn publish(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled { return Err(ValueError::invariant("owned cell revision receipt requires retirement").into()); }
        let parents = self.parents.as_ref().ok_or_else(|| ValueError::invariant("owned cell revision parents missing"))?;
        parents.current(cx)?;
        if self.result.as_ref().is_none_or(Result::is_err) { return Err(ValueError::invariant("owned cell revision did not succeed").into()); }
        if self.published { return Ok(true); }
        let demand = Self::publish_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.parents.as_ref().expect("parents checked").current(cx)?;
            self.settled = false;
            self.published = true;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(self.published)
    }

    /// 🔐 Borrows a published result with its exact original parents.
    pub fn authenticate(&self, cx: &StepContext<'_>) -> Result<(&CellRevisionParents, &RevisionHashStream), ValueError> {
        if !self.settled || !self.published { return Err(ValueError::invariant("owned cell revision output is not published")); }
        let parents = self.parents.as_ref().ok_or_else(|| ValueError::invariant("owned cell revision parents missing"))?;
        parents.current(cx)?;
        let stream = self.result.as_ref().ok_or_else(|| ValueError::invariant("owned cell revision result missing"))?.as_ref().map_err(|error| ValueError::invariant(*error))?;
        Ok((parents, stream))
    }

    pub(super) fn authenticates_absence(&self, certificate: &super::owned_formula_presence::NoFormulaCertificate, cx: &StepContext<'_>) -> Result<bool, ValueError> {
        let (parents, _) = self.authenticate(cx)?;
        let proof = parents.proof.as_ref().ok_or_else(|| ValueError::invariant("insertion proof missing"))?;
        let owner = parents.owner.as_ref().ok_or_else(|| ValueError::invariant("snapshot owner missing"))?;
        certificate.matches(proof, parents.generation, parents.revision, owner, cx)
    }

    pub(super) fn range_cache_source<'a>(&'a self, cx: &StepContext<'_>) -> Result<semio_s_artifact_stdio_xlsx_base_range_cache::RangeCacheSource<'a>, ValueError> {
        let (parents, _) = self.authenticate(cx)?;
        let read = parents.current(cx)?;
        let Some(DestinationProof::Range(placement)) = parents.witness.as_ref() else {
            return Err(ValueError::invariant("range cache requires a range destination"));
        };
        Ok(semio_s_artifact_stdio_xlsx_base_range_cache::RangeCacheSource {
            placement,
            read,
            generation: parents.generation,
            revision: parents.revision,
            owner: parents.owner.as_ref().ok_or_else(|| ValueError::invariant("snapshot owner missing"))?,
            preview: parents.preview.as_ref().and_then(StableNumericPreview::get).ok_or_else(|| ValueError::invariant("stable numeric preview missing"))?,
        })
    }

    pub(super) fn address_details<'a>(&'a self, cx: &StepContext<'_>) -> Result<(OwnedRevisionAuthority, &'a semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XlsxWorksheetAddress, u64, [usize; 3]), ValueError> {
        let (parents, stream) = self.authenticate(cx)?;
        let read = parents.current(cx)?;
        let preview = parents.preview.as_ref().and_then(StableNumericPreview::get).ok_or_else(|| ValueError::invariant("stable numeric preview missing"))?;
        let owner = parents.owner.as_ref().ok_or_else(|| ValueError::invariant("snapshot owner missing"))?;
        let original = preview.original_creation_preview(read, parents.generation, parents.revision, owner, cx)?;
        let (worksheet, _) = original.inverse_source(read.snapshot()).map_err(ValueError::invariant)?;
        let witness = parents.witness.as_ref().ok_or_else(|| ValueError::invariant("destination witness missing"))?;
        if std::ptr::from_ref(worksheet) as usize != witness.facts().worksheet { return Err(ValueError::invariant("cell revision worksheet identity changed")); }
        Ok((OwnedRevisionAuthority::receive(parents, cx)?, worksheet, stream.hash_value(), parents.path))
    }

    pub(super) fn mutation_details<'a>(&'a self, cx: &StepContext<'_>) -> Result<(OwnedRevisionAuthority, &'a DestinationProof, &'a semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XlsxWorksheetAddress, [&'a XmlNode; 4], u64, [usize; 3]), ValueError> {
        let (authority, worksheet, hash, path) = self.address_details(cx)?;
        let parents = self.parents.as_ref().ok_or_else(|| ValueError::invariant("owned cell revision parents missing"))?;
        let witness = parents.witness.as_ref().ok_or_else(|| ValueError::invariant("destination witness missing"))?;
        let proof = parents.proof.as_ref().ok_or_else(|| ValueError::invariant("insertion proof missing"))?;
        let (root, staged) = proof.cell_revision_tree().ok_or_else(|| ValueError::invariant("cell revision tree changed"))?;
        let XmlNode::Element { children, .. } = root else { return Err(ValueError::invariant("cell revision root changed")) };
        let data = children.get(path[0]).ok_or_else(|| ValueError::invariant("cell revision data changed"))?;
        let (row, cell) = match parents.site {
            WorksheetChildInsertion::Row { .. } => {
                let XmlNode::Element { children, .. } = staged else { return Err(ValueError::invariant("cell revision row changed")) };
                (staged, children.first().ok_or_else(|| ValueError::invariant("cell revision cell missing"))?)
            },
            WorksheetChildInsertion::Cell { row, .. } => {
                let XmlNode::Element { children, .. } = data else { return Err(ValueError::invariant("cell revision data changed")) };
                (children.get(row).ok_or_else(|| ValueError::invariant("cell revision row changed"))?, staged)
            },
        };
        Ok((authority, witness, worksheet, [root, data, row, cell], hash, path))
    }

    pub(super) fn retirement_authority(&self, cx: &StepContext<'_>) -> Result<&CellRevisionParents, ValueError> {
        let parents = self.parents.as_ref().ok_or_else(|| ValueError::invariant("owned cell revision parents missing"))?;
        parents.original_retirement_read(cx)?;
        Ok(parents)
    }

    /// 📏 Quotes movement of the parents, original control and result into separate slots.
    pub fn split_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<CellRevisionParents>>() + size_of::<Option<Arc<Mutex<RevisionPollTurn>>>>() + size_of::<Option<Result<RevisionHashStream, &'static str>>>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Returns the exact result and owners under their original retirement issuer.
    pub fn split(input: &mut Option<Self>, parents: &mut Option<CellRevisionParents>, control: &mut Option<Arc<Mutex<RevisionPollTurn>>>, result: &mut Option<Result<RevisionHashStream, &'static str>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = input.as_ref() else { return Ok(true) };
        value.parents.as_ref().and_then(|parents| parents.proof.as_ref()).ok_or_else(|| ValueError::invariant("owned cell revision parents missing"))?.retirement_read(cx)?;
        if parents.is_some() || control.is_some() || result.is_some() { return Err(ValueError::invariant("owned cell revision return slots occupied").into()); }
        let demand = Self::split_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mut value = input.take().expect("output checked");
            *parents = value.parents.take(); *control = value.control.take(); *result = value.result.take();
            drop(value);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result: turn, work })?;
        Ok(input.is_none())
    }
}

/// 🧵 Runs the existing insertion hash with all parent owners inside the movable future.
pub async fn run_owned(parents: CellRevisionParents, control: Arc<Mutex<RevisionPollTurn>>) -> OwnedCellRevisionOutput {
    let turns = control.as_ref();
    let path = parents.path; let site = parents.site;
    let (parents, _, result) = poll_original_insertion_revision_seeded_guarded(parents, CellRevisionParents::tree, path, RevisionHashStream::default(), turns, CellRevisionParents::tree_current, site).await;
    let copy_bytes = size_of::<OwnedCellRevisionOutput>() + size_of::<CellRevisionParents>();
    let mut announced = false;
    let result = poll_fn(|_| {
        let mut turn = turns.lock().expect("single owned cell revision driver");
        if !announced { announced = true; turn.return_copy_bytes = copy_bytes; return Poll::Pending; }
        let (funded, copy, _, _) = turn.take_grants();
        if !funded { return Poll::Pending; }
        turn.copy_required = copy_bytes;
        if copy < copy_bytes { return Poll::Pending; }
        turn.work = 1; turn.copied = copy_bytes; turn.return_copy_bytes = 0;
        Poll::Ready(if turn.cancel { Err("cell revision cancelled") } else if !parents.tree_current() { Err("cell revision source changed") } else { result })
    }).await;
    OwnedCellRevisionOutput { parents: Some(parents), control: Some(control), result: Some(result), published: false, settled: true }
}

/// 📐 Reports the exact owned revision future layout for a separately funded pinned allocation.
pub fn future_layout() -> std::alloc::Layout {
    fn layout<F: Future<Output = OwnedCellRevisionOutput> + Send>(_: fn(CellRevisionParents, Arc<Mutex<RevisionPollTurn>>) -> F) -> std::alloc::Layout { std::alloc::Layout::new::<F>() }
    layout(run_owned)
}

#[path = "cell-owned-birth.rs"]
pub mod birth;
#[path = "cell-owned-driver.rs"]
pub mod driver;

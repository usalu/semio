//! 📚 Authenticates the workbook part and root issued by an original XLSX snapshot.

use semio_framework_value::{
    native_decoding::allocate_empty_vec,
    retained_clone::{
        retained_clone_grant_admits, OriginalEffectCallbackMode, OriginalEffectInvocationIdentity,
        OriginalSourceTurnIssuerIdentity, RetainedCloneRef,
    },
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind,
};
use super::{WorkbookRelationshipCursor, WorksheetPartCursor, XmlPartPaths};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip_opc::opc::{OpcPackage, RelationshipTargetCursor};
use std::mem::{size_of, ManuallyDrop};

type Identity = (u64, usize, usize, usize);
const TURN_UNITS: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Relationship, Allocate, Initialize, Normalize, Part, Ready }

/// 🗂 Lends the actual package and typed XML parts of one original workbook snapshot.
pub trait WorkbookPartStorage {
    type Part: WorkbookXmlPart;

    fn opc_package(&self) -> &OpcPackage;
    fn xml_part_at(&self, index: usize) -> Option<&Self::Part>;
}

/// 📄 Lends the stored part path and workbook root from the same typed part.
pub trait WorkbookXmlPart {
    fn part_path(&self) -> &str;
    fn root_element(&self) -> Option<&XmlNode>;
}

impl<S: WorkbookPartStorage> XmlPartPaths for S {
    fn part_path_at(&self, index: usize) -> Option<&str> {
        self.xml_part_at(index).map(WorkbookXmlPart::part_path)
    }
}

/// 📑 Lends the exact original part and workbook root after bounded discovery.
pub struct WorkbookPart<'a, P> {
    index: usize,
    part: RetainedCloneRef<'a, P>,
    root: RetainedCloneRef<'a, XmlNode>,
    issuer: OriginalSourceTurnIssuerIdentity,
}

impl<'a, P> WorkbookPart<'a, P> {
    pub fn index(&self) -> usize { self.index }

    pub fn part(&self) -> RetainedCloneRef<'a, P> { self.part }

    pub fn root(&self) -> RetainedCloneRef<'a, XmlNode> { self.root }

    pub fn issued_by(&self, issuer: OriginalSourceTurnIssuerIdentity) -> bool { self.issuer == issuer }
}

/// 🧾 Records the workbook projections paid by one suspended original invocation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct WorkbookProjectionReceipt {
    invocation: OriginalEffectInvocationIdentity,
    index: usize,
    part: Identity,
    root: Identity,
}

/// 🚦 Distinguishes a funded scan from a selected original part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbookSourceStep { Progress, Ready }

/// 🧳 Keeps paid normalization storage and index proof bound to one original Source.
pub struct StoreWorkbookSource {
    source: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    relationship: WorkbookRelationshipCursor,
    target: RelationshipTargetCursor,
    part: WorksheetPartCursor,
    path: ManuallyDrop<Option<Vec<u8>>>,
    phase: Phase,
}

impl StoreWorkbookSource {
    /// 📏 Quotes fixed owner admission.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🎟 Admits one existing snapshot projection under its current Source issuer.
    pub fn receive<S: WorkbookPartStorage>(
        snapshot: RetainedCloneRef<'_, S>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(changed()); }
            let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
            let demand = Self::birth_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            *output = Some(Self {
                source: snapshot.reference_identity(), issuer, relationship: Default::default(), target: Default::default(),
                part: Default::default(), path: ManuallyDrop::new(None), phase: Phase::Relationship,
            });
            Ok(Some(mark(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the next selected cursor action or path allocation.
    pub fn quote<S: WorkbookPartStorage>(&self, snapshot: RetainedCloneRef<'_, S>, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        self.check(snapshot)?;
        if maximum == 0 { return Ok((RetirementDemand::default(), 0)); }
        let units = maximum.min(TURN_UNITS);
        let cursor = size_of::<Phase>();
        Ok(match self.phase {
            Phase::Relationship => (fixed(size_of::<WorkbookRelationshipCursor>() + cursor), units as u64),
            Phase::Allocate => {
                let capacity_bytes = self.target_capacity(snapshot.get())?;
                (RetirementDemand { capacity_bytes, ..fixed(size_of::<Option<Vec<u8>>>() + cursor) }, 1)
            }
            Phase::Initialize => {
                let need = self.target_capacity(snapshot.get())?.saturating_sub(self.path.as_ref().ok_or_else(changed)?.len());
                let count = units.min(need);
                (fixed(count + size_of::<usize>() + cursor), count.max(1) as u64)
            }
            Phase::Normalize => (fixed(units + size_of::<RelationshipTargetCursor>() + cursor), units as u64),
            Phase::Part => (fixed(size_of::<WorksheetPartCursor>() + cursor), units as u64),
            Phase::Ready => (RetirementDemand::default(), 0),
        })
    }

    /// ⏭ Pays for a bounded scan, one buffer stage or original-part lookup.
    pub fn advance<S: WorkbookPartStorage>(
        &mut self, snapshot: RetainedCloneRef<'_, S>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<(WorkbookSourceStep, RetainedCloneProgress)> {
        let before = effect.performed_work();
        let result = (|| {
            self.check_effect(snapshot, effect)?;
            if self.phase == Phase::Ready { return Ok((WorkbookSourceStep::Ready, Default::default())); }
            let (demand, work) = self.quote(snapshot, maximum)?;
            if !pay(effect, demand, work)? { return Ok((WorkbookSourceStep::Progress, Default::default())); }
            let progress = mark(RetirementDemand { capacity_bytes: 0, ..demand });
            let source = snapshot.get();
            let units = maximum.min(TURN_UNITS);
            let step: Result<(), ValueError> = (|| {
                match self.phase {
                    Phase::Relationship => {
                        if self.relationship.advance(source.opc_package(), units).1 {
                            self.relationship.target(source.opc_package()).ok_or_else(missing_relationship)?;
                            self.phase = Phase::Allocate;
                        }
                    }
                    Phase::Allocate => {
                        let path = allocate_empty_vec(demand.capacity_bytes, effect.actual())?;
                        *self.path = Some(path);
                        self.phase = Phase::Initialize;
                    }
                    Phase::Initialize => {
                        let need = self.target_capacity(source)?;
                        let path = self.path.as_mut().ok_or_else(changed)?;
                        let length = path.len().checked_add(units).ok_or_else(changed)?.min(need);
                        if length > path.capacity() { return Err(changed()); }
                        path.resize(length, 0);
                        if length == need { self.phase = Phase::Normalize; }
                    }
                    Phase::Normalize => {
                        let target = self.relationship.target(source.opc_package()).ok_or_else(missing_relationship)?;
                        let path = self.path.as_mut().ok_or_else(changed)?;
                        let mut remaining = units;
                        if self.target.advance(b"", target, path, &mut remaining) { self.phase = Phase::Part; }
                    }
                    Phase::Part => {
                        let path = self.path.as_ref().ok_or_else(changed)?;
                        let range = self.target.result_range(path.len()).ok_or_else(changed)?;
                        if self.part.advance(source, &path[range], units).1 {
                            let index = self.part.part_index().ok_or_else(missing_part)?;
                            source.xml_part_at(index).and_then(WorkbookXmlPart::root_element).ok_or_else(missing_root)?;
                            self.phase = Phase::Ready;
                        }
                    }
                    Phase::Ready => return Err(changed()),
                }
                Ok(())
            })();
            step.map_err(|error| error.with_retained_progress(progress))?;
            let progress = RetainedCloneProgress { retained_capacity_bytes: demand.capacity_bytes, ..progress };
            Ok((if self.phase == Phase::Ready { WorkbookSourceStep::Ready } else { WorkbookSourceStep::Progress }, progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🧭 Indicates that the relationship target is available before XML lookup completes.
    pub fn normalization_complete(&self) -> bool { matches!(self.phase, Phase::Part | Phase::Ready) }

    /// 📍 Lends the exact normalized relationship target for a bounded comparison on its owning Source.
    pub fn normalized_path<S>(
        &self, snapshot: RetainedCloneRef<'_, S>, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<&[u8], ValueError> {
        self.check_effect(snapshot, effect)?;
        self.selected_path()
    }

    fn selected_path(&self) -> Result<&[u8], ValueError> {
        if !self.normalization_complete() { return Err(changed()); }
        let path = self.path.as_ref().ok_or_else(changed)?;
        let range = self.target.result_range(path.len()).ok_or_else(changed)?;
        path.get(range).ok_or_else(changed)
    }

    /// 📏 Quotes the two original projections needed by a workbook child owner.
    pub fn projection_quote<S: WorkbookPartStorage>() -> Result<(RetirementDemand, u64), ValueError> {
        let (part, part_work) = projection_quote::<S, S::Part>()?;
        let (root, root_work) = projection_quote::<S::Part, XmlNode>()?;
        let demand = RetirementDemand {
            copy_bytes: part.copy_bytes.checked_add(root.copy_bytes).ok_or_else(changed)?,
            depth: part.depth.max(root.depth),
            ..Default::default()
        };
        Ok((demand, part_work.checked_add(root_work).ok_or_else(changed)?))
    }

    /// 🪢 Projects the selected part and root with the same original cursor authority.
    pub fn project<'a, S: WorkbookPartStorage>(
        &self, snapshot: RetainedCloneRef<'a, S>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(WorkbookPart<'a, S::Part>, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            self.check_effect(snapshot, effect)?;
            if self.phase != Phase::Ready { return Err(changed()); }
            let index = self.part.part_index().ok_or_else(changed)?;
            let (demand, work) = Self::projection_quote::<S>()?;
            if !granted(effect, demand, work)? { return Ok(None); }
            let (part, moved) = project_store_field(snapshot, index, effect, |source| source.xml_part_at(index).ok_or_else(missing_part))?
                .ok_or_else(changed)?;
            let (root, receipt) = project_store_field(part, 1, effect, |source| source.root_element().ok_or_else(missing_root))
                .and_then(|projection| projection.ok_or_else(changed))
                .map_err(|error| error.with_retained_progress(moved))?;
            Ok(Some((WorkbookPart { index, part, root, issuer: self.issuer }, moved.saturating_add(receipt))))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 💸 Quotes fresh workbook projections and their recovery receipt.
    pub fn projection_action_quote<S: WorkbookPartStorage>() -> Result<(RetirementDemand, u64), ValueError> {
        let (mut demand, work) = Self::projection_quote::<S>()?;
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<WorkbookProjectionReceipt>()).ok_or_else(changed)?;
        Ok((demand, work.checked_add(1).ok_or_else(changed)?))
    }

    /// 🧾 Pays for the selected projections and binds their receipt to the receiving invocation.
    pub fn project_action<'a, S: WorkbookPartStorage>(
        &self, snapshot: RetainedCloneRef<'a, S>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(WorkbookPart<'a, S::Part>, WorkbookProjectionReceipt, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let invocation = action_identity(effect, OriginalEffectCallbackMode::Receive)?;
            let (demand, work) = Self::projection_action_quote::<S>()?;
            if !granted(effect, demand, work)? { return Ok(None); }
            let Some((part, progress)) = self.project(snapshot, effect).result? else { return Err(changed()); };
            if !effect.performed(1).map_err(|error| error.with_retained_progress(progress))? {
                return Err(changed().with_retained_progress(progress));
            }
            let receipt = WorkbookProjectionReceipt {
                invocation, index: part.index, part: part.part.reference_identity(), root: part.root.reference_identity(),
            };
            Ok(Some((part, receipt, progress.saturating_add(mark(fixed(size_of::<WorkbookProjectionReceipt>()))))))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ↩ Reborrows the exact paid projections for the original invocation's recovery callback.
    pub fn recover_project_action<'a, S: WorkbookPartStorage>(
        &self, snapshot: RetainedCloneRef<'a, S>, receipt: WorkbookProjectionReceipt, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<WorkbookPart<'a, S::Part>, ValueError> {
        self.check_effect(snapshot, effect)?;
        if action_identity(effect, OriginalEffectCallbackMode::Recover)? != receipt.invocation { return Err(changed()); }
        let part = self.selected_part(snapshot)?;
        if (part.index, part.part.reference_identity(), part.root.reference_identity()) != (receipt.index, receipt.part, receipt.root) {
            return Err(changed());
        }
        Ok(part)
    }

    /// 👁 Lends the selected projections within a read-only demand callback.
    pub fn with_quote_part<S: WorkbookPartStorage, R>(
        &self, snapshot: RetainedCloneRef<'_, S>,
        quote: impl for<'a> FnOnce(WorkbookPart<'a, S::Part>) -> Result<R, ValueError>,
    ) -> Result<R, ValueError> {
        quote(self.selected_part(snapshot)?)
    }

    fn selected_part<'a, S: WorkbookPartStorage>(
        &self, snapshot: RetainedCloneRef<'a, S>,
    ) -> Result<WorkbookPart<'a, S::Part>, ValueError> {
        self.check(snapshot)?;
        if self.phase != Phase::Ready { return Err(changed()); }
        let index = self.part.part_index().ok_or_else(changed)?;
        let part = snapshot.try_project(index, |source| source.xml_part_at(index).ok_or_else(missing_part))?;
        let root = part.try_project(1, |source| source.root_element().ok_or_else(missing_root))?;
        Ok(WorkbookPart { index, part, root, issuer: self.issuer })
    }

    /// 📏 Quotes the original normalization buffer and cursor header for source-free retirement.
    pub fn retire_demand(&self) -> RetirementDemand {
        RetirementDemand { release_bytes: self.path.as_ref().map_or(0, Vec::capacity), ..Self::birth_demand() }
    }

    /// ♻ Retires the actual path allocation and owner without reading the workbook again.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let Some(owner) = output.as_mut() else { return Ok(None); };
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(changed()); }
            let demand = owner.retire_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            drop(owner.path.take());
            *output = None;
            Ok(Some(mark(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn target_capacity(&self, source: &impl WorkbookPartStorage) -> Result<usize, ValueError> {
        Ok(RelationshipTargetCursor::required_capacity(b"", self.relationship.target(source.opc_package()).ok_or_else(missing_relationship)?))
    }

    fn check<S>(&self, snapshot: RetainedCloneRef<'_, S>) -> Result<(), ValueError> {
        if self.source == snapshot.reference_identity() { Ok(()) } else { Err(changed()) }
    }

    fn check_effect<S>(&self, snapshot: RetainedCloneRef<'_, S>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        self.check(snapshot)?;
        if effect.work_source_turn().map(|turn| turn.issuer()) == Some(self.issuer) { Ok(()) } else { Err(changed()) }
    }
}

impl Drop for StoreWorkbookSource {
    fn drop(&mut self) {
        assert!(self.path.is_none() || std::thread::panicking(), "workbook source requires paid path retirement");
    }
}

pub fn projection_quote<S, T>() -> Result<(RetirementDemand, u64), ValueError> {
    Ok((RetainedCloneRef::<S>::projection_demand::<T>(), RetainedCloneRef::<S>::projection_work_demand(1)?))
}

pub fn project_store_field<'a, S, T>(
    original: RetainedCloneRef<'a, S>, field: usize, effect: &mut RetainedAllocationEffect<'_>,
    read: impl FnOnce(&'a S) -> Result<&'a T, ValueError>,
) -> Result<Option<(RetainedCloneRef<'a, T>, RetainedCloneProgress)>, ValueError> {
    let (demand, work) = projection_quote::<S, T>()?;
    if !pay(effect, demand, work)? { return Ok(None); }
    let turn = original.project_paid(field, 1, work, effect.grant(), |source| RetainedWorkOutcome { result: read(source), work: 1 });
    if turn.work != u128::from(work) { return Err(turn.result.err().unwrap_or_else(changed)); }
    turn.result
}

fn action_identity(effect: &RetainedAllocationEffect<'_>, mode: OriginalEffectCallbackMode) -> Result<OriginalEffectInvocationIdentity, ValueError> {
    let invocation = effect.invocation().ok_or_else(changed)?;
    if invocation.mode() != mode || invocation.source_turn() != effect.work_source_turn() || invocation.source_turn().is_none() {
        return Err(changed());
    }
    Ok(invocation.identity())
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(work != 0 && effect.remaining_work_units()? >= work && retained_clone_grant_admits(effect.grant(), demand))
}

fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(granted(effect, demand, work)? && effect.performed(work)?)
}

fn mark(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress {
        copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes,
    }
}

fn changed() -> ValueError { ValueError::invariant("workbook part source changed") }
fn missing_relationship() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "workbook relationship missing") }
fn missing_part() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "workbook part missing") }
fn missing_root() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "workbook root missing") }

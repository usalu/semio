//! 🗂️ Paid package custody and stable member ordinals for snapshot assembly.
use super::{PackageIntakeError, PackageLedger, PackagePathIndex, PackagePathProbe};
use semio_framework_value::{PagedList, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::paged::PagedBytes;

/// 🚨️ A collection refused its package limit or its original retained effect.
#[derive(Debug)]
pub enum PackageCollectionError { Intake(PackageIntakeError), Value(ValueError) }
impl From<ValueError> for PackageCollectionError { fn from(value: ValueError) -> Self { Self::Value(value) } }
impl From<PackageIntakeError> for PackageCollectionError { fn from(value: PackageIntakeError) -> Self { Self::Intake(value) } }

#[derive(semio_framework_value::RetireOwned)]
struct PackageNameScan { ordinal: usize, leaf: Option<usize>, range: Option<(usize, usize)>, at: usize }

/// 📸️ The original indexed member pages passed to snapshot parsing or controlled retirement.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PackageSnapshotInput { index: PackagePathIndex, ledger: PackageLedger, members: PagedList<PagedBytes<{1 << 30}>, 4096>, probe: Option<PackagePathProbe>, name_scan: Option<PackageNameScan>, usable: bool }
impl PackageSnapshotInput {
    pub fn is_usable(&self) -> bool { self.usable }
    /// 🛑️ Gates exclusive custody while either previously admitted path cursor remains live.
    pub(crate) fn path_cursors_idle(&self) -> bool { self.usable && !self.index.is_active() && self.probe.is_none() && self.name_scan.is_none() }
    pub fn member_count(&self) -> usize { self.ledger.files() }
    pub fn total_bytes(&self) -> usize { self.ledger.bytes() }
    /// 📐️ Quotes original page-rank traversal and one borrowed member reference.
    pub fn member_demand(&self, ordinal: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.usable { return Err(ValueError::invariant("retired package is not a snapshot input")); }
        let depth = self.members.next_get_depth_demand(ordinal).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("member lookup depth overflow"))?;
        let work = self.members.get_source_work_demand(ordinal).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("member lookup work overflow"))?;
        Ok((RetirementDemand { copy_bytes: std::mem::size_of::<&PagedBytes<{1 << 30}>>(), depth, ..Default::default() }, work))
    }
    /// 📍️ Borrows the same original page owner at its stable ordinal under its actual traversal receipt.
    pub fn member<'a>(&'a self, ordinal: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, &'a PagedBytes<{1 << 30}>)>, ValueError> {
        let (demand, work) = self.member_demand(ordinal)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let quote = self.members.get_source_work_demand(ordinal).map_err(ValueError::from)?; let turn = self.members.get_source_step(ordinal, quote);
        let actual = u64::try_from(turn.work).map_err(|_| ValueError::invariant("member lookup work overflow"))?;
        if !effect.performed(actual)? { return Err(ValueError::invariant("member lookup exceeded Work")); }
        let member = turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("member ordinal disappeared"))?;
        if !effect.performed(1)? { return Err(ValueError::invariant("member reference exceeded Work")); }
        Ok(Some((RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, member)))
    }
    pub(crate) fn lookup_started(&self) -> bool { self.probe.is_some() }
    pub(crate) fn lookup_matches(&self, key: &[u8]) -> bool {
        self.probe.as_ref().is_some_and(|probe| probe.matches_key(key))
    }
    pub fn lookup_done(&self) -> bool { self.probe.as_ref().is_some_and(PackagePathProbe::is_done) }
    /// 📐️ Quotes the next read-only path lookup turn.
    pub fn lookup_demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if !self.usable { return Err(ValueError::invariant("retired package is not a snapshot input")); }
        self.probe.as_ref().ok_or_else(|| ValueError::invariant("package lookup is absent"))?.next_demand(&self.index)
    }
    /// 🔎️ Begins one owner-scoped paid lookup for an immutable resource path.
    pub fn begin_lookup(&mut self, key: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.usable || self.name_scan.is_some() { return Err(ValueError::invariant("package cannot begin a lookup")); }
        self.index.begin_lookup(key, &mut self.probe, effect)
    }
    /// ⏩️ Advances the same owner-scoped lookup over its immutable path.
    pub fn advance_lookup(&mut self, key: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.usable { return Err(ValueError::invariant("retired package is not a snapshot input")); }
        self.probe.as_mut().ok_or_else(|| ValueError::invariant("package lookup is absent"))?.advance(&mut self.index, key, effect)
    }
    /// 📐️ Quotes creation or retirement of a fixed ordinal-name scan.
    pub fn name_frame_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<PackageNameScan>() + std::mem::size_of::<Option<PackageNameScan>>(), depth: 1, ..Default::default() } }
    /// 📍️ Starts an owner-scoped scan of a committed member's original normalized path.
    pub fn begin_name(&mut self, ordinal: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.usable || ordinal >= self.member_count() || self.probe.is_some() || self.name_scan.is_some() { return Err(ValueError::invariant("package cannot begin a name scan")); }
        let demand = Self::name_frame_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("name scan start exceeded Work")); }
        self.name_scan = Some(PackageNameScan { ordinal, leaf: None, range: None, at: 0 });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    pub(crate) fn name_started(&self) -> bool { self.name_scan.is_some() }
    pub(crate) fn name_length(&self) -> Option<usize> {
        self.name_scan.as_ref()?.range.map(|(_, length)| length)
    }
    pub fn name_done(&self) -> bool { self.name_scan.as_ref().is_some_and(|scan| scan.range.is_some_and(|(_, len)| scan.at == len)) }
    /// 📐️ Quotes the next ordinal, leaf, or path-byte turn.
    pub fn name_demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if !self.usable { return Err(ValueError::invariant("retired package is not a snapshot input")); }
        let scan = self.name_scan.as_ref().ok_or_else(|| ValueError::invariant("package name scan is absent"))?;
        let Some(leaf) = scan.leaf else { return self.index.ordinal_demand(scan.ordinal).map(Some); };
        let Some((start, len)) = scan.range else { return self.index.leaf_demand(leaf).map(Some); };
        if scan.at == len { return Ok(None); }
        let offset = start.checked_add(scan.at).ok_or_else(|| ValueError::invariant("package name offset overflow"))?;
        self.index.key_demand(offset).map(Some)
    }
    /// ⏩️ Advances a name scan by one paid lookup or one original path byte.
    pub fn advance_name(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, Option<u8>)>, ValueError> {
        if !self.usable { return Err(ValueError::invariant("retired package is not a snapshot input")); }
        let scan = self.name_scan.as_mut().ok_or_else(|| ValueError::invariant("package name scan is absent"))?;
        if scan.leaf.is_none() {
            let Some((progress, leaf)) = self.index.ordinal_at(scan.ordinal, effect)? else { return Ok(None); };
            scan.leaf = Some(leaf); return Ok(Some((progress, None)));
        }
        if scan.range.is_none() {
            let Some((progress, range)) = self.index.leaf_at(scan.leaf.expect("leaf checked"), effect)? else { return Ok(None); };
            scan.range = Some(range); return Ok(Some((progress, None)));
        }
        let (start, len) = scan.range.expect("range checked"); if scan.at == len { return Err(ValueError::invariant("package name scan is complete")); }
        let offset = start.checked_add(scan.at).ok_or_else(|| ValueError::invariant("package name offset overflow"))?;
        let Some((progress, byte)) = self.index.key_at(offset, effect)? else { return Ok(None); };
        scan.at += 1; Ok(Some((progress, Some(byte))))
    }
    /// ✅️ Retires a complete name scan without releasing its shared path pages.
    pub fn finish_name(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.name_done() { return Err(ValueError::invariant("package name scan is not complete")); }
        let demand = Self::name_frame_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("name scan retirement exceeded Work")); }
        self.name_scan = None; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 🛑️ Retires an unfinished owner-scoped name scan without reading its remaining path bytes.
    pub fn cancel_name(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.usable || self.name_scan.is_none() { return Err(ValueError::invariant("package name scan is absent")); }
        let demand = Self::name_frame_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("name scan cancellation exceeded Work")); }
        self.name_scan = None; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📐️ Quotes retirement of one finished fixed probe frame.
    pub fn finish_probe_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<PackagePathProbe>>(), depth: 1, ..Default::default() } }
    fn finish_probe(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, Option<usize>)>, ValueError> {
        if !self.probe.as_ref().is_some_and(PackagePathProbe::is_done) { return Err(ValueError::invariant("package probe is not complete")); }
        let demand = Self::finish_probe_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("package probe retirement exceeded Work")); }
        let found = self.probe.take().expect("finished probe retained").found();
        Ok(Some((RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, found)))
    }
    /// ✅️ Retires the finished lookup frame and returns its stable ordinal when found.
    pub fn finish_lookup(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, Option<usize>)>, ValueError> {
        if !self.usable { return Err(ValueError::invariant("retired package is not a snapshot input")); }
        self.finish_probe(effect)
    }
    /// 📐️ Quotes cancellation of the current lookup frame.
    pub fn cancel_lookup_demand() -> RetirementDemand { PackagePathIndex::cancel_lookup_demand() }
    /// 🧹️ Retires the current lookup while preserving the original package and its member paths.
    pub fn cancel_lookup(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.usable { return Err(ValueError::invariant("retired package is not a snapshot input")); }
        self.index.cancel_lookup(&mut self.probe, effect)
    }
}

/// 📦️ A package privately owns paths and provisional/verified member bodies until one final handoff.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PackageCollection { input: PackageSnapshotInput, needs_commit: bool, closed: bool }
impl PackageCollection {
    pub fn files(&self) -> usize { self.input.ledger.files() }
    pub fn bytes(&self) -> usize { self.input.ledger.bytes() }
    /// 🔑️ Starts an owner-scoped candidate probe using the next stable ordinal.
    pub fn begin_path(&mut self, key: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, PackageCollectionError> {
        if self.closed || self.needs_commit || self.input.ledger.pending().is_some() || self.input.index.len() != self.files() { return Err(PackageIntakeError::WrongStage.into()); }
        Ok(self.input.index.begin(key, self.input.ledger.files(), &mut self.input.probe, effect)?)
    }
    /// 📐️ Quotes creation of one exclusive candidate probe.
    pub fn begin_path_demand() -> RetirementDemand { PackagePathIndex::begin_demand() }
    /// 🔎️ Reports whether a candidate probe currently owns the index.
    pub fn path_started(&self) -> bool { self.input.probe.is_some() }
    pub fn path_done(&self) -> bool { self.input.probe.as_ref().is_some_and(PackagePathProbe::is_done) }
    /// 📐️ Quotes the next exclusive candidate probe turn.
    pub fn path_demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.closed { return Err(ValueError::invariant("closed package has no path probe")); }
        self.input.probe.as_ref().ok_or_else(|| ValueError::invariant("package path probe is absent"))?.next_demand(&self.input.index)
    }
    /// ⏩️ Advances the same candidate before its member reservation and local ZIP header.
    pub fn advance_path(&mut self, key: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, PackageCollectionError> {
        if self.closed || self.needs_commit || self.input.ledger.pending().is_some() { return Err(PackageIntakeError::WrongStage.into()); }
        Ok(self.input.probe.as_mut().ok_or_else(|| ValueError::invariant("package path probe is absent"))?.advance(&mut self.input.index, key, effect)?)
    }
    /// ✅️ Retires a finished candidate probe and returns an existing ordinal on duplicate.
    pub fn finish_path(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, Option<usize>)>, PackageCollectionError> {
        if self.closed { return Err(PackageIntakeError::WrongStage.into()); }
        Ok(self.input.finish_probe(effect)?)
    }
    /// 📦️ Starts archive preflight against the same committed direct and archive members.
    pub fn archive(&self, source_len: usize, grant: super::PackageTransitionBudget) -> (super::PackageTransitionProgress, Result<Option<super::PackageIntake>, PackageIntakeError>) {
        if self.closed || self.needs_commit || self.input.index.is_active() || self.input.probe.is_some() || self.input.index.len() != self.files() { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        self.input.ledger.start_archive(source_len, grant)
    }
    /// 📐️ Quotes one ledger reservation or verified commit.
    pub fn member_transition_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<PackageLedger>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 🎟️ Reserves a newly indexed path and declared member extent before staging its bytes.
    pub fn begin_member(&mut self, length: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, PackageCollectionError> {
        if self.closed || self.needs_commit || self.input.index.is_active() || self.input.probe.is_some() || self.input.index.len() != self.files().saturating_add(1) || self.input.members.len() != self.files() || self.input.ledger.pending().is_some() { return Err(PackageIntakeError::WrongStage.into()); }
        if self.files() >= 4096 { return Err(PackageIntakeError::TooManyFiles.into()); }
        if length > (1 << 30) - self.bytes() { return Err(PackageIntakeError::TooLarge.into()); }
        let demand = Self::member_transition_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("member reservation exceeded Work").into()); }
        let result = self.input.ledger.reserve(length, PackageLedger::transition_demand()).1?;
        if !result { return Err(ValueError::invariant("member reservation lost its funded grant").into()); }
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📐️ Quotes one original member-list backing frontier, if a slot is not already reserved.
    pub fn member_slot_demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.input.members.has_reserved_slot() { return Ok(None); }
        let pages = &self.input.members;
        Ok(Some((RetirementDemand { copy_bytes: pages.next_reserve_copy_byte_demand().map_err(ValueError::from)?, capacity_bytes: pages.next_allocation_bytes().map_err(ValueError::from)?, depth: pages.next_reserve_depth_demand().map_err(ValueError::from)?, ..Default::default() }, pages.reserve_one_work_demand().map_err(ValueError::from)?)))
    }
    /// 🧱️ Reserves one original member-list page after an extent has been admitted.
    pub fn reserve_member_slot(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, PackageCollectionError> {
        if self.closed || self.needs_commit || self.input.ledger.pending().is_none() { return Err(PackageIntakeError::WrongStage.into()); }
        match self.input.members.reserve_one_funded(effect).result {
            Ok(PagedListReservationOutcome::Denied) => Ok(Default::default()),
            Ok(PagedListReservationOutcome::Ready(progress)) => Ok(progress),
            Err(PagedListReservationFailure::Work(error)) => Err(error.into()),
            Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                let progress = RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() };
                Err(ValueError::from(error.refusal()).with_retained_progress(progress).into())
            }
        }
    }
    /// 📐️ Quotes transfer of one original verified member page owner to its reserved ordinal.
    pub fn member_adoption_demand(&self, bytes: &Option<PagedBytes<{1 << 30}>>) -> Result<RetirementDemand, ValueError> {
        let mut demand = self.input.members.adoption_demand(bytes)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<bool>()).ok_or_else(|| ValueError::invariant("member adoption copy overflow"))?; Ok(demand)
    }
    /// 🫴️ Adopts only a fully verified member; the ledger commit is the next paid turn.
    pub fn adopt_verified_member(&mut self, bytes: &mut Option<PagedBytes<{1 << 30}>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, PackageCollectionError> {
        if self.closed || self.needs_commit || self.input.ledger.pending().is_none() || !self.input.members.has_reserved_slot() || bytes.as_ref().map(PagedBytes::len) != self.input.ledger.pending() { return Err(PackageIntakeError::WrongStage.into()); }
        let demand = self.member_adoption_demand(bytes)?; if effect.grant().maximum_items == 0 || !effect.funds(demand, 2)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("member adoption exceeded Work").into()); }
        let turn = self.input.members.adopt_reserved(bytes, effect); let placed = turn.result?;
        if !placed.progressed { return Ok(None); }
        self.needs_commit = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// ✅️ Records the admitted body only after its verified owner occupies its stable ordinal.
    pub fn commit_member(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, PackageCollectionError> {
        if self.closed || !self.needs_commit || self.input.members.len() != self.files() + 1 { return Err(PackageIntakeError::WrongStage.into()); }
        let demand = Self::member_transition_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("member commit exceeded Work").into()); }
        let result = self.input.ledger.commit(PackageLedger::transition_demand()).1?;
        if !result { return Err(ValueError::invariant("member commit lost its funded grant").into()); }
        self.needs_commit = false; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📐️ Quotes transfer of the complete fixed snapshot-input header and its original page owners.
    pub fn handoff_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<PackageSnapshotInput>() + std::mem::size_of::<Option<PackageSnapshotInput>>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 📸️ Publishes coherent members for parsing or transfers all partial pages solely for retirement.
    pub fn handoff(&mut self, usable: bool, output: &mut Option<PackageSnapshotInput>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, PackageCollectionError> {
        if self.closed || output.is_some() { return Err(PackageIntakeError::WrongStage.into()); }
        if usable && (self.needs_commit || self.input.ledger.pending().is_some() || self.input.index.is_active() || self.input.probe.is_some() || self.input.index.len() != self.files() || self.input.members.len() != self.files()) { return Err(PackageIntakeError::WrongStage.into()); }
        let demand = Self::handoff_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("package handoff exceeded Work").into()); }
        let mut input = std::mem::take(&mut self.input); input.usable = usable; *output = Some(input); self.closed = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

//! ➖️ Source-bound cell location and revision for retained cell edits.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{XlsxCellAddress, WorksheetPartCursor, RevisionSharedStringIndexCursor, RevisionSharedStringIndexStatus, worksheet_cells::{WorksheetCellCursor, WorksheetCellPosition, WorksheetCellStatus}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::{CanonicalPartPathCursor, SML_NS, SML_NS_STRICT, revision::{MaterializedRevisionView, RevisionAddressCursor, RevisionHashStream, RevisionTreeFrame, RevisionTreeStatus}}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Path, Find, Unique, Cells, Hash, Shared, Accepted, Stale, SharedString, Depth }

/// 🚦️ Reports a bounded source proof without admitting an edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreCellSourceStatus { Progress, NeedWork(usize), Accepted, Stale, UnsupportedSharedString, UnsupportedDepth }

/// 🧾️ Retains the paid metadata writes of one source-proof turn.
pub struct StoreCellSourceTurn { pub status: StoreCellSourceStatus, pub progress: RetainedCloneProgress }

/// ➖️ Proves one exact non-shared cell revision without cloning the issued worksheet.
pub struct StoreCellSource {
    snapshot: (u64, usize, usize, usize),
    address: (u64, usize, usize, usize),
    phase: Phase,
    path: CanonicalPartPathCursor,
    part: WorksheetPartCursor,
    index: Option<usize>,
    cells: WorksheetCellCursor,
    position: Option<WorksheetCellPosition>,
    revision: RevisionAddressCursor,
    hash: RevisionHashStream,
    frames: [RevisionTreeFrame; 4],
    shared: RevisionSharedStringIndexCursor,
}

impl StoreCellSource {
    /// 📏️ Quotes the fixed source identities and resident cursors.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() } }

    /// 📥️ Binds the exact Store snapshot and serialized cell address without cloning either.
    pub fn receive(snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("Store cell source slot occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("Store cell source receive exceeded Work")); }
        *output = Some(Self { snapshot: snapshot.reference_identity(), address: address.reference_identity(), phase: Phase::Path, path: Default::default(), part: Default::default(), index: None, cells: Default::default(), position: None, revision: Default::default(), hash: Default::default(), frames: Default::default(), shared: Default::default() });
        Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)))
    }

    fn check(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>) -> Result<(), ValueError> {
        if self.snapshot != snapshot.reference_identity() || self.address != address.reference_identity() { return Err(ValueError::invariant("Store cell source changed")); }
        Ok(())
    }

    fn root<'a>(&self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>) -> Result<&'a XmlNode, ValueError> {
        self.index.and_then(|index| snapshot.get().xml_parts.get(index)).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("Store cell worksheet root missing"))
    }

    /// 📏️ Quotes all resident cursor and scratch writes for the bounded traversal budget.
    pub fn advance_demand(maximum: usize) -> Result<RetirementDemand, ValueError> {
        let copy = maximum.checked_mul(size_of::<RevisionTreeFrame>()).and_then(|n| n.checked_add(size_of::<Self>())).ok_or_else(|| ValueError::invariant("Store cell source copy quote overflow"))?;
        Ok(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() })
    }

    /// ⏭️ Locates the unique worksheet and hashes the exact cell without shared-string substitution.
    pub fn advance(&mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<StoreCellSourceTurn> {
        let before = effect.performed_work();
        let result = (|| {
            self.check(snapshot, address)?;
            if let Some(status) = self.status() { return Ok(StoreCellSourceTurn { status, progress: Default::default() }); }
            let budget = maximum.saturating_sub(2).min(128).min(usize::try_from(effect.remaining_work_units()?.saturating_sub(2)).unwrap_or(usize::MAX));
            if budget == 0 { return Ok(StoreCellSourceTurn { status: StoreCellSourceStatus::NeedWork(3), progress: Default::default() }); }
            let demand = Self::advance_demand(budget)?;
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(StoreCellSourceTurn { status: StoreCellSourceStatus::Progress, progress: Default::default() }); }
            if !effect.performed(2)? { return Err(ValueError::invariant("Store cell source validation exceeded Work")); }
            let value = address.get();
            let step = (|| -> Result<(usize, StoreCellSourceStatus), &'static str> {
                if value.node_path.len() != 3 || value.local_name != "c" || ![SML_NS, SML_NS_STRICT].contains(&value.namespace_uri.as_str()) || value.revision.len() != 16 { self.phase = Phase::Stale; return Ok((1, StoreCellSourceStatus::Stale)); }
                match self.phase {
                    Phase::Path => { let (used, result) = self.path.advance(value.part_path.as_bytes(), budget); match result { Some(true) => self.phase = Phase::Find, Some(false) => self.phase = Phase::Stale, None => {} } Ok((used, self.status().unwrap_or(StoreCellSourceStatus::Progress))) }
                    Phase::Find => { let (used, done) = self.part.advance(snapshot.get(), value.part_path.as_bytes(), budget); if done { self.index = self.part.part_index(); self.part = match self.index { Some(index) => WorksheetPartCursor::after_index(index).ok_or("Store worksheet index overflow")?, None => { self.phase = Phase::Stale; return Ok((used, StoreCellSourceStatus::Stale)); } }; self.phase = Phase::Unique; } Ok((used, StoreCellSourceStatus::Progress)) }
                    Phase::Unique => { let (used, done) = self.part.advance(snapshot.get(), value.part_path.as_bytes(), budget); if done { self.phase = if self.part.part_index().is_none() { Phase::Cells } else { Phase::Stale }; } Ok((used, self.status().unwrap_or(StoreCellSourceStatus::Progress))) }
                    Phase::Cells => {
                        let root = self.root(snapshot).map_err(|_| "Store worksheet root missing")?;
                        let (used, status) = self.cells.advance(root, budget)?;
                        match status {
                            WorksheetCellStatus::Cell(position) if value.node_path.as_slice() == position.path => self.position = Some(position),
                            WorksheetCellStatus::Complete => {
                                let accepted = self.position.is_some() && self.cells.sheet_data_index(root).is_ok() && self.cells.namespace(root) == Some(value.namespace_uri.as_str());
                                self.phase = if accepted { Phase::Hash } else { Phase::Stale };
                            }
                            _ => {}
                        }
                        Ok((used, self.status().unwrap_or(StoreCellSourceStatus::Progress)))
                    }
                    Phase::Hash => {
                        let root = self.root(snapshot).map_err(|_| "Store worksheet root missing")?;
                        let (used, status) = self.revision.advance(&mut self.hash, root, &value.node_path, &mut self.frames, budget)?;
                        match status {
                            RevisionTreeStatus::Complete => self.phase = Phase::Shared,
                            RevisionTreeStatus::NeedFrames(_) => self.phase = Phase::Depth,
                            RevisionTreeStatus::NeedBudget(work) => return Ok((used, StoreCellSourceStatus::NeedWork(work.saturating_add(2)))),
                            RevisionTreeStatus::Progress => {}
                        }
                        Ok((used, self.status().unwrap_or(StoreCellSourceStatus::Progress)))
                    }
                    Phase::Shared => {
                        let root = self.root(snapshot).map_err(|_| "Store worksheet root missing")?;
                        let nodes = ancestors(root, &value.node_path)?;
                        let mut ancestors = nodes.map(Some);
                        let view = MaterializedRevisionView::new(root);
                        let (used, status) = self.shared.advance_in(&view, &value.node_path, &mut ancestors, budget)?;
                        match status {
                            RevisionSharedStringIndexStatus::Complete(Some(_)) => self.phase = Phase::SharedString,
                            RevisionSharedStringIndexStatus::Complete(None) => self.phase = if self.hash.matches_revision(&value.revision) { Phase::Accepted } else { Phase::Stale },
                            RevisionSharedStringIndexStatus::NeedAncestors(_) => return Err("Store cell ancestor depth changed"),
                            RevisionSharedStringIndexStatus::Progress => {}
                        }
                        Ok((used, self.status().unwrap_or(StoreCellSourceStatus::Progress)))
                    }
                    Phase::Accepted | Phase::Stale | Phase::SharedString | Phase::Depth => unreachable!(),
                }
            })();
            let (work, status) = match step { Ok(step) => step, Err(error) => { let _ = effect.performed(budget as u64)?; return Err(ValueError::invariant(error).with_retained_progress(progress(demand.copy_bytes))); } };
            if work > budget || !effect.performed(work as u64)? { return Err(ValueError::invariant("Store cell source traversal exceeded Work").with_retained_progress(progress(demand.copy_bytes))); }
            Ok(StoreCellSourceTurn { status, progress: progress(Self::advance_demand(work)?.copy_bytes) })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the two original source projections needed by a shared revision turn.
    pub fn shared_revision_sources_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let root = Self::root_demand();
        let node = Self::node_demand();
        let copy_bytes = root.copy_bytes.checked_add(node.copy_bytes).ok_or_else(|| ValueError::invariant("Store shared source quote overflow"))?;
        let work = Self::root_work()?.checked_add(Self::node_work()?).ok_or_else(|| ValueError::invariant("Store shared source Work overflow"))?;
        Ok((RetirementDemand { copy_bytes, depth: root.depth.max(node.depth), ..Default::default() }, work))
    }

    /// 📤 Pays the exact worksheet and original cell projections for a shared revision turn.
    pub fn project_shared_revision_sources<'a>(&self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(super::ReplacementCellSources<'a, 'a, 'a>, RetainedCloneProgress)>> {
        let start = effect.performed_work();
        let result = (|| {
            self.check(snapshot, address)?;
            if self.phase != Phase::SharedString { return Err(ValueError::invariant("Store shared cell is not provisional")); }
            let (demand, work) = Self::shared_revision_sources_quote()?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
            let index = self.index.ok_or_else(|| ValueError::invariant("Store worksheet part absent"))?;
            let path = self.position.ok_or_else(|| ValueError::invariant("Store cell position absent"))?.path;
            let root_work = Self::root_work()?;
            if !effect.performed(root_work)? { return Err(ValueError::invariant("Store shared root projection exceeded Work")); }
            let root = snapshot.project_paid(index, 1, root_work, effect.grant(), move |snapshot| RetainedWorkOutcome { result: snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("Store worksheet root disappeared")), work: 1 });
            if root.work != u128::from(root_work) { return Err(root.result.err().unwrap_or_else(|| ValueError::invariant("Store shared root projection changed Work"))); }
            let (worksheet, mut mark) = root.result?.ok_or_else(|| ValueError::invariant("Store shared root projection unavailable"))?;
            let node_work = Self::node_work()?;
            if !effect.performed(node_work)? { return Err(ValueError::invariant("Store shared cell projection exceeded Work").with_retained_progress(mark)); }
            let node = snapshot.project_paid(index, 4, node_work, effect.grant(), move |snapshot| RetainedWorkOutcome { result: snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).and_then(|root| ancestors(root, &path).ok()).map(|nodes| nodes[3]).ok_or_else(|| ValueError::invariant("Store cell source disappeared")), work: 4 });
            if node.work != u128::from(node_work) { return Err(node.result.err().unwrap_or_else(|| ValueError::invariant("Store shared cell projection changed Work")).with_retained_progress(mark)); }
            let (before, projected) = node.result.map_err(|error| error.with_retained_progress(mark))?.ok_or_else(|| ValueError::invariant("Store shared cell projection unavailable").with_retained_progress(mark))?;
            mark = mark.checked_add(projected)?;
            Ok(Some((super::ReplacementCellSources { worksheet, before, after: before, path }, mark)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📏 Quotes authenticated revision-token inspection and the fixed comparison.
    pub fn shared_promotion_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let (source, work) = Self::shared_revision_sources_quote()?;
        let token = super::ReplacementCellRevision::token_quote();
        let copy_bytes = source.copy_bytes.checked_add(token.copy_bytes).and_then(|n| n.checked_add(size_of::<Phase>())).ok_or_else(|| ValueError::invariant("Store shared proof quote overflow"))?;
        Ok((RetirementDemand { copy_bytes, depth: source.depth.max(token.depth), ..Default::default() }, work.checked_add(21).ok_or_else(|| ValueError::invariant("Store shared proof Work overflow"))?))
    }

    /// 🔐 Promotes only a completed revision over the same original cell and shared-string table.
    pub fn promote_shared(&mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, proof: &super::ReplacementCellRevision, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            let (demand, work) = Self::shared_promotion_quote()?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
            let (sources, issued) = self.project_shared_revision_sources(snapshot, address, effect).result?.ok_or_else(|| ValueError::invariant("Store shared source projections unavailable"))?;
            let (token, paid) = proof.token(snapshot, sources, effect).result.map_err(|error| error.with_retained_progress(issued))?.ok_or_else(|| ValueError::invariant("Store shared revision unavailable").with_retained_progress(issued))?;
            let mut mark = issued.checked_add(paid)?;
            if !effect.performed(17)? { return Err(ValueError::invariant("Store shared comparison exceeded Work").with_retained_progress(mark)); }
            let bytes = address.get().revision.as_bytes();
            let matches = bytes.len() == 16 && bytes.iter().enumerate().all(|(index, byte)| {
                let nibble = ((token >> ((15 - index) * 4)) & 15) as u8;
                *byte == if nibble < 10 { b'0' + nibble } else { b'a' + nibble - 10 }
            });
            self.phase = if matches { Phase::Accepted } else { Phase::Stale };
            mark.copied_items += 1;
            mark.copied_bytes += size_of::<Phase>();
            Ok(Some(mark))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📍️ Borrows the accepted cell coordinates only for the exact originally issued address.
    pub fn position_for(&self, address: RetainedCloneRef<'_, XlsxCellAddress>) -> Option<WorksheetCellPosition> {
        (self.phase == Phase::Accepted && self.address == address.reference_identity()).then_some(self.position).flatten()
    }

    /// 🪪 Borrows the accepted coordinate only under the exact snapshot and address that proved it.
    pub fn position_in(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>) -> Option<WorksheetCellPosition> {
        self.check(snapshot, address).ok()?;
        self.position_for(address)
    }

    /// 📏️ Quotes reissuing the exact authenticated worksheet root.
    pub fn root_demand() -> RetirementDemand { RetainedCloneRef::<XlsxSnapshot>::projection_demand::<XmlNode>() }
    /// ⛽️ Quotes the fixed source root lookup and issued-reference projection.
    pub fn root_work() -> Result<u64, ValueError> { RetainedCloneRef::<XlsxSnapshot>::projection_work_demand(1) }

    /// 🌳️ Projects the exact accepted worksheet root from its original Store lease.
    pub fn project_root<'a>(&self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, grant: RetainedCloneGrant, maximum_work: u64) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        if let Err(error) = self.check(snapshot, address) { return RetainedWorkOutcome { result: Err(error), work: 0 }; }
        if self.phase != Phase::Accepted { return RetainedWorkOutcome { result: Err(ValueError::invariant("Store cell source proof unavailable")), work: 0 }; }
        let index = self.index.expect("accepted worksheet part");
        snapshot.project_paid(index, 1, maximum_work, grant, move |snapshot| RetainedWorkOutcome { result: snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("Store cell worksheet root disappeared")), work: 1 })
    }

    /// 🌳 Reborrows the verified worksheet root for a read-only quote or original-action replay.
    pub fn reborrow_root<'a>(&self,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>)->Result<RetainedCloneRef<'a,XmlNode>,ValueError>{
        self.check(snapshot,address)?;if self.phase!=Phase::Accepted{return Err(ValueError::invariant("Store cell source proof unavailable"));}
        let index=self.index.ok_or_else(||ValueError::invariant("accepted worksheet part absent"))?;
        snapshot.try_project(index,move |snapshot|snapshot.xml_parts.get(index).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("Store cell worksheet root disappeared")))
    }

    /// 📏️ Quotes reissuing the exact original cell XML node.
    pub fn node_demand() -> RetirementDemand { RetainedCloneRef::<XlsxSnapshot>::projection_demand::<XmlNode>() }
    /// ⛽️ Quotes the fixed three-level lookup and issued-reference projection.
    pub fn node_work() -> Result<u64, ValueError> { RetainedCloneRef::<XlsxSnapshot>::projection_work_demand(4) }

    /// 🌿️ Projects the exact authenticated cell node from the same issued Store snapshot.
    pub fn project_node<'a>(&self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, grant: RetainedCloneGrant, maximum_work: u64) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        if let Err(error) = self.check(snapshot, address) { return RetainedWorkOutcome { result: Err(error), work: 0 }; }
        if self.phase != Phase::Accepted { return RetainedWorkOutcome { result: Err(ValueError::invariant("Store cell source proof unavailable")), work: 0 }; }
        let index = self.index.expect("accepted worksheet part");
        let path = self.position.expect("accepted cell position").path;
        snapshot.project_paid(index, 4, maximum_work, grant, move |snapshot| RetainedWorkOutcome { result: snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).and_then(|root| ancestors(root, &path).ok()).map(|nodes| nodes[3]).ok_or_else(|| ValueError::invariant("Store cell source disappeared")), work: 4 })
    }

    /// 🔁 Reborrows the exact accepted cell for an authenticated pending-action replay.
    pub fn reborrow_node<'a>(&self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>) -> Result<RetainedCloneRef<'a, XmlNode>, ValueError> {
        self.check(snapshot, address)?;
        if self.phase != Phase::Accepted { return Err(ValueError::invariant("Store cell source proof unavailable")); }
        let index = self.index.ok_or_else(|| ValueError::invariant("accepted worksheet part absent"))?;
        let path = self.position.ok_or_else(|| ValueError::invariant("accepted cell position absent"))?.path;
        snapshot.try_project(index, move |snapshot| snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).and_then(|root| ancestors(root, &path).ok()).map(|nodes| nodes[3]).ok_or_else(|| ValueError::invariant("Store cell source disappeared")))
    }

    /// ♻️ Returns the allocation-free proof without touching either issued original.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("Store cell source retirement exceeded Work")); }
        *output = None;
        Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)))
    }

    fn status(&self) -> Option<StoreCellSourceStatus> {
        match self.phase {
            Phase::Accepted => Some(StoreCellSourceStatus::Accepted), Phase::Stale => Some(StoreCellSourceStatus::Stale),
            Phase::SharedString => Some(StoreCellSourceStatus::UnsupportedSharedString), Phase::Depth => Some(StoreCellSourceStatus::UnsupportedDepth), _ => None,
        }
    }
}

fn ancestors<'a>(root: &'a XmlNode, path: &[usize]) -> Result<[&'a XmlNode; 4], &'static str> {
    let [data, row, cell] = path else { return Err("Store cell path is not a worksheet cell") };
    let child = |node: &'a XmlNode, index| match node { XmlNode::Element { children, .. } => children.get(index).ok_or("Store cell ancestor missing"), _ => Err("Store cell ancestor is not an element") };
    let data = child(root, *data)?; let row = child(data, *row)?; let cell = child(row, *cell)?;
    Ok([root, data, row, cell])
}
fn progress(copied_bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() } }

//! ➖️ Bounded structural proof for removal of a canonical direct cell.
use super::StoreCellSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{XlsxCellAddress, array_groups::{ArrayCreationVacancyCursor, ArrayGroupStatus, OverlapStorage}, worksheet_cells::{WorksheetCellCursor, WorksheetCellPosition, WorksheetCellStatus}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::{WorksheetQualifiedNameCursor, array_anchor_lexemes::ArrayAnchorCoordinates, rectangle_overlap::growth::OverlapGrowth, revision::WorksheetChildRemoval}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::{io::{Cursor, Write}, mem::size_of};

/// 📍️ Supplies one original RemoveCell leaf's borrowed address and keep-row policy in constant work.
pub trait NumericRemoveMutationSource {
    fn remove_cell_fields(&self) -> (&XlsxCellAddress, bool);
}

/// 🚦️ Reports a supported structural proof or a specific conservative refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumericRemoveStatus { Progress, NeedWork(usize), Ready, UnsupportedShape, UnsupportedArray }

/// 🧾️ Reports the physical receipt and status for one structural turn.
pub struct NumericRemoveTurn { pub status: NumericRemoveStatus, pub progress: RetainedCloneProgress }

/// 🔢 The direct value that can reconstruct the exact removed cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumericRemovalValue { Number(u64), Boolean(bool) }

/// 🧷 The exact implicit successor and the reference needed to preserve its coordinate.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NumericRemovalAnchor {
    pub index: usize,
    coordinate: ArrayAnchorCoordinates,
}
impl NumericRemovalAnchor {
    /// 📍 Borrows the canonical successor reference under the proven row and column.
    pub fn reference(&self) -> &str { self.coordinate.reference() }
}

/// 📍️ Physical removal and exact direct inverse inputs selected from the original worksheet.
#[derive(Clone, Copy)]
pub struct NumericRemovalSite { pub removal: WorksheetChildRemoval, pub row: u32, pub column: u32, pub insertion_index: usize, pub keep_row: bool, pub value: NumericRemovalValue, pub anchor: Option<NumericRemovalAnchor> }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { ParentName, CellName, ValueName, Numeric, Boolean, Scan, Anchor, Array, GrowthBirth, Growth, RowParentName, RowName, Ready, Shape, ArrayRefusal }

/// ➖️ Retains source-bound shape, successor and array-membership checks without cloning a node.
pub struct NumericRemoveProof {
    mutation: (u64, usize, usize, usize),
    address: (u64, usize, usize, usize),
    root: (u64, usize, usize, usize),
    node: (u64, usize, usize, usize),
    position: WorksheetCellPosition,
    keep_row: bool,
    drop_row: bool,
    coordinates: ArrayAnchorCoordinates,
    phase: Phase,
    name: WorksheetQualifiedNameCursor,
    offset: usize,
    value: Option<NumericRemovalValue>,
    cells: WorksheetCellCursor,
    successor: Option<WorksheetCellPosition>,
    previous_column: Option<u32>,
    anchor: Option<NumericRemovalAnchor>,
    next_row: Option<bool>,
    membership: ArrayCreationVacancyCursor,
    request: Option<OverlapStorage>,
    growth: Option<OverlapGrowth>,
    result: Option<NumericRemovalSite>,
    closing: bool,
    closed: bool,
}

impl NumericRemoveProof {
    /// 📏️ Quotes the fixed source identities and resident validation cursors.
    pub fn receive_demand() -> RetirementDemand {
        let copy = size_of::<Option<Self>>() + StoreCellSource::root_demand().copy_bytes + StoreCellSource::node_demand().copy_bytes + RetainedCloneRef::<XlsxCellAddress>::projection_demand::<XlsxCellAddress>().copy_bytes;
        RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }
    }

    /// 📥️ Binds the exact original removal leaf, accepted cell proof and issued XML projections.
    pub fn receive<M: NumericRemoveMutationSource>(source: RetainedCloneRef<'_, M>, location: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, root: RetainedCloneRef<'_, XmlNode>, node: RetainedCloneRef<'_, XmlNode>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("numeric remove proof slot occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 32 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(32)? { return Err(ValueError::invariant("numeric remove source binding exceeded Work")); }
        let receipt = progress(demand.copy_bytes);
        let selected = source.project(0, |leaf| leaf.remove_cell_fields().0);
        if selected.reference_identity() != address.reference_identity() { return Err(ValueError::invariant("numeric remove address source changed").with_retained_progress(receipt)); }
        let position = location.position_for(address).ok_or_else(|| ValueError::invariant("numeric remove cell proof unavailable").with_retained_progress(receipt))?;
        let original_root = location.project_root(snapshot, address, full_grant(), u64::MAX).result.map_err(|error| error.with_retained_progress(receipt))?.ok_or_else(|| ValueError::invariant("numeric remove root unavailable").with_retained_progress(receipt))?.0;
        let original_node = location.project_node(snapshot, address, full_grant(), u64::MAX).result.map_err(|error| error.with_retained_progress(receipt))?.ok_or_else(|| ValueError::invariant("numeric remove node unavailable").with_retained_progress(receipt))?.0;
        if original_root.reference_identity() != root.reference_identity() || original_node.reference_identity() != node.reference_identity() { return Err(ValueError::invariant("numeric remove XML source changed").with_retained_progress(receipt)); }
        let coordinates = ArrayAnchorCoordinates::new(position.row, position.col, position.row, position.col).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
        let keep_row = source.get().remove_cell_fields().1;
        *output = Some(Self { mutation: source.reference_identity(), address: address.reference_identity(), root: root.reference_identity(), node: node.reference_identity(), position, keep_row, drop_row: false, coordinates, phase: Phase::ParentName, name: Default::default(), offset: 0, value: None, cells: Default::default(), successor: None, previous_column: None, anchor: None, next_row: None, membership: ArrayCreationVacancyCursor::new((position.row, position.col, position.row, position.col)), request: None, growth: None, result: None, closing: false, closed: false });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    fn check<M: NumericRemoveMutationSource>(&self, source: RetainedCloneRef<'_, M>, address: RetainedCloneRef<'_, XlsxCellAddress>, root: RetainedCloneRef<'_, XmlNode>, node: RetainedCloneRef<'_, XmlNode>) -> Result<(), ValueError> {
        if self.closing || self.mutation != source.reference_identity() || self.address != address.reference_identity() || self.root != root.reference_identity() || self.node != node.reference_identity() { return Err(ValueError::invariant("numeric remove original source changed")); }
        Ok(())
    }

    /// 📏️ Quotes one bounded structural, scanner or scratch-growth action.
    pub fn next_demand(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(ValueError::invariant("numeric remove proof is closing")); }
        if self.status().is_some() { return Ok((RetirementDemand::default(), 0)); }
        if self.phase == Phase::Growth {
            let demand = self.membership.growth_demand(self.growth.as_ref().ok_or_else(fault)?)?;
            let copy_bytes = demand.copy_bytes.checked_add(size_of::<Phase>() + size_of::<Option<OverlapGrowth>>()).ok_or_else(fault)?;
            return Ok((RetirementDemand { copy_bytes, ..demand }, 10));
        }
        let work = match self.phase {
            Phase::Numeric => 1024,
            Phase::Anchor => 128,
            Phase::Boolean | Phase::GrowthBirth => 1,
            _ => maximum.min(128) as u64,
        };
        let writes = if matches!(self.phase, Phase::Numeric | Phase::Boolean | Phase::Anchor) { 0 } else { usize::try_from(work).map_err(|_| fault())?.checked_mul(512).ok_or_else(fault)? };
        let copy_bytes = size_of::<Self>().checked_add(writes).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, work.saturating_add(8)))
    }

    /// ⏭️ Checks the writer's exact numeric shape, neighboring cells and array ownership.
    pub fn advance<M: NumericRemoveMutationSource>(&mut self, source: RetainedCloneRef<'_, M>, address: RetainedCloneRef<'_, XlsxCellAddress>, root: RetainedCloneRef<'_, XmlNode>, node: RetainedCloneRef<'_, XmlNode>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<NumericRemoveTurn> {
        let before = effect.performed_work();
        let result = (|| {
            self.check(source, address, root, node)?;
            if let Some(status) = self.status() { return Ok(turn(status, Default::default())); }
            let (demand, work) = self.next_demand(maximum)?;
            let parsing = matches!(self.phase, Phase::Numeric | Phase::Boolean | Phase::Anchor);
            if self.phase == Phase::Boolean && maximum == 0 { return Ok(turn(NumericRemoveStatus::NeedWork(9), Default::default())); }
            if work <= 8 && self.phase != Phase::GrowthBirth { return Ok(turn(NumericRemoveStatus::NeedWork(9), Default::default())); }
            if self.phase == Phase::Numeric && maximum < 1024 { return Ok(turn(NumericRemoveStatus::NeedWork(1032), Default::default())); }
            if self.phase == Phase::Anchor && maximum < 128 { return Ok(turn(NumericRemoveStatus::NeedWork(136), Default::default())); }
            if self.phase == Phase::Growth && maximum < 2 { return Ok(turn(NumericRemoveStatus::NeedWork(10), Default::default())); }
            if self.phase == Phase::GrowthBirth && maximum < 1 { return Ok(turn(NumericRemoveStatus::NeedWork(9), Default::default())); }
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(turn(NumericRemoveStatus::Progress, Default::default())); }
            if !effect.performed(8)? { return Err(ValueError::invariant("numeric remove validation exceeded Work")); }
            let nodes = path(root.get(), self.position.path).map_err(ValueError::invariant)?;
            if !std::ptr::eq(nodes.3, node.get()) { return Err(ValueError::invariant("numeric remove cell projection changed").with_retained_progress(progress(demand.copy_bytes))); }
            let (data_name, data_attrs, _) = element(nodes.1).map_err(ValueError::invariant)?;
            let (row_name, row_attrs, row_children) = element(nodes.2).map_err(ValueError::invariant)?;
            let (cell_name, cell_attrs, children) = element(nodes.3).map_err(ValueError::invariant)?;
            let child = children.first().and_then(|v| element(v).ok());
            let boolean = matches!(cell_attrs, [_, kind] if kind.name == "t" && kind.value == "b");
            let shape = (cell_attrs.len() == 1 || boolean)
                && cell_attrs[0].name == "r" && cell_attrs[0].value == self.coordinates.reference()
                && children.len() == 1 && child.as_ref().is_some_and(|(_, attrs, body)| attrs.is_empty() && body.len() == 1 && matches!(&body[0], XmlNode::Text { .. }));
            if !shape { self.phase = Phase::Shape; return Ok(turn(NumericRemoveStatus::UnsupportedShape, progress(size_of::<Self>()))); }
            let (value_name, _, body) = child.expect("validated numeric child");
            let budget = maximum.min(128);
            let mut used = 0usize;
            let mut required = None;
            match self.phase {
                Phase::ParentName => {
                    let (n, done) = self.name.advance(row_name, budget); used = n;
                    if done { self.phase = Phase::CellName; self.offset = 0; }
                }
                Phase::CellName | Phase::ValueName => {
                    let (prefix, _) = self.name.parts(row_name).ok_or_else(fault)?;
                    let (actual, local) = if self.phase == Phase::CellName { (cell_name, b"c".as_slice()) } else { (value_name, b"v".as_slice()) };
                    let (n, valid, done) = compare_name(actual, prefix, local, &mut self.offset, budget); used = n;
                    if !valid { self.phase = Phase::Shape; }
                    else if done {
                        self.offset = 0;
                        self.phase = if self.phase == Phase::CellName { Phase::ValueName }
                            else if boolean { Phase::Boolean } else { Phase::Numeric };
                    }
                }
                Phase::Numeric => {
                    let XmlNode::Text { text } = &body[0] else { unreachable!() };
                    let number = if text.len() <= 384 { text.parse::<f64>().ok().filter(|number| number.is_finite()) } else { None };
                    let mut bytes = [0u8; 384]; let mut out = Cursor::new(&mut bytes[..]);
                    if let Some(number) = number {
                        let written = write!(out, "{number}").is_ok(); let length = out.position() as usize; drop(out);
                        if written && text.as_bytes() == &bytes[..length] { self.value = Some(NumericRemovalValue::Number(number.to_bits())); self.phase = Phase::Scan; }
                        else { self.phase = Phase::Shape; }
                    } else { self.phase = Phase::Shape; }
                    used = 1024;
                }
                Phase::Boolean => {
                    let XmlNode::Text { text } = &body[0] else { unreachable!() };
                    self.value = match text.as_str() {
                        "0" => Some(NumericRemovalValue::Boolean(false)),
                        "1" => Some(NumericRemovalValue::Boolean(true)),
                        _ => None,
                    };
                    self.phase = if self.value.is_some() { Phase::Scan } else { Phase::Shape };
                    used = 1;
                }
                Phase::Scan => {
                    let (n, status) = match self.cells.advance(root.get(), budget) { Ok(step) => step, Err(error) => { let _ = effect.performed(budget as u64)?; return Err(ValueError::invariant(error).with_retained_progress(progress(demand.copy_bytes))); } }; used = n;
                    match status {
                        WorksheetCellStatus::Cell(cell) if cell.path[..2] == self.position.path[..2] => {
                            if self.previous_column.is_some_and(|previous| cell.col <= previous) { self.phase = Phase::Shape; }
                            else {
                                self.previous_column = Some(cell.col);
                                if cell.path[2] > self.position.path[2] && self.successor.is_none() { self.successor = Some(cell); }
                            }
                        }
                        WorksheetCellStatus::Row { index, explicit, .. } if index > self.position.path[1] && self.next_row.is_none() => self.next_row = Some(explicit),
                        WorksheetCellStatus::Complete => self.phase = if self.successor.is_some_and(|cell| !cell.explicit) { Phase::Anchor } else { Phase::Array },
                        _ => {}
                    }
                }
                Phase::Anchor => {
                    let successor = self.successor.filter(|cell| !cell.explicit).ok_or_else(fault)?;
                    if successor.row != self.position.row || self.position.col.checked_add(1) != Some(successor.col) {
                        return Err(fault().with_retained_progress(progress(demand.copy_bytes)));
                    }
                    let coordinate = ArrayAnchorCoordinates::new(self.position.row, successor.col, self.position.row, successor.col)
                        .map_err(|error| ValueError::invariant(error).with_retained_progress(progress(demand.copy_bytes)))?;
                    self.anchor = Some(NumericRemovalAnchor { index: successor.path[2], coordinate });
                    self.phase = Phase::Array;
                    used = 128;
                }
                Phase::Array => {
                    let (n, status) = match self.membership.advance_membership(root.get(), budget) { Ok(step) => step, Err(error) => { let _ = effect.performed(budget as u64)?; return Err(ValueError::invariant(error).with_retained_progress(progress(demand.copy_bytes))); } }; used = n;
                    match status {
                        ArrayGroupStatus::NeedStorage(request) => { self.request = Some(request); self.phase = Phase::GrowthBirth; }
                        ArrayGroupStatus::NeedBudget(n) => required = Some(n.saturating_add(8)),
                        ArrayGroupStatus::Complete => { self.phase = if self.membership.membership().ok_or_else(fault)? { Phase::ArrayRefusal } else if self.keep_row { Phase::Ready } else { self.name = Default::default(); Phase::RowParentName }; }
                        ArrayGroupStatus::Progress => {}
                    }
                }
                Phase::GrowthBirth => {
                    self.growth = Some(self.membership.select_growth(self.request.take().ok_or_else(fault)?)?); self.phase = Phase::Growth; used = 1;
                }
                Phase::Growth => {
                    let growth = self.growth.as_mut().ok_or_else(fault)?;
                    let child = self.membership.advance_growth(growth, effect); let step = child.result?;
                    if growth.is_complete() { self.growth = None; self.phase = Phase::Array; }
                    let mut receipt = step.progress(); receipt.copied_bytes += size_of::<Phase>() + size_of::<Option<OverlapGrowth>>();
                    if !effect.performed(1)? { return Err(fault()); }
                    return Ok(turn(self.status().unwrap_or(NumericRemoveStatus::Progress), receipt));
                }
                Phase::RowParentName => {
                    if row_children.len() != 1 || row_attrs.len() != 1 || row_attrs[0].name != "r" || !row_decimal_matches(&row_attrs[0].value, self.position.row) || self.next_row == Some(false) {
                        self.phase = Phase::Ready;
                    } else {
                        let (n, done) = self.name.advance(data_name, budget); used = n;
                        if done { self.phase = Phase::RowName; self.offset = 0; }
                    }
                }
                Phase::RowName => {
                    let (prefix, _) = self.name.parts(data_name).ok_or_else(fault)?;
                    let (n, valid, done) = compare_name(row_name, prefix, b"row", &mut self.offset, budget); used = n;
                    if !valid { self.phase = Phase::Ready; }
                    else if done { self.drop_row = true; self.phase = Phase::Ready; }
                }
                Phase::Ready | Phase::Shape | Phase::ArrayRefusal => unreachable!(),
            }
            if used > work.saturating_sub(8) as usize || !effect.performed(used as u64)? { return Err(ValueError::invariant("numeric remove proof exceeded Work").with_retained_progress(progress(demand.copy_bytes))); }
            if self.phase == Phase::Ready {
                let drop_row = self.drop_row;
                let [sheet_data, row, cell] = self.position.path;
                self.result = Some(NumericRemovalSite { removal: if drop_row { WorksheetChildRemoval::Row { sheet_data, row } } else { WorksheetChildRemoval::Cell { sheet_data, row, cell } }, row: self.position.row, column: self.position.col, insertion_index: if drop_row { row } else { cell }, keep_row: !drop_row, value: self.value.ok_or_else(fault)?, anchor: self.anchor });
            }
            Ok(turn(required.map(NumericRemoveStatus::NeedWork).or_else(|| self.status()).unwrap_or(NumericRemoveStatus::Progress), progress(if parsing { size_of::<Self>() } else { size_of::<Self>() + used * 512 })))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📍️ Returns the supported structural decision only for the same original sources.
    pub fn site<M: NumericRemoveMutationSource>(&self, source: RetainedCloneRef<'_, M>, address: RetainedCloneRef<'_, XlsxCellAddress>, root: RetainedCloneRef<'_, XmlNode>, node: RetainedCloneRef<'_, XmlNode>) -> Option<NumericRemovalSite> {
        (self.phase == Phase::Ready && self.check(source, address, root, node).is_ok()).then_some(self.result).flatten()
    }

    /// ✅️ Reports whether all owned scratch has been retired.
    pub fn terminal_is_empty(&self) -> bool { self.closed }

    /// ♻️ Releases the closed owner under its original fixed receipt.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(proof) = output.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if !proof.closed { return Err(fault()); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(fault()); }
        *output = None;
        Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)))
    }

    fn status(&self) -> Option<NumericRemoveStatus> {
        match self.phase { Phase::Ready => Some(NumericRemoveStatus::Ready), Phase::Shape => Some(NumericRemoveStatus::UnsupportedShape), Phase::ArrayRefusal => Some(NumericRemoveStatus::UnsupportedArray), _ => None }
    }

    /// 🛑️ Seals the proof before controlled scratch retirement.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing { return Err(fault()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(fault()); }
        self.closing = true; self.request = None; self.membership.begin_retirement();
        Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)))
    }

    /// 📏️ Quotes one selected overlap replacement, scratch buffer or final close action.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(fault()); }
        if self.closed { return Ok(RetirementDemand::default()); }
        if let Some(growth) = self.growth.as_ref() {
            if growth.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<OverlapGrowth>>(), depth: 1, ..Default::default() }); }
            return growth.close_demand();
        }
        let bytes = self.membership.next_release_bytes();
        if bytes != 0 { return Ok(RetirementDemand { copy_bytes: self.membership.next_release_copy_bytes(), release_bytes: bytes, depth: 1, ..Default::default() }); }
        Ok(RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() })
    }

    /// ♻️ Returns one admitted scratch allocation or seals an empty proof.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = self.close_demand()?;
            if self.closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if let Some(growth) = self.growth.as_mut() {
                if !growth.terminal_is_empty() { return growth.close_step(effect).result.map(|step| RetainedCloneStep::Progress(step.progress())); }
                if !effect.performed(1)? { return Err(fault()); } self.growth = None;
                return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)));
            }
            if !effect.performed(1)? { return Err(fault()); }
            if demand.release_bytes != 0 {
                let released = self.membership.release_storage(demand.release_bytes);
                if released != demand.release_bytes { return Err(fault()); }
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { released_bytes: released, ..progress(demand.copy_bytes) }));
            }
            self.membership.take_retirement_diagnostic();
            if !self.membership.retirement_ready() { return Err(fault()); }
            self.closed = true;
            Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

impl Drop for NumericRemoveProof { fn drop(&mut self) { assert!(std::thread::panicking() || self.closed, "numeric remove proof requires paid scratch retirement"); } }
fn turn(status: NumericRemoveStatus, progress: RetainedCloneProgress) -> NumericRemoveTurn { NumericRemoveTurn { status, progress } }
fn fault() -> ValueError { ValueError::invariant("numeric remove proof state changed") }
fn progress(copied_bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() } }
fn full_grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX } }
fn element(node: &XmlNode) -> Result<(&str, &[semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr], &[XmlNode]), &'static str> { match node { XmlNode::Element { name, attrs, children } => Ok((name, attrs, children)), _ => Err("numeric removal ancestor is not an element") } }
fn path(root: &XmlNode, [data, row, cell]: [usize; 3]) -> Result<(&XmlNode, &XmlNode, &XmlNode, &XmlNode), &'static str> { let data = element(root)?.2.get(data).ok_or("numeric removal sheetData missing")?; let row = element(data)?.2.get(row).ok_or("numeric removal row missing")?; let cell = element(row)?.2.get(cell).ok_or("numeric removal cell missing")?; Ok((root, data, row, cell)) }
fn compare_name(actual: &str, prefix: &str, local: &[u8], offset: &mut usize, maximum: usize) -> (usize, bool, bool) { let bytes = actual.as_bytes(); let expected = prefix.len() + usize::from(!prefix.is_empty()) + local.len(); if bytes.len() != expected { return (0, false, false); } let mut used = 0; while *offset < expected && used < maximum { let byte = if *offset < prefix.len() { prefix.as_bytes()[*offset] } else if !prefix.is_empty() && *offset == prefix.len() { b':' } else { local[*offset - prefix.len() - usize::from(!prefix.is_empty())] }; if bytes[*offset] != byte { return (used + 1, false, false); } *offset += 1; used += 1; } (used, true, *offset == expected) }
fn row_decimal_matches(text: &str, row: u32) -> bool { let mut bytes = [0u8; 10]; let mut output = Cursor::new(&mut bytes[..]); { let written = write!(output, "{row}").is_ok(); let length = output.position() as usize; drop(output); written && text.as_bytes() == &bytes[..length] } }

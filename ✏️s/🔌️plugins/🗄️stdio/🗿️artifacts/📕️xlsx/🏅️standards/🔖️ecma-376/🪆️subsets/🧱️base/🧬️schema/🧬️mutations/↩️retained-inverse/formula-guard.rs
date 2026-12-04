//! 🧮 Source-bound formula eligibility for a retained cell edit.

use super::StoreCellSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

/// 🏷 Classifies only the physical formula; a cached value never replaces it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreFormulaKind { Scalar, Ordinary, Array, SharedMaster, SharedFollower, Other, Malformed }

/// 🚦 Reports one bounded scan, its minimum work, or an exact physical formula classification.
pub enum StoreFormulaGuardStep { Progress(RetainedCloneProgress), NeedWork(usize), Ready(RetainedCloneProgress, StoreFormulaKind) }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Child, Name, Namespace, CompareNamespace, Attributes, Index, Text, Ready }
#[derive(Clone, Copy, PartialEq, Eq)]
enum FormulaType { Normal, Array, Shared, Other }

/// 🪢 Holds a source-bound, allocation-free formula guard until paid retirement.
pub struct StoreFormulaGuard {
    snapshot: Identity, address: Identity, issuer: OriginalSourceTurnIssuerIdentity, path: [usize; 3],
    phase: Phase, child: usize, attribute: usize, offset: usize, text: usize,
    name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor,
    found: bool, result: StoreFormulaKind, formula_type: FormulaType, seen_type: bool,
    seen_index: bool, index: u32, seen_reference: bool, content: bool,
}

impl StoreFormulaGuard {
    /// 📏 Quotes fixed source binding and paid retirement.
    pub fn custody_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Selects the exact cell already authenticated against the original Store snapshot.
    pub fn receive(target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let demand = Self::custody_demand();
        if !granted(effect, demand, 4)? || !effect.performed(4)? { return Ok(pending()); }
        let mark = progress(demand);
        let position = target.position_in(snapshot, address).ok_or_else(|| fault().with_retained_progress(mark))?;
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| fault().with_retained_progress(mark))?;
        *output = Some(Self { snapshot: snapshot.reference_identity(), address: address.reference_identity(), issuer, path: position.path, phase: Phase::Child, child: 0, attribute: 0, offset: 0, text: 0, name: Default::default(), namespace: Default::default(), found: false, result: StoreFormulaKind::Scalar, formula_type: FormulaType::Normal, seen_type: false, seen_index: false, index: 0, seen_reference: false, content: false });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes one root projection and a bounded name, namespace or formula-content scan.
    pub fn next_demand(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.phase == Phase::Ready { return Ok((RetirementDemand::default(), 0)); }
        let budget = maximum.min(128);
        let projected = StoreCellSource::root_demand();
        let bytes = size_of::<Self>().checked_add(projected.copy_bytes).ok_or_else(fault)?;
        let work = StoreCellSource::root_work()?.checked_add(8).and_then(|n| n.checked_add(u64::try_from(budget).ok()?)).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes: bytes, depth: projected.depth.max(1), ..Default::default() }, work))
    }

    /// ⏭ Inspects at most the requested namespace or text units on the exact original worksheet.
    pub fn advance(&mut self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<StoreFormulaGuardStep> {
        let before = effect.performed_work();
        let result = (|| {
            self.check(target, snapshot, address, effect)?;
            if self.phase == Phase::Ready { return Ok(StoreFormulaGuardStep::Ready(Default::default(), self.result)); }
            if maximum == 0 { return Ok(StoreFormulaGuardStep::NeedWork(1)); }
            let (demand, work) = self.next_demand(maximum)?;
            if !granted(effect, demand, work)? { return Ok(StoreFormulaGuardStep::Progress(Default::default())); }
            let projection_work = StoreCellSource::root_work()?;
            if !effect.performed(projection_work + 8)? { return Err(fault()); }
            let issued = target.project_root(snapshot, address, effect.grant(), projection_work);
            let mark = progress(demand);
            if issued.work != u128::from(projection_work) { return Err(issued.result.err().unwrap_or_else(fault).with_retained_progress(mark)); }
            let (root, _) = issued.result.map_err(|error| error.with_retained_progress(mark))?.ok_or_else(|| fault().with_retained_progress(mark))?;
            let used = match self.scan(root.get(), address.get().namespace_uri.as_str(), maximum.min(128)) {
                Ok(used) => used,
                Err(error) => { let _ = effect.performed(maximum.min(128) as u64)?; return Err(ValueError::invariant(error).with_retained_progress(mark)); }
            };
            if used > maximum.min(128) || !effect.performed(used as u64)? { return Err(fault().with_retained_progress(mark)); }
            Ok(if self.phase == Phase::Ready { StoreFormulaGuardStep::Ready(mark, self.result) } else { StoreFormulaGuardStep::Progress(mark) })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🔒 Indicates shared-master materialization only for this same accepted source.
    /// `None` means the physical formula shape needs a separate policy.
    pub fn shared_materialization_needed(&self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>) -> Option<bool> {
        if self.phase != Phase::Ready || !self.matches(target, snapshot, address) { return None; }
        match self.result { StoreFormulaKind::Scalar | StoreFormulaKind::Ordinary | StoreFormulaKind::SharedFollower => Some(false), StoreFormulaKind::SharedMaster => Some(true), StoreFormulaKind::Array | StoreFormulaKind::Other | StoreFormulaKind::Malformed => None }
    }

    /// ♻ Returns the allocation-free guard under its original Store issuer.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(owner) = output.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let demand = Self::custody_demand();
        if !granted(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand);
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault().with_retained_progress(mark)); }
        *output = None; Ok(RetainedCloneStep::Complete(mark))
    }

    fn check(&self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if !self.matches(target, snapshot, address) || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); } Ok(())
    }
    fn matches(&self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>) -> bool {
        self.snapshot == snapshot.reference_identity() && self.address == address.reference_identity() && target.position_in(snapshot, address).is_some_and(|position| position.path == self.path)
    }
    fn next_child(&mut self) {
        self.child += 1; self.phase = Phase::Child; self.name = Default::default(); self.namespace = Default::default(); self.offset = 0;
    }
    fn malformed(&mut self) { self.result = StoreFormulaKind::Malformed; self.phase = Phase::Ready; }

    fn scan(&mut self, root: &XmlNode, expected: &str, budget: usize) -> Result<usize, &'static str> {
        let data = child(root, self.path[0])?; let row = child(data, self.path[1])?; let cell = child(row, self.path[2])?;
        let XmlNode::Element { children, .. } = cell else { return Err("formula cell changed"); };
        let Some(node) = children.get(self.child) else { self.phase = Phase::Ready; return Ok(0); };
        let XmlNode::Element { name, attrs, children: text } = node else { self.next_child(); return Ok(1); };
        let ancestors = [root, data, row, cell, node];
        match self.phase {
            Phase::Child => { self.phase = Phase::Name; Ok(0) }
            Phase::Name => {
                let (used, done) = self.name.advance(name, budget);
                if done { let (_, local) = self.name.parts(name).ok_or("formula name changed")?; if local == "f" { self.phase = Phase::Namespace; } else { self.next_child(); } }
                Ok(used)
            }
            Phase::Namespace => {
                let (prefix, _) = self.name.parts(name).ok_or("formula name changed")?;
                let (used, done) = self.namespace.advance(&ancestors, prefix, budget);
                if done { let uri = self.namespace.namespace(&ancestors).or_else(|| prefix.is_empty().then_some("")).ok_or("formula namespace unbound")?; if uri.len() == expected.len() { self.offset = 0; self.phase = Phase::CompareNamespace; } else { self.next_child(); } }
                Ok(used)
            }
            Phase::CompareNamespace => {
                let uri = self.namespace.namespace(&ancestors).unwrap_or("");
                let end = (self.offset + budget).min(uri.len());
                if uri.as_bytes()[self.offset..end] != expected.as_bytes()[self.offset..end] { let used = end - self.offset; self.next_child(); return Ok(used); }
                let used = end - self.offset; self.offset = end;
                if end == uri.len() { if self.found { self.malformed(); } else { self.found = true; self.phase = Phase::Attributes; } }
                Ok(used)
            }
            Phase::Attributes => {
                let Some(attr) = attrs.get(self.attribute) else { self.phase = Phase::Text; return Ok(0); };
                match attr.name.as_str() {
                    "t" => { if self.seen_type { self.malformed(); } else { self.seen_type = true; self.formula_type = match attr.value.as_str() { "normal" => FormulaType::Normal, "array" => FormulaType::Array, "shared" => FormulaType::Shared, _ => FormulaType::Other }; self.attribute += 1; } }
                    "si" => { if self.seen_index || attr.value.is_empty() { self.malformed(); } else { self.seen_index = true; self.index = 0; self.offset = 0; self.phase = Phase::Index; } }
                    "ref" => { if self.seen_reference { self.malformed(); } else { self.seen_reference = true; self.attribute += 1; } }
                    _ => self.attribute += 1,
                }
                Ok(1)
            }
            Phase::Index => {
                let value = attrs.get(self.attribute).ok_or("shared formula index changed")?.value.as_bytes();
                let mut used = 0;
                while self.offset < value.len() && used < budget {
                    let digit = value[self.offset]; self.offset += 1; used += 1;
                    if !digit.is_ascii_digit() { self.malformed(); return Ok(used); }
                    let Some(next) = self.index.checked_mul(10).and_then(|n| n.checked_add(u32::from(digit - b'0'))) else { self.malformed(); return Ok(used); };
                    self.index = next;
                }
                if self.offset == value.len() { self.attribute += 1; self.phase = Phase::Attributes; }
                Ok(used)
            }
            Phase::Text => {
                let Some(part) = text.get(self.text) else {
                    self.result = match self.formula_type {
                        FormulaType::Normal => StoreFormulaKind::Ordinary,
                        FormulaType::Array => StoreFormulaKind::Array,
                        FormulaType::Other => StoreFormulaKind::Other,
                        FormulaType::Shared if !self.seen_index || (!self.content && self.seen_reference) => StoreFormulaKind::Malformed,
                        FormulaType::Shared if self.content => StoreFormulaKind::SharedMaster,
                        FormulaType::Shared => StoreFormulaKind::SharedFollower,
                    };
                    if self.result == StoreFormulaKind::Malformed { self.phase = Phase::Ready; } else { self.next_child(); }
                    return Ok(0);
                };
                match part { XmlNode::Text { text } | XmlNode::CData { text } => self.content |= !text.is_empty(), XmlNode::Element { .. } => self.malformed(), _ => {} }
                self.text += 1; Ok(1)
            }
            Phase::Ready => Err("formula guard already completed"),
        }
    }
}
fn child(node: &XmlNode, index: usize) -> Result<&XmlNode, &'static str> { match node { XmlNode::Element { children, .. } => children.get(index).ok_or("formula ancestor missing"), _ => Err("formula ancestor changed") } }
fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("formula guard changed its original cell or issuer") }

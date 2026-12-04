//! 🔢 Paid scalar interpretation of the original worksheet cell for exact replacement undo.

use super::StoreCellSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::{XlsxCellValue, XlsxSnapshot}, vocabulary::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor}};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
const NUMBER_WORK: u64 = 2048;
const NUMBER_BYTES: usize = 384;

#[derive(Clone, Copy)]
enum Phase { Type, Name, Namespace, NamespaceBytes, Parse, Ready(DirectValue), Refused }

#[derive(Clone, Copy)]
enum Type { Number, Boolean, SharedString }
#[derive(Clone, Copy)]
enum DirectValue { Number(f64), Boolean(bool), SharedString(usize), Empty }

impl Type {
    fn parse(self, text: &str) -> Option<DirectValue> {
        if text.len() > NUMBER_BYTES { return None; }
        match self {
            Self::Number if text.is_empty() => Some(DirectValue::Empty),
            Self::Number => text.trim().parse::<f64>().ok().filter(|value| value.is_finite()).map(DirectValue::Number),
            Self::SharedString => text.trim().parse::<usize>().ok().map(DirectValue::SharedString),
            Self::Boolean => {
                let text = text.trim();
                Some(DirectValue::Boolean(text == "1" || text.eq_ignore_ascii_case("true")))
            }
        }
    }
}

/// 🚦 One original direct cell interpretation turn, including explicitly unsupported cells.
pub enum OriginalDirectCellStep {
    Progress(RetainedCloneProgress),
    Ready(RetainedCloneProgress),
    Unsupported(RetainedCloneProgress),
}

/// 🔒 Holds a typed direct-cell inverse value under its original worksheet address.
pub struct OriginalDirectCellValue {
    snapshot: Identity,
    address: Identity,
    path: [usize; 3],
    phase: Phase,
    attribute: usize,
    typed: Option<(usize, Type)>,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    offset: usize,
}

impl OriginalDirectCellValue {
    /// 📏 Quotes fixed source binding, or retirement of the allocation-free proof.
    pub fn custody_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Captures only an already authenticated original worksheet cell location.
    pub fn receive(
        target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let path = target.position_in(snapshot, address).ok_or_else(fault)?.path;
        let demand = Self::custody_demand();
        if !granted(effect, demand, 4)? || !effect.performed(4)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let mark = progress(demand);
        *output = Some(Self {
            snapshot: snapshot.reference_identity(), address: address.reference_identity(), path,
            phase: Phase::Type, attribute: 0, typed: None, name: Default::default(), namespace: Default::default(), offset: 0,
        });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// ⛽ Quotes one bounded shape scan or the fixed maximum work for scalar interpretation.
    pub fn next_demand(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if matches!(self.phase, Phase::Ready(_) | Phase::Refused) { return Ok((Default::default(), 0)); }
        let projected = StoreCellSource::root_demand();
        let copy_bytes = size_of::<Self>().checked_add(projected.copy_bytes).ok_or_else(fault)?;
        let budget = if matches!(self.phase, Phase::Parse) { NUMBER_WORK } else { u64::try_from(maximum).map_err(|_| fault())? };
        let work = StoreCellSource::root_work()?.checked_add(10).and_then(|work| work.checked_add(budget)).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes, depth: projected.depth.max(1), ..Default::default() }, work))
    }

    /// ⏭ Checks the original cell's type, single value element, namespace and bounded scalar spelling.
    pub fn advance(
        &mut self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>,
        maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<OriginalDirectCellStep> {
        let start = effect.performed_work();
        let result = (|| {
            if !self.matches(target, snapshot, address) { return Err(fault()); }
            let (demand, total) = self.next_demand(maximum)?;
            if total == 0 { return Ok(self.status(Default::default())); }
            if maximum == 0 || !granted(effect, demand, total)? { return Ok(OriginalDirectCellStep::Progress(Default::default())); }
            if !effect.performed(10)? { return Err(fault()); }
            let root_work = StoreCellSource::root_work()?;
            if !effect.performed(root_work)? { return Err(fault()); }
            let issued = target.project_root(snapshot, address, effect.grant(), root_work);
            if issued.work != u128::from(root_work) { return Err(issued.result.err().unwrap_or_else(fault)); }
            let (root, _) = issued.result?.ok_or_else(fault)?;
            let [sheet_data, row, cell] = self.path;
            let data = child(root.get(), sheet_data)?;
            let row = child(data, row)?;
            let cell = child(row, cell)?;
            let XmlNode::Element { attrs, children, .. } = cell else { return Err(fault()); };
            if matches!(self.phase, Phase::Type) {
                let work = self.scan_type(attrs, children.is_empty(), maximum)?;
                if !effect.performed(work)? { return Err(fault().with_retained_progress(progress(demand))); }
                return Ok(self.status(progress(demand)));
            }
            let [value @ XmlNode::Element { name, children: text_nodes, .. }] = children.as_slice() else {
                self.phase = Phase::Refused;
                return Ok(self.status(progress(demand)));
            };
            let text = match text_nodes.as_slice() {
                [] => "",
                [XmlNode::Text { text } | XmlNode::CData { text }] => text.as_str(),
                _ => {
                    self.phase = Phase::Refused;
                    return Ok(self.status(progress(demand)));
                }
            };
            let ancestors = [root.get(), data, row, cell, value];
            let work = match self.phase {
                Phase::Type => return Err(fault()),
                Phase::Name => {
                    let (used, complete) = self.name.advance(name, maximum);
                    if complete { self.phase = match self.name.parts(name) { Some((_, "v")) => Phase::Namespace, _ => Phase::Refused }; }
                    u64::try_from(used).map_err(|_| fault())?
                }
                Phase::Namespace => {
                    let prefix = self.name.parts(name).expect("proved scalar qualified name").0;
                    let (used, complete) = self.namespace.advance(&ancestors, prefix, maximum);
                    if complete { self.phase = Phase::NamespaceBytes; }
                    u64::try_from(used).map_err(|_| fault())?
                }
                Phase::NamespaceBytes => {
                    let namespace = self.namespace.namespace(&ancestors).unwrap_or_default().as_bytes();
                    let expected = address.get().namespace_uri.as_bytes();
                    if namespace.len() != expected.len() { self.phase = Phase::Refused; 0 }
                    else {
                        let amount = maximum.min(namespace.len() - self.offset);
                        let next = self.offset + amount;
                        if namespace[self.offset..next] != expected[self.offset..next] { self.phase = Phase::Refused; }
                        else if next == namespace.len() { self.phase = Phase::Parse; }
                        self.offset = next;
                        u64::try_from(amount).map_err(|_| fault())?
                    }
                }
                Phase::Parse => {
                    self.phase = self.scalar_type().parse(text).map_or(Phase::Refused, Phase::Ready);
                    NUMBER_WORK
                }
                Phase::Ready(_) | Phase::Refused => 0,
            };
            if !effect.performed(work)? { return Err(fault().with_retained_progress(progress(demand))); }
            Ok(self.status(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🔢 Reissues the exact scalar interpretation under the original Store source.
    pub fn value(
        &self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<(XlsxCellValue, RetainedCloneProgress)>, ValueError> {
        if !self.matches(target, snapshot, address) { return Err(fault()); }
        let Phase::Ready(value) = self.phase else { return Err(fault()); };
        let demand = Self::value_demand();
        if !granted(effect, demand, 4)? || !effect.performed(4)? { return Ok(None); }
        let value = match value {
            DirectValue::Number(number) => XlsxCellValue::Number(number),
            DirectValue::Boolean(value) => XlsxCellValue::Boolean(value),
            DirectValue::SharedString(index) => XlsxCellValue::SharedString(index),
            DirectValue::Empty => XlsxCellValue::Empty,
        };
        Ok(Some((value, progress(demand))))
    }

    pub(super) fn original_type_attribute(&self) -> Result<Option<usize>, ValueError> {
        if matches!(self.phase, Phase::Ready(_)) { Ok(self.typed.map(|(index, _)| index)) } else { Err(fault()) }
    }

    /// 📐 Quotes returning the exact fixed-size scalar value.
    pub fn value_demand() -> RetirementDemand { fixed(size_of::<XlsxCellValue>()) }

    /// ♻ Returns the allocation-free original direct-cell proof.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = Self::custody_demand();
        if !granted(effect, demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *output = None;
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    fn scalar_type(&self) -> Type { self.typed.map_or(Type::Number, |(_, kind)| kind) }

    fn scan_type(&mut self, attrs: &[XmlAttr], cell_is_empty: bool, maximum: usize) -> Result<u64, ValueError> {
        let start = self.attribute;
        for attribute in attrs.iter().skip(start).take(maximum) {
            self.attribute += 1;
            if attribute.name != "t" { continue; }
            self.phase = Phase::Refused;
            if self.typed.is_some() { break; }
            let kind = match attribute.value.as_str() {
                "n" => Type::Number,
                "b" => Type::Boolean,
                "s" => Type::SharedString,
                _ => break,
            };
            self.typed = Some((self.attribute - 1, kind));
            self.phase = Phase::Type;
        }
        if matches!(self.phase, Phase::Type) && self.attribute == attrs.len() {
            self.phase = if cell_is_empty { self.scalar_type().parse("").map_or(Phase::Refused, Phase::Ready) }
                else { Phase::Name };
        }
        u64::try_from(self.attribute - start).map_err(|_| fault())
    }

    fn matches(&self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>) -> bool {
        self.snapshot == snapshot.reference_identity() && self.address == address.reference_identity()
            && target.position_in(snapshot, address).is_some_and(|position| position.path == self.path)
    }

    fn status(&self, receipt: RetainedCloneProgress) -> OriginalDirectCellStep {
        match self.phase {
            Phase::Ready(_) => OriginalDirectCellStep::Ready(receipt),
            Phase::Refused => OriginalDirectCellStep::Unsupported(receipt),
            _ => OriginalDirectCellStep::Progress(receipt),
        }
    }
}

fn child(node: &XmlNode, index: usize) -> Result<&XmlNode, ValueError> {
    let XmlNode::Element { children, .. } = node else { return Err(fault()); };
    children.get(index).ok_or_else(fault)
}
fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("original direct cell value changed its worksheet source or work") }

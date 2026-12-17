//! 🔢️ Funded validation of one original ordinary numeric value element.

use crate::coordinate::{NumericCoordinateSource, NumericWorksheetSources, batch::OriginalBatchCoordinateMatch};
use crate::effect::{fixed, paid, progress};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::WorksheetAttributeCursor;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    SML_NS, SML_NS_STRICT, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor,
    XLSX_NUMERIC_LEXEME_MAX_BYTES, is_finite_numeric_lexeme,
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

const SOURCE_WORK: u64 = 10;
const MAX_TURN: usize = 512;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Type, Child, Name, Namespace, Value, Complete, Refused }

/// 🧮️ Checks the source cell's type, all direct children, and the sole numeric text.
pub struct OriginalNumericValueCursor {
    position: OriginalBatchCoordinateMatch,
    phase: Phase,
    type_attribute: WorksheetAttributeCursor,
    child: usize,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    value: Option<usize>,
}

/// 🪪️ A finite plain value at the exact original path. Array group ownership is established separately.
pub struct OriginalNumericValue {
    position: OriginalBatchCoordinateMatch,
    path: [usize; 5],
}

impl OriginalNumericValueCursor {
    /// 📏 Quotes fixed source-validation state without allocating worksheet storage.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🔓 Starts from the already authenticated first physical coordinate.
    pub fn receive<M: NumericCoordinateSource>(sources: &NumericWorksheetSources<'_, M>, position: &OriginalBatchCoordinateMatch, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::receive_demand(), SOURCE_WORK, |effect| {
            position.checked_position(sources.mutation, sources.snapshot, sources.root, effect)?;
            if output.is_some() { return Err(invalid()); }
            *output = Some(Self {
                position: *position, phase: Phase::Type, type_attribute: WorksheetAttributeCursor::default(),
                child: 0, name: WorksheetQualifiedNameCursor::default(), namespace: WorksheetNamespaceCursor::default(),
                value: None,
            });
            Ok(())
        })
    }

    /// 🚦 Indicates that a result was produced or the original cell was refused.
    pub fn is_terminal(&self) -> bool { matches!(self.phase, Phase::Complete | Phase::Refused) }

    /// 🧾 Quotes the fixed traversal and terminal shape output.
    pub fn advance_demand() -> RetirementDemand {
        RetirementDemand { depth: 6, ..fixed(size_of::<Self>() + size_of::<Option<OriginalNumericValue>>()) }
    }

    /// ⏱ Quotes the capped cursor advance or the finite decimal parse.
    pub fn advance_work(&self, body: usize) -> u64 {
        match self.phase {
            Phase::Complete | Phase::Refused => 0,
            Phase::Value => SOURCE_WORK + 2 * XLSX_NUMERIC_LEXEME_MAX_BYTES as u64,
            _ => SOURCE_WORK + body.min(MAX_TURN) as u64,
        }
    }

    /// ⏭ Validates one metered portion and transfers the exact plain-text source path.
    pub fn advance<M: NumericCoordinateSource>(&mut self, sources: &NumericWorksheetSources<'_, M>, body: usize, output: &mut Option<OriginalNumericValue>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        if self.is_terminal() { return RetainedWorkOutcome { result: Ok(Some(Default::default())), work: 0 }; }
        let demand = Self::advance_demand();
        paid(effect, demand, self.advance_work(body), |effect| {
            let (_, path) = self.position.checked_position(sources.mutation, sources.snapshot, sources.root, effect)?;
            if output.is_some() || !(1..=MAX_TURN).contains(&body) { return Err(invalid()); }
            let namespace = sources.mutation.get().worksheet_address().namespace_uri.as_str();
            let step = self.step(sources.root.get(), path, namespace, body, output);
            if step.is_err() { self.phase = Phase::Refused; }
            step.map_err(|error| error.with_retained_progress(progress(demand)))
        })
    }

    fn step(&mut self, root: &XmlNode, path: [usize; 3], expected: &str, body: usize, output: &mut Option<OriginalNumericValue>) -> Result<(), ValueError> {
        if !matches!(expected, SML_NS | SML_NS_STRICT) { return Err(invalid()); }
        let [root, data, row, cell] = ancestors(root, path)?;
        let XmlNode::Element { children, .. } = cell else { return Err(invalid()); };
        match self.phase {
            Phase::Type => {
                let (_, done) = self.type_attribute.advance_cell_type(&[root, data, row, cell], body).map_err(ValueError::invariant)?;
                if done {
                    if !matches!(self.type_attribute.value(cell), None | Some("n")) { return Err(invalid()); }
                    self.phase = Phase::Child;
                }
            }
            Phase::Child => match children.get(self.child) {
                Some(XmlNode::Element { .. }) => self.phase = Phase::Name,
                Some(_) => self.child += 1,
                None => self.phase = Phase::Value,
            },
            Phase::Name | Phase::Namespace => {
                let Some(child @ XmlNode::Element { name, .. }) = children.get(self.child) else { return Err(invalid()); };
                if self.phase == Phase::Name {
                    let (_, done) = self.name.advance(name, body);
                    if done { self.phase = Phase::Namespace; }
                } else {
                    let (prefix, local) = self.name.parts(name).ok_or_else(invalid)?;
                    let scope = [root, data, row, cell, child];
                    if self.namespace.advance(&scope, prefix, body).1 {
                        let namespace = self.namespace.namespace(&scope).or_else(|| prefix.is_empty().then_some("")).ok_or_else(invalid)?;
                        if namespace == expected {
                            if local == "f" { return Err(invalid()); }
                            if local == "v" && self.value.replace(self.child).is_some() { return Err(invalid()); }
                        }
                        self.child += 1;
                        self.name = WorksheetQualifiedNameCursor::default();
                        self.namespace = WorksheetNamespaceCursor::default();
                        self.phase = Phase::Child;
                    }
                }
            }
            Phase::Value => {
                let value = self.value.ok_or_else(invalid)?;
                let text = plain_text(cell, value)?;
                if !is_finite_numeric_lexeme(text) { return Err(invalid()); }
                *output = Some(OriginalNumericValue { position: self.position, path: [path[0], path[1], path[2], value, 0] });
                self.phase = Phase::Complete;
            }
            Phase::Complete | Phase::Refused => return Err(invalid()),
        }
        Ok(())
    }
}

impl OriginalNumericValue {
    /// 📐 Quotes borrowing the exact value and its mutation index.
    pub fn inspect_demand() -> RetirementDemand {
        RetirementDemand { depth: 6, ..fixed(size_of::<Option<(usize, [usize; 5], &str)>>()) }
    }

    /// ⏳ Quotes original identity and source path checks.
    pub const INSPECT_WORK: u64 = SOURCE_WORK;

    /// 🔍 Reborrows the original plain value without advancing any candidate or changing the workbook.
    pub fn inspect<'a, M: NumericCoordinateSource>(&self, sources: &NumericWorksheetSources<'a, M>, output: &mut Option<(usize, [usize; 5], &'a str)>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::inspect_demand(), Self::INSPECT_WORK, |effect| {
            if output.is_some() { return Err(invalid()); }
            *output = Some(self.borrowed(sources, effect)?);
            Ok(())
        })
    }

    pub(crate) fn borrowed<'a, M: NumericCoordinateSource>(&self, sources: &NumericWorksheetSources<'a, M>, effect: &RetainedAllocationEffect<'_>) -> Result<(usize, [usize; 5], &'a str), ValueError> {
        let (index, position) = self.position.checked_position(sources.mutation, sources.snapshot, sources.root, effect)?;
        let cell = ancestors(sources.root.get(), position)?[3];
        Ok((index, self.path, plain_text(cell, self.path[3])?))
    }
}

fn child(node: &XmlNode, index: usize) -> Result<&XmlNode, ValueError> {
    let XmlNode::Element { children, .. } = node else { return Err(invalid()); };
    children.get(index).ok_or_else(invalid)
}

fn ancestors(root: &XmlNode, path: [usize; 3]) -> Result<[&XmlNode; 4], ValueError> {
    let data = child(root, path[0])?;
    let row = child(data, path[1])?;
    Ok([root, data, row, child(row, path[2])?])
}

fn plain_text(cell: &XmlNode, value: usize) -> Result<&str, ValueError> {
    let XmlNode::Element { children, .. } = child(cell, value)? else { return Err(invalid()); };
    let [XmlNode::Text { text }] = children.as_slice() else { return Err(invalid()); };
    Ok(text)
}

fn invalid() -> ValueError { ValueError::invariant("numeric batch target is not an ordinary finite plain value") }

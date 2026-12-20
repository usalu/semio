//! 🔡 Work-funded retained node and attribute field emission.

use super::escape::{EscapeTurn, PagedEscapeCursor};
use super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::{RetainedXmlDocument, RetainedXmlDtdDeclaration, RetainedXmlExternalId, RetainedXmlNodeKind, RetainedXmlText};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};
use semio_framework_value_persistent::list::PagedList;

fn get_paid<'a, T, const N: usize>(list: &'a PagedList<T, N>, index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<&'a T, ValueError> {
    let turn = list.get_source_step(index, effect.remaining_work_units()?);
    let work = u64::try_from(turn.work).map_err(|_| ValueError::invariant("XML field lookup Work overflow"))?;
    if !effect.performed(work)? { return Err(ValueError::invariant("XML field lookup exceeded Work")); }
    turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML retained field disappeared"))
}

#[derive(Clone, Copy)]
pub(crate) enum Field {
    ElementName(usize),
    NodeText(usize),
    CData(usize),
    Comment(usize),
    InstructionTarget(usize),
    InstructionData(usize),
    AttributeName(usize),
    AttributeValue(usize),
    DeclarationVersion,
    DeclarationEncoding,
    DoctypeName,
    SystemId,
    PublicId,
    EntityName(usize),
    EntityValue(usize),
}

impl Field {
    pub(super) fn depth(self, document: &RetainedXmlDocument) -> Result<usize, ValueError> {
        match self {
            Self::AttributeName(index) | Self::AttributeValue(index) => document.attributes.next_get_depth_demand(index).map_err(ValueError::from),
            Self::ElementName(index) | Self::NodeText(index) | Self::CData(index) | Self::Comment(index) | Self::InstructionTarget(index) | Self::InstructionData(index) => document.nodes.next_get_depth_demand(index).map_err(ValueError::from),
            Self::EntityName(index) | Self::EntityValue(index) => document.doctype.as_ref().ok_or_else(|| ValueError::invariant("XML doctype disappeared"))?.declarations.next_get_depth_demand(index).map_err(ValueError::from),
            Self::DeclarationVersion | Self::DeclarationEncoding | Self::DoctypeName | Self::SystemId | Self::PublicId => Ok(0),
        }
    }

    pub(super) fn work_demand(self, document: &RetainedXmlDocument) -> Result<u64, ValueError> {
        let lookup = match self {
            Self::AttributeName(index) | Self::AttributeValue(index) => document.attributes.get_source_work_demand(index).map_err(ValueError::from)?,
            Self::ElementName(index) | Self::NodeText(index) | Self::CData(index) | Self::Comment(index) | Self::InstructionTarget(index) | Self::InstructionData(index) => document.nodes.get_source_work_demand(index).map_err(ValueError::from)?,
            Self::EntityName(index) | Self::EntityValue(index) => document.doctype.as_ref().ok_or_else(|| ValueError::invariant("XML doctype disappeared"))?.declarations.get_source_work_demand(index).map_err(ValueError::from)?,
            Self::DeclarationVersion | Self::DeclarationEncoding | Self::DoctypeName | Self::SystemId | Self::PublicId => 0,
        };
        lookup.checked_add(1).ok_or_else(|| ValueError::invariant("XML field Work overflow"))
    }

    pub(super) fn text<'a>(self, document: &'a RetainedXmlDocument, effect: &mut RetainedAllocationEffect<'_>) -> Result<&'a RetainedXmlText, ValueError> {
        if !effect.performed(1)? { return Err(ValueError::invariant("XML field selection exceeded Work")); }
        let value = match self {
            Self::AttributeName(index) => Some(&get_paid(&document.attributes, index, effect)?.name),
            Self::AttributeValue(index) => Some(&get_paid(&document.attributes, index, effect)?.value),
            Self::ElementName(index) => match &get_paid(&document.nodes, index, effect)?.value { RetainedXmlNodeKind::Element { name, .. } => Some(name), _ => None },
            Self::NodeText(index) => match &get_paid(&document.nodes, index, effect)?.value { RetainedXmlNodeKind::Text { text } => Some(text), _ => None },
            Self::CData(index) => match &get_paid(&document.nodes, index, effect)?.value { RetainedXmlNodeKind::CData { text } => Some(text), _ => None },
            Self::Comment(index) => match &get_paid(&document.nodes, index, effect)?.value { RetainedXmlNodeKind::Comment { text } => Some(text), _ => None },
            Self::InstructionTarget(index) => match &get_paid(&document.nodes, index, effect)?.value { RetainedXmlNodeKind::ProcessingInstruction { target, .. } => Some(target), _ => None },
            Self::InstructionData(index) => match &get_paid(&document.nodes, index, effect)?.value { RetainedXmlNodeKind::ProcessingInstruction { data, .. } => Some(data), _ => None },
            Self::DeclarationVersion => document.declaration.as_ref().map(|declaration| &declaration.version),
            Self::DeclarationEncoding => document.declaration.as_ref().and_then(|declaration| declaration.encoding.as_ref()),
            Self::DoctypeName => document.doctype.as_ref().map(|doctype| &doctype.name),
            Self::SystemId => document.doctype.as_ref().and_then(|doctype| doctype.external_id.as_ref()).map(|id| match id { RetainedXmlExternalId::System { system_id } | RetainedXmlExternalId::Public { system_id, .. } => system_id }),
            Self::PublicId => document.doctype.as_ref().and_then(|doctype| doctype.external_id.as_ref()).and_then(|id| match id { RetainedXmlExternalId::Public { public_id, .. } => Some(public_id), _ => None }),
            Self::EntityName(index) => Some(match get_paid(&document.doctype.as_ref().ok_or_else(|| ValueError::invariant("XML doctype disappeared"))?.declarations, index, effect)? { RetainedXmlDtdDeclaration::Entity { name, .. } => name }),
            Self::EntityValue(index) => Some(match get_paid(&document.doctype.as_ref().ok_or_else(|| ValueError::invariant("XML doctype disappeared"))?.declarations, index, effect)? { RetainedXmlDtdDeclaration::Entity { value, .. } => value }),
        };
        value.ok_or_else(|| ValueError::invariant("XML retained field changed"))
    }
}

#[derive(Clone, Copy)]
enum Phase { Quote, Emit { depth: usize, work: u64 }, Done }

pub(crate) struct FieldCursor { field: Field, escape: PagedEscapeCursor, phase: Phase }

impl FieldCursor {
    pub(crate) fn new(field: Field, mode: EscapeMode) -> Self { Self { field, escape: PagedEscapeCursor::new(mode), phase: Phase::Quote } }
    pub(crate) fn is_done(&self) -> bool { matches!(self.phase, Phase::Done) }
    pub(crate) fn is_quoted(&self) -> bool { !matches!(self.phase, Phase::Quote) }

    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        match self.phase {
            Phase::Quote => {
                let depth = self.field.depth(document)?;
                let work = self.field.work_demand(document)?.checked_add(2).ok_or_else(|| ValueError::invariant("XML field Work overflow"))?;
                Ok((RetirementDemand { depth, ..Default::default() }, work))
            }
            Phase::Emit { depth, work } => Ok((RetirementDemand { copy_bytes: 1, depth, ..Default::default() }, work)),
            Phase::Done => Ok((RetirementDemand::default(), 0)),
        }
    }

    pub(crate) fn advance_vec(&mut self, document: &RetainedXmlDocument, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        if output.len() > maximum_output_bytes { return Err(ValueError::invariant("XML output page exceeds its logical limit")); }
        if self.is_done() { return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })); }
        if output.len() == output.capacity().min(maximum_output_bytes) { return Ok(None); }
        let (demand, work) = self.next_demand(document)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let depth = self.field.depth(document)?;
        let lookup = self.field.work_demand(document)?;
        let text = self.field.text(document, effect)?;
        match self.phase {
            Phase::Quote => {
                if !effect.performed(1)? { return Err(ValueError::invariant("XML nested quote exceeded Work")); }
                let (nested_depth, nested_work) = self.escape.next_quote(text)?;
                let combined = lookup.checked_add(nested_work).and_then(|value| value.checked_add(2)).ok_or_else(|| ValueError::invariant("XML field Work overflow"))?;
                if !effect.performed(1)? { return Err(ValueError::invariant("XML quote state exceeded Work")); }
                self.phase = if nested_work == 0 { Phase::Done } else { Phase::Emit { depth: depth.max(nested_depth), work: combined } };
                Ok(Some(EscapeTurn { written: 0, progress: Default::default() }))
            }
            Phase::Emit { .. } => {
                let remaining = effect.remaining_work_units()?.checked_sub(2).ok_or_else(|| ValueError::invariant("XML field state Work is absent"))?;
                let grant = effect.grant();
                let turn = { let mut nested = effect.nested_within(grant, remaining); self.escape.advance_vec(text, output, maximum_output_bytes, &mut nested)? }.ok_or_else(|| ValueError::invariant("quoted XML field made no progress"))?;
                if !effect.performed(2)? { return Err(ValueError::invariant("XML field completion exceeded Work")); }
                self.phase = if self.escape.is_done(text) { Phase::Done } else { Phase::Quote };
                Ok(Some(turn))
            }
            Phase::Done => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
use super::{Field, FieldCursor};
use super::super::field_measure::FieldMeasure;
use super::super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn retained_element_name_is_emitted_into_single_byte_pages() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(4).unwrap();
    let hex = row.split('\t').next().unwrap();
    let bytes: Vec<_> = hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    let source = xml_document_from_text(std::str::from_utf8(&bytes).unwrap()).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let mut cursor = FieldCursor::new(Field::ElementName(document.root.unwrap()), EscapeMode::Raw);
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d46), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.is_done() { break; }
        let mut page = Vec::with_capacity(1);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut page, 1, effect))?.expect("original effect");
            let turn = turn.unwrap().expect("funded field advance");
            cx.consume_retained(turn.progress)?;
            Ok(())
        }).unwrap();
        actual.extend_from_slice(&page);
    }
    assert!(cursor.is_done());
    assert_eq!(actual, b"svg");
    let mut measure = FieldMeasure::new(Field::ElementName(document.root.unwrap()), EscapeMode::Raw);
    for _ in 0..100_000 {
        if measure.is_done() { break; }
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| measure.advance(&document, effect))?.expect("original effect");
            assert!(turn.unwrap().is_some());
            Ok(())
        }).unwrap();
    }
    assert!(measure.is_done());
    assert_eq!((measure.bytes(), measure.characters()), (3, 3));
    caller.retire(stock);
    let birth = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: owned_retirement_birth_bytes::<RetainedXmlDocument>(), maximum_release_bytes: 0, maximum_depth: 2 };
    let (mut owner, _) = admit_owned_retirement(document, birth).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.next_demand(0).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        if matches!(owner.close_step(grant).unwrap(), RetainedCloneStep::Complete(_)) { break; }
    }
    assert!(owner.terminal_is_empty());
}

}

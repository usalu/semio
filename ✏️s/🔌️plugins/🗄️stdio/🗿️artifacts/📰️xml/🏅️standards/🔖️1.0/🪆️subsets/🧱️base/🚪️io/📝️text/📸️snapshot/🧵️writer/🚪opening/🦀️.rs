//! 🚪 Work-funded canonical retained XML element opening.

use super::{escape::EscapeTurn, field_measure::FieldMeasure, fields::{Field, FieldCursor}, indent::IndentCursor, layout::wrap_attribute, literal::LiteralCursor};
use super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Prefix, Name, MeasureName, MeasureValue, Separator, AttributeName, Equals, AttributeValue, Quote, Closing, Done }

pub(crate) struct OpeningCursor {
    node: usize, attribute: usize, end: usize, empty: bool, depth: usize, column: usize, closing_width: usize,
    phase: Phase, literal: LiteralCursor, field: Option<FieldCursor>, measure: Option<FieldMeasure>, indent: Option<IndentCursor>, name_bytes: usize,
}

impl OpeningCursor {
    pub(crate) fn new(node: usize, first_attribute: usize, attribute_count: usize, empty: bool, depth: usize, column: usize, closing_width: usize) -> Result<Self, ValueError> {
        let end = first_attribute.checked_add(attribute_count).ok_or_else(|| ValueError::invariant("XML attribute range overflow"))?;
        Ok(Self { node, attribute: first_attribute, end, empty, depth, column, closing_width, phase: Phase::Prefix, literal: LiteralCursor::new(b"<"), field: None, measure: None, indent: None, name_bytes: 0 })
    }
    pub(crate) fn is_done(&self) -> bool { self.phase == Phase::Done }
    pub(crate) fn column(&self) -> usize { self.column }

    fn active(&self) -> bool {
        match self.phase {
            Phase::Prefix | Phase::Equals | Phase::Quote | Phase::Closing => !self.literal.is_done(),
            Phase::Separator => self.indent.as_ref().map_or_else(|| !self.literal.is_done(), |indent| !indent.is_done()),
            Phase::Name | Phase::AttributeName | Phase::AttributeValue => self.field.as_ref().is_some_and(|field| !field.is_done()),
            Phase::MeasureName | Phase::MeasureValue => self.measure.as_ref().is_some_and(|measure| !measure.is_done()),
            Phase::Done => false,
        }
    }

    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        let source = match self.phase {
            Phase::Prefix | Phase::Equals | Phase::Quote | Phase::Closing if !self.literal.is_done() => Some((RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)),
            Phase::Separator if self.indent.as_ref().is_some_and(|indent| !indent.is_done()) => Some((RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)),
            Phase::Separator if self.indent.is_none() && !self.literal.is_done() => Some((RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)),
            Phase::Name | Phase::AttributeName | Phase::AttributeValue if self.field.as_ref().is_some_and(|field| !field.is_done()) => Some(self.field.as_ref().unwrap().next_demand(document)?),
            Phase::MeasureName | Phase::MeasureValue if self.measure.as_ref().is_some_and(|measure| !measure.is_done()) => Some(self.measure.as_ref().unwrap().next_demand(document)?),
            Phase::Done => return Ok((RetirementDemand::default(), 0)),
            _ => None,
        };
        match source {
            Some((demand, work)) => Ok((demand, work.checked_add(2).ok_or_else(|| ValueError::invariant("XML opening Work overflow"))?)),
            None => Ok((RetirementDemand::default(), 16)),
        }
    }

    pub(crate) fn advance_vec(&mut self, document: &RetainedXmlDocument, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        if self.is_done() { return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })); }
        let (demand, work) = self.next_demand(document)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        if self.active() {
            let remaining = effect.remaining_work_units()?.checked_sub(2).ok_or_else(|| ValueError::invariant("XML column Work is absent"))?;
            let grant = effect.grant();
            let newline = self.phase == Phase::Separator && self.indent.as_ref().is_some_and(IndentCursor::at_start);
            let emits = !matches!(self.phase, Phase::MeasureName | Phase::MeasureValue);
            let safe_end = if newline || !emits { maximum_output_bytes } else { maximum_output_bytes.min(output.len().saturating_add(usize::MAX - self.column)) };
            if emits && !newline && safe_end == output.len() && self.column == usize::MAX { return Err(ValueError::invariant("XML column overflow")); }
            let turn = {
                let mut nested = effect.nested_within(grant, remaining);
                match self.phase {
                    Phase::Prefix | Phase::Equals | Phase::Quote | Phase::Closing => self.literal.advance_vec(output, safe_end, &mut nested)?,
                    Phase::Separator => match self.indent.as_mut() { Some(indent) => indent.advance_vec(output, safe_end, &mut nested)?, None => self.literal.advance_vec(output, safe_end, &mut nested)? },
                    Phase::Name | Phase::AttributeName | Phase::AttributeValue => self.field.as_mut().unwrap().advance_vec(document, output, safe_end, &mut nested)?,
                    Phase::MeasureName | Phase::MeasureValue => self.measure.as_mut().unwrap().advance(document, &mut nested)?.map(|()| EscapeTurn { written: 0, progress: Default::default() }),
                    Phase::Done => unreachable!(),
                }
            };
            let Some(turn) = turn else { return Ok(None); };
            if !effect.performed(2)? { return Err(ValueError::invariant("XML column exceeded Work")); }
            self.column = if newline && turn.written > 0 { turn.written - 1 } else { self.column.checked_add(turn.written).ok_or_else(|| ValueError::invariant("XML column overflow"))? };
            return Ok(Some(turn));
        }
        if !effect.performed(16)? { return Err(ValueError::invariant("XML opening state exceeded Work")); }
        self.phase = match self.phase {
            Phase::Prefix => { self.field = Some(FieldCursor::new(Field::ElementName(self.node), EscapeMode::Raw)); Phase::Name },
            Phase::Name if self.attribute == self.end => { self.literal = LiteralCursor::new(if self.empty { b"/>" } else { b">" }); Phase::Closing },
            Phase::Name | Phase::Quote if self.attribute < self.end => { self.measure = Some(FieldMeasure::new(Field::AttributeName(self.attribute), EscapeMode::Raw)); Phase::MeasureName },
            Phase::MeasureName => { self.name_bytes = self.measure.as_ref().unwrap().bytes(); self.measure = Some(FieldMeasure::new(Field::AttributeValue(self.attribute), EscapeMode::Attribute)); Phase::MeasureValue },
            Phase::MeasureValue => {
                let rendered = self.name_bytes.checked_add(self.measure.as_ref().unwrap().bytes()).and_then(|value| value.checked_add(3)).ok_or_else(|| ValueError::invariant("XML attribute width overflow"))?;
                let closing = if self.attribute + 1 == self.end { self.closing_width } else { 0 };
                if wrap_attribute(self.column, rendered, closing) { self.indent = Some(IndentCursor::new(self.depth)?); } else { self.indent = None; self.literal = LiteralCursor::new(b" "); }
                Phase::Separator
            }
            Phase::Separator => { self.field = Some(FieldCursor::new(Field::AttributeName(self.attribute), EscapeMode::Raw)); Phase::AttributeName },
            Phase::AttributeName => { self.literal = LiteralCursor::new(b"=\""); Phase::Equals },
            Phase::Equals => { self.field = Some(FieldCursor::new(Field::AttributeValue(self.attribute), EscapeMode::Attribute)); Phase::AttributeValue },
            Phase::AttributeValue => { self.literal = LiteralCursor::new(b"\""); Phase::Quote },
            Phase::Quote => { self.literal = LiteralCursor::new(if self.empty { b"/>" } else { b">" }); Phase::Closing },
            Phase::Closing => Phase::Done,
            Phase::Done => unreachable!(),
            _ => return Err(ValueError::invariant("XML opening state is inconsistent")),
        };
        if self.phase == Phase::Quote { self.attribute = self.attribute.checked_add(1).ok_or_else(|| ValueError::invariant("XML attribute index overflow"))?; }
        Ok(Some(EscapeTurn { written: 0, progress: Default::default() }))
    }
}

#[cfg(test)]
mod tests {
use super::OpeningCursor;
use crate::schema::snapshot::retained::{RetainedXmlDocument, RetainedXmlNodeKind};
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn retained_svg_opening_matches_shared_fixture_one_byte_at_a_time() {
    opening_case(0, false, 1);
    opening_case(1, true, 2);
}

fn opening_case(index: usize, empty: bool, closing_width: usize) {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(index).unwrap();
    let mut fields = row.split('\t');
    let decode = |hex: &str| hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
    let input = decode(fields.next().unwrap());
    let expected = decode(fields.next().unwrap());
    let opening_length = expected.iter().position(|byte| *byte == b'>').unwrap() + 1;
    let source = xml_document_from_text(std::str::from_utf8(&input).unwrap()).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let root = document.root.unwrap();
    let RetainedXmlNodeKind::Element { first_attribute, attribute_count, .. } = &document.nodes.get(root).unwrap().value else { panic!("root") };
    let mut cursor = OpeningCursor::new(root, *first_attribute, *attribute_count, empty, 0, 0, closing_width).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d4f), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.is_done() { break; }
        let mut page = Vec::with_capacity(2);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut page, 1, effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded opening advance").progress)?;
            Ok(())
        }).unwrap();
        actual.extend_from_slice(&page);
    }
    assert!(cursor.is_done());
    assert_eq!(actual, expected[..opening_length]);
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

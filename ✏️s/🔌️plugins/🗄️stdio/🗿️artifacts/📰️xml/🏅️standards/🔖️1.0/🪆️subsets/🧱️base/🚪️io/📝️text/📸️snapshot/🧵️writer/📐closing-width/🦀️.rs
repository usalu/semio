//! 📐 Work-funded closing width for canonical XML attribute wrapping.

use super::{field_measure::FieldMeasure, fields::Field, frames::{event_demand, event_work_demand, read_event, NodeKind}};
use super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

#[derive(Clone, Copy)]
enum Phase { Child(usize), Text, Name, Done }
pub(crate) struct ClosingWidthCursor { node: usize, phase: Phase, measure: Option<FieldMeasure>, text_characters: usize, width: Option<usize> }

impl ClosingWidthCursor {
    pub(crate) fn new(node: usize, first_child: Option<usize>) -> Self {
        Self { node, phase: first_child.map_or(Phase::Done, Phase::Child), measure: None, text_characters: 0, width: first_child.is_none().then_some(2) }
    }
    pub(crate) fn is_done(&self) -> bool { matches!(self.phase, Phase::Done) }
    pub(crate) fn width(&self) -> Option<usize> { self.width }
    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        let (demand, work) = match self.phase {
            Phase::Child(index) => (event_demand(document, index)?, event_work_demand(document, index)?),
            Phase::Text | Phase::Name if !self.measure.as_ref().unwrap().is_done() => self.measure.as_ref().unwrap().next_demand(document)?,
            Phase::Text | Phase::Name => (RetirementDemand::default(), 0),
            Phase::Done => return Ok((RetirementDemand::default(), 0)),
        };
        Ok((demand, work.checked_add(16).ok_or_else(|| ValueError::invariant("XML width Work overflow"))?))
    }
    pub(crate) fn advance(&mut self, document: &RetainedXmlDocument, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.is_done() { return Ok(Some(Default::default())); }
        let (demand, work) = self.next_demand(document)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let remaining = effect.remaining_work_units()?.checked_sub(16).ok_or_else(|| ValueError::invariant("XML width state Work is absent"))?;
        let grant = effect.grant();
        let mut progress = RetainedCloneProgress::default();
        match self.phase {
            Phase::Child(index) => {
                let turn = { let mut nested = effect.nested_within(grant, remaining); read_event(document, index, &mut nested)? }.ok_or_else(|| ValueError::invariant("quoted XML child made no progress"))?;
                progress = turn.progress;
                if !effect.performed(16)? { return Err(ValueError::invariant("XML child state exceeded Work")); }
                if turn.event.kind == NodeKind::Text && turn.event.next_sibling.is_none() {
                    self.measure = Some(FieldMeasure::new(Field::NodeText(index), EscapeMode::Text));
                    self.phase = Phase::Text;
                } else { self.width = Some(1); self.phase = Phase::Done; }
            }
            Phase::Text | Phase::Name if !self.measure.as_ref().unwrap().is_done() => {
                { let mut nested = effect.nested_within(grant, remaining); self.measure.as_mut().unwrap().advance(document, &mut nested)? }.ok_or_else(|| ValueError::invariant("quoted XML width made no progress"))?;
                if !effect.performed(16)? { return Err(ValueError::invariant("XML width state exceeded Work")); }
            }
            Phase::Text => {
                if !effect.performed(16)? { return Err(ValueError::invariant("XML width state exceeded Work")); }
                self.text_characters = self.measure.as_ref().unwrap().characters();
                self.measure = Some(FieldMeasure::new(Field::ElementName(self.node), EscapeMode::Raw));
                self.phase = Phase::Name;
            }
            Phase::Name => {
                let width = self.text_characters.checked_add(self.measure.as_ref().unwrap().bytes()).and_then(|value| value.checked_add(4)).ok_or_else(|| ValueError::invariant("XML closing width overflow"))?;
                if !effect.performed(16)? { return Err(ValueError::invariant("XML width state exceeded Work")); }
                self.width = Some(width);
                self.phase = Phase::Done;
            }
            Phase::Done => unreachable!(),
        }
        Ok(Some(progress))
    }
}

#[cfg(test)]
mod tests {
use super::ClosingWidthCursor;
use crate::schema::snapshot::retained::{RetainedXmlDocument, RetainedXmlNodeKind};
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn sole_text_child_width_counts_escaped_scalars() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(2).unwrap();
    let hex = row.split('\t').next().unwrap();
    let bytes: Vec<_> = hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    let source = xml_document_from_text(std::str::from_utf8(&bytes).unwrap()).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let root = document.root.unwrap();
    let RetainedXmlNodeKind::Element { first_child, .. } = &document.nodes.get(root).unwrap().value else { panic!("root") };
    let mut cursor = ClosingWidthCursor::new(root, *first_child);
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d57), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    for _ in 0..100_000 {
        if cursor.is_done() { break; }
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance(&document, effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded width advance"))?;
            Ok(())
        }).unwrap();
    }
    assert_eq!(cursor.width(), Some("世界 &amp; مرحبا".chars().count() + 1 + 4));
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

//! 📨 Bounded canonical retained processing-instruction emission.

use super::{escape::EscapeTurn, fields::{Field, FieldCursor}, literal::LiteralCursor};
use super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};

enum Phase { Prefix, Target, DataQuote, Separator, Data, Suffix, Done }

pub(crate) struct InstructionCursor { phase: Phase, literal: LiteralCursor, target: FieldCursor, data: FieldCursor }

impl InstructionCursor {
    pub(crate) fn new(node: usize) -> Self {
        Self { phase: Phase::Prefix, literal: LiteralCursor::new(b"<?"), target: FieldCursor::new(Field::InstructionTarget(node), EscapeMode::Raw), data: FieldCursor::new(Field::InstructionData(node), EscapeMode::Raw) }
    }
    pub(crate) fn is_done(&self) -> bool { matches!(self.phase, Phase::Done) }

    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        match self.phase {
            Phase::Prefix | Phase::Separator | Phase::Suffix if !self.literal.is_done() => Ok((RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)),
            Phase::Target if !self.target.is_done() => self.target.next_demand(document),
            Phase::DataQuote if !self.data.is_quoted() => self.data.next_demand(document),
            Phase::Data if !self.data.is_done() => self.data.next_demand(document),
            Phase::Done => Ok((RetirementDemand::default(), 0)),
            _ => Ok((RetirementDemand::default(), 4)),
        }
    }

    pub(crate) fn advance_vec(&mut self, document: &RetainedXmlDocument, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        match self.phase {
            Phase::Prefix | Phase::Separator | Phase::Suffix if !self.literal.is_done() => return self.literal.advance_vec(output, maximum_output_bytes, effect),
            Phase::Target if !self.target.is_done() => return self.target.advance_vec(document, output, maximum_output_bytes, effect),
            Phase::DataQuote if !self.data.is_quoted() => return self.data.advance_vec(document, output, maximum_output_bytes, effect),
            Phase::Data if !self.data.is_done() => return self.data.advance_vec(document, output, maximum_output_bytes, effect),
            Phase::Done => return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })),
            _ => {}
        }
        if effect.grant().maximum_items == 0 || !effect.funds(RetirementDemand::default(), 4)? { return Ok(None); }
        if !effect.performed(4)? { return Err(ValueError::invariant("XML instruction state exceeded Work")); }
        self.phase = match self.phase {
            Phase::Prefix => Phase::Target,
            Phase::Target => Phase::DataQuote,
            Phase::DataQuote if self.data.is_done() => { self.literal = LiteralCursor::new(b"?>"); Phase::Suffix },
            Phase::DataQuote => { self.literal = LiteralCursor::new(b" "); Phase::Separator },
            Phase::Separator => Phase::Data,
            Phase::Data => { self.literal = LiteralCursor::new(b"?>"); Phase::Suffix },
            Phase::Suffix => Phase::Done,
            Phase::Done => unreachable!(),
        };
        Ok(Some(EscapeTurn { written: 0, progress: Default::default() }))
    }
}

#[cfg(test)]
mod tests {
use super::InstructionCursor;
use crate::schema::snapshot::retained::{RetainedXmlDocument, RetainedXmlNodeKind};
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn retained_processing_instruction_emits_canonical_bytes() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(3).unwrap();
    let hex = row.split('\t').next().unwrap();
    let bytes: Vec<_> = hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    let source = xml_document_from_text(std::str::from_utf8(&bytes).unwrap()).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let RetainedXmlNodeKind::Element { first_child: Some(first), .. } = &document.nodes.get(document.root.unwrap()).unwrap().value else { panic!("root") };
    let second = document.nodes.get(*first).unwrap().next_sibling.unwrap();
    let instruction = document.nodes.get(second).unwrap().next_sibling.unwrap();
    let mut cursor = InstructionCursor::new(instruction);
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d49), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.is_done() { break; }
        let mut page = Vec::with_capacity(2);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut page, 1, effect))?.expect("original effect");
            let turn = turn.unwrap().expect("funded instruction advance");
            cx.consume_retained(turn.progress)?;
            Ok(())
        }).unwrap();
        actual.extend_from_slice(&page);
    }
    assert!(cursor.is_done());
    assert_eq!(actual, b"<?p data?>");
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

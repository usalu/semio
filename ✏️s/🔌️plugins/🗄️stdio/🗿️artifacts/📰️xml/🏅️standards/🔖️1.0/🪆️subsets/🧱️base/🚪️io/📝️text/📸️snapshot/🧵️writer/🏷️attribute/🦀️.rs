//! 🏷️ Quoted retained SVG/XML attribute-value emission.

use super::escape::PagedEscapeCursor;
use super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

#[derive(Clone, Copy)]
struct Quote { depth: usize, work: u64 }

#[derive(Clone, Copy)]
enum Phase { Quote, Emit(Quote), Done }

pub(crate) struct AttributeTurn {
    pub(crate) written: usize,
    pub(crate) progress: RetainedCloneProgress,
}

pub(crate) struct AttributeEscapeCursor {
    attribute: usize,
    escape: PagedEscapeCursor,
    phase: Phase,
}

impl AttributeEscapeCursor {
    pub(crate) fn new(attribute: usize) -> Self {
        Self { attribute, escape: PagedEscapeCursor::new(EscapeMode::Attribute), phase: Phase::Quote }
    }

    pub(crate) fn is_done(&self) -> bool { matches!(self.phase, Phase::Done) }

    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        if self.is_done() { return Ok((RetirementDemand::default(), 0)); }
        if self.attribute >= document.attributes.len() { return Err(ValueError::invariant("XML traversal attribute is outside the retained document")); }
        match self.phase {
            Phase::Quote => {
                let depth = document.attributes.next_get_depth_demand(self.attribute).map_err(ValueError::from)?;
                let work = document.attributes.get_source_work_demand(self.attribute).map_err(ValueError::from)?.checked_add(2).ok_or_else(|| ValueError::invariant("XML attribute Work overflow"))?;
                Ok((RetirementDemand { depth, ..Default::default() }, work))
            }
            Phase::Emit(quote) => Ok((RetirementDemand { copy_bytes: 1, depth: quote.depth, ..Default::default() }, quote.work)),
            Phase::Done => Ok((RetirementDemand::default(), 0)),
        }
    }

    pub(crate) fn advance_vec(&mut self, document: &RetainedXmlDocument, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<AttributeTurn>, ValueError> {
        if output.len() > maximum_output_bytes { return Err(ValueError::invariant("XML output page already exceeds its logical limit")); }
        if self.is_done() { return Ok(Some(AttributeTurn { written: 0, progress: Default::default() })); }
        if output.len() == output.capacity().min(maximum_output_bytes) { return Ok(None); }
        if self.attribute >= document.attributes.len() { return Err(ValueError::invariant("XML traversal attribute is outside the retained document")); }
        let attribute_depth = document.attributes.next_get_depth_demand(self.attribute).map_err(ValueError::from)?;
        let attribute_work = document.attributes.get_source_work_demand(self.attribute).map_err(ValueError::from)?;
        match self.phase {
            Phase::Quote => {
                let work = attribute_work.checked_add(2).ok_or_else(|| ValueError::invariant("XML attribute Work overflow"))?;
                let demand = RetirementDemand { depth: attribute_depth, ..Default::default() };
                if !effect.funds(demand, work)? { return Ok(None); }
                let read = document.attributes.get_source_step(self.attribute, effect.remaining_work_units()?);
                let actual = u64::try_from(read.work).map_err(|_| ValueError::invariant("XML attribute lookup Work overflow"))?;
                if !effect.performed(actual)? { return Err(ValueError::invariant("XML attribute lookup exceeded Work")); }
                let attribute = read.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML retained attribute disappeared"))?;
                if !effect.performed(1)? { return Err(ValueError::invariant("XML attribute nested quote exceeded Work")); }
                let (nested_depth, nested) = self.escape.next_quote(&attribute.value)?;
                let depth = nested_depth.max(attribute_depth);
                let combined = attribute_work.checked_add(nested).and_then(|value| value.checked_add(2)).ok_or_else(|| ValueError::invariant("XML attribute Work overflow"))?;
                if !effect.performed(1)? { return Err(ValueError::invariant("XML attribute quote exceeded Work")); }
                self.phase = if nested == 0 { Phase::Done } else { Phase::Emit(Quote { depth, work: combined }) };
                Ok(Some(AttributeTurn { written: 0, progress: Default::default() }))
            }
            Phase::Emit(quote) => {
                let demand = RetirementDemand { copy_bytes: 1, depth: quote.depth, ..Default::default() };
                if !effect.funds(demand, quote.work)? { return Ok(None); }
                let read = document.attributes.get_source_step(self.attribute, effect.remaining_work_units()?);
                let actual = u64::try_from(read.work).map_err(|_| ValueError::invariant("XML attribute lookup Work overflow"))?;
                if !effect.performed(actual)? { return Err(ValueError::invariant("XML attribute lookup exceeded Work")); }
                let attribute = read.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML retained attribute disappeared"))?;
                let remaining = effect.remaining_work_units()?.checked_sub(2).ok_or_else(|| ValueError::invariant("XML attribute state Work is absent"))?;
                let grant = effect.grant();
                let turn = {
                    let mut nested = effect.nested_within(grant, remaining);
                    self.escape.advance_vec(&attribute.value, output, maximum_output_bytes, &mut nested)?
                }.ok_or_else(|| ValueError::invariant("quoted XML attribute made no progress"))?;
                if !effect.performed(1)? { return Err(ValueError::invariant("XML attribute completion check exceeded Work")); }
                let done = self.escape.is_done(&attribute.value);
                if !effect.performed(1)? { return Err(ValueError::invariant("XML attribute state exceeded Work")); }
                self.phase = if done { Phase::Done } else { Phase::Quote };
                Ok(Some(AttributeTurn { written: turn.written, progress: turn.progress }))
            }
            Phase::Done => Ok(Some(AttributeTurn { written: 0, progress: Default::default() })),
        }
    }
}

#[cfg(test)]
mod tests {
use super::AttributeEscapeCursor;
use crate::schema::snapshot::retained::{RetainedXmlDocument, RetainedXmlNodeKind};
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn svg_path_attribute_emits_from_the_retained_dom() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(4).unwrap();
    let hex = row.split('\t').next().unwrap();
    let bytes: Vec<_> = hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    let source = xml_document_from_text(std::str::from_utf8(&bytes).unwrap()).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let RetainedXmlNodeKind::Element { first_child: Some(path), .. } = &document.nodes.get(document.root.unwrap()).unwrap().value else { panic!("SVG root") };
    let RetainedXmlNodeKind::Element { first_attribute, attribute_count: 1, .. } = &document.nodes.get(*path).unwrap().value else { panic!("SVG path") };
    let mut cursor = AttributeEscapeCursor::new(*first_attribute);
    let (quote_demand, quote_work) = cursor.next_demand(&document).unwrap();
    assert_eq!(quote_demand.copy_bytes, 0);
    assert!(quote_work > 0);
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d41), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut invalid = AttributeEscapeCursor::new(document.attributes.len());
    let mut invalid_page = Vec::with_capacity(7);
    caller.turn(stock, |cx| {
        let (turn, work) = cx.with_original_effect(stock, |_, effect| invalid.advance_vec(&document, &mut invalid_page, 7, effect))?.expect("original effect");
        assert!(turn.is_err());
        assert_eq!(work, 0);
        Ok(())
    }).unwrap();
    assert!(invalid_page.is_empty());
    let mut denied_page = Vec::with_capacity(7);
    caller.turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut denied_page, 7, effect))?.expect("original effect");
        assert_eq!(turn.unwrap().expect("funded quote").written, 0);
        Ok(())
    }).unwrap();
    let (emit_demand, emit_work) = cursor.next_demand(&document).unwrap();
    assert_eq!(emit_demand.copy_bytes, 1);
    assert!(emit_work > quote_work);
    caller.turn(stock, |cx| {
        let (turn, work) = cx.with_original_effect(stock, |_, effect| {
            let grant = effect.grant();
            let mut shallow = effect.nested_within(grant, emit_work - 1);
            cursor.advance_vec(&document, &mut denied_page, 7, &mut shallow)
        })?.expect("original effect");
        assert!(turn.unwrap().is_none());
        assert_eq!(work, 0);
        Ok(())
    }).unwrap();
    assert_eq!(cursor.next_demand(&document).unwrap(), (emit_demand, emit_work));
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
    caller.turn(stock, |cx| {
        if let Some((turn, work)) = cx.with_original_effect(denied, |_, effect| cursor.advance_vec(&document, &mut denied_page, 7, effect))? {
            assert!(turn.unwrap().is_none());
            assert_eq!(work, 0);
        }
        Ok(())
    }).unwrap();
    assert!(denied_page.is_empty());
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.is_done() { break; }
        let mut bytes = Vec::with_capacity(7);
        let written = caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut bytes, 7, effect))?.expect("original effect");
            let turn = turn.unwrap().expect("funded attribute advance");
            cx.consume_retained(turn.progress)?;
            Ok(turn.written)
        }).unwrap();
        assert_eq!(written, bytes.len());
        actual.extend_from_slice(&bytes);
    }
    assert!(cursor.is_done());
    assert_eq!(cursor.next_demand(&document).unwrap(), (Default::default(), 0));
    assert_eq!(actual, b"M 0 0 L 31 0");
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

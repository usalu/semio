//! 📏️ Work-funded escaped widths of retained paged XML text.

use super::super::escape_cursor::{EscapeMeasure, EscapeMode};
use crate::schema::snapshot::retained::RetainedXmlText;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};

pub(crate) struct PagedEscapeMeasure {
    chunk: usize,
    measure: EscapeMeasure,
}

impl PagedEscapeMeasure {
    pub(crate) fn new(mode: EscapeMode) -> Self { Self { chunk: 0, measure: EscapeMeasure::new(mode) } }
    pub(crate) fn is_done(&self, source: &RetainedXmlText) -> bool { self.chunk == source.chunks.len() }
    pub(crate) fn bytes(&self) -> usize { self.measure.bytes }
    pub(crate) fn characters(&self) -> usize { self.measure.characters }

    pub(crate) fn next_work_demand(&self, source: &RetainedXmlText) -> Result<u64, ValueError> {
        Ok(self.next_quote(source)?.1)
    }

    pub(crate) fn next_quote(&self, source: &RetainedXmlText) -> Result<(usize, u64), ValueError> {
        if self.chunk > source.chunks.len() { return Err(ValueError::invariant("XML text source changed")); }
        if self.is_done(source) { return Ok((0, 0)); }
        let depth = source.chunks.next_get_depth_demand(self.chunk).map_err(ValueError::from)?;
        let work = source.chunks.get_source_work_demand(self.chunk).map_err(ValueError::from)?.checked_add(4).ok_or_else(|| ValueError::invariant("XML text Work overflow"))?;
        Ok((depth, work))
    }

    pub(crate) fn advance(&mut self, source: &RetainedXmlText, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<()>, ValueError> {
        let minimum = self.next_work_demand(source)?;
        if self.is_done(source) { return Ok(Some(())); }
        let depth = source.chunks.next_get_depth_demand(self.chunk).map_err(ValueError::from)?;
        let demand = RetirementDemand { depth, ..Default::default() };
        if effect.grant().maximum_items == 0 || !effect.funds(demand, minimum)? { return Ok(None); }
        let read = source.chunks.get_source_step(self.chunk, effect.remaining_work_units()?);
        let read_work = u64::try_from(read.work).map_err(|_| ValueError::invariant("XML text lookup Work overflow"))?;
        if !effect.performed(read_work)? { return Err(ValueError::invariant("XML text lookup exceeded Work")); }
        let chunk = read.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML text chunk disappeared"))?;
        while !self.measure.is_done(chunk) && effect.remaining_work_units()? >= 4 {
            if !effect.performed(4)? { return Err(ValueError::invariant("XML measurement exceeded Work")); }
            self.measure.advance_one(chunk).map_err(|_| ValueError::invariant("XML escaped width overflow"))?;
        }
        if self.measure.is_done(chunk) && effect.remaining_work_units()? >= 2 {
            if !effect.performed(2)? { return Err(ValueError::invariant("XML chunk completion exceeded Work")); }
            self.chunk += 1;
            self.measure.reset_position();
        }
        Ok(Some(()))
    }
}

#[cfg(test)]
mod tests {
use super::PagedEscapeMeasure;
use super::super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlText;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn paged_measurement_preserves_fixture_widths_under_original_work() {
    let row = include_str!("../../🧵️escape/🧪️fixtures/🔣️.tsv").lines().nth(4).unwrap();
    let fields: Vec<_> = row.split('\t').collect();
    let decode = |hex: &str| String::from_utf8(hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()).unwrap();
    let input = decode(fields[1]);
    let expected = decode(fields[2]);
    let text = RetainedXmlText::try_from_str(&input).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d4d), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut cursor = PagedEscapeMeasure::new(EscapeMode::Attribute);
    let denied = RetainedCloneGrant { maximum_depth: 0, ..stock };
    caller.turn(stock, |cx| {
        if let Some((turn, work)) = cx.with_original_effect(denied, |_, effect| cursor.advance(&text, effect))? {
            assert!(turn.unwrap().is_none());
            assert_eq!(work, 0);
        }
        Ok(())
    }).unwrap();
    let denied = RetainedCloneGrant { maximum_items: 0, ..stock };
    caller.turn(stock, |cx| {
        if let Some((turn, work)) = cx.with_original_effect(denied, |_, effect| cursor.advance(&text, effect))? {
            assert!(turn.unwrap().is_none());
            assert_eq!(work, 0);
        }
        Ok(())
    }).unwrap();
    assert_eq!((cursor.bytes(), cursor.characters()), (0, 0));
    for _ in 0..100_000 {
        if cursor.is_done(&text) { break; }
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance(&text, effect))?.expect("original effect");
            assert!(turn.unwrap().is_some());
            Ok(())
        }).unwrap();
    }
    assert!(cursor.is_done(&text));
    assert_eq!((cursor.bytes(), cursor.characters()), (expected.len(), expected.chars().count()));
    caller.retire(stock);
    let birth = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: owned_retirement_birth_bytes::<RetainedXmlText>(), maximum_release_bytes: 0, maximum_depth: 2 };
    let (mut owner, _) = admit_owned_retirement(text, birth).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.next_demand(0).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        if matches!(owner.close_step(grant).unwrap(), RetainedCloneStep::Complete(_)) { break; }
    }
    assert!(owner.terminal_is_empty());
}

}

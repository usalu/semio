//! ↪️ Work-funded canonical attribute indentation.

use super::escape::EscapeTurn;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

pub(crate) struct IndentCursor { position: usize, total: usize }

impl IndentCursor {
    pub(crate) fn new(depth: usize) -> Result<Self, ValueError> {
        let total = depth.checked_add(1).and_then(|value| value.checked_mul(4)).and_then(|value| value.checked_add(1)).ok_or_else(|| ValueError::invariant("XML indentation overflow"))?;
        Ok(Self { position: 0, total })
    }
    pub(crate) fn is_done(&self) -> bool { self.position == self.total }
    pub(crate) fn at_start(&self) -> bool { self.position == 0 }

    pub(crate) fn advance_vec(&mut self, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        if output.len() > maximum_output_bytes { return Err(ValueError::invariant("XML output page exceeds its logical limit")); }
        if self.is_done() { return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })); }
        let maximum = (output.capacity().min(maximum_output_bytes) - output.len()).min(effect.grant().maximum_copy_bytes);
        if maximum == 0 || effect.grant().maximum_items == 0 || !effect.funds(RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)? { return Ok(None); }
        let mut written = 0;
        while written < maximum && !self.is_done() && effect.remaining_work_units()? >= 3 {
            if !effect.performed(3)? { return Err(ValueError::invariant("XML indentation exceeded Work")); }
            output.push(if self.position == 0 { b'\n' } else { b' ' });
            self.position += 1;
            written += 1;
        }
        Ok(Some(EscapeTurn { written, progress: RetainedCloneProgress { copied_items: usize::from(written > 0), copied_bytes: written, ..Default::default() } }))
    }
}

#[cfg(test)]
mod tests {
use super::IndentCursor;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[test]
fn wrapped_attribute_indent_matches_shared_fixture() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(1).unwrap();
    let expected_hex = row.split('\t').nth(1).unwrap();
    let expected: Vec<_> = expected_hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    assert!(expected.windows(5).any(|window| window == b"\n    "));
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d57), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut cursor = IndentCursor::new(0).unwrap();
    let mut actual = Vec::new();
    for _ in 0..10 {
        if cursor.is_done() { break; }
        let mut page = Vec::with_capacity(2);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&mut page, 1, effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded indentation").progress)?;
            Ok(())
        }).unwrap();
        actual.extend_from_slice(&page);
    }
    assert!(cursor.is_done());
    assert_eq!(actual, b"\n    ");
    assert!(IndentCursor::new(usize::MAX).is_err());
    caller.retire(stock);
}

}

//! 🔣 Work-funded XML punctuation emission.

use super::escape::EscapeTurn;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

pub(crate) struct LiteralCursor { literal: &'static [u8], position: usize }

impl LiteralCursor {
    pub(crate) fn new(literal: &'static [u8]) -> Self { Self { literal, position: 0 } }
    pub(crate) fn is_done(&self) -> bool { self.position == self.literal.len() }

    pub(crate) fn advance_vec(&mut self, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        if output.len() > maximum_output_bytes { return Err(ValueError::invariant("XML output page exceeds its logical limit")); }
        if self.is_done() { return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })); }
        let available = output.capacity().min(maximum_output_bytes) - output.len();
        let maximum = available.min(effect.grant().maximum_copy_bytes);
        if maximum == 0 || effect.grant().maximum_items == 0 || !effect.funds(RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)? { return Ok(None); }
        let mut written = 0;
        while written < maximum && !self.is_done() && effect.remaining_work_units()? >= 3 {
            if !effect.performed(3)? { return Err(ValueError::invariant("XML literal exceeded Work")); }
            output.push(self.literal[self.position]);
            self.position += 1;
            written += 1;
        }
        Ok(Some(EscapeTurn { written, progress: RetainedCloneProgress { copied_items: usize::from(written > 0), copied_bytes: written, ..Default::default() } }))
    }
}

#[cfg(test)]
mod tests {
use super::LiteralCursor;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[test]
fn punctuation_resumes_at_page_limit() {
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d4c), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut cursor = LiteralCursor::new(b"</");
    let mut actual = Vec::new();
    for _ in 0..10 {
        if cursor.is_done() { break; }
        let mut page = Vec::with_capacity(2);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&mut page, 1, effect))?.expect("original effect");
            let turn = turn.unwrap().expect("funded literal advance");
            cx.consume_retained(turn.progress)?;
            Ok(())
        }).unwrap();
        assert!(page.len() <= 1);
        actual.extend_from_slice(&page);
    }
    assert!(cursor.is_done());
    assert_eq!(actual, b"</");
    caller.retire(stock);
}

}

//! 🔤️ Work-funded canonical escaping from retained paged XML text.

use super::super::escape_cursor::{EscapeCursor, EscapeMode};
use crate::schema::snapshot::retained::RetainedXmlText;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

#[path = "🪣sink/🦀️.rs"]
mod sink;
use sink::{ByteSink, VecPage};
#[cfg(test)]
use sink::SliceWindow;

pub(crate) struct EscapeTurn {
    pub(crate) written: usize,
    pub(crate) progress: RetainedCloneProgress,
}

pub(crate) struct PagedEscapeCursor {
    chunk: usize,
    cursor: EscapeCursor,
}

impl PagedEscapeCursor {
    pub(crate) fn new(mode: EscapeMode) -> Self { Self { chunk: 0, cursor: EscapeCursor::new(mode) } }
    pub(crate) fn is_done(&self, source: &RetainedXmlText) -> bool { self.chunk == source.chunks.len() }

    pub(crate) fn next_depth_demand(&self, source: &RetainedXmlText) -> Result<usize, ValueError> {
        if self.chunk > source.chunks.len() { return Err(ValueError::invariant("XML text source changed")); }
        if self.is_done(source) { return Ok(0); }
        source.chunks.next_get_depth_demand(self.chunk).map_err(ValueError::from)
    }

    pub(crate) fn next_work_demand(&self, source: &RetainedXmlText) -> Result<u64, ValueError> {
        Ok(self.next_quote(source)?.1)
    }

    pub(crate) fn next_quote(&self, source: &RetainedXmlText) -> Result<(usize, u64), ValueError> {
        let depth = self.next_depth_demand(source)?;
        if self.is_done(source) { return Ok((depth, 0)); }
        let work = source.chunks.get_source_work_demand(self.chunk).map_err(ValueError::from)?.checked_add(6).ok_or_else(|| ValueError::invariant("XML text Work overflow"))?;
        Ok((depth, work))
    }

    pub(crate) fn advance_vec(&mut self, source: &RetainedXmlText, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        let mut sink = VecPage::new(output, maximum_output_bytes).map_err(|_| ValueError::invariant("XML output page already exceeds its logical limit"))?;
        self.advance_sink(source, &mut sink, effect)
    }

    #[cfg(test)]
    pub(crate) fn advance(&mut self, source: &RetainedXmlText, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        self.advance_sink(source, &mut SliceWindow::new(output), effect)
    }

    fn advance_sink(&mut self, source: &RetainedXmlText, output: &mut impl ByteSink, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        if self.chunk > source.chunks.len() { return Err(ValueError::invariant("XML text source changed")); }
        if self.is_done(source) { return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })); }
        if output.remaining() == 0 || effect.grant().maximum_items == 0 { return Ok(None); }
        let depth = source.chunks.next_get_depth_demand(self.chunk).map_err(ValueError::from)?;
        let minimum = self.next_work_demand(source)?;
        let demand = RetirementDemand { copy_bytes: 1, depth, ..Default::default() };
        if !effect.funds(demand, minimum)? { return Ok(None); }
        let read = source.chunks.get_source_step(self.chunk, effect.remaining_work_units()?);
        let read_work = u64::try_from(read.work).map_err(|_| ValueError::invariant("XML text lookup Work overflow"))?;
        if !effect.performed(read_work)? { return Err(ValueError::invariant("XML text lookup exceeded Work")); }
        let chunk = read.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML text chunk disappeared"))?;
        let limit = output.remaining().min(effect.grant().maximum_copy_bytes);
        let mut written = 0;
        if chunk.is_empty() {
            if !effect.performed(1)? { return Err(ValueError::invariant("XML text advance exceeded Work")); }
        } else {
            while written < limit && !self.cursor.is_done(chunk) {
                if effect.remaining_work_units()? < 6 { break; }
                if !effect.performed(1)? { return Err(ValueError::invariant("XML escape quotation exceeded Work")); }
                let work = self.cursor.next_byte_work(chunk);
                if !effect.performed(work)? { return Err(ValueError::invariant("XML escape exceeded Work")); }
                let byte = self.cursor.next_byte(chunk).ok_or_else(|| ValueError::invariant("XML escape lost its admitted byte"))?;
                if !output.push(byte) { return Err(ValueError::invariant("XML output lost its admitted capacity")); }
                written += 1;
            }
        }
        if self.cursor.is_done(chunk) && effect.remaining_work_units()? >= 3 {
            if !effect.performed(3)? { return Err(ValueError::invariant("XML chunk completion exceeded Work")); }
            self.chunk += 1;
            self.cursor.reset();
        }
        Ok(Some(EscapeTurn { written, progress: RetainedCloneProgress { copied_items: usize::from(written > 0), copied_bytes: written, ..Default::default() } }))
    }
}

#[cfg(test)]
mod tests {
use super::PagedEscapeCursor;
use super::super::super::escape_cursor::EscapeMode;
use super::super::super::native_xml_codec::xml_escape_attr;
use crate::schema::snapshot::retained::RetainedXmlText;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn paged_escape_resumes_across_utf8_chunks_with_original_work() {
    let row = include_str!("../../🧵️escape/🧪️fixtures/🔣️.tsv").lines().nth(4).unwrap();
    let fields: Vec<_> = row.split('\t').collect();
    let decode = |hex: &str| String::from_utf8(hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()).unwrap();
    let input = decode(fields[1]);
    let expected = decode(fields[2]);
    assert_eq!(xml_escape_attr(&input), expected);
    let text = RetainedXmlText::try_from_str(&input).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d54), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut cursor = PagedEscapeCursor::new(EscapeMode::Attribute);
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
    let mut untouched = [0x5a; 7];
    caller.turn(stock, |cx| {
        if let Some((turn, work)) = cx.with_original_effect(denied, |_, effect| cursor.advance(&text, &mut untouched, effect))? {
            assert!(turn.unwrap().is_none());
            assert_eq!(work, 0);
        }
        Ok(())
    }).unwrap();
    assert_eq!(untouched, [0x5a; 7]);
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.is_done(&text) { break; }
        let mut bytes = [0; 7];
        let written = caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance(&text, &mut bytes, effect))?.expect("original effect");
            let turn = turn.unwrap().expect("funded advance");
            cx.consume_retained(turn.progress)?;
            Ok(turn.written)
        }).unwrap();
        actual.extend_from_slice(&bytes[..written]);
    }
    assert!(cursor.is_done(&text));
    assert_eq!(actual, expected.as_bytes());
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

#[cfg(test)]
mod work_tests {
use super::PagedEscapeCursor;
use super::super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlText;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn paged_escape_debits_each_actual_byte_and_cursor_transition() {
    let text = RetainedXmlText::try_from_str("&").unwrap();
    let quote = text.chunks.get_source_work_demand(0).unwrap();
    let lookup = text.chunks.get_source_step(0, quote).work;
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d57), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut cursor = PagedEscapeCursor::new(EscapeMode::Text);
    let minimum = cursor.next_work_demand(&text).unwrap();
    let mut denied = [0];
    caller.turn(stock, |cx| {
        let (turn, work) = cx.with_original_effect(stock, |_, effect| {
            let grant = effect.grant();
            let mut short = effect.nested_within(grant, minimum - 1);
            cursor.advance(&text, &mut denied, &mut short)
        })?.expect("original effect");
        assert!(turn.unwrap().is_none());
        assert_eq!(work, 0);
        Ok(())
    }).unwrap();
    let mut actual = Vec::new();
    for (index, expected) in [4u128, 4, 4, 4, 9].into_iter().enumerate() {
        let mut byte = [0];
        caller.turn(stock, |cx| {
            let (turn, work) = cx.with_original_effect(stock, |_, effect| cursor.advance(&text, &mut byte, effect))?.expect("original effect");
            let turn = turn.unwrap().expect("funded advance");
            assert_eq!(turn.written, 1);
            assert_eq!(work, lookup + expected, "byte {index}");
            cx.consume_retained(turn.progress)?;
            Ok(())
        }).unwrap();
        actual.push(byte[0]);
    }
    assert!(cursor.is_done(&text));
    assert_eq!(actual, b"&amp;");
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

#[cfg(test)]
mod vec_tests {
use super::PagedEscapeCursor;
use super::super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlText;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn admitted_page_receives_escape_bytes_without_reallocation() {
    let row = include_str!("../../🧵️escape/🧪️fixtures/🔣️.tsv").lines().next().unwrap();
    let fields: Vec<_> = row.split('\t').collect();
    let decode = |hex: &str| Vec::from_iter(hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()));
    let input = decode(fields[1]);
    let expected = decode(fields[2]);
    let text = RetainedXmlText::try_from_str(std::str::from_utf8(&input).unwrap()).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d56), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut cursor = PagedEscapeCursor::new(EscapeMode::Text);
    let mut full = Vec::with_capacity(1);
    full.resize(full.capacity(), 0x5a);
    let full_len = full.len();
    caller.turn(stock, |cx| {
        let (turn, work) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&text, &mut full, full_len, effect))?.expect("original effect");
        assert!(turn.unwrap().is_none());
        assert_eq!(work, 0);
        Ok(())
    }).unwrap();
    assert_eq!(full.len(), full_len);
    assert!(full.iter().all(|byte| *byte == 0x5a));
    let mut page = Vec::with_capacity(128);
    page.push(0x5a);
    let capacity = page.capacity();
    for _ in 0..10_000 {
        if cursor.is_done(&text) { break; }
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&text, &mut page, 128, effect))?.expect("original effect");
            let turn = turn.unwrap().expect("funded advance");
            cx.consume_retained(turn.progress)?;
            Ok(())
        }).unwrap();
        assert_eq!(page.capacity(), capacity);
    }
    assert!(cursor.is_done(&text));
    assert_eq!(&page[1..], expected.as_slice());
    let mut tail_cursor = PagedEscapeCursor::new(EscapeMode::Text);
    let mut tail = Vec::with_capacity(64);
    tail.push(0x5a);
    caller.turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(stock, |_, effect| tail_cursor.advance_vec(&text, &mut tail, 2, effect))?.expect("original effect");
        let turn = turn.unwrap().expect("funded one-byte tail");
        assert_eq!(turn.written, 1);
        assert_eq!(turn.progress.copied_bytes, 1);
        cx.consume_retained(turn.progress)?;
        Ok(())
    }).unwrap();
    assert_eq!(tail.len(), 2);
    assert!(!tail_cursor.is_done(&text));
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

//! 📥️ Incremental UTF-8 natural-file decoding for the TXT editor.

use crate::schema::snapshot::{LineEnding, TxtSnapshot};
use semio_framework_value::{ByteReadSource, ErasedSnapshotRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::{MediaError, NaturalFileDecodeCursor, NaturalFileDecodeOwner, NaturalFileDecodeProgress, NaturalFileDecodeStep, NaturalFilePagedSource, PluginLifecycleStep, StepContext, ToolExecutionContract, NATURAL_FILE_PORT};
use std::mem::size_of;
use store::os_store::snapshot_read::{artifact_retirement_box_close_step, artifact_retirement_box_demands, settle_close_poll};

pub const MAXIMUM_BYTES: u32 = 16 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Validate, Discover, Lines, Done, Closing }

struct Decoder {
    phase: Phase,
    contract: ToolExecutionContract,
    bytes: Option<Vec<u8>>,
    paged: Option<NaturalFilePagedSource>,
    length: usize,
    position: usize,
    previous: u8,
    line_start: usize,
    line_end: usize,
    next_line: usize,
    written: usize,
    utf8: [u8; 4],
    utf8_len: usize,
    utf8_expected: usize,
    crlf: bool,
    lf_count: usize,
    crlf_count: usize,
    last_crlf: bool,
    trailing: bool,
    line: Option<Vec<u8>>,
    snapshot: Option<TxtSnapshot>,
    progress: NaturalFileDecodeProgress,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
}

fn failure(message: &str) -> MediaError { MediaError::Payload(NATURAL_FILE_PORT.into(), message.into()) }

impl Decoder {
    fn new(contract: ToolExecutionContract, bytes: Option<Vec<u8>>, paged: Option<NaturalFilePagedSource>, length: usize) -> Self {
        Self { phase: Phase::Validate, contract, bytes, paged, length, position: 0, previous: 0, line_start: 0, line_end: 0, next_line: 0, written: 0, utf8: [0; 4], utf8_len: 0, utf8_expected: 0, crlf: false, lf_count: 0, crlf_count: 0, last_crlf: false, trailing: false, line: Some(Vec::new()), snapshot: Some(TxtSnapshot::default()), progress: Default::default(), retirement: None }
    }

    fn byte(&self, index: usize) -> Result<u8, MediaError> {
        if let Some(bytes) = self.bytes.as_ref() { return bytes.get(index).copied().ok_or_else(|| failure("TXT source ended early")); }
        let source = self.paged.as_ref().and_then(|owner| owner.original()).ok_or_else(|| failure("TXT source is absent"))?;
        let mut byte = [0];
        if source.read_bytes(index, &mut byte) != 1 { return Err(failure("TXT source ended early")); }
        Ok(byte[0])
    }

    fn validate(&mut self, byte: u8) -> Result<(), MediaError> {
        if self.utf8_len == 0 {
            self.utf8_expected = match byte { 0x00..=0x7f => 1, 0xc2..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf4 => 4, _ => return Err(failure("invalid UTF-8")) };
        }
        self.utf8[self.utf8_len] = byte;
        self.utf8_len += 1;
        if self.utf8_len == self.utf8_expected {
            std::str::from_utf8(&self.utf8[..self.utf8_len]).map_err(|_| failure("invalid UTF-8"))?;
            self.utf8_len = 0;
        } else if self.utf8_len > 1 && !(0x80..=0xbf).contains(&byte) {
            return Err(failure("invalid UTF-8"));
        }
        self.last_crlf = self.previous == b'\r' && byte == b'\n';
        if byte == b'\n' { self.lf_count += 1; }
        if self.last_crlf { self.crlf = true; self.crlf_count += 1; }
        self.previous = byte;
        Ok(())
    }

    fn push_line(&mut self) -> Result<(), MediaError> {
        let lines = &mut self.snapshot.as_mut().ok_or_else(|| failure("TXT snapshot is absent"))?.lines;
        if lines.len() >= self.contract.max_decoded_items { return Err(failure("TXT line count exceeds its declared limit")); }
        lines.try_reserve(1).map_err(|_| failure("unable to allocate TXT lines"))?;
        let bytes = self.line.take().ok_or_else(|| failure("TXT line is absent"))?;
        lines.push(unsafe { String::from_utf8_unchecked(bytes) });
        self.line = Some(Vec::new());
        Ok(())
    }

    fn step(&mut self, allowance: usize) -> Result<(usize, Option<TxtSnapshot>), MediaError> {
        let mut spent = 0;
        while spent < allowance {
            match self.phase {
                Phase::Validate => {
                    if self.position == self.length {
                        if self.utf8_len != 0 { return Err(failure("invalid UTF-8")); }
                        let terminated = if self.crlf { self.last_crlf } else { self.previous == b'\n' };
                        let count = (if self.crlf { self.crlf_count } else { self.lf_count }) + usize::from(self.length > 0 && !terminated);
                        if count > self.contract.max_decoded_items { return Err(failure("TXT line count exceeds its declared limit")); }
                        let snapshot = self.snapshot.as_mut().ok_or_else(|| failure("TXT snapshot is absent"))?;
                        snapshot.lines.try_reserve_exact(count).map_err(|_| failure("unable to allocate TXT lines"))?;
                        snapshot.line_ending = if self.crlf { LineEnding::CrLf } else { LineEnding::Lf };
                        self.phase = Phase::Discover;
                        self.position = 0;
                        self.previous = 0;
                        spent += 1;
                    } else {
                        let byte = self.byte(self.position)?;
                        self.position += 1;
                        self.validate(byte)?;
                        spent += 1;
                    }
                }
                Phase::Discover => {
                    if self.position == self.length {
                        if self.line_start == self.length {
                            let snapshot = self.snapshot.as_mut().ok_or_else(|| failure("TXT snapshot is absent"))?;
                            snapshot.trailing_newline = self.trailing;
                            self.phase = Phase::Done;
                            return Ok((spent.max(1), self.snapshot.take()));
                        }
                        self.line_end = self.length;
                        self.next_line = self.length;
                        self.trailing = false;
                    } else {
                        let byte = self.byte(self.position)?;
                        self.position += 1;
                        spent += 1;
                        if byte != b'\n' || (self.crlf && self.previous != b'\r') {
                            self.previous = byte;
                            continue;
                        }
                        self.line_end = self.position - if self.crlf { 2 } else { 1 };
                        self.next_line = self.position;
                        self.trailing = true;
                    }
                    let line = self.line.as_mut().ok_or_else(|| failure("TXT line is absent"))?;
                    line.try_reserve_exact(self.line_end - self.line_start).map_err(|_| failure("unable to allocate TXT line"))?;
                    self.position = self.line_start;
                    self.phase = Phase::Lines;
                }
                Phase::Lines => {
                    if self.position < self.line_end {
                        let byte = self.byte(self.position)?;
                        self.line.as_mut().ok_or_else(|| failure("TXT line is absent"))?.push(byte);
                        self.position += 1;
                        self.written += 1;
                        spent += 1;
                    } else {
                        self.push_line()?;
                        self.position = self.next_line;
                        self.line_start = self.position;
                        self.previous = 0;
                        self.phase = Phase::Discover;
                        spent += 1;
                    }
                }
                Phase::Done | Phase::Closing => return Err(failure("TXT decoder is no longer advanceable")),
            }
        }
        Ok((spent, None))
    }

}

impl NaturalFileDecodeCursor<TxtSnapshot> for Decoder {
    fn advance(&mut self, context: &mut StepContext<'_>) -> Result<NaturalFileDecodeStep<TxtSnapshot>, MediaError> {
        if self.phase == Phase::Done || self.phase == Phase::Closing { return Err(failure("TXT decoder is no longer advanceable")); }
        if context.is_cancelled() || context.should_yield() { return Ok(NaturalFileDecodeStep::Yield); }
        let allowance = self.contract.max_work_units_per_step.min(context.fuel_remaining()) as usize;
        if allowance == 0 { return Ok(NaturalFileDecodeStep::Yield); }
        let (spent, finished) = self.step(allowance)?;
        context.consume_fuel(spent as u64);
        self.progress.completed_work_units += spent as u64;
        self.progress.consumed_input_bytes = if self.phase == Phase::Validate { self.position } else { self.length };
        self.progress.decoded_items = self.snapshot.as_ref().map_or_else(|| finished.as_ref().map_or(0, |snapshot| snapshot.lines.len()), |snapshot| snapshot.lines.len());
        self.progress.owned_output_bytes = self.written;
        Ok(match finished { Some(snapshot) => NaturalFileDecodeStep::Complete { snapshot, progress: self.progress }, None => NaturalFileDecodeStep::Progress(self.progress) })
    }

    fn begin_close(&mut self) { self.phase = Phase::Closing; }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        if self.retirement.is_some() {
            let step = settle_close_poll(artifact_retirement_box_close_step(&mut self.retirement, effect.grant().maximum_copy_bytes, effect))?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if self.line.is_some() { return admit_retirement(&mut self.line, &mut self.retirement, effect); }
        if self.snapshot.is_some() { return admit_retirement(&mut self.snapshot, &mut self.retirement, effect); }
        if self.bytes.is_some() { return admit_retirement(&mut self.bytes, &mut self.retirement, effect); }
        let Some(source) = self.paged.as_mut() else { return Ok(PluginLifecycleStep::Complete(Default::default())); };
        let step = settle_close_poll(source.step(effect.grant().maximum_copy_bytes, effect))?;
        if source.terminal_is_empty() { self.paged = None; return Ok(PluginLifecycleStep::Complete(step.progress())); }
        Ok(PluginLifecycleStep::Progress(step.progress()))
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(retirement) = self.retirement.as_ref() { return artifact_retirement_box_demands(retirement, body); }
        if self.line.is_some() { return Ok(retirement_birth::<Vec<u8>>()); }
        if self.snapshot.is_some() { return Ok(retirement_birth::<TxtSnapshot>()); }
        if self.bytes.is_some() { return Ok(retirement_birth::<Vec<u8>>()); }
        if let Some(source) = self.paged.as_ref() { return source.next_demand(body); }
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }

    fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closing && self.retirement.is_none() && self.line.is_none() && self.snapshot.is_none() && self.bytes.is_none() && self.paged.is_none() }
}

fn retirement_birth<T: semio_framework_value::RetireOwned>() -> RetirementDemand {
    RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() }
}

fn admit_retirement<T: semio_framework_value::RetireOwned + Send + 'static>(value: &mut Option<T>, owner: &mut Option<Box<dyn ErasedSnapshotRetirement>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
    let progress = match semio_framework_value::retirement::admit_owned_retirement(value, effect).result? { Some((retirement, progress)) => { *owner = Some(retirement); progress }, None => RetainedCloneProgress::default() };
    Ok(PluginLifecycleStep::Progress(progress))
}

pub fn build(bytes: Vec<u8>, contract: ToolExecutionContract) -> Result<NaturalFileDecodeOwner<TxtSnapshot>, MediaError> {
    if bytes.len() > MAXIMUM_BYTES as usize || bytes.len() > contract.max_output_bytes { return Err(failure("TXT source exceeds its declared ceiling")); }
    let length = bytes.len();
    Ok(NaturalFileDecodeOwner::Controlled(Box::new(Decoder::new(contract, Some(bytes), None, length))))
}

pub fn admit(bytes: &mut Option<Vec<u8>>, paged: &mut Option<NaturalFilePagedSource>, contract: ToolExecutionContract, owner: &mut Option<NaturalFileDecodeOwner<TxtSnapshot>>, context: &mut StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    if owner.is_some() {
        if bytes.is_some() || paged.is_some() { return Err(ValueError::invariant("TXT source and decoder are both occupied").into()); }
        return Ok(true);
    }
    if bytes.is_some() && paged.is_some() { return Err(ValueError::invariant("multiple TXT sources are occupied").into()); }
    let length = bytes.as_ref().map(Vec::len).or_else(|| paged.as_ref().filter(|source| source.original_is_untouched()).and_then(|source| source.original()).map(|source| source.byte_len())).ok_or_else(|| ValueError::invariant("missing original TXT source"))?;
    if length > MAXIMUM_BYTES as usize || length > contract.max_output_bytes { return Err(ValueError::invariant("TXT source exceeds its declared ceiling").into()); }
    let capacity = size_of::<Decoder>();
    let copied = capacity + size_of::<NaturalFileDecodeOwner<TxtSnapshot>>();
    let grant = context.retained_grant();
    if context.should_yield() || context.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || copied > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes { return Ok(false); }
    *owner = Some(NaturalFileDecodeOwner::Controlled(Box::new(Decoder::new(contract, bytes.take(), paged.take(), length))));
    context.consume_fuel(1);
    context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: capacity, ..Default::default() })?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(bytes: &[u8], limit: usize) -> Result<TxtSnapshot, MediaError> {
        let contract = ToolExecutionContract::bounded_first_step(MAXIMUM_BYTES as usize, 4096, 1, MAXIMUM_BYTES as usize, 7500);
        let mut decoder = Decoder::new(contract, Some(bytes.to_vec()), None, bytes.len());
        loop { if let Some(snapshot) = decoder.step(limit)?.1 { return Ok(snapshot); } }
    }

    #[test]
    fn preserves_text_across_every_small_step_boundary() {
        for input in ["", "hello", "\n", "a\n\nb\n", "a\r\nb\r\n", "é🙂\r\nline\ninside"] {
            let expected = semio_s_artifact_stdio_txt_test_oracle::standards::v_utf_8::subsets::any::independent_split(input);
            for limit in 1..=7 {
                let result = decode(input.as_bytes(), limit).unwrap();
                assert_eq!((result.lines, result.trailing_newline, result.line_ending == LineEnding::CrLf), expected);
            }
        }
    }

    #[test]
    fn language_neutral_vectors_hold_across_boundaries() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️fixtures/🔣️.json")).unwrap();
        for vector in vectors.as_array().unwrap() {
            let input = vector["input"].as_str().unwrap();
            let expected: Vec<_> = vector["lines"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect();
            for limit in 1..=7 {
                let result = decode(input.as_bytes(), limit).unwrap();
                assert_eq!(result.lines, expected);
                assert_eq!(result.trailing_newline, vector["trailing"].as_bool().unwrap());
                assert_eq!(result.line_ending == LineEnding::CrLf, vector["crlf"].as_bool().unwrap());
            }
        }
    }

    #[test]
    fn rejects_invalid_and_truncated_utf8_across_steps() {
        for bytes in [&[0xff][..], &[0xe2, 0x82][..], &[0xe0, 0x80, 0x80][..], &[0xf4, 0x90, 0x80, 0x80][..]] {
            for limit in 1..=4 { assert!(decode(bytes, limit).is_err()); }
        }
    }

    #[test]
    fn paged_owner_yields_and_retires() {
        use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetirementPollExit};
        use semio_plugin::artifact_app_laws::OriginalWorkFixture;
        let input = format!("{}\r\n", "é🙂".repeat(4000));
        let contract = ToolExecutionContract::resumable(0, 31, 4096, MAXIMUM_BYTES as usize, 7500, 1, 1);
        let stock = OriginalWorkFixture::stock();
        let mut scope = OriginalWorkFixture::hosted(1 << 44);
        let mut source = Some(NaturalFilePagedSource::retain(semio_framework_value::paged::PagedBytes::try_from_slice(input.as_bytes()).unwrap()));
        let mut owner = None;
        let denied = RetainedCloneGrant { maximum_items: 0, ..stock };
        assert!(!scope.turn(denied, |cx| admit(&mut None, &mut source, contract, &mut owner, cx)).unwrap());
        assert!(scope.turn(stock, |cx| admit(&mut None, &mut source, contract, &mut owner, cx)).unwrap());
        let Some(NaturalFileDecodeOwner::Controlled(mut decoder)) = owner else { panic!("expected controlled TXT decoder") };
        let mut turns = 0;
        let snapshot = loop {
            turns += 1;
            assert!(turns < 100000);
            match scope.turn(stock, |cx| Ok(decoder.advance(cx))).unwrap().unwrap() {
                NaturalFileDecodeStep::Complete { snapshot, .. } => break snapshot,
                _ => {}
            }
        };
        assert!(turns > 1);
        assert_eq!(snapshot.to_body(), input);
        decoder.begin_close();
        for _ in 0..200000 {
            if decoder.terminal_is_empty() { break; }
            scope.turn(stock, |cx| {
                let demand = decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
                semio_plugin::__job::close_original_effect_step(cx, demand, |effect| {
                    let result = decoder.close_chained(effect).map(|step| RetainedCloneStep::Progress(step.progress().unwrap_or_default())).map_err(Into::into);
                    RetirementPollExit::settle(effect, result)
                })?;
                Ok(())
            }).unwrap();
        }
        assert!(decoder.terminal_is_empty());
        drop(decoder);
        scope.finish();
    }

    #[test]
    fn long_line_is_assembled_without_growing_its_allocation() {
        let input = "é🙂".repeat(50000);
        let contract = ToolExecutionContract::bounded_first_step(MAXIMUM_BYTES as usize, 4096, 1, MAXIMUM_BYTES as usize, 7500);
        let mut decoder = Decoder::new(contract, Some(input.as_bytes().to_vec()), None, input.len());
        let mut capacity = 0;
        let snapshot = loop {
            let (_, result) = decoder.step(37).unwrap();
            if decoder.phase == Phase::Lines {
                let current = decoder.line.as_ref().unwrap().capacity();
                if capacity == 0 { capacity = current; }
                assert_eq!(current, capacity);
            }
            if let Some(snapshot) = result { break snapshot; }
        };
        assert_eq!(snapshot.lines, vec![input]);
    }

    #[test]
    fn large_body_matches_standard_lines() {
        let input = format!("{}\n", "αβ🙂".repeat(32)).repeat(4000);
        let snapshot = decode(input.as_bytes(), 31).unwrap();
        let expected = semio_s_artifact_stdio_txt_test_oracle::standards::v_utf_8::subsets::any::bstr_split(input.as_bytes()).unwrap();
        assert_eq!((&snapshot.lines, snapshot.trailing_newline, snapshot.line_ending == LineEnding::CrLf), (&expected.0, expected.1, expected.2));
        assert_eq!(snapshot.to_body(), input);
    }
}

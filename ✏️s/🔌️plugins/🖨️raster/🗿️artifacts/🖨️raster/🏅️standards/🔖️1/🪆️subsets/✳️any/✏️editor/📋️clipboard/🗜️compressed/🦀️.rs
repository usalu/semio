//! 🗜️ Experimental paged Deflate and bounded PNG framing for Raster clipboard output.
use super::pages::ClipboardPages;
use semio_framework_deflate::RetainedDeflateEncoder;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneClose, retained_clone_grant_admits}};
use std::mem::{ManuallyDrop, size_of};

const FRAME_BYTES: usize = 63;
const ADLER_MOD: u32 = 65_521;
const END: [u8; 12] = [0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130];

/// 🎞️ Compresses a caller-owned filter-0 stream without a pixel-sized intermediate.
pub struct CompressedClipboardPng {
    deflate: RetainedDeflateEncoder,
    pages: ClipboardPages,
    output: ManuallyDrop<Option<Vec<u8>>>,
    retirement: RetainedCloneClose,
    width: u32,
    height: u32,
    maximum_final: usize,
    encoded: Option<u8>,
    input_done: bool,
    expected: usize,
    consumed: usize,
    position: usize,
    adler_a: u32,
    adler_b: u32,
    crc: u32,
    phase: u8,
    closing: bool,
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }
fn too_large() -> ValueError { ValueError::literal(ValueRefusalKind::OwnershipLimit, "compressed clipboard PNG exceeds its output limit") }
fn crc(mut value: u32, byte: u8) -> u32 {
    value ^= u32::from(byte);
    for _ in 0..8 { value = (value >> 1) ^ if value & 1 != 0 { 0xedb88320 } else { 0 }; }
    value
}

impl CompressedClipboardPng {
    /// 📏️ The caller supplies both the wire cap and its actual mounted backing-release ceiling.
    pub fn new(width: u32, height: u32, wire_maximum: usize, final_release_ceiling: usize) -> Result<Self, ValueError> {
        semio_framework_pixels::editing::validate_extent(width, height).map_err(|_| invalid("clipboard image extent is invalid"))?;
        let expected = (width as usize).checked_mul(4).and_then(|row| row.checked_add(1))
            .and_then(|row| row.checked_mul(height as usize)).ok_or_else(too_large)?;
        let maximum_final = wire_maximum.min(final_release_ceiling);
        if maximum_final < FRAME_BYTES { return Err(too_large()); }
        Ok(Self {
            deflate: RetainedDeflateEncoder::default(),
            pages: ClipboardPages::new(maximum_final - FRAME_BYTES),
            output: ManuallyDrop::new(None),
            retirement: RetainedCloneClose::default(),
            width, height, maximum_final, encoded: None, input_done: false, expected, consumed: 0, position: 0,
            adler_a: 1, adler_b: 0, crc: 0xffff_ffff, phase: 0, closing: false,
        })
    }

    pub fn output_ready(&self) -> bool { !self.closing && self.phase == 4 }

    pub fn demands(&self) -> Result<RetirementDemand, ValueError> {
        if self.closing { return Err(ValueError::invariant("compressed clipboard PNG is closing")); }
        match self.phase {
            0 if self.encoded.is_some() => self.pages.append_demands(),
            0 => Ok(RetirementDemand {
                capacity_bytes: self.deflate.next_capacity_byte_demand()?,
                copy_bytes: self.deflate.next_copy_byte_demand()?.saturating_add(2 * size_of::<u32>() + size_of::<usize>() + 1),
                depth: self.deflate.next_depth_demand()?,
                ..Default::default()
            }),
            1 => {
                let bytes = self.pages.len()?.checked_add(FRAME_BYTES).ok_or_else(too_large)?;
                if bytes > self.maximum_final { return Err(too_large()); }
                Ok(RetirementDemand { capacity_bytes: bytes, copy_bytes: size_of::<Vec<u8>>(), depth: 1, ..Default::default() })
            }
            2 => Ok(RetirementDemand { copy_bytes: 43, depth: 1, ..Default::default() }),
            3 if self.position < self.pages.len()? => {
                let mut demand = self.pages.read_demands(self.position)?;
                demand.copy_bytes = demand.copy_bytes.saturating_add(1);
                Ok(demand)
            },
            3 => Ok(RetirementDemand { copy_bytes: 20, depth: 1, ..Default::default() }),
            _ => Ok(RetirementDemand::default()),
        }
    }

    /// 🫳️ Consumes at most one supplied input byte and stages at most one compressed byte per turn.
    pub fn advance(&mut self, input: &mut Option<u8>, input_complete: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.demands()?;
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        match self.phase {
            0 => {
                if let Some(byte) = self.encoded {
                    let (accepted, progress) = self.pages.append(byte, effect)?;
                    if accepted { self.encoded = None; }
                    if self.encoded.is_none() && self.deflate.is_complete() { self.phase = 1; }
                    return Ok(RetainedCloneStep::Progress(progress));
                }
                if input.is_some() && self.consumed >= self.expected { return Err(invalid("clipboard scanline has excess bytes")); }
                if input_complete && input.is_none() && self.consumed != self.expected { return Err(invalid("clipboard scanline is incomplete")); }
                let work = self.deflate.next_work_demand()?.saturating_add(1);
                if effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let before = *input;
                let mut byte = [0u8; 1];
                let mut turn = self.deflate.advance(input, input_complete, &mut byte, effect)?;
                if let Some(value) = before.filter(|_| input.is_none()) {
                    self.consumed += 1;
                    self.adler_a = (self.adler_a + u32::from(value)) % ADLER_MOD;
                    self.adler_b = (self.adler_b + self.adler_a) % ADLER_MOD;
                    turn.progress.copied_bytes += 2 * size_of::<u32>() + size_of::<usize>();
                }
                if turn.written_bytes != 0 { self.encoded = Some(byte[0]); turn.progress.copied_bytes += 1; }
                self.input_done |= turn.complete;
                if self.input_done && self.encoded.is_none() { self.phase = 1; }
                Ok(RetainedCloneStep::Progress(turn.progress))
            }
            1 => {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let bytes = self.pages.len()?.checked_add(FRAME_BYTES).ok_or_else(too_large)?;
                if effect.actual().is_some() { return Err(ValueError::invariant("clipboard PNG allocation marker is occupied")); }
                *effect.actual() = Some(0);
                let output = semio_framework_value_control_contract::allocation::backing::allocate_exact_vector::<u8>(bytes)?;
                *effect.actual() = Some(bytes);
                let capacity = output.capacity();
                *self.output = Some(output);
                self.phase = 2;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Vec<u8>>(), retained_capacity_bytes: capacity, ..Default::default() };
                if !progress.fits(grant) || capacity > self.maximum_final {
                    return Err(too_large().with_retained_progress(progress));
                }
                Ok(RetainedCloneStep::Progress(progress))
            }
            2 => {
                if effect.remaining_work_units()? < 43 || !effect.performed(43)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let output = self.output.as_mut().ok_or_else(|| ValueError::invariant("clipboard PNG backing is absent"))?;
                output.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82]);
                output.extend_from_slice(&self.width.to_be_bytes());
                output.extend_from_slice(&self.height.to_be_bytes());
                output.extend_from_slice(&[8, 6, 0, 0, 0]);
                let mut ihdr = 0xffff_ffff;
                for byte in &output[12..29] { ihdr = crc(ihdr, *byte); }
                output.extend_from_slice(&(!ihdr).to_be_bytes());
                let length = u32::try_from(self.pages.len()?.checked_add(6).ok_or_else(too_large)?).map_err(|_| too_large())?;
                output.extend_from_slice(&length.to_be_bytes());
                output.extend_from_slice(&[73, 68, 65, 84, 0x78, 0x01]);
                for byte in &output[37..43] { self.crc = crc(self.crc, *byte); }
                self.phase = 3;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: 43, ..Default::default() }))
            }
            3 if self.position < self.pages.len()? => {
                let Some(byte) = self.pages.read(self.position, effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
                let output = self.output.as_mut().ok_or_else(|| ValueError::invariant("clipboard PNG backing is absent"))?;
                output.push(byte);
                self.crc = crc(self.crc, byte);
                self.position += 1;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: 2, ..Default::default() }))
            }
            3 => {
                if effect.remaining_work_units()? < 20 || !effect.performed(20)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let output = self.output.as_mut().ok_or_else(|| ValueError::invariant("clipboard PNG backing is absent"))?;
                let adler = (self.adler_b << 16 | self.adler_a).to_be_bytes();
                for byte in adler { self.crc = crc(self.crc, byte); output.push(byte); }
                output.extend_from_slice(&(!self.crc).to_be_bytes());
                output.extend_from_slice(&END);
                self.phase = 4;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: 20, ..Default::default() }))
            }
            _ => Ok(RetainedCloneStep::Complete(Default::default())),
        }
    }

    pub fn take_output(&mut self, grant: RetainedCloneGrant) -> Option<(Vec<u8>, RetainedCloneProgress)> {
        let bytes = size_of::<Option<Vec<u8>>>();
        if !self.output_ready() || !retained_clone_grant_admits(grant, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return None; }
        Some((self.output.take()?, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    pub fn cancel(&mut self) { self.closing = true; self.deflate.begin_close(); self.pages.cancel(); }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.deflate.terminal_is_empty() { return self.deflate.retirement_demands(); }
        if !self.pages.terminal_is_empty() { return self.pages.close_demands(body); }
        self.retirement.next_owner_demands::<Vec<u8>>(self.output.is_some(), &None, body)
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing { return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Err(ValueError::invariant("compressed clipboard PNG close requires cancellation").into()) }); }
        if !self.deflate.terminal_is_empty() {
            let start = effect.performed_work();
            let result = (|| {
                if effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.deflate.close_step(effect).map(|step| RetainedCloneStep::Progress(step.progress()))
            })();
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() - start });
        }
        if !self.pages.terminal_is_empty() {
            return match self.pages.close_step(body, effect) {
                RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())), work: turn.work }),
                other => other,
            };
        }
        if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
        let turn = self.retirement.begin_granted(&mut self.output, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into), work: turn.work })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.deflate.terminal_is_empty() && self.pages.terminal_is_empty() && self.output.is_none() && self.retirement.is_empty()
    }
}

impl Drop for CompressedClipboardPng {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "compressed clipboard PNG requires funded retirement");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.output); } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pixels::{BlockingTurns, EffectTurns};

    fn grant() -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 8192, maximum_capacity_bytes: 524_288, maximum_release_bytes: 524_288, maximum_depth: 128 }
    }

    fn close(work: &mut CompressedClipboardPng, turns: &mut BlockingTurns) {
        work.cancel();
        for _ in 0..200_000 {
            if work.terminal_is_empty() { return; }
            let poll = turns.turn(grant(), |effect| work.close_step(4096, effect)).unwrap();
            if let RetainedWorkPoll::Complete(turn) = poll { turn.result.unwrap(); }
        }
        panic!("compressed clipboard close did not finish");
    }

    #[test]
    fn png_framing_keeps_original_owners_until_funded_close() {
        let raw = [0, 10, 20, 30, 255, 40, 50, 60, 128, 0, 70, 80, 90, 255, 0, 0, 0, 0];
        let mut work = CompressedClipboardPng::new(2, 2, 4096, 4096).unwrap();
        let mut turns = BlockingTurns::new(1 << 20);
        let mut pending = None;
        let mut cursor = 0;
        for _ in 0..1_000_000 {
            if pending.is_none() && cursor < raw.len() { pending = Some(raw[cursor]); cursor += 1; }
            let done = cursor == raw.len() && pending.is_none();
            let step = turns.turn(grant(), |effect| work.advance(&mut pending, done, effect)).unwrap().unwrap();
            assert!(step.progress().fits(grant()));
            if work.output_ready() { break; }
        }
        assert!(work.output_ready());
        let (png, receipt) = work.take_output(grant()).unwrap();
        assert!(receipt.fits(grant()));
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 2);
        assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 2);
        if let Some(path) = std::env::var_os("SEMIO_CLIPBOARD_TEST_OUTPUT") {
            std::fs::write(path, &png).unwrap();
        }
        close(&mut work, &mut turns);
    }

    #[test]
    fn tiny_output_limit_refuses_without_abandoning_pages() {
        let mut work = CompressedClipboardPng::new(2, 2, 64, 64).unwrap();
        let mut turns = BlockingTurns::new(1 << 20);
        let raw = [0, 1, 2, 3, 255, 4, 5, 6, 128, 0, 7, 8, 9, 255, 10, 11, 12, 0];
        let mut pending = None;
        let mut cursor = 0;
        let mut refused = false;
        for _ in 0..1_000_000 {
            if pending.is_none() && cursor < raw.len() { pending = Some(raw[cursor]); cursor += 1; }
            let done = cursor == raw.len() && pending.is_none();
            if turns.turn(grant(), |effect| work.advance(&mut pending, done, effect)).unwrap().is_err() { refused = true; break; }
            if work.output_ready() { break; }
        }
        assert!(refused);
        close(&mut work, &mut turns);
    }
}

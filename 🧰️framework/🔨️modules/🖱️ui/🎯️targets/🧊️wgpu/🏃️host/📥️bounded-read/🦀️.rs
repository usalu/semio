//! 📥️ Bounded clipboard text transfer from one original platform recipient.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_job_payload::{JobPayloadStream, RetainedPayloadBuilder};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};

const CHUNK: usize = 1024;
pub const CLIPBOARD_READ_MAX_BYTES: usize = 1_048_576;

/// 📋️ One platform read result; `Absent` is distinct from an empty text stream.
pub enum ClipboardReadProgress { Pending, Absent, Data(usize), End }

/// 🔌️ A native recipient pays for each written byte, never retains the slice, and closes its platform owner idempotently under the caller's original authority.
pub trait BoundedClipboardReadPort {
    fn read(&mut self, destination: &mut [u8], cx: &mut StepContext<'_>) -> Result<ClipboardReadProgress, OriginalTurnFailure>;
    fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Source, Tag, Chunk, Read, Seal, Complete, Absent }

pub(super) struct ClipboardReadState {
    pub output: RetainedPayloadBuilder,
    binding: Option<OriginalSourceBinding>,
    port: usize,
    scratch_identity: usize,
    scratch: [u8; CHUNK],
    length: usize,
    cursor: usize,
    total: usize,
    phase: Phase,
    port_closed: bool,
}

impl ClipboardReadState {
    pub fn new() -> Self { Self { output: RetainedPayloadBuilder::new(JobPayloadStream::CommitOutput), binding: None, port: 0, scratch_identity: 0, scratch: [0; CHUNK], length: 0, cursor: 0, total: 0, phase: Phase::Source, port_closed: false } }
    pub fn empty_carrier_copy_bytes() -> usize { CHUNK + std::mem::size_of::<Option<OriginalSourceBinding>>() + 5 * std::mem::size_of::<usize>() + std::mem::size_of::<Phase>() + std::mem::size_of::<bool>() + RetainedPayloadBuilder::empty_carrier_copy_bytes() }
    pub unsafe fn initialize_empty_at(target: *mut Self) {
        unsafe {
            RetainedPayloadBuilder::initialize_empty_at(std::ptr::addr_of_mut!((*target).output), JobPayloadStream::CommitOutput);
            std::ptr::addr_of_mut!((*target).binding).write(None);
            std::ptr::addr_of_mut!((*target).port).write(0);
            std::ptr::addr_of_mut!((*target).scratch_identity).write(0);
            std::ptr::addr_of_mut!((*target).scratch).write([0; CHUNK]);
            std::ptr::addr_of_mut!((*target).length).write(0);
            std::ptr::addr_of_mut!((*target).cursor).write(0);
            std::ptr::addr_of_mut!((*target).total).write(0);
            std::ptr::addr_of_mut!((*target).phase).write(Phase::Source);
            std::ptr::addr_of_mut!((*target).port_closed).write(false);
        }
    }
    pub fn complete(&self) -> bool { matches!(self.phase, Phase::Complete | Phase::Absent) }
    pub fn empty(&self) -> bool { self.output.terminal_is_empty() }
    pub fn port_closed(&self) -> bool { self.binding.is_none() || self.port_closed }

    pub fn close_port<P: BoundedClipboardReadPort>(&mut self, port: &mut P, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.port_closed() { return Ok(true); }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.expect("bound read").matches(cx) || self.port != port as *mut P as usize || self.scratch_identity != self.scratch.as_ptr() as usize { return Err(ValueError::invariant("clipboard close requires its original platform recipient").into()); }
        if !port.close(cx)? { return Ok(false); }
        if cx.retirement_should_yield() || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_depth == 0 { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        cx.consume_fuel(1);
        self.port_closed = true;
        Ok(true)
    }

    pub fn advance<P: BoundedClipboardReadPort>(&mut self, port: &mut P, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let address = port as *mut P as usize;
        if self.binding.is_some_and(|binding| !binding.matches(cx) || self.port != address || self.scratch_identity != self.scratch.as_ptr() as usize) {
            return Err(ValueError::invariant("clipboard read requires the same original source and platform recipient").into());
        }
        if self.port_closed { return Err(ValueError::invariant("closed clipboard recipient cannot be read").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(false); }
        if self.binding.is_none() {
            let bytes = std::mem::size_of::<Option<OriginalSourceBinding>>() + 2 * std::mem::size_of::<usize>();
            if grant.maximum_copy_bytes < bytes { return Ok(false); }
            self.binding = Some(OriginalSourceBinding::borrow(cx));
            self.port = address;
            self.scratch_identity = self.scratch.as_ptr() as usize;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(false);
        }
        match self.phase {
            Phase::Source | Phase::Read => {
                let metadata = 3 * std::mem::size_of::<usize>() + std::mem::size_of::<Phase>();
                if grant.maximum_items < 2 || grant.maximum_copy_bytes <= metadata { return Ok(false); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() })?;
                cx.consume_fuel(1);
                if cx.should_yield() { return Ok(false); }
                let maximum = CHUNK.min(cx.retained_grant().maximum_copy_bytes).min(CLIPBOARD_READ_MAX_BYTES.saturating_sub(self.total).saturating_add(1));
                if maximum == 0 { return Ok(false); }
                let before = cx.retained_progress();
                match port.read(&mut self.scratch[..maximum], cx)? {
                    ClipboardReadProgress::Pending => return Ok(false),
                    ClipboardReadProgress::Absent if self.phase == Phase::Source => self.phase = Phase::Absent,
                    ClipboardReadProgress::Absent => return Err(ValueError::invariant("clipboard source disappeared during a read").into()),
                    ClipboardReadProgress::End if self.phase == Phase::Source => self.phase = Phase::Tag,
                    ClipboardReadProgress::End => self.phase = Phase::Seal,
                    ClipboardReadProgress::Data(length) => {
                        if length == 0 || length > maximum || self.total.checked_add(length).is_none_or(|total| total > CLIPBOARD_READ_MAX_BYTES) {
                            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard source exceeded its bounded recipient").into());
                        }
                        if cx.retained_progress().copied_bytes.saturating_sub(before.copied_bytes) < length {
                            return Err(ValueError::invariant("clipboard recipient did not pay for its original bytes").into());
                        }
                        self.total += length;
                        self.length = length;
                        self.cursor = 0;
                        self.phase = if self.phase == Phase::Source { Phase::Tag } else { Phase::Chunk };
                    }
                }
            }
            Phase::Tag => {
                if !self.output.is_initialized() { let turn = self.output.advance_initialization(cx); receive_original_retained_work(cx, turn)?; return Ok(false); }
                let mut at = self.cursor;
                let turn = self.output.append_original(cx, &[1], &mut at);
                receive_original_retained_work(cx, turn)?;
                self.cursor = at;
                if at == 1 { self.cursor = 0; self.phase = if self.length == 0 { Phase::Seal } else { Phase::Chunk }; }
            }
            Phase::Chunk => {
                let turn = self.output.append_original(cx, &self.scratch[..self.length], &mut self.cursor);
                receive_original_retained_work(cx, turn)?;
                if self.cursor == self.length { self.cursor = 0; self.length = 0; self.phase = Phase::Read; }
            }
            Phase::Seal => {
                if self.output.published().is_none() { let turn = self.output.seal(cx); receive_original_retained_work(cx, turn)?; }
                if self.output.published().is_some() { self.phase = Phase::Complete; }
            }
            Phase::Complete | Phase::Absent => return Ok(true),
        }
        Ok(self.complete())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

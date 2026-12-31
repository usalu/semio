//! 🫳️ Bounded framing of an original projected binary operation inside an SPR edit.
#[path = "📦️composition.rs"]
mod composition;
pub use composition::{BorrowedProjectedOperation, BorrowedProjectedOperationStep};

use protocol::ProtocolError;
use semio_framework_dsl_record::native_encoding::FieldProjectionSource;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};

pub(super) fn binary_operation_prefix(length: usize) -> Result<([u8; 11], usize), ProtocolError> {
    let mut value = u64::try_from(length).map_err(|_| ProtocolError::LimitExceeded("binary operation length exceeds u64"))?;
    let mut bytes = [0; 11];
    bytes[0] = 2;
    let mut used = 1;
    loop {
        let next = (value & 127) as u8;
        value >>= 7;
        bytes[used] = next | if value == 0 { 0 } else { 128 };
        used += 1;
        if value == 0 { break; }
    }
    Ok((bytes, used))
}

/// 📏️ A bounded turn reports only emitted bytes and the consumed ordered payload prefix.
#[derive(Default)]
pub struct BorrowedBinaryOperationProgress {
    pub written: usize,
    pub consumed: usize,
    pub complete: bool,
    pub progress: RetainedCloneProgress,
}

/// 🧵️ Frames one ordered projected binary operation without owning its semantic source or output.
/// The enclosing owner retains the original projection and captured frontier until this cursor and any
/// caller-owned pending output are retired; a changed original or frontier must receive a new cursor.
pub struct BorrowedBinaryOperationCursor<F: Copy + Eq> {
    identity: usize,
    frontier: F,
    length: usize,
    offset: usize,
    prefix: [u8; 11],
    prefix_len: usize,
    prefix_offset: usize,
    closed: bool,
}

impl<F: Copy + Eq> BorrowedBinaryOperationCursor<F> {
    pub fn new(source: &dyn FieldProjectionSource, frontier: F, length: usize) -> Result<Self, ProtocolError> {
        let (prefix, prefix_len) = binary_operation_prefix(length)?;
        Ok(Self { identity: source.projection_identity(), frontier, length, offset: 0, prefix, prefix_len, prefix_offset: 0, closed: false })
    }

    pub fn is_complete(&self) -> bool { !self.closed && self.prefix_offset == self.prefix_len && self.offset == self.length }
    pub fn terminal_is_empty(&self) -> bool { self.closed }
    pub fn payload_offset(&self) -> usize { self.offset }

    /// ✍️ Input is the next caller-owned producer prefix; an unconsumed suffix stays with its owner.
    pub fn advance(&mut self, source: &dyn FieldProjectionSource, frontier: F, payload_offset: usize, input: &[u8], output: &mut [u8], grant: RetainedCloneGrant) -> Result<BorrowedBinaryOperationProgress, ValueError> {
        let invalid = |message| ValueError::literal(ValueRefusalKind::InvariantViolated, message);
        if self.closed { return Err(invalid("closed original binary operation cannot resume")); }
        if (source.projection_identity(), frontier, payload_offset) != (self.identity, self.frontier, self.offset) { return Err(invalid("original binary operation source, frontier or offset changed")); }
        if input.len() > self.length - self.offset { return Err(invalid("projected binary operation exceeds its declared extent")); }
        if self.is_complete() { return Ok(BorrowedBinaryOperationProgress { complete: true, ..Default::default() }); }
        let prefix = self.prefix_offset < self.prefix_len;
        let count = output.len().min(64).min(if prefix { self.prefix_len - self.prefix_offset } else { input.len() });
        if count == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < count || grant.maximum_depth < 1 { return Ok(Default::default()); }
        if prefix {
            output[..count].copy_from_slice(&self.prefix[self.prefix_offset..self.prefix_offset + count]);
            self.prefix_offset += count;
        } else {
            output[..count].copy_from_slice(&input[..count]);
            self.offset += count;
        }
        Ok(BorrowedBinaryOperationProgress { written: count, consumed: if prefix { 0 } else { count }, complete: self.is_complete(), progress: RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() } })
    }

    pub fn close_demands(&self) -> RetirementDemand {
        if self.closed { RetirementDemand::default() } else { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    }

    /// ♻️ Retirement clears fixed cursor state; the source and any staged bytes stay with their owners.
    pub fn close(&mut self, grant: RetainedCloneGrant) -> RetainedCloneStep {
        if self.closed { return RetainedCloneStep::Complete(Default::default()); }
        let demand = self.close_demands();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return RetainedCloneStep::Progress(Default::default()); }
        self.closed = true;
        self.identity = 0;
        RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;

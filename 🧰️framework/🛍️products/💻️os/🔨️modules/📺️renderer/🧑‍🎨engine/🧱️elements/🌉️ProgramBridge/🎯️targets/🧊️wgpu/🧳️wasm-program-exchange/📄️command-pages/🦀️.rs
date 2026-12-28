//! 📄️ A bounded borrowed source for one native AppChannel command envelope.
use semio_framework_value::{ByteReadSource,RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,ValueError,ValueRefusalKind};
use semio_framework::kernel::COMMAND_MAXIMUM_BYTES;

/// 🧾️ The bytes written and exact physical receipt for one caller-funded source turn.
pub struct CommandWireStep {
    pub written: usize,
    pub complete: bool,
    pub progress: RetainedCloneProgress,
}

/// 📄️ The immutable Pack and view owners remain borrowed until completion or cancellation.
pub struct CommandWireSource<'a> {
    command: &'a dyn ByteReadSource,
    view: &'a dyn ByteReadSource,
    command_len: usize,
    view_len: usize,
    prefix: [u8; 21],
    prefix_len: usize,
    view_prefix: [u8; 10],
    view_prefix_len: usize,
    length: usize,
    position: usize,
    cancelled: bool,
}

fn varint(mut value: u64, output: &mut [u8]) -> usize {
    let mut length = 0;
    loop {
        let next = value >> 7;
        output[length] = (value as u8 & 0x7f) | if next == 0 { 0 } else { 0x80 };
        length += 1;
        if next == 0 { return length; }
        value = next;
    }
}

impl<'a> CommandWireSource<'a> {
    /// 🎟️ Validates the complete command extent before any caller-owned page is filled.
    pub fn new(seq: u64, command: &'a dyn ByteReadSource, view: &'a dyn ByteReadSource) -> Result<Self, ValueError> {
        let command_len = command.byte_len();
        let view_len = view.byte_len();
        let mut prefix = [0; 21];
        prefix[0] = 1;
        let seq_len = varint(seq, &mut prefix[1..]);
        let command_prefix_len = varint(u64::try_from(command_len).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "command source extent is not representable"))?, &mut prefix[1 + seq_len..]);
        let prefix_len = 1 + seq_len + command_prefix_len;
        let mut view_prefix = [0; 10];
        let view_prefix_len = varint(u64::try_from(view_len).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "view source extent is not representable"))?, &mut view_prefix);
        let length = prefix_len.checked_add(command_len).and_then(|n| n.checked_add(view_prefix_len)).and_then(|n| n.checked_add(view_len)).filter(|n| *n <= COMMAND_MAXIMUM_BYTES)
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "command source exceeds the declared page authority"))?;
        Ok(Self { command, view, command_len, view_len, prefix, prefix_len, view_prefix, view_prefix_len, length, position: 0, cancelled: false })
    }

    pub fn byte_len(&self) -> usize { self.length }
    pub fn position(&self) -> usize { self.position }
    pub fn is_complete(&self) -> bool { !self.cancelled && self.position == self.length }
    /// ⏹️ Stops future source turns while the caller retains both original source owners.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// ✍️ Copies at most one segment into a caller-owned page under the exact supplied budget.
    pub fn advance(&mut self, output: &mut [u8], grant: RetainedCloneGrant, work: u64) -> RetainedWorkOutcome<CommandWireStep> {
        let unchanged = || CommandWireStep { written: 0, complete: false, progress: RetainedCloneProgress::default() };
        if self.cancelled {
            return RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "command source is cancelled")), work: 0 };
        }
        if self.command.byte_len() != self.command_len || self.view.byte_len() != self.view_len {
            return RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "command source extent changed")), work: 0 };
        }
        if self.position == self.length {
            return RetainedWorkOutcome { result: Ok(CommandWireStep { complete: true, ..unchanged() }), work: 0 };
        }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes <= std::mem::size_of::<usize>() || work <= 1 || output.is_empty() {
            return RetainedWorkOutcome { result: Ok(unchanged()), work: 0 };
        }
        let command_start = self.prefix_len;
        let view_prefix_start = command_start + self.command_len;
        let view_start = view_prefix_start + self.view_prefix_len;
        let segment_end = if self.position < command_start { command_start }
            else if self.position < view_prefix_start { view_prefix_start }
            else if self.position < view_start { view_start }
            else { self.length };
        let count = output.len().min(grant.maximum_copy_bytes - std::mem::size_of::<usize>()).min(usize::try_from(work - 1).unwrap_or(usize::MAX)).min(segment_end - self.position);
        let output = &mut output[..count];
        let written = if self.position < command_start {
            self.prefix[..self.prefix_len].read_bytes(self.position, output)
        } else if self.position < view_prefix_start {
            self.command.read_bytes(self.position - command_start, output)
        } else if self.position < view_start {
            self.view_prefix[..self.view_prefix_len].read_bytes(self.position - view_prefix_start, output)
        } else {
            self.view.read_bytes(self.position - view_start, output)
        };
        if written == 0 || written > count {
            return RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "command source stopped before its declared extent")), work: 1 };
        }
        self.position += written;
        RetainedWorkOutcome { result: Ok(CommandWireStep {
            written,
            complete: self.position == self.length,
            progress: RetainedCloneProgress { copied_items: 1, copied_bytes: written + std::mem::size_of::<usize>(), ..Default::default() },
        }), work: 1 + written as u128 }
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

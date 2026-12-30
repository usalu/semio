//! 📜️ Bounded replay coverage payloads shared by archive inspection clients.
use semio_framework_replication_codec::{read_varint_u64, write_varint_u64};

const DOCUMENT_BYTES: u32 = 256;
const FRAME_BYTES: u32 = 64 * 1024 * 1024;
const TOTAL_BYTES: u64 = 128 * 1024 * 1024;
const CHUNK_BYTES: u32 = 65_536;
const FRAMES: u32 = 4_096;

/// 📏️ Bounds action bytes independently of the enclosing command sequence.
pub const MAXIMUM_BODY_BYTES: usize = 65_600;

/// 🪪️ The native operation and its issued generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scope {
    pub operation: u64,
    pub generation: u64,
}

/// 📥️ A decoded request borrows text and bytes from the original command.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Command<'a> {
    pub sequence: u64,
    pub action: Action<'a>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action<'a> {
    Begin { document: &'a str, inspection: u64, frames: u32, bytes: u64 },
    Append { scope: Scope, ordinal: u32, offset: u32, frame_bytes: u32, chunk: &'a [u8] },
    Seal(Scope),
    Poll(Scope),
    Read { scope: Scope, offset: u32, maximum_items: u32 },
    Cancel(Scope),
    Acknowledge(Scope),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum State {
    Pending = 0,
    Running = 1,
    Ready = 2,
    Cancelled = 3,
    Fault = 4,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReplyKind<'a> {
    Begun,
    Appended(u32),
    Sealed,
    Status { state: State, completed: u64, total: u64 },
    Page { offset: u32, indices: &'a [u32], done: bool },
    Cancelled,
    Acknowledged,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reply<'a> {
    pub sequence: u64,
    pub scope: Scope,
    pub kind: ReplyKind<'a>,
}

struct Input<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Input<'a> {
    fn byte(&mut self) -> Option<u8> {
        let byte = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(byte)
    }

    fn exact(&mut self) -> Option<u64> {
        let start = self.at;
        let number = read_varint_u64(self.bytes, &mut self.at).ok()?;
        let width = ((u64::BITS - number.leading_zeros()).div_ceil(7)).max(1) as usize;
        (self.at - start == width).then_some(number)
    }

    fn bounded(&mut self, minimum: u32, maximum: u32) -> Option<u32> {
        let value = u32::try_from(self.exact()?).ok()?;
        (minimum..=maximum).contains(&value).then_some(value)
    }

    fn blob(&mut self, maximum: u32) -> Option<&'a [u8]> {
        let length = self.bounded(1, maximum)? as usize;
        let end = self.at.checked_add(length)?;
        let bytes = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(bytes)
    }

    fn scope(&mut self) -> Option<Scope> {
        Some(Scope { operation: self.exact()?, generation: self.exact()? })
    }
}

/// 🔍️ Checks all request fields before entering a native replay owner.
pub fn decode_command(bytes: &[u8]) -> Option<Command<'_>> {
    let mut input = Input { bytes, at: 0 };
    let sequence = input.exact()?;
    decode_action(sequence, input)
}

/// 📥️ Decodes a body whose request sequence was already read by the enclosing channel.
pub fn decode_command_body(sequence: u64, body: &[u8]) -> Option<Command<'_>> {
    decode_action(sequence, Input { bytes: body, at: 0 })
}

fn decode_action(sequence: u64, mut input: Input<'_>) -> Option<Command<'_>> {
    if input.bytes.len().checked_sub(input.at)? > MAXIMUM_BODY_BYTES { return None; }
    let action = match input.byte()? {
        0 => {
            let document = std::str::from_utf8(input.blob(DOCUMENT_BYTES)?).ok()?;
            let inspection = input.exact()?;
            let frames = input.bounded(1, FRAMES)?;
            let bytes = input.exact()?;
            let maximum = TOTAL_BYTES.min(u64::from(frames) * u64::from(FRAME_BYTES));
            if !(u64::from(frames)..=maximum).contains(&bytes) { return None; }
            Action::Begin { document, inspection, frames, bytes }
        }
        1 => {
            let scope = input.scope()?;
            let ordinal = input.bounded(0, FRAMES - 1)?;
            let offset = input.bounded(0, FRAME_BYTES - 1)?;
            let frame_bytes = input.bounded(1, FRAME_BYTES)?;
            let chunk = input.blob(CHUNK_BYTES)?;
            if chunk.len() > frame_bytes.checked_sub(offset)? as usize { return None; }
            Action::Append { scope, ordinal, offset, frame_bytes, chunk }
        }
        2 => Action::Seal(input.scope()?),
        3 => Action::Poll(input.scope()?),
        4 => Action::Read { scope: input.scope()?, offset: input.bounded(0, FRAMES)?, maximum_items: input.bounded(1, FRAMES)? },
        5 => Action::Cancel(input.scope()?),
        6 => Action::Acknowledge(input.scope()?),
        _ => return None,
    };
    (input.at == input.bytes.len()).then_some(Command { sequence, action })
}

/// 📤️ Emits a bounded scoped reply for the originating request sequence.
pub fn encode_reply(reply: Reply<'_>) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    write_varint_u64(&mut output, reply.sequence);
    write_reply_body(reply, &mut output)?;
    Some(output)
}

/// 📤️ Encodes only the body for a reply whose sequence is carried by the enclosing frame.
pub fn encode_reply_body(reply: Reply<'_>) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    write_reply_body(reply, &mut output)?;
    Some(output)
}

fn write_reply_body(reply: Reply<'_>, output: &mut Vec<u8>) -> Option<()> {
    let tag = match reply.kind {
        ReplyKind::Begun if reply.sequence == reply.scope.operation => 0,
        ReplyKind::Appended(count) if count <= CHUNK_BYTES => 1,
        ReplyKind::Sealed => 2,
        ReplyKind::Status { completed, total, .. } if completed <= total => 3,
        ReplyKind::Page { offset, indices, done } if valid_page(offset, indices, done) => 4,
        ReplyKind::Cancelled => 5,
        ReplyKind::Acknowledged => 6,
        _ => return None,
    };
    output.push(tag);
    write_varint_u64(output, reply.scope.operation);
    write_varint_u64(output, reply.scope.generation);
    match reply.kind {
        ReplyKind::Appended(count) => write_varint_u64(output, u64::from(count)),
        ReplyKind::Status { state, completed, total } => {
            output.push(state as u8);
            write_varint_u64(output, completed);
            write_varint_u64(output, total);
        }
        ReplyKind::Page { offset, indices, done } => {
            write_varint_u64(output, u64::from(offset));
            write_varint_u64(output, indices.len() as u64);
            for &index in indices { write_varint_u64(output, u64::from(index)); }
            output.push(u8::from(done));
        }
        _ => {}
    }
    Some(())
}

fn valid_page(offset: u32, indices: &[u32], done: bool) -> bool {
    offset <= FRAMES
        && indices.len() <= (FRAMES - offset) as usize
        && (done || !indices.is_empty())
        && indices.last().is_none_or(|&index| index < FRAMES)
        && indices.windows(2).all(|pair| pair[0] < pair[1])
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

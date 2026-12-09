//! 🧾️ Checksummed frames of the event log: the schema layout, CRC-32 and the event codec. See [`super`].

use super::LogError;
use serde_json::Value;
use std::sync::LazyLock;

pub(crate) struct Layout {
    pub magic: [u8; 8],
    pub version: u32,
    pub header_bytes: usize,
    pub frame_head: usize,
    pub event_head: usize,
    pub max_frame: usize,
    pub max_key: usize,
    pub scan_chunk: usize,
    pub compaction_frame: usize,
    pub garbage_floor: u64,
    pub polynomial: u32,
    pub operations: [u8; 6],
}

pub(crate) static LAYOUT: LazyLock<Layout> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("event log schema");
    let layout = &schema["definitions"]["Layout"]["const"];
    let number = |name: &str| layout[name].as_u64().expect("event log layout number");
    let operations = &layout["operations"];
    let operation = |name: &str| operations[name].as_u64().expect("event log operation") as u8;
    let mut magic = [0_u8; 8];
    magic.copy_from_slice(layout["magic"].as_str().expect("event log magic").as_bytes());
    Layout {
        magic,
        version: number("version") as u32,
        header_bytes: number("headerBytes") as usize,
        frame_head: number("frameHeadBytes") as usize,
        event_head: number("eventHeadBytes") as usize,
        max_frame: number("maximumFrameBytes") as usize,
        max_key: number("maximumKeyBytes") as usize,
        scan_chunk: number("scanChunkBytes") as usize,
        compaction_frame: number("compactionFrameBytes") as usize,
        garbage_floor: number("compactionGarbageFloorBytes"),
        polynomial: layout["checksum"]["polynomial"].as_u64().expect("event log polynomial") as u32,
        operations: [operation("set"), operation("add"), operation("cut"), operation("mark"), operation("remove"), operation("seal")],
    }
});

static TABLE: LazyLock<[u32; 256]> = LazyLock::new(|| {
    let polynomial = LAYOUT.polynomial;
    let mut table = [0_u32; 256];
    for (index, slot) in table.iter_mut().enumerate() {
        let mut value = index as u32;
        for _ in 0..8 {
            value = if value & 1 == 1 { (value >> 1) ^ polynomial } else { value >> 1 };
        }
        *slot = value;
    }
    table
});

/// 🔢️ CRC-32 (IEEE) of `bytes`, the checksum of every frame and of the file header.
pub fn crc32(bytes: &[u8]) -> u32 {
    let table = &*TABLE;
    !bytes.iter().fold(!0_u32, |crc, byte| table[((crc ^ u32::from(*byte)) & 0xff) as usize] ^ (crc >> 8))
}

/// 🧬️ What one event does to the record named by its table and key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op {
    Set,
    Add,
    Cut,
    Mark,
    Remove,
    Seal,
}

impl Op {
    fn code(self) -> u8 {
        LAYOUT.operations[self as usize]
    }

    fn parse(code: u8) -> Option<Self> {
        [Self::Set, Self::Add, Self::Cut, Self::Mark, Self::Remove, Self::Seal].into_iter().find(|op| op.code() == code)
    }
}

/// 📣️ One immutable fact appended to the log.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Event {
    pub op: Op,
    pub table: u8,
    pub flags: u8,
    pub aux: u64,
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}

impl Event {
    fn new(op: Op, table: u8, key: &[u8]) -> Self {
        Self { op, table, flags: 0, aux: 0, key: key.to_vec(), value: Vec::new() }
    }

    /// 📌️ Replaces the record with `value`.
    pub fn set(table: u8, key: &[u8], value: &[u8]) -> Self {
        Self { value: value.to_vec(), ..Self::new(Op::Set, table, key) }
    }

    /// ➕️ Appends `value` to the record, creating it when absent.
    pub fn add(table: u8, key: &[u8], value: &[u8]) -> Self {
        Self { value: value.to_vec(), ..Self::new(Op::Add, table, key) }
    }

    /// ✂️ Shortens the record to `len` bytes.
    pub fn cut(table: u8, key: &[u8], len: u64) -> Self {
        Self { aux: len, ..Self::new(Op::Cut, table, key) }
    }

    /// 🏷️ Replaces the flags and the auxiliary number of the record and keeps its bytes.
    pub fn mark(table: u8, key: &[u8], flags: u8, aux: u64) -> Self {
        Self { flags, aux, ..Self::new(Op::Mark, table, key) }
    }

    /// 🗑️ Removes the record.
    pub fn remove(table: u8, key: &[u8]) -> Self {
        Self::new(Op::Remove, table, key)
    }

    /// 🎚️ Sets the flags and the auxiliary number a `set` or `add` stores.
    pub fn with(mut self, flags: u8, aux: u64) -> Self {
        self.flags = flags;
        self.aux = aux;
        self
    }

    pub(crate) fn seal(generation: u64) -> Self {
        Self { aux: generation, ..Self::new(Op::Seal, 0, &[]) }
    }
}

/// 📍️ Where the value of one encoded event lives, relative to the start of its frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placed {
    pub at: u64,
    pub len: u32,
}

/// 📦️ Encodes `events` as one atomic frame and reports where each value lands relative to the frame start.
pub(crate) fn encode(events: &[Event]) -> Result<(Vec<u8>, Vec<Placed>), LogError> {
    let layout = &*LAYOUT;
    let mut body_len = 4_usize;
    for event in events {
        if event.key.len() > layout.max_key {
            return Err(LogError::Limit("key"));
        }
        body_len += layout.event_head + event.key.len() + event.value.len();
    }
    if body_len > layout.max_frame {
        return Err(LogError::Limit("frame"));
    }
    let mut frame = Vec::with_capacity(layout.frame_head + body_len);
    frame.extend_from_slice(&(body_len as u32).to_le_bytes());
    frame.extend_from_slice(&[0; 4]);
    frame.extend_from_slice(&(events.len() as u32).to_le_bytes());
    let mut placed = Vec::with_capacity(events.len());
    for event in events {
        frame.push(event.op.code());
        frame.push(event.table);
        frame.push(event.flags);
        frame.extend_from_slice(&(event.key.len() as u16).to_le_bytes());
        frame.extend_from_slice(&event.aux.to_le_bytes());
        frame.extend_from_slice(&(event.value.len() as u32).to_le_bytes());
        frame.extend_from_slice(&event.key);
        placed.push(Placed { at: frame.len() as u64, len: event.value.len() as u32 });
        frame.extend_from_slice(&event.value);
    }
    let crc = crc32(&frame[layout.frame_head..]);
    frame[4..8].copy_from_slice(&crc.to_le_bytes());
    Ok((frame, placed))
}

/// 🔓️ One event read back from a frame body; its value stays in the file.
pub(crate) struct Decoded {
    pub op: Op,
    pub table: u8,
    pub flags: u8,
    pub aux: u64,
    pub key: Vec<u8>,
    pub placed: Placed,
}

/// 📖️ Decodes a checksum-verified frame body.
pub(crate) fn decode(body: &[u8]) -> Result<Vec<Decoded>, LogError> {
    let head = LAYOUT.event_head;
    let corrupt = || LogError::Corrupt("frame body".into());
    let count = u32::from_le_bytes(body.get(..4).ok_or_else(corrupt)?.try_into().map_err(|_| corrupt())?) as usize;
    let mut at = 4_usize;
    let mut events = Vec::with_capacity(count.min(body.len() / head));
    for _ in 0..count {
        let fixed = body.get(at..at + head).ok_or_else(corrupt)?;
        let op = Op::parse(fixed[0]).ok_or_else(corrupt)?;
        let key_len = u16::from_le_bytes([fixed[3], fixed[4]]) as usize;
        let aux = u64::from_le_bytes(fixed[5..13].try_into().map_err(|_| corrupt())?);
        let value_len = u32::from_le_bytes(fixed[13..17].try_into().map_err(|_| corrupt())?);
        let key = body.get(at + head..at + head + key_len).ok_or_else(corrupt)?.to_vec();
        let value_at = at + head + key_len;
        if value_at + value_len as usize > body.len() {
            return Err(corrupt());
        }
        events.push(Decoded { op, table: fixed[1], flags: fixed[2], aux, key, placed: Placed { at: (LAYOUT.frame_head + value_at) as u64, len: value_len } });
        at = value_at + value_len as usize;
    }
    if at != body.len() {
        return Err(corrupt());
    }
    Ok(events)
}

/// 🏁️ Encodes the file header of `generation`.
pub(crate) fn header(generation: u64) -> Vec<u8> {
    let layout = &*LAYOUT;
    let mut bytes = Vec::with_capacity(layout.header_bytes);
    bytes.extend_from_slice(&layout.magic);
    bytes.extend_from_slice(&layout.version.to_le_bytes());
    bytes.extend_from_slice(&generation.to_le_bytes());
    bytes.extend_from_slice(&[0; 4]);
    let crc = crc32(&bytes);
    bytes.extend_from_slice(&crc.to_le_bytes());
    bytes.resize(layout.header_bytes, 0);
    bytes
}

/// 🔍️ Verifies the file header and returns its generation.
pub(crate) fn parse_header(bytes: &[u8]) -> Result<u64, LogError> {
    let layout = &*LAYOUT;
    if bytes.len() < layout.header_bytes || bytes[..8] != layout.magic {
        return Err(LogError::Foreign);
    }
    if u32::from_le_bytes(bytes[8..12].try_into().expect("version bytes")) != layout.version || crc32(&bytes[..24]) != u32::from_le_bytes(bytes[24..28].try_into().expect("crc bytes")) {
        return Err(LogError::Corrupt("file header".into()));
    }
    Ok(u64::from_le_bytes(bytes[12..20].try_into().expect("generation bytes")))
}

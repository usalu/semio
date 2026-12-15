//! 🪵️ The delta log `state.wal`: a 16-byte header, frames of records guarded by a length complement and a checksum, and the record encoding of the local tables.
//! @see ../🧬️schema/🔣️.json `WalHeader`, `WalRecord`

use super::{layout, magic, Error};
use semio_framework_hash::Sha256;
use std::{fs, io::Write, path::Path};

fn first8(bytes: &[u8]) -> [u8; 8] { let mut out = [0u8; 8]; out.copy_from_slice(&Sha256::digest(bytes)[..8]); out }

/// 🪵️ The 16-byte header of a log extending the checkpoint of `generation`.
pub fn header(generation: u32) -> Vec<u8> {
    let mut out = vec![0u8; layout("walHeaderBytes") as usize];
    out[..8].copy_from_slice(magic("walMagic"));
    out[8..12].copy_from_slice(&(layout("formatVersion") as u32).to_le_bytes());
    out[12..16].copy_from_slice(&generation.to_le_bytes());
    out
}

/// 📦️ Frames one payload: its length, the bitwise complement, the first 8 bytes of its sha-256, the payload.
pub fn frame(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&(!(payload.len() as u32)).to_le_bytes());
    out.extend_from_slice(&first8(payload));
    out.extend_from_slice(payload);
    out
}

/// 🔍️ What a scan found: `good` is the offset after the last intact frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict { Empty, Clean, Torn, Corrupt }

/// 🔍️ The result of scanning a log.
#[derive(Debug, PartialEq, Eq)]
pub struct Scan { pub generation: Option<u32>, pub payloads: Vec<Vec<u8>>, pub good: usize, pub verdict: Verdict }

fn le32(bytes: &[u8], at: usize) -> u32 { u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes")) }

/// 🔍️ Scans a log: a cut header or frame, a frame running past the end, a zero tail and a failed checksum on the last frame are torn writes, any other damage is corruption.
pub fn scan(data: &[u8]) -> Scan {
    let (head, frame_head) = (layout("walHeaderBytes") as usize, layout("frameHeaderBytes") as usize);
    let none = |verdict| Scan { generation: None, payloads: Vec::new(), good: 0, verdict };
    if data.is_empty() { return none(Verdict::Empty); }
    if data.len() < head { return none(Verdict::Torn); }
    if &data[..8] != magic("walMagic") || u64::from(le32(data, 8)) != layout("formatVersion") { return none(Verdict::Corrupt); }
    let generation = Some(le32(data, 12));
    let (mut payloads, mut position) = (Vec::new(), head);
    let stop = |payloads, good, verdict| Scan { generation, payloads, good, verdict };
    while position < data.len() {
        if data.len() - position < frame_head { return stop(payloads, position, Verdict::Torn); }
        let length = le32(data, position) as usize;
        let end = position + frame_head + length;
        if le32(data, position) ^ le32(data, position + 4) != u32::MAX { let zero = data[position..].iter().all(|byte| *byte == 0); return stop(payloads, position, if zero { Verdict::Torn } else { Verdict::Corrupt }); }
        if end > data.len() { return stop(payloads, position, Verdict::Torn); }
        let payload = &data[position + frame_head..end];
        if data[position + 8..position + 16] != first8(payload) { return stop(payloads, position, if end == data.len() { Verdict::Torn } else { Verdict::Corrupt }); }
        payloads.push(payload.to_vec());
        position = end;
    }
    stop(payloads, position, Verdict::Clean)
}

/// 📜️ Which table a record belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family { Files, Queue }

/// ✏️ The operation of an entry.
#[derive(Clone, Debug, PartialEq)]
pub enum Operation { Put { sha256: [u8; 32], bytes: f64, executable: bool }, Delete, Link { target: String } }

/// 📜️ A value of a local table: the manifest entry with the times the tree was seen with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub hlc: String, pub operation: Operation, pub mtime_ms: Option<f64>, pub seen_ms: Option<f64>, pub unverified: bool }

/// 📜️ One log record: the entry of a path (`None` removes it) or an opaque named memo (`None` removes it).
#[derive(Clone, Debug, PartialEq)]
pub enum Record { Path { family: Family, path: String, entry: Option<Entry> }, Memo { name: String, value: Option<Vec<u8>> } }

fn text(out: &mut Vec<u8>, value: &str, wide: bool) {
    if wide { out.extend_from_slice(&(value.len() as u32).to_le_bytes()); } else { out.extend_from_slice(&(value.len() as u16).to_le_bytes()); }
    out.extend_from_slice(value.as_bytes());
}

/// 🧵️ Encodes one record.
pub fn encode(out: &mut Vec<u8>, record: &Record) {
    match record {
        Record::Memo { name, value } => { out.push(if value.is_some() { 5 } else { 6 }); text(out, name, false); if let Some(value) = value { out.extend_from_slice(&(value.len() as u32).to_le_bytes()); out.extend_from_slice(value); } }
        Record::Path { family, path, entry } => {
            let base = if *family == Family::Files { 1 } else { 3 };
            let Some(entry) = entry else { out.push(base + 1); text(out, path, false); return; };
            out.push(base);
            text(out, path, false);
            out.push(match entry.operation { Operation::Put { .. } => 1, Operation::Delete => 2, Operation::Link { .. } => 3 });
            let executable = matches!(entry.operation, Operation::Put { executable: true, .. });
            out.push(u8::from(executable) | if entry.seen_ms.is_some() { 2 } else { 0 } | if entry.mtime_ms.is_some() { 4 } else { 0 } | if entry.unverified { 0 } else { 8 });
            out.push(entry.hlc.len() as u8);
            out.extend_from_slice(entry.hlc.as_bytes());
            let bytes = if let Operation::Put { bytes, .. } = entry.operation { bytes } else { 0.0 };
            for value in [entry.mtime_ms.unwrap_or(0.0), entry.seen_ms.unwrap_or(0.0), bytes] { out.extend_from_slice(&value.to_le_bytes()); }
            match &entry.operation { Operation::Put { sha256, .. } => out.extend_from_slice(sha256), Operation::Link { target } => text(out, target, true), Operation::Delete => {} }
        }
    }
}

/// 🧵️ Encodes records into payloads of at most about `limit` bytes each.
pub fn payloads(records: &[Record], limit: usize) -> Vec<Vec<u8>> {
    let (mut out, mut all) = (Vec::new(), Vec::new());
    for record in records { encode(&mut out, record); if out.len() >= limit { all.push(std::mem::take(&mut out)); } }
    if !out.is_empty() { all.push(out); }
    all
}

/// 🔓️ Decodes the records of one payload; a malformed record is `Corrupt` (a checksum cannot catch a writer bug).
pub fn decode(payload: &[u8]) -> Result<Vec<Record>, Error> {
    let fail = || Error::Corrupt("log record");
    let mut position = 0usize;
    let mut records = Vec::new();
    let take = |position: &mut usize, count: usize| -> Result<&[u8], Error> { let end = position.checked_add(count).filter(|end| *end <= payload.len()).ok_or_else(fail)?; let slice = &payload[*position..end]; *position = end; Ok(slice) };
    let read_text = |position: &mut usize, wide: bool| -> Result<String, Error> {
        let length = if wide { u32::from_le_bytes(take(position, 4)?.try_into().map_err(|_| fail())?) as usize } else { u16::from_le_bytes(take(position, 2)?.try_into().map_err(|_| fail())?) as usize };
        String::from_utf8(take(position, length)?.to_vec()).map_err(|_| fail())
    };
    while position < payload.len() {
        let kind = take(&mut position, 1)?[0];
        if !(1..=6).contains(&kind) { return Err(fail()); }
        let name = read_text(&mut position, false)?;
        if kind == 6 { records.push(Record::Memo { name, value: None }); continue; }
        if kind == 5 { let length = u32::from_le_bytes(take(&mut position, 4)?.try_into().map_err(|_| fail())?) as usize; records.push(Record::Memo { name, value: Some(take(&mut position, length)?.to_vec()) }); continue; }
        let family = if kind <= 2 { Family::Files } else { Family::Queue };
        if kind % 2 == 0 { records.push(Record::Path { family, path: name, entry: None }); continue; }
        let (operation, flags, hlc_length) = { let head = take(&mut position, 3)?; (head[0], head[1], head[2] as usize) };
        if !(1..=3).contains(&operation) { return Err(fail()); }
        let hlc = String::from_utf8(take(&mut position, hlc_length)?.to_vec()).map_err(|_| fail())?;
        let numbers = take(&mut position, 24)?;
        let number = |at: usize| f64::from_le_bytes(numbers[at..at + 8].try_into().expect("eight bytes"));
        let (mtime, seen, bytes) = (number(0), number(8), number(16));
        let operation = match operation {
            1 => Operation::Put { sha256: take(&mut position, 32)?.try_into().map_err(|_| fail())?, bytes, executable: flags & 1 != 0 },
            3 => Operation::Link { target: read_text(&mut position, true)? },
            _ => Operation::Delete,
        };
        records.push(Record::Path { family, path: name, entry: Some(Entry { hlc, operation, mtime_ms: (flags & 4 != 0).then_some(mtime), seen_ms: (flags & 2 != 0).then_some(seen), unverified: flags & 8 == 0 }) });
    }
    Ok(records)
}

/// ➕️ Appends the payloads as frames to the log (a fresh log gets its header first), fsyncs and returns the bytes appended. `kill_at` cuts the append after that many bytes.
pub fn append(file: &Path, generation: u32, fresh: bool, payloads: &[Vec<u8>], kill_at: Option<u64>) -> Result<u64, Error> {
    let mut out = fs::OpenOptions::new().append(true).create(true).open(file)?;
    let mut total = 0u64;
    let mut write = |bytes: &[u8]| -> Result<(), Error> {
        let take = kill_at.map_or(bytes.len(), |limit| (limit.saturating_sub(total) as usize).min(bytes.len()));
        out.write_all(&bytes[..take])?;
        total += take as u64;
        if take < bytes.len() { Err(Error::Killed) } else { Ok(()) }
    };
    if fresh { write(&header(generation))?; }
    for payload in payloads { write(&frame(payload))?; }
    out.sync_all()?;
    Ok(total)
}

/// 🧲️ Reads a whole log and scans it; `None` when it does not exist.
pub fn read(file: &Path) -> Result<Option<(Vec<u8>, Scan)>, Error> {
    match fs::read(file) { Ok(data) => { let scanned = scan(&data); Ok(Some((data, scanned))) } Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None), Err(error) => Err(error.into()) }
}

//! 📸️ The checkpoint `state.ckp`: a 96-byte header guarded by its own checksum, the directory of parts, the raw column parts; the sha-256 of the payload is taken on the way and the header is written last.
//! @see ../🧬️schema/🔣️.json `Header`

use super::{layout, magic, Error};
use semio_framework_hash::Sha256;
use std::{fs, io::{Read, Seek, SeekFrom, Write}, path::Path};

/// 🧾️ The decoded header of a checkpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header { pub generation: u32, pub paths: u32, pub files: u32, pub queue: u32, pub parts: u32, pub payload_bytes: u64, pub sha256: String }

/// 🧱️ One named part, written back to back from its byte runs.
#[derive(Clone, Debug)]
pub struct Part { pub name: String, pub bytes: Vec<Vec<u8>> }

/// 🧱️ What a checkpoint is made of when it is written.
#[derive(Clone, Debug)]
pub struct Checkpoint { pub generation: u32, pub paths: u32, pub files: u32, pub queue: u32, pub parts: Vec<Part> }

fn hex(bytes: &[u8]) -> String { semio_framework_hash::hex_lower(bytes) }

fn first8(bytes: &[u8]) -> [u8; 8] { let mut out = [0u8; 8]; out.copy_from_slice(&Sha256::digest(bytes)[..8]); out }

fn header_of(checkpoint: &Checkpoint, payload: u64, sha: &[u8; 32]) -> Vec<u8> {
    let mut header = vec![0u8; layout("checkpointHeaderBytes") as usize];
    header[..8].copy_from_slice(magic("checkpointMagic"));
    for (at, value) in [(8, layout("formatVersion") as u32), (12, checkpoint.generation), (16, checkpoint.paths), (20, checkpoint.files), (24, checkpoint.queue), (28, checkpoint.parts.len() as u32)] { header[at..at + 4].copy_from_slice(&value.to_le_bytes()); }
    header[32..40].copy_from_slice(&payload.to_le_bytes());
    header[40..72].copy_from_slice(sha);
    let check = first8(&header[..72]);
    header[72..80].copy_from_slice(&check);
    header
}

/// 🖋️ Writes a checkpoint to `temporary` and renames it onto `file`; the file is fsynced before the rename. `kill_at` cuts the write after that many bytes (crash injection: the partial file stays). `cancelled` is polled between parts. Returns the file size.
pub fn write_checkpoint(file: &Path, temporary: &Path, checkpoint: &Checkpoint, kill_at: Option<u64>, cancelled: &dyn Fn() -> bool) -> Result<u64, Error> { write_checkpoint_kept(file, temporary, checkpoint, kill_at, cancelled, None) }

/// 🔐️ Writes a checkpoint like `write_checkpoint` and, once the new one is complete and fsynced, renames the current `file` onto `keep` (a missing one is skipped) before the new one takes its place; a failed keep leaves `file` and `keep` untouched and removes the temporary.
/// @see ../🟦️.ts `writeCheckpointV1`
pub fn write_checkpoint_kept(file: &Path, temporary: &Path, checkpoint: &Checkpoint, kill_at: Option<u64>, cancelled: &dyn Fn() -> bool, keep: Option<&Path>) -> Result<u64, Error> {
    let (entry, name_bytes, header_bytes) = (layout("directoryEntryBytes") as usize, layout("partNameBytes") as usize, layout("checkpointHeaderBytes"));
    let mut directory = vec![0u8; checkpoint.parts.len() * entry];
    let mut payload = directory.len() as u64;
    for (index, part) in checkpoint.parts.iter().enumerate() {
        let name = part.name.as_bytes();
        if name.len() >= name_bytes || !part.name.is_ascii() { return Err(Error::Corrupt("part name")); }
        directory[index * entry..index * entry + name.len()].copy_from_slice(name);
        let length: u64 = part.bytes.iter().map(|bytes| bytes.len() as u64).sum();
        directory[index * entry + name_bytes..index * entry + name_bytes + 8].copy_from_slice(&length.to_le_bytes());
        payload += length;
    }
    let run = || -> Result<(), Error> {
        let mut out = fs::File::create(temporary)?;
        let mut written = 0u64;
        let mut hash = Sha256::new();
        let mut put = |out: &mut fs::File, at: u64, bytes: &[u8], limit: Option<u64>| -> Result<(), Error> {
            let take = limit.map_or(bytes.len(), |limit| (limit.saturating_sub(written) as usize).min(bytes.len()));
            out.seek(SeekFrom::Start(at))?;
            out.write_all(&bytes[..take])?;
            written += take as u64;
            if take < bytes.len() { Err(Error::Killed) } else { Ok(()) }
        };
        hash.update(&directory);
        let mut position = header_bytes;
        put(&mut out, position, &directory, kill_at)?;
        position += directory.len() as u64;
        for part in &checkpoint.parts {
            if cancelled() { return Err(Error::Cancelled); }
            for bytes in &part.bytes { hash.update(bytes); put(&mut out, position, bytes, kill_at)?; position += bytes.len() as u64; }
        }
        let head = header_of(checkpoint, payload, &hash.finalize());
        put(&mut out, 0, &head, kill_at)?;
        out.sync_all()?;
        Ok(())
    };
    match run() {
        Ok(()) => {}
        Err(Error::Killed) => return Err(Error::Killed),
        Err(error) => { let _ = fs::remove_file(temporary); return Err(error); }
    }
    if let Some(keep) = keep { if let Err(error) = fs::rename(file, keep) { if error.kind() != std::io::ErrorKind::NotFound { let _ = fs::remove_file(temporary); return Err(error.into()); } } }
    fs::rename(temporary, file).inspect_err(|_| { let _ = fs::remove_file(temporary); })?;
    Ok(header_bytes + payload)
}

fn le32(bytes: &[u8], at: usize) -> u32 { u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes")) }

fn le64(bytes: &[u8], at: usize) -> u64 { u64::from_le_bytes(bytes[at..at + 8].try_into().expect("eight bytes")) }

/// 📖️ Reads and verifies a checkpoint: header check, zeros, magic, version, length, directory and the sha-256 of the whole payload. Returns the header and the bytes of every part `wanted` accepts (the others are hashed and skipped); `None` when the file does not exist.
pub fn read_checkpoint(file: &Path, wanted: &dyn Fn(&str) -> bool) -> Result<Option<(Header, Vec<(String, Vec<u8>)>)>, Error> {
    let mut input = match fs::File::open(file) { Ok(input) => input, Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None), Err(error) => return Err(error.into()) };
    let size = input.metadata()?.len();
    let (header_bytes, entry, name_bytes) = (layout("checkpointHeaderBytes") as usize, layout("directoryEntryBytes") as usize, layout("partNameBytes") as usize);
    if size < header_bytes as u64 { return Err(Error::Corrupt("short header")); }
    let mut raw = vec![0u8; header_bytes];
    input.read_exact(&mut raw)?;
    if &raw[..8] != magic("checkpointMagic") { return Err(Error::Corrupt("magic")); }
    if raw[72..80] != first8(&raw[..72]) || raw[80..].iter().any(|byte| *byte != 0) { return Err(Error::Corrupt("header checksum")); }
    if u64::from(le32(&raw, 8)) != layout("formatVersion") { return Err(Error::Corrupt("format version")); }
    let payload = le64(&raw, 32);
    if payload != size - header_bytes as u64 { return Err(Error::Corrupt("length")); }
    let header = Header { generation: le32(&raw, 12), paths: le32(&raw, 16), files: le32(&raw, 20), queue: le32(&raw, 24), parts: le32(&raw, 28), payload_bytes: payload, sha256: hex(&raw[40..72]) };
    let directory_bytes = header.parts as u64 * entry as u64;
    if directory_bytes > payload { return Err(Error::Corrupt("directory")); }
    let mut directory = vec![0u8; directory_bytes as usize];
    input.read_exact(&mut directory)?;
    let mut hash = Sha256::new();
    hash.update(&directory);
    let mut parts = Vec::new();
    let mut end = directory_bytes;
    for index in 0..header.parts as usize {
        let base = index * entry;
        let zero = directory[base..base + name_bytes].iter().position(|byte| *byte == 0).unwrap_or(name_bytes);
        let name = String::from_utf8_lossy(&directory[base..base + zero]).into_owned();
        let length = le64(&directory, base + name_bytes);
        end += length;
        parts.push((name, length));
    }
    if end != payload { return Err(Error::Corrupt("directory length")); }
    let mut out = Vec::new();
    for (name, length) in parts {
        let mut bytes = vec![0u8; length as usize];
        input.read_exact(&mut bytes).map_err(|_| Error::Corrupt("short read"))?;
        hash.update(&bytes);
        if wanted(&name) { out.push((name, bytes)); }
    }
    if hex(&hash.finalize()) != header.sha256 { return Err(Error::Corrupt("checksum")); }
    Ok(Some((header, out)))
}

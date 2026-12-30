//! 📦 Streams canonical AP1 archives and independently authorized byte-tree closures.
use crate::archive_schema::DOCUMENT_ARCHIVE_MAXIMUM_BYTES;
use semio_framework_replication_mutation::{byte_link, byte_links, ByteReference, ByteTreeLink, BYTE_CHUNK_BYTES};
use std::{collections::HashSet, io::{self, Read, Write}};

const MAGIC: &[u8; 8] = b"SEMIOAP1";
fn invalid(message: &'static str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }
fn check(cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    if cancelled() { Err(io::Error::new(io::ErrorKind::Interrupted, "portable archive cancelled")) } else { Ok(()) }
}

/// 📖 Reads only the bounded canonical section, leaving the same reader at the content closure.
pub fn read_portable_canonical(reader: &mut impl Read, cancelled: &dyn Fn() -> bool) -> io::Result<Vec<u8>> {
    check(cancelled)?;
    let mut header = [0; 16]; reader.read_exact(&mut header)?;
    if &header[..8] != MAGIC { return Err(invalid("portable archive magic")); }
    let size = u64::from_be_bytes(header[8..].try_into().unwrap());
    if size == 0 || size > DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64 { return Err(invalid("portable archive extent")); }
    let mut canonical = vec![0; size as usize];
    for chunk in canonical.chunks_mut(BYTE_CHUNK_BYTES) { check(cancelled)?; reader.read_exact(chunk)?; }
    check(cancelled)?;
    Ok(canonical)
}

fn walk(
    roots: &[ByteReference],
    load: &mut dyn FnMut(ByteTreeLink, bool) -> io::Result<Vec<u8>>,
    visit: &mut dyn FnMut(ByteTreeLink, &[u8], bool) -> io::Result<()>,
    cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> io::Result<()> {
    let mut pending = Vec::with_capacity(roots.len());
    for root in roots.iter().rev() { pending.push(byte_link(root).map_err(|_| invalid("portable root extent"))?); }
    let mut expanded = HashSet::new();
    let mut reached = HashSet::new();
    let (mut count, mut size) = (0u64, 0u64);
    while let Some(link) = pending.pop() {
        check(cancelled)?;
        if !expanded.insert(link) { continue; }
        let fresh = !reached.contains(&link.hash);
        let bytes = load(link, fresh)?;
        check(cancelled)?;
        let children = byte_links(&link, &bytes).map_err(|_| invalid("portable blob mismatch"))?;
        if fresh {
            visit(link, &bytes, true)?;
            reached.insert(link.hash);
            count += 1; size = size.checked_add(bytes.len() as u64).ok_or_else(|| invalid("portable content extent"))?;
            progress(count, size);
        }
        pending.extend(children.into_iter().rev());
    }
    Ok(())
}

/// 📤 Writes AP1 to a caller-owned staging sink; publication remains the caller's responsibility.
pub fn write_portable_archive(
    writer: &mut impl Write, canonical: &[u8], roots: &[ByteReference],
    read: &mut dyn FnMut([u8; 32]) -> io::Result<Option<Vec<u8>>>,
    cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> io::Result<()> {
    if canonical.is_empty() || canonical.len() > DOCUMENT_ARCHIVE_MAXIMUM_BYTES { return Err(invalid("portable archive extent")); }
    check(cancelled)?; writer.write_all(MAGIC)?; writer.write_all(&(canonical.len() as u64).to_be_bytes())?;
    for chunk in canonical.chunks(BYTE_CHUNK_BYTES) { check(cancelled)?; writer.write_all(chunk)?; }
    walk(roots, &mut |link, _| read(link.hash)?.ok_or_else(|| invalid("portable blob missing")),
        &mut |_, bytes, _| { writer.write_all(&(bytes.len() as u32).to_be_bytes())?; writer.write_all(bytes) }, cancelled, progress)
}

/// 📥 Restores only independently authorized roots from the positioned reader into a caller-owned staging store.
pub fn restore_portable_content(
    reader: &mut impl Read, roots: &[ByteReference],
    stage: &mut dyn FnMut([u8; 32], &[u8]) -> io::Result<()>,
    staged: &mut dyn FnMut([u8; 32]) -> io::Result<Option<Vec<u8>>>,
    cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> io::Result<()> {
    walk(roots, &mut |link, fresh| {
        if !fresh { return staged(link.hash)?.ok_or_else(|| invalid("portable staged blob missing")); }
        let mut length = [0; 4]; reader.read_exact(&mut length)?;
        let length = u32::from_be_bytes(length) as usize;
        if length == 0 || length > BYTE_CHUNK_BYTES { return Err(invalid("portable blob extent")); }
        let mut bytes = vec![0; length]; reader.read_exact(&mut bytes)?; Ok(bytes)
    }, &mut |link, bytes, _| stage(link.hash, bytes), cancelled, progress)?;
    check(cancelled)?;
    let mut extra = [0; 1];
    if reader.read(&mut extra)? != 0 { return Err(invalid("portable archive trailing content")); }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

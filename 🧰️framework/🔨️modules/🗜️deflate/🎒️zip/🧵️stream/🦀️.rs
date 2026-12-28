//! 🧵 Writes deterministic ZIP32 stored entries in bounded chunks.

use super::{put_u16, put_u32, CENTRAL_HEADER, CRC_TABLE, DOS_DATE, DOS_TIME, END_OF_CENTRAL_DIRECTORY, FLAG_UTF8, LOCAL_HEADER, METHOD_STORED, VERSION};

const FLAG_DESCRIPTOR: u16 = 1 << 3;
const DESCRIPTOR: u32 = 0x0807_4b50;
const ENTRY_LIMIT: usize = 1024;
const NAME_LIMIT: usize = 256;

/// 🛑 A stream cannot admit the requested entry or output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZipStreamError { State, Name, Count, Size, Chunk }

#[derive(Debug)]
struct Entry { name: String, offset: u32, length: u32, crc: u32 }

#[derive(Debug)]
struct Open { name: String, offset: u32, length: u32, crc: u32 }

/// 📦 Retains only entry metadata; callers own every emitted archive chunk.
#[derive(Debug, Default)]
pub struct StoredZipStream {
    entries: Vec<Entry>,
    open: Option<Open>,
    offset: u64,
    central_offset: Option<u32>,
    central_index: usize,
    done: bool,
}

impl StoredZipStream {
    pub const MAXIMUM_CHUNK_BYTES: usize = 65_536;

    fn advance(&mut self, length: usize) -> Result<(), ZipStreamError> {
        self.offset = self.offset.checked_add(length as u64).filter(|offset| *offset < u64::from(u32::MAX)).ok_or(ZipStreamError::Size)?;
        Ok(())
    }

    /// ▶️ Opens one unique safe relative UTF-8 entry and returns its local header.
    pub fn begin_entry(&mut self, name: &str) -> Result<Vec<u8>, ZipStreamError> {
        if self.open.is_some() || self.central_offset.is_some() || self.done { return Err(ZipStreamError::State); }
        if self.entries.len() >= ENTRY_LIMIT { return Err(ZipStreamError::Count); }
        if name.is_empty() || name.len() > NAME_LIMIT || name.starts_with('/') || name.contains(['\\', ':']) || name.chars().any(char::is_control)
            || name.split('/').any(|part| part.is_empty() || part == "." || part == "..") || self.entries.iter().any(|entry| entry.name == name) { return Err(ZipStreamError::Name); }
        let offset = self.offset as u32;
        let mut output = Vec::with_capacity(30 + name.len());
        put_u32(&mut output, LOCAL_HEADER);
        for value in [VERSION, FLAG_UTF8 | FLAG_DESCRIPTOR, METHOD_STORED, DOS_TIME, DOS_DATE] { put_u16(&mut output, value); }
        for _ in 0..3 { put_u32(&mut output, 0); }
        put_u16(&mut output, name.len() as u16); put_u16(&mut output, 0); output.extend_from_slice(name.as_bytes());
        self.advance(output.len())?;
        self.open = Some(Open { name: name.into(), offset, length: 0, crc: u32::MAX });
        Ok(output)
    }

    /// ➕ Returns one stored chunk, updating its incremental CRC and ZIP32 extent.
    pub fn write_chunk(&mut self, bytes: &[u8]) -> Result<Vec<u8>, ZipStreamError> {
        if bytes.is_empty() || bytes.len() > Self::MAXIMUM_CHUNK_BYTES { return Err(ZipStreamError::Chunk); }
        let open = self.open.as_ref().ok_or(ZipStreamError::State)?;
        let length = open.length.checked_add(bytes.len() as u32).filter(|length| *length != u32::MAX).ok_or(ZipStreamError::Size)?;
        let crc = bytes.iter().fold(open.crc, |crc, byte| CRC_TABLE[((crc ^ u32::from(*byte)) & 0xff) as usize] ^ (crc >> 8));
        self.advance(bytes.len())?;
        let open = self.open.as_mut().expect("open entry"); open.length = length; open.crc = crc;
        Ok(bytes.to_vec())
    }

    /// ⏹️ Closes the entry with its CRC and exact size descriptor.
    pub fn end_entry(&mut self) -> Result<Vec<u8>, ZipStreamError> {
        let open = self.open.as_ref().ok_or(ZipStreamError::State)?;
        let mut output = Vec::with_capacity(16);
        for value in [DESCRIPTOR, !open.crc, open.length, open.length] { put_u32(&mut output, value); }
        self.advance(output.len())?;
        let open = self.open.take().expect("open entry");
        self.entries.push(Entry { name: open.name, offset: open.offset, length: open.length, crc: !open.crc });
        Ok(output)
    }

    /// 🏁 Emits at most one central record or the end record per call.
    pub fn finish_one(&mut self) -> Result<Option<Vec<u8>>, ZipStreamError> {
        if self.open.is_some() { return Err(ZipStreamError::State); }
        if self.done { return Ok(None); }
        let start = *self.central_offset.get_or_insert(self.offset as u32);
        if let Some(entry) = self.entries.get(self.central_index) {
            let mut output = Vec::with_capacity(46 + entry.name.len());
            put_u32(&mut output, CENTRAL_HEADER);
            for value in [VERSION, VERSION, FLAG_UTF8 | FLAG_DESCRIPTOR, METHOD_STORED, DOS_TIME, DOS_DATE] { put_u16(&mut output, value); }
            for value in [entry.crc, entry.length, entry.length] { put_u32(&mut output, value); }
            for value in [entry.name.len() as u16, 0, 0, 0, 0] { put_u16(&mut output, value); }
            put_u32(&mut output, 0); put_u32(&mut output, entry.offset); output.extend_from_slice(entry.name.as_bytes());
            self.advance(output.len())?; self.central_index += 1;
            return Ok(Some(output));
        }
        let central_len = (self.offset - u64::from(start)) as u32;
        let mut output = Vec::with_capacity(22);
        put_u32(&mut output, END_OF_CENTRAL_DIRECTORY);
        for value in [0, 0, self.entries.len() as u16, self.entries.len() as u16] { put_u16(&mut output, value); }
        put_u32(&mut output, central_len); put_u32(&mut output, start); put_u16(&mut output, 0);
        self.advance(output.len())?; self.done = true;
        Ok(Some(output))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_unsafe_names_and_invalid_state_without_advancing() {
        let mut zip = StoredZipStream::default();
        assert_eq!(zip.begin_entry("../escape"), Err(ZipStreamError::Name));
        assert_eq!(zip.write_chunk(b"x"), Err(ZipStreamError::State));
        zip.begin_entry("part.glb").unwrap();
        assert_eq!(zip.begin_entry("other"), Err(ZipStreamError::State));
        assert_eq!(zip.write_chunk(&[]), Err(ZipStreamError::Chunk));
        assert_eq!(zip.write_chunk(&vec![0; StoredZipStream::MAXIMUM_CHUNK_BYTES + 1]), Err(ZipStreamError::Chunk));
        zip.write_chunk(b"abc").unwrap();
        zip.end_entry().unwrap();
        assert_eq!(zip.begin_entry("part.glb"), Err(ZipStreamError::Name));
        while zip.finish_one().unwrap().is_some() {}
        assert_eq!(zip.begin_entry("after"), Err(ZipStreamError::State));
    }
}

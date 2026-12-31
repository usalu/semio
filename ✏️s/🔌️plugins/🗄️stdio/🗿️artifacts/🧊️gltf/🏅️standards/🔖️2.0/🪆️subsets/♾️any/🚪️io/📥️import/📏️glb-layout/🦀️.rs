//! 📏️ Common GLB container layout validation over fixed original headers.

use super::{CHUNK_TYPE_BIN, CHUNK_TYPE_JSON, GLB_MAGIC, GLB_VERSION};
use std::ops::Range;

/// 📏️ The typed chunks in a complete GLB container.
pub struct GlbChunkRanges {
    pub json: Range<usize>,
    pub bin: Option<Range<usize>>,
    /// 📦️ Number of validated unrecognized chunks skipped after the JSON header.
    pub opaque_count: usize,
}

/// 🚦️ Reports a refused GLB container without allocating diagnostics during the scan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GlbChunkError {
    HeaderTruncated,
    BadMagic([u8; 4]),
    UnsupportedVersion(u32),
    LengthMismatch,
    SourceChanged,
    ChunkHeaderTruncated,
    UnalignedChunk,
    JsonNotFirst,
    ChunkOverrun,
    DuplicateJson,
    DuplicateBin,
    BinNotSecond,
    Incomplete,
    MissingJson,
}

impl std::fmt::Display for GlbChunkError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::HeaderTruncated => "glb: truncated 12-byte header",
            Self::BadMagic(magic) => return write!(out, "glb: bad magic {magic:?}, expected 'glTF'"),
            Self::UnsupportedVersion(version) => return write!(out, "glb: unsupported version {version}, only 2 is supported"),
            Self::LengthMismatch => "glb: the declared length differs from the file length",
            Self::SourceChanged => "glb: original source changed",
            Self::ChunkHeaderTruncated => "glb: truncated chunk header",
            Self::UnalignedChunk => "glb: chunk length is not a multiple of 4",
            Self::JsonNotFirst => "glb: the first chunk is not the JSON chunk",
            Self::ChunkOverrun => "glb: chunk length overruns container",
            Self::DuplicateJson => "glb: the container contains more than one JSON chunk",
            Self::DuplicateBin => "glb: the container contains more than one BIN chunk",
            Self::BinNotSecond => "glb: the BIN chunk must be the second chunk",
            Self::Incomplete => "glb: chunk scan is incomplete",
            Self::MissingJson => "glb: missing JSON chunk",
        })
    }
}

/// 🧮️ Validates the GLB layout from fixed header reads, without borrowing or materializing payload bytes.
pub struct GlbLayoutCursor {
    length: usize,
    position: usize,
    json: Option<Range<usize>>,
    bin: Option<Range<usize>>,
    opaque_count: usize,
}

impl GlbLayoutCursor {
    /// 📃️ Validates the fixed 12-byte header against the original member extent.
    pub fn start(header: [u8; 12], length: usize) -> Result<Self, GlbChunkError> {
        if length < header.len() {
            return Err(GlbChunkError::HeaderTruncated);
        }
        let magic: [u8; 4] = header[..4].try_into().unwrap();
        if &magic != GLB_MAGIC {
            return Err(GlbChunkError::BadMagic(magic));
        }
        let version = u32::from_le_bytes(header[4..8].try_into().unwrap());
        if version != GLB_VERSION {
            return Err(GlbChunkError::UnsupportedVersion(version));
        }
        if u32::from_le_bytes(header[8..].try_into().unwrap()) as usize != length {
            return Err(GlbChunkError::LengthMismatch);
        }
        Ok(Self { length, position: 12, json: None, bin: None, opaque_count: 0 })
    }

    /// 📏️ Names the next exact header range. The caller retains the original byte owner.
    pub fn next_header(&self) -> Result<Option<Range<usize>>, GlbChunkError> {
        if self.position == self.length {
            return Ok(None);
        }
        if self.length - self.position < 8 {
            return Err(GlbChunkError::ChunkHeaderTruncated);
        }
        Ok(Some(self.position..self.position + 8))
    }

    /// ⏭️ Accepts this header only at the quoted offset, then skips its opaque payload.
    pub fn accept_header(&mut self, offset: usize, header: [u8; 8]) -> Result<bool, GlbChunkError> {
        let range = self.next_header()?.ok_or(GlbChunkError::SourceChanged)?;
        if range.start != offset {
            return Err(GlbChunkError::SourceChanged);
        }
        let start = range.end;
        let length = u32::from_le_bytes(header[..4].try_into().unwrap()) as usize;
        let kind: [u8; 4] = header[4..].try_into().unwrap();
        if length % 4 != 0 {
            return Err(GlbChunkError::UnalignedChunk);
        }
        if self.json.is_none() && &kind != CHUNK_TYPE_JSON {
            return Err(GlbChunkError::JsonNotFirst);
        }
        if length > self.length - start {
            return Err(GlbChunkError::ChunkOverrun);
        }
        let end = start + length;
        if &kind == CHUNK_TYPE_JSON {
            if self.json.is_some() {
                return Err(GlbChunkError::DuplicateJson);
            }
            self.json = Some(start..end);
        } else if &kind == CHUNK_TYPE_BIN {
            if self.bin.is_some() {
                return Err(GlbChunkError::DuplicateBin);
            }
            if self.json.as_ref().is_none_or(|json| json.end != self.position) {
                return Err(GlbChunkError::BinNotSecond);
            }
            self.bin = Some(start..end);
        } else {
            self.opaque_count += 1;
        }
        self.position = end;
        Ok(end == self.length)
    }

    /// 🛬️ Returns owned ranges after the entire container has been checked.
    pub fn finish(self) -> Result<GlbChunkRanges, GlbChunkError> {
        if self.position != self.length {
            return Err(GlbChunkError::Incomplete);
        }
        Ok(GlbChunkRanges { json: self.json.ok_or(GlbChunkError::MissingJson)?, bin: self.bin, opaque_count: self.opaque_count })
    }
}

/// 🧭️ Reborrows the original contiguous container for each fixed GLB layout step.
pub struct GlbChunkCursor {
    source: usize,
    layout: GlbLayoutCursor,
}

impl GlbChunkCursor {
    /// 🔗️ Binds the GLB scan to the original contiguous bytes.
    pub fn start(bytes: &[u8]) -> Result<Self, GlbChunkError> {
        let header = bytes.get(..12).ok_or(GlbChunkError::HeaderTruncated)?.try_into().unwrap();
        let layout = GlbLayoutCursor::start(header, bytes.len())?;
        Ok(Self { source: bytes.as_ptr() as usize, layout })
    }

    /// ⏭️ Checks the next header and returns true once all declared chunks are consumed.
    pub fn advance(&mut self, bytes: &[u8]) -> Result<bool, GlbChunkError> {
        if bytes.as_ptr() as usize != self.source || bytes.len() != self.layout.length {
            return Err(GlbChunkError::SourceChanged);
        }
        let Some(range) = self.layout.next_header()? else { return Ok(true) };
        let offset = range.start;
        self.layout.accept_header(offset, bytes[range].try_into().unwrap())
    }

    /// 📦️ Returns the checked payload ranges without copying the file.
    pub fn finish(self) -> Result<GlbChunkRanges, GlbChunkError> { self.layout.finish() }
}

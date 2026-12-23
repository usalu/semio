//! 🧱️ Byte files outside the edit, the twin of `🟦️.ts`: a file is a tree of content-addressed blobs of at most 65 536
//! bytes each, and an edit names only its root, its size and its media type. Chunks hold the bytes; a node holds the raw
//! 32-byte BLAKE3 addresses of at most 2 048 children. Size alone fixes the depth and every blob length.
//! Schema: `🧬️schema/🔣️.json`.

use crate::ImageReference;
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧱️ Bytes of one chunk, the last one shorter.
pub const BYTE_CHUNK_BYTES: usize = 65_536;
/// 🌳️ Most children of one node.
pub const BYTE_NODE_CHILDREN: usize = 2_048;
/// 📏️ Largest byte file.
pub const BYTE_FILE_MAXIMUM_BYTES: u64 = 1 << 30;
/// 🧾️ Longest reference line of one envelope.
pub const ENVELOPE_REFERENCES_MAXIMUM_BYTES: usize = 8_192;

/// 🔗️ One stored byte file: the address of its tree's root and its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteReference {
    pub root: [u8; 32],
    pub byte_size: u64,
}

/// 🗂️ One stored thing an operation names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StoredReference {
    Image(ImageReference),
    Bytes(ByteReference),
}

impl From<ImageReference> for StoredReference {
    fn from(reference: ImageReference) -> Self {
        Self::Image(reference)
    }
}

impl From<ByteReference> for StoredReference {
    fn from(reference: ByteReference) -> Self {
        Self::Bytes(reference)
    }
}

impl StoredReference {
    fn order(&self) -> ([u8; 32], u8, u64, u64) {
        match self {
            Self::Image(image) => (image.root, 0, u64::from(image.width), u64::from(image.height)),
            Self::Bytes(file) => (file.root, 1, file.byte_size, 0),
        }
    }

    /// ✍️ The canonical line of `references`: `<64 hex>:<width>x<height>` for an image and `<64 hex>:<bytes>b` for a byte
    /// file, joined by `,`, ordered by root, images first, then numbers, without repeats; `None` for none.
    pub fn line(references: &[Self]) -> Option<String> {
        let mut sorted = references.to_vec();
        sorted.sort_unstable_by_key(Self::order);
        sorted.dedup();
        let mut line = String::new();
        for reference in &sorted {
            if !line.is_empty() {
                line.push(',');
            }
            line.push_str(&address_text(&reference.order().0));
            match reference {
                Self::Image(image) => line.push_str(&format!(":{}x{}", image.width, image.height)),
                Self::Bytes(file) => line.push_str(&format!(":{}b", file.byte_size)),
            }
        }
        (!line.is_empty()).then_some(line)
    }

    /// 👁️ The references of a canonical line; `None` when the line is not canonical or too long.
    pub fn parse(line: &str) -> Option<Vec<Self>> {
        if line.len() > ENVELOPE_REFERENCES_MAXIMUM_BYTES {
            return None;
        }
        let references = line.split(',').map(Self::parse_one).collect::<Option<Vec<_>>>()?;
        (Self::line(&references).as_deref() == Some(line)).then_some(references)
    }

    fn parse_one(text: &str) -> Option<Self> {
        let (hex, extent) = text.split_once(':')?;
        let root = parse_address_text(hex)?;
        if let Some(digits) = extent.strip_suffix('b') {
            let byte_size = digits.parse::<u64>().ok().filter(|size| (1..=BYTE_FILE_MAXIMUM_BYTES).contains(size) && size.to_string() == digits)?;
            return Some(Self::Bytes(ByteReference { root, byte_size }));
        }
        let (width, height) = extent.split_once('x')?;
        let side = |digits: &str| digits.parse::<u32>().ok().filter(|side| *side > 0 && side.to_string() == digits);
        Some(Self::Image(ImageReference { root, width: side(width)?, height: side(height)? }))
    }
}

/// 🔡️ The 64 lower case hex digits of an address.
pub fn address_text(address: &[u8; 32]) -> String {
    address.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 🔎️ The address of 64 lower case hex digits.
pub fn parse_address_text(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut address = [0; 32];
    for (at, byte) in address.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).ok()?;
    }
    Some(address)
}

/// 📎️ What a plugin document says about a file it does not hold: root, length and media type.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct BlobReference {
    pub root: String,
    pub byte_size: u64,
    pub media_type: String,
}

impl BlobReference {
    /// 🏷️ Names `file` as `media_type`.
    pub fn new(file: &ByteReference, media_type: impl Into<String>) -> Self {
        Self { root: address_text(&file.root), byte_size: file.byte_size, media_type: media_type.into() }
    }

    /// 🔗️ The stored file, or `None` when the root or the length is not admissible.
    pub fn file(&self) -> Option<ByteReference> {
        let root = parse_address_text(&self.root)?;
        (1..=BYTE_FILE_MAXIMUM_BYTES).contains(&self.byte_size).then_some(ByteReference { root, byte_size: self.byte_size })
    }

    /// 🗂️ The reference an operation naming this value reports.
    pub fn stored(&self) -> Option<StoredReference> {
        self.file().map(StoredReference::Bytes)
    }
}

/// 🗺️ What one blob of a byte tree has to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ByteTreeKind {
    Chunk { bytes: u32 },
    Node { level: u8, byte_size: u64 },
}

/// 🔗️ One named blob and what it has to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ByteTreeLink {
    pub hash: [u8; 32],
    pub kind: ByteTreeKind,
}

/// ⛔️ Why bytes are not the blob a link asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteTreeError {
    Size,
    Length,
    Hash,
}

fn span(level: u8) -> u64 {
    (0..level).fold(BYTE_CHUNK_BYTES as u64, |span, _| span.saturating_mul(BYTE_NODE_CHILDREN as u64))
}

fn link_of(hash: [u8; 32], level: u8, byte_size: u64) -> ByteTreeLink {
    let kind = if level == 0 { ByteTreeKind::Chunk { bytes: byte_size as u32 } } else { ByteTreeKind::Node { level, byte_size } };
    ByteTreeLink { hash, kind }
}

/// 🌲️ The link to the root of `file`.
pub fn byte_link(file: &ByteReference) -> Result<ByteTreeLink, ByteTreeError> {
    if !(1..=BYTE_FILE_MAXIMUM_BYTES).contains(&file.byte_size) {
        return Err(ByteTreeError::Size);
    }
    let mut level = 0;
    while span(level) < file.byte_size {
        level += 1;
    }
    Ok(link_of(file.root, level, file.byte_size))
}

/// 🚶️ Checks that `bytes` are the blob `link` asks for and names the blobs they name, in file order; a chunk names none.
pub fn byte_links(link: &ByteTreeLink, bytes: &[u8]) -> Result<Vec<ByteTreeLink>, ByteTreeError> {
    let (expected, links) = match link.kind {
        ByteTreeKind::Chunk { bytes: expected } => (expected as usize, None),
        ByteTreeKind::Node { level, byte_size } => {
            if level == 0 || byte_size == 0 || byte_size > span(level) {
                return Err(ByteTreeError::Size);
            }
            let children = byte_size.div_ceil(span(level - 1)) as usize;
            (children * 32, Some((level - 1, byte_size)))
        }
    };
    if bytes.len() != expected {
        return Err(ByteTreeError::Length);
    }
    if *semio_framework_hash::hash(bytes).as_bytes() != link.hash {
        return Err(ByteTreeError::Hash);
    }
    let Some((level, byte_size)) = links else { return Ok(Vec::new()) };
    Ok(bytes
        .chunks_exact(32)
        .enumerate()
        .map(|(at, child)| {
            let mut hash = [0; 32];
            hash.copy_from_slice(child);
            link_of(hash, level, span(level).min(byte_size - at as u64 * span(level)))
        })
        .collect())
}

/// ✍️ Builds a byte tree from bytes in pieces of any size. Every finished blob is handed to the sink once, chunks before
/// the nodes naming them, so a writer can show progress and stop between pieces.
#[derive(Clone, Debug, Default)]
pub struct ByteTreeWriter {
    chunk: Vec<u8>,
    levels: Vec<Vec<u8>>,
    byte_size: u64,
}

impl ByteTreeWriter {
    fn name(&mut self, level: usize, hash: [u8; 32], sink: &mut dyn FnMut([u8; 32], Vec<u8>)) {
        if self.levels.len() <= level {
            self.levels.push(Vec::new());
        }
        if self.levels[level].len() == BYTE_NODE_CHILDREN * 32 {
            self.close(level, sink);
        }
        self.levels[level].extend_from_slice(&hash);
    }

    fn close(&mut self, level: usize, sink: &mut dyn FnMut([u8; 32], Vec<u8>)) {
        let node = std::mem::take(&mut self.levels[level]);
        let hash = *semio_framework_hash::hash(&node).as_bytes();
        sink(hash, node);
        self.name(level + 1, hash, sink);
    }

    fn flush(&mut self, sink: &mut dyn FnMut([u8; 32], Vec<u8>)) -> [u8; 32] {
        let chunk = std::mem::take(&mut self.chunk);
        let hash = *semio_framework_hash::hash(&chunk).as_bytes();
        sink(hash, chunk);
        hash
    }

    /// ➕️ Appends `bytes`.
    pub fn push(&mut self, mut bytes: &[u8], sink: &mut dyn FnMut([u8; 32], Vec<u8>)) -> Result<(), ByteTreeError> {
        self.byte_size = self.byte_size.checked_add(bytes.len() as u64).filter(|size| *size <= BYTE_FILE_MAXIMUM_BYTES).ok_or(ByteTreeError::Size)?;
        while !bytes.is_empty() {
            if self.chunk.len() == BYTE_CHUNK_BYTES {
                let hash = self.flush(sink);
                self.name(0, hash, sink);
            }
            let take = bytes.len().min(BYTE_CHUNK_BYTES - self.chunk.len());
            self.chunk.extend_from_slice(&bytes[..take]);
            bytes = &bytes[take..];
        }
        Ok(())
    }

    /// ✅️ Closes the tree; refuses an empty file.
    pub fn finish(mut self, sink: &mut dyn FnMut([u8; 32], Vec<u8>)) -> Result<ByteReference, ByteTreeError> {
        let byte_size = self.byte_size;
        if byte_size == 0 {
            return Err(ByteTreeError::Size);
        }
        let last = self.flush(sink);
        if self.levels.is_empty() {
            return Ok(ByteReference { root: last, byte_size });
        }
        self.name(0, last, sink);
        let mut level = 0;
        while level + 1 < self.levels.len() {
            if !self.levels[level].is_empty() {
                self.close(level, sink);
            }
            level += 1;
        }
        let top = std::mem::take(&mut self.levels[level]);
        let root = *semio_framework_hash::hash(&top).as_bytes();
        sink(root, top);
        Ok(ByteReference { root, byte_size })
    }
}

/// 📖️ Reads a byte tree blob by blob in file order: ask [`Self::next`], then [`Self::accept`] its bytes.
#[derive(Clone, Debug)]
pub struct ByteTreeReader {
    open: Vec<ByteTreeLink>,
    bytes: Vec<u8>,
}

impl ByteTreeReader {
    /// 🚪️ A reader of `file`.
    pub fn new(file: &ByteReference) -> Result<Self, ByteTreeError> {
        Ok(Self { open: vec![byte_link(file)?], bytes: Vec::new() })
    }

    /// 🏁️ A reader with nothing left to read and no bytes.
    pub fn done() -> Self {
        Self { open: Vec::new(), bytes: Vec::new() }
    }

    /// ⏭️ The blob needed now; `None` once the file is complete.
    pub fn next(&self) -> Option<ByteTreeLink> {
        self.open.last().copied()
    }

    /// 🔭️ The next `count` blobs already known, in reading order, so that they can be asked for together.
    pub fn upcoming(&self, count: usize) -> impl Iterator<Item = ByteTreeLink> + '_ {
        self.open.iter().rev().take(count).copied()
    }

    /// 📥️ Takes the bytes of [`Self::next`]; refused bytes leave the reader unchanged.
    pub fn accept(&mut self, bytes: &[u8]) -> Result<(), ByteTreeError> {
        let Some(link) = self.next() else { return Err(ByteTreeError::Length) };
        let children = byte_links(&link, bytes)?;
        self.open.pop();
        if matches!(link.kind, ByteTreeKind::Chunk { .. }) {
            self.bytes.extend_from_slice(bytes);
        }
        self.open.extend(children.into_iter().rev());
        Ok(())
    }

    /// 📤️ The whole file once [`Self::next`] is `None`.
    pub fn into_bytes(self) -> Option<Vec<u8>> {
        self.open.is_empty().then_some(self.bytes)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

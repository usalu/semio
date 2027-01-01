//! 🧱️ Byte files outside the edit, the twin of `🟦️.ts`: a file is a tree of content-addressed blobs of at most 65 536
//! bytes each, and an edit names only its root, its size and its media type. Chunks hold the bytes; a node holds the raw
//! 32-byte BLAKE3 addresses of at most 2 048 children. Size alone fixes the depth and every blob length.
//! Schema: `🧬️schema/🔣️.json`.

use crate::ImageReference;
use semio_framework_value_derive::{FromValue, ToValue};

#[path = "📦️receipt-writer/🦀️.rs"]
mod receipt_writer;
pub use receipt_writer::{ByteTreeReceiptAction, ByteTreeReceiptQuote, ByteTreeReceiptWriter};

#[path = "📥️receipt-reader/🦀️.rs"]
mod receipt_reader;
pub use receipt_reader::{ByteTreeReceiptVerifier, ByteTreeReceiptRangeStep, ByteTreeVerifyAction, ByteTreeVerifyQuote};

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

    /// ✅️ Checks canonical reference ordering without allocating a parsed list.
    pub fn is_canonical_line(line: &str) -> bool {
        if line.is_empty() || line.len() > ENVELOPE_REFERENCES_MAXIMUM_BYTES { return false; }
        let mut previous = None;
        for part in line.split(",") {
            let Some(reference) = Self::parse_one(part) else { return false };
            let key = reference.order();
            if previous.is_some_and(|last| last >= key) { return false; }
            previous = Some(key);
        }
        true
    }

    /// 🔎️ Parses one canonical reference token without allocating a line.
    pub fn parse_canonical_token(text: &str) -> Option<Self> { Self::parse_one(text) }

    /// 📏️ Returns the canonical ordering key of one parsed reference.
    pub fn canonical_key(&self) -> ([u8; 32], u8, u64, u64) { self.order() }

    fn parse_one(text: &str) -> Option<Self> {
        let (hex, extent) = text.split_once(':')?;
        let root = parse_address_text(hex)?;
        if let Some(digits) = extent.strip_suffix('b') {
            let byte_size = digits.parse::<u64>().ok().filter(|size| (1..=BYTE_FILE_MAXIMUM_BYTES).contains(size) && digits.bytes().all(|byte| byte.is_ascii_digit()) && !digits.starts_with("0"))?;
            return Some(Self::Bytes(ByteReference { root, byte_size }));
        }
        let (width, height) = extent.split_once('x')?;
        let side = |digits: &str| digits.parse::<u32>().ok().filter(|side| *side > 0 && digits.bytes().all(|byte| byte.is_ascii_digit()) && !digits.starts_with("0"));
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

/// 🪧️ The scheme under which a scene names a stored byte file.
pub const BYTE_FILE_URL_SCHEME: &str = "semio-blob:";

/// 👓️ The exact content reference named by a canonical byte-file URL.
pub fn parse_byte_file_url(url: &str) -> Option<ByteReference> {
    let (root, extent) = url.strip_prefix(BYTE_FILE_URL_SCHEME)?.split_once(':')?;
    let digits = extent.strip_suffix('b')?;
    if digits.is_empty() || digits.len() > 10 || digits.starts_with('0') || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let byte_size = digits.parse::<u64>().ok()?;
    let root = parse_address_text(root)?;
    (1..=BYTE_FILE_MAXIMUM_BYTES).contains(&byte_size).then_some(ByteReference { root, byte_size })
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
    Ok(checked_child_links(link, bytes)?.collect())
}

fn checked_child_links<'a>(link: &ByteTreeLink, bytes: &'a [u8]) -> Result<impl ExactSizeIterator<Item = ByteTreeLink> + DoubleEndedIterator + 'a, ByteTreeError> {
    let children = verified_child_links(link, bytes)?;
    if *semio_framework_hash::hash(bytes).as_bytes() != link.hash { return Err(ByteTreeError::Hash); }
    Ok(children)
}

fn verified_child_links<'a>(link: &ByteTreeLink, bytes: &'a [u8]) -> Result<impl ExactSizeIterator<Item = ByteTreeLink> + DoubleEndedIterator + 'a, ByteTreeError> {
    let (expected, level, byte_size) = match link.kind {
        ByteTreeKind::Chunk { bytes } => (bytes as usize, 0, 0),
        ByteTreeKind::Node { level, byte_size } => {
            if level == 0 || byte_size == 0 || byte_size > span(level) {
                return Err(ByteTreeError::Size);
            }
            (byte_size.div_ceil(span(level - 1)) as usize * 32, level - 1, byte_size)
        }
    };
    if bytes.len() != expected {
        return Err(ByteTreeError::Length);
    }
    let below = span(level);
    let links = if byte_size == 0 { &[] } else { bytes };
    Ok(links.chunks_exact(32).enumerate().map(move |(at, child)| {
        let hash = child.try_into().expect("fixed-width tree link");
        link_of(hash, level, below.min(byte_size - at as u64 * below))
    }))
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

/// 📏️ Logical element limits for a range read; allocator capacity and retained-work grants remain the caller’s responsibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteTreeRangeDemand {
    pub output_bytes: usize,
    pub frontier_links: usize,
}

/// 🧮️ Exact logical I/O for a bounded range, excluding allocator capacity and paid Source receipts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteTreeBoundedRangeIoDemand {
    pub output_bytes: usize,
    pub frontier_links: usize,
    pub node_blobs: usize,
    pub chunk_blobs: usize,
    pub input_bytes: u64,
    pub maximum_blob_bytes: usize,
}

/// 📖️ Reads a byte tree blob by blob in file order: ask [`Self::next`], then [`Self::accept`] its bytes.
#[derive(Clone, Debug)]
pub struct ByteTreeReader {
    open: Vec<(ByteTreeLink, u64)>,
    bytes: Vec<u8>,
    from: u64,
    to: u64,
}

impl ByteTreeReader {
    /// 🚪️ A reader of `file`.
    pub fn new(file: &ByteReference) -> Result<Self, ByteTreeError> {
        Self::range(file, 0, file.byte_size)
    }

    /// 📏️ A reader of the half-open byte interval [from, to).
    pub fn range(file: &ByteReference, from: u64, to: u64) -> Result<Self, ByteTreeError> {
        Self::range_demand(file, from, to)?;
        let root = byte_link(file)?;
        Ok(Self { open: if from == to { Vec::new() } else { vec![(root, 0)] }, bytes: Vec::new(), from, to })
    }

    /// 📏️ Bounds live output, pending links without loading a blob.
    pub fn range_demand(file: &ByteReference, from: u64, to: u64) -> Result<ByteTreeRangeDemand, ByteTreeError> {
        let root = byte_link(file)?;
        if from > to || to > file.byte_size { return Err(ByteTreeError::Size); }
        if from == to { return Ok(ByteTreeRangeDemand { output_bytes: 0, frontier_links: 0 }); }
        let level = match root.kind { ByteTreeKind::Chunk { .. } => 0, ByteTreeKind::Node { level, .. } => level as usize };
        let leaves = ((to - 1) / BYTE_CHUNK_BYTES as u64 - from / BYTE_CHUNK_BYTES as u64 + 1) as usize;
        Ok(ByteTreeRangeDemand {
            output_bytes: (to - from) as usize,
            frontier_links: leaves.min(1 + level * (BYTE_NODE_CHILDREN - 1)),
        })
    }

    /// 🧮️ Exact blob counts and bytes for a range no longer than one chunk, before reading or allocating.
    pub fn bounded_range_io_demand(file: &ByteReference, from: u64, to: u64) -> Result<ByteTreeBoundedRangeIoDemand, ByteTreeError> {
        let demand = Self::range_demand(file, from, to)?;
        if to - from > BYTE_CHUNK_BYTES as u64 { return Err(ByteTreeError::Size); }
        let mut result = ByteTreeBoundedRangeIoDemand {
            output_bytes: demand.output_bytes, frontier_links: demand.frontier_links,
            node_blobs: 0, chunk_blobs: 0, input_bytes: 0, maximum_blob_bytes: 0,
        };
        if from == to { return Ok(result); }
        let chunk = BYTE_CHUNK_BYTES as u64;
        let group = chunk * BYTE_NODE_CHILDREN as u64;
        let first = from / chunk;
        let last = (to - 1) / chunk;
        let mut add = |bytes: u64, node: bool| {
            if node { result.node_blobs += 1; } else { result.chunk_blobs += 1; }
            result.input_bytes += bytes;
            result.maximum_blob_bytes = result.maximum_blob_bytes.max(bytes as usize);
        };
        if file.byte_size > group {
            add(file.byte_size.div_ceil(group) * 32, true);
            for index in first / BYTE_NODE_CHILDREN as u64..=last / BYTE_NODE_CHILDREN as u64 {
                let size = (file.byte_size - index * group).min(group);
                add(size.div_ceil(chunk) * 32, true);
            }
        } else if file.byte_size > chunk {
            add(file.byte_size.div_ceil(chunk) * 32, true);
        }
        for index in first..=last {
            add((file.byte_size - index * chunk).min(chunk), false);
        }
        Ok(result)
    }

    /// 🏁️ A reader with nothing left to read and no bytes.
    pub fn done() -> Self {
        Self { open: Vec::new(), bytes: Vec::new(), from: 0, to: 0 }
    }

    /// ⏭️ The blob needed now; `None` once the file is complete.
    pub fn next(&self) -> Option<ByteTreeLink> {
        self.open.last().map(|(link, _)| *link)
    }

    /// 🔭️ The next `count` blobs already known, in reading order, so that they can be asked for together.
    pub fn upcoming(&self, count: usize) -> impl Iterator<Item = ByteTreeLink> + '_ {
        self.open.iter().rev().take(count).map(|(link, _)| *link)
    }

    /// 📥️ Takes the bytes of [`Self::next`]; refused bytes leave the reader unchanged.
    pub fn accept(&mut self, bytes: &[u8]) -> Result<(), ByteTreeError> {
        let Some(link) = self.next() else { return Err(ByteTreeError::Length) };
        let children = checked_child_links(&link, bytes)?;
        let (_, offset) = self.open.pop().expect("next link");
        match link.kind {
            ByteTreeKind::Chunk { .. } => {
                let from = self.from.saturating_sub(offset) as usize;
                let to = (self.to - offset).min(bytes.len() as u64) as usize;
                self.bytes.extend_from_slice(&bytes[from..to]);
            }
            ByteTreeKind::Node { level, .. } => {
                let below = span(level - 1);
                let first = (self.from.saturating_sub(offset) / below) as usize;
                let end = ((self.to - offset).div_ceil(below) as usize).min(children.len());
                self.open.extend(children.enumerate().skip(first).take(end - first).rev()
                    .map(|(index, child)| (child, offset + index as u64 * below)));
            }
        }
        Ok(())
    }

    /// 📤️ The requested bytes once [`Self::next`] is `None`.
    pub fn into_bytes(self) -> Option<Vec<u8>> {
        self.open.is_empty().then_some(self.bytes)
    }
}

/// 🧭️ A fixed-frontier verified reader for one range of at most one chunk of output.
#[derive(Debug)]
pub struct ByteTreeBoundedReader {
    open: [Option<(ByteTreeLink, u64)>; 2],
    len: usize,
    from: u64,
    to: u64,
}

/// 🪙️ A verified step, held without advancing the reader until the owner commits its paid result.
pub struct ByteTreeBoundedRead<'a, 'b> {
    reader: &'a mut ByteTreeBoundedReader,
    open: [Option<(ByteTreeLink, u64)>; 2],
    len: usize,
    output: Option<&'b [u8]>,
}

impl ByteTreeBoundedRead<'_, '_> {
    /// 📤️ The borrowed intersection of a verified chunk, or none for a node.
    pub fn output(&self) -> Option<&[u8]> { self.output }

    /// ✅️ Advances only after the owner has settled the input work and any output custody.
    pub fn commit(self) {
        self.reader.open = self.open;
        self.reader.len = self.len;
    }
}

impl ByteTreeBoundedReader {
    /// 🚪️ Opens a half-open range without allocating or acquiring a source.
    pub fn range(file: &ByteReference, from: u64, to: u64) -> Result<Self, ByteTreeError> {
        ByteTreeReader::bounded_range_io_demand(file, from, to)?;
        let mut open = [None; 2];
        let len = usize::from(from != to);
        if len != 0 { open[0] = Some((byte_link(file)?, 0)); }
        Ok(Self { open, len, from, to })
    }

    /// ⏭️ Names the single blob the caller must obtain from its own authorized source.
    pub fn next(&self) -> Option<ByteTreeLink> {
        self.len.checked_sub(1).and_then(|index| self.open[index].map(|(link, _)| link))
    }

    /// 🔎️ Verifies one supplied blob and stages the next frontier without allocating or advancing.
    pub fn prepare<'a, 'b>(&'a mut self, bytes: &'b [u8]) -> Result<ByteTreeBoundedRead<'a, 'b>, ByteTreeError> {
        let link = self.next().ok_or(ByteTreeError::Length)?;
        drop(checked_child_links(&link, bytes)?);
        self.prepare_verified(bytes)
    }

    fn prepare_verified<'a, 'b>(&'a mut self, bytes: &'b [u8]) -> Result<ByteTreeBoundedRead<'a, 'b>, ByteTreeError> {
        let index = self.len.checked_sub(1).ok_or(ByteTreeError::Length)?;
        let (link, offset) = self.open[index].ok_or(ByteTreeError::Length)?;
        let children = verified_child_links(&link, bytes)?;
        let mut open = self.open;
        let mut len = index;
        open[index] = None;
        let output = match link.kind {
            ByteTreeKind::Chunk { .. } => {
                let from = self.from.saturating_sub(offset) as usize;
                let to = (self.to - offset).min(bytes.len() as u64) as usize;
                Some(&bytes[from..to])
            }
            ByteTreeKind::Node { level, .. } => {
                let below = span(level - 1);
                let first = (self.from.saturating_sub(offset) / below) as usize;
                let end = ((self.to - offset).div_ceil(below) as usize).min(children.len());
                for (child_index, child) in children.enumerate().skip(first).take(end - first).rev() {
                    if len == open.len() { return Err(ByteTreeError::Size); }
                    open[len] = Some((child, offset + child_index as u64 * below));
                    len += 1;
                }
                None
            }
        };
        Ok(ByteTreeBoundedRead { reader: self, open, len, output })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

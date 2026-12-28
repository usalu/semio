//! 🗃️ A stored byte file (a font, an original picture) as an operation names it: the root address and the byte size. The
//! root blob lists the addresses of the file's chunks, so a peer or a hub walks it like an image tree and every blob stays
//! content addressed. The TypeScript twin is `🟦️.ts`.

use semio_framework_hash::hash;

/// 🧱️ Bytes of every chunk but the last, and the largest root blob.
pub const BYTE_CHUNK_BYTES: usize = 65_536;
const HEADER: &[u8; 5] = b"SMBF\x01";
const HEADER_BYTES: usize = 13;
/// 🧯️ Largest file one root can list; hosts limit further by configuration.
pub const BYTE_FILE_MAXIMUM_BYTES: u64 = ((BYTE_CHUNK_BYTES - HEADER_BYTES) / 32 * BYTE_CHUNK_BYTES) as u64;

/// 🗃️ One stored byte file: the BLAKE3 of its root blob and the length of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteReference {
    pub root: [u8; 32],
    pub byte_size: u64,
}

/// 🔗️ One chunk a root names, and the length it has to have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteChunk {
    pub hash: [u8; 32],
    pub bytes: usize,
}

/// 🚫️ Why a byte file cannot be built or read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteTreeRefusal {
    Size,
    Corrupt,
    Malformed,
}

fn chunk_length(byte_size: u64, index: u64) -> usize {
    (byte_size - index * BYTE_CHUNK_BYTES as u64).min(BYTE_CHUNK_BYTES as u64) as usize
}

fn checked_size(byte_size: u64) -> Result<u64, ByteTreeRefusal> {
    (1..=BYTE_FILE_MAXIMUM_BYTES).contains(&byte_size).then(|| byte_size.div_ceil(BYTE_CHUNK_BYTES as u64)).ok_or(ByteTreeRefusal::Size)
}

impl ByteReference {
    /// 🔤️ The reference a persisted `{root, byteSize}` record names, the one conversion from its text form; `None` unless the
    /// root is 64 lower-case hex digits and the size fits one tree.
    pub fn from_root_hex(root: &str, byte_size: u64) -> Option<Self> {
        if root.len() != 64 || !root.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) || checked_size(byte_size).is_err() {
            return None;
        }
        let mut address = [0; 32];
        for (index, byte) in address.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&root[index * 2..index * 2 + 2], 16).ok()?;
        }
        Some(Self { root: address, byte_size })
    }

    /// 🔡️ The root as the 64 hex digits a persisted record holds.
    pub fn root_hex(&self) -> String {
        self.root.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// 🚶️ Checks that `root_bytes` is this file's root and names its chunks in file order.
    pub fn chunks(&self, root_bytes: &[u8]) -> Result<Vec<ByteChunk>, ByteTreeRefusal> {
        let count = checked_size(self.byte_size)?;
        if hash(root_bytes).as_bytes() != &self.root {
            return Err(ByteTreeRefusal::Corrupt);
        }
        if root_bytes.len() as u64 != HEADER_BYTES as u64 + count * 32 || &root_bytes[..5] != HEADER || root_bytes[5..HEADER_BYTES] != self.byte_size.to_le_bytes() {
            return Err(ByteTreeRefusal::Malformed);
        }
        Ok(root_bytes[HEADER_BYTES..]
            .chunks_exact(32)
            .enumerate()
            .map(|(index, address)| {
                let mut chunk = [0; 32];
                chunk.copy_from_slice(address);
                ByteChunk { hash: chunk, bytes: chunk_length(self.byte_size, index as u64) }
            })
            .collect())
    }
}

/// 📦️ Builds the root of a file fed one chunk at a time, so the caller shows progress and cancels by dropping it.
pub struct ByteTreeJob {
    byte_size: u64,
    count: u64,
    chunks: Vec<[u8; 32]>,
}

impl ByteTreeJob {
    /// 🆕️ A job for a file of `byte_size` bytes.
    pub fn new(byte_size: u64) -> Result<Self, ByteTreeRefusal> {
        Ok(Self { byte_size, count: checked_size(byte_size)?, chunks: Vec::new() })
    }

    /// 📏️ Length of the chunk to push next; `None` when every chunk is in.
    pub fn next_length(&self) -> Option<usize> {
        ((self.chunks.len() as u64) < self.count).then(|| chunk_length(self.byte_size, self.chunks.len() as u64))
    }

    /// ➕️ Takes the next chunk and answers its address, under which the caller stores it.
    pub fn push(&mut self, chunk: &[u8]) -> Result<[u8; 32], ByteTreeRefusal> {
        if self.next_length() != Some(chunk.len()) {
            return Err(ByteTreeRefusal::Size);
        }
        let address = *hash(chunk).as_bytes();
        self.chunks.push(address);
        Ok(address)
    }

    /// 🏁️ The reference and the root blob, stored under `root` after the chunks.
    pub fn finish(self) -> Result<(ByteReference, Vec<u8>), ByteTreeRefusal> {
        if self.next_length().is_some() {
            return Err(ByteTreeRefusal::Size);
        }
        let mut root = HEADER.to_vec();
        root.extend_from_slice(&self.byte_size.to_le_bytes());
        for chunk in &self.chunks {
            root.extend_from_slice(chunk);
        }
        Ok((ByteReference { root: *hash(&root).as_bytes(), byte_size: self.byte_size }, root))
    }
}

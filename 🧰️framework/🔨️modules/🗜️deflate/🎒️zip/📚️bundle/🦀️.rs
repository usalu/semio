//! 📚️ Several named files as one stored ZIP, written in bounded steps into the caller's buffer: the size is known before
//! the first byte, names are unique and the same files always give the same bytes. Twin of `🟦️.ts`.
//! See <https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT>.

use super::stream::StoredZipStream;

#[path = "🎒️catalog/🦀️.rs"]
pub mod portable_catalog;

pub const BUNDLE_ENTRY_CAPACITY: usize = 1024;
pub const BUNDLE_NAME_BYTES: usize = 256;
const END_BYTES: usize = 22;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BundleRefusal {
    Name,
    Count,
    Size,
    Stream,
}

/// 🧮️ Bytes one entry adds: local header, data, data descriptor and central directory record.
pub fn bundle_entry_bytes(name_bytes: usize, data_bytes: usize) -> usize {
    data_bytes.saturating_add(2 * name_bytes + 30 + 16 + 46)
}

/// 💰️ The archive size of the files admitted so far; a refused file changes nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct BundleBudget {
    entries: usize,
    body: usize,
}

impl BundleBudget {
    pub fn archive_bytes(&self) -> usize {
        self.body + END_BYTES
    }

    pub fn admit(&mut self, name_bytes: usize, data_bytes: usize, maximum: usize) -> Result<(), BundleRefusal> {
        if name_bytes == 0 || name_bytes > BUNDLE_NAME_BYTES {
            return Err(BundleRefusal::Name);
        }
        if self.entries == BUNDLE_ENTRY_CAPACITY {
            return Err(BundleRefusal::Count);
        }
        let body = self.body.checked_add(bundle_entry_bytes(name_bytes, data_bytes)).ok_or(BundleRefusal::Size)?;
        let archive = body.checked_add(END_BYTES).ok_or(BundleRefusal::Size)?;
        if archive > maximum {
            return Err(BundleRefusal::Size);
        }
        self.body = body;
        self.entries += 1;
        Ok(())
    }
}

/// 🏷️ `name`, or `name-2`, `name-3`, … ahead of the extension when it is taken.
pub fn unique_name(name: &str, taken: impl Fn(&str) -> bool) -> Result<String, BundleRefusal> {
    let (stem, extension) = name.rfind('.').filter(|&at| at > 0).map_or((name, ""), |at| name.split_at(at));
    (1..=BUNDLE_ENTRY_CAPACITY)
        .map(|count| if count == 1 { name.to_string() } else { format!("{stem}-{count}{extension}") })
        .find(|candidate| !taken(candidate))
        .filter(|candidate| !candidate.is_empty() && candidate.len() <= BUNDLE_NAME_BYTES)
        .ok_or(BundleRefusal::Name)
}

/// 📤️ Resumable writer fed one file at a time, so a caller can free each file once it is in the archive; it keeps names
/// and checksums, never file bytes.
#[derive(Debug, Default)]
pub struct BundleWriter {
    stream: StoredZipStream,
    offset: usize,
    open: bool,
    done: bool,
}

impl BundleWriter {
    pub fn new() -> Self {
        Self::default()
    }

    /// ▶️ Appends about `maximum` bytes of the entry `name` of `length` bytes to `output`; one record may overshoot. `true`
    /// once the entry is closed. `read(at)` lends some bytes from offset `at`, so a file may be held in pages; the same name,
    /// length and bytes are passed until the entry is closed.
    pub fn entry<'a>(&mut self, name: &str, length: usize, read: impl Fn(usize) -> &'a [u8], output: &mut Vec<u8>, maximum: usize) -> Result<bool, BundleRefusal> {
        let start = output.len();
        while output.len() - start < maximum.max(1) {
            let closing = self.open && self.offset >= length;
            let chunk = if !self.open {
                let chunk = self.stream.begin_entry(name).map_err(|_| BundleRefusal::Stream)?;
                self.open = true;
                chunk
            } else if !closing {
                let piece = read(self.offset);
                let piece = &piece[..piece.len().min(StoredZipStream::MAXIMUM_CHUNK_BYTES).min(length - self.offset)];
                if piece.is_empty() {
                    return Err(BundleRefusal::Stream);
                }
                let chunk = self.stream.write_chunk(piece).map_err(|_| BundleRefusal::Stream)?;
                self.offset += piece.len();
                chunk
            } else {
                let chunk = self.stream.end_entry().map_err(|_| BundleRefusal::Stream)?;
                self.open = false;
                self.offset = 0;
                chunk
            };
            output.extend_from_slice(&chunk);
            if closing {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 🏁️ Appends the central directory in steps of about `maximum` bytes; `true` once the archive is whole.
    pub fn finish(&mut self, output: &mut Vec<u8>, maximum: usize) -> Result<bool, BundleRefusal> {
        let start = output.len();
        while !self.done && output.len() - start < maximum.max(1) {
            match self.stream.finish_one().map_err(|_| BundleRefusal::Stream)? {
                Some(chunk) => output.extend_from_slice(&chunk),
                None => self.done = true,
            }
        }
        Ok(self.done)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

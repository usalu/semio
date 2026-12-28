//! 🧭️ Bounded ZIP central directory member enumeration.

use super::*;

/// 🧭️ Walks a located central directory one validated member at a time without expanding payloads.
pub struct ZipMemberCursor {
    directory: ZipDirectory,
    position: usize,
    remaining_entries: usize,
    remaining_bytes: usize,
    source_len: usize,
}

impl ZipMemberCursor {
    /// 📏️ Bounds entry count for the directory located in the original immutable archive.
    pub fn new(directory: ZipDirectory, source_len: usize, maximum_entries: usize, maximum_expanded_bytes: usize) -> Result<Self, ZipError> {
        if directory.count > maximum_entries {
            return Err(ZipError::Malformed("ZIP exceeds its entry limit".into()));
        }
        let extent = directory.end.checked_sub(directory.offset)
            .filter(|_| directory.end <= source_len)
            .ok_or_else(|| ZipError::Malformed("central directory out of range".into()))?;
        if directory.count > extent / CENTRAL_HEADER_BYTES {
            return Err(ZipError::Malformed("central directory out of range".into()));
        }
        Ok(Self {
            position: directory.offset, remaining_entries: directory.count, directory,
            remaining_bytes: maximum_expanded_bytes, source_len,
        })
    }

    pub fn entry_count(&self) -> usize { self.directory.count }

    pub(super) fn comment_capacity(&self) -> usize { self.directory.comment.capacity() }

    pub(super) fn take_comment(self) -> String { self.directory.comment }

    pub(super) fn has_next_entry(&self) -> bool { self.remaining_entries != 0 }

    /// 📖️ Validates the next indexed entry before committing its expanded extent against the archive-wide limit.
    pub fn next_entry(&mut self, data: &[u8]) -> Result<Option<ZipEntryPlan>, ZipError> {
        if data.len() != self.source_len {
            return Err(ZipError::Malformed("archive extent changed during member enumeration".into()));
        }
        if self.remaining_entries == 0 { return Ok(None); }
        let (plan, next) = plan_zip_entry(&data[..self.directory.end], self.position)?;
        if plan.payload.end > self.directory.offset {
            return Err(ZipError::Malformed("ZIP member payload crosses its central directory".into()));
        }
        self.remaining_bytes = self.remaining_bytes.checked_sub(plan.uncompressed_size)
            .ok_or_else(|| ZipError::Malformed("ZIP exceeds its expanded byte limit".into()))?;
        self.position = next;
        self.remaining_entries -= 1;
        Ok(Some(plan))
    }

    /// ✅️ Seals the archive from the entries returned by the member plans after length and CRC validation.
    pub fn finish(self, entries: Vec<ZipEntry>) -> Result<ZipSnapshot, ZipError> {
        self.validate_entries(&entries)?;
        Ok(self.into_snapshot(entries))
    }

    pub(super) fn validate_entries(&self, entries: &[ZipEntry]) -> Result<(), ZipError> {
        self.validate_shape(entries.len())?;
        super::super::encode::validate_zip_roster(&self.directory.comment, self.directory.comment_utf8, entries)
    }

    pub(super) fn validate_shape(&self, entries: usize) -> Result<(), ZipError> {
        if self.remaining_entries != 0 || entries != self.directory.count {
            return Err(ZipError::Malformed("ZIP members are incomplete".into()));
        }
        close_zip_directory(&self.directory, self.position)
    }

    pub(super) fn into_snapshot(self, entries: Vec<ZipEntry>) -> ZipSnapshot {
        ZipSnapshot {
            schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(), entries,
            comment: self.directory.comment, comment_utf8: self.directory.comment_utf8,
        }
    }
}


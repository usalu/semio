//! 🔎️ Incrementally checks canonical stored-reference tokens without allocating.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits};
use semio_os_spr::{StoredReference, ENVELOPE_REFERENCES_MAXIMUM_BYTES};
use std::mem::size_of;

#[derive(Default)]
pub(super) struct ReferenceCursor {
    offset: usize,
    previous: Option<([u8; 32], u8, u64, u64)>,
    finished: bool,
}

impl ReferenceCursor {
    pub(super) fn is_finished(&self) -> bool { self.finished }

    pub(super) fn step(&mut self, line: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(StoredReference, RetainedCloneProgress)>, ValueError> {
        if self.finished { return Ok(None); }
        let bytes = line.as_bytes();
        let available = bytes.len().saturating_sub(self.offset).min(87);
        let demand = RetirementDemand { copy_bytes: size_of::<Self>() + available, depth: 1, ..Default::default() };
        let work = 1 + 3 * available as u64;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(None); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "noncanonical atomic reference line").with_retained_progress(progress);
        if bytes.is_empty() || bytes.len() > ENVELOPE_REFERENCES_MAXIMUM_BYTES || self.offset >= bytes.len() { return Err(invalid()); }
        let window = &bytes[self.offset..self.offset + available];
        let delimiter = window.iter().position(|byte| *byte == b',');
        let end = self.offset + delimiter.unwrap_or(available);
        if delimiter.is_none() && end != bytes.len() { return Err(invalid()); }
        let token = std::str::from_utf8(&bytes[self.offset..end]).map_err(|_| invalid())?;
        let reference = StoredReference::parse_canonical_token(token).ok_or_else(invalid)?;
        let key = reference.canonical_key();
        if self.previous.is_some_and(|previous| previous >= key) { return Err(invalid()); }
        if delimiter.is_some() && end + 1 == bytes.len() { return Err(invalid()); }
        self.previous = Some(key);
        self.offset = if delimiter.is_some() { end + 1 } else { end };
        self.finished = delimiter.is_none();
        Ok(Some((reference, progress)))
    }
}

#[cfg(test)]
#[path = "🧪️reference-cursor.rs"]
mod tests;
